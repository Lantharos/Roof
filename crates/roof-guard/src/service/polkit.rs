use std::collections::HashMap;
use std::env;
use std::sync::Arc;

use serde_json::json;
use zbus::fdo::DBusProxy;
use zbus::message::Header;
use zbus::names::BusName;
use zbus::{Connection, DBusError, connection, interface};
use zbus::{OwnedObjectPath, OwnedVariant, Variant};

use super::showing::Showing;

const PATH: &str = "/com/lantharos/Roof/PolkitAgent";
const AUTHORITY: &str = "org.freedesktop.PolicyKit1";
const AUTHORITY_PATH: &str = "/org/freedesktop/PolicyKit1/Authority";
const LOGIN: &str = "org.freedesktop.login1";
const LOGIN_PATH: &str = "/org/freedesktop/login1";
const ROOT: u32 = 0;
const SUBJECT_PID: &str = "polkit.subject-pid";

#[derive(DBusError, Debug)]
#[zbus(prefix = "org.freedesktop.PolicyKit1.Error")]
enum Refusal {
    #[zbus(error)]
    ZBus(zbus::Error),
    Cancelled(String),
    NotAuthorized(String),
}

struct Agent(Arc<Showing>);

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
        refuse_all_but_polkit(&header, connection).await?;
        let asked = json!({
            "action": action_id,
            "message": message,
            "icon": icon_name,
            "subject": details.get(SUBJECT_PID).and_then(|pid| pid.parse::<u32>().ok()),
            "cookie": cookie,
            "uids": uids(&identities),
        });
        let answered = self
            .0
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
        refuse_all_but_polkit(&header, connection).await?;
        self.0.cancel(&cookie);
        Ok(())
    }
}

/// Lets only polkit itself through: the owner of its name, running as root
/// outside development builds, which test against a stand-in on a private bus.
async fn refuse_all_but_polkit(
    header: &Header<'_>,
    connection: &Connection,
) -> Result<(), Refusal> {
    let refused = || Refusal::NotAuthorized("Only polkit asks for confirmation".into());
    let sender = header.sender().ok_or_else(refused)?;
    let bus = DBusProxy::new(connection).await?;
    let owner = bus
        .get_name_owner(BusName::try_from(AUTHORITY)?)
        .await
        .map_err(|_| refused())?;
    let uid = bus
        .get_connection_unix_user(BusName::Unique(sender.to_owned()))
        .await
        .map_err(|_| refused())?;
    let trusted = uid == ROOT || cfg!(debug_assertions);
    if owner.as_str() == sender.as_str() && trusted {
        Ok(())
    } else {
        Err(refused())
    }
}

/// Becomes polkit's agent for the session on the screen of the account Roof
/// runs as, so changes that need an administrator ask through Roof.
pub(crate) async fn register(showing: Arc<Showing>) -> zbus::Result<Connection> {
    let system = connection::Builder::system()
        .serve_at(PATH, Agent(showing))
        .build()
        .await?;
    let session = displayed_session(&system).await?;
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
    Ok(system)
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
