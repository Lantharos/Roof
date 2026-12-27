use std::collections::HashMap;
use std::os::fd::BorrowedFd;

use adler::{Feed, Update};
use futures_lite::future;
use serde::Deserialize;
use status::bus::{self, Signals};
use zbus::message::Type;
use zbus::{Connection, MatchRule, Message, Variant};

const NAME: &str = "org.freedesktop.Notifications";
const PATH: &str = "/org/freedesktop/Notifications";
const CALENDAR: &str = "com.lantharos.Calendar1";
const CALENDAR_PATH: &str = "/com/lantharos/Calendar1";
const JOIN: &str = "join";
const SNOOZE: &str = "snooze-";
const CRITICAL: u8 = 2;

/// A notice for `key`, in place of the one before, which goes away without a title.
#[derive(Deserialize)]
struct Notice {
    key: String,
    title: Option<String>,
    #[serde(default)]
    body: String,
    #[serde(default)]
    source: String,
    #[serde(default)]
    icon: String,
    sound: Option<String>,
    #[serde(default)]
    stays: bool,
    #[serde(default)]
    actions: Vec<(String, String)>,
    link: Option<String>,
    /// The calendar's alert this shows.
    alert: Option<String>,
}

struct Shown {
    key: String,
    link: Option<String>,
    alert: Option<String>,
}

pub(crate) struct Notices {
    sender: async_channel::Sender<Notice>,
}

impl Notices {
    pub(crate) fn start() -> Self {
        let (sender, receiver) = async_channel::unbounded();
        bus::run("notices stopped", move || follow(receiver));
        Self { sender }
    }
}

impl Feed for Notices {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        None
    }

    fn read(&mut self) -> Vec<Update> {
        Vec::new()
    }

    fn receive(&mut self, topic: &str, json: &str) -> bool {
        if topic == "notice"
            && let Ok(notice) = serde_json::from_str(json)
        {
            let _ = self.sender.try_send(notice);
        }
        false
    }
}

enum Step {
    Show(Box<Notice>),
    Signal(Message),
    Stopped,
}

async fn follow(receiver: async_channel::Receiver<Notice>) -> zbus::Result<()> {
    let bus = bus::session().await?;
    let rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(NAME)
        .interface(NAME)
        .path(PATH)
        .build()?;
    let signals = Signals::follow(&bus, [rule]).await?;
    let mut shown = HashMap::<u32, Shown>::new();
    loop {
        let step = future::or(
            async {
                Ok(receiver
                    .recv()
                    .await
                    .map_or(Step::Stopped, |notice| Step::Show(Box::new(notice))))
            },
            async { signals.next().await.map(Step::Signal) },
        )
        .await?;
        match step {
            Step::Stopped => return Ok(()),
            Step::Show(notice) => show(&bus, &mut shown, *notice).await,
            Step::Signal(signal) => match signal.header().member().map(|name| name.as_str()) {
                Some("NotificationClosed") => {
                    let (id, _) = signal.body().deserialize::<(u32, u32)>()?;
                    shown.remove(&id);
                }
                Some("ActionInvoked") => {
                    let (id, action) = signal.body().deserialize::<(u32, String)>()?;
                    if let Some(notice) = shown.get(&id) {
                        act(&bus, notice, &action).await;
                    }
                }
                _ => (),
            },
        }
    }
}

async fn show(bus: &Connection, shown: &mut HashMap<u32, Shown>, notice: Notice) {
    let previous = shown
        .iter()
        .find(|(_, shown)| shown.key == notice.key)
        .map_or(0, |(id, _)| *id);
    let Some(title) = notice.title else {
        if previous != 0 {
            shown.remove(&previous);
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
        return;
    };
    let mut hints = HashMap::new();
    if let Some(sound) = notice.sound {
        hints.insert("sound-name", Variant::from(sound));
    }
    if notice.stays {
        hints.insert("urgency", Variant::from(CRITICAL));
    }
    let actions: Vec<String> = notice
        .actions
        .into_iter()
        .flat_map(|(key, label)| [key, label])
        .collect();
    let args = (
        notice.source,
        previous,
        notice.icon,
        title,
        glib::markup_escape_text(&notice.body).as_str().to_owned(),
        actions,
        hints,
        -1i32,
    );
    let sent = bus
        .call_method(Some(NAME), PATH, Some(NAME), "Notify", &args)
        .await
        .and_then(|reply| reply.body().deserialize::<u32>());
    let id = match sent {
        Ok(id) => id,
        Err(error) => return eprintln!("roof: showing a notice: {error}"),
    };
    if let Some(alert) = &notice.alert {
        tell_calendar(bus, "AlertShown", &(alert,)).await;
    }
    shown.insert(
        id,
        Shown {
            key: notice.key,
            link: notice.link,
            alert: notice.alert,
        },
    );
}

async fn act(bus: &Connection, notice: &Shown, action: &str) {
    if action == JOIN
        && let Some(url) = notice.link.clone()
    {
        blocking::unblock(move || adler_apps::open(&url, None)).await;
    } else if let Some(alert) = &notice.alert
        && let Some(minutes) = action
            .strip_prefix(SNOOZE)
            .and_then(|minutes| minutes.parse::<u32>().ok())
    {
        tell_calendar(bus, "Snooze", &(alert, minutes)).await;
    }
}

async fn tell_calendar<B>(bus: &Connection, method: &str, body: &B)
where
    B: serde::Serialize + zbus::zvariant::DynamicType,
{
    let told = bus
        .call_method(Some(CALENDAR), CALENDAR_PATH, Some(CALENDAR), method, body)
        .await;
    if let Err(error) = told {
        eprintln!("roof: answering a calendar alert: {error}");
    }
}
