use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use async_channel::{Receiver, Sender};
use image::{ImageReader, Limits};
use internet::Error;
use reqwest::Client;
use tokio::runtime::{Builder, Runtime};
use tokio::task;
use tokio::time::timeout;

use crate::feeds::picture;

const AT_ONCE: usize = 4;
const MAX_BYTES: usize = 4 << 20;
const MAX_SIDE: u32 = 4096;
const MAX_DECODED: u64 = 64 << 20;
const LONGEST_DOWNLOAD: Duration = Duration::from_secs(20);
const TRIED_AGAIN_AFTER: Duration = Duration::from_secs(60);

pub(in crate::feeds::center) enum Event {
    Shown(bool),
    Finished(String, Result<(), Error>),
}

/// The covers of what players play. Those on the internet are downloaded while something shows
/// them, and kept in the cache folder.
pub(in crate::feeds::center) struct Artwork {
    folder: PathBuf,
    shown: bool,
    loading: HashSet<String>,
    failed: HashMap<String, Instant>,
    downloads: Option<(Runtime, Client)>,
    events: (Sender<Event>, Receiver<Event>),
}

impl Artwork {
    pub(in crate::feeds::center) fn new() -> Self {
        Self {
            folder: glib::user_cache_dir().join("roof/artwork"),
            shown: false,
            loading: HashSet::new(),
            failed: HashMap::new(),
            downloads: None,
            events: async_channel::unbounded(),
        }
    }

    pub(in crate::feeds::center) fn events(&self) -> Sender<Event> {
        self.events.0.clone()
    }

    /// The picture's file, once there is one.
    pub(super) fn file(&mut self, address: &str) -> Option<PathBuf> {
        match address.split_once("://")?.0 {
            "file" => glib::filename_from_uri(address)
                .ok()
                .and_then(|(path, host)| host.is_none().then_some(path)),
            "http" | "https" => {
                let path = self.cached(address);
                if path.is_file() {
                    return Some(path);
                }
                self.download(address, path);
                None
            }
            _ => None,
        }
    }

    /// Waits until a file that wasn't there may be.
    pub(super) async fn changed(&mut self) {
        loop {
            match self.events.1.recv().await.expect("a sender is kept") {
                Event::Shown(shown) => {
                    self.shown = shown;
                    if shown {
                        return;
                    }
                }
                Event::Finished(address, result) => {
                    self.loading.remove(&address);
                    if let Err(error) = result {
                        eprintln!("shell: a cover can't be shown: {error}");
                        self.failed.insert(address, Instant::now());
                    }
                    return;
                }
            }
        }
    }

    fn cached(&self, address: &str) -> PathBuf {
        let mut hasher = DefaultHasher::new();
        address.hash(&mut hasher);
        self.folder.join(format!("{:016x}", hasher.finish()))
    }

    fn download(&mut self, address: &str, path: PathBuf) {
        self.failed
            .retain(|_, failed| failed.elapsed() < TRIED_AGAIN_AFTER);
        if !self.shown
            || self.loading.len() == AT_ONCE
            || self.loading.contains(address)
            || self.failed.contains_key(address)
        {
            return;
        }
        if self.downloads.is_none() {
            match downloads() {
                Ok(downloads) => self.downloads = Some(downloads),
                Err(error) => return eprintln!("shell: covers can't be downloaded: {error}"),
            }
        }
        let (runtime, client) = self.downloads.as_ref().expect("just started");
        let (client, address, finished) = (client.clone(), address.to_owned(), self.events());
        self.loading.insert(address.clone());
        runtime.spawn(async move {
            let result = match timeout(LONGEST_DOWNLOAD, fetch(&client, &address, path)).await {
                Ok(result) => result,
                Err(late) => Err(late.into()),
            };
            let _ = finished.try_send(Event::Finished(address, result));
        });
    }
}

fn downloads() -> Result<(Runtime, Client), Error> {
    let runtime = Builder::new_multi_thread()
        .worker_threads(1)
        .thread_name("roof-artwork")
        .enable_all()
        .build()?;
    Ok((runtime, internet::client()?))
}

async fn fetch(client: &Client, address: &str, path: PathBuf) -> Result<(), Error> {
    let bytes = internet::download(client, address, MAX_BYTES).await?;
    task::spawn_blocking(move || keep(&path, &bytes)).await?
}

fn keep(path: &Path, bytes: &[u8]) -> Result<(), Error> {
    let mut reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format()?;
    let mut limits = Limits::default();
    limits.max_alloc = Some(MAX_DECODED);
    limits.max_image_width = Some(MAX_SIDE);
    limits.max_image_height = Some(MAX_SIDE);
    reader.limits(limits);
    reader.decode()?;
    Ok(picture::keep(path, bytes)?)
}
