use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

const APP_NAME: &str = "noodle";

pub fn config_path() -> Option<PathBuf> {
    xdg_dir("XDG_CONFIG_HOME", ".config").map(|dir| dir.join(APP_NAME).join("config.json"))
}

pub fn data_dir() -> Option<PathBuf> {
    xdg_dir("XDG_DATA_HOME", ".local/share").map(|dir| dir.join(APP_NAME))
}

pub fn session_path() -> Option<PathBuf> {
    data_dir().map(|dir| dir.join("session.json"))
}

#[allow(dead_code)]
pub fn cache_dir() -> Option<PathBuf> {
    xdg_dir("XDG_CACHE_HOME", ".cache").map(|dir| dir.join(APP_NAME))
}

pub fn default_download_dir() -> Option<PathBuf> {
    if let Some(dir) = env_path("XDG_DOWNLOAD_DIR") {
        return Some(dir.join(APP_NAME));
    }
    env_path("HOME").map(|home| home.join("Downloads").join(APP_NAME))
}

pub fn expand_tilde(raw: &str) -> PathBuf {
    if raw == "~"
        && let Some(home) = env_path("HOME")
    {
        return home;
    }
    if let Some(rest) = raw.strip_prefix("~/")
        && let Some(home) = env_path("HOME")
    {
        return home.join(rest);
    }
    PathBuf::from(raw)
}

pub fn write_atomic(path: &Path, bytes: &[u8], secret: bool) -> io::Result<()> {
    let target = match fs::canonicalize(path) {
        Ok(existing) => existing,
        Err(error) if error.kind() == io::ErrorKind::NotFound => path.to_path_buf(),
        Err(error) => return Err(error),
    };
    let directory = target.parent().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("path has no parent directory: {}", target.display()),
        )
    })?;
    fs::create_dir_all(directory)?;

    let mut file = tempfile::NamedTempFile::new_in(directory)?;
    #[cfg(unix)]
    if secret {
        use std::os::unix::fs::PermissionsExt;
        file.as_file()
            .set_permissions(fs::Permissions::from_mode(0o600))?;
    }
    #[cfg(not(unix))]
    let _ = secret;

    file.write_all(bytes)?;
    file.as_file().sync_all()?;
    file.persist(&target).map_err(|error| error.error)?;
    Ok(())
}

fn xdg_dir(env_key: &str, fallback_subpath: &str) -> Option<PathBuf> {
    if let Some(dir) = env_path(env_key) {
        return Some(dir);
    }
    env_path("HOME").map(|home| home.join(fallback_subpath))
}

fn env_path(key: &str) -> Option<PathBuf> {
    env::var_os(key)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expand_tilde_preserves_absolute_paths() {
        assert_eq!(expand_tilde("/tmp/noodle"), PathBuf::from("/tmp/noodle"));
    }

    #[test]
    fn write_atomic_creates_and_overwrites_file() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("nested").join("session.json");
        write_atomic(&target, b"first", true).unwrap();
        assert_eq!(fs::read(&target).unwrap(), b"first");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(&target).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600);
        }
        write_atomic(&target, b"second", true).unwrap();
        assert_eq!(fs::read(&target).unwrap(), b"second");
    }
}
