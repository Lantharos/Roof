use kestrel_protocols::activation::client::{
    kestrel_activation_token_v1::{self, KestrelActivationTokenV1},
    kestrel_activation_v1::KestrelActivationV1,
};
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::wl_registry;
use wayland_client::{Connection, Dispatch, QueueHandle, delegate_noop};
use zbus::message::Header;
use zbus::{fdo, interface};

use crate::wayland::Error;
use status::peer::refuse_sandboxed;

pub(crate) const PATH: &str = "/com/lantharos/Roof/Activation";

#[derive(Default)]
struct Answer {
    token: Option<String>,
    answered: bool,
}

fn token_from_kestrel(pid: u32) -> Result<Option<String>, Error> {
    let connection = Connection::connect_to_env()?;
    let (globals, mut queue) = registry_queue_init::<Answer>(&connection)?;
    let activation: KestrelActivationV1 = globals.bind(&queue.handle(), 1..=1, ())?;
    let request = activation.token_for_process(pid, &queue.handle(), ());
    let mut answer = Answer::default();
    while !answer.answered {
        queue.blocking_dispatch(&mut answer)?;
    }
    request.destroy();
    activation.destroy();
    Ok(answer.token)
}

pub(crate) struct Activation;

#[cfg_attr(test, luft_dbus_macros::introspect)]
#[interface(name = "com.lantharos.Roof.Activation")]
impl Activation {
    async fn token(
        &self,
        pid: u32,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &zbus::Connection,
    ) -> fdo::Result<String> {
        refuse_sandboxed(
            &header,
            connection,
            "Sandboxed apps can't ask for activation tokens",
        )
        .await?;
        blocking::unblock(move || token_from_kestrel(pid))
            .await
            .map_err(|error| fdo::Error::Failed(error.to_string()))?
            .ok_or_else(|| {
                fdo::Error::AccessDenied(
                    "Only the app in front can bring another window forward".into(),
                )
            })
    }
}

impl Dispatch<KestrelActivationTokenV1, ()> for Answer {
    fn event(
        answer: &mut Self,
        _: &KestrelActivationTokenV1,
        event: kestrel_activation_token_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        answer.answered = true;
        if let kestrel_activation_token_v1::Event::Done { token } = event {
            answer.token = Some(token);
        }
    }
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Answer {
    fn event(
        _: &mut Self,
        _: &wl_registry::WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

delegate_noop!(Answer: KestrelActivationV1);
