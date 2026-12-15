use std::fs::File;
use std::io::{self, BufWriter};
use std::os::fd::{AsFd, AsRawFd, BorrowedFd, OwnedFd};
use std::path::{Path, PathBuf};
use std::thread::{self, JoinHandle};

use adler::{Feed, Update};
use image::ImageFormat;
use image::imageops::FilterType;
use rustix::fs::{MemfdFlags, memfd_create};
use rustix::pipe::{PipeFlags, pipe_with};
use serde_json::json;

const WIDTH: u32 = 688;
const HEIGHT: u32 = 430;

pub(crate) struct Preview {
    finished: Option<OwnedFd>,
    shrinking: Option<JoinHandle<Option<File>>>,
    shown: Option<File>,
}

impl Preview {
    pub(crate) fn start(picture: &str) -> io::Result<Self> {
        let (finished, finish) = pipe_with(PipeFlags::CLOEXEC | PipeFlags::NONBLOCK)?;
        let source = PathBuf::from(picture);
        let shrinking = thread::spawn(move || {
            let shrunk = shrink(&source)
                .inspect_err(|error| {
                    eprintln!(
                        "roof-prompt: couldn't preview {}: {error}",
                        source.display()
                    )
                })
                .ok();
            drop(finish);
            shrunk
        });
        Ok(Self {
            finished: Some(finished),
            shrinking: Some(shrinking),
            shown: None,
        })
    }
}

fn shrink(source: &Path) -> Result<File, Box<dyn std::error::Error>> {
    let mut shrunk = File::from(memfd_create("preview", MemfdFlags::CLOEXEC)?);
    image::ImageReader::open(source)?
        .with_guessed_format()?
        .decode()?
        .resize_to_fill(WIDTH, HEIGHT, FilterType::Triangle)
        .write_to(&mut BufWriter::new(&mut shrunk), ImageFormat::Png)?;
    Ok(shrunk)
}

impl Feed for Preview {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        self.finished.as_ref().map(AsFd::as_fd)
    }

    fn read(&mut self) -> Vec<Update> {
        let ended = self
            .finished
            .as_ref()
            .is_some_and(|finished| rustix::io::read(finished, &mut [0; 1]) == Ok(0));
        if !ended {
            return Vec::new();
        }
        self.finished = None;
        self.shown = self
            .shrinking
            .take()
            .and_then(|shrinking| shrinking.join().ok().flatten());
        let path = self
            .shown
            .as_ref()
            .map(|shown| format!("/proc/self/fd/{}", shown.as_raw_fd()));
        vec![Update {
            topic: "preview",
            json: json!(path).to_string(),
        }]
    }
}
