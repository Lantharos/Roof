use std::env;
use std::fs::{File, read_link, remove_file};
use std::io::{BufRead, Seek};
use std::os::fd::{AsFd, AsRawFd};
use std::os::unix::fs::symlink;
use std::os::unix::process::CommandExt;
use std::process::Command;
use std::thread;

use libseccomp::{ScmpAction, ScmpArgCompare, ScmpCompareOp, ScmpFilterContext, ScmpSyscall};
use rustix::fs::{MemfdFlags, Mode, OFlags, memfd_create, open};
use rustix::io::{FdFlags, fcntl_setfd};

use crate::{
    Error,
    inbox::{Message, Outbox},
};

/// Where a sandbox has this program, whose file name says which part of Roof it runs.
pub const PROGRAM: &str = "/roof-extensions";
const ZONE_FILE: &str = "/etc/localtime";
const LOCALE: [&str; 5] = ["LUFT_LOCALE", "LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG"];

fn inherit(file: &impl AsFd) -> Result<String, Error> {
    fcntl_setfd(file, FdFlags::empty())?;
    Ok(file.as_fd().as_raw_fd().to_string())
}

pub fn restrictions() -> Result<ScmpFilterContext, Error> {
    let mut rules = ScmpFilterContext::new(ScmpAction::Allow)?;
    let deny = ScmpAction::Errno(libc::EPERM);
    for name in "ptrace process_vm_readv process_vm_writev kcmp pidfd_getfd mount umount2 pivot_root chroot unshare setns open_tree move_mount fsopen fsconfig fsmount fspick mount_setattr open_by_handle_at name_to_handle_at bpf perf_event_open userfaultfd io_uring_setup io_uring_enter io_uring_register add_key request_key keyctl init_module finit_module delete_module kexec_load kexec_file_load reboot swapon swapoff acct quotactl syslog personality".split_whitespace() {
        rules.add_rule(deny, ScmpSyscall::from_name(name)?)?;
    }
    for request in [libc::TIOCSTI, libc::TIOCLINUX] {
        rules.add_rule_conditional(
            deny,
            ScmpSyscall::from_name("ioctl")?,
            &[ScmpArgCompare::new(
                1,
                ScmpCompareOp::MaskedEqual(u32::MAX.into()),
                request,
            )],
        )?;
    }
    Ok(rules)
}

fn filter() -> Result<File, Error> {
    let rules = restrictions()?;
    let mut file = File::from(memfd_create("roof-filter", MemfdFlags::CLOEXEC)?);
    rules.export_bpf(&file)?;
    file.rewind()?;
    Ok(file)
}

pub fn isolate() -> Result<(), Error> {
    let mut args = env::args().skip(2);
    let folder = args.next().ok_or("missing extension")?;
    let data = args.next().ok_or("missing data")?;
    let flags = OFlags::PATH | OFlags::DIRECTORY | OFlags::NOFOLLOW;
    let code = open(&folder, flags, Mode::empty())?;
    let writable = open(&data, flags, Mode::empty())?;
    let filter = filter()?;
    let mut command = Command::new("/usr/bin/prlimit");
    command.args([
        "--data=536870912",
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
        "usr/bin",
        "/bin",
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
        "--ro-bind-fd",
        &inherit(&code)?,
        &folder,
        "--bind-fd",
        &inherit(&writable)?,
        &data,
        "--seccomp",
        &inherit(&filter)?,
        "--chdir",
        &folder,
        "--setenv",
        "HOME",
        &env::var("HOME")?,
        "--setenv",
        "PATH",
        "/usr/bin",
        "--setenv",
        "LUFT_EXTENSION_DIR",
        &folder,
    ]);
    for name in LOCALE {
        if let Ok(value) = env::var(name) {
            command.args(["--setenv", name, &value]);
        }
    }
    if let Ok(zone) = read_link(ZONE_FILE) {
        command.arg("--symlink").arg(zone).arg(ZONE_FILE);
    }
    if let Some(helper) = args.next() {
        command.arg("--").arg(helper).args(args);
    } else {
        command
            .arg("--ro-bind")
            .arg(env::current_exe()?)
            .args([PROGRAM, "--", PROGRAM, "--host"]);
    }
    Err(command.exec().into())
}

pub fn set_zone(target: &str) -> Result<(), String> {
    remove_file(ZONE_FILE)
        .and_then(|()| symlink(target, ZONE_FILE))
        .map_err(|error| error.to_string())
}

pub fn incoming(outbox: Outbox, id: u64) {
    thread::spawn(move || {
        for line in std::io::stdin().lock().lines() {
            let Ok(line) = line else { break };
            outbox.send(Message::Event(id, line));
        }
        std::process::exit(0);
    });
}
