use std::env;
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::PathBuf;
use std::process::Command;

const BACKDROP: [&str; 2] = ["src/backdrop", "../../system/tones/src"];

/// Names the code that frosts a picture, so pictures it kept from before an
/// update that changed how they look aren't shown again.
fn backdrop_code() -> u64 {
    let mut files: Vec<PathBuf> = BACKDROP
        .iter()
        .flat_map(|folder| fs::read_dir(folder).expect("the backdrop's code is there"))
        .map(|file| file.expect("its folder can be listed").path())
        .collect();
    files.sort();
    let mut hasher = DefaultHasher::new();
    for file in files {
        fs::read(file)
            .expect("its files can be read")
            .hash(&mut hasher);
    }
    hasher.finish()
}

fn main() {
    for folder in BACKDROP {
        println!("cargo::rerun-if-changed={folder}");
    }
    println!("cargo::rustc-env=BACKDROP_CODE={:016x}", backdrop_code());
    let here = env::var("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR");
    let out = env::var("OUT_DIR").expect("cargo sets OUT_DIR");
    println!("cargo::rerun-if-changed=app");
    println!("cargo::rerun-if-changed=../../desktop/keyboard/app");
    println!("cargo::rerun-if-changed=../../../interface.ts");
    println!("cargo::rerun-if-changed=../../../app");
    println!("cargo::rerun-if-changed=../../../../adler/packages/adler/src");
    println!("cargo::rerun-if-changed=../../../../adler/packages/adler/tailwind");
    let status = Command::new("bun")
        .args([
            "run",
            "../../../interface.ts",
            &here,
            &out,
            "main",
            "greeter",
        ])
        .status()
        .expect("building the interface needs Bun");
    assert!(status.success(), "the interface failed to build");
    for name in ["main", "greeter"] {
        adler_engine::compile(&out, name);
    }
}
