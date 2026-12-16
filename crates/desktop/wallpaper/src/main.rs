mod appearance;
mod wallpaper;

fn main() -> Result<(), wallpaper::Error> {
    wallpaper::App::start()?.run()
}
