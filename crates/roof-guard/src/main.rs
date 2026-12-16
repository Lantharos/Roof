mod buses;
mod dimmer;
mod farewell;
mod guard;
mod locker;
mod login;
mod prompts;
mod requests;
mod screensaver;
mod service;
mod usb;
mod wayland;

use wayland::Error;

fn main() -> Result<(), Error> {
    guard::Guard::start()?.run()
}
