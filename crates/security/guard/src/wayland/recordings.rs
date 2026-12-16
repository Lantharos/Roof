use kestrel_protocols::window_recordings::client::{
    kestrel_window_recording_v1::{self, KestrelWindowRecordingV1},
    kestrel_window_recordings_v1::{self, KestrelWindowRecordingsV1},
};
use wayland_client::{Connection, Dispatch, QueueHandle, event_created_child};

use crate::wayland::Heard;

impl Dispatch<KestrelWindowRecordingsV1, ()> for Heard {
    fn event(
        heard: &mut Self,
        _: &KestrelWindowRecordingsV1,
        event: kestrel_window_recordings_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let kestrel_window_recordings_v1::Event::Recording { id, app_id } = event {
            heard.recordings.push((id, app_id));
        }
    }

    event_created_child!(Heard, KestrelWindowRecordingsV1, [
        kestrel_window_recordings_v1::EVT_RECORDING_OPCODE => (KestrelWindowRecordingV1, ()),
    ]);
}

impl Dispatch<KestrelWindowRecordingV1, ()> for Heard {
    fn event(
        heard: &mut Self,
        recording: &KestrelWindowRecordingV1,
        event: kestrel_window_recording_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let kestrel_window_recording_v1::Event::Ended = event {
            heard.ended.push(recording.clone());
        }
    }
}
