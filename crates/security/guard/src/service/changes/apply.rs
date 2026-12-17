use super::catalogue::{Batch, Change, ReportsProxy, proxy};
use super::{
    Error, Record,
    keys::{self, Key},
};
use std::collections::BTreeSet;
use zbus::{Connection, OwnedVariant, Variant, proxy::MethodFlags};

fn text(s: &str) -> OwnedVariant {
    OwnedVariant::try_from(Variant::from(s)).expect("text is a D-Bus value")
}

fn explanation(error: zbus::Error) -> String {
    match error {
        zbus::Error::MethodError(_, Some(message), _) => message,
        other => other.to_string(),
    }
}

async fn system(batch: &Batch, previous: &mut Vec<Record>) -> Result<(), String> {
    let Some(bus) = &batch.system else {
        return Ok(());
    };
    let sent: Vec<_> = batch
        .changes
        .iter()
        .filter_map(|change| {
            change
                .setting
                .system
                .as_deref()
                .map(|name| (name, &change.sent))
        })
        .collect();
    let service = proxy(bus).await.map_err(explanation)?;
    let (old, error): (Vec<(String, OwnedVariant)>, String) = service
        .call_with_flags("Apply", MethodFlags::ALLOW_INTERACTIVE_AUTH, &(sent,))
        .await
        .map_err(explanation)?
        .ok_or_else(|| i18n::t!(crate::L10N, "changes-error-service"))?;
    for (name, value) in old {
        let change = batch
            .changes
            .iter()
            .find(|c| c.setting.system.as_deref() == Some(&name))
            .ok_or_else(|| i18n::t!(crate::L10N, "changes-error-extra", setting = name))?;
        previous.push(Record::from([
            ("setting".into(), text(&change.setting.id)),
            ("value".into(), value),
        ]));
    }
    if error.is_empty() { Ok(()) } else { Err(error) }
}

fn write(change: &Change, previous: &mut Vec<Record>) -> Result<(), Error> {
    let setting = change.setting;
    let writes = keys::writes(setting, &change.value)?;
    let names: BTreeSet<&str> = setting
        .key
        .as_deref()
        .into_iter()
        .chain(
            setting
                .options
                .iter()
                .flat_map(|o| o.set.keys().map(String::as_str)),
        )
        .collect();
    let mut restore = vec![];
    for name in names {
        let key = Key::open(name)?;
        let mut record = Record::from([
            ("setting".into(), text(&setting.id)),
            ("key".into(), text(name)),
        ]);
        if let Some(own) = key.previous() {
            record.insert("own".into(), text(&own));
        }
        restore.push(record);
    }
    for (name, value) in writes {
        Key::open(name)?.write(value)?;
        previous.append(&mut restore);
    }
    Ok(())
}

async fn reports(
    bus: &Connection,
    change: &Change,
    previous: &mut Vec<Record>,
) -> zbus::Result<()> {
    let proxy = ReportsProxy::new(bus).await?;
    let old = proxy.choice().await?;
    proxy
        .set_choice(change.value.as_str().expect("validated choice"))
        .await?;
    previous.push(Record::from([
        ("setting".into(), text(&change.setting.id)),
        ("value".into(), text(&old)),
    ]));
    Ok(())
}

pub(super) async fn reviewed(
    bus: &Connection,
    batch: Batch,
    previous: &mut Vec<Record>,
) -> Result<(), String> {
    system(&batch, previous).await?;
    let mut personal = Vec::new();
    for change in batch.changes {
        if change.setting.service.is_some() {
            reports(bus, &change, previous).await.map_err(explanation)?;
        } else if change.setting.system.is_none() {
            personal.push(change);
        }
    }
    if personal.is_empty() {
        return Ok(());
    }
    let (result, mut saved) = blocking::unblock(move || {
        let mut saved = Vec::new();
        let result = personal
            .iter()
            .try_for_each(|change| write(change, &mut saved));
        gio::Settings::sync();
        (result, saved)
    })
    .await;
    previous.append(&mut saved);
    result.map_err(|e| e.to_string())
}
