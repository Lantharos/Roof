use std::ffi::CStr;
use std::fs::File;
use std::io::{ErrorKind, Write};
use std::os::fd::{AsFd, OwnedFd};
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant};

use kbvm::xkb::Context;
use kbvm::xkb::diagnostic::Diagnostic;
use kbvm::xkb::rmlvo::Group;
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::fs::{MemfdFlags, SealFlags};
use rustix::pipe::{PipeFlags, pipe_with};
use wayland_client::backend::WaylandError;
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::wl_keyboard::{KeyState, KeymapFormat};
use wayland_client::protocol::{wl_registry::WlRegistry, wl_seat::WlSeat};
use wayland_client::{
    Connection, Dispatch, EventQueue, Proxy, QueueHandle, delegate_noop, event_created_child,
};
use wayland_protocols::ext::data_control::v1::client::{
    ext_data_control_device_v1::{self, ExtDataControlDeviceV1},
    ext_data_control_manager_v1::ExtDataControlManagerV1,
    ext_data_control_offer_v1::{self, ExtDataControlOfferV1},
    ext_data_control_source_v1::{self, ExtDataControlSourceV1},
};
use wayland_protocols_misc::zwp_virtual_keyboard_v1::client::{
    zwp_virtual_keyboard_manager_v1::ZwpVirtualKeyboardManagerV1,
    zwp_virtual_keyboard_v1::ZwpVirtualKeyboardV1,
};

const TEXT: [&str; 4] = [
    "text/plain;charset=utf-8",
    "UTF8_STRING",
    "text/plain",
    "STRING",
];
const RESTORE_DELAY: Duration = Duration::from_millis(500);
const READ_LIMIT: Duration = Duration::from_secs(1);
const KEY_LEFTCTRL: u32 = 29;
const KEY_V: u32 = 47;
const CONTROL: u32 = 4;

struct Content {
    mimes: Vec<String>,
    bytes: Vec<u8>,
}

#[derive(Default)]
struct Board {
    selection: Option<ExtDataControlOfferV1>,
    content: Option<Content>,
    source: Option<ExtDataControlSourceV1>,
    cancelled: bool,
}

pub(super) fn paste(text: String) {
    thread::Builder::new()
        .name("roof-osd-paste".into())
        .spawn(move || {
            if let Err(error) = run(text) {
                eprintln!("roof-osd: dictation couldn't paste: {error}");
            }
        })
        .expect("threads start");
}

fn run(text: String) -> Result<(), adler::Error> {
    let connection = Connection::connect_to_env()?;
    let (globals, mut queue) = registry_queue_init::<Board>(&connection)?;
    let handle = queue.handle();
    let seat: WlSeat = globals.bind(&handle, 1..=9, ())?;
    let controls: ExtDataControlManagerV1 = globals.bind(&handle, 1..=1, ())?;
    let keyboards: ZwpVirtualKeyboardManagerV1 = globals.bind(&handle, 1..=1, ())?;
    let device = controls.get_data_device(&seat, &handle, ());
    let mut board = Board::default();
    queue.roundtrip(&mut board)?;
    let previous = match board.selection.take() {
        Some(offer) => read(&connection, &mut queue, &mut board, &offer),
        None => None,
    };
    let ours = Content {
        mimes: TEXT.map(str::to_owned).to_vec(),
        bytes: text.into_bytes(),
    };
    own(&controls, &device, &handle, &mut board, ours);
    queue.roundtrip(&mut board)?;
    press_paste(&keyboards.create_virtual_keyboard(&seat, &handle, ()))?;
    serve_until(
        &connection,
        &mut queue,
        &mut board,
        Some(Instant::now() + RESTORE_DELAY),
    )?;
    if let Some(previous) = previous.filter(|_| !board.cancelled) {
        own(&controls, &device, &handle, &mut board, previous);
    }
    serve_until(&connection, &mut queue, &mut board, None)
}

fn own(
    controls: &ExtDataControlManagerV1,
    device: &ExtDataControlDeviceV1,
    handle: &QueueHandle<Board>,
    board: &mut Board,
    content: Content,
) {
    let source = controls.create_data_source(handle, ());
    for mime in &content.mimes {
        source.offer(mime.clone());
    }
    device.set_selection(Some(&source));
    board.source = Some(source);
    board.content = Some(content);
    board.cancelled = false;
}

fn serve_until(
    connection: &Connection,
    queue: &mut EventQueue<Board>,
    board: &mut Board,
    deadline: Option<Instant>,
) -> Result<(), adler::Error> {
    while !board.cancelled {
        connection.flush()?;
        let Some(guard) = queue.prepare_read() else {
            queue.dispatch_pending(board)?;
            continue;
        };
        let left = deadline.map(|deadline| deadline.saturating_duration_since(Instant::now()));
        if left.is_some_and(|left| left.is_zero()) {
            return Ok(());
        }
        let timeout = left.map(|left| Timespec::try_from(left).expect("short waits fit"));
        if poll(
            &mut [PollFd::new(&guard.connection_fd(), PollFlags::IN)],
            timeout.as_ref(),
        )? > 0
        {
            match guard.read() {
                Err(WaylandError::Io(error)) if error.kind() == ErrorKind::WouldBlock => {}
                read => {
                    read?;
                }
            }
        }
        queue.dispatch_pending(board)?;
    }
    Ok(())
}

