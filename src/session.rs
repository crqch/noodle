use std::{fs, io};

use serde::{Deserialize, Serialize};

use crate::paths;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Session {
    pub base_url: String,
    pub wstoken: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub privatetoken: Option<String>,
    pub user_id: u64,
    pub username: String,
    pub fullname: String,
    pub site_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moodle_release: Option<String>,
}

impl Session {
    pub fn load() -> io::Result<Option<Self>> {
        let Some(path) = paths::session_path() else {
            return Ok(None);
        };
        match fs::read(&path) {
            Ok(data) => {
                let session = serde_json::from_slice(&data).map_err(|error| {
                    io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!("{} ({error})", path.display()),
                    )
                })?;
                Ok(Some(session))
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    pub fn save(&self) -> io::Result<()> {
        let path =
            paths::session_path().ok_or_else(|| io::Error::other("Set XDG_DATA_HOME or HOME"))?;
        let mut bytes = serde_json::to_vec_pretty(self)?;
        bytes.push(b'\n');
        paths::write_atomic(&path, &bytes, true)
    }

    pub fn remove() -> io::Result<bool> {
        let Some(path) = paths::session_path() else {
            return Ok(false);
        };
        match fs::remove_file(&path) {
            Ok(()) => Ok(true),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(error) => Err(error),
        }
    }
}
