use std::fs::File;

use zbus::fdo;
use zbus::message::Header;
use zbus::{Connection, OwnedFd, interface};

use super::callers::refuse_all_but_keyring;
use super::queue::{Caller, Queue, Secret, key};
use super::request::{Kind, Options, prompt};

pub(super) const PATH: &str = "/com/lantharos/Roof/KeyringPrompter";

pub(super) struct Prompter(pub(super) Queue);

#[cfg_attr(test, luft_dbus_macros::introspect)]
#[interface(name = "com.lantharos.Roof.KeyringPrompter")]
impl Prompter {
    async fn access(
        &self,
        handle: String,
        request: Options,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> fdo::Result<(u32, Options)> {
        refuse_all_but_keyring(&header, connection).await?;
        let shown = prompt(Kind::Access, &request, None);
        let (response, remember) = self
            .0
            .ask(
                Caller::of(&header, connection, &handle),
                Kind::Access,
                shown,
                None,
            )
            .await;
        Ok((response, remembered(remember)))
    }

    async fn password(
        &self,
        handle: String,
        request: Options,
        secret: OwnedFd,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> fdo::Result<u32> {
        refuse_all_but_keyring(&header, connection).await?;
        let pipe = Secret::Pipe(File::from(std::os::fd::OwnedFd::from(secret)));
        let shown = prompt(Kind::Password, &request, None);
        let (response, _) = self
            .0
            .ask(
                Caller::of(&header, connection, &handle),
                Kind::Password,
                shown,
                Some(pipe),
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
        refuse_all_but_keyring(&header, connection).await?;
        self.0.close(key(&header, &handle)).await;
        Ok(())
    }
}

pub(super) fn remembered(remember: bool) -> Options {
    Options::from([(
        "remember".to_owned(),
        zbus::Variant::from(remember)
            .try_into()
            .expect("a flag always converts"),
    )])
}
