use std::{
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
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

pub fn quarantine(path: &Path) -> Result<PathBuf> {
    let quarantined = quarantined_path(path);
    fs::rename(path, &quarantined).with_context(|| {
        format!(
            "failed to quarantine save file {} to {}",
            path.display(),
            quarantined.display()
        )
    })?;
    Ok(quarantined)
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

fn quarantined_path(path: &Path) -> PathBuf {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("aquarium.json");

    let base = path.with_file_name(format!("{file_name}.invalid-{timestamp}"));
    if !base.exists() {
        return base;
    }

    for suffix in 1.. {
        let candidate = path.with_file_name(format!("{file_name}.invalid-{timestamp}-{suffix}"));
        if !candidate.exists() {
            return candidate;
        }
    }
    unreachable!("unbounded suffix search always returns")
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn quarantine_moves_existing_save_aside() {
        let dir = std::env::temp_dir().join(format!(
            "tidepool-storage-test-{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        let save_path = dir.join("aquarium.json");
        fs::write(&save_path, "not json").unwrap();

        let quarantined = quarantine(&save_path).unwrap();

        assert!(!save_path.exists());
        assert!(quarantined.exists());
        assert!(
            quarantined
                .file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("aquarium.json.invalid-")
        );

        fs::remove_dir_all(dir).unwrap();
    }
}
