mod backdrop;
mod fingerprint;
mod notices;
mod osd;
mod session;
mod unlock;

use adler::{AppOptions, Role, run_script};
use roof_settings::{AccessibilityFeed, Account, DesktopFeed, Person};
use roof_status::battery::BatteryFeed;

use backdrop::Backdrop;
use fingerprint::Fingerprint;
use notices::Notices;
use osd::Osd;
use session::Session;
use unlock::Unlock;

fn main() -> Result<(), adler::Error> {
    let person = Person::current().ok_or("this account has no name")?;
    run_script(
        AppOptions {
            role: Role::Lock,
            width: 0,
            height: 0,
            list_toplevels: false,
        },
        include_str!(concat!(env!("OUT_DIR"), "/main.js")),
        vec![
            Box::new(DesktopFeed::new()?),
            Box::new(Account),
            Box::new(AccessibilityFeed::new()?),
            Box::new(Backdrop::start()?),
            Box::new(Fingerprint::start(
                person.user.clone(),
                rustix::process::getuid().as_raw(),
            )?),
            Box::new(Unlock::start(person.user)?),
            Box::new(Session::start()?),
            Box::new(Notices::start()?),
            Box::new(BatteryFeed::start()?),
            Box::new(Osd::start()?),
        ],
    )?;
    session::unlocked();
    Ok(())
}
