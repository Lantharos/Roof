mod backdrop;
mod outbox;
mod session;
mod unlock;

use adler::{AppOptions, Role, run_script};
use roof_settings::{AccessibilityFeed, Account, DesktopFeed, Person};

use backdrop::Backdrop;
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
            Box::new(Unlock::start(person.user)?),
            Box::new(Session::start()?),
        ],
    )?;
    session::unlocked();
    Ok(())
}
