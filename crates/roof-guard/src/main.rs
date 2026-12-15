mod activation;
mod dimmer;
mod guard;
mod locker;
mod login;
mod prompts;
mod requests;
mod screensaver;
mod wayland;

use wayland::Error;

fn main() -> Result<(), Error> {
    guard::Guard::start()?.run()
}
