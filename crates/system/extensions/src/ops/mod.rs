mod atlas;
mod clipboard;
mod clock;
pub mod dbus;
pub mod dconf;
mod descriptions;
mod files;
mod graphics;
mod home;
mod icon;
mod levels;
mod network;
mod process;
pub mod sound;
mod translations;
mod watch;

use std::collections::VecDeque;
use std::env;
use std::sync::Arc;
use std::thread;

use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::inbox::{Message, Outbox};
use crate::service::{self, Answers};
use clock::ClockWatch;
use dbus::Buses;
use dconf::Dconf;
use process::Processes;
use translations::Translations;
use watch::FileWatches;

pub struct Ops {
    clipboard: clipboard::Clipboard,
    descriptions: descriptions::Descriptions,
    pub graphics: Option<std::os::unix::net::UnixDatagram>,
    pub undrawn: VecDeque<Vec<u8>>,
    pub visuals: u64,
    outbox: Outbox,
    buses: Option<Buses>,
    sounds: sound::Sounds,
    levels: levels::Levels,
    network: network::Network,
    atlases: atlas::Atlases,
    processes: Processes,
    translations: Translations,
    answers: Arc<Answers>,
    dconf: Dconf,
    pub files: FileWatches,
    pub clock: Option<ClockWatch>,
}

fn parse<T: DeserializeOwned>(json: &str) -> Result<T, String> {
    serde_json::from_str(json).map_err(|error| error.to_string())
}

fn done(result: Result<(), String>) -> Result<String, String> {
    result.map(|()| "null".to_owned())
}

impl Ops {
    pub fn isolated(&self) -> bool {
        self.buses.is_none()
    }
    pub fn new(outbox: Outbox, buses: Option<Buses>, answers: Arc<Answers>) -> Self {
        Self {
            outbox,
            buses,
            graphics: None,
            undrawn: VecDeque::new(),
            clipboard: Default::default(),
            descriptions: Default::default(),
            visuals: 0,
            sounds: sound::Sounds::default(),
            levels: Default::default(),
            network: Default::default(),
            atlases: Default::default(),
            processes: Processes::default(),
            translations: Translations::default(),
            answers,
            dconf: Dconf::new(),
            files: FileWatches::new().expect("inotify works"),
            clock: None,
        }
    }

    /// Tells the runtime whose code was stopped for not returning.
    pub fn stopped(&self, owner: Option<String>) {
        self.outbox.send(Message::Stopped(owner));
    }

    pub fn refuse(&self, id: u64, error: String) {
        self.answers.answer(id, Err(error));
    }

