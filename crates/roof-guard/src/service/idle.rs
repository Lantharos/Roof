use zbus::object_server::SignalEmitter;
use zbus::{Connection, interface};

pub(super) const PATH: &str = "/com/lantharos/Roof/Idle";

pub(super) struct Idle;

#[interface(name = "com.lantharos.Roof.Idle")]
impl Idle {
    #[zbus(signal)]
    async fn dimmed(emitter: &SignalEmitter<'_>, dimmed: bool) -> zbus::Result<()>;
}

pub(crate) fn announce(connection: &Connection, dimmed: bool) {
    let emitted = zbus::block_on(async {
        let idle = connection
            .object_server()
            .interface::<_, Idle>(PATH)
            .await?;
        Idle::dimmed(idle.signal_emitter(), dimmed).await
    });
    if let Err(error) = emitted {
        eprintln!("roof-guard: the dimming wasn't announced: {error}");
    }
}
