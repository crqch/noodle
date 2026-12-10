use std::{collections::BTreeMap, fs, io, path::PathBuf};

use serde::{Deserialize, Serialize};

use crate::{
    appearance::{Chrome, Theme},
    paths,
};

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Config {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub download_dir: Option<String>,
    pub theme: Theme,
    #[serde(default)]
    pub theme_configured: bool,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub course_themes: BTreeMap<u64, Theme>,
}

impl Config {
    pub fn load() -> io::Result<Self> {
        let Some(path) = paths::config_path() else {
            return Ok(Self::default());
        };
        match fs::read(&path) {
            Ok(data) => serde_json::from_slice(&data).map_err(|error| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("{} ({error})", path.display()),
                )
            }),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(error),
        }
    }

    pub fn save(&self) -> io::Result<()> {
        let path =
            paths::config_path().ok_or_else(|| io::Error::other("Set XDG_CONFIG_HOME or HOME"))?;
        let mut bytes = serde_json::to_vec_pretty(self)?;
        bytes.push(b'\n');
        paths::write_atomic(&path, &bytes, false)
    }

    pub fn resolved_download_dir(&self) -> io::Result<PathBuf> {
        if let Some(custom) = &self.download_dir {
            let trimmed = custom.trim();
            if !trimmed.is_empty() {
                return Ok(paths::expand_tilde(trimmed));
            }
        }
        paths::default_download_dir()
            .ok_or_else(|| io::Error::other("Set XDG_DOWNLOAD_DIR or HOME"))
    }

    pub fn display_download_dir(&self) -> String {
        if let Some(custom) = &self.download_dir {
            let trimmed = custom.trim();
            if !trimmed.is_empty() {
                return trimmed.to_owned();
            }
        }
        paths::default_download_dir()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "~/Downloads/noodle".into())
    }

    pub fn active_theme(&self, course_id: Option<u64>) -> Theme {
        course_id
            .and_then(|id| self.course_themes.get(&id).copied())
            .unwrap_or(self.theme)
    }

    pub fn chrome(&self, course_id: Option<u64>) -> Chrome {
        self.active_theme(course_id).chrome()
    }
}
