use std::env;
use std::process::Command;

fn main() {
    let out = env::var("OUT_DIR").expect("cargo sets OUT_DIR");
    println!("cargo::rerun-if-changed=app");
    println!("cargo::rerun-if-changed=../../../luft/packages/i18n/src");
    for (entry, name) in [("app/main.ts", "runtime.js")] {
        let status = Command::new("bun")
            .args(["build", entry, "--format", "iife", "--target", "browser", "--minify-syntax", "--minify-whitespace"])
            .arg(format!("--outfile={out}/{name}"))
            .status()
            .expect("building the runtime needs Bun");
        assert!(status.success(), "{entry} failed to build");
    }
}
