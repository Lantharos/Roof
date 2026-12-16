mod backdrop;
mod notices;
mod osd;
mod session;

use adler::{AppOptions, Role, run_script};
use auth::{Authenticator, Conversation, Fingerprint};
use i18n::{LocaleFeed, Localizer, localizer};
use settings::{AccessibilityFeed, Account, DesktopFeed, Person};
use status::appearance::AppearanceFeed;
use status::battery::BatteryFeed;

use backdrop::Backdrop;
use notices::Notices;
use osd::Osd;
use session::Session;

static L10N: Localizer = localizer!("../../../locales", ["lock", "sign-in", "shell"]);

fn main() -> Result<(), adler::Error> {
    let person = Person::current().ok_or("this account has no name")?;
    run_script(
        AppOptions {
            role: Role::Lock,
            width: 0,
            height: 0,
            list_toplevels: false,
            reopen_lost: false,
        },
        include_str!(concat!(env!("OUT_DIR"), "/main.js")),
        vec![
            Box::new(LocaleFeed::new(&L10N)?),
            Box::new(DesktopFeed::new()?),
            Box::new(AppearanceFeed::start()?),
            Box::new(Account),
            Box::new(AccessibilityFeed::new()?),
            Box::new(Backdrop::start()?),
            Box::new(Fingerprint::start(
                Some((person.user.clone(), rustix::process::getuid().as_raw())),
                || Authenticator::signed_in("fingerprint"),
            )?),
            Box::new(Conversation::start(
                "unlock",
                Some(person.user),
                Authenticator::signed_in("lock-screen"),
            )?),
            Box::new(Session::start()?),
            Box::new(Notices::start()?),
            Box::new(BatteryFeed::start()?),
            Box::new(Osd::start()?),
        ],
    )?;
    session::unlocked();
    Ok(())
}
