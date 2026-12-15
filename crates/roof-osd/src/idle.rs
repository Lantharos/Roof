use std::thread;

use futures_lite::StreamExt;
use zbus::message::Type;
use zbus::{Connection, MatchRule, MessageStream};

const ROOF: &str = "com.lantharos.Roof";
const IDLE: &str = "com.lantharos.Roof.Idle";

pub(crate) fn follow(mut changed: impl FnMut(bool) + Send + 'static) {
    thread::Builder::new()
        .name("roof-osd-dimming".into())
        .spawn(move || {
            let followed = zbus::block_on(async {
                let session = Connection::session().await?;
                let rule = MatchRule::builder()
                    .msg_type(Type::Signal)
                    .sender(ROOF)
                    .interface(IDLE)
                    .member("Dimmed")
                    .build()?;
                let mut signals = MessageStream::for_match_rule(rule, &session, None).await?;
                while let Some(signal) = signals.next().await {
                    if let Ok(dimmed) = signal?.body().deserialize::<bool>() {
                        changed(dimmed);
                    }
                }
                Ok::<_, zbus::Error>(())
            });
            if let Err(error) = followed {
                eprintln!("roof-osd: idle dimming can't be followed: {error}");
            }
        })
        .expect("threads start");
}
