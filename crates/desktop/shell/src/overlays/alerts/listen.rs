use kestrel_protocols::alert_shell::client::{
    kestrel_alert_shell_v1::{self, KestrelAlertShellV1},
    kestrel_shell_alert_v1::{self, KestrelShellAlertV1},
};
use serde::Serialize;
use wayland_client::globals::GlobalListContents;
use wayland_client::protocol::wl_registry::WlRegistry;
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle, event_created_child};

#[derive(Serialize)]
pub(super) struct Button {
    label: String,
    role: &'static str,
}

#[derive(Serialize)]
pub(super) struct Field {
    text: String,
    placeholder: String,
}

#[derive(Serialize)]
pub(super) struct Sheet {
    window: String,
    top: u32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Alert {
    pub(super) id: u32,
    title: String,
    message: String,
    buttons: Vec<Button>,
    field: Option<Field>,
    details: Option<String>,
    sheet: Option<Sheet>,
    app_id: Option<String>,
    #[serde(skip)]
    pub(super) resource: KestrelShellAlertV1,
    #[serde(skip)]
    pub(super) done: bool,
}

#[derive(Default)]
pub(super) struct Heard {
    pub(super) alerts: Vec<Alert>,
    pub(super) changed: bool,
    pub(super) bells: u32,
    pub(super) toggled: Option<String>,
}

impl Heard {
    fn alert(&mut self, resource: &KestrelShellAlertV1) -> Option<&mut Alert> {
        self.alerts
            .iter_mut()
            .find(|alert| alert.resource == *resource)
    }
}

impl Dispatch<KestrelAlertShellV1, ()> for Heard {
    fn event(
        heard: &mut Self,
        _: &KestrelAlertShellV1,
        event: kestrel_alert_shell_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            kestrel_alert_shell_v1::Event::Alert { id } => heard.alerts.push(Alert {
                id: id.id().protocol_id(),
                title: String::new(),
                message: String::new(),
                buttons: Vec::new(),
                field: None,
                details: None,
                sheet: None,
                app_id: None,
                resource: id,
                done: false,
            }),
            kestrel_alert_shell_v1::Event::Bell { .. } => heard.bells += 1,
            _ => {}
        }
    }

    event_created_child!(Heard, KestrelAlertShellV1, [
        kestrel_alert_shell_v1::EVT_ALERT_OPCODE => (KestrelShellAlertV1, ()),
    ]);
}

impl Dispatch<KestrelShellAlertV1, ()> for Heard {
    fn event(
        heard: &mut Self,
        resource: &KestrelShellAlertV1,
        event: kestrel_shell_alert_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let kestrel_shell_alert_v1::Event::Dismissed = event {
            resource.destroy();
            heard.alerts.retain(|alert| alert.resource != *resource);
            heard.changed = true;
            return;
        }
        let Some(alert) = heard.alert(resource) else {
            return;
        };
        match event {
            kestrel_shell_alert_v1::Event::Text { title, message } => {
                alert.title = title;
                alert.message = message;
            }
            kestrel_shell_alert_v1::Event::Button { label, role } => {
                let role = match role.into_result() {
                    Ok(kestrel_shell_alert_v1::Role::Default) => "default",
                    Ok(kestrel_shell_alert_v1::Role::Cancel) => "cancel",
                    Ok(kestrel_shell_alert_v1::Role::Destructive) => "destructive",
                    _ => "normal",
                };
                alert.buttons.push(Button { label, role });
            }
            kestrel_shell_alert_v1::Event::Field { text, placeholder } => {
                alert.field = Some(Field { text, placeholder });
            }
            kestrel_shell_alert_v1::Event::Details { text } => alert.details = Some(text),
            kestrel_shell_alert_v1::Event::Sheet {
                window,
                titlebar_height,
            } => {
                alert.sheet = Some(Sheet {
                    window,
                    top: u32::try_from(titlebar_height).unwrap_or(0),
                });
            }
            kestrel_shell_alert_v1::Event::App { app_id } => alert.app_id = Some(app_id),
            kestrel_shell_alert_v1::Event::Done => {
                alert.done = true;
                heard.changed = true;
            }
            _ => {}
        }
    }
}

impl Dispatch<WlRegistry, GlobalListContents> for Heard {
    fn event(
        _: &mut Self,
        _: &WlRegistry,
        _: <WlRegistry as Proxy>::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}
