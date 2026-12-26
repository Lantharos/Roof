mod crashes;
mod incidents;
mod memory;
mod moving;
mod notices;
mod updates;

use std::env;
use std::thread;

use i18n::{Localizer, localizer};
use zbus::Connection;

use crashes::CrashReports;
use memory::Memory;
use memory::windows::Windows;
use notices::Notices;

const NAME: &str = "com.lantharos.Roof.System";
const PROMPT: &str = "prompt";

type Error = Box<dyn std::error::Error>;

fn on_system_bus<F>(name: &'static str, notices: &Notices, follow: F) -> std::io::Result<()>
where
    F: AsyncFnOnce(&Connection, &Notices) -> zbus::Result<()> + Send + 'static,
{
    let notices = notices.clone();
    thread::Builder::new()
        .name(format!("notices-{name}"))
        .spawn(move || {
            let followed = zbus::block_on(async {
                let system = Connection::system().await?;
                follow(&system, &notices).await
            });
            if let Err(error) = followed {
                eprintln!("notices: {name} can't be followed: {error}");
            }
        })?;
    Ok(())
}

static L10N: Localizer = localizer!("../../../locales", ["system", "shell"]);

fn main() -> Result<(), Error> {
    luft_dbus::panics::report();
    i18n::translate(&L10N);
    let session = zbus::block_on(Connection::session())?;
    let notices = zbus::block_on(Notices::follow(session.clone()))?;
    let windows = Windows::default();
    let memory = Memory::new(notices.clone(), windows.clone());
    zbus::block_on(async {
        session
            .object_server()
            .at(memory::PATH, memory.clone())
            .await?;
        session.request_name(NAME).await
    })?;
    let announcer = session.clone();
    windows.follow(move || {
        let announced = zbus::block_on(async {
            let memory = announcer
                .object_server()
                .interface::<_, Memory>(memory::PATH)
                .await?;
            memory
                .get()
                .await
                .windows_invalidate(memory.signal_emitter())
                .await
        });
        if let Err(error) = announced {
            eprintln!("notices: the window list wasn't announced: {error}");
        }
    })?;
    on_system_bus("updates", &notices, updates::follow)?;
    on_system_bus("moving", &notices, moving::follow)?;
    let incidents = notices.clone();
    thread::Builder::new()
        .name("notices-incidents".into())
        .spawn(move || {
            if let Err(error) = zbus::block_on(incidents::notify(&incidents)) {
                eprintln!("notices: a graphics reset can't be told about: {error}");
            }
        })?;
    let prompt = env::current_exe()?.with_file_name(PROMPT);
    let crashes = CrashReports::new(session.clone(), prompt);
    thread::Builder::new()
        .name("notices-crashes".into())
        .spawn(move || {
            if let Err(error) = zbus::block_on(crashes.follow()) {
                eprintln!("notices: crash reports can't be followed: {error}");
            }
        })?;
    zbus::block_on(memory.follow_units(&session))?;
    Ok(())
}
