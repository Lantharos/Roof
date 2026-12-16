use std::env;
use std::fs;
use std::path::PathBuf;

const FILE: &str = "screencast-pipeline-blocklist";

pub(crate) struct Blocklist {
    file: PathBuf,
    crashed: Vec<String>,
}

impl Blocklist {
    pub(crate) fn load() -> Self {
        let runtime = env::var_os("XDG_RUNTIME_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(env::temp_dir);
        let display = env::var("WAYLAND_DISPLAY").unwrap_or_default();
        let file = runtime.join("kestrel").join(display).join(FILE);
        let crashed = fs::read_to_string(&file)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        Self { file, crashed }
    }

    pub(crate) fn crashed_before(&self, id: &str) -> bool {
        self.crashed.iter().any(|crashed| crashed == id)
    }

    pub(crate) fn suspect(&self, id: &str) {
        let mut suspects = self.crashed.clone();
        suspects.push(id.to_owned());
        self.write(&suspects);
    }

    pub(crate) fn restore(&self) {
        self.write(&self.crashed);
    }

    fn write(&self, list: &[String]) {
        if list.is_empty() {
            let _ = fs::remove_file(&self.file);
            return;
        }
        if let Some(folder) = self.file.parent() {
            let _ = fs::create_dir_all(folder);
        }
        let _ = fs::write(
            &self.file,
            serde_json::to_string(list).expect("strings serialize"),
        );
    }
}
