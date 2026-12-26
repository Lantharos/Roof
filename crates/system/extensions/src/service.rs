pub mod files;
use std::collections::HashMap;
use std::fs;
use std::os::fd::{AsFd, AsRawFd};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};
use zbus::message::Header;
use zbus::names::{BusName, OwnedUniqueName};
use zbus::object_server::SignalEmitter;
use zbus::{Connection, fdo, interface};
use zbus::{OwnedVariant as OwnedValue, Signature, Variant};

use crate::inbox::{Message, Outbox};
use crate::ops::dbus::convert;

pub const NAME: &str = "com.lantharos.Roof.Extensions";
pub const PATH: &str = "/com/lantharos/Roof/Extensions";
const SHELL: &str = "com.lantharos.Roof.Shell";
const KESTREL: &str = "com.lantharos.Kestrel";

#[derive(Default)]
pub struct Input {
    pub generation: u64,
    pub clips: crate::ops::sound::Samples,
    pub keys: f64,
    pub clicks: f64,
}

#[derive(Default)]
pub struct Answers {
    pub input: Mutex<Input>,
    next: AtomicU64,
    waiting: Mutex<HashMap<u64, async_channel::Sender<Result<Value, String>>>>,
}

impl Answers {
    pub fn answer(&self, id: u64, answered: Result<Value, String>) {
        if let Some(waiting) = self.waiting.lock().expect("never poisoned").remove(&id) {
            let _ = waiting.try_send(answered);
        }
    }
}

#[derive(Clone)]
pub struct Extensions {
    outbox: Outbox,
    answers: Arc<Answers>,
    api_versions: Vec<u32>,
    leaves_out: Vec<String>,
    shell: Arc<Mutex<Option<OwnedUniqueName>>>,
}

impl Extensions {
    pub fn new(
        outbox: Outbox,
        answers: Arc<Answers>,
        api_versions: Vec<u32>,
        leaves_out: Vec<String>,
    ) -> Self {
        Self {
            outbox,
            answers,
            api_versions,
            leaves_out,
            shell: Arc::default(),
        }
    }

    async fn ask(
        &self,
        connection: &Connection,
        header: &Header<'_>,
        action: &str,
        method: &str,
        args: Value,
    ) -> fdo::Result<Value> {
        refuse_sandboxed(connection, header, action).await?;
        self.run(method, args).await
    }

    async fn run(&self, method: &str, args: Value) -> fdo::Result<Value> {
        let id = self.answers.next.fetch_add(1, Ordering::Relaxed);
        let (sender, receiver) = async_channel::bounded(1);
        self.answers
            .waiting
            .lock()
            .expect("never poisoned")
            .insert(id, sender);
        self.outbox.send(Message::Service(
            id,
            json!({ "method": method, "args": args }).to_string(),
        ));
        receiver
            .recv()
            .await
            .map_err(|_| fdo::Error::Failed("the extensions stopped".into()))?
            .map_err(fdo::Error::InvalidArgs)
    }
}

impl Extensions {
    async fn only_shell(&self, connection: &Connection, header: &Header<'_>) -> fdo::Result<()> {
        let sender = header
            .sender()
            .map(|sender| OwnedUniqueName::from(sender.to_owned()));
        if sender.is_some() && *self.shell.lock().expect("never poisoned") == sender {
            return Ok(());
        }
        owned_by(connection, header, SHELL).await?;
        refuse_sandboxed(connection, header, "send desktop events").await?;
        *self.shell.lock().expect("never poisoned") = sender;
        Ok(())
    }
}

async fn owned_by(connection: &Connection, header: &Header<'_>, name: &str) -> fdo::Result<()> {
    let owner = fdo::DBusProxy::new(connection)
        .await?
        .get_name_owner(BusName::try_from(name).expect("valid name"))
        .await?;
    if header.sender().map(|sender| sender.as_str()) != Some(owner.as_str()) {
        return Err(fdo::Error::AccessDenied(format!("only {name} can do that")));
    }
    Ok(())
}

