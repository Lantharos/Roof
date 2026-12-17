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

pub(super) struct Agent(pub(super) Arc<Showing>);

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
        _hints: Vec<String>,
        flags: u32,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<Profile, Refusal> {
        check(&header, connection).await?;
        let unavailable = || Refusal::NoSecrets(SECURITY.into());
        if flags & INTERACTION == 0 || setting != SECURITY {
            return Err(unavailable());
        }
        let security = profile.get(SECURITY).ok_or_else(unavailable)?;
        let method = security
            .get("key-mgmt")
            .and_then(|v| <&str>::try_from(v).ok())
            .ok_or_else(unavailable)?;
        let key = match method {
            "wpa-psk" | "wpa-none" | "sae" => "psk".to_owned(),
            "none" => {
                let index = security
                    .get("wep-tx-keyidx")
                    .and_then(|v| u32::try_from(v).ok())
                    .unwrap_or_default();
                format!("wep-key{index}")
            }
            _ => return Err(unavailable()),
        };
        let ssid = profile
            .get("802-11-wireless")
            .and_then(|wifi| wifi.get("ssid"))
            .and_then(|v| Vec::<u8>::try_from(v.try_clone().ok()?).ok())
            .ok_or_else(unavailable)?;
        let name: String = String::from_utf8_lossy(&ssid)
            .chars()
            .filter(|c| !c.is_control())
            .collect();
        let prompt = json!({"kind":"wifi","network":name,"method":method,"rejected":flags & REQUEST_NEW != 0});
        let answer = self
            .0
            .show(&request(&path, &setting), &["wifi"], Some(&prompt))
            .await
            .map_err(|_| unavailable())?;
        let password = answer["password"]
            .as_str()
            .ok_or_else(|| Refusal::UserCanceled("Cancelled".into()))?;
        let value = OwnedVariant::try_from(Variant::from(password)).map_err(|_| unavailable())?;
        Ok(HashMap::from([(setting, HashMap::from([(key, value)]))]))
    }

    async fn cancel_get_secrets(
        &self,
        path: OwnedObjectPath,
        setting: String,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<(), Refusal> {
        check(&header, connection).await?;
        self.0.cancel(&request(&path, &setting));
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
                    &("com.lantharos.Roof", 0u32),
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
