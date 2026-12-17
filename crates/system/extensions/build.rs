use std::env;
use std::process::Command;

fn main() {
    let out = env::var("OUT_DIR").expect("cargo sets OUT_DIR");
    println!("cargo::rerun-if-changed=app");
    let status = Command::new("bun")
        .args([
            "build",
            "app/main.ts",
            "--format",
            "iife",
            "--target",
            "browser",
            "--minify-syntax",
            "--minify-whitespace",
        ])
        .arg(format!("--outfile={out}/runtime.js"))
        .status()
        .expect("building the runtime needs Bun");
    assert!(status.success(), "extension runtime failed to build");
}
