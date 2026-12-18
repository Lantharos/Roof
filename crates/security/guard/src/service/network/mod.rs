mod storage;
mod vpn;
use std::collections::HashMap;
use std::pin::pin;
use std::sync::Arc;

use futures_lite::StreamExt;
use serde_json::json;
use zbus::fdo::DBusProxy;
use zbus::message::Header;
use zbus::{Connection, DBusError, OwnedObjectPath, OwnedVariant, Variant, interface};

use super::{Showing, require_owner};

pub(super) const PATH: &str = "/org/freedesktop/NetworkManager/SecretAgent";
const MANAGER: &str = "org.freedesktop.NetworkManager";
const SECURITY: &str = "802-11-wireless-security";
const INTERACTION: u32 = 1;
const REQUEST_NEW: u32 = 2;

type Profile = HashMap<String, HashMap<String, OwnedVariant>>;

#[derive(DBusError, Debug)]
#[zbus(prefix = "org.freedesktop.NetworkManager.SecretAgent")]
enum Refusal {
    #[zbus(error)]
    ZBus(zbus::Error),
    NoSecrets(String),
    PermissionDenied(String),
    UserCanceled(String),
}

type Fields = HashMap<String, OwnedVariant>;
type Values = HashMap<String, String>;
pub(super) struct Agent {
    showing: Arc<Showing>,
    session: Connection,
    active: std::sync::Mutex<HashMap<String, async_channel::Sender<()>>>,
}

fn string<'a>(fields: &'a Fields, key: &str) -> Option<&'a str> {
    <&str>::try_from(fields.get(key)?).ok()
}

fn dictionary(fields: &Fields, key: &str) -> Values {
    fields
        .get(key)
        .and_then(|v| Values::try_from(v.clone()).ok())
        .unwrap_or_default()
}

fn unavailable() -> Refusal {
    Refusal::NoSecrets(MANAGER.into())
}
fn cancelled() -> Refusal {
    Refusal::UserCanceled(MANAGER.into())
}

impl Agent {
    pub(super) fn new(showing: Arc<Showing>, session: Connection) -> Self {
        Self {
            showing,
            session,
            active: Default::default(),
        }
    }

    async fn ask(&self, id: &str, prompt: serde_json::Value) -> Result<Values, Refusal> {
        let mut answer = self
            .showing
            .show(id, &["credentials"], Some(&prompt))
            .await
            .map_err(|_| unavailable())?;
        serde_json::from_value(answer["values"].take()).map_err(|_| cancelled())
    }

    async fn resolve(
        &self,
        id: &str,
        profile: &Profile,
        setting: &str,
        hints: &[String],
        flags: u32,
    ) -> Result<Profile, Refusal> {
        let connection = profile.get("connection").ok_or_else(unavailable)?;
        let uuid = string(connection, "uuid").ok_or_else(unavailable)?;
        let name = string(connection, "id").unwrap_or_default();
        let mut which = setting;
        let mut fields = profile.get(which).ok_or_else(unavailable)?;
        if which == SECURITY
            && matches!(
                string(fields, "key-mgmt"),
                Some("wpa-eap" | "wpa-eap-suite-b-192" | "ieee8021x")
            )
            && string(fields, "auth-alg") != Some("leap")
        {
            which = "802-1x";
            fields = profile.get(which).ok_or_else(unavailable)?;
        }
        let mut known = storage::read(&self.session, uuid, which)
            .await
            .unwrap_or_default();
        if which == "vpn" {
            known.extend(dictionary(fields, "secrets"));
            let vpn = vpn::Vpn {
                agent: self,
                id,
                uuid,
                name,
                hints,
                flags,
            };
            let answer = vpn.run(fields, known).await?;
            let secrets =
                OwnedVariant::try_from(Variant::from(answer)).map_err(|_| unavailable())?;
            return Ok(HashMap::from([(
                which.into(),
                HashMap::from([("secrets".into(), secrets)]),
            )]));
        }
        let mut method = which;
        let mut requested = Vec::new();
        match which {
            SECURITY => {
                method = string(fields, "key-mgmt").ok_or_else(unavailable)?;
                requested.push(match method {
                    "wpa-psk" | "wpa-none" | "sae" => "psk".into(),
                    "none" => format!(
                        "wep-key{}",
                        fields
                            .get("wep-tx-keyidx")
                            .and_then(|v| u32::try_from(v).ok())
                            .unwrap_or_default()
                    ),
                    "ieee8021x" => "leap-password".into(),
                    _ => return Err(unavailable()),
                });
            }
            "802-1x" => {
                requested.extend(
                    hints
                        .iter()
                        .filter(|s| {
                            matches!(
                                s.as_str(),
                                "password"
                                    | "private-key-password"
                                    | "phase2-private-key-password"
                                    | "pin"
                            )
                        })
                        .cloned(),
                );
                if requested.is_empty() {
                    let tls = fields
                        .get("eap")
                        .and_then(|v| Vec::<String>::try_from(v.clone()).ok())
                        .is_some_and(|e| e.iter().any(|s| s == "tls"));
                    requested.push(
                        if tls {
                            "private-key-password"
                        } else {
                            "password"
                        }
                        .into(),
                    );
                }
            }
            "pppoe" | "cdma" | "gsm" | "adsl" | "ppp" | "macsec" => requested.push(
                if hints.iter().any(|h| h == "pin") {
                    "pin"
                } else if which == "macsec" {
                    "mka-cak"
                } else {
                    "password"
                }
                .into(),
            ),
            _ => return Err(unavailable()),
        }
        let renew = flags & REQUEST_NEW != 0;
        let mut response = Values::new();
        let mut form = Vec::new();
        for key in requested {
            if !renew && let Some(value) = known.remove(&key) {
                response.insert(key, value);
            } else {
                form.push(json!({"name":key,"kind":"password"}));
            }
        }
        if !form.is_empty() {
            if flags & INTERACTION == 0 {
                return Err(unavailable());
            }
            if which == "pppoe" {
                for key in ["service", "username"] {
                    form.insert(0,json!({"name":key,"value":string(fields,key).unwrap_or_default(),"kind":"text","optional":key=="service"}));
                }
            }
            let prompt = json!({"kind":"credentials","network":name,"method":method,"rejected":renew,"fields":form,"identity":string(fields,"identity")});
            response.extend(self.ask(id, prompt).await?);
        }
        let answers = response
            .into_iter()
            .map(|(k, v)| (k, OwnedVariant::try_from(Variant::from(v)).unwrap()))
            .collect();
        Ok(HashMap::from([(which.into(), answers)]))
    }
}

