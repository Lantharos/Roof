use std::sync::{Arc, Mutex};
use std::time::Instant;

use event_listener::Event;

use zbus::object_server::SignalEmitter;
use zbus::{Connection, connection, interface};

use crate::requests::{Request, Requests};

const NAME: &str = "org.gnome.ScreenSaver";
const PATH: &str = "/org/gnome/ScreenSaver";

#[derive(Default)]
pub(crate) struct Shield {
    since: Mutex<Option<Instant>>,
    lifted: Event,
    locking: Event,
}

impl Shield {
    fn since(&self) -> Option<Instant> {
        *self.since.lock().expect("never poisoned")
    }

    pub(crate) fn locked(&self) -> bool {
        self.since().is_some()
    }

    pub(crate) async fn wait_for_lock(&self) {
        let locking = self.locking.listen();
        if !self.locked() {
            locking.await;
        }
    }

    /// Waits until the screen isn't locked, so nothing asks for attention
    /// behind the lock screen.
    pub(crate) async fn unlocked(&self) {
        while self.locked() {
            let lifted = self.lifted.listen();
            if !self.locked() {
                return;
            }
            lifted.await;
        }
    }
}

struct ScreenSaver {
    requests: Requests,
    shield: Arc<Shield>,
}

#[cfg_attr(test, luft_dbus_macros::introspect)]
#[interface(name = "org.gnome.ScreenSaver")]
impl ScreenSaver {
    fn lock(&self) {
        self.requests.send(Request::Lock);
    }

    fn get_active(&self) -> bool {
        self.shield.since().is_some()
    }

    fn set_active(&self, active: bool) {
        if active {
            self.requests.send(Request::Lock);
        }
    }

    fn get_active_time(&self) -> u32 {
        self.shield
            .since()
            .map_or(0, |since| since.elapsed().as_secs() as u32)
    }

    #[zbus(signal)]
    async fn active_changed(emitter: &SignalEmitter<'_>, active: bool) -> zbus::Result<()>;
}

pub(crate) async fn serve(requests: Requests, shield: Arc<Shield>) -> zbus::Result<Connection> {
    connection::Builder::session()
        .name(NAME)
        .serve_at(PATH, ScreenSaver { requests, shield })
        .build()
        .await
}

pub(crate) fn announce(connection: &Connection, shield: &Shield, active: bool) {
    *shield.since.lock().expect("never poisoned") = active.then(Instant::now);
    if active {
        shield.locking.notify(usize::MAX);
    } else {
        shield.lifted.notify(usize::MAX);
    }
    let emitted = zbus::block_on(async {
        let screensaver = connection
            .object_server()
            .interface::<_, ScreenSaver>(PATH)
            .await?;
        ScreenSaver::active_changed(screensaver.signal_emitter(), active).await
    });
    if let Err(error) = emitted {
        eprintln!("guard: the lock change wasn't announced: {error}");
    }
}
