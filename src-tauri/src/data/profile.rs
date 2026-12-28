//! Files the user owns: hero pools and rule overrides.
use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::error::DataError;
use crate::core::rules::{Rules, UserRules};

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
pub struct Profile {
    /// Position (1..=5) to hero ids.
    #[serde(default)]
    pub pools: BTreeMap<u8, BTreeSet<u32>>,
}

const RULES_TEMPLATE: &str = r#"{
  "heroes": {},
  "counters": [],
  "synergies": [],
  "pairs": []
}
"#;

fn storage(e: impl std::fmt::Display) -> DataError {
    DataError::Storage(e.to_string())
}

pub struct Store {
    dir: PathBuf,
}

impl Store {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    pub fn rules_path(&self) -> PathBuf {
        self.dir.join("rules.json")
    }

    fn profile_path(&self) -> PathBuf {
        self.dir.join("profile.json")
    }

    /// A missing file is an empty profile. A damaged one is set aside and reported once,
    /// so that pools can be saved again.
    pub fn profile(&self) -> Result<Profile, DataError> {
        match read(&self.profile_path())? {
            Some(text) => serde_json::from_str(&text).map_err(|e| {
                // If the rename fails the file is simply reported again next time.
                let _ = std::fs::rename(self.profile_path(), self.dir.join("profile.broken.json"));
                storage(e)
            }),
            None => Ok(Profile::default()),
        }
    }

    pub fn save_profile(&self, profile: &Profile) -> Result<(), DataError> {
        let text = serde_json::to_string_pretty(profile).map_err(storage)?;
        let temp = self.dir.join("profile.json.tmp");
        std::fs::create_dir_all(&self.dir).map_err(storage)?;
        let mut file = std::fs::File::create(&temp).map_err(storage)?;
        file.write_all(text.as_bytes()).map_err(storage)?;
        // The data must be on disk before the rename replaces the old file.
        file.sync_all().map_err(storage)?;
        drop(file);
        std::fs::rename(temp, self.profile_path()).map_err(storage)
    }

    /// Creates an empty override file so the user has something to edit.
    pub fn ensure_rules_file(&self) {
        let path = self.rules_path();
        if !path.exists() && std::fs::create_dir_all(&self.dir).is_ok() {
            // Without the file the built-in rules still apply.
            let _ = std::fs::write(path, RULES_TEMPLATE);
        }
    }

    /// Built-in rules plus the user's file. A broken user file is skipped and described.
    pub fn rules(&self) -> Result<(Rules, Option<String>), DataError> {
        let mut rules = Rules::built_in().map_err(|e| DataError::BadData(e.to_string()))?;
        let user = read(&self.rules_path()).and_then(|text| match text {
            Some(text) => serde_json::from_str::<UserRules>(&text)
                .map(Some)
                .map_err(storage),
            None => Ok(None),
        });
        match user {
            Ok(Some(user)) => {
                rules.apply(user);
                Ok((rules, None))
            }
            Ok(None) => Ok((rules, None)),
            Err(e) => Ok((rules, Some(e.to_string()))),
        }
    }
}

fn read(path: &Path) -> Result<Option<String>, DataError> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(Some(text.trim_start_matches('\u{feff}').to_string())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(storage(e)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store(name: &str) -> Store {
        let dir = std::env::temp_dir().join(format!("dda-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        Store::new(dir)
    }

    #[test]
    fn pools_survive_a_restart() {
        let store = store("pool");
        assert_eq!(store.profile().expect("empty"), Profile::default());
        let mut profile = Profile::default();
        profile.pools.insert(5, [5, 26].into());
        store.save_profile(&profile).expect("save");
        assert_eq!(store.profile().expect("load"), profile);
        let _ = std::fs::remove_dir_all(&store.dir);
    }

    #[test]
    fn damaged_profile_is_set_aside() {
        let store = store("damaged");
        std::fs::create_dir_all(&store.dir).expect("dir");
        std::fs::write(store.profile_path(), "").expect("write");
        assert!(store.profile().is_err());
        assert!(store.dir.join("profile.broken.json").exists());
        assert_eq!(store.profile().expect("fresh"), Profile::default());
        let _ = std::fs::remove_dir_all(&store.dir);
    }

    #[test]
    fn broken_rules_file_is_reported_and_ignored() {
        let store = store("rules");
        store.ensure_rules_file();
        assert_eq!(store.rules().expect("template").1, None);
        std::fs::write(store.rules_path(), "{oops").expect("write");
        let (rules, warning) = store.rules().expect("fallback");
        assert!(warning.is_some() && !rules.heroes.is_empty());
        let _ = std::fs::remove_dir_all(&store.dir);
    }
}