#[cfg_attr(test, luft_dbus_macros::introspect)]
#[interface(name = "com.lantharos.Roof.Extensions")]
impl Extensions {
    async fn connect_graphics(
        &self,
        socket: zbus::OwnedFd,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
    ) -> fdo::Result<()> {
        owned_by(connection, &header, KESTREL).await?;
        let fd: std::os::fd::OwnedFd = socket.into();
        let socket = std::os::unix::net::UnixDatagram::from(fd);
        socket
            .set_nonblocking(true)
            .map_err(|error| fdo::Error::Failed(error.to_string()))?;
        self.outbox.send(Message::Graphics(socket));
        Ok(())
    }

    async fn input_samples(
        &self,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
    ) -> fdo::Result<(crate::ops::sound::Samples, f64, f64)> {
        owned_by(connection, &header, KESTREL).await?;
        let input = self.answers.input.lock().expect("never poisoned");
        Ok((input.clips.clone(), input.keys, input.clicks))
    }

    #[zbus(signal)]
    pub async fn input_samples_changed(emitter: &SignalEmitter<'_>) -> zbus::Result<()>;

    async fn lock_weather(
        &self,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
    ) -> fdo::Result<String> {
        self.ask(
            connection,
            &header,
            "read the weather",
            "lockWeather",
            json!([]),
        )
        .await
        .map(|report| report.to_string())
    }

    async fn desktop(
        &self,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
        event: &str,
    ) -> fdo::Result<String> {
        self.only_shell(connection, &header).await?;
        let event: Value =
            serde_json::from_str(event).map_err(|e| fdo::Error::InvalidArgs(e.to_string()))?;
        let views = self.run("desktop", json!([event])).await?;
        Ok(views.to_string())
    }

    #[zbus(signal)]
    pub async fn views_changed(emitter: &SignalEmitter<'_>) -> zbus::Result<()>;

    async fn list(
        &self,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
    ) -> fdo::Result<Vec<HashMap<String, OwnedValue>>> {
        let listed = self
            .ask(connection, &header, "list extensions", "list", json!([]))
            .await?;
        rows(&listed)
    }

    async fn enable(
        &self,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
        id: String,
    ) -> fdo::Result<()> {
        self.ask(
            connection,
            &header,
            "turn extensions on",
            "enable",
            json!([id]),
        )
        .await
        .map(drop)
    }

    async fn disable(
        &self,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
        id: String,
    ) -> fdo::Result<()> {
        self.ask(
            connection,
            &header,
            "turn extensions off",
            "disable",
            json!([id]),
        )
        .await
        .map(drop)
    }

    async fn reload(
        &self,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
        id: String,
    ) -> fdo::Result<()> {
        self.ask(
            connection,
            &header,
            "reload extensions",
            "reload",
            json!([id]),
        )
        .await
        .map(drop)
    }

    async fn remove(
        &self,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
        id: String,
    ) -> fdo::Result<()> {
        self.ask(
            connection,
            &header,
            "remove extensions",
            "remove",
            json!([id]),
        )
        .await
        .map(drop)
    }

    async fn set_setting(
        &self,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
        id: String,
        key: String,
        value: OwnedValue,
    ) -> fdo::Result<()> {
        let value = convert::json(&value);
        self.ask(
            connection,
            &header,
            "change extension settings",
            "setSetting",
            json!([id, key, value]),
        )
        .await
        .map(drop)
    }

    async fn set_shortcut(
        &self,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
        id: String,
        key: String,
        accelerators: Vec<String>,
    ) -> fdo::Result<()> {
        self.ask(
            connection,
            &header,
            "change extension shortcuts",
            "setShortcut",
            json!([id, key, accelerators]),
        )
        .await
        .map(drop)
    }

    async fn reset_shortcut(
        &self,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
        id: String,
        key: String,
    ) -> fdo::Result<()> {
        self.ask(
            connection,
            &header,
            "change extension shortcuts",
            "setShortcut",
            json!([id, key, null]),
        )
        .await
        .map(drop)
    }

    async fn page(
        &self,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
        id: String,
    ) -> fdo::Result<String> {
        let page = self
            .ask(
                connection,
                &header,
                "see extension settings",
                "page",
                json!([id]),
            )
            .await?;
        Ok(page.as_str().unwrap_or_default().to_owned())
    }

    async fn act(
        &self,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
        id: String,
        control: String,
        value: OwnedValue,
    ) -> fdo::Result<()> {
        let value = convert::json(&value);
        self.ask(
            connection,
            &header,
            "change extension settings",
            "act",
            json!([id, control, value]),
        )
        .await
        .map(drop)
    }

    #[zbus(property)]
    fn api_versions(&self) -> Vec<u32> {
        self.api_versions.clone()
    }

    #[zbus(property)]
    fn sandbox_leaves_out(&self) -> Vec<String> {
        self.leaves_out.clone()
    }

    #[zbus(signal)]
    pub async fn extensions_changed(emitter: &SignalEmitter<'_>) -> zbus::Result<()>;

    #[zbus(signal)]
    pub async fn page_changed(emitter: &SignalEmitter<'_>, id: &str) -> zbus::Result<()>;
}

pub async fn emit(connection: &Connection, signal: &Value) -> zbus::Result<()> {
    let emitter = SignalEmitter::new(connection, PATH)?;
    match signal["signal"].as_str() {
        Some("InputSamplesChanged") => Extensions::input_samples_changed(&emitter).await,
        Some("FileActionsChanged") => {
            files::FileActions::changed(&SignalEmitter::new(connection, files::PATH)?).await
        }
        Some("ViewsChanged") => Extensions::views_changed(&emitter).await,
        Some("ExtensionsChanged") => Extensions::extensions_changed(&emitter).await,
        Some("PageChanged") => {
            Extensions::page_changed(&emitter, signal["id"].as_str().unwrap_or_default()).await
        }
        _ => Ok(()),
    }
}

async fn refuse_sandboxed(
    connection: &Connection,
    header: &Header<'_>,
    action: &str,
) -> fdo::Result<()> {
    if sandboxed(connection, header).await {
        return Err(fdo::Error::AccessDenied(format!(
            "Sandboxed apps cannot {action}"
        )));
    }
    Ok(())
}

async fn sandboxed(connection: &Connection, header: &Header<'_>) -> bool {
    let Some(sender) = header.sender() else {
        return true;
    };
    let Ok(bus) = fdo::DBusProxy::new(connection).await else {
        return true;
    };
    let Ok(credentials) = bus
        .get_connection_credentials(BusName::from(sender.to_owned()))
        .await
    else {
        return true;
    };
    let Some(process) = credentials.process_fd() else {
        return true;
    };
    let Some(pid) = pid_of(process) else {
        return true;
    };
    let namespace = |pid: &str| fs::read_link(format!("/proc/{pid}/ns/mnt")).ok();
    let theirs = namespace(&pid.to_string());
    theirs.is_none() || theirs != namespace("self") || pid_of(process) != Some(pid)
}

fn pid_of(process: &impl AsFd) -> Option<i32> {
    let info =
        fs::read_to_string(format!("/proc/self/fdinfo/{}", process.as_fd().as_raw_fd())).ok()?;
    info.lines()
        .find_map(|line| line.strip_prefix("Pid:"))?
        .trim()
        .parse()
        .ok()
        .filter(|&pid| pid > 0)
}

fn rows(listed: &Value) -> fdo::Result<Vec<HashMap<String, OwnedValue>>> {
    let signature = Signature::try_from("aa{sv}").expect("valid");
    let Variant::Array(array) = convert::variant(&signature, listed).map_err(fdo::Error::Failed)?
    else {
        unreachable!("aa{{sv}} is an array");
    };
    array
        .inner()
        .iter()
        .map(|entry| {
            let Variant::Dict(dict) = entry else {
                unreachable!("a{{sv}} is a dictionary");
            };
            dict.iter()
                .map(|(key, value)| {
                    let Variant::Str(key) = key else {
                        unreachable!("its keys are strings");
                    };
                    let Variant::Variant(value) = value else {
                        unreachable!("its values are variants");
                    };
                    let value = OwnedValue::try_from(value.try_clone()?)?;
                    Ok((key.to_string(), value))
                })
                .collect::<zbus::Result<_>>()
                .map_err(|error| fdo::Error::Failed(error.to_string()))
        })
        .collect()
}
