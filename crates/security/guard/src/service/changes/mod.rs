mod apply;
mod catalogue;
mod keys;

use std::collections::{HashMap, VecDeque};
use std::os::fd::AsFd;
use std::sync::Arc;
use std::time::{Duration, Instant};

use async_lock::Mutex;
use futures_lite::future;
use luft_identity::{caller, program};
use serde_json::{Value, json};
use zbus::{
    Connection, DBusError, OwnedVariant, fdo::DBusProxy, interface, message::Header, proxy,
};

use super::Showing;
use crate::permissions::left_bus;
use crate::screensaver::Shield;

pub(super) const PATH: &str = "/com/lantharos/Roof/Changes";
type Record = HashMap<String, OwnedVariant>;

#[derive(DBusError, Debug)]
#[zbus(prefix = "com.lantharos.Roof.Changes1.Error")]
enum Error {
    #[zbus(error)]
    ZBus(zbus::Error),
    NotLuft(String),
    Busy(String),
    Invalid(String),
    TooMany(String),
    Locked(String),
    Failed(String),
}

#[proxy(
    interface = "com.lantharos.Machines1",
    default_service = "com.lantharos.Machines1",
    default_path = "/com/lantharos/Machines1"
)]
trait Machines {
    fn machine(&self, id: &str) -> zbus::Result<String>;
    fn grant(&self, sender: &str, id: &str, action: &str, detail: &str) -> zbus::Result<()>;
}

pub(super) struct Review {
    showing: Arc<Showing>,
    shield: Arc<Shield>,
    asked: Mutex<VecDeque<Instant>>,
}

struct Request<'a> {
    _slot: async_lock::MutexGuard<'a, VecDeque<Instant>>,
    sender: String,
    pid: u32,
    bus: &'a Connection,
    review: &'a Review,
}

impl Review {
    pub(super) fn new(showing: Arc<Showing>, shield: Arc<Shield>) -> Self {
        Self {
            showing,
            shield,
            asked: Mutex::default(),
        }
    }

    async fn admit<'a>(
        &'a self,
        bus: &'a Connection,
        header: &Header<'_>,
    ) -> Result<Request<'a>, Error> {
        let refused = || Error::NotLuft(i18n::t!(crate::L10N, "changes-error-not-luft"));
        let sender = header.sender().ok_or_else(refused)?;
        let credentials = DBusProxy::new(bus)
            .await?
            .get_connection_credentials(sender.to_owned().into())
            .await
            .map_err(|_| refused())?;
        let fd = credentials.process_fd().ok_or_else(refused)?.as_fd();
        if caller::sandboxed(fd) != caller::Caller::You
            || !program::of_process(fd).is_some_and(|p| p.is("/usr/bin/luft"))
        {
            return Err(refused());
        }
        let pid = caller::pid_of(fd).ok_or_else(refused)?;
        if self.shield.locked() {
            return Err(Error::Locked(i18n::t!(crate::L10N, "changes-error-locked")));
        }
        let mut asked = self
            .asked
            .try_lock()
            .ok_or_else(|| Error::Busy(i18n::t!(crate::L10N, "changes-error-busy")))?;
        let now = Instant::now();
        while asked
            .front()
            .is_some_and(|time| now.duration_since(*time) >= Duration::from_secs(60))
        {
            asked.pop_front();
        }
        if asked.len() >= 5 {
            return Err(Error::TooMany(i18n::t!(crate::L10N, "changes-error-limit")));
        }
        asked.push_back(now);
        Ok(Request {
            _slot: asked,
            sender: sender.to_string(),
            pid,
            bus,
            review: self,
        })
    }
}

impl Request<'_> {
    async fn ask(&self, mut question: Value) -> Result<(bool, String), Error> {
        if self.review.shield.locked() {
            return Err(Error::Locked(i18n::t!(crate::L10N, "changes-error-locked")));
        }
        question["pid"] = json!(self.pid);
        let cancel = future::or(
            left_bus(self.bus, &self.sender),
            self.review.shield.wait_for_lock(),
        );
        let result = future::or(self.review.showing.review(&question), async {
            cancel.await;
            Ok(Value::Null)
        })
        .await
        .map_err(|e| Error::Failed(e.to_string()))?;
        let name = result["requester"].as_str().unwrap_or_default().to_owned();
        if self.review.shield.locked() || result["approved"] != true {
            return Ok((false, name));
        }
        let alive = DBusProxy::new(self.bus)
            .await?
            .name_has_owner(self.sender.as_str().try_into()?)
            .await
            .unwrap_or(false);
        Ok((alive, name))
    }
}

#[interface(name = "com.lantharos.Roof.Changes1")]
impl Review {
    async fn review(
        &self,
        changes: Vec<(String, OwnedVariant)>,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] bus: &Connection,
    ) -> Result<(bool, Vec<Record>, String, String), Error> {
        let request = self.admit(bus, &header).await?;
        let batch = catalogue::read(bus, changes).await?;
        let (approved, requester) = request.ask(batch.describe()).await?;
        if !approved {
            return Ok((false, vec![], requester, String::new()));
        }
        let mut previous = vec![];
        let error = apply::reviewed(bus, batch, &mut previous)
            .await
            .err()
            .unwrap_or_default();
        Ok((!previous.is_empty(), previous, requester, error))
    }

    async fn review_machine(
        &self,
        id: String,
        action: String,
        detail: String,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] bus: &Connection,
    ) -> Result<bool, Error> {
        let request = self.admit(bus, &header).await?;
        if !matches!(
            action.as_str(),
            "stop" | "delete" | "run" | "drive" | "restore" | "change"
        ) {
            return Err(Error::Invalid(i18n::t!(
                crate::L10N,
                "changes-error-action"
            )));
        }
        let machines = MachinesProxy::new(bus).await?;
        let machine = machines
            .machine(&id)
            .await
            .map_err(|_| Error::Invalid(i18n::t!(crate::L10N, "changes-error-machine")))?;
        let machine: Value =
            serde_json::from_str(&machine).map_err(|e| Error::Failed(e.to_string()))?;
        let name = machine["name"]
            .as_str()
            .ok_or_else(|| Error::Invalid(i18n::t!(crate::L10N, "changes-error-name")))?;
        let (approved, _) = request
            .ask(json!({"kind":"machine","machine":name,"action":action,"detail":detail}))
            .await?;
        if approved {
            machines
                .grant(&request.sender, &id, &action, &detail)
                .await?;
        }
        Ok(approved)
    }
}
