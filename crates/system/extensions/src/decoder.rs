use std::fs::File;
use std::io;
use std::process::{Child, Command, Stdio};

use gstreamer::{self as gst, prelude::*};
use libseccomp::{ScmpAction, ScmpArgCompare, ScmpCompareOp, ScmpSyscall};

use crate::{Error, sandbox};

pub fn decode(path: &str) -> io::Result<Child> {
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
    ]);
    if let Some(cache) = std::env::var_os("XDG_CACHE_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|home| std::path::PathBuf::from(home).join(".cache"))
        })
    {
        let registry = cache
            .join("gstreamer-1.0")
            .join(format!("registry.{}.bin", std::env::consts::ARCH));
        if registry.is_file() {
            decoder.arg("--ro-bind").arg(registry).args([
                "/tmp/registry",
                "--setenv",
                "GST_REGISTRY_UPDATE",
                "no",
            ]);
        }
    }
    decoder
        .arg("--ro-bind")
        .arg(std::env::current_exe()?)
        .args(["/decoder", "--", "/decoder", "--decode"])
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
