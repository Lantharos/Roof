use async_channel::Receiver;
use async_io::Timer;
use feeds::outbox::Outbox;
use futures_lite::future;
use serde_json::json;
use std::cmp::Reverse;
use std::time::{Duration, SystemTime};
use zbus::{Connection, proxy};

#[proxy(
    interface = "com.lantharos.Search",
    default_service = "com.lantharos.Search",
    default_path = "/com/lantharos/Search"
)]
trait Index {
    #[zbus(no_autostart)]
    fn refresh(&self) -> zbus::Result<()>;
    #[zbus(no_autostart)]
    fn find(&self, query: &str, limit: u32) -> zbus::Result<Vec<(String, bool, f64)>>;
    #[zbus(no_autostart)]
    fn find_text(&self, query: &str, limit: u32) -> zbus::Result<Vec<(String, String)>>;
}

pub(super) async fn find(bus: &Connection, out: &Outbox, queries: Receiver<String>) {
    let Ok(index) = IndexProxy::new(bus).await else {
        return std::future::pending().await;
    };
    let mut next = queries.recv().await;
    while let Ok(query) = next {
        let names = async {
            if query.chars().count() < 2 {
                return;
            }
            let found = index.find(&query, 12).await.unwrap_or_default();
            out.send(
                "file-names",
                json!({ "query": query, "found": found }).to_string(),
            );
        };
        let contents = async {
            if query.chars().count() < 3 {
                return;
            }
            Timer::after(Duration::from_millis(120)).await;
            let found = index.find_text(&query, 8).await.unwrap_or_default();
            out.send(
                "file-contents",
                json!({ "query": query, "found": found }).to_string(),
            );
        };
        next = future::or(queries.recv(), async {
            future::zip(names, contents).await;
            std::future::pending().await
        })
        .await;
    }
}

pub(super) async fn refresh(bus: &Connection, out: &Outbox, prepare: Receiver<()>) {
    let index = IndexProxy::new(bus).await.ok();
    let mut loaded = None;
    while prepare.recv().await.is_ok() {
        let refresh = async {
            if let Some(index) = &index {
                let _ = index.refresh().await;
            }
        };
        let recent = async {
            let (stamp, paths) = blocking::unblock(move || read(loaded)).await;
            loaded = stamp;
            if let Some(files) = paths {
                out.send("recent-files", json!(files).to_string());
            }
        };
        future::zip(refresh, recent).await;
    }
}

fn read(loaded: Option<SystemTime>) -> (Option<SystemTime>, Option<Vec<std::path::PathBuf>>) {
    let path = glib::user_data_dir().join("recently-used.xbel");
    let modified = path.metadata().and_then(|info| info.modified()).ok();
    if modified == loaded {
        return (loaded, None);
    }
    let mut bookmarks = glib::BookmarkFile::new();
    if bookmarks.load_from_file(path).is_err() {
        return (modified, Some(Vec::new()));
    }
    let mut files: Vec<_> = bookmarks
        .uris()
        .into_iter()
        .filter_map(|uri| {
            let path = settings::to_path(&uri)?;
            let used = bookmarks.modified_date_time(&uri).ok()?.to_unix();
            Some((used, path))
        })
        .collect();
    files.sort_unstable_by_key(|(used, _)| Reverse(*used));
    let paths = files
        .into_iter()
        .take(300)
        .map(|(_, path)| path)
        .filter(|path| path.exists())
        .collect();
    (modified, Some(paths))
}
