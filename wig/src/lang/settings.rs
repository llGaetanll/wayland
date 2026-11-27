use std::path::Path;
use std::path::PathBuf;

use serde::Deserialize;

use crate::lang::error::Error;
use crate::lang::room::Room;

pub const FILE: &str = "wig.toml";

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    pub indent: usize,
    pub tabs: bool,
    pub width: usize,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            indent: 4,
            tabs: false,
            width: 79,
        }
    }
}

impl Settings {
    pub fn read(directory: &Path) -> Result<Self, Error> {
        let Some(path) = found(directory) else {
            return Ok(Self::default());
        };

        let Ok(text) = std::fs::read_to_string(&path) else {
            return Ok(Self::default());
        };

        toml::from_str(&text).map_err(|err| Error::BadSettings {
            path: path.display().to_string(),
            reason: err.message().to_owned(),
        })
    }

    pub fn pad(self, depth: usize) -> String {
        match self.tabs {
            true => "\t".repeat(depth),
            false => " ".repeat(depth * self.indent),
        }
    }

    pub fn fits(self, room: Room, text: &str) -> bool {
        self.pad(room.depth).len() + room.used + text.len() + room.reserved <= self.width
    }
}

fn found(directory: &Path) -> Option<PathBuf> {
    let mut at = Some(directory);

    while let Some(directory) = at {
        let path = directory.join(FILE);

        if path.is_file() {
            return Some(path);
        }

        at = directory.parent();
    }

    None
}
