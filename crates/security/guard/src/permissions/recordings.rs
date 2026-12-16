use std::collections::HashMap;
use std::sync::Arc;

use kestrel_protocols::window_recordings::client::kestrel_window_recording_v1::KestrelWindowRecordingV1;
use zbus::Connection;

use super::policy::recording_allowed;
use super::sharing::{self, Sharing, Stop, WINDOWS_RECORD, window_capture_grant};

/// The windows apps record, as Kestrel reports them, kept in what is shared.
pub(crate) struct Recordings {
    sharing: Arc<Sharing>,
    shown: HashMap<u64, (KestrelWindowRecordingV1, String)>,
    serial: u64,
}

impl Recordings {
    pub(crate) fn new(sharing: Arc<Sharing>) -> Self {
        Self {
            sharing,
            shown: HashMap::new(),
            serial: 0,
        }
    }

    pub(crate) fn started(
        &mut self,
        bus: &Connection,
        recording: KestrelWindowRecordingV1,
        app: &str,
    ) {
        if !recording_allowed() {
            recording.stop();
            return;
        }
        self.serial += 1;
        let remembered = (!app.is_empty()).then(|| window_capture_grant(app));
        let used = self.sharing.begin(
            app,
            WINDOWS_RECORD,
            remembered,
            Stop::Recording(self.serial),
        );
        self.shown.insert(self.serial, (recording, used));
        zbus::block_on(sharing::announce(bus));
    }

    pub(crate) fn ended(&mut self, bus: &Connection, recording: &KestrelWindowRecordingV1) {
        recording.destroy();
        let Some(key) = self
            .shown
            .iter()
            .find_map(|(key, (shown, _))| (shown == recording).then_some(*key))
        else {
            return;
        };
        if let Some((_, used)) = self.shown.remove(&key)
            && self.sharing.end(&used)
        {
            zbus::block_on(sharing::announce(bus));
        }
    }

    pub(crate) fn stop(&self, key: u64) {
        if let Some((recording, _)) = self.shown.get(&key) {
            recording.stop();
        }
    }
}