fn read(
    connection: &Connection,
    queue: &mut EventQueue<Board>,
    board: &mut Board,
    offer: &ExtDataControlOfferV1,
) -> Option<Content> {
    let mimes = offer.data::<Mutex<Vec<String>>>()?.lock().ok()?.clone();
    let mime = TEXT
        .iter()
        .find(|text| mimes.iter().any(|mime| mime == *text))
        .map(|text| text.to_string())
        .or_else(|| mimes.first().cloned())?;
    let (reading, writing) = pipe_with(PipeFlags::CLOEXEC | PipeFlags::NONBLOCK).ok()?;
    offer.receive(mime, writing.as_fd());
    drop(writing);
    queue.roundtrip(board).ok()?;
    let _ = connection.flush();
    let bytes = drain(&reading)?;
    Some(Content { mimes, bytes })
}

fn drain(reading: &OwnedFd) -> Option<Vec<u8>> {
    let deadline = Instant::now() + READ_LIMIT;
    let mut bytes = Vec::new();
    let mut chunk = [0u8; 8192];
    loop {
        match rustix::io::read(reading, &mut chunk) {
            Ok(0) => return Some(bytes),
            Ok(read) => bytes.extend_from_slice(&chunk[..read]),
            Err(rustix::io::Errno::AGAIN) => {
                let left = deadline.checked_duration_since(Instant::now())?;
                let timeout = Timespec::try_from(left).expect("short waits fit");
                poll(&mut [PollFd::new(reading, PollFlags::IN)], Some(&timeout)).ok()?;
            }
            Err(_) => return None,
        }
    }
}

fn press_paste(keyboard: &ZwpVirtualKeyboardV1) -> Result<(), adler::Error> {
    let keymap = Context::default().keymap_from_names(
        Vec::<Diagnostic>::new(),
        None,
        None,
        Some(&[Group {
            layout: "us",
            variant: "",
        }]),
        None,
    );
    let name: &CStr = c"roof-osd-paste-keymap";
    let file = rustix::fs::memfd_create(name, MemfdFlags::CLOEXEC | MemfdFlags::ALLOW_SEALING)?;
    let mut text = keymap.format().to_string().into_bytes();
    text.push(0);
    rustix::io::write(&file, &text)?;
    rustix::fs::fcntl_add_seals(
        &file,
        SealFlags::SHRINK | SealFlags::GROW | SealFlags::WRITE,
    )?;
    keyboard.keymap(KeymapFormat::XkbV1.into(), file.as_fd(), text.len() as u32);
    keyboard.key(0, KEY_LEFTCTRL, KeyState::Pressed.into());
    keyboard.modifiers(CONTROL, 0, 0, 0);
    keyboard.key(0, KEY_V, KeyState::Pressed.into());
    keyboard.key(0, KEY_V, KeyState::Released.into());
    keyboard.key(0, KEY_LEFTCTRL, KeyState::Released.into());
    keyboard.modifiers(0, 0, 0, 0);
    Ok(())
}

impl Dispatch<ExtDataControlDeviceV1, ()> for Board {
    fn event(
        board: &mut Self,
        _: &ExtDataControlDeviceV1,
        event: ext_data_control_device_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let ext_data_control_device_v1::Event::Selection { id } = event {
            board.selection = id;
        }
    }

    event_created_child!(Board, ExtDataControlDeviceV1, [
        ext_data_control_device_v1::EVT_DATA_OFFER_OPCODE => (ExtDataControlOfferV1, Mutex::new(Vec::new())),
    ]);
}

impl Dispatch<ExtDataControlOfferV1, Mutex<Vec<String>>> for Board {
    fn event(
        _: &mut Self,
        _: &ExtDataControlOfferV1,
        event: ext_data_control_offer_v1::Event,
        mimes: &Mutex<Vec<String>>,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let ext_data_control_offer_v1::Event::Offer { mime_type } = event {
            mimes.lock().expect("never poisoned").push(mime_type);
        }
    }
}

impl Dispatch<ExtDataControlSourceV1, ()> for Board {
    fn event(
        board: &mut Self,
        source: &ExtDataControlSourceV1,
        event: ext_data_control_source_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            ext_data_control_source_v1::Event::Send { fd, .. } => {
                let bytes = board
                    .content
                    .as_ref()
                    .map(|content| content.bytes.clone())
                    .unwrap_or_default();
                thread::spawn(move || {
                    let _ = File::from(fd).write_all(&bytes);
                });
            }
            ext_data_control_source_v1::Event::Cancelled => {
                board.cancelled |= board.source.as_ref() == Some(source);
                source.destroy();
            }
            _ => {}
        }
    }
}

impl Dispatch<WlRegistry, GlobalListContents> for Board {
    fn event(
        _: &mut Self,
        _: &WlRegistry,
        _: wayland_client::protocol::wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

delegate_noop!(Board: ignore WlSeat);
delegate_noop!(Board: ExtDataControlManagerV1);
delegate_noop!(Board: ZwpVirtualKeyboardManagerV1);
delegate_noop!(Board: ZwpVirtualKeyboardV1);
