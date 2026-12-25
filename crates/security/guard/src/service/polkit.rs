use std::collections::HashMap;
use std::env;
use std::sync::Arc;

use serde_json::json;
use zbus::message::Header;
use zbus::{Connection, DBusError, connection, interface};
use zbus::{OwnedObjectPath, OwnedVariant, Variant};

use super::showing::Showing;

const PATH: &str = "/com/lantharos/Roof/PolkitAgent";
const AUTHORITY: &str = "org.freedesktop.PolicyKit1";
const AUTHORITY_PATH: &str = "/org/freedesktop/PolicyKit1/Authority";
const LOGIN: &str = "org.freedesktop.login1";
const LOGIN_PATH: &str = "/org/freedesktop/login1";
const SUBJECT_PID: &str = "polkit.subject-pid";

#[derive(DBusError, Debug)]
#[zbus(prefix = "org.freedesktop.PolicyKit1.Error")]
enum Refusal {
    #[zbus(error)]
    ZBus(zbus::Error),
    Cancelled(String),
    NotAuthorized(String),
}

struct Agent {
    showing: Arc<Showing>,
    authority_uid: u32,
}

fn uids(identities: &[(String, HashMap<String, OwnedVariant>)]) -> Vec<u32> {
    identities
        .iter()
        .filter(|(kind, _)| kind == "unix-user")
        .filter_map(|(_, details)| u32::try_from(details.get("uid")?).ok())
        .collect()
}

#[interface(name = "org.freedesktop.PolicyKit1.AuthenticationAgent")]
impl Agent {
    #[allow(clippy::too_many_arguments)]
    async fn begin_authentication(
        &self,
        action_id: String,
        message: String,
        icon_name: String,
        details: HashMap<String, String>,
        cookie: String,
        identities: Vec<(String, HashMap<String, OwnedVariant>)>,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<(), Refusal> {
        super::require_owner(AUTHORITY, self.authority_uid, &header, connection)
            .await
            .map_err(|_| Refusal::NotAuthorized("Only polkit asks for confirmation".into()))?;
        let asked = json!({
            "action": action_id,
            "message": message,
            "icon": icon_name,
            "subject": details.get(SUBJECT_PID).and_then(|pid| pid.parse::<u32>().ok()),
            "cookie": cookie,
            "uids": uids(&identities),
        });
        let answered = self
            .showing
            .show(&cookie, &["polkit"], Some(&asked))
            .await
            .map_err(|error| Refusal::Cancelled(error.to_string()))?;
        if answered["confirmed"] == true {
            Ok(())
        } else {
            Err(Refusal::Cancelled("The prompt was dismissed".into()))
        }
    }

    async fn cancel_authentication(
        &self,
        cookie: String,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<(), Refusal> {
        super::require_owner(AUTHORITY, self.authority_uid, &header, connection)
            .await
            .map_err(|_| Refusal::NotAuthorized("Only polkit asks for confirmation".into()))?;
        self.showing.cancel(&cookie);
        Ok(())
    }
}

/// Serves polkit's agent on a system bus connection of its own, so changes
/// that need an administrator ask through Roof.
pub(crate) async fn serve(showing: Arc<Showing>) -> zbus::Result<Connection> {
    let authority_uid = nix::unistd::User::from_name("polkitd")
        .map_err(std::io::Error::from)?
        .ok_or_else(|| std::io::Error::from(std::io::ErrorKind::NotFound))?
        .uid
        .as_raw();
    connection::Builder::system()
        .serve_at(
            PATH,
            Agent {
                showing,
                authority_uid,
            },
        )
        .build()
        .await
}

/// Keeps the agent registered with polkit, which forgets it when it restarts.
pub(crate) async fn follow(system: Connection) {
    let registered = async {
        let mut owners = super::Owners::follow(&system, AUTHORITY).await?;
        loop {
            if let Err(error) = register(&system).await {
                eprintln!("guard: polkit doesn't take the guard as its agent: {error}");
            }
            if owners.next().await.is_none() {
                return zbus::Result::Ok(());
            }
        }
    };
    if let Err(error) = registered.await {
        eprintln!("guard: polkit isn't followed: {error}");
    }
}

/// Becomes the agent for the session on the screen of the account Roof runs as.
async fn register(system: &Connection) -> zbus::Result<()> {
    let session = displayed_session(system).await?;
    let subject = (
        "unix-session",
        HashMap::from([("session-id", Variant::from(session))]),
    );
    system
        .call_method(
            Some(AUTHORITY),
            AUTHORITY_PATH,
            Some("org.freedesktop.PolicyKit1.Authority"),
            "RegisterAuthenticationAgent",
            &(subject, locale(), PATH),
        )
        .await?;
    Ok(())
}

async fn displayed_session(system: &Connection) -> zbus::Result<String> {
    let user: OwnedObjectPath = system
        .call_method(
            Some(LOGIN),
            LOGIN_PATH,
            Some("org.freedesktop.login1.Manager"),
            "GetUser",
            &rustix::process::getuid().as_raw(),
        )
        .await?
        .body()
        .deserialize()?;
    let display: OwnedVariant = system
        .call_method(
            Some(LOGIN),
            &user,
            Some("org.freedesktop.DBus.Properties"),
            "Get",
            &("org.freedesktop.login1.User", "Display"),
        )
        .await?
        .body()
        .deserialize()?;
    let (session, _): (String, OwnedObjectPath) = display.try_into()?;
    if session.is_empty() {
        return Err(zbus::Error::Failure(
            "this account has no session on a screen".into(),
        ));
    }
    Ok(session)
}

fn locale() -> String {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .into_iter()
        .find_map(|name| env::var(name).ok().filter(|value| !value.is_empty()))
        .unwrap_or_else(|| "C".into())
}
