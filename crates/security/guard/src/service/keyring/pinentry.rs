use std::os::unix::net::UnixStream;
use std::sync::Arc;

use zbus::fdo;
use zbus::message::Header;
use zbus::{Connection, OwnedFd, interface};

use super::callers::refuse_all_but_pinentry;
use super::channel::Channel;
use super::prompter::remembered;
use super::queue::{Caller, Queue, Secret, key};
use super::request::{Kind, Options, prompt};

pub(super) const PATH: &str = "/com/lantharos/Roof/Pinentry";
const ICON: &str = "dialog-password";

pub(super) struct Pinentry(pub(super) Queue);

#[interface(name = "com.lantharos.Roof.Pinentry")]
impl Pinentry {
    async fn password(
        &self,
        handle: String,
        request: Options,
        channel: OwnedFd,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> fdo::Result<(u32, Options)> {
        refuse_all_but_pinentry(&header, connection).await?;
        let socket = UnixStream::from(std::os::fd::OwnedFd::from(channel));
        let channel =
            Channel::new(socket).map_err(|error| fdo::Error::Failed(error.to_string()))?;
        let shown = prompt(Kind::Password, &request, Some(ICON));
        let (response, remember) = self
            .0
            .ask(
                Caller::of(&header, connection, &handle),
                Kind::Password,
                shown,
                Some(Secret::Channel(Arc::new(channel))),
            )
            .await;
        Ok((response, remembered(remember)))
    }

    async fn confirm(
        &self,
        handle: String,
        request: Options,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> fdo::Result<u32> {
        refuse_all_but_pinentry(&header, connection).await?;
        let shown = prompt(Kind::Access, &request, Some(ICON));
        let (response, _) = self
            .0
            .ask(
                Caller::of(&header, connection, &handle),
                Kind::Access,
                shown,
                None,
            )
            .await;
        Ok(response)
    }

    async fn close(
        &self,
        handle: String,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> fdo::Result<()> {
        refuse_all_but_pinentry(&header, connection).await?;
        self.0.close(key(&header, &handle)).await;
        Ok(())
    }
}
