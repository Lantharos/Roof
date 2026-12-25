use futures_lite::StreamExt;
use zbus::message::Type;
use zbus::{Connection, MatchRule, MessageStream};

const SIGN_IN: &str = "com.lantharos.SignIn1";
const SIGN_IN_PATH: &str = "/com/lantharos/SignIn1";
const WITHOUT_SERVICE: [&str; 2] = ["fingerprint", "password"];

/// How an account signs in, best way first, as Luft's sign-in service knows it.
pub struct Ways(Vec<String>);

impl Ways {
    pub async fn of(bus: &Connection, uid: u32) -> Self {
        let asked = bus
            .call_method(Some(SIGN_IN), SIGN_IN_PATH, Some(SIGN_IN), "Ways", &uid)
            .await
            .and_then(|reply| reply.body().deserialize::<Vec<String>>());
        let ways = asked
            .inspect_err(|error| eprintln!("roof: couldn't ask how an account signs in: {error}"))
            .ok()
            .filter(|ways| !ways.is_empty())
            .unwrap_or_else(|| WITHOUT_SERVICE.map(String::from).to_vec());
        Self(ways)
    }

    /// Tells how an account signs in, now and each time that changes.
    pub async fn follow(bus: &Connection, uid: u32, tell: impl Fn(&Self)) -> zbus::Result<()> {
        let rule = MatchRule::builder()
            .msg_type(Type::Signal)
            .sender(SIGN_IN)
            .interface(SIGN_IN)
            .member("Changed")
            .build()?;
        let mut changes = MessageStream::for_match_rule(rule, bus, None).await?;
        tell(&Self::of(bus, uid).await);
        while let Some(change) = changes.next().await {
            if change?.body().deserialize::<u32>()? == uid {
                tell(&Self::of(bus, uid).await);
            }
        }
        Ok(())
    }

    pub fn has(&self, way: &str) -> bool {
        self.0.iter().any(|known| known == way)
    }

    pub fn list(&self) -> &[String] {
        &self.0
    }
}
