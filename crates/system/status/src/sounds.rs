use zbus::Connection;

use crate::bus;

const NAME: &str = "com.lantharos.Roof.Sounds";
const PATH: &str = "/com/lantharos/Roof/Sounds";

pub const NOTE: &str = "dialog-information";

/// Asks the shell to play a sound of the theme, if its kind is on.
pub async fn play(session: &Connection, sound: &str) {
    bus::tell(session, NAME, PATH, NAME, "Play", &(sound,)).await;
}
