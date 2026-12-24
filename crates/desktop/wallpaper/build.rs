use std::env;
use std::fmt::Write;
use std::fs;
use std::path::Path;

fn main() {
    let here = env::var("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR");
    let out = env::var("OUT_DIR").expect("cargo sets OUT_DIR");
    println!("cargo::rerun-if-changed=glyphs");
    let folder = Path::new(&here).join("glyphs");
    let mut names: Vec<String> = fs::read_dir(&folder)
        .expect("the glyphs folder is there")
        .map(|entry| {
            entry
                .expect("listing works")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .filter_map(|name| name.strip_suffix(".svg").map(str::to_owned))
        .collect();
    names.sort();
    let mut code = String::from(
        "pub(super) fn shipped_glyph(name: &str) -> Option<&'static [u8]> {\n    match name {\n",
    );
    for name in names {
        let path = format!("/glyphs/{name}.svg");
        writeln!(
            code,
            r#"        {name:?} => Some(include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), {path:?}))),"#
        )
        .expect("writing to a string");
    }
    code.push_str("        _ => None,\n    }\n}\n");
    fs::write(Path::new(&out).join("glyphs.rs"), code).expect("the build folder is writable");
}
