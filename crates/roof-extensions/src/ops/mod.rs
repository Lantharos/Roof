pub mod dbus;
pub mod dconf;
mod files;
mod process;
mod translations;

use std::env;
use std::sync::Arc;
use std::thread;
use std::time::Instant;

use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::inbox::Outbox;
use crate::service::{self, Answers};
use dbus::Buses;
use dconf::Dconf;
use process::Processes;
use translations::Translations;

pub struct Ops {
    outbox: Outbox,
    buses: Buses,
    processes: Processes,
    translations: Translations,
    answers: Arc<Answers>,
    pub dconf: Dconf,
    dconf_watch: Option<u64>,
    started: Instant,
}

fn parse<T: DeserializeOwned>(json: &str) -> Result<T, String> {
    serde_json::from_str(json).map_err(|error| error.to_string())
}

fn done(result: Result<(), String>) -> Result<String, String> {
    result.map(|()| "null".to_owned())
}

impl Ops {
    pub fn new(outbox: Outbox, buses: Buses, answers: Arc<Answers>, dconf: Dconf) -> Self {
        Self {
            outbox,
            buses,
            processes: Processes::default(),
            translations: Translations::default(),
            answers,
            dconf,
            dconf_watch: None,
            started: Instant::now(),
        }
    }

    pub fn dconf_changed(&mut self) -> Option<u64> {
        self.dconf.drain();
        self.dconf_watch
    }

    pub fn sync(&mut self, op: &str, json: &str) -> Result<String, String> {
        let answer = match op {
            "read" => files::read(&parse::<String>(json)?),
            "toml" => files::toml(&parse::<String>(json)?),
            "kind" => files::kind(&parse::<String>(json)?),
            "folders" => files::folders(&parse::<String>(json)?),
            "files" => {
                let (folder, ending): (String, String) = parse(json)?;
                files::files(&folder, &ending)
            }
            "systemOnly" => {
                let (path, file): (String, bool) = parse(json)?;
                Value::from(files::system_only(&path, file))
            }
            "resolve" => files::resolve(&parse::<String>(json)?),
            "makeFolder" => return done(files::make_folder(&parse::<String>(json)?)),
            "remove" => return done(files::remove(&parse::<String>(json)?)),
            "copy" => {
                let (from, to): (String, String) = parse(json)?;
                return done(files::copy(&from, &to));
            }
            "writeNow" => {
                let (path, text): (String, String) = parse(json)?;
                return done(files::write_whole(&path, text.as_bytes()));
            }
            "env" => env::var(parse::<String>(json)?).map_or(Value::Null, Value::from),
            "uid" => Value::from(rustix::process::getuid().as_raw()),
            "now" => Value::from(self.started.elapsed().as_micros() as f64),
            "wall" => Value::from(
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_or(0.0, |since| since.as_millis() as f64),
            ),
            "dconf" => self.dconf.read(&parse::<Vec<String>>(json)?),
            "translations" => self.translations.load(&parse::<String>(json)?),
            "forgetTranslations" => {
                self.translations.forget(parse(json)?);
                Value::Null
            }
            "hasMessage" => {
                let (handle, id): (u64, String) = parse(json)?;
                Value::from(self.translations.has(handle, &id))
            }
            "translate" => {
                let (handle, id, args): (u64, String, Value) = parse(json)?;
                Value::from(self.translations.format(handle, &id, &args))
            }
            _ => return Err(format!("{op} isn't something the runtime offers")),
        };
        Ok(answer.to_string())
    }

    pub fn send(&mut self, op: &str, id: u64, json: &str) {
        if let Err(error) = self.dispatch(op, id, json) {
            self.outbox.answer(id, Err(error));
        }
    }

    fn dispatch(&mut self, op: &str, id: u64, json: &str) -> Result<(), String> {
        match op {
            "write" => {
                let (path, text): (String, String) = parse(json)?;
                let outbox = self.outbox.clone();
                thread::spawn(move || {
                    outbox.answer(id, files::write_whole(&path, text.as_bytes()).map(|()| "null".into()));
                });
            }
            "call" => self.buses.call(&self.outbox, id, parse(json)?),
            "watch" => self.buses.watch(&self.outbox, id, parse(json)?),
            "unwatch" => self.buses.unwatch(id),
            "spawn" => self.processes.spawn(&self.outbox, id, parse(json)?),
            "input" => self.processes.write(id, parse(json)?),
            "closeInput" => self.processes.close(id),
            "stop" => self.processes.stop(id),
            "exited" => self.processes.exited(id),
            "watchDconf" => self.dconf_watch = Some(id),
            "writeDconf" => {
                let (key, value): (String, Value) = parse(json)?;
                let change = dconf::change(&key, &value)?;
                let connection = self.buses.session();
                let outbox = self.outbox.clone();
                self.buses.spawn(async move {
                    let written = connection
                        .call_method(
                            Some("ca.desrt.dconf"),
                            "/ca/desrt/dconf/Writer/user",
                            Some("ca.desrt.dconf.Writer"),
                            "Change",
                            &(change.as_slice()),
                        )
                        .await
                        .map(|_| "null".to_owned())
                        .map_err(|error| error.to_string());
                    outbox.answer(id, written);
                });
            }
            "answer" => {
                let answered: Value = parse(json)?;
                let result = match answered.get("error").and_then(Value::as_str) {
                    Some(error) => Err(error.to_owned()),
                    None => Ok(answered.get("value").cloned().unwrap_or(Value::Null)),
                };
                self.answers.answer(id, result);
            }
            "emit" => {
                let signal: Value = parse(json)?;
                let connection = self.buses.session();
                self.buses.spawn(async move {
                    if let Err(error) = service::emit(&connection, &signal).await {
                        eprintln!("roof-extensions: {signal} wasn't announced: {error}");
                    }
                });
            }
            _ => return Err(format!("{op} isn't something the runtime offers")),
        }
        Ok(())
    }
}
