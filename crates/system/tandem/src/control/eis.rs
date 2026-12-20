use std::cell::Cell;
use std::io;
use std::os::unix::net::UnixStream;
use std::rc::Rc;
use std::time::{Duration, Instant};

use reis::PendingRequestResult;
use reis::ei::{self, button::ButtonState, handshake::ContextType, keyboard::KeyState};
use reis::enumflags2::BitFlags;
use reis::event::{Device, DeviceCapability, EiEvent, EiEventConverter};
use rustix::event::{PollFd, PollFlags, Timespec, poll};

use super::keys::{Keys, Press};

const NAME: &str = "tandem";
const ANSWER_WITHIN: Duration = Duration::from_secs(2);
const NEEDED: [DeviceCapability; 4] = [
    DeviceCapability::PointerAbsolute,
    DeviceCapability::Button,
    DeviceCapability::Scroll,
    DeviceCapability::Keyboard,
];

/// A sender connection to Kestrel's EIS, with the devices of one window.
pub(crate) struct Eis {
    socket: UnixStream,
    context: ei::Context,
    converter: EiEventConverter,
    resumed: Vec<Device>,
    keys: Option<Keys>,
    mapping: String,
    sequence: u32,
    started: Instant,
}

fn failed(error: impl std::fmt::Display) -> io::Error {
    io::Error::other(error.to_string())
}

impl Eis {
    pub(crate) fn connect(socket: UnixStream, mapping: String) -> io::Result<Self> {
        let context = ei::Context::new(socket.try_clone()?)?;
        let greeted = reis::handshake::ei_handshake_blocking(&context, NAME, ContextType::Sender)
            .map_err(failed)?;
        let converter = EiEventConverter::new(&context, greeted);
        let mut eis = Self {
            socket,
            context,
            converter,
            resumed: Vec::new(),
            keys: None,
            mapping,
            sequence: 0,
            started: Instant::now(),
        };
        while !NEEDED
            .iter()
            .all(|&capability| eis.device(capability).is_some())
            || eis.keys.is_none()
        {
            eis.pump()?;
        }
        Ok(eis)
    }

    pub(crate) fn socket(&self) -> io::Result<UnixStream> {
        self.socket.try_clone()
    }
    pub(crate) fn connected(&self) -> bool {
        poll(
            &mut [PollFd::new(&self.socket, PollFlags::empty())],
            Some(&Timespec::default()),
        ) == Ok(0)
    }
    pub(crate) fn retarget(&mut self, mapping: String) {
        self.mapping = mapping;
    }
    pub(crate) fn refresh(&mut self) -> io::Result<()> {
        self.sync()?;
        if NEEDED.iter().any(|&cap| self.device(cap).is_none()) {
            return Err(io::ErrorKind::NotConnected.into());
        }
        Ok(())
    }
    pub(crate) fn keys(&self) -> &Keys {
        self.keys.as_ref().expect("connecting waits for the keymap")
    }

    fn pump(&mut self) -> io::Result<()> {
        if !self.drain()? {
            self.read()?;
            self.drain()?;
        }
        let _ = self.context.flush();
        Ok(())
    }

    pub(crate) fn wait(&self, duration: Duration) -> io::Result<()> {
        if duration.is_zero() {
            return Ok(());
        }
        let timeout = Timespec::try_from(duration).map_err(failed)?;
        if poll(
            &mut [PollFd::new(&self.context, PollFlags::empty())],
            Some(&timeout),
        )? != 0
        {
            return Err(io::ErrorKind::ConnectionReset.into());
        }
        Ok(())
    }

    fn read(&self) -> io::Result<()> {
        let timeout = Timespec::try_from(ANSWER_WITHIN).expect("waits are short");
        let ready = poll(
            &mut [PollFd::new(&self.context, PollFlags::IN)],
            Some(&timeout),
        )?;
        if ready == 0 {
            return Err(io::ErrorKind::TimedOut.into());
        }
        if self.context.read()? == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        Ok(())
    }

