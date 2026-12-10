use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};

use crate::{
    model::{Course, Section},
    paths,
};

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct DiskCache {
    pub base_url: String,
    pub user_id: u64,
    pub courses: Vec<Course>,
    pub sections: BTreeMap<u64, Vec<Section>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<u64>,
}

impl DiskCache {
    pub fn empty(base_url: impl Into<String>, user_id: u64) -> Self {
        Self {
            base_url: base_url.into(),
            user_id,
            courses: Vec::new(),
            sections: BTreeMap::new(),
            updated_at: None,
        }
    }

    #[allow(dead_code)]
    pub fn load(base_url: &str, user_id: u64) -> Self {
        let Some(path) = cache_path() else {
            return Self::empty(base_url, user_id);
        };
        Self::load_from(&path, base_url, user_id)
    }

    pub fn load_from(path: &Path, base_url: &str, user_id: u64) -> Self {
        let Ok(data) = fs::read(path) else {
            return Self::empty(base_url, user_id);
        };
        match serde_json::from_slice::<Self>(&data) {
            Ok(cache) if cache.base_url == base_url && cache.user_id == user_id => cache,
            _ => Self::empty(base_url, user_id),
        }
    }

    #[allow(dead_code)]
    pub fn save(&self) -> io::Result<()> {
        let path = cache_path().ok_or_else(|| io::Error::other("Set XDG_CACHE_HOME or HOME"))?;
        self.save_to(&path)
    }

    pub fn save_to(&self, path: &Path) -> io::Result<()> {
        let mut bytes = serde_json::to_vec(self)?;
        bytes.push(b'\n');
        paths::write_atomic(path, &bytes, false)
    }

    #[allow(dead_code)]
    pub fn set_courses(&mut self, courses: Vec<Course>) {
        self.courses = courses;
        self.touch();
    }

    #[allow(dead_code)]
    pub fn set_sections(&mut self, course_id: u64, sections: Vec<Section>) {
        self.sections.insert(course_id, sections);
        self.touch();
    }

    fn touch(&mut self) {
        self.updated_at = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .ok()
            .map(|d| d.as_secs());
    }
}

fn cache_path() -> Option<PathBuf> {
    paths::cache_dir().map(|dir| dir.join("cache.json"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disk_cache_roundtrips_and_isolates_by_user_and_site() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("cache.json");

        let mut cache = DiskCache::empty("https://skos.ii.uni.wroc.pl", 42);
        cache.set_courses(vec![Course {
            id: 1,
            shortname: "AiSD".into(),
            fullname: "Algorithms".into(),
            summary: String::new(),
            is_favourite: true,
            hidden: false,
            progress: None,
        }]);
        cache.save_to(&path).unwrap();

        let loaded = DiskCache::load_from(&path, "https://skos.ii.uni.wroc.pl", 42);
        assert_eq!(loaded.courses.len(), 1);
        assert_eq!(loaded.courses[0].shortname, "AiSD");

        let other_user = DiskCache::load_from(&path, "https://skos.ii.uni.wroc.pl", 99);
        assert!(other_user.courses.is_empty());

        let other_site = DiskCache::load_from(&path, "https://other.edu", 42);
        assert!(other_site.courses.is_empty());
    }
}
