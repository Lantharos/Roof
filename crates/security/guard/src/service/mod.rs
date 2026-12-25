mod access;
mod activation;
mod capture;
mod changes;
mod dialogs;
pub(crate) mod idle;
mod keyring;
pub(crate) mod kiosk;
mod mount;
mod network;
mod polkit;
mod shortcuts;
mod showing;
use futures_lite::{StreamExt, future};
use zbus::Connection;
use zbus::fdo::{DBusProxy, NameOwnerChangedStream};
use zbus::message::Header;
use zbus::names::BusName;

use std::path::PathBuf;
use std::sync::Arc;

pub(crate) use showing::{OnScreen, Showing, Shown};

use crate::permissions::{self, Shared};

const NAME: &str = "com.lantharos.Roof";

pub(crate) struct Served {
    pub(crate) visitor: Option<kiosk::Visitor>,
    pub(crate) system: Option<zbus::Connection>,
    pub(crate) keyring: keyring::Prompts,
    pub(crate) following: permissions::Following,
}

/// Serves Roof's prompts on the session bus, and polkit's agent on the
/// system bus through the connection it gives back.
pub(crate) async fn serve(
    bus: &zbus::Connection,
    prompt: PathBuf,
    shared: &Shared,
) -> zbus::Result<Served> {
    let shield = shared.shield.clone();
    let showing = Arc::new(Showing::new(
        prompt.clone(),
        shield.clone(),
        shared.on_screen.clone(),
    ));
    let keyring = keyring::serve(bus, prompt, shield.clone(), shared.on_screen.clone()).await?;
    if kiosk::kiosk() {
        bus.request_name(NAME).await?;
        let system = polkit::serve(showing.clone()).await?;
        let agent = polkit::follow(system.clone());
        let (visitor, following) = kiosk::start(bus.clone(), system.clone(), showing, shield)?;
        return Ok(Served {
            system: Some(system),
            visitor: Some(visitor),
            keyring,
            following: Box::pin(async move {
                future::zip(following, agent).await;
            }),
        });
    }
    let server = bus.object_server();
    server
        .at(
            changes::PATH,
            changes::Review::new(showing.clone(), shield.clone()),
        )
        .await?;
    server.at(activation::PATH, activation::Activation).await?;
    server
        .at(capture::PATH, capture::Capture(showing.clone()))
        .await?;
    server
        .at(
            access::PATH,
            access::Access {
                showing: showing.clone(),
                focus: shared.focus.clone(),
                open: Default::default(),
            },
        )
        .await?;
    server
        .at(
            dialogs::PATH,
            dialogs::Dialogs(showing.clone(), shared.sharing.clone()),
        )
        .await?;
    server
        .at(shortcuts::PATH, shortcuts::Shortcuts(showing.clone()))
        .await?;
    server
        .at(mount::PATH, mount::Handler(showing.clone()))
        .await?;
    bus.request_name(mount::NAME).await?;
    server.at(idle::PATH, idle::Idle).await?;

    bus.request_name(NAME).await?;
    let (system, agent) = match polkit::serve(showing.clone()).await {
        Ok(system) => (Some(system.clone()), Some(polkit::follow(system))),
        Err(error) => {
            eprintln!("guard: polkit's agent isn't running: {error}");
            (zbus::Connection::system().await.ok(), None)
        }
    };
    let mut following = permissions::serve(bus, system.as_ref(), showing.clone(), shared).await?;
    let mut visitor = None;
    if let Some(system) = system.clone() {
        if std::env::var_os("KESTREL_ONE_APP").is_some() {
            let (session, escape) =
                kiosk::start(bus.clone(), system.clone(), showing.clone(), shield)?;
            visitor = Some(session);
            following = Box::pin(async move {
                future::zip(following, escape).await;
            });
        }
        system
            .object_server()
            .at(network::PATH, network::Agent::new(showing, bus.clone()))
            .await?;
        following = Box::pin(async move {
            future::zip(following, network::follow(system)).await;
        });
    }
    if let Some(agent) = agent {
        following = Box::pin(async move {
            future::zip(following, agent).await;
        });
    }
    Ok(Served {
        visitor,
        system,
        keyring,
        following,
    })
}

/// Follows who owns a name on the bus.
pub(crate) struct Owners(NameOwnerChangedStream);

impl Owners {
    pub(crate) async fn follow(bus: &Connection, name: &str) -> zbus::Result<Self> {
        DBusProxy::new(bus)
            .await?
            .receive_name_owner_changed_with_args(&[(0, name)])
            .await
            .map(Self)
    }

    /// Waits until a program takes the name, unless the bus goes first.
    pub(crate) async fn next(&mut self) -> Option<()> {
        loop {
            let change = self.0.next().await?;
            if change.args().is_ok_and(|args| args.new_owner.is_some()) {
                return Some(());
            }
        }
    }
}

pub(crate) async fn require_owner(
    name: &'static str,
    expected_uid: u32,
    header: &Header<'_>,
    connection: &Connection,
) -> zbus::fdo::Result<()> {
    let refused = || zbus::fdo::Error::AccessDenied(name.into());
    let sender = header.sender().ok_or_else(refused)?;
    let bus = DBusProxy::new(connection).await?;
    let owner = bus
        .get_name_owner(BusName::try_from(name)?)
        .await
        .map_err(|_| refused())?;
    let uid = bus
        .get_connection_unix_user(BusName::Unique(sender.to_owned()))
        .await
        .map_err(|_| refused())?;
    let trusted = uid == expected_uid || cfg!(debug_assertions);
    if owner.as_str() == sender.as_str() && trusted {
        Ok(())
    } else {
        Err(refused())
    }
}
