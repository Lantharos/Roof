use std::thread;

use settings::{Changes, Snapshot, to_path};
use zbus::Connection;
use zgvariant::Variant;

const FOLDER: &str = "/com/lantharos/kestrel/lock-screen-picture";
const SHOWN: &str = "/com/lantharos/kestrel/lock-screen-picture-shown";
pub(crate) fn advance() {
    let snapshot = Snapshot::current();
    let Some(folder) = snapshot.text(FOLDER).filter(|uri| uri.ends_with('/')) else {
        return;
    };
    let shown = snapshot.text(SHOWN).unwrap_or_default();
    thread::spawn(move || {
        let next = next_photo(&folder, &shown).unwrap_or_default();
        if next == shown || Snapshot::current().text(FOLDER).as_ref() != Some(&folder) {
            return;
        }
        let changes = Changes::from([(SHOWN.into(), Some(Variant::from(next)))]);
        if let Err(error) = zbus::block_on(async {
            settings::change(&Connection::session().await?, &changes).await
        }) {
            eprintln!("monument: could not change the lock photo: {error}");
        }
    });
}

fn next_photo(folder: &str, shown: &str) -> Option<String> {
    let photos = settings::pictures::in_folder(&to_path(folder)?, false);
    let index = photos
        .iter()
        .position(|uri| uri == shown)
        .map_or(0, |index| index + 1);
    photos.get(index).or_else(|| photos.first()).cloned()
}
