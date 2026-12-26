use std::io::ErrorKind;

use crate::ops::Ops;

impl Ops {
    /// Sends a message to Kestrel, or keeps it until the socket takes more.
    pub(super) fn draw(&mut self, message: &[u8]) -> Result<(), String> {
        let Some(socket) = &self.graphics else {
            return Ok(());
        };
        if self.undrawn.is_empty() {
            match socket.send(message) {
                Ok(_) => return Ok(()),
                Err(error) if error.kind() == ErrorKind::WouldBlock => {}
                Err(error) => return Err(error.to_string()),
            }
        }
        self.undrawn.push_back(message.to_vec());
        Ok(())
    }

    pub fn flush_graphics(&mut self) -> Result<(), String> {
        let Some(socket) = &self.graphics else {
            return Ok(());
        };
        while let Some(message) = self.undrawn.front() {
            match socket.send(message) {
                Ok(_) => {}
                Err(error) if error.kind() == ErrorKind::WouldBlock => break,
                Err(error) => {
                    self.undrawn.pop_front();
                    return Err(error.to_string());
                }
            }
            self.undrawn.pop_front();
        }
        Ok(())
    }
}
