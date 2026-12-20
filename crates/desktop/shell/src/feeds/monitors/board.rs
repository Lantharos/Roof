use super::Layout;
use adler::Update;
use kestrel_protocols::workspaces::client::kestrel_workspace_manager_v1::{
    self, KestrelWorkspaceManagerV1,
};
use serde_json::{Value, json};
use wayland_client::{Connection, Dispatch, QueueHandle};

impl Dispatch<KestrelWorkspaceManagerV1, ()> for Layout {
    fn event(
        layout: &mut Self,
        _: &KestrelWorkspaceManagerV1,
        event: kestrel_workspace_manager_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let kestrel_workspace_manager_v1::Event::Board { shown, entered } = event {
            layout.board = Some((shown != 0, entered));
        }
    }
}

impl Layout {
    pub(super) fn board_update(&mut self) -> Option<Update> {
        let (shown, entered) = self.board.take()?;
        Some(Update {
            topic: "board",
            json: json!({"shown":shown,"entered":entered}).to_string(),
        })
    }
}

pub(super) fn request(manager: &KestrelWorkspaceManagerV1, body: &str) {
    match serde_json::from_str(body) {
        Ok(Value::Number(progress)) => {
            if let Some(progress) = progress.as_f64() {
                manager.track_board(progress)
            }
        }
        Ok(Value::Bool(shown)) => manager.set_board(u32::from(shown)),
        Ok(Value::String(identifier)) => manager.enter_window(identifier),
        _ => {}
    }
}
