use std::collections::HashMap;
use std::process::Command;
use std::sync::{Arc, Mutex, Once};
use std::thread;

use futures_lite::StreamExt;
use zbus::message::Type;
use zbus::{Connection, MatchRule, MessageStream, Variant};

const NOTIFICATIONS: &str = "org.freedesktop.Notifications";
const PATH: &str = "/org/freedesktop/Notifications";
const ICON: &str = "audio-input-microphone-symbolic";
const ACTION: &str = "settings";
const SETTINGS: &str = "kestrel-settings:input/dictation";

#[derive(Clone)]
pub(super) struct Notices {
    session: Connection,
    sent: Arc<Mutex<Vec<u32>>>,
    following: Arc<Once>,
}

impl Notices {
    pub(super) fn new(session: Connection) -> Self {
        Self {
            session,
            sent: Arc::default(),
            following: Arc::new(Once::new()),
        }
    }

    pub(super) fn show(&self, title: String, body: String, action: String) {
        let following = self.clone();
        self.following.call_once(|| {
            thread::Builder::new()
                .name("osd-dictation-notices".into())
                .spawn(move || {
                    if let Err(error) = zbus::block_on(following.follow()) {
                        eprintln!("shell: dictation can't follow its notifications: {error}");
                    }
                })
                .expect("threads start");
        });
        let notices = self.clone();
        thread::spawn(move || {
            let hints: HashMap<&str, Variant> = HashMap::new();
            let sent = zbus::block_on(notices.session.call_method(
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
            ))
            .and_then(|reply| reply.body().deserialize::<u32>());
            match sent {
                Ok(id) => notices.sent.lock().expect("never poisoned").push(id),
                Err(error) => eprintln!("shell: dictation's notification didn't show: {error}"),
            }
        });
    }

    async fn follow(&self) -> zbus::Result<()> {
        let rule = MatchRule::builder()
            .msg_type(Type::Signal)
            .sender(NOTIFICATIONS)
            .path(PATH)
            .interface(NOTIFICATIONS)
            .build()?;
        let mut signals = MessageStream::for_match_rule(rule, &self.session, None).await?;
        while let Some(signal) = signals.next().await {
            let signal = signal?;
            match signal.header().member().map(|member| member.as_str()) {
                Some("ActionInvoked") => {
                    let Ok((id, key)) = signal.body().deserialize::<(u32, String)>() else {
                        continue;
                    };
                    let ours = self.sent.lock().expect("never poisoned").contains(&id);
                    if ours
                        && key == ACTION
                        && let Ok(mut child) = Command::new("gio")
                            .envs(::feeds::app_display())
                            .args(["open", "--", SETTINGS])
                            .spawn()
                    {
                        thread::spawn(move || {
                            let _ = child.wait();
                        });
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
        Ok(())
    }
}