fn request(path: &OwnedObjectPath, setting: &str) -> String {
    format!("wifi:{path}:{setting}")
}

async fn check(header: &Header<'_>, connection: &Connection) -> Result<(), Refusal> {
    require_owner(MANAGER, 0, header, connection)
        .await
        .map_err(|_| Refusal::PermissionDenied(MANAGER.into()))
}

#[interface(name = "org.freedesktop.NetworkManager.SecretAgent")]
impl Agent {
    #[allow(clippy::too_many_arguments)]
    async fn get_secrets(
        &self,
        profile: Profile,
        path: OwnedObjectPath,
        setting: String,
        hints: Vec<String>,
        flags: u32,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<Profile, Refusal> {
        check(&header, connection).await?;
        let id = request(&path, &setting);
        let (send, cancel) = async_channel::bounded(1);
        if let Some(previous) = self.active.lock().unwrap().insert(id.clone(), send.clone()) {
            let _ = previous.try_send(());
        }
        let result = futures_lite::future::or(
            async {
                let _ = cancel.recv().await;
                Err(cancelled())
            },
            self.resolve(&id, &profile, &setting, &hints, flags),
        )
        .await;
        let mut active = self.active.lock().unwrap();
        if active
            .get(&id)
            .is_some_and(|current| current.same_channel(&send))
        {
            active.remove(&id);
        }
        result
    }

    async fn save_secrets(
        &self,
        profile: Profile,
        _path: OwnedObjectPath,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<(), Refusal> {
        check(&header, connection).await?;
        storage::update(&self.session, &profile, false).await?;
        Ok(())
    }

    async fn delete_secrets(
        &self,
        profile: Profile,
        _path: OwnedObjectPath,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<(), Refusal> {
        check(&header, connection).await?;
        storage::update(&self.session, &profile, true).await?;
        Ok(())
    }

    async fn cancel_get_secrets(
        &self,
        path: OwnedObjectPath,
        setting: String,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<(), Refusal> {
        check(&header, connection).await?;
        let id = request(&path, &setting);
        if let Some(send) = self.active.lock().unwrap().remove(&id) {
            let _ = send.try_send(());
        }
        self.showing.cancel(&id);
        Ok(())
    }
}

pub(super) async fn follow(system: Connection) {
    let watching = async {
        let mut owners = pin!(
            DBusProxy::new(&system)
                .await?
                .receive_name_owner_changed_with_args(&[(0, MANAGER)])
                .await?
        );
        loop {
            if let Err(error) = system
                .call_method(
                    Some(MANAGER),
                    "/org/freedesktop/NetworkManager/AgentManager",
                    Some("org.freedesktop.NetworkManager.AgentManager"),
                    "RegisterWithCapabilities",
                    &("com.lantharos.Roof", 1u32),
                )
                .await
            {
                eprintln!("guard: NetworkManager didn't register its agent: {error}");
            }
            loop {
                match owners.next().await {
                    None => return zbus::Result::Ok(()),
                    Some(change) if change.args().is_ok_and(|args| args.new_owner.is_some()) => {
                        break;
                    }
                    Some(_) => {}
                }
            }
        }
    };
    if let Err(error) = watching.await {
        eprintln!("guard: NetworkManager isn't followed: {error}");
    }
}
