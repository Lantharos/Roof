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
                input: Default::default(),
                owner,
                handle,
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

#[derive(Default)]
pub(crate) struct PrivateInput {
    active: std::sync::Mutex<Option<std::sync::Arc<crate::control::Input>>>,
}

impl PrivateInput {
    pub(crate) fn input(&self) -> crate::errors::Answer<std::sync::Arc<crate::control::Input>> {
        self.active
            .lock()
            .unwrap()
            .clone()
            .ok_or_else(|| io::Error::from(io::ErrorKind::ConnectionAborted).into())
    }

    pub(crate) fn watch(self: &std::sync::Arc<Self>, fd: OwnedFd) -> io::Result<()> {
        let mut active = self.active.lock().unwrap();
        if active.is_some() {
            return Ok(());
        }
        let revoked = async_io::Async::new(File::from(fd))?;
        let input = std::sync::Arc::<crate::control::Input>::default();
        *active = Some(input.clone());
        let owner = std::sync::Arc::downgrade(self);
        crate::tasks::spawn(async move {
            let _ = revoked.readable().await;
            input.revoke();
            if let Some(owner) = owner.upgrade() {
                owner.active.lock().unwrap().take();
            }
        })
        .detach();
        Ok(())
    }
}

pub(crate) async fn check(process: &OwnedFd) -> crate::errors::Answer<OwnedFd> {
    static BUS: async_lock::OnceCell<zbus::Connection> = async_lock::OnceCell::new();
    let bus = BUS
        .get_or_try_init(|| async {
            let address = env::var("TANDEM_SESSION_BUS").map_err(io::Error::other)?;
            zbus::connection::Builder::address(address.as_str())
                .build()
                .await
        })
        .await?;
    let reply = bus
        .call_method(
            Some(crate::NAME),
            crate::service::PATH,
            Some(crate::NAME),
            "CheckPrivate",
            &(zbus::Fd::from(process),),
        )
        .await?;
    Ok(reply.body().deserialize::<zbus::OwnedFd>()?.into())
}
