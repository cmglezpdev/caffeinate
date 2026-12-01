use crate::preset::Preset;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::{fs, io, path::Path};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub keep_display_on: bool,
    pub durations: BTreeSet<Preset>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            keep_display_on: false,
            durations: [40, 60, 120, 180]
                .map(|minutes| Preset::try_from(minutes).unwrap())
                .into(),
        }
    }
}

impl Settings {
    /// A missing or unreadable file means the defaults.
    pub fn load(path: &Path) -> Self {
        fs::read(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::write(path, serde_json::to_vec_pretty(self)?)
    }
}
