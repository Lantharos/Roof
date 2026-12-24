use std::thread;
use std::time::Duration;

use futures_lite::{FutureExt, StreamExt};
use luft_daylight::Coordinates;
use zbus::fdo::PropertiesChanged;
use zbus::message::Type;
use zbus::{Connection, MatchRule, MessageStream, OwnedObjectPath};

use crate::inbox::{Message, Messages};

const GEOCLUE: &str = "org.freedesktop.GeoClue2";
const GEOCLUE_MANAGER: &str = "/org/freedesktop/GeoClue2/Manager";
const CLIENT: &str = "org.freedesktop.GeoClue2.Client";
const LOCATION: &str = "org.freedesktop.GeoClue2.Location";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";
const DESKTOP_ID: &str = "com.lantharos.Settings.Daylight";
const CITY_ACCURACY: u32 = 4;
const LOCATE_TIMEOUT: Duration = Duration::from_secs(60);
const LOGIN: &str = "org.freedesktop.login1";
const LOGIN_MANAGER: &str = "org.freedesktop.login1.Manager";

pub(crate) fn follow_clock(system: Connection, messages: Messages) {
    on_thread("clock", async move {
        let rule = MatchRule::builder()
            .msg_type(Type::Signal)
            .sender(LOGIN)
            .interface(LOGIN_MANAGER)
            .member("PrepareForSleep")
            .build()?;
        let resumes = MessageStream::for_match_rule(rule, &system, None).await?;
        let timezone = MatchRule::builder()
            .msg_type(Type::Signal)
            .sender("org.freedesktop.timedate1")
            .interface(PROPERTIES)
            .path("/org/freedesktop/timedate1")
            .member("PropertiesChanged")
            .build()?;
        let changes = MessageStream::for_match_rule(timezone, &system, None).await?;
        let mut signals = futures_lite::stream::or(resumes, changes);
        while let Some(signal) = signals.next().await {
            let signal = signal?;
            if let Some(signal) = PropertiesChanged::from_message(signal.clone()) {
                let args = signal.args()?;
                if args.changed_properties.contains_key("Timezone")
                    || args.invalidated_properties.contains(&"Timezone")
                {
                    messages.send(Message::TimeZoneChanged);
                }
            } else if signal.body().deserialize::<bool>() == Ok(false) {
                messages.send(Message::Resumed);
            }
        }
        Ok(())
    });
}

pub(crate) fn locate(system: Connection, messages: Messages) {
    on_thread("location", async move {
        let client = system
            .call_method(
                Some(GEOCLUE),
                GEOCLUE_MANAGER,
                Some("org.freedesktop.GeoClue2.Manager"),
                "CreateClient",
                &(),
            )
            .await?
            .body()
            .deserialize::<OwnedObjectPath>()?;
        let located = locate_with(&system, &client).await;
        system
            .call_method(
                Some(GEOCLUE),
                GEOCLUE_MANAGER,
                Some("org.freedesktop.GeoClue2.Manager"),
                "DeleteClient",
                &(&client,),
            )
            .await?;
        messages.send(Message::Located(located?));
        Ok(())
    });
}

async fn locate_with(system: &Connection, client: &OwnedObjectPath) -> zbus::Result<Coordinates> {
    let set = async |name: &str, value: zbus::Variant<'_>| {
        system
            .call_method(
                Some(GEOCLUE),
                client,
                Some(PROPERTIES),
                "Set",
                &(CLIENT, name, value),
            )
            .await
    };
    set("DesktopId", DESKTOP_ID.into()).await?;
    set("RequestedAccuracyLevel", CITY_ACCURACY.into()).await?;
    let rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(GEOCLUE)
        .interface(CLIENT)
        .member("LocationUpdated")
        .path(client.as_ref())
        .build()?;
    let mut updates = MessageStream::for_match_rule(rule, system, None).await?;
    system
        .call_method(Some(GEOCLUE), client, Some(CLIENT), "Start", &())
        .await?;
    let update = async { updates.next().await.transpose() }
        .or(async {
            async_io::Timer::after(LOCATE_TIMEOUT).await;
            Ok(None)
        })
        .await;
    system
        .call_method(Some(GEOCLUE), client, Some(CLIENT), "Stop", &())
        .await?;
    let update =
        update?.ok_or_else(|| zbus::Error::Failure("the location didn't arrive in time".into()))?;
    let (_, location): (OwnedObjectPath, OwnedObjectPath) = update.body().deserialize()?;
    let coordinate = async |name: &str| -> zbus::Result<f64> {
        let value: zbus::OwnedVariant = system
            .call_method(
                Some(GEOCLUE),
                &location,
                Some(PROPERTIES),
                "Get",
                &(LOCATION, name),
            )
            .await?
            .body()
            .deserialize()?;
        f64::try_from(value)
    };
    Coordinates::known((
        coordinate("Latitude").await?,
        coordinate("Longitude").await?,
    ))
    .ok_or_else(|| zbus::Error::Failure("the location is out of range".into()))
}

fn on_thread(name: &'static str, work: impl Future<Output = zbus::Result<()>> + Send + 'static) {
    thread::Builder::new()
        .name(format!("daylight-{name}"))
        .spawn(move || {
            if let Err(error) = zbus::block_on(work) {
                eprintln!("daylight: the {name} can't be followed: {error}");
            }
        })
        .expect("threads start");
}
