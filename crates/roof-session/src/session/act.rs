use zbus::Proxy;
use zbus::proxy::MethodFlags;

use super::gather::{Buses, LOGIN, LOGIN_MANAGER, LOGIN_PATH, call};
use super::{Choice, Ending};

const SESSION_MANAGER: &str = "org.gnome.SessionManager";
const SESSION_MANAGER_PATH: &str = "/org/gnome/SessionManager";
const UPDATER: &str = "com.lantharos.Updater1";
const UPDATER_PATH: &str = "/com/lantharos/Updater1";
const AWAKE_REASON: &str = "Counting down to power off, restart or sign out";
const INHIBIT_IDLE: u32 = 8;
const NO_CONFIRMATION: u32 = 1;
const BOOT_MENU_TIMEOUT: u64 = 60_000_000;

pub(super) async fn keep_awake(buses: &Buses) -> Option<u32> {
    let bus = buses.session.as_ref()?;
    let (cookie,): (u32,) = call(
        bus,
        SESSION_MANAGER,
        SESSION_MANAGER_PATH,
        SESSION_MANAGER,
        "Inhibit",
        &("com.lantharos.Roof", 0u32, AWAKE_REASON, INHIBIT_IDLE),
    )
    .await?;
    Some(cookie)
}

pub(super) async fn end(buses: &Buses, choice: Choice) {
    if choice.install
        && let Some(bus) = &buses.system
        && let Ok(updater) = Proxy::new(bus, UPDATER, UPDATER_PATH, UPDATER).await
    {
        let _ = updater
            .call_with_flags::<_, _, ()>("Apply", MethodFlags::ALLOW_INTERACTIVE_AUTH, &())
            .await;
    }
    if choice.boot_options
        && let Some(bus) = &buses.system
    {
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
    let Some(bus) = &buses.session else {
        return;
    };
    let ask = async |method: &str| {
        let _: Option<()> = call(
            bus,
            SESSION_MANAGER,
            SESSION_MANAGER_PATH,
            SESSION_MANAGER,
            method,
            &(),
        )
        .await;
    };
    match choice.ending {
        Ending::Logout => {
            let _: Option<()> = call(
                bus,
                SESSION_MANAGER,
                SESSION_MANAGER_PATH,
                SESSION_MANAGER,
                "Logout",
                &(NO_CONFIRMATION,),
            )
            .await;
        }
        Ending::Shutdown => ask("RequestShutdown").await,
        Ending::Restart => ask("RequestReboot").await,
    }
}
