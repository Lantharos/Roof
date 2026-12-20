use std::collections::HashMap;
use std::pin::pin;
use std::sync::Arc;

use futures_lite::StreamExt;
use luft_identity::permissions::{self, WINDOW_CAPTURE, YES};
use status::peer::refuse_sandboxed;
use zbus::fdo::DBusProxy;
use zbus::message::Header;
use zbus::object_server::SignalEmitter;
use zbus::{Connection, OwnedVariant, Variant, fdo, interface};

use super::{Listed, Sharing, Stop};
use crate::requests::{Request, Requests};

pub(crate) const PATH: &str = "/com/lantharos/Roof/Sharing";
const REFUSAL: &str = "Sandboxed apps can't see or change what is shared";

pub(crate) struct Service {
    pub(crate) sharing: Arc<Sharing>,
    pub(crate) requests: Requests,
}

type Packed = HashMap<String, OwnedVariant>;

fn owned(value: Variant<'_>) -> OwnedVariant {
    value
        .try_into()
        .expect("plain values have no file descriptors")
}

fn packed(listed: Listed) -> Packed {
    HashMap::from([
        ("id".to_owned(), owned(Variant::from(listed.id))),
        ("app".to_owned(), owned(Variant::from(listed.app))),
        ("kind".to_owned(), owned(Variant::from(listed.kind))),
        ("since".to_owned(), owned(Variant::from(listed.since))),
        (
            "remembered".to_owned(),
            owned(Variant::from(listed.remembered)),
        ),
        ("active".to_owned(), owned(Variant::from(listed.active))),
    ])
}

impl Service {
    async fn stop(&self, emitter: &SignalEmitter<'_>, stops: Vec<(String, Stop)>) {
        for (id, stop) in stops {
            match stop {
                Stop::Recording(key) => self.requests.send(Request::StopRecording(key)),
                Stop::Portal(_) => {
                    self.sharing.end(&id);
                    let _ = Self::revoked(emitter, &id).await;
                    let _ = Self::changed(emitter).await;
                }
            }
        }
    }
}

