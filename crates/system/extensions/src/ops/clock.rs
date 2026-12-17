use std::os::fd::{AsFd, BorrowedFd, OwnedFd};

use rustix::time::{
    Itimerspec, TimerfdClockId, TimerfdFlags, TimerfdTimerFlags, Timespec, timerfd_create,
    timerfd_settime,
};

const FAR_AWAY: i64 = i64::MAX / 2;

pub struct ClockWatch {
    timer: OwnedFd,
    pub id: u64,
}

impl ClockWatch {
    pub fn new(id: u64) -> rustix::io::Result<Self> {
        let timer = timerfd_create(
            TimerfdClockId::Realtime,
            TimerfdFlags::NONBLOCK | TimerfdFlags::CLOEXEC,
        )?;
        let watch = Self { timer, id };
        watch.arm()?;
        Ok(watch)
    }

    fn arm(&self) -> rustix::io::Result<()> {
        let far = Itimerspec {
            it_interval: Timespec {
                tv_sec: 0,
                tv_nsec: 0,
            },
            it_value: Timespec {
                tv_sec: FAR_AWAY,
                tv_nsec: 0,
            },
        };
        timerfd_settime(
            &self.timer,
            TimerfdTimerFlags::ABSTIME | TimerfdTimerFlags::CANCEL_ON_SET,
            &far,
        )?;
        Ok(())
    }

    pub fn fd(&self) -> BorrowedFd<'_> {
        self.timer.as_fd()
    }

    pub fn jumped(&self) {
        let mut buffer = [0u8; 8];
        let _ = rustix::io::read(&self.timer, &mut buffer);
        let _ = self.arm();
    }
}