    fn drain(&mut self) -> io::Result<bool> {
        let mut followed = false;
        while let Some(pending) = self.context.pending_event() {
            if let PendingRequestResult::Request(event) = pending {
                self.converter.handle_event(event).map_err(failed)?;
            }
        }
        while let Some(event) = self.converter.next_event() {
            self.follow(event)?;
            followed = true;
        }
        Ok(followed)
    }

    fn follow(&mut self, event: EiEvent) -> io::Result<()> {
        match event {
            EiEvent::SeatAdded(added) => added.seat.bind_capabilities(BitFlags::all()),
            EiEvent::DeviceAdded(added) => {
                if let Some(keymap) = added.device.keymap() {
                    self.keys = Keys::read(keymap);
                }
            }
            EiEvent::DeviceResumed(resumed) => {
                self.sequence += 1;
                resumed
                    .device
                    .device()
                    .start_emulating(resumed.serial, self.sequence);
                self.resumed.push(resumed.device);
            }
            EiEvent::DeviceRemoved(removed) => {
                self.resumed.retain(|device| *device != removed.device);
            }
            EiEvent::Disconnected(_) => return Err(io::ErrorKind::ConnectionReset.into()),
            _ => {}
        }
        Ok(())
    }

    fn device(&self, capability: DeviceCapability) -> Option<Device> {
        self.resumed
            .iter()
            .find(|device| {
                device.has_capability(capability)
                    && (capability != DeviceCapability::PointerAbsolute
                        || device
                            .regions()
                            .iter()
                            .any(|region| region.mapping_id.as_deref() == Some(&self.mapping)))
            })
            .cloned()
    }

    fn emit(&self, capability: DeviceCapability, event: impl FnOnce(&Device)) {
        let device = self
            .device(capability)
            .expect("connecting waits for every device");
        event(&device);
        let serial = self.converter.connection().serial();
        device
            .device()
            .frame(serial, self.started.elapsed().as_micros() as u64);
        let _ = self.converter.connection().flush();
    }

    pub(crate) fn move_to(&self, (x, y): (f64, f64)) {
        self.emit(DeviceCapability::PointerAbsolute, |device| {
            if let Some(pointer) = device.interface::<ei::PointerAbsolute>() {
                pointer.motion_absolute(x as f32, y as f32);
            }
        });
    }

    pub(crate) fn button(&self, button: u32, pressed: bool) {
        let state = if pressed {
            ButtonState::Press
        } else {
            ButtonState::Released
        };
        self.emit(DeviceCapability::Button, |device| {
            if let Some(buttons) = device.interface::<ei::Button>() {
                buttons.button(button, state);
            }
        });
    }

    pub(crate) fn scroll_step(&self, x: i32, y: i32) {
        self.emit(DeviceCapability::Scroll, |device| {
            if let Some(scroll) = device.interface::<ei::Scroll>() {
                scroll.scroll_discrete(x, y);
            }
        });
    }

    fn key(&self, key: u32, pressed: bool) {
        let state = if pressed {
            KeyState::Press
        } else {
            KeyState::Released
        };
        self.emit(DeviceCapability::Keyboard, |device| {
            if let Some(keyboard) = device.interface::<ei::Keyboard>() {
                keyboard.key(key, state);
            }
        });
    }

    pub(crate) fn press(&self, Press { key, shift }: Press, pressed: bool) {
        match (shift, pressed) {
            (Some(shift), true) => {
                self.key(shift, true);
                self.key(key, true);
            }
            (Some(shift), false) => {
                self.key(key, false);
                self.key(shift, false);
            }
            (None, _) => self.key(key, pressed),
        }
    }

    /// Waits until Kestrel has read everything sent so far.
    pub(crate) fn sync(&mut self) -> io::Result<()> {
        let callback = self.converter.connection().connection().sync(1);
        let done = Rc::new(Cell::new(false));
        let answered = done.clone();
        self.converter
            .add_callback_handler(callback, move |_| answered.set(true));
        let _ = self.context.flush();
        while !done.get() {
            self.pump()?;
        }
        Ok(())
    }
}
