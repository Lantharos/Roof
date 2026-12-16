use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;

use adler::{Feed, Update};
use roof_status::Notifier;
use serde_json::json;
use zbus::{Connection, interface};

const NAME: &str = "com.lantharos.Roof.Taskbar";
const PATH: &str = "/com/lantharos/Roof/Taskbar";

pub(crate) struct Focus {
    notifier: Notifier,
    woken: OwnedFd,
}

struct Taskbar {
    notifier: Notifier,
    requests: AtomicU64,
}

#[interface(name = "com.lantharos.Roof.Taskbar")]
impl Taskbar {
    fn focus(&self, backward: bool) {
        let count = self.requests.fetch_add(1, Ordering::Relaxed) + 1;
        self.notifier.publish(
            "focus",
            json!({ "count": count, "backward": backward }).to_string(),
        );
    }
}

impl Focus {
    pub(crate) fn start() -> Result<Self, adler::Error> {
        let (notifier, woken) = Notifier::new()?;
        let taskbar = Taskbar {
            notifier: notifier.clone(),
            requests: AtomicU64::new(0),
        };
        thread::Builder::new()
            .name("roof-taskbar-focus".into())
            .spawn(move || {
                if let Err(error) = zbus::block_on(serve(taskbar)) {
                    eprintln!("roof: taskbar focus requests stopped: {error}");
                }
            })?;
        Ok(Self { notifier, woken })
    }
}

impl Feed for Focus {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.woken.as_fd())
    }

    fn read(&mut self) -> Vec<Update> {
        self.notifier.drain(&self.woken)
    }
}

async fn serve(taskbar: Taskbar) -> zbus::Result<()> {
    let connection = Connection::session().await?;
    connection.object_server().at(PATH, taskbar).await?;
    connection.request_name(NAME).await?;
    std::future::pending().await
}
