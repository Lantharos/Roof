use std::io;
use std::os::fd::{AsRawFd, OwnedFd};
use std::time::Duration;

use async_io::Timer;
use futures_lite::future;
use std::os::unix::process::CommandExt;
use std::process::Command;

use crate::errors::{Answer, TandemError};

const CAPTURE_TIMEOUT: Duration = Duration::from_secs(10);
const PICTURE: &str = "/dev/fd/3";
const PICTURE_FD: i32 = 3;

pub(crate) enum Subject<'a> {
    Window { identifier: &'a str, settled: bool },
    Screen,
}

/// Writes a PNG of a window or of every display to `output`.
pub(crate) async fn capture(
    subject: Subject<'_>,
    output: OwnedFd,
    late: TandemError,
) -> Answer<()> {
    let mut command = Command::new(status::screencast::program());
    match subject {
        Subject::Window {
            identifier,
            settled,
        } => {
            command.args(["--window", identifier, "screenshot"]);
            if settled {
                command.arg("--settled");
            }
        }
        Subject::Screen => {
            command.arg("screenshot");
        }
    }
    command.arg(PICTURE).stdout(std::process::Stdio::null());
    let source = output.as_raw_fd();
    unsafe {
        command.pre_exec(move || picture_at_fd_3(source));
    }
    let mut child = async_process::Command::from(command)
        .kill_on_drop(true)
        .spawn()?;
    let finished = async { Some(child.status().await) };
    let expired = async {
        Timer::after(CAPTURE_TIMEOUT).await;
        None
    };
    match future::or(finished, expired).await.transpose()? {
        Some(status) if status.success() => Ok(()),
        _ => Err(late),
    }
}

fn picture_at_fd_3(source: i32) -> io::Result<()> {
    let placed = if source == PICTURE_FD {
        unsafe { libc::fcntl(source, libc::F_SETFD, 0) }
    } else {
        unsafe { libc::dup2(source, PICTURE_FD) }
    };
    if placed < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}
