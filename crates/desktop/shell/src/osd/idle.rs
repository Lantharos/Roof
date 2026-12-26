use status::bus::{self, Signals};
use zbus::MatchRule;
use zbus::message::Type;

const ROOF: &str = "com.lantharos.Roof";
const IDLE: &str = "com.lantharos.Roof.Idle";

pub(crate) fn follow(changed: impl FnMut(bool) + Send + 'static) {
    bus::run("idle dimming can't be followed", move || watch(changed));
}

async fn watch(mut changed: impl FnMut(bool)) -> zbus::Result<()> {
    let dimmed = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(ROOF)
        .interface(IDLE)
        .member("Dimmed")
        .build()?;
    let signals = Signals::follow(&bus::session().await?, [dimmed]).await?;
    loop {
        if let Ok(dimmed) = signals.next().await?.body().deserialize::<bool>() {
            changed(dimmed);
        }
    }
}
