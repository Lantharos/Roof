use std::sync::Arc;

use serde_json::Value;
use zbus::message::Header;
use zbus::{fdo, interface};

use super::callers::refuse_sandboxed;
use super::showing::Showing;

pub(crate) const PATH: &str = "/com/lantharos/Roof/Capture";

pub(crate) struct Capture(pub(crate) Arc<Showing>);

fn chosen(said: &Value) -> Vec<(String, String)> {
    said["sources"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|source| {
            Some((
                source["kind"].as_str()?.to_owned(),
                source["id"].as_str()?.to_owned(),
            ))
        })
        .collect()
}

#[interface(name = "com.lantharos.Roof.Capture")]
impl Capture {
    async fn choose(
        &self,
        request: String,
        app_id: String,
        wanted: (String, u32, bool),
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &zbus::Connection,
    ) -> fdo::Result<Vec<(String, String)>> {
        refuse_sandboxed(&header, connection, "Sandboxed apps can't open the picker").await?;
        let (purpose, types, multiple) = wanted;
        let types = types.to_string();
        let mut args = vec!["capture", &purpose, &app_id, &types];
        if multiple {
            args.push("multiple");
        }
        Ok(chosen(&self.0.show(&request, &args).await?))
    }

    fn cancel(&self, request: String) {
        self.0.cancel(&request);
    }
}
