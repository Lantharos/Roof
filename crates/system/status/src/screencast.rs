use std::path::PathBuf;

const INSTALLED: &str = "/usr/libexec/kestrel-screencast";
#[cfg(debug_assertions)]
const DEVELOPMENT: &str = "KESTREL_BUILDDIR";

pub fn program() -> PathBuf {
    #[cfg(debug_assertions)]
    if let Some(build) = std::env::var_os(DEVELOPMENT) {
        return PathBuf::from(build).join("kestrel-screencast");
    }
    INSTALLED.into()
}
