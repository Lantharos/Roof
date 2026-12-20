use async_io::{Async, Timer};
use async_lock::Mutex;
use futures_lite::future;
use std::{io, os::unix::net::UnixDatagram, time::Duration};

pub(crate) struct Inspector {
    socket: Async<UnixDatagram>,
    state: Mutex<(Option<u32>, u64)>,
}

impl Inspector {
    pub(crate) fn new(socket: UnixDatagram) -> io::Result<Self> {
        Ok(Self {
            socket: Async::new(socket)?,
            state: Mutex::new((None, 0)),
        })
    }

    pub(crate) async fn inspect(&self, pid: u32) -> Option<String> {
        let mut state = self.state.lock().await;
        let (owner, sequence) = &mut *state;
        let socket = self.socket.get_ref();
        if owner.is_none() {
            let mut data = [0; 4];
            if socket.recv(&mut data).ok()? != 4 {
                return None;
            }
            *owner = Some(u32::from_le_bytes(data));
        }
        if *owner != Some(pid) {
            return None;
        }
        *sequence = sequence.wrapping_add(1);
        let token = sequence.to_le_bytes();
        socket.send(&token).ok()?;
        future::or(
            async {
                let mut buffer = vec![0; 150_000];
                loop {
                    let len = self.socket.recv(&mut buffer).await.ok()?;
                    if len > 8 && buffer.starts_with(&token) {
                        return String::from_utf8(buffer[8..len].to_vec()).ok();
                    }
                }
            },
            async {
                Timer::after(Duration::from_millis(350)).await;
                None
            },
        )
        .await
    }
}
