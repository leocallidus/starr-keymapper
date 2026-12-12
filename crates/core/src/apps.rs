//! Package allowlist and per-application layout storage.
//! The built-in game is implicit, so removing the file never disables it.
use crate::{GAME_PACKAGE, msg, profiles};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeSet,
    io::Read,
    path::{Path, PathBuf},
};

pub fn valid_package(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 255
        && id.split('.').all(|segment| {
            segment
                .as_bytes()
                .first()
                .is_some_and(u8::is_ascii_alphabetic)
                && segment
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || c == b'_')
        })
}

pub fn layout_path(game: &Path, package: &str) -> Result<PathBuf, String> {
    if !valid_package(package) {
        return Err(msg::INVALID_APP.get().into());
    }
    if package == GAME_PACKAGE {
        return Ok(game.to_owned());
    }
    Ok(game
        .with_file_name("applications")
        .join(package)
        .join("profiles-v2.json"))
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    Add,
    Remove,
    Select,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Applications {
    packages: BTreeSet<String>,
}

impl Applications {
    pub fn contains(&self, package: &str) -> bool {
        package == GAME_PACKAGE || self.packages.contains(package)
    }

    pub fn list(&self) -> Vec<&str> {
        std::iter::once(GAME_PACKAGE)
            .chain(self.packages.iter().map(String::as_str))
            .collect()
    }

    pub fn load(game: &Path) -> Result<Self, String> {
        let path = game.with_file_name("applications.json");
        let file = match std::fs::File::open(path) {
            Ok(f) => f,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(e.to_string()),
        };
        let mut bytes = vec![];
        file.take(1024 * 1024)
            .read_to_end(&mut bytes)
            .map_err(|e| e.to_string())?;
        let mut apps: Self = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        apps.packages.remove(GAME_PACKAGE);
        if apps.packages.iter().any(|id| !valid_package(id)) {
            return Err(msg::INVALID_APP.get().into());
        }
        Ok(apps)
    }

    pub fn change(&mut self, game: &Path, package: &str, action: Action) -> Result<(), String> {
        if !valid_package(package) {
            return Err(msg::INVALID_APP.get().into());
        }
        if action == Action::Select {
            return if self.contains(package) {
                Ok(())
            } else {
                Err(msg::INVALID_APP.get().into())
            };
        }
        if package == GAME_PACKAGE {
            return Err(msg::PINNED.get().into());
        }
        let mut next = self.clone();
        let changed = match action {
            Action::Add => next.packages.insert(package.to_owned()),
            Action::Remove => next.packages.remove(package),
            Action::Select => unreachable!(),
        };
        if !changed {
            return Err(msg::INVALID_APP.get().into());
        }
        let bytes = profiles::encoded(&next, 1024 * 1024)?;
        profiles::write_atomic(&game.with_file_name("applications.json"), &bytes)?;
        *self = next;
        Ok(())
    }
}
