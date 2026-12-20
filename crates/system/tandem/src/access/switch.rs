use crate::L10N;
use crate::errors::{Answer, TandemError};
use i18n::t;
use std::path::PathBuf;
use std::sync::Mutex;
use std::{env, fs, io};
use zbus::Connection;

pub(crate) struct Switch {
    path: PathBuf,
    state: Mutex<(bool, u64)>,
}

impl Switch {
    pub(crate) fn load() -> io::Result<Self> {
        let root = env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| env::home_dir().map(|home| home.join(".config")))
            .ok_or(io::ErrorKind::NotFound)?;
        let path = root.join("luft/tandem-disabled");
        let enabled = !path.try_exists()?;
        Ok(Self {
            path,
            state: Mutex::new((enabled, 0)),
        })
    }

    pub(crate) fn enabled(&self) -> bool {
        self.state.lock().expect("never poisoned").0
    }

    pub(crate) fn generation(&self) -> Answer<u64> {
        let (enabled, generation) = *self.state.lock().expect("never poisoned");
        if !enabled {
            return Err(TandemError::Denied(t!(L10N, "tandem-disabled")));
        }
        Ok(generation)
    }

    pub(crate) fn set(&self, enabled: bool) -> Answer<()> {
        let mut state = self.state.lock().expect("never poisoned");
        if state.0 == enabled {
            return Ok(());
        }
        if enabled {
            fs::remove_file(&self.path)?;
        } else {
            fs::create_dir_all(self.path.parent().expect("config directory"))?;
            fs::File::create_new(&self.path)?;
        }
        *state = (enabled, state.1 + 1);
        Ok(())
    }
}

impl super::WindowAccess {
    pub(crate) fn configure(&self, enabled: bool, connection: &Connection) -> Answer<()> {
        self.switch.set(enabled)?;
        if !enabled {
            self.revoke_all(connection);
        }
        Ok(())
    }
}
