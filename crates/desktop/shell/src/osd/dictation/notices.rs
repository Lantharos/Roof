use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use status::bus::{self, Signals};
use zbus::message::Type;
use zbus::{MatchRule, Variant};

const NOTIFICATIONS: &str = "org.freedesktop.Notifications";
const PATH: &str = "/org/freedesktop/Notifications";
const ICON: &str = "audio-input-microphone-symbolic";
const ACTION: &str = "settings";
const SETTINGS: &str = "luft-settings:input/dictation";

#[derive(Clone, Default)]
pub(super) struct Notices {
    sent: Arc<Mutex<Vec<u32>>>,
    following: Arc<AtomicBool>,
}

impl Notices {
    pub(super) fn show(&self, title: String, body: String, action: String) {
        if !self.following.swap(true, Ordering::Relaxed) {
            let following = self.clone();
            bus::run(
                "dictation can't follow its notifications",
                async move || following.follow().await,
            );
        }
        let notices = self.clone();
        bus::run("dictation's notification didn't show", async move || {
            notices.send(title, body, action).await
        });
    }

    async fn send(&self, title: String, body: String, action: String) -> zbus::Result<()> {
        let hints: HashMap<&str, Variant> = HashMap::new();
        let id = bus::session()
            .await?
            .call_method(
                Some(NOTIFICATIONS),
                PATH,
                Some(NOTIFICATIONS),
                "Notify",
                &(
                    "Dictation",
                    0u32,
                    ICON,
                    title,
                    body,
                    vec![ACTION, action.as_str()],
                    hints,
                    -1i32,
                ),
            )
            .await?
            .body()
            .deserialize()?;
        self.sent.lock().expect("never poisoned").push(id);
        Ok(())
    }

    async fn follow(&self) -> zbus::Result<()> {
        let answers = MatchRule::builder()
            .msg_type(Type::Signal)
            .sender(NOTIFICATIONS)
            .path(PATH)
            .interface(NOTIFICATIONS)
            .build()?;
        let signals = Signals::follow(&bus::session().await?, [answers]).await?;
        loop {
            let signal = signals.next().await?;
            match signal.header().member().map(|member| member.as_str()) {
                Some("ActionInvoked") => {
                    let Ok((id, key)) = signal.body().deserialize::<(u32, String)>() else {
                        continue;
                    };
                    let ours = self.sent.lock().expect("never poisoned").contains(&id);
                    if ours && key == ACTION {
                        blocking::unblock(|| adler_apps::open(SETTINGS, None)).await;
                    }
                }
                Some("NotificationClosed") => {
                    if let Ok((id, _)) = signal.body().deserialize::<(u32, u32)>() {
                        self.sent
                            .lock()
                            .expect("never poisoned")
                            .retain(|&sent| sent != id);
                    }
                }
                _ => {}
            }
        }
    }
}
