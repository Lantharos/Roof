use std::collections::HashMap;
use std::thread;

use async_channel::{Receiver, Sender};
use async_process::Command;
use futures_lite::{StreamExt, future};
use i18n::t;
use zbus::fdo::DBusProxy;
use zbus::{Connection, OwnedVariant};

const USB_PROTECTION: &str = "com.lantharos.UsbProtection1";
const USB_PROTECTION_PATH: &str = "/com/lantharos/UsbProtection1";
const REFUSED: &str = "com.lantharos.UsbProtection1.Error.NotAuthorized";
const NOTIFICATIONS: &str = "org.freedesktop.Notifications";
const NOTIFICATIONS_PATH: &str = "/org/freedesktop/Notifications";
const SETTINGS: &str = "settings";

/// Tells USB protection whether the screen is locked, so devices plugged in
/// meanwhile wait until someone unlocks it.
pub(crate) struct UsbProtection(Sender<bool>);

impl UsbProtection {
    pub(crate) fn follow() -> std::io::Result<Self> {
        let (states, heard) = async_channel::unbounded();
        thread::Builder::new()
            .name("guard-usb".into())
            .spawn(move || {
                if let Err(error) = zbus::block_on(tell(heard)) {
                    eprintln!("guard: USB protection can't be told about locking: {error}");
                }
            })?;
        Ok(Self(states))
    }

    pub(crate) fn set(&self, locked: bool) {
        let _ = self.0.try_send(locked);
    }
}

enum Heard {
    Locked(bool),
    Restarted,
    Settings,
    Gone,
}

async fn tell(states: Receiver<bool>) -> zbus::Result<()> {
    let system = Connection::system().await?;
    let session = Connection::session().await?;
    let mut restarts = DBusProxy::new(&system)
        .await?
        .receive_name_owner_changed_with_args(&[(0, USB_PROTECTION)])
        .await?;
    let mut invoked = zbus::MessageStream::for_match_rule(
        zbus::MatchRule::builder()
            .msg_type(zbus::message::Type::Signal)
            .sender(NOTIFICATIONS)
            .interface(NOTIFICATIONS)
            .member("ActionInvoked")
            .build()?,
        &session,
        None,
    )
    .await?;
    let mut known = None;
    let mut told: Option<u32> = None;
    loop {
        let heard = future::or(
            async { states.recv().await.map_or(Heard::Gone, Heard::Locked) },
            future::or(
                async {
                    while let Some(change) = restarts.next().await {
                        if change.args().is_ok_and(|args| args.new_owner().is_some()) {
                            return Heard::Restarted;
                        }
                    }
                    Heard::Gone
                },
                async {
                    while let Some(Ok(message)) = invoked.next().await {
                        let action = message.body().deserialize::<(u32, String)>();
                        if action.is_ok_and(|(id, action)| Some(id) == told && action == SETTINGS) {
                            return Heard::Settings;
                        }
                    }
                    Heard::Gone
                },
            ),
        )
        .await;
        match heard {
            Heard::Locked(now) => known = Some(now),
            Heard::Restarted => {}
            Heard::Settings => {
                let _ = Command::new("gio")
                    .args(["open", "luft-settings:security"])
                    .status()
                    .await;
                continue;
            }
            Heard::Gone => return Ok(()),
        }
        let Some(locked) = known else {
            continue;
        };
        let refused = system
            .call_method(
                Some(USB_PROTECTION),
                USB_PROTECTION_PATH,
                Some(USB_PROTECTION),
                "SetLocked",
                &(locked,),
            )
            .await
            .inspect_err(|error| eprintln!("guard: USB protection wasn't told: {error}"))
            .is_err_and(|error| matches!(&error, zbus::Error::MethodError(name, _, _) if name.as_str() == REFUSED));
        if refused && !locked && told.is_none() {
            told = Some(warn(&session).await?);
        }
    }
}

/// Says once that new devices wait, when USB protection doesn't believe the
/// unlock came from this desktop.
async fn warn(session: &Connection) -> zbus::Result<u32> {
    let hints: HashMap<&str, OwnedVariant> = HashMap::new();
    session
        .call_method(
            Some(NOTIFICATIONS),
            NOTIFICATIONS_PATH,
            Some(NOTIFICATIONS),
            "Notify",
            &(
                "Luft",
                0u32,
                "",
                t!(crate::L10N, "usb-protection-refused-title"),
                t!(crate::L10N, "usb-protection-refused-body"),
                vec![
                    SETTINGS.to_owned(),
                    t!(crate::L10N, "usb-protection-refused-settings"),
                ],
                hints,
                -1i32,
            ),
        )
        .await?
        .body()
        .deserialize()
}
