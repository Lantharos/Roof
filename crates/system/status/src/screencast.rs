use std::env;
use std::path::PathBuf;

const INSTALLED: &str = "/usr/libexec/kestrel-screencast";
const DEVELOPMENT: &str = "KESTREL_BUILDDIR";

pub fn program() -> PathBuf {
    env::var_os(DEVELOPMENT)
        .map(|build| PathBuf::from(build).join("kestrel-screencast"))
        .unwrap_or_else(|| INSTALLED.into())
}
