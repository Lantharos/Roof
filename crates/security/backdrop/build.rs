use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::PathBuf;

const CODE: [&str; 2] = ["src", "../../system/tones/src"];

/// Names the code that frosts a picture, so pictures it kept from before an
/// update that changed how they look aren't shown again.
fn backdrop_code() -> u64 {
    let mut files: Vec<PathBuf> = CODE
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
    for folder in CODE {
        println!("cargo::rerun-if-changed={folder}");
    }
    println!("cargo::rustc-env=BACKDROP_CODE={:016x}", backdrop_code());
}
