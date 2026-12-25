use std::env;
use std::fmt::Write;
use std::fs;
use std::path::Path;
use std::process::Command;

fn main() {
    let here = env::var("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR");
    let out = env::var("OUT_DIR").expect("cargo sets OUT_DIR");
    println!("cargo::rerun-if-changed=app");
    println!("cargo::rerun-if-changed=layouts");
    println!("cargo::rerun-if-changed=../../../interface.ts");
    println!("cargo::rerun-if-changed=../../../app");
    println!("cargo::rerun-if-changed=../../../../adler/packages/adler/src");
    println!("cargo::rerun-if-changed=../../../../adler/packages/adler/tailwind");
    write_layouts(
        Path::new(&here).join("layouts"),
        Path::new(&out).join("layouts.rs"),
    );
    let status = Command::new("bun")
        .args(["run", "../../../interface.ts", &here, &out])
        .status()
        .expect("building the interface needs Bun");
    assert!(status.success(), "the interface failed to build");
    adler_engine::compile(&out, "main");
}

fn write_layouts(folder: impl AsRef<Path>, target: impl AsRef<Path>) {
    let mut names: Vec<String> = fs::read_dir(&folder)
        .expect("the layouts folder is there")
        .map(|entry| {
            entry
                .expect("listing works")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .filter_map(|name| name.strip_suffix(".json").map(str::to_owned))
        .collect();
    names.sort();
    let mut code = String::from(
        "pub(crate) fn named(name: &str) -> Option<&'static str> {\n    match name {\n",
    );
    for name in names {
        let path = format!("/layouts/{name}.json");
        writeln!(
            code,
            r#"        {name:?} => Some(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), {path:?}))),"#
        )
        .expect("writing to a string");
    }
    code.push_str("        _ => None,\n    }\n}\n");
    fs::write(target, code).expect("the build folder is writable");
}
