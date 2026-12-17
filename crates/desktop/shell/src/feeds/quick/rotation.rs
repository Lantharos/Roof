use feeds::Notifier;
use futures_lite::{StreamExt, stream};
use status::bus::{changes, property};
use zbus::{Connection, MatchRule, MessageStream, message::Type};

const SENSORS: &str = "net.hadess.SensorProxy";
const PATH: &str = "/net/hadess/SensorProxy";

pub(super) async fn follow(connection: Connection, notifier: Notifier) -> zbus::Result<()> {
    let owner = MatchRule::builder()
        .msg_type(Type::Signal)
        .member("NameOwnerChanged")
        .arg(0, SENSORS)
        .build()?;
    let mut messages = stream::or(
        changes(&connection, SENSORS).await?,
        MessageStream::for_match_rule(owner, &connection, None).await?,
    );
    loop {
        let present = property::<bool>(&connection, SENSORS, PATH, SENSORS, "HasAccelerometer")
            .await
            .unwrap_or(false);
        notifier.publish("accelerometer", present.to_string());
        if messages.next().await.is_none() {
            return Ok(());
        }
    }
}
