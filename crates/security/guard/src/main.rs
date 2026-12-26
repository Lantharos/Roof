mod buses;
mod guard;
mod locker;
mod login;
mod permissions;
mod prompts;
mod requests;
mod screensaver;
mod service;
mod usb;
mod wayland;

use i18n::{Localizer, localizer};
use wayland::Error;

static L10N: Localizer = localizer!("../../../locales", ["guard", "shell"]);

fn main() -> Result<(), Error> {
    luft_dbus::panics::report();
    i18n::translate(&L10N);
    guard::Guard::start()?.run()
}
