use adler::{AppOptions, Role, run_script};
use auth::{Authenticator, Conversation, Fingerprint};
use feeds::LocaleFeed;
use feeds::appearance::AppearanceFeed;
use feeds::battery::BatteryFeed;
use feeds::{AccessibilityFeed, Account, Clock, DesktopFeed, Sounds};
use settings::Person;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use crate::L10N;
use crate::backdrop::Backdrop;
use crate::notices::Notices;
use crate::osd::Osd;
use crate::power::Power;
use crate::session::{self, Session};
use crate::ways::OwnWays;

pub(crate) fn run() -> Result<(), adler::Error> {
    crate::photos::advance();
    let person = Person::current().ok_or("this account has no name")?;
    let uid = rustix::process::getuid().as_raw();
    let edit = Arc::new(AtomicBool::new(false));
    run_script(
        AppOptions {
            role: Role::Lock,
            width: 0,
            height: 0,
            list_toplevels: false,
            reopen_lost: false,
        },
        adler::interface!("main"),
        vec![
            Box::new(LocaleFeed::new(&L10N)?),
            Box::new(DesktopFeed::new()?),
            Box::new(Clock::new()?),
            Box::new(::keyboard::Layouts::default()),
            Box::new(AppearanceFeed::start()?.ready()),
            Box::new(Account),
            Box::new(AccessibilityFeed::new()?),
            Box::new(Backdrop::start()?),
            Box::new(Fingerprint::start(
                Some((person.user.clone(), uid)),
                || Authenticator::signed_in("fingerprint"),
            )?),
            Box::new(OwnWays::start(uid)?),
            Box::new(Conversation::start(
                "unlock",
                Some(person.user),
                Authenticator::signed_in("lock-screen"),
            )?),
            Box::new(Session::start(edit.clone())?),
            Box::new(Power::start()?),
            Box::new(Notices::start()?),
            Box::new(BatteryFeed::start()?),
            Box::new(Osd::start()?),
            Box::new(Sounds::start()?),
        ],
    )?;
    session::unlocked(edit.load(Ordering::Relaxed));
    Ok(())
}
