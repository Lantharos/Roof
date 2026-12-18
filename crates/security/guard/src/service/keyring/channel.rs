use std::io;
use std::os::unix::net::UnixStream;
use std::time::Duration;

use async_io::{Async, Timer};
use async_lock::Mutex;
use futures_lite::future;
use futures_lite::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

const MEASURE_TIMEOUT: Duration = Duration::from_secs(2);

/// The socket luft-pinentry hands over with a passphrase prompt: it rates
/// what's typed so far and takes the passphrase once it's entered, so
/// neither ever crosses the bus.
pub(super) struct Channel(Mutex<BufReader<Async<UnixStream>>>);

impl Channel {
    pub(super) fn new(socket: UnixStream) -> io::Result<Self> {
        Ok(Self(Mutex::new(BufReader::new(Async::new(socket)?))))
    }

    pub(super) async fn measure(&self, secret: &str) -> i64 {
        let mut socket = self.0.lock().await;
        let mut score = String::new();
        let rated = async {
            send(socket.get_mut(), b'Q', secret).await?;
            socket.read_line(&mut score).await
        };
        match future::or(async { Some(rated.await) }, async {
            Timer::after(MEASURE_TIMEOUT).await;
            None
        })
        .await
        {
            Some(Ok(_)) => score.trim().parse().unwrap_or(0),
            _ => 0,
        }
    }

    pub(super) async fn deliver(&self, secret: &str) -> io::Result<()> {
        send(self.0.lock().await.get_mut(), b'P', secret).await
    }
}

async fn send(socket: &mut Async<UnixStream>, kind: u8, secret: &str) -> io::Result<()> {
    let header = format!("{}{}\n", kind as char, secret.len());
    socket.write_all(header.as_bytes()).await?;
    socket.write_all(secret.as_bytes()).await?;
    socket.flush().await
}
