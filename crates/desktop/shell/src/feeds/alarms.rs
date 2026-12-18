use std::collections::HashMap;
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::process::Command;
use std::thread;

use adler::{Feed, Update};
use futures_lite::StreamExt;
use rustix::time::{
    Itimerspec, TimerfdClockId, TimerfdFlags, TimerfdTimerFlags, Timespec, timerfd_create,
    timerfd_settime,
};
use serde::Deserialize;
use zbus::message::Type;
use zbus::{Connection, MatchRule, MessageStream, Variant};

const NAME: &str = "org.freedesktop.Notifications";
const PATH: &str = "/org/freedesktop/Notifications";

#[derive(Deserialize)]
struct Reminder {
    device: Option<String>,
    title: Option<String>,
    body: Option<String>,
    source: Option<String>,
    link: Option<String>,
    join: Option<String>,
}

pub(crate) struct Alarms {
    timer: OwnedFd,
    sender: async_channel::Sender<Reminder>,
}

impl Alarms {
    pub(crate) fn start() -> Result<Self, adler::Error> {
        let timer = timerfd_create(
            TimerfdClockId::Realtime,
            TimerfdFlags::NONBLOCK | TimerfdFlags::CLOEXEC,
        )?;
        let (sender, receiver) = async_channel::unbounded();
        thread::Builder::new()
            .name("roof-reminders".into())
            .spawn(move || {
                if let Err(error) = zbus::block_on(follow(receiver)) {
                    eprintln!("shell: reminders stopped: {error}");
                }
            })?;
        Ok(Self { timer, sender })
    }
}

impl Feed for Alarms {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.timer.as_fd())
    }

    fn read(&mut self) -> Vec<Update> {
        let mut buffer = [0u8; 8];
        if !matches!(rustix::io::read(&self.timer, &mut buffer), Ok(8)) {
            return Vec::new();
        }
        vec![Update {
            topic: "alarm",
            json: "{}".into(),
        }]
    }

    fn receive(&mut self, topic: &str, json: &str) -> bool {
        match topic {
            "alarm-at" => {
                if let Ok(ms) = json.parse::<u64>()
                    && let Ok(it_value) = Timespec::try_from(std::time::Duration::from_millis(ms))
                {
                    let spec = Itimerspec {
                        it_interval: Timespec::default(),
                        it_value,
                    };
                    let _ = timerfd_settime(
                        &self.timer,
                        TimerfdTimerFlags::ABSTIME | TimerfdTimerFlags::CANCEL_ON_SET,
                        &spec,
                    );
                }
            }
            "reminder" => {
                if let Ok(notice) = serde_json::from_str(json) {
                    let _ = self.sender.try_send(notice);
                }
            }
            _ => {}
        }
        false
    }
}

async fn follow(receiver: async_channel::Receiver<Reminder>) -> zbus::Result<()> {
    let bus = Connection::session().await?;
    let rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(NAME)
        .interface(NAME)
        .path(PATH)
        .build()?;
    let mut signals = MessageStream::for_match_rule(rule, &bus, None).await?;
    let mut devices = HashMap::<String, u32>::new();
    let mut links = HashMap::<u32, String>::new();
    loop {
        let next = futures_lite::future::or(async { receiver.recv().await.ok().map(Ok) }, async {
            signals.next().await.map(Err)
        })
        .await;
        match next {
            None => return Ok(()),
            Some(Ok(notice)) => {
                let previous = notice
                    .device
                    .as_ref()
                    .and_then(|key| devices.remove(key))
                    .unwrap_or(0);
                let Some(title) = notice.title else {
                    if previous != 0 {
                        let _ = bus
                            .call_method(
                                Some(NAME),
                                PATH,
                                Some(NAME),
                                "CloseNotification",
                                &(previous,),
                            )
                            .await;
                    }
                    continue;
                };
                let mut hints = HashMap::new();
                let mut actions = Vec::new();
                let icon = if notice.device.is_some() {
                    hints.insert("sound-name", Variant::from("low-battery"));
                    "battery-low-symbolic"
                } else {
                    if let Some(join) = notice.join {
                        actions.extend(["join".to_owned(), join]);
                    }
                    "x-office-calendar-symbolic"
                };
                let args = (
                    notice.source.unwrap_or_default(),
                    previous,
                    icon,
                    title,
                    glib::markup_escape_text(&notice.body.unwrap_or_default())
                        .as_str()
                        .to_owned(),
                    actions,
                    hints,
                    -1i32,
                );
                let Ok(reply) = bus
                    .call_method(Some(NAME), PATH, Some(NAME), "Notify", &args)
                    .await
                else {
                    continue;
                };
                let id = reply.body().deserialize::<u32>()?;
                if let Some(key) = notice.device {
                    devices.insert(key, id);
                }
                if let Some(link) = notice.link {
                    links.insert(id, link);
                }
            }
            Some(Err(signal)) => {
                let signal = signal?;
                match signal.header().member().map(|name| name.as_str()) {
                    Some("NotificationClosed") => {
                        let (id, _) = signal.body().deserialize::<(u32, u32)>()?;
                        links.remove(&id);
                        devices.retain(|_, value| *value != id);
                    }
                    Some("ActionInvoked") => {
                        let (id, action) = signal.body().deserialize::<(u32, String)>()?;
                        if action == "join"
                            && let Some(url) = links.get(&id)
                            && (url.starts_with("https://") || url.starts_with("http://"))
                        {
                            let url = url.clone();
                            let _ =
                                thread::Builder::new()
                                    .name("roof-open".into())
                                    .spawn(move || {
                                        let _ =
                                            Command::new("gio").args(["open", "--", &url]).status();
                                    });
                        }
                    }
                    _ => (),
                }
            }
        }
    }
}
