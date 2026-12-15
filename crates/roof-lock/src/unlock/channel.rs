use std::env;
use std::io::{self, Read, Write};
use std::os::unix::net::UnixStream;

use serde_json::Value;

const SOCKET: &str = "/run/kestrel/authenticate";
const DEVELOPMENT_SOCKET: &str = "KESTREL_AUTHENTICATE_SOCK";
const LIMIT: usize = 64 * 1024;

pub(crate) fn connect() -> io::Result<UnixStream> {
    let socket = env::var(DEVELOPMENT_SOCKET)
        .ok()
        .filter(|_| cfg!(debug_assertions))
        .unwrap_or_else(|| SOCKET.into());
    UnixStream::connect(socket)
}

pub(crate) fn request(stream: &mut UnixStream, mut payload: Vec<u8>) -> io::Result<Value> {
    let mut frame = Vec::with_capacity(4 + payload.len());
    frame.extend_from_slice(&(payload.len() as u32).to_ne_bytes());
    frame.extend_from_slice(&payload);
    forget(&mut payload);
    let written = stream.write_all(&frame);
    forget(&mut frame);
    written?;
    let mut header = [0; 4];
    stream.read_exact(&mut header)?;
    let length = u32::from_ne_bytes(header) as usize;
    if length > LIMIT {
        return Err(io::Error::other("the authenticator sent too much"));
    }
    let mut body = vec![0; length];
    stream.read_exact(&mut body)?;
    Ok(serde_json::from_slice(&body)?)
}

pub(crate) fn forget(secret: &mut [u8]) {
    for byte in secret.iter_mut() {
        unsafe { std::ptr::write_volatile(byte, 0) };
    }
}
