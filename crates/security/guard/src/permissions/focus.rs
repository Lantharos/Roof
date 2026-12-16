use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Default)]
pub(crate) struct Window {
    app_id: Mutex<String>,
    sandboxed: Mutex<Option<String>>,
}

impl Window {
    pub(crate) fn name(&self, app_id: String) {
        *self.app_id.lock().expect("never poisoned") = app_id;
    }

    pub(crate) fn sandbox(&self, sandboxed: Option<String>) {
        *self.sandboxed.lock().expect("never poisoned") = sandboxed;
    }

    fn sandboxed(&self) -> Option<String> {
        self.sandboxed.lock().expect("never poisoned").clone()
    }

    fn is(&self, app: &str) -> bool {
        *self.app_id.lock().expect("never poisoned") == app
            || self.sandboxed().is_some_and(|sandboxed| sandboxed == app)
    }
}

#[derive(Default)]
struct Front {
    window: Option<Arc<Window>>,
    left: HashMap<String, Instant>,
}

/// The window with the keyboard, and when sandboxed apps last had it.
#[derive(Default)]
pub(crate) struct Focus(Mutex<Front>);

impl Focus {
    pub(crate) fn activated(&self, window: &Arc<Window>, active: bool) {
        let mut front = self.front();
        let shown = front
            .window
            .as_ref()
            .is_some_and(|shown| Arc::ptr_eq(shown, window));
        if active && !shown {
            front.leave();
            front.window = Some(window.clone());
        } else if !active && shown {
            front.leave();
        }
    }

    pub(crate) fn shows(&self, app: &str) -> bool {
        self.front()
            .window
            .as_ref()
            .is_some_and(|window| window.is(app))
    }

    pub(crate) fn lately_shows(&self, app: &str, within: Duration) -> bool {
        let front = self.front();
        front
            .window
            .as_ref()
            .and_then(|window| window.sandboxed())
            .is_some_and(|sandboxed| sandboxed == app)
            || front
                .left
                .get(app)
                .is_some_and(|left| left.elapsed() < within)
    }

    fn front(&self) -> std::sync::MutexGuard<'_, Front> {
        self.0.lock().expect("never poisoned")
    }
}

impl Front {
    fn leave(&mut self) {
        if let Some(app) = self.window.take().and_then(|window| window.sandboxed()) {
            self.left.insert(app, Instant::now());
        }
    }
}
