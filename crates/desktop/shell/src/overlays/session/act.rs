use i18n::t;
use zbus::Proxy;
use zbus::proxy::MethodFlags;

use super::Choice;
use super::gather::{
    Buses, LOGIN, LOGIN_MANAGER, LOGIN_PATH, SESSION_MANAGER, SESSION_MANAGER_PATH, call,
};

const UPDATER: &str = "com.lantharos.Updater1";
const UPDATER_PATH: &str = "/com/lantharos/Updater1";
const INHIBIT_IDLE: u32 = 8;
const BOOT_MENU_TIMEOUT: u64 = 60_000_000;

pub(super) async fn keep_awake(buses: &Buses) -> Option<u32> {
    let bus = buses.session.as_ref()?;
    let (cookie,): (u32,) = call(
        bus,
        SESSION_MANAGER,
        SESSION_MANAGER_PATH,
        SESSION_MANAGER,
        "Inhibit",
        &(
            "com.lantharos.Roof",
            0u32,
            t!(crate::L10N, "end-session-awake-reason"),
            INHIBIT_IDLE,
        ),
    )
    .await?;
    Some(cookie)
}

pub(super) async fn let_sleep(buses: &Buses, cookie: u32) {
    if let Some(bus) = &buses.session {
        let _: Option<()> = call(
            bus,
            SESSION_MANAGER,
            SESSION_MANAGER_PATH,
            SESSION_MANAGER,
            "Uninhibit",
            &(cookie,),
        )
        .await;
    }
}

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
            if install {
                install_update(buses).await;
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

async fn install_update(buses: &Buses) {
    let Some(bus) = &buses.system else {
        return;
    };
    let applied = match Proxy::new(bus, UPDATER, UPDATER_PATH, UPDATER).await {
        Ok(updater) => updater
            .call_with_flags::<_, _, ()>("Apply", MethodFlags::ALLOW_INTERACTIVE_AUTH, &())
            .await
            .map(drop),
        Err(error) => Err(error),
    };
    if let Err(error) = applied {
        eprintln!("shell: the update wasn't installed: {error}");
    }
}
