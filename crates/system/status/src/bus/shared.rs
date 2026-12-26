//! One thread for what a program does on the buses, and one connection to each that all of it
//! shares.

use std::fmt::Display;
use std::future::Future;
use std::panic::AssertUnwindSafe;
use std::pin::Pin;
use std::sync::LazyLock;
use std::thread;
use std::time::Duration;

use async_channel::Sender;
use async_executor::{LocalExecutor, Task};
use async_lock::OnceCell;
use futures_lite::FutureExt;
use zbus::Connection;
use zbus::connection::Builder;
use zbus::fdo::RequestNameFlags;
use zbus::object_server::Interface;

type Work = Pin<Box<dyn Future<Output = ()>>>;
type Start = Box<dyn FnOnce() -> Work + Send>;

const REPLY_TIMEOUT: Duration = Duration::from_secs(25);

static SYSTEM: OnceCell<Connection> = OnceCell::new();
static SESSION: OnceCell<Connection> = OnceCell::new();
static STARTS: LazyLock<Sender<Start>> = LazyLock::new(|| {
    let (starts, started) = async_channel::unbounded::<Start>();
    thread::Builder::new()
        .name("roof-buses".into())
        .spawn(move || {
            EXECUTOR.with(|executor| {
                zbus::block_on(executor.run(async {
                    while let Ok(start) = started.recv().await {
                        spawn(start()).detach();
                    }
                }))
            })
        })
        .expect("threads start");
    starts
});

thread_local! {
    static EXECUTOR: LocalExecutor<'static> = const { LocalExecutor::new() };
}

/// The program's connection to the system bus, on which a call fails when its reply takes too
/// long. A call that may take longer goes over a connection of its own.
pub async fn system() -> zbus::Result<Connection> {
    SYSTEM
        .get_or_try_init(|| connect(Builder::system))
        .await
        .cloned()
}

/// The program's connection to the session bus, like [`system`]. A sandboxed app that may call
/// one name of a connection may call all it serves, so names such apps may call belong on an
/// [`exposed`] one.
pub async fn session() -> zbus::Result<Connection> {
    SESSION
        .get_or_try_init(|| connect(Builder::session))
        .await
        .cloned()
}

/// A connection of its own to the session bus, for names that sandboxed apps may call.
pub async fn exposed() -> zbus::Result<Connection> {
    connect(Builder::session).await
}

async fn connect(bus: fn() -> Builder<'static>) -> zbus::Result<Connection> {
    let (done, connected) = async_channel::bounded(1);
    start(async move || {
        let connection = bus().method_timeout(REPLY_TIMEOUT).build().await;
        let _ = done.send(connection).await;
    });
    connected.recv().await.expect("the bus thread answers")
}

/// Runs work on the bus thread, next to everything else there, so it hands what blocks to another
/// thread.
pub fn start<F>(work: impl FnOnce() -> F + Send + 'static)
where
    F: Future<Output = ()> + 'static,
{
    STARTS
        .try_send(Box::new(move || Box::pin(work())))
        .expect("the bus thread never ends");
}

/// Runs work on the bus thread like [`start`], and prints an error it ends with after `failure`.
pub fn run<F, E>(failure: impl Display + Send + 'static, work: impl FnOnce() -> F + Send + 'static)
where
    F: Future<Output = Result<(), E>> + 'static,
    E: Display + 'static,
{
    start(async move || {
        if let Err(error) = work().await {
            eprintln!("roof: {failure}: {error}");
        }
    });
}

/// Runs more work next to the work that asks for it on the bus thread, until its task is dropped.
pub fn spawn(work: impl Future<Output = ()> + 'static) -> Task<()> {
    let contained = async {
        let _ = AssertUnwindSafe(work).catch_unwind().await;
    };
    EXECUTOR.with(|executor| executor.spawn(contained))
}

/// Takes a name on the session bus, once whoever still has it is gone.
pub async fn own(name: &'static str) -> zbus::Result<Connection> {
    let session = session().await?;
    session
        .request_name_with_flags(name, RequestNameFlags::empty())
        .await?;
    Ok(session)
}

/// Serves an object under a name on the session bus.
pub async fn serve(
    name: &'static str,
    path: &'static str,
    object: impl Interface,
) -> zbus::Result<Connection> {
    session().await?.object_server().at(path, object).await?;
    own(name).await
}
