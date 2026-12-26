use feeds::Notifier;
use status::bus::{Signals, changes, owner, property};
use zbus::Connection;

const SENSORS: &str = "net.hadess.SensorProxy";
const PATH: &str = "/net/hadess/SensorProxy";

pub(super) async fn follow(connection: Connection, notifier: Notifier) -> zbus::Result<()> {
    let rules = [changes(SENSORS, PATH)?, owner(SENSORS)?];
    let signals = Signals::follow(&connection, rules).await?;
    loop {
        let present = property::<bool>(&connection, SENSORS, PATH, SENSORS, "HasAccelerometer")
            .await
            .unwrap_or(false);
        notifier.publish("accelerometer", present.to_string());
        signals.changed().await?;
    }
}
