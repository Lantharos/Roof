use std::env;
use std::process::Command;

fn main() {
    let out = env::var("OUT_DIR").expect("cargo sets OUT_DIR");
    println!("cargo::rerun-if-changed=app");
    for (entry, name) in [
        ("app/main.ts", "runtime"),
        ("app/sandbox/host/main.ts", "host"),
    ] {
        let status = Command::new("bun")
            .args([
                "build",
                entry,
                "--format",
                "iife",
                "--target",
                "browser",
                "--minify-syntax",
                "--minify-whitespace",
            ])
            .arg(format!("--outfile={out}/{name}.js"))
            .status()
            .expect("building the runtime needs Bun");
        assert!(status.success(), "extension runtime failed to build");
        adler_engine::compile(&out, name);
    }
}
