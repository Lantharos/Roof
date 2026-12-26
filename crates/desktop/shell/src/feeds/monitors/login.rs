use std::env;
use std::fs::File;
use std::os::unix::fs::MetadataExt;
use std::path::PathBuf;

use status::bus;

pub(super) fn follow() -> async_channel::Sender<()> {
    let (send, changed) = async_channel::bounded(1);
    bus::start(async move || {
        let config = env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")));
        let Some(config) = config else { return };
        let path = config.join("kestrel/displays");
        let mut sent = None;
        while changed.recv().await.is_ok() {
            let Ok(file) = File::open(&path) else {
                continue;
            };
            let Ok(meta) = file.metadata() else { continue };
            let version = (meta.ino(), meta.mtime(), meta.mtime_nsec());
            if sent == Some(version) {
                continue;
            }
            match share(file).await {
                Ok(()) => sent = Some(version),
                Err(error) => eprintln!(
                    "shell: couldn't share the display layout with the login screen: {error}"
                ),
            }
        }
    });
    send
}

async fn share(file: File) -> zbus::Result<()> {
    bus::system()
        .await?
        .call_method(
            Some("com.lantharos.Greeter1"),
            "/com/lantharos/Greeter1",
            Some("com.lantharos.Greeter1"),
            "SetDisplays",
            &zbus::Fd::from(&file),
        )
        .await?;
    Ok(())
}
