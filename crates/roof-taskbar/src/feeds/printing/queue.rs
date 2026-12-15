use std::collections::{BTreeSet, HashMap, VecDeque};

use serde_json::{Map, Value, json};
use zbus::{Connection, Message, OwnedValue};

use super::{INTERFACE, NAME, PATH};

const PENDING: i32 = 3;
const PROCESSING: i32 = 5;
const STOPPED: i32 = 6;

type Dict = HashMap<String, OwnedValue>;
type Marker = (String, i32, String);

pub(super) struct Finished(Value);

impl Finished {
    pub(super) fn read(message: &Message, serial: &mut u64) -> Option<Self> {
        if message.header().member()?.as_str() != "JobFinished" {
            return None;
        }
        let (id, printer, name, state) = message
            .body()
            .deserialize::<(u32, String, String, u32)>()
            .ok()?;
        *serial += 1;
        Some(Self(
            json!({ "serial": *serial, "id": id, "printer": printer, "name": name, "state": state }),
        ))
    }

    pub(super) fn json(&self) -> &Value {
        &self.0
    }

    fn printer(&self) -> &str {
        self.0["printer"].as_str().unwrap_or_default()
    }
}

pub(super) struct Queue {
    pub(super) jobs: Vec<Value>,
    pub(super) statuses: Map<String, Value>,
}

impl Queue {
    pub(super) async fn read(
        connection: &Connection,
        finished: &VecDeque<Finished>,
    ) -> Option<Self> {
        let reply = call(connection, "Jobs", &()).await?;
        let mut jobs: Vec<Dict> = reply.body().deserialize().ok()?;
        jobs.retain(|job| {
            flag(job, "mine") && [PENDING, PROCESSING, STOPPED].contains(&number(job, "state"))
        });
        jobs.sort_by_key(|job| {
            (
                !matches!(number(job, "state"), PROCESSING | STOPPED),
                number(job, "id"),
            )
        });
        let printers: BTreeSet<String> = jobs
            .iter()
            .map(|job| text(job, "printer"))
            .chain(finished.iter().map(|event| event.printer().to_owned()))
            .collect();
        let mut statuses = Map::new();
        for printer in printers {
            if let Some(status) = status(connection, &printer).await {
                statuses.insert(printer, status);
            }
        }
        let jobs = jobs
            .iter()
            .map(|job| {
                json!({
                    "id": number(job, "id"),
                    "printer": text(job, "printer"),
                    "name": text(job, "name"),
                    "state": number(job, "state"),
                    "printed": number(job, "printed"),
                    "pages": number(job, "pages"),
                })
            })
            .collect();
        Some(Self { jobs, statuses })
    }
}

async fn status(connection: &Connection, printer: &str) -> Option<Value> {
    let reply = call(connection, "Status", &(printer,)).await?;
    let mut status: Dict = reply.body().deserialize().ok()?;
    let markers = status
        .remove("markers")
        .and_then(|value| Vec::<Marker>::try_from(value).ok())
        .unwrap_or_default();
    let reasons = status
        .remove("reasons")
        .and_then(|value| Vec::<String>::try_from(value).ok())
        .unwrap_or_default();
    let markers: Vec<Value> = markers
        .into_iter()
        .map(|(name, level, colors)| json!({ "name": name, "level": level, "colors": colors_of(&colors) }))
        .collect();
    Some(
        json!({ "description": text(&status, "description"), "markers": markers, "reasons": reasons }),
    )
}

fn colors_of(colors: &str) -> Vec<&str> {
    colors
        .match_indices('#')
        .filter_map(|(at, _)| colors.get(at..at + 7))
        .filter(|color| color[1..].chars().all(|digit| digit.is_ascii_hexdigit()))
        .collect()
}

async fn call<B>(connection: &Connection, method: &str, body: &B) -> Option<Message>
where
    B: serde::Serialize + zbus::zvariant::DynamicType,
{
    connection
        .call_method(Some(NAME), PATH, Some(INTERFACE), method, body)
        .await
        .ok()
}

fn number(dict: &Dict, key: &str) -> i32 {
    dict.get(key)
        .and_then(|value| match **value {
            zbus::zvariant::Value::I32(number) => Some(number),
            zbus::zvariant::Value::U32(number) => i32::try_from(number).ok(),
            _ => None,
        })
        .unwrap_or_default()
}

fn text(dict: &Dict, key: &str) -> String {
    dict.get(key)
        .and_then(|value| String::try_from(value.clone()).ok())
        .unwrap_or_default()
}

fn flag(dict: &Dict, key: &str) -> bool {
    dict.get(key)
        .and_then(|value| bool::try_from(value.clone()).ok())
        .unwrap_or(false)
}
