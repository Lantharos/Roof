mod dimmer;
mod guard;
mod idle;
mod locker;
mod login;
mod requests;
mod screensaver;

use idle::Error;

fn main() -> Result<(), Error> {
    guard::Guard::start()?.run()
}
