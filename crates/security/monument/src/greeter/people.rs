use std::collections::HashMap;
use std::path::Path;

use serde_json::{Value, json};
use zbus::{Connection, MatchRule, MessageStream, message::Type};
use zbus::{OwnedObjectPath, OwnedVariant};

use super::state::{Config, Policy};

const ACCOUNTS: &str = "org.freedesktop.Accounts";
const ACCOUNTS_PATH: &str = "/org/freedesktop/Accounts";
const USER: &str = "org.freedesktop.Accounts.User";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";

/// Someone with an account on this computer, as AccountsService knows them.
pub(super) struct Person {
    user: String,
    name: String,
    uid: u32,
    icon: Option<String>,
    session: String,
    language: String,
    signed_in: i64,
    system: bool,
    locked: bool,
}

impl Person {
    fn json(&self) -> Value {
        json!({
            "user": self.user,
            "name": self.name,
            "uid": self.uid,
            "icon": self.icon,
            "session": self.session,
            "language": self.language,
        })
    }
}

/// The people the login screen lists, the one who signed in last, and
/// whether others can sign in by typing their name.
pub(super) fn listed(people: &[Person], config: &Config, policy: &Policy) -> Value {
    let mut shown: Vec<&Person> = people
        .iter()
        .filter(|person| config.show_users && !person.system && !person.locked)
        .filter(|person| policy.kiosk.as_deref() != Some(person.user.as_str()))
        .filter(|person| !config.hidden_users.contains(&person.user))
        .collect();
    shown.sort_by_key(|person| person.name.to_lowercase());
    let last = shown.iter().max_by_key(|person| person.signed_in);
    json!({
        "people": shown.iter().map(|person| person.json()).collect::<Vec<_>>(),
        "chosen": last.map(|person| &person.user),
        "others": !config.show_users || !config.hidden_users.is_empty() || shown.is_empty(),
    })
}

pub(super) async fn list(bus: &Connection) -> zbus::Result<Vec<Person>> {
    let paths: Vec<OwnedObjectPath> = bus
        .call_method(
            Some(ACCOUNTS),
            ACCOUNTS_PATH,
            Some(ACCOUNTS),
            "ListCachedUsers",
            &(),
        )
        .await?
        .body()
        .deserialize()?;
    let mut people = Vec::with_capacity(paths.len());
    for path in paths {
        let properties: HashMap<String, OwnedVariant> = bus
            .call_method(Some(ACCOUNTS), &path, Some(PROPERTIES), "GetAll", &(USER,))
            .await?
            .body()
            .deserialize()?;
        people.extend(person(&properties));
    }
    Ok(people)
}

fn person(properties: &HashMap<String, OwnedVariant>) -> Option<Person> {
    let text = |key: &str| {
        properties
            .get(key)
            .and_then(|value| String::try_from(value.clone()).ok())
            .unwrap_or_default()
    };
    let flag = |key: &str| {
        properties
            .get(key)
            .and_then(|value| bool::try_from(value).ok())
            .unwrap_or(false)
    };
    let user = text("UserName");
    if user.is_empty() {
        return None;
    }
    let real_name = text("RealName");
    let icon = text("IconFile");
    Some(Person {
        name: if real_name.is_empty() {
            user.clone()
        } else {
            real_name
        },
        uid: u32::try_from(
            properties
                .get("Uid")
                .and_then(|value| u64::try_from(value).ok())?,
        )
        .ok()?,
        icon: Path::new(&icon).is_file().then_some(icon),
        session: text("Session"),
        language: text("Language"),
        signed_in: properties
            .get("LoginTime")
            .and_then(|value| i64::try_from(value).ok())
            .unwrap_or(0),
        system: flag("SystemAccount"),
        locked: flag("Locked"),
        user,
    })
}

/// Hears accounts come, go or change, so the list can be read again.
pub(super) async fn changes(bus: &Connection) -> zbus::Result<MessageStream> {
    let rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(ACCOUNTS)
        .build()?;
    MessageStream::for_match_rule(rule, bus, None).await
}
