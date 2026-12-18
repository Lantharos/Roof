use std::env;
use std::ffi::OsString;
use std::io::{self, BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use rustix::process::{Pid, Signal, kill_process};

use crate::exchange::{Exchange, Halt, Reply};
use crate::secret::{Secret, forget};

const HELPER: &str = "/usr/lib/polkit-1/polkit-agent-helper-1";
const DEVELOPMENT_HELPER: &str = "ROOF_POLKIT_HELPER";
const CONFIRM: &str = "Confirm with (";
const PASSWORD: &str = "password";

/// A conversation with polkit's helper, which runs the computer's `polkit-1`
/// rules for one administrator and tells polkit when they confirm.
pub struct PolkitHelper {
    cookie: Secret,
    running: Option<Running>,
    way: String,
    halt: Halt,
}

struct Running {
    child: Child,
    input: ChildStdin,
    output: BufReader<ChildStdout>,
}

impl PolkitHelper {
    pub fn new(cookie: String) -> Self {
        Self {
            cookie: Secret::new(cookie.into_bytes()),
            running: None,
            way: PASSWORD.into(),
            halt: Halt::default(),
        }
    }

    fn running(&mut self) -> io::Result<&mut Running> {
        self.running
            .as_mut()
            .ok_or_else(|| io::Error::other("nothing is being confirmed"))
    }

    fn write(&mut self, line: &[u8]) -> io::Result<()> {
        let input = &mut self.running()?.input;
        input.write_all(line)?;
        input.write_all(b"\n")?;
        input.flush()
    }

    fn read(&mut self) -> io::Result<Reply> {
        loop {
            let mut line = String::new();
            if self.running()?.output.read_line(&mut line)? == 0 {
                self.end();
                return Ok(Reply::Failed {
                    refused: false,
                    why: "polkit's helper stopped".into(),
                });
            }
            let line = line.trim_end_matches('\n');
            let (kind, text) = line.split_once(' ').unwrap_or((line, ""));
            let text = uncompress(text);
            match kind {
                "PAM_PROMPT_ECHO_ON" if text.starts_with(CONFIRM) => {
                    let way = std::mem::take(&mut self.way);
                    self.write(way.as_bytes())?;
                    self.way = way;
                }
                "PAM_PROMPT_ECHO_OFF" | "PAM_PROMPT_ECHO_ON" => {
                    return Ok(Reply::Question {
                        text,
                        secret: kind == "PAM_PROMPT_ECHO_OFF",
                    });
                }
                "PAM_ERROR_MSG" | "PAM_TEXT_INFO" => {
                    return Ok(Reply::Message {
                        text,
                        error: kind == "PAM_ERROR_MSG",
                    });
                }
                "SUCCESS" => {
                    self.end();
                    return Ok(Reply::Success);
                }
                _ => {
                    self.end();
                    return Ok(Reply::Failed {
                        refused: kind == "FAILURE",
                        why: line.into(),
                    });
                }
            }
        }
    }

    fn end(&mut self) {
        self.halt.release();
        if let Some(mut running) = self.running.take() {
            let _ = running.child.kill();
            let _ = running.child.wait();
        }
    }
}

impl Exchange for PolkitHelper {
    fn begin(&mut self, user: &str, way: Option<&str>) -> io::Result<Reply> {
        self.end();
        self.way = way.unwrap_or(PASSWORD).into();
        let mut child = Command::new(helper())
            .arg(user)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let pid = Pid::from_child(&child);
        let input = child.stdin.take().expect("its input is piped");
        let output = BufReader::new(child.stdout.take().expect("its output is piped"));
        self.running = Some(Running {
            child,
            input,
            output,
        });
        self.halt.reached(move || {
            let _ = kill_process(pid, Signal::TERM);
        })?;
        let cookie = std::mem::replace(&mut self.cookie, Secret::new(Vec::new()));
        let written = self.write(cookie.as_bytes());
        self.cookie = cookie;
        written?;
        self.read()
    }

    fn respond(&mut self, mut answer: Vec<u8>) -> io::Result<Reply> {
        if answer.contains(&b'\n') {
            forget(&mut answer);
            return Err(io::Error::other("an answer can't span lines"));
        }
        let written = self.write(&answer);
        forget(&mut answer);
        written?;
        self.read()
    }

    fn acknowledge(&mut self) -> io::Result<Reply> {
        self.read()
    }

    fn cancel(&mut self) -> io::Result<()> {
        self.end();
        Ok(())
    }

    fn start_session(&mut self, _: &[String], _: &[String]) -> io::Result<()> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "confirming as an administrator starts no session",
        ))
    }

    fn halt(&self) -> Halt {
        self.halt.clone()
    }
}

impl Drop for PolkitHelper {
    fn drop(&mut self) {
        self.end();
    }
}

fn helper() -> OsString {
    env::var_os(DEVELOPMENT_HELPER)
        .filter(|_| cfg!(debug_assertions))
        .unwrap_or_else(|| HELPER.into())
}

/// Undoes GLib's `g_strescape`, which the helper writes its lines with.
fn uncompress(text: &str) -> String {
    let mut bytes = Vec::with_capacity(text.len());
    let mut rest = text.bytes().peekable();
    while let Some(byte) = rest.next() {
        if byte != b'\\' {
            bytes.push(byte);
            continue;
        }
        let Some(escaped) = rest.next() else { break };
        bytes.push(match escaped {
            b'b' => 0x08,
            b'f' => 0x0c,
            b'n' => b'\n',
            b'r' => b'\r',
            b't' => b'\t',
            b'v' => 0x0b,
            b'0'..=b'7' => {
                let mut value = u32::from(escaped - b'0');
                for _ in 0..2 {
                    match rest.peek() {
                        Some(digit @ b'0'..=b'7') => {
                            value = value * 8 + u32::from(digit - b'0');
                            rest.next();
                        }
                        _ => break,
                    }
                }
                value as u8
            }
            other => other,
        });
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

#[cfg(test)]
mod tests {
    use super::uncompress;

    #[test]
    fn reads_what_glib_escaped() {
        assert_eq!(uncompress(r"Password: "), "Password: ");
        assert_eq!(uncompress(r"two\nlines"), "two\nlines");
        assert_eq!(uncompress(r"back\\slash"), "back\\slash");
        assert_eq!(uncompress(r"\303\274ber"), "über");
    }
}
