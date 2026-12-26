use std::fs::File;
use std::io::{self, Read};
use std::process::{Child, ChildStdout, Command, Stdio};

use gstreamer::{self as gst, prelude::*};
use libseccomp::{ScmpAction, ScmpArgCompare, ScmpCompareOp, ScmpSyscall};
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::io::retry_on_intr;

use crate::{Error, sandbox};

const PLUGINS: &str = "/usr/lib64/gstreamer-1.0";
const NEEDED: [&str; 15] = [
    "coreelements",
    "typefindfunctions",
    "playback",
    "audioconvert",
    "audioresample",
    "audioparsers",
    "id3demux",
    "ogg",
    "vorbis",
    "opus",
    "flac",
    "wavparse",
    "mpg123",
    "isomp4",
    "fdkaac",
];
const LONGEST_SILENCE: Timespec = Timespec {
    tv_sec: 10,
    tv_nsec: 0,
};

pub struct Decoder {
    child: Child,
    output: ChildStdout,
}

impl Decoder {
    pub fn start(path: &str) -> io::Result<Self> {
        let mut child = spawn(path)?;
        let output = child.stdout.take().expect("piped");
        Ok(Self { child, output })
    }

    pub fn ready(&self) -> io::Result<bool> {
        self.wait(&Timespec::default())
    }

    pub fn finish(mut self) -> io::Result<bool> {
        Ok(self.child.wait()?.success())
    }

    fn wait(&self, timeout: &Timespec) -> io::Result<bool> {
        let mut output = [PollFd::new(&self.output, PollFlags::IN)];
        Ok(retry_on_intr(|| poll(&mut output, Some(timeout)))? > 0)
    }
}

impl Read for Decoder {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        if !self.wait(&LONGEST_SILENCE)? {
            return Err(io::ErrorKind::TimedOut.into());
        }
        self.output.read(bytes)
    }
}

impl Drop for Decoder {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn spawn(path: &str) -> io::Result<Child> {
    let input = File::open(path)?;
    if !input.metadata()?.is_file() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let mut decoder = Command::new("/usr/bin/prlimit");
    decoder.args([
        "--as=1073741824",
        "--",
        "/usr/bin/bwrap",
        "--unshare-all",
        "--unshare-user",
        "--disable-userns",
        "--die-with-parent",
        "--new-session",
        "--clearenv",
        "--ro-bind",
        "/usr",
        "/usr",
        "--symlink",
        "usr/lib",
        "/lib",
        "--symlink",
        "usr/lib64",
        "/lib64",
        "--proc",
        "/proc",
        "--dev",
        "/dev",
        "--tmpfs",
        "/tmp",
        "--setenv",
        "HOME",
        "/tmp",
        "--ro-bind",
        "/etc/fonts",
        "/etc/fonts",
        "--setenv",
        "GST_REGISTRY_FORK",
        "no",
        "--setenv",
        "GST_REGISTRY",
        "/tmp/registry",
        "--setenv",
        "GST_PLUGIN_SYSTEM_PATH",
        "",
    ]);
    decoder
        .arg("--ro-bind")
        .arg(std::env::current_exe()?)
        .args([sandbox::PROGRAM, "--", sandbox::PROGRAM, "--decode"])
        .stdin(input)
        .stdout(Stdio::piped())
        .spawn()
}

fn confine() -> Result<(), Error> {
    let mut rules = sandbox::restrictions()?;
    let deny = ScmpAction::Errno(libc::EPERM);
    for name in "execve execveat socket connect bind listen accept accept4 pidfd_open pidfd_send_signal setuid setgid setreuid setregid setresuid setresgid setgroups".split_whitespace(){
 rules.add_rule(deny,ScmpSyscall::from_name(name)?)?;
 }
    #[cfg(target_arch = "x86_64")]
    for name in ["fork", "vfork"] {
        rules.add_rule(deny, ScmpSyscall::from_name(name)?)?;
    }
    rules.add_rule(
        ScmpAction::Errno(libc::ENOSYS),
        ScmpSyscall::from_name("clone3")?,
    )?;
    rules.add_rule_conditional(
        deny,
        ScmpSyscall::from_name("clone")?,
        &[ScmpArgCompare::new(
            0,
            ScmpCompareOp::MaskedEqual(libc::CLONE_THREAD as u64),
            0,
        )],
    )?;
    rules.set_ctl_nnp(true)?.set_ctl_tsync(true)?.load()?;
    Ok(())
}

pub fn run() -> Result<(), Error> {
    gst::init()?;
    for name in NEEDED {
        gst::Plugin::load_file(format!("{PLUGINS}/libgst{name}.so"))?;
    }
    let pipeline = gst::parse::launch(
        "filesrc location=/proc/self/fd/0 ! decodebin ! audioconvert ! audioresample ! audio/x-raw,format=S16LE,layout=interleaved,rate=48000,channels=2 ! fdsink fd=1 sync=false",
    )?;
    let bus = pipeline.bus().ok_or("no decoder bus")?;
    confine()?;
    pipeline.set_state(gst::State::Playing)?;
    let message = bus.timed_pop_filtered(
        gst::ClockTime::NONE,
        &[gst::MessageType::Eos, gst::MessageType::Error],
    );
    pipeline.set_state(gst::State::Null)?;
    match message.as_deref().map(gst::MessageRef::view) {
        Some(gst::MessageView::Eos(_)) => Ok(()),
        Some(gst::MessageView::Error(error)) => Err(error.error().into()),
        _ => Err("decoder stopped".into()),
    }
}
