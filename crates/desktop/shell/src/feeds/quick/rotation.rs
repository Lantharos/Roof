use feeds::Notifier;
use status::bus::{changes, owner, property};
use status::signals::Signals;
use zbus::Connection;

const SENSORS: &str = "net.hadess.SensorProxy";
const PATH: &str = "/net/hadess/SensorProxy";

pub(super) async fn follow(connection: Connection, notifier: Notifier) -> zbus::Result<()> {
    let rules = [changes(SENSORS)?, owner(SENSORS)?];
    let mut signals = Signals::follow(&connection, rules).await?;
    loop {
        let present = signals
            .during(property::<bool>(
                &connection,
                SENSORS,
                PATH,
                SENSORS,
                "HasAccelerometer",
            ))
            .await
            .unwrap_or(false);
        notifier.publish("accelerometer", present.to_string());
        signals.changed().await?;
    }
}
