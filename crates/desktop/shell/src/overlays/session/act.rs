use zbus::Proxy;
use zbus::proxy::MethodFlags;

use super::Choice;
use super::gather::{
    Buses, LOGIN, LOGIN_MANAGER, LOGIN_PATH, SESSION_MANAGER, SESSION_MANAGER_PATH, call,
};
use super::update::{UPDATER, UPDATER_PATH};

const BOOT_MENU_TIMEOUT: u64 = 60_000_000;

pub(super) async fn carry_out(buses: &Buses, choice: Choice) -> String {
    match choice {
        Choice::Cancel => "Canceled".into(),
        Choice::Suspend => {
            if let Some(bus) = &buses.session {
                let _: Option<()> = call(
                    bus,
                    SESSION_MANAGER,
                    SESSION_MANAGER_PATH,
                    SESSION_MANAGER,
                    "Suspend",
                    &(),
                )
                .await;
            }
            "Closed".into()
        }
        Choice::Confirm {
            signal,
            install,
            boot_options,
        } => {
            if let Some(bus) = &buses.session {
                let _: Option<()> = call(
                    bus,
                    "com.lantharos.Kestrel",
                    "/com/lantharos/Kestrel/OpenWindows",
                    "com.lantharos.Kestrel.OpenWindows",
                    "SaveSession",
                    &(install,),
                )
                .await;
            }
            if boot_options && let Some(bus) = &buses.system {
                let _: Option<()> = call(
                    bus,
                    LOGIN,
                    LOGIN_PATH,
                    LOGIN_MANAGER,
                    "SetRebootToBootLoaderMenu",
                    &(BOOT_MENU_TIMEOUT,),
                )
                .await;
            }
            signal
        }
    }
}

/// Installs the update that's ready, which asks for a password where the
/// computer's rules want one, and says whether it's installed.
pub(super) async fn install_update(buses: &Buses) -> bool {
    let Some(bus) = &buses.system else {
        return false;
    };
    let applied = async {
        Proxy::new(bus, UPDATER, UPDATER_PATH, UPDATER)
            .await?
            .call_with_flags::<_, _, ()>("Apply", MethodFlags::ALLOW_INTERACTIVE_AUTH, &())
            .await
    };
    applied
        .await
        .inspect_err(|error| eprintln!("shell: the update wasn't installed: {error}"))
        .is_ok()
}
