use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::time::Duration;

use rustix::io::{self, Errno};
use rustix::time::{
    Itimerspec, TimerfdClockId, TimerfdFlags, TimerfdTimerFlags, Timespec, timerfd_create,
    timerfd_settime,
};

const DAY: i64 = 86400;

pub(crate) struct Clock(OwnedFd);

impl Clock {
    pub(crate) fn new() -> io::Result<Self> {
        timerfd_create(
            TimerfdClockId::Realtime,
            TimerfdFlags::CLOEXEC | TimerfdFlags::NONBLOCK,
        )
        .map(Self)
    }

    pub(crate) fn fd(&self) -> BorrowedFd<'_> {
        self.0.as_fd()
    }

    pub(crate) fn arm(
        &self,
        now: &glib::DateTime,
        next: impl Iterator<Item = Duration>,
    ) -> io::Result<()> {
        let start = now.to_unix();
        let tomorrow = start + DAY - start.rem_euclid(DAY);
        let wake = next
            .map(|delay| start + delay.as_secs_f64().ceil().max(1.0) as i64)
            .fold(tomorrow, i64::min);
        let deadline = Itimerspec {
            it_interval: Timespec::default(),
            it_value: Timespec {
                tv_sec: before_offset_change(now, wake),
                tv_nsec: 0,
            },
        };
        let flags = TimerfdTimerFlags::ABSTIME | TimerfdTimerFlags::CANCEL_ON_SET;
        match timerfd_settime(&self.0, flags, &deadline) {
            Ok(_) | Err(Errno::CANCELED) => Ok(()),
            Err(error) => Err(error),
        }
    }

    pub(crate) fn jumped(&self) -> io::Result<bool> {
        match io::read(&self.0, &mut [0; 8]) {
            Ok(_) => Ok(false),
            Err(Errno::CANCELED) => Ok(true),
            Err(error) => Err(error),
        }
    }
}

fn before_offset_change(now: &glib::DateTime, mut end: i64) -> i64 {
    let zone = now.timezone();
    let interval = |at| zone.find_interval(glib::TimeType::Universal, at);
    let mut start = now.to_unix();
    let current = interval(start);
    if interval(end) == current {
        return end;
    }
    while end - start > 1 {
        let middle = start + (end - start) / 2;
        if interval(middle) == current {
            start = middle;
        } else {
            end = middle;
        }
    }
    end
}
