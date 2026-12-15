use std::collections::HashMap;
use std::path::Path;

use roof_auth::Ways;
use serde_json::{Value, json};
use zbus::{Connection, OwnedObjectPath, OwnedVariant};

const ROOT: u32 = 0;
const ACCOUNTS: &str = "org.freedesktop.Accounts";
const ACCOUNTS_PATH: &str = "/org/freedesktop/Accounts";
const USER: &str = "org.freedesktop.Accounts.User";
const PASSWORD_MODE_NONE: i32 = 2;

/// Who may confirm: the administrators polkit named, with the system
/// administrator only when nobody else may.
pub(super) fn administrators(uids: &[u32]) -> Vec<u32> {
    let people: Vec<u32> = uids.iter().copied().filter(|&uid| uid != ROOT).collect();
    if people.is_empty() {
        vec![ROOT]
    } else {
        people
    }
}

/// An administrator as the prompt shows them: their name and picture, how
/// they sign in, and whether their account has no password to confirm with.
pub(super) async fn describe(system: &Connection, uid: u32) -> Option<Value> {
    let account = account(system, uid)
        .await
        .inspect_err(|error| eprintln!("roof-prompt: couldn't look up account {uid}: {error}"))
        .ok()?;
    let text = |name: &str| {
        account
            .get(name)
            .and_then(|value| String::try_from(value.try_clone().ok()?).ok())
            .filter(|text| !text.is_empty())
    };
    let user = text("UserName")?;
    let icon = text("IconFile").filter(|icon| Path::new(icon).is_file());
    let password_mode = account
        .get("PasswordMode")
        .and_then(|mode| i32::try_from(mode).ok());
    let ways = Ways::of(system, uid).await;
    Some(json!({
        "uid": uid,
        "name": if uid == ROOT { None } else { Some(text("RealName").unwrap_or_else(|| user.clone())) },
        "user": user,
        "icon": icon,
        "ways": ways.list(),
        "passwordless": password_mode == Some(PASSWORD_MODE_NONE),
    }))
}

async fn account(system: &Connection, uid: u32) -> zbus::Result<HashMap<String, OwnedVariant>> {
    let user: OwnedObjectPath = system
        .call_method(
            Some(ACCOUNTS),
            ACCOUNTS_PATH,
            Some(ACCOUNTS),
            "FindUserById",
            &i64::from(uid),
        )
        .await?
        .body()
        .deserialize()?;
    system
        .call_method(
            Some(ACCOUNTS),
            &user,
            Some("org.freedesktop.DBus.Properties"),
            "GetAll",
            &USER,
        )
        .await?
        .body()
        .deserialize()
}
