use std::env;
use std::fs::File;
use std::io::{self, Write};
use std::os::fd::{AsFd, BorrowedFd, FromRawFd, OwnedFd};

use luft_identity::caller::pid_of;
use rustix::io::{FdFlags, fcntl_getfd, fcntl_setfd};

use crate::access::{Caller, identify};
use crate::policy::Policy;

const OWNER: &str = "TANDEM_OWNER_FD";
const HANDLE: &str = "TANDEM_HANDLE";
const READY: &str = "TANDEM_READY_FD";
const ANNOUNCED: [&str; 3] = ["WAYLAND_DISPLAY", "DISPLAY", "XAUTHORITY"];

/// A hidden display tandem run started: only the program that asked for it
/// may use it, and it hears where to connect once tandem serves it.
pub(crate) struct Hidden {
    pub(crate) policy: Policy,
    pub(crate) ready: File,
}

fn inherited(name: &str) -> io::Result<OwnedFd> {
    let number: i32 = env::var(name)
        .map_err(io::Error::other)?
        .parse()
        .map_err(io::Error::other)?;
    if number <= 2 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "inherited descriptor must not be stdio",
        ));
    }
    let borrowed = unsafe { BorrowedFd::borrow_raw(number) };
    fcntl_getfd(borrowed)?;
    let fd = unsafe { OwnedFd::from_raw_fd(number) };
    fcntl_setfd(&fd, FdFlags::CLOEXEC)?;
    Ok(fd)
}

fn owner_of(process: &OwnedFd) -> io::Result<Caller> {
    let pid = pid_of(process.as_fd());
    let owner = pid.and_then(identify);
    match owner {
        Some(owner) if pid_of(process.as_fd()) == pid => Ok(owner),
        _ => Err(io::ErrorKind::NotFound.into()),
    }
}

impl Hidden {
    pub(crate) fn asked() -> Option<io::Result<Self>> {
        env::var_os(OWNER)?;
        Some(Self::take())
    }

    fn take() -> io::Result<Self> {
        let owner = owner_of(&inherited(OWNER)?)?;
        let handle = env::var(HANDLE).map_err(io::Error::other)?;
        Ok(Self {
            policy: Policy::Hidden {
                owner,
                handle,
                inspector: crate::inspect::Inspector::new(inherited("TANDEM_INSPECT_FD")?.into())?,
            },
            ready: File::from(inherited(READY)?),
        })
    }

    pub(crate) fn announce(mut ready: File) -> io::Result<()> {
        let environment: String = ANNOUNCED
            .iter()
            .filter_map(|name| Some(format!("{name}={}\n", env::var(name).ok()?)))
            .collect();
        ready.write_all(environment.as_bytes())
    }
}

pub(crate) async fn check(process: &OwnedFd) -> crate::errors::Answer<()> {
    static BUS: async_lock::OnceCell<zbus::Connection> = async_lock::OnceCell::new();
    let bus = BUS
        .get_or_try_init(|| async {
            let address = env::var("TANDEM_SESSION_BUS").map_err(io::Error::other)?;
            zbus::connection::Builder::address(address.as_str())
                .build()
                .await
        })
        .await?;
    bus.call_method(
        Some(crate::NAME),
        crate::service::PATH,
        Some(crate::NAME),
        "CheckPrivate",
        &(zbus::Fd::from(process),),
    )
    .await?;
    Ok(())
}
