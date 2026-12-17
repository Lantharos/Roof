use kestrel_protocols::access::client::kestrel_access_v1::{Event, Feature, KestrelAccessV1};
use serde_json::json;
use wayland_client::{Connection, Dispatch, QueueHandle};

use super::Heard;

impl Dispatch<KestrelAccessV1, ()> for Heard {
    fn event(
        heard: &mut Self,
        _: &KestrelAccessV1,
        event: Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            Event::Bell => heard.bells += 1,
            Event::KeysToggled { feature, enabled } => {
                let feature = match feature.into_result() {
                    Ok(Feature::StickyKeys) => "sticky",
                    Ok(Feature::SlowKeys) => "slow",
                    _ => return,
                };
                heard.toggled =
                    Some(json!({ "feature": feature, "enabled": enabled != 0 }).to_string());
            }
            _ => {}
        }
    }
}
