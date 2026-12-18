mod people;
pub(crate) mod subject;

use adler::Feed;
use auth::{Conversation, Fingerprint, PolkitHelper};
use serde_json::{Value, json};
use zbus::Connection;

pub(crate) struct Read {
    pub(crate) shown: Value,
    pub(crate) feeds: Vec<Box<dyn Feed>>,
    pub(crate) stop: Box<dyn FnOnce()>,
}

/// Asks an administrator to allow a change polkit holds back, from the
/// request the guard writes first on standard input. The prompt runs polkit's
/// helper itself, so what is typed never leaves it.
pub(crate) fn read() -> Option<Read> {
    let written = crate::prompt::read_line()?;
    let asked: Value = serde_json::from_str(&written).ok()?;
    let cookie = asked["cookie"].as_str()?.to_owned();
    let uids: Vec<u32> = asked["uids"]
        .as_array()?
        .iter()
        .filter_map(|uid| u32::try_from(uid.as_u64()?).ok())
        .collect();
    let me = rustix::process::getuid().as_raw();
    let administrators = people::administrators(&uids);
    let people: Vec<Value> = zbus::block_on(async {
        let system = Connection::system().await.ok()?;
        let mut people = Vec::new();
        for &uid in &administrators {
            people.extend(people::describe(&system, uid).await);
        }
        Some(people)
    })?;
    let chosen = if uids.contains(&me) {
        people.iter().find(|person| person["uid"] == me).cloned()
    } else {
        people.first().cloned()
    }
    .or_else(|| people.first().cloned())?;
    let user = chosen["user"].as_str()?.to_owned();
    let uid = chosen["uid"].as_u64()? as u32;
    let shown = json!({
        "kind": "polkit",
        "message": asked["message"],
        "icon": asked["icon"],
        "launchers": asked["subject"].as_u64().map(|pid| subject::launchers(pid as u32)).unwrap_or_default(),
        "people": if uids.contains(&me) { vec![chosen.clone()] } else { people },
        "chosen": uid,
        "choosing": !uids.contains(&me),
    });
    let reader_cookie = cookie.clone();
    let fingerprint = Fingerprint::start(Some((user.clone(), uid)), move || {
        PolkitHelper::new(reader_cookie.clone())
    })
    .ok()?;
    let stop_fingerprint = fingerprint.stopper();
    let conversation =
        Conversation::start("confirm", Some(user), PolkitHelper::new(cookie)).ok()?;
    let halt_conversation = conversation.halt();
    let feeds: Vec<Box<dyn Feed>> = vec![Box::new(fingerprint), Box::new(conversation)];
    let stop: Box<dyn FnOnce()> = Box::new(move || {
        stop_fingerprint();
        halt_conversation.stop();
    });
    Some(Read { shown, feeds, stop })
}
