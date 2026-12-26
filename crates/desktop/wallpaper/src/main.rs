mod appearance;
mod wallpaper;

fn main() -> Result<(), wallpaper::Error> {
    luft_dbus::panics::report();
    wallpaper::App::start()?.run()
}
