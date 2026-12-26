use std::env;
use std::process::Command;

fn main() {
    let here = env::var("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR");
    let out = env::var("OUT_DIR").expect("cargo sets OUT_DIR");
    println!("cargo::rerun-if-changed=app");
    println!("cargo::rerun-if-changed=../../../interface.ts");
    println!("cargo::rerun-if-changed=../../../app");
    println!("cargo::rerun-if-changed=../../../../adler/packages/adler/src");
    println!("cargo::rerun-if-changed=../../../../adler/packages/adler/tailwind");
    println!("cargo::rerun-if-changed=../../../../luft/packages/web/ui/src/taskbar/arrangement");
    let status = Command::new("bun")
        .args(["run", "../../../interface.ts", &here, &out])
        .status()
        .expect("building the interface needs Bun");
    assert!(status.success(), "the interface failed to build");
    adler_engine::compile(&out, "main");
}
