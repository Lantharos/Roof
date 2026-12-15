use kestrel_protocols::shortcuts::client::{
    kestrel_shortcut_inhibit_prompter_v1::{self, KestrelShortcutInhibitPrompterV1},
    kestrel_shortcut_inhibit_request_v1::{self, KestrelShortcutInhibitRequestV1},
};
use wayland_client::{Connection, Dispatch, QueueHandle, event_created_child};

use crate::wayland::{Asked, Heard};

impl Dispatch<KestrelShortcutInhibitPrompterV1, ()> for Heard {
    fn event(
        heard: &mut Self,
        _: &KestrelShortcutInhibitPrompterV1,
        event: kestrel_shortcut_inhibit_prompter_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let kestrel_shortcut_inhibit_prompter_v1::Event::Request {
            id,
            app_id,
            title,
            pid,
        } = event
        else {
            return;
        };
        heard.asked.push(Asked {
            request: id,
            app_id,
            title,
            pid,
        });
    }

    event_created_child!(Heard, KestrelShortcutInhibitPrompterV1, [
        kestrel_shortcut_inhibit_prompter_v1::EVT_REQUEST_OPCODE => (KestrelShortcutInhibitRequestV1, ()),
    ]);
}

impl Dispatch<KestrelShortcutInhibitRequestV1, ()> for Heard {
    fn event(
        heard: &mut Self,
        request: &KestrelShortcutInhibitRequestV1,
        event: kestrel_shortcut_inhibit_request_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let kestrel_shortcut_inhibit_request_v1::Event::Cancelled = event {
            heard.cancelled.push(request.clone());
        }
    }
}
