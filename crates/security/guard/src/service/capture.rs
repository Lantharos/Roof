use std::sync::Arc;

use serde_json::Value;
use zbus::message::Header;
use zbus::{fdo, interface};

use super::callers::refuse_sandboxed;
use super::showing::Showing;

pub(crate) const PATH: &str = "/com/lantharos/Roof/Capture";

pub(crate) struct Capture(pub(crate) Arc<Showing>);

fn chosen(said: &Value) -> Vec<(String, String, String, String)> {
    said["sources"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|source| {
            let text = |key: &str| source[key].as_str().unwrap_or_default().to_owned();
            Some((
                source["kind"].as_str()?.to_owned(),
                source["id"].as_str()?.to_owned(),
                text("appId"),
                text("title"),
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
    ) -> fdo::Result<Vec<(String, String, String, String)>> {
        refuse_sandboxed(&header, connection, "Sandboxed apps can't open the picker").await?;
        let (purpose, types, multiple) = wanted;
        let types = types.to_string();
        let mut args = vec!["capture", &purpose, &app_id, &types];
        if multiple {
            args.push("multiple");
        }
        Ok(chosen(&self.0.show(&request, &args, None).await?))
    }

    async fn pick_color(
        &self,
        request: String,
        screenshot: String,
        layout: Vec<(String, u32, u32, u32, u32)>,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &zbus::Connection,
    ) -> fdo::Result<(bool, (f64, f64, f64))> {
        refuse_sandboxed(&header, connection, "Sandboxed apps can't pick colours").await?;
        let layout: String = layout
            .iter()
            .map(|(name, x, y, width, height)| format!("{name} {x} {y} {width} {height}\n"))
            .collect();
        let said = self
            .0
            .show(&request, &["pick", &screenshot, &layout], None)
            .await?;
        let channel = |index: usize| said["color"][index].as_f64();
        Ok(match (channel(0), channel(1), channel(2)) {
            (Some(red), Some(green), Some(blue)) => (true, (red, green, blue)),
            _ => (false, (0.0, 0.0, 0.0)),
        })
    }

    fn cancel(&self, request: String) {
        self.0.cancel(&request);
    }
}
