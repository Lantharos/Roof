use std::sync::Arc;

use serde_json::{Value, json};
use zbus::message::Header;
use zbus::{fdo, interface};

use super::showing::{Showing, client_request};
use status::peer::refuse_sandboxed;

pub(crate) const PATH: &str = "/com/lantharos/Roof/Shortcuts";
const REFUSAL: &str = "Sandboxed apps can't ask about shortcuts";

pub(crate) struct Shortcuts(pub(crate) Arc<Showing>);

impl Shortcuts {
    async fn show(
        &self,
        request: &str,
        asked: Value,
        header: &Header<'_>,
        connection: &zbus::Connection,
    ) -> fdo::Result<Value> {
        refuse_sandboxed(header, connection, REFUSAL).await?;
        self.0
            .show_for(
                header,
                connection,
                request,
                &["dialog", &asked.to_string()],
                None,
            )
            .await
    }
}

fn recorded(said: &Value) -> Vec<(String, Vec<String>)> {
    said["shortcuts"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|shortcut| {
            let accelerators = shortcut["accelerators"]
                .as_array()?
                .iter()
                .filter_map(|accelerator| Some(accelerator.as_str()?.to_owned()))
                .collect();
            Some((shortcut["id"].as_str()?.to_owned(), accelerators))
        })
        .collect()
}

#[interface(name = "com.lantharos.Roof.Shortcuts")]
impl Shortcuts {
    async fn allow(
        &self,
        request: String,
        app_id: String,
        shortcuts: Vec<(String, String)>,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &zbus::Connection,
    ) -> fdo::Result<bool> {
        let shortcuts: Vec<Value> = shortcuts
            .into_iter()
            .map(|(description, keys)| json!({ "description": description, "keys": keys }))
            .collect();
        let asked = json!({ "kind": "bind-shortcuts", "appId": app_id, "shortcuts": shortcuts });
        Ok(self.show(&request, asked, &header, connection).await?["allow"] == true)
    }

    async fn record(
        &self,
        app_id: String,
        shortcuts: Vec<(String, String, Vec<String>)>,
        unavailable: Vec<String>,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &zbus::Connection,
    ) -> fdo::Result<(bool, Vec<(String, Vec<String>)>)> {
        let shortcuts: Vec<Value> = shortcuts
            .into_iter()
            .map(|(id, description, accelerators)| {
                json!({ "id": id, "description": description, "accelerators": accelerators })
            })
            .collect();
        let asked = json!({
            "kind": "record-shortcuts",
            "appId": app_id,
            "shortcuts": shortcuts,
            "unavailable": unavailable,
        });
        let request = format!("record {app_id}");
        let said = self.show(&request, asked, &header, connection).await?;
        Ok((said["saved"] == true, recorded(&said)))
    }

    fn cancel(&self, request: String, #[zbus(header)] header: Header<'_>) -> fdo::Result<()> {
        self.0.cancel(&client_request(&header, &request)?);
        Ok(())
    }
}
