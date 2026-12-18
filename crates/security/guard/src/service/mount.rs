use super::Showing;
use gio::prelude::SettingsExt;

const REMEMBER: &str = "remember-mount-password";
use serde_json::{Value, json};
use status::peer::refuse_sandboxed;
use std::{collections::HashMap, sync::Arc};
use zbus::{Connection, OwnedVariant, Variant, fdo, interface, message::Header};

pub(super) const NAME: &str = "org.gtk.MountOperationHandler";
pub(super) const PATH: &str = "/org/gtk/MountOperationHandler";
type Answer = (u32, HashMap<String, OwnedVariant>);
pub(super) struct Handler(pub Arc<Showing>);

impl Handler {
    async fn ask(
        &self,
        header: &Header<'_>,
        bus: &Connection,
        mut form: Value,
    ) -> fdo::Result<Answer> {
        refuse_sandboxed(header, bus, "org.Gtk.MountOperationHandler").await?;
        form["kind"] = json!("mount");
        let saving = form["flags"].as_u64().is_some_and(|f| f & 8 != 0);
        if saving {
            form["remember"] = json!(
                settings::Snapshot::current()
                    .flag("/com/lantharos/kestrel/remember-mount-password", false)
            );
        }
        let result = self
            .0
            .show_for(header, bus, "mount", &["mount"], Some(&form))
            .await?;
        let mut response = HashMap::new();
        if let Some(n) = result["choice"].as_i64() {
            response.insert("choice".into(), OwnedVariant::from(n as i32));
        } else if result["accepted"] == true {
            for name in ["username", "domain", "password"] {
                if let Some(value) = result[name].as_str() {
                    response.insert(
                        name.into(),
                        OwnedVariant::try_from(Variant::from(value)).unwrap(),
                    );
                }
            }
            let remember = saving && result["remember"] == true && result["anonymous"] != true;
            if saving && result["anonymous"] != true && form["remember"] != remember {
                let _ = gio::Settings::new("com.lantharos.kestrel").set_boolean(REMEMBER, remember);
            }
            response.insert(
                "password_save".into(),
                OwnedVariant::from(if remember { 2u32 } else { 0 }),
            );
            for name in ["hidden_volume", "system_volume", "anonymous"] {
                response.insert(name.into(), OwnedVariant::from(result[name] == true));
            }
            response.insert(
                "pim".into(),
                OwnedVariant::from(result["pim"].as_u64().unwrap_or(0) as u32),
            );
        } else {
            return Ok((1, response));
        }
        Ok((0, response))
    }
}

#[interface(name = "org.Gtk.MountOperationHandler")]
impl Handler {
    #[allow(clippy::too_many_arguments)]
    async fn ask_password(
        &self,
        _id: String,
        message: String,
        _icon: String,
        user: String,
        domain: String,
        flags: u32,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] bus: &Connection,
    ) -> fdo::Result<Answer> {
        self.ask(
            &header,
            bus,
            json!({"message":message,"user":user,"domain":domain,"flags":flags}),
        )
        .await
    }

    async fn ask_question(
        &self,
        _id: String,
        message: String,
        _icon: String,
        choices: Vec<String>,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] bus: &Connection,
    ) -> fdo::Result<Answer> {
        self.ask(&header, bus, json!({"message":message,"choices":choices}))
            .await
    }

    #[allow(clippy::too_many_arguments)]
    async fn show_processes(
        &self,
        _id: String,
        message: String,
        _icon: String,
        pids: Vec<i32>,
        choices: Vec<String>,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] bus: &Connection,
    ) -> fdo::Result<Answer> {
        refuse_sandboxed(&header, bus, "org.Gtk.MountOperationHandler").await?;
        let apps: Vec<_> = pids
            .iter()
            .take(64)
            .filter_map(|pid| {
                (*pid > 0)
                    .then(|| std::fs::read_to_string(format!("/proc/{pid}/comm")).ok())
                    .flatten()
                    .map(|name| name.trim().to_string())
            })
            .collect();
        self.ask(
            &header,
            bus,
            json!({"message":message,"choices":choices,"apps":apps}),
        )
        .await
    }

    fn close(&self, #[zbus(header)] header: Header<'_>) -> fdo::Result<()> {
        self.0
            .cancel(&super::showing::client_request(&header, "mount")?);
        Ok(())
    }
}