    pub fn sync(&mut self, op: &str, json: &str) -> Result<String, String> {
        let answer = match op {
            "checkShader" if self.buses.is_some() => {
                let source = parse::<String>(json)?;
                let result = naga::front::glsl::Frontend::default().parse(
                    &naga::front::glsl::Options::from(naga::ShaderStage::Fragment),
                    &source,
                );
                match result {
                    Err(e) => Value::String(e.emit_to_string(&source)),
                    Ok(module) => {
                        let mut validator = naga::valid::Validator::new(
                            naga::valid::ValidationFlags::all(),
                            naga::valid::Capabilities::empty(),
                        );
                        serde_json::json!(validator.validate(&module).err().map(|e| e.to_string()))
                    }
                }
            }
            "sheetSize" if self.buses.is_some() => {
                let file = parse::<String>(json)?;
                let reader = image::ImageReader::open(file)
                    .and_then(|reader| reader.with_guessed_format())
                    .map_err(|e| e.to_string())?;
                if !matches!(
                    reader.format(),
                    Some(
                        image::ImageFormat::Png
                            | image::ImageFormat::Jpeg
                            | image::ImageFormat::WebP
                    )
                ) {
                    return Err("expected a PNG, JPEG or WebP sheet".into());
                }
                serde_json::json!(reader.into_dimensions().map_err(|e| e.to_string())?)
            }
            "boundAccelerators" if self.buses.is_some() => {
                let schemas: Vec<String> = parse(json)?;
                let schemas: Vec<&str> = schemas.iter().map(String::as_str).collect();
                serde_json::json!(settings::bound_accelerators(&schemas))
            }
            "sandboxLeavesOut" => serde_json::json!(crate::SANDBOX_LEAVES_OUT),
            "approvalRequired" => {
                let permissions: String = parse(json)?;
                Value::from(i18n::t!(
                    crate::L10N,
                    "extension-approval-required",
                    permissions = permissions
                ))
            }
            "effectOff" => {
                let (effect, name, slow): (String, String, bool) = parse(json)?;
                let title = i18n::t!(crate::L10N, "screen-effect-off-title", effect = effect);
                let body = if slow {
                    i18n::t!(crate::L10N, "screen-effect-off-slow", name = name)
                } else {
                    i18n::t!(crate::L10N, "screen-effect-off-shader", name = name)
                };
                serde_json::json!([title, body])
            }
            "effectsOff" => serde_json::json!([
                i18n::t!(crate::L10N, "screen-effects-off-title"),
                i18n::t!(crate::L10N, "screen-effects-off-body"),
                i18n::t!(crate::L10N, "screen-effects-off-action")
            ]),
            "turnedOff" => {
                let (name, kind): (String, String) = parse(json)?;
                let title = i18n::t!(crate::L10N, "extensions-turned-off", name = name);
                let body = match kind.as_str() {
                    "crash" => i18n::t!(crate::L10N, "extensions-crash"),
                    "error" => i18n::t!(crate::L10N, "extensions-error"),
                    _ => return Err(format!("unknown failure: {kind}")),
                };
                serde_json::json!([title, body])
            }
            "busName" => Value::from(
                self.buses
                    .as_ref()
                    .ok_or("no desktop bus")?
                    .session()
                    .unique_name()
                    .ok_or("no connection")?
                    .as_str()
                    .to_owned(),
            ),
            "executable" => Value::from(
                env::current_exe()
                    .map_err(|e| e.to_string())?
                    .to_string_lossy()
                    .into_owned(),
            ),
            "read" => files::read(&parse::<String>(json)?),
            "toml" => files::toml(&parse::<String>(json)?),
            "kind" => files::kind(&parse::<String>(json)?),
            "folders" => files::folders(&parse::<String>(json)?),
            "systemOnly" => {
                let (path, file): (String, bool) = parse(json)?;
                Value::from(files::system_only(&path, file))
            }
            "link" => std::fs::read_link(parse::<String>(json)?)
                .ok()
                .and_then(|target| target.into_os_string().into_string().ok())
                .map_or(Value::Null, Value::from),
            "zone" if self.isolated() => {
                return done(crate::sandbox::set_zone(&parse::<String>(json)?));
            }
            "mime" => files::mime(&parse::<String>(json)?),
            "makeFolder" => return done(files::make_folder(&parse::<String>(json)?)),
            "remove" => return done(files::remove(&parse::<String>(json)?)),
            "writeNow" => {
                let (path, text): (String, String) = parse(json)?;
                return done(files::write_whole(&path, text.as_bytes()));
            }
            "env" => env::var(parse::<String>(json)?).map_or(Value::Null, Value::from),
            "uid" => Value::from(rustix::process::getuid().as_raw()),
            "now" => {
                let now = rustix::time::clock_gettime(rustix::time::ClockId::Monotonic);
                Value::from(now.tv_sec as f64 * 1e6 + now.tv_nsec as f64 / 1e3)
            }
            "development" => {
                Value::from(env::current_exe().is_ok_and(|running| !running.starts_with("/usr/")))
            }
            "insert" if self.buses.is_some() => Value::from(
                self.graphics
                    .as_ref()
                    .is_some_and(|socket| socket.send(json.as_bytes()).is_ok()),
            ),
            "appId" if self.buses.is_some() => {
                let raw: String = parse(json)?;
                serde_json::json!(adler_apps::find_app(&raw).and_then(|app| app.id))
            }
            "symbol" if self.buses.is_some() => {
                let name: String = parse(json)?;
                let symbol = format!("{}-symbolic", name.trim_end_matches("-symbolic"));
                Value::from(
                    adler_apps::find_icon(&symbol, None)
                        .and_then(|p| p.into_os_string().into_string().ok())
                        .unwrap_or_default(),
                )
            }
            "open" if self.buses.is_some() => {
                adler_apps::open(&parse::<String>(json)?, None);
                Value::Null
            }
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
            "fetch" if self.buses.is_some() => {
                self.network.fetch(id, parse(json)?, self.outbox.clone())?
            }
            "endFetch" => self.network.finish(id),
            "iconColor" if self.buses.is_some() => {
                let path: String = parse(json)?;
                let outbox = self.outbox.clone();
                thread::spawn(move || {
                    let color = icon::color(std::path::Path::new(&path));
                    outbox.answer(id, Ok(serde_json::json!(color).to_string()));
                });
            }
            "spectrum" if self.buses.is_some() => {
                let (source, bands) = parse(json)?;
                self.levels.start(id, source, bands, self.outbox.clone());
            }
            "atlas" if self.buses.is_some() => {
                let (atlas, paths) = parse(json)?;
                let atlases = self.atlases.clone();
                let outbox = self.outbox.clone();
                thread::spawn(move || {
                    let packed = atlases.pack(atlas, paths);
                    outbox.answer(
                        id,
                        packed
                            .map(|atlas| atlas.to_string())
                            .map_err(|error| error.to_string()),
                    );
                });
            }
            "dropAtlas" => self.atlases.forget(id),
            "silence" => self.levels.stop(id),
            "copy" => {
                let buses = self.buses.as_ref().ok_or("no desktop bus")?;
                self.clipboard.offer(
                    id,
                    parse(json)?,
                    buses.executor.clone(),
                    self.outbox.clone(),
                )?;
            }
            "describe" if self.buses.is_some() => {
                let (sprite, label) = parse(json)?;
                self.descriptions.describe(sprite, label);
            }
            "graphics" if self.buses.is_some() => self.visuals = id,
            "visual" if self.buses.is_some() => self.draw(json.as_bytes())?,
            "play" if self.buses.is_some() => {
                self.sounds.start(id, parse(json)?, self.outbox.clone())?
            }
            "volume" => self.sounds.volume(id, parse(json)?),
            "ended" => self.sounds.end(id),
            "samples" if self.buses.is_some() => {
                let (generation, files): (u64, sound::Files) = parse(json)?;
                let shared = self.answers.clone();
                let outbox = self.outbox.clone();
                thread::spawn(move || {
                    let result = match sound::samples(files) {
                        Ok(samples) => {
                            let mut input = shared.input.lock().expect("never poisoned");
                            if input.generation == generation {
                                input.clips = samples;
                            }
                            Value::Null
                        }
                        Err(path) => Value::String(path),
                    };
                    outbox.answer(id, Ok(result.to_string()));
                });
            }
            "levels" if self.buses.is_some() => {
                let (generation, keys, clicks, clear): (u64, f64, f64, bool) = parse(json)?;
                let mut input = self.answers.input.lock().expect("never poisoned");
                input.generation = generation;
                input.keys = keys;
                input.clicks = clicks;
                if clear {
                    input.clips.clear();
                }
            }
            "incoming" if self.buses.is_none() => crate::sandbox::incoming(self.outbox.clone(), id),
            "outgoing" if self.buses.is_none() => println!("{json}"),
            "quit" if self.buses.is_none() => std::process::exit(0),
            "pick" if self.buses.is_some() => {
                let (paths, data, kind) = parse(json)?;
                let outbox = self.outbox.clone();
                thread::spawn(move || {
                    outbox.answer(
                        id,
                        files::pick(paths, data, kind)
                            .map(|v| serde_json::json!(v).to_string())
                            .map_err(|e| e.to_string()),
                    );
                });
            }
            "write" => {
                let (path, text): (String, String) = parse(json)?;
                let outbox = self.outbox.clone();
                thread::spawn(move || {
                    outbox.answer(
                        id,
                        files::write_whole(&path, text.as_bytes()).map(|()| "null".into()),
                    );
                });
            }
            "call" => {
                self.buses
                    .as_mut()
                    .ok_or("no desktop bus")?
                    .call(&self.outbox, id, parse(json)?)
            }
            "watch" => {
                self.buses
                    .as_mut()
                    .ok_or("no desktop bus")?
                    .watch(&self.outbox, id, parse(json)?)
            }
            "unwatch" => self.buses.as_mut().ok_or("no desktop bus")?.unwatch(id),
            "spawn" => {
                let spawn: process::Spawn = parse(json)?;
                if self.isolated() {
                    let allowed_dir = env::var_os("LUFT_EXTENSION_DIR")
                        .ok_or_else(|| "extension folder not set".to_owned())?;
                    let allowed_dir =
                        std::fs::canonicalize(allowed_dir).map_err(|error| error.to_string())?;
                    let program = spawn.program().ok_or_else(|| "nothing to run".to_owned())?;
                    let resolved =
                        std::fs::canonicalize(program).map_err(|error| error.to_string())?;
                    if !resolved.starts_with(&allowed_dir) {
                        return Err("helper must be inside the extension folder".into());
                    }
                }
                self.processes.spawn(&self.outbox, id, spawn);
            }
            "input" => self.processes.write(id, parse(json)?),
            "closeInput" => self.processes.close(id),
            "stop" => self.processes.stop(id),
            "exited" => self.processes.exited(id),
            "watchDconf" => self.files.watch(id, &self.dconf.database.clone())?,
            "watchFile" => self
                .files
                .watch(id, std::path::Path::new(&parse::<String>(json)?))?,
            "unwatchFile" => self.files.unwatch(id),
            "watchClock" => {
                self.clock = Some(ClockWatch::new(id).map_err(|error| error.to_string())?)
            }
            "desktopFiles" | "desktopSample" | "desktopPhotos" if self.buses.is_some() => {
                let input = parse(json)?;
                let op = op.to_owned();
                let outbox = self.outbox.clone();
                self.buses
                    .as_mut()
                    .ok_or("no desktop bus")?
                    .spawn(async move {
                        let result = blocking::unblock(move || home::read(&op, input)).await;
                        outbox.answer(id, Ok(result.to_string()));
                    });
            }
            "writeDconf" => {
                let (key, value): (String, Value) = parse(json)?;
                let change = dconf::change(&key, &value)?;
                let connection = self.buses.as_mut().ok_or("no desktop bus")?.session();
                let outbox = self.outbox.clone();
                self.buses
                    .as_mut()
                    .ok_or("no desktop bus")?
                    .spawn(async move {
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
            "answer" if self.buses.is_some() => {
                let answered: Value = parse(json)?;
                let result = match answered.get("error").and_then(Value::as_str) {
                    Some(error) => Err(error.to_owned()),
                    None => Ok(answered.get("value").cloned().unwrap_or(Value::Null)),
                };
                self.answers.answer(id, result);
            }
            "emit" => {
                let signal: Value = parse(json)?;
                let connection = self.buses.as_mut().ok_or("no desktop bus")?.session();
                self.buses
                    .as_mut()
                    .ok_or("no desktop bus")?
                    .spawn(async move {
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
