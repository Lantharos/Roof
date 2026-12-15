use zbus::Connection;

const SESSION_MANAGER: &str = "org.gnome.SessionManager";
const SESSION_MANAGER_PATH: &str = "/org/gnome/SessionManager";
const CONFIRM: u32 = 0;

#[derive(Clone, Copy, Debug)]
pub(crate) enum Ending {
    Logout,
    Restart,
    PowerOff,
    PowerOptions,
}

pub(super) async fn ask(session: &Connection, ending: Ending) {
    let call = |method: &'static str| {
        session.call_method(
            Some(SESSION_MANAGER),
            SESSION_MANAGER_PATH,
            Some(SESSION_MANAGER),
            method,
            &(),
        )
    };
    let asked = match ending {
        Ending::Logout => {
            session
                .call_method(
                    Some(SESSION_MANAGER),
                    SESSION_MANAGER_PATH,
                    Some(SESSION_MANAGER),
                    "Logout",
                    &(CONFIRM,),
                )
                .await
        }
        Ending::Restart => call("Reboot").await,
        Ending::PowerOff => call("Shutdown").await,
        Ending::PowerOptions => call("ShowPowerOptions").await,
    };
    if let Err(error) = asked {
        eprintln!("roof-osd: the session manager wasn't asked to {ending:?}: {error}");
    }
}
