use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use async_io::Timer;
use futures_lite::future;
use zbus::{OwnedVariant as OwnedValue, Variant as Value};

use super::apps;
use super::desk::{Desk, Window};
use crate::L10N;
use crate::access::Level;
use crate::errors::{Answer, TandemError};
use i18n::t;

const IN_FRONT: Duration = Duration::from_millis(1500);

pub(crate) type Described = HashMap<String, OwnedValue>;

pub(crate) struct Picture {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) scale: f64,
}

pub(crate) struct Windows {
    desk: Arc<Desk>,
}

fn owned(value: Value<'_>) -> OwnedValue {
    value
        .try_into()
        .expect("plain values have no file descriptors")
}

impl Windows {
    pub(crate) fn new(desk: Arc<Desk>) -> Self {
        Self { desk }
    }

    pub(crate) async fn inspect(
        &self,
        connection: &zbus::Connection,
        window: &Window,
    ) -> Answer<String> {
        let id = window.id;
        if !window.semantics {
            if window.pid == 0
                || window.title.trim().is_empty()
                || self.listed().iter().any(|other| {
                    other.id != id
                        && other.pid == window.pid
                        && other.title.trim() == window.title.trim()
                })
            {
                return Ok("[]".into());
            }
            return Ok(super::accessibility::inspect(connection, window, self.desk.scale()).await);
        }
        let (socket, reply) = std::os::unix::net::UnixDatagram::pair()?;
        let socket = async_io::Async::new(socket)?;
        self.desk
            .order(super::desk::Order::Inspect(id, reply.into()));
        let mut buffer = vec![0; 150_000];
        future::or(
            async {
                let len = socket.recv(&mut buffer).await?;
                buffer.truncate(len);
                String::from_utf8(buffer).map_err(|e| std::io::Error::other(e).into())
            },
            async {
                Timer::after(Duration::from_millis(350)).await;
                Ok("[]".into())
            },
        )
        .await
    }

    /// Notes that the agent looks at a window, or at the whole screen.
    pub(crate) fn sees(&self, window: Option<u64>) {
        self.desk.order(super::desk::Order::Sees(window));
    }

    pub(crate) fn caption(&self, text: String, at: Option<[i32; 2]>) {
        self.desk.order(super::desk::Order::Caption(text, at));
    }

    pub(crate) async fn draw(
        &self,
        id: u64,
        kind: String,
        mut points: Vec<i32>,
        text: String,
    ) -> Answer<()> {
        let picture = self.picture(id).await?;
        let valid = match kind.as_str() {
            "circle" | "arrow" => points.len() == 4 && points[..2] != points[2..],
            "stroke" => (4..=512).contains(&points.len()) && points.len().is_multiple_of(2),
            "label" => points.len() == 2 && !text.is_empty(),
            "inside" => matches!(points.len(), 0 | 2) && !text.is_empty(),
            "say" | "above" => points.is_empty() && !text.is_empty(),
            _ => false,
        };
        if !valid
            || text.len() > 240
            || text.chars().any(char::is_control)
            || points
                .as_chunks::<2>()
                .0
                .iter()
                .any(|p| p[0] as u32 >= picture.width || p[1] as u32 >= picture.height)
        {
            return Err(TandemError::InvalidArgs(t!(L10N, "tandem-error-drawing")));
        }
        for p in &mut points {
            *p = (f64::from(*p) / picture.scale).floor() as i32
        }
        self.desk
            .order(super::desk::Order::Draw(id, kind, points, text));
        Ok(())
    }

    pub(crate) fn mark(&self, id: u64, area: [i32; 4]) {
        self.desk.order(super::desk::Order::Mark(id, area));
    }

    pub(crate) fn listed(&self) -> Vec<Window> {
        self.desk.model().windows.clone()
    }

    pub(crate) fn by_id(&self, id: u64) -> Answer<Window> {
        self.listed()
            .into_iter()
            .find(|window| window.id == id)
            .ok_or_else(|| {
                TandemError::NotFound(t!(L10N, "tandem-error-no-window-id", id = id.to_string()))
            })
    }

    pub(crate) async fn measure(&self) {
        self.desk.measure().await;
    }

    pub(crate) async fn picture(&self, id: u64) -> Answer<Picture> {
        self.measure().await;
        Ok(self.picture_of(&self.by_id(id)?))
    }

    fn picture_of(&self, window: &Window) -> Picture {
        let scale = self.desk.scale();
        let (width, height) = window.frame.unwrap_or_default();
        let pixels = |length: i32| (f64::from(length.max(0)) * scale).ceil() as u32;
        Picture {
            width: pixels(width),
            height: pixels(height),
            scale,
        }
    }

    pub(crate) fn describe(
        &self,
        window: &Window,
        level: Option<Level>,
        handle: &str,
    ) -> Described {
        let picture = self.picture_of(window);
        let title = if level.is_some() {
            window.title.as_str()
        } else {
            ""
        };
        HashMap::from([
            ("id".into(), owned(window.id.into())),
            ("app".into(), owned(window.app_id.as_str().into())),
            ("name".into(), owned(apps::name(&window.app_id).into())),
            ("title".into(), owned(title.into())),
            ("width".into(), owned(picture.width.into())),
            ("height".into(), owned(picture.height.into())),
            ("scale".into(), owned(picture.scale.into())),
            ("focused".into(), owned(window.activated.into())),
            ("independent".into(), owned(window.independent.into())),
            ("workspace".into(), owned(window.away.into())),
            ("paused".into(), owned(window.paused.into())),
            (
                "access".into(),
                owned(level.map_or("ask", Level::name).into()),
            ),
            ("handle".into(), owned(handle.into())),
        ])
    }

    /// Waits until a window `owned` picks shows, the time runs out, or
    /// `ended` resolves.
    pub(crate) async fn wait_for(
        &self,
        owned: impl Fn(&Window) -> bool,
        timeout: Duration,
        ended: impl Future<Output = ()>,
    ) -> Answer<Window> {
        let found = async {
            loop {
                let changed = self.desk.changed.listen();
                if let Some(window) = self.listed().into_iter().find(|window| owned(window)) {
                    return Ok(window);
                }
                changed.await;
            }
        };
        let expired = async {
            Timer::after(timeout).await;
            let seconds = timeout.as_secs_f64();
            Err(TandemError::TimedOut(t!(
                L10N,
                "tandem-error-no-window-in-time",
                duration = format!("{seconds} s")
            )))
        };
        let quit = async {
            ended.await;
            Err(TandemError::Failed(t!(
                L10N,
                "tandem-error-ended-before-window"
            )))
        };
        future::or(found, future::or(expired, quit)).await
    }

    pub(crate) async fn bring_forward(&self, id: u64) -> Answer<()> {
        let deadline = Instant::now() + IN_FRONT;
        if !self.by_id(id)?.activated {
            self.desk.activate(id);
        }
        loop {
            let changed = self.desk.changed.listen();
            if self.by_id(id)?.activated {
                return Ok(());
            }
            let late = async {
                Timer::at(deadline).await;
                true
            };
            if future::or(
                async {
                    changed.await;
                    false
                },
                late,
            )
            .await
            {
                return Err(TandemError::Busy(t!(L10N, "tandem-error-not-in-front")));
            }
        }
    }
}
