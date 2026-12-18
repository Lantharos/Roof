use std::sync::Arc;

use std::collections::HashMap;

use serde_json::{Value, json};
use zbus::message::Header;
use zbus::{OwnedVariant, fdo, interface};

use super::showing::{Showing, client_request};
use status::peer::refuse_sandboxed;

pub(crate) const PATH: &str = "/com/lantharos/Roof/Capture";

const DISPLAYS: u32 = 1;
const WINDOWS: u32 = 2;

pub(crate) struct Capture(pub(crate) Arc<Showing>);

type Sources = Vec<(String, String, String, String)>;
type Extras = HashMap<String, OwnedVariant>;

fn extra<T: TryFrom<OwnedVariant>>(extras: &Extras, key: &str) -> Option<T> {
    extras
        .get(key)
        .and_then(|value| T::try_from(value.clone()).ok())
}

fn answered(said: &Value) -> Extras {
    let owned = |value: zbus::Variant<'_>| {
        OwnedVariant::try_from(value).expect("plain values have no file descriptors")
    };
    if said["confirmed"] != true {
        return Extras::new();
    }
    let devices = said["devices"].as_u64().unwrap_or(0) as u32;
    HashMap::from([
        ("devices".to_owned(), owned(devices.into())),
        (
            "clipboard".to_owned(),
            owned((said["clipboard"] == true).into()),
        ),
        (
            "remember".to_owned(),
            owned((said["remember"] == true).into()),
        ),
    ])
}

fn chosen(said: &Value) -> Sources {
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
        extras: Extras,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &zbus::Connection,
    ) -> fdo::Result<(Sources, Extras)> {
        refuse_sandboxed(&header, connection, "Sandboxed apps can't open the picker").await?;
        let (purpose, types, multiple) = wanted;
        let asked = json!({
            "kind": "capture",
            "purpose": purpose,
            "appId": app_id,
            "displays": types & DISPLAYS != 0,
            "windows": types & WINDOWS != 0,
            "multiple": multiple,
            "devices": extra::<u32>(&extras, "devices").unwrap_or(0),
            "clipboard": extra::<bool>(&extras, "clipboard").unwrap_or(false),
            "remember": extra::<bool>(&extras, "remember"),
        });
        let said = self
            .0
            .show_for(
                &header,
                connection,
                &request,
                &["dialog", &asked.to_string()],
                None,
            )
            .await?;
        Ok((chosen(&said), answered(&said)))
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
            .show_for(
                &header,
                connection,
                &request,
                &["pick", &screenshot, &layout],
                None,
            )
            .await?;
        let channel = |index: usize| said["color"][index].as_f64();
        Ok(match (channel(0), channel(1), channel(2)) {
            (Some(red), Some(green), Some(blue)) => (true, (red, green, blue)),
            _ => (false, (0.0, 0.0, 0.0)),
        })
    }

    fn cancel(&self, request: String, #[zbus(header)] header: Header<'_>) -> fdo::Result<()> {
        self.0.cancel(&client_request(&header, &request)?);
        Ok(())
    }
}
