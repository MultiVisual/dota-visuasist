//! The program's folder, `%AppData%\MultiVisuals\DotaVisuAsist`, and the settings kept in it:
//! the current ones in `settings.json` and named copies in `configs\`.
use std::path::{Path, PathBuf};

use super::error::DataError;

/// Files of earlier builds, which kept them under the application identifier.
const OLD_FILES: [&str; 3] = ["rules.json", "profile.json", "vision.json"];
const MAX_NAME: usize = 40;
const RESERVED: [&str; 4] = ["con", "prn", "aux", "nul"];

pub fn folder(data: &Path) -> PathBuf {
    data.join("MultiVisuals").join("DotaVisuAsist")
}

/// Copies what an earlier build left behind; a file already in place is never replaced.
pub fn import_old(old: &Path, new: &Path) {
    if std::fs::create_dir_all(new).is_err() {
        return;
    }
    for name in OLD_FILES {
        let (from, to) = (old.join(name), new.join(name));
        if from.is_file() && !to.exists() {
            if let Err(e) = std::fs::copy(&from, &to) {
                eprintln!("{name}: {e}");
            }
        }
    }
}

fn storage(e: impl std::fmt::Display) -> DataError {
    DataError::Storage(e.to_string())
}

/// A name becomes a file name, so it must not be able to leave the folder or be refused by it.
fn valid(name: &str) -> bool {
    let device = name.split('.').next().unwrap_or_default().to_lowercase();
    !name.is_empty()
        && name.chars().count() <= MAX_NAME
        && !name.starts_with(['.', ' '])
        && !name.ends_with(['.', ' '])
        && !name
            .chars()
            .any(|c| c.is_control() || "<>:\"/\\|?*".contains(c))
        && !RESERVED.contains(&device.as_str())
        && !((device.starts_with("com") || device.starts_with("lpt")) && device.len() == 4)
}

fn path(root: &Path, name: &str) -> Result<PathBuf, DataError> {
    if !valid(name) {
        return Err(DataError::BadData("config name".into()));
    }
    Ok(root.join("configs").join(format!("{name}.json")))
}

fn write(to: &Path, text: &str) -> Result<(), DataError> {
    if let Some(parent) = to.parent() {
        std::fs::create_dir_all(parent).map_err(storage)?;
    }
    // Written beside the target first, so an interrupted save cannot leave half a file.
    let temp = to.with_extension("tmp");
    std::fs::write(&temp, text).map_err(storage)?;
    std::fs::rename(temp, to).map_err(storage)
}

pub fn current(root: &Path) -> Option<String> {
    std::fs::read_to_string(root.join("settings.json")).ok()
}

pub fn save_current(root: &Path, text: &str) -> Result<(), DataError> {
    write(&root.join("settings.json"), text)
}

pub fn list(root: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(root.join("configs")) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .filter_map(|e| {
            let path = e.ok()?.path();
            let json = path.extension()?.eq_ignore_ascii_case("json");
            let name = path.file_stem()?.to_str()?;
            (json && valid(name)).then(|| name.to_string())
        })
        .collect();
    names.sort_by_key(|n| n.to_lowercase());
    names
}

pub fn save(root: &Path, name: &str, text: &str) -> Result<(), DataError> {
    write(&path(root, name)?, text)
}

pub fn read(root: &Path, name: &str) -> Result<String, DataError> {
    std::fs::read_to_string(path(root, name)?).map_err(storage)
}

/// Another config under the new name is kept: the rename is refused.
pub fn rename(root: &Path, from: &str, to: &str) -> Result<(), DataError> {
    let (source, target) = (path(root, from)?, path(root, to)?);
    if target.exists() && from.to_lowercase() != to.to_lowercase() {
        return Err(DataError::BadData("config exists".into()));
    }
    std::fs::rename(source, target).map_err(storage)
}

pub fn delete(root: &Path, name: &str) -> Result<(), DataError> {
    std::fs::remove_file(path(root, name)?).map_err(storage)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("dva-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn saves_lists_renames_and_deletes() {
        let root = temp("configs");
        save(&root, "support", "{}").unwrap();
        save(&root, "Carry game", "{\"a\":1}").unwrap();
        assert_eq!(list(&root), ["Carry game", "support"]);
        assert!(rename(&root, "support", "Carry game").is_err());
        rename(&root, "support", "mid").unwrap();
        assert_eq!(read(&root, "mid").unwrap(), "{}");
        delete(&root, "mid").unwrap();
        assert_eq!(list(&root), ["Carry game"]);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn refuses_names_that_are_not_plain_file_names() {
        for name in ["", "..", "a/b", "a\\b", "c:", "CON", "com1", " x", "x."] {
            assert!(!valid(name), "{name:?}");
        }
        for name in ["support", "Керрі 2", "comet", "my.config"] {
            assert!(valid(name), "{name:?}");
        }
    }

    #[test]
    fn old_files_are_copied_once() {
        let (old, new) = (temp("old"), temp("new"));
        std::fs::create_dir_all(&old).unwrap();
        std::fs::write(old.join("rules.json"), "old").unwrap();
        import_old(&old, &new);
        std::fs::write(old.join("rules.json"), "changed").unwrap();
        import_old(&old, &new);
        assert_eq!(
            std::fs::read_to_string(new.join("rules.json")).unwrap(),
            "old"
        );
        std::fs::remove_dir_all(old).unwrap();
        std::fs::remove_dir_all(new).unwrap();
    }
}
