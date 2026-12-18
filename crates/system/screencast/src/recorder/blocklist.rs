use std::env;
use std::fs;
use std::path::PathBuf;

const FILE: &str = "screencast-pipeline-blocklist";

pub(crate) struct Blocklist {
    file: Option<PathBuf>,
    crashed: Vec<String>,
}

fn valid_display(display: &str) -> bool {
    !display.is_empty() && display != "." && display != ".." && !display.contains(['/', '\0'])
}

impl Blocklist {
    pub(crate) fn load() -> Self {
        let file = env::var_os("XDG_RUNTIME_DIR")
            .filter(|dir| !dir.is_empty())
            .map(PathBuf::from)
            .and_then(|runtime| {
                let display = env::var("WAYLAND_DISPLAY").ok()?;
                valid_display(&display).then(|| runtime.join("kestrel").join(display).join(FILE))
            });
        let crashed = file
            .as_ref()
            .and_then(|path| fs::read_to_string(path).ok())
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
        let Some(file) = &self.file else {
            return;
        };
        if list.is_empty() {
            let _ = fs::remove_file(file);
            return;
        }
        if let Some(folder) = file.parent() {
            let _ = fs::create_dir_all(folder);
        }
        let _ = fs::write(
            file,
            serde_json::to_string(list).expect("strings serialize"),
        );
    }
}