#[interface(name = "com.lantharos.Roof.Sharing")]
impl Service {
    async fn list(
        &self,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> fdo::Result<Vec<Packed>> {
        refuse_sandboxed(&header, connection, REFUSAL).await?;
        Ok(self.sharing.list().into_iter().map(packed).collect())
    }

    async fn uses(
        &self,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> fdo::Result<Vec<Packed>> {
        refuse_sandboxed(&header, connection, REFUSAL).await?;
        Ok(self.sharing.uses().into_iter().map(packed).collect())
    }

    async fn revoke(
        &self,
        id: String,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
        #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
    ) -> fdo::Result<()> {
        refuse_sandboxed(&header, connection, REFUSAL).await?;
        let stops = self.sharing.stops(&id);
        match self.sharing.forget(&id) {
            Some(app) => {
                permissions::forget(connection, WINDOW_CAPTURE.table, WINDOW_CAPTURE.id, &app)
                    .await?;
            }
            None => Self::changed(&emitter).await?,
        }
        self.stop(&emitter, stops).await;
        Ok(())
    }

    async fn remember(
        &self,
        app: String,
        kind: String,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
        #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
    ) -> fdo::Result<String> {
        refuse_sandboxed(&header, connection, REFUSAL).await?;
        if matches!(
            kind.as_str(),
            "windows-use" | "windows-see" | "windows-private"
        ) {
            return Err(fdo::Error::AccessDenied(i18n::t!(
                crate::L10N,
                "guard-tandem-required"
            )));
        }
        let id = self.sharing.remember(&app, &kind, "");
        Self::changed(&emitter).await?;
        Ok(id)
    }

    async fn remembers(
        &self,
        id: String,
        app: String,
        kind: String,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> fdo::Result<bool> {
        refuse_sandboxed(&header, connection, REFUSAL).await?;
        Ok(self.sharing.remembers(&id, &app, &kind))
    }

    async fn forget(
        &self,
        id: String,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
        #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
    ) -> fdo::Result<()> {
        refuse_sandboxed(&header, connection, REFUSAL).await?;
        if self.sharing.forget(&id).is_none() {
            Self::changed(&emitter).await?;
        }
        Ok(())
    }

    async fn begin(
        &self,
        app: String,
        kind: String,
        grant: String,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
        #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
    ) -> fdo::Result<String> {
        refuse_sandboxed(&header, connection, REFUSAL).await?;
        let owner = header
            .sender()
            .ok_or_else(|| fdo::Error::AccessDenied("The caller is unknown".into()))?
            .to_string();
        let tandem = matches!(
            kind.as_str(),
            "windows-use" | "windows-see" | "windows-private"
        );
        if tandem
            && !status::peer::runs(
                connection,
                header.sender().ok_or(zbus::Error::MissingField)?,
                std::path::Path::new("/usr/libexec/roof/tandem"),
            )
            .await
        {
            return Err(fdo::Error::AccessDenied(i18n::t!(
                crate::L10N,
                "guard-tandem-required"
            )));
        }
        if tandem && !grant.is_empty() && !self.sharing.remembers(&grant, &app, &kind) {
            return Err(fdo::Error::AccessDenied(i18n::t!(
                crate::L10N,
                "guard-tandem-revoked"
            )));
        }
        let remembered = (!grant.is_empty()).then_some(grant);
        let id = self
            .sharing
            .begin(&app, &kind, remembered, Stop::Portal(owner));
        Self::changed(&emitter).await?;
        Ok(id)
    }

    async fn end(
        &self,
        id: String,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
        #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
    ) -> fdo::Result<()> {
        refuse_sandboxed(&header, connection, REFUSAL).await?;
        let owner = Stop::Portal(
            header
                .sender()
                .ok_or(zbus::Error::MissingField)?
                .to_string(),
        );
        if self
            .sharing
            .stops(&id)
            .iter()
            .any(|(used, stop)| used == &id && stop == &owner)
            && self.sharing.end(&id)
        {
            Self::changed(&emitter).await?;
        }
        Ok(())
    }

    #[zbus(signal)]
    pub(crate) async fn changed(emitter: &SignalEmitter<'_>) -> zbus::Result<()>;

    #[zbus(signal)]
    async fn revoked(emitter: &SignalEmitter<'_>, id: &str) -> zbus::Result<()>;
}

/// Ends what apps share through portals that left the bus without ending it.
pub(crate) async fn follow_owners(connection: Connection, sharing: Arc<Sharing>) {
    let followed = async {
        let mut changes = pin!(
            DBusProxy::new(&connection)
                .await?
                .receive_name_owner_changed()
                .await?
        );
        while let Some(change) = changes.next().await {
            let Ok(args) = change.args() else {
                continue;
            };
            if args.new_owner.is_none() && sharing.left(args.name.as_str()) {
                announce(&connection).await;
            }
        }
        zbus::Result::Ok(())
    };
    if let Err(error) = followed.await {
        eprintln!("guard: portals leaving the bus aren't followed: {error}");
    }
}

pub(crate) async fn announce(connection: &Connection) {
    let emitted = async {
        let service = connection
            .object_server()
            .interface::<_, Service>(PATH)
            .await?;
        Service::changed(service.signal_emitter()).await
    };
    if let Err(error) = emitted.await {
        eprintln!("guard: what is shared wasn't announced: {error}");
    }
}

/// Follows which apps the permission store lets record windows, stopping
/// recordings by apps that may no longer record.
pub(crate) async fn follow_stored(
    connection: Connection,
    sharing: Arc<Sharing>,
    requests: Requests,
) {
    if let Err(error) = keep_up(&connection, &sharing, &requests).await {
        eprintln!("guard: which apps may record windows isn't followed: {error}");
    }
}

async fn keep_up(
    connection: &Connection,
    sharing: &Sharing,
    requests: &Requests,
) -> zbus::Result<()> {
    let mut changes = pin!(permissions::changes(connection).await?);
    loop {
        let apps = permissions::lookup(connection, WINDOW_CAPTURE.table, WINDOW_CAPTURE.id).await?;
        let stored = apps
            .into_iter()
            .filter(|(_, answers)| answers.first().is_some_and(|answer| answer == YES))
            .map(|(app, answers)| {
                let since = answers
                    .get(1)
                    .and_then(|since| since.parse().ok())
                    .unwrap_or(0);
                (app, since)
            })
            .collect();
        for (_, stop) in sharing.follow_stored(stored) {
            if let Stop::Recording(key) = stop {
                requests.send(Request::StopRecording(key));
            }
        }
        announce(connection).await;
        loop {
            match changes.next().await {
                None => return Ok(()),
                Some(table) if table == WINDOW_CAPTURE.table => break,
                Some(_) => {}
            }
        }
    }
}
