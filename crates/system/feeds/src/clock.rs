use std::mem::MaybeUninit;
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};

use adler::{Feed, Update};
use rustix::event::epoll;
use rustix::fs::inotify;
use rustix::io::{self, Errno};
use rustix::time::{
    Itimerspec, TimerfdClockId, TimerfdFlags, TimerfdTimerFlags, Timespec, timerfd_create,
    timerfd_settime,
};
use serde_json::json;

const ZONE_FOLDER: &str = "/etc";
const ZONE_FILE: &[u8] = b"localtime";
const FAR_AWAY: i64 = i64::MAX / 2;

/// Says when the time of day jumps, because the clock was set or the computer
/// slept, and when the time zone changes.
pub struct Clock {
    timer: OwnedFd,
    zone: OwnedFd,
    changed: OwnedFd,
}

impl Clock {
    pub fn new() -> Result<Self, adler::Error> {
        let timer = timerfd_create(
            TimerfdClockId::Realtime,
            TimerfdFlags::NONBLOCK | TimerfdFlags::CLOEXEC,
        )?;
        timerfd_settime(
            &timer,
            TimerfdTimerFlags::ABSTIME | TimerfdTimerFlags::CANCEL_ON_SET,
            &Itimerspec {
                it_interval: Timespec::default(),
                it_value: Timespec {
                    tv_sec: FAR_AWAY,
                    tv_nsec: 0,
                },
            },
        )?;
        let zone = inotify::init(inotify::CreateFlags::NONBLOCK | inotify::CreateFlags::CLOEXEC)?;
        inotify::add_watch(
            &zone,
            ZONE_FOLDER,
            inotify::WatchFlags::CREATE | inotify::WatchFlags::MOVED_TO,
        )?;
        let changed = epoll::create(epoll::CreateFlags::CLOEXEC)?;
        for source in [&timer, &zone] {
            epoll::add(
                &changed,
                source,
                epoll::EventData::new_u64(0),
                epoll::EventFlags::IN,
            )?;
        }
        Ok(Self {
            timer,
            zone,
            changed,
        })
    }

    fn jumped(&self) -> bool {
        io::read(&self.timer, &mut [0; 8]) == Err(Errno::CANCELED)
    }

    fn moved(&self) -> bool {
        let mut buffer = [MaybeUninit::uninit(); 1024];
        let mut events = inotify::Reader::new(&self.zone, &mut buffer);
        let mut moved = false;
        while let Ok(event) = events.next() {
            moved |= event
                .file_name()
                .is_some_and(|name| name.to_bytes() == ZONE_FILE);
        }
        moved
    }
}

impl Feed for Clock {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.changed.as_fd())
    }

    fn read(&mut self) -> Vec<Update> {
        let (jumped, zone) = (self.jumped(), self.moved());
        if !jumped && !zone {
            return Vec::new();
        }
        vec![Update {
            topic: "clock",
            json: json!({ "zone": zone }).to_string(),
        }]
    }
}
