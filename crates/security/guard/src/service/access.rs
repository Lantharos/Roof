use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use serde_json::json;
use zbus::message::Header;
use zbus::{fdo, interface};

use super::showing::{Showing, client_request};
use crate::permissions::Focus;
use status::peer::refuse_sandboxed;

pub(crate) const PATH: &str = "/com/lantharos/Roof/Access";

pub(crate) struct Access {
    pub(crate) showing: Arc<Showing>,
    pub(crate) focus: Arc<Focus>,
    pub(crate) open: AtomicBool,
}

struct Closing<'a>(&'a AtomicBool);

impl Drop for Closing<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Relaxed);
    }
}

#[interface(name = "com.lantharos.Roof.Access")]
impl Access {
    async fn ask(
        &self,
        request: String,
        app_id: String,
        words: (String, String, String, String, String, String),
        choices: Vec<(String, String, bool)>,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &zbus::Connection,
    ) -> fdo::Result<(bool, HashMap<String, bool>)> {
        refuse_sandboxed(&header, connection, "Sandboxed apps can't ask for access").await?;
        if !app_id.is_empty() && !self.focus.shows(&app_id) {
            return Err(fdo::Error::AccessDenied(
                "Only the app in front can ask for access".into(),
            ));
        }
        if self.open.swap(true, Ordering::Relaxed) {
            return Err(fdo::Error::LimitsExceeded(
                "Another app is already asking for access".into(),
            ));
        }
        let _closing = Closing(&self.open);
        let (title, subtitle, body, grant, deny, icon) = words;
        let listed: Vec<_> = choices
            .iter()
            .map(|(id, label, checked)| json!({ "id": id, "label": label, "checked": checked }))
            .collect();
        let asked = json!({
            "kind": "access",
            "appId": app_id,
            "title": title,
            "subtitle": subtitle,
            "body": body,
            "grant": grant,
            "deny": deny,
            "icon": icon,
            "choices": listed,
        });
        let said = self
            .showing
            .show_for(
                &header,
                connection,
                &request,
                &["dialog", &asked.to_string()],
                None,
            )
            .await?;
        let allowed = said["allow"] == true;
        let picked = choices
            .into_iter()
            .filter(|_| allowed)
            .map(|(id, ..)| {
                let checked = said["choices"][&id] == true;
                (id, checked)
            })
            .collect();
        Ok((allowed, picked))
    }

    fn cancel(&self, request: String, #[zbus(header)] header: Header<'_>) -> fdo::Result<()> {
        self.showing.cancel(&client_request(&header, &request)?);
        Ok(())
    }
}
