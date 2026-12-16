use async_lock::OnceCell;
use zbus::Connection;

use super::screen::property;

const GREETER: &str = "com.lantharos.Greeter1";
const GREETER_PATH: &str = "/com/lantharos/Greeter1";
const SWITCH: &str = "DeveloperTools";

static SYSTEM: OnceCell<Connection> = OnceCell::new();

async fn read(system: &Connection) -> zbus::Result<bool> {
    property(system, GREETER, GREETER_PATH, GREETER, SWITCH).await
}

/// Whether the person turned developer tools on in Settings.
pub(crate) async fn turned_on() -> bool {
    let answer = match SYSTEM.get_or_try_init(Connection::system).await {
        Ok(system) => read(system).await,
        Err(error) => Err(error),
    };
    answer
        .inspect_err(|error| eprintln!("peek: can't tell whether developer tools are on: {error}"))
        .unwrap_or(false)
}
