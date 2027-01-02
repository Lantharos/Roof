use std::collections::HashMap;
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;

use rustix::pipe::{PipeFlags, pipe_with};
use settings::Snapshot;
use wallpaper::{Mode, Style, fit, wake};

use crate::wallpaper::buffers::Buffer;
use crate::wallpaper::pictures::{self, Frames, Job, Look, Target};
use crate::wallpaper::{Error, Wall};

type Done = (Job, Result<Look, Error>);

struct Drawn {
    path: PathBuf,
    style: Style,
    targets: Vec<Target>,
    shared: Option<Rc<Buffer>>,
    composed: HashMap<u32, Rc<Buffer>>,
    focus: (f64, f64),
}

impl Drawn {
    fn buffer(&self, name: u32) -> Option<Rc<Buffer>> {
        self.shared
            .as_ref()
            .or_else(|| self.composed.get(&name))
            .cloned()
    }
}

pub(crate) struct Drawing {
    drawn: Option<Drawn>,
    failed: Option<(PathBuf, Style, Vec<Target>)>,
    working: bool,
    sender: Sender<Done>,
    results: Receiver<Done>,
    woken: OwnedFd,
    wake: std::sync::Arc<OwnedFd>,
}

fn same_targets(first: &[Target], second: &[Target]) -> bool {
    first.len() == second.len()
        && first.iter().zip(second).all(|(first, second)| {
            first.name == second.name
                && first.physical == second.physical
                && first.rect == second.rect
        })
}

/// The one buffer of a zoomed or stretched picture only depends on the widest
/// and the tallest display, so it stays through other changes to the displays.
fn same_buffer(style: Style, first: &[Target], second: &[Target]) -> bool {
    let largest = |targets: &[Target]| {
        targets.iter().fold((0, 0), |(width, height), target| {
            (width.max(target.physical.0), height.max(target.physical.1))
        })
    };
    matches!(style, Style::Zoom | Style::Stretched) && largest(first) == largest(second)
}

fn targets(wall: &Wall) -> Vec<Target> {
    wall.desk
        .screens
        .iter()
        .filter(|screen| {
            screen
                .layer
                .as_ref()
                .is_some_and(|layer| layer.size.is_some())
        })
        .map(|screen| Target {
            name: screen.name,
            physical: screen.physical(),
            rect: screen.rect(),
        })
        .collect()
}

impl Drawing {
    pub(crate) fn new() -> Result<Self, Error> {
        let (woken, wake) = pipe_with(PipeFlags::NONBLOCK | PipeFlags::CLOEXEC)?;
        let (sender, results) = channel();
        Ok(Self {
            drawn: None,
            failed: None,
            working: false,
            sender,
            results,
            woken,
            wake: std::sync::Arc::new(wake),
        })
    }

    pub(crate) fn fd(&self) -> BorrowedFd<'_> {
        self.woken.as_fd()
    }

    pub(crate) fn want(&mut self, wall: &mut Wall, snapshot: &Snapshot) {
        let mode = Mode::current(snapshot);
        let Some(path) = settings::to_path(&mode.picture(snapshot)) else {
            return;
        };
        let style = Style::current(snapshot);
        let focus = mode.focus(snapshot);
        let targets = targets(wall);
        if targets.is_empty() {
            return;
        }
        if let Some(drawn) = self.drawn.as_mut()
            && drawn.path == path
            && drawn.style == style
        {
            let moved = !same_targets(&drawn.targets, &targets);
            if !moved || same_buffer(style, &drawn.targets, &targets) {
                self.failed = None;
                let refocused = drawn.focus != focus && style == Style::Zoom;
                let returned = targets.iter().any(|target| !wall.shows(target.name));
                if moved || refocused || returned {
                    drawn.focus = focus;
                    drawn.targets = targets;
                    wall.place(drawn);
                }
                return;
            }
        }
        if self.working
            || self
                .failed
                .as_ref()
                .is_some_and(|(p, s, t)| *p == path && *s == style && same_targets(t, &targets))
        {
            return;
        }
        self.working = true;
        let (sender, wake) = (self.sender.clone(), self.wake.clone());
        let first = self.drawn.is_none();
        let job = Job {
            path,
            fallback: first
                .then(|| settings::default_text(mode.picture_key()))
                .flatten()
                .and_then(|picture| settings::to_path(&picture)),
            style,
            targets,
            first,
        };
        thread::spawn(move || {
            pictures::prepare(job, |job, look| {
                let _ = sender.send((job, look));
                let _ = rustix::io::write(&*wake, &[1]);
            });
        });
    }

    pub(crate) fn finish(
        &mut self,
        wall: &mut Wall,
        snapshot: &Snapshot,
        appearance: &mut crate::appearance::Appearance,
    ) {
        wake::drain(&self.woken);
        while let Ok((job, look)) = self.results.try_recv() {
            self.working = false;
            let look = match look {
                Ok(look) => look,
                Err(error) => {
                    eprintln!("wallpaper: couldn't open {}: {error}", job.path.display());
                    self.failed = Some((job.path, job.style, job.targets));
                    continue;
                }
            };
            let crossfade = self
                .drawn
                .as_ref()
                .is_some_and(|drawn| drawn.path != job.path || drawn.style != job.style);
            let mut drawn = Drawn {
                path: job.path,
                style: job.style,
                targets: job.targets,
                shared: None,
                composed: HashMap::new(),
                focus: Mode::current(snapshot).focus(snapshot),
            };
            appearance.sample(&look.samples);
            appearance.update(snapshot);
            let uploaded = match look.frames {
                Frames::Shared(frame) => Buffer::new(wall, &frame).map(|buffer| {
                    drawn.shared = Some(Rc::new(buffer));
                }),
                Frames::Composed(composed) => composed.iter().try_for_each(|(name, frame)| {
                    let buffer = Buffer::new(wall, frame)?;
                    drawn.composed.insert(*name, Rc::new(buffer));
                    Ok(())
                }),
            };
            if let Err(error) = uploaded {
                eprintln!("wallpaper: the wallpaper can't be shown: {error}");
                self.failed = Some((drawn.path, drawn.style, drawn.targets));
                continue;
            }
            self.failed = None;
            for target in &drawn.targets {
                if let Some(buffer) = drawn.buffer(target.name) {
                    let fade = crossfade && wall.shows(target.name);
                    wall.show(target.name, buffer, source(&drawn, target, wall), fade);
                }
            }
            self.drawn = Some(drawn);
        }
    }
}

impl Wall {
    fn place(&mut self, drawn: &Drawn) {
        for target in &drawn.targets {
            let source = source(drawn, target, self);
            if self.shows(target.name) {
                self.reframe(target.name, source);
            } else if let Some(buffer) = drawn.buffer(target.name) {
                self.show(target.name, buffer, source, false);
            }
        }
    }
}

fn source(drawn: &Drawn, target: &Target, wall: &Wall) -> Option<fit::Rect> {
    let buffer = drawn.shared.as_ref()?;
    let content = (f64::from(buffer.size.0), f64::from(buffer.size.1));
    let size = wall
        .desk
        .screen(target.name)
        .and_then(|screen| screen.layer.as_ref())
        .and_then(|layer| layer.size)?;
    match drawn.style {
        Style::Zoom => Some(fit::cover(
            content,
            (f64::from(size.0), f64::from(size.1)),
            drawn.focus,
        )),
        Style::Spanned => {
            let rects: Vec<fit::Rect> = drawn.targets.iter().map(|target| target.rect).collect();
            Some(fit::span(content, fit::bounds(&rects), target.rect))
        }
        _ => None,
    }
}
