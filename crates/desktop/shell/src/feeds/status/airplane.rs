use zbus::Connection;

use super::Notifier;
use crate::devices::RADIOS;

pub(crate) async fn watch(session: Connection, notifier: Notifier) -> zbus::Result<()> {
    RADIOS
        .watch(&session, |state| {
            let show = state.flag("HasAirplaneMode") && state.flag("ShouldShowAirplaneMode");
            notifier.publish("radios", show.to_string());
            notifier.publish("airplane", (show && state.flag("AirplaneMode")).to_string());
            let bluetooth = state.flag("BluetoothHasAirplaneMode")
                && !state.flag("BluetoothHardwareAirplaneMode");
            notifier.publish("bluetooth-switch", bluetooth.to_string());
        })
        .await
}
