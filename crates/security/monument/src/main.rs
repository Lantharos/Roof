mod backdrop;
mod greeter;
mod lock;
mod notices;
mod osd;
mod photos;
mod power;
mod recovery;
mod session;

use std::env;

use i18n::{Localizer, localizer};

static L10N: Localizer = localizer!("../../../locales", ["lock", "sign-in", "shell"]);

const GREETER: &str = "--greeter";

fn main() -> Result<(), adler::Error> {
    luft_dbus::panics::report();
    if env::args().nth(1).as_deref() == Some(GREETER) {
        greeter::run()
    } else {
        lock::run()
    }
}
