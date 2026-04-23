use std::{
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};
use directories::ProjectDirs;

use crate::simulation::Aquarium;

pub fn default_save_path() -> PathBuf {
    ProjectDirs::from("dev", "tidepool", "tidepool-tui")
        .map(|dirs| dirs.data_dir().join("aquarium.json"))
        .unwrap_or_else(|| PathBuf::from(".tidepool-save.json"))
}

pub fn load(path: &Path) -> Result<Aquarium> {
    let contents = fs::read_to_string(path)
        .with_context(|| format!("failed to read save file {}", path.display()))?;
    serde_json::from_str(&contents)
        .with_context(|| format!("failed to parse save file {}", path.display()))
}

pub fn save(path: &Path, aquarium: &Aquarium) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create save directory {}", parent.display()))?;
    }
    let contents = serde_json::to_string_pretty(aquarium)?;
    fs::write(path, contents)
        .with_context(|| format!("failed to write save file {}", path.display()))
}
