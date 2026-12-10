use std::{
    collections::{BTreeMap, BTreeSet},
    fs, io,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};

use crate::paths;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct LocalEntry {
    pub id: u64,
    pub name: String,
    pub path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pdf_path: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct LocalState {
    pub done_sections: BTreeSet<u64>,
    pub done_modules: BTreeSet<u64>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub local_files: BTreeMap<u64, Vec<LocalEntry>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_local_dir: Option<String>,
}

impl LocalState {
    pub fn load() -> io::Result<Self> {
        let Some(path) = state_path() else {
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
        let path = state_path().ok_or_else(|| io::Error::other("Set XDG_DATA_HOME or HOME"))?;
        let mut bytes = serde_json::to_vec_pretty(self)?;
        bytes.push(b'\n');
        paths::write_atomic(&path, &bytes, false)
    }

    pub fn is_module_done(&self, module_id: u64) -> bool {
        self.done_modules.contains(&module_id)
    }

    pub fn is_section_done(&self, section_id: u64, module_ids: &[u64]) -> bool {
        if self.done_sections.contains(&section_id) {
            return true;
        }
        !module_ids.is_empty() && module_ids.iter().all(|id| self.done_modules.contains(id))
    }

    pub fn done_count(&self, module_ids: &[u64]) -> usize {
        module_ids
            .iter()
            .filter(|id| self.done_modules.contains(id))
            .count()
    }

    /// Toggles a single module. Returns the new done state.
    pub fn toggle_module(&mut self, section_id: u64, module_id: u64, sibling_ids: &[u64]) -> bool {
        if self.done_modules.remove(&module_id) {
            self.done_sections.remove(&section_id);
            false
        } else {
            self.done_modules.insert(module_id);
            if !sibling_ids.is_empty()
                && sibling_ids.iter().all(|id| self.done_modules.contains(id))
            {
                self.done_sections.insert(section_id);
            }
            true
        }
    }

    /// Toggles an entire section (week) and all of its modules. Returns the new done state.
    pub fn toggle_section(&mut self, section_id: u64, module_ids: &[u64]) -> bool {
        if self.is_section_done(section_id, module_ids) {
            self.done_sections.remove(&section_id);
            for id in module_ids {
                self.done_modules.remove(id);
            }
            false
        } else {
            self.done_sections.insert(section_id);
            for id in module_ids {
                self.done_modules.insert(*id);
            }
            true
        }
    }

    pub fn local_entries(&self, section_id: u64) -> &[LocalEntry] {
        self.local_files
            .get(&section_id)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    pub fn add_local_entry(
        &mut self,
        section_id: u64,
        raw_path: &str,
        custom_name: Option<&str>,
    ) -> LocalEntry {
        let trimmed = raw_path.trim();
        let expanded = paths::expand_tilde(trimmed);
        if let Some(parent) = expanded.parent() {
            let parent_str = parent.to_string_lossy();
            if !parent_str.is_empty() {
                self.last_local_dir = Some(format!("{}/", parent_str.trim_end_matches('/')));
            }
        }
        let name = custom_name
            .map(str::trim)
            .filter(|n| !n.is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| {
                Path::new(trimmed)
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .filter(|n| !n.is_empty())
                    .unwrap_or_else(|| trimmed.to_owned())
            });

        let id = self.next_local_id();
        let pdf_path = detect_companion_pdf(trimmed);
        let entry = LocalEntry {
            id,
            name,
            path: trimmed.to_owned(),
            pdf_path,
        };
        self.local_files
            .entry(section_id)
            .or_default()
            .push(entry.clone());
        entry
    }

    pub fn set_local_pdf(
        &mut self,
        section_id: u64,
        entry_id: u64,
        pdf_path: Option<String>,
    ) -> bool {
        let Some(entries) = self.local_files.get_mut(&section_id) else {
            return false;
        };
        let Some(entry) = entries.iter_mut().find(|e| e.id == entry_id) else {
            return false;
        };
        entry.pdf_path = pdf_path.and_then(|p| {
            let trimmed = p.trim();
            (!trimmed.is_empty()).then(|| trimmed.to_owned())
        });
        true
    }

    pub fn remove_local_entry(&mut self, section_id: u64, entry_id: u64) -> bool {
        let Some(entries) = self.local_files.get_mut(&section_id) else {
            return false;
        };
        let before = entries.len();
        entries.retain(|entry| entry.id != entry_id);
        let removed = entries.len() != before;
        if entries.is_empty() {
            self.local_files.remove(&section_id);
        }
        if removed {
            self.done_modules.remove(&entry_id);
        }
        removed
    }

    fn next_local_id(&self) -> u64 {
        // High-bit namespace so local entry IDs never collide with Moodle module IDs.
        const LOCAL_ID_BASE: u64 = 1_u64 << 62;
        let now_seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;
        let max_existing = self
            .local_files
            .values()
            .flatten()
            .map(|e| e.id)
            .max()
            .unwrap_or(LOCAL_ID_BASE);
        max_existing
            .max(LOCAL_ID_BASE | (now_seed & ((1_u64 << 62) - 1)))
            .saturating_add(1)
    }
}

fn state_path() -> Option<PathBuf> {
    paths::data_dir().map(|dir| dir.join("state.json"))
}

pub fn is_typst_or_latex(path: &str) -> bool {
    let lower = path.trim().to_ascii_lowercase();
    lower.ends_with(".typ") || lower.ends_with(".tex")
}

/// If `raw_path` is a `.typ` or `.tex` file and a sibling `.pdf` with the same stem
/// exists on disk, returns that sibling path (preserving any `~/` prefix).
pub fn detect_companion_pdf(raw_path: &str) -> Option<String> {
    let trimmed = raw_path.trim();
    if !is_typst_or_latex(trimmed) {
        return None;
    }
    let stem_len = trimmed.len().checked_sub(4)?;
    let candidate = format!("{}.pdf", &trimmed[..stem_len]);
    let expanded = paths::expand_tilde(&candidate);
    expanded.is_file().then_some(candidate)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggle_section_marks_and_unmarks_all_modules() {
        let mut state = LocalState::default();
        let mods = [10, 11, 12];

        assert!(state.toggle_section(1, &mods));
        assert!(state.is_section_done(1, &mods));
        assert_eq!(state.done_count(&mods), 3);

        assert!(!state.toggle_section(1, &mods));
        assert!(!state.is_section_done(1, &mods));
        assert_eq!(state.done_count(&mods), 0);
    }

    #[test]
    fn toggling_all_modules_completes_section_and_unmarking_one_reopens_it() {
        let mut state = LocalState::default();
        let mods = [10, 11];

        assert!(state.toggle_module(1, 10, &mods));
        assert!(!state.is_section_done(1, &mods));

        assert!(state.toggle_module(1, 11, &mods));
        assert!(state.is_section_done(1, &mods));

        assert!(!state.toggle_module(1, 10, &mods));
        assert!(!state.is_section_done(1, &mods));
        assert_eq!(state.done_count(&mods), 1);
    }

    #[test]
    fn add_and_remove_local_entry_tracks_last_dir() {
        let mut state = LocalState::default();
        let entry =
            state.add_local_entry(42, "/home/nihil/.local/src/Kursy-UWr/aisd/lab1.typ", None);
        assert_eq!(entry.name, "lab1.typ");
        assert_eq!(
            state.last_local_dir.as_deref(),
            Some("/home/nihil/.local/src/Kursy-UWr/aisd/")
        );
        assert_eq!(state.local_entries(42).len(), 1);
        assert!(state.remove_local_entry(42, entry.id));
        assert!(state.local_entries(42).is_empty());
    }

    #[test]
    fn auto_detects_and_manually_updates_companion_pdf() {
        let dir = tempfile::tempdir().unwrap();
        let typ_path = dir.path().join("lista1.typ");
        let pdf_path = dir.path().join("lista1.pdf");
        fs::write(&typ_path, "= Lista 1").unwrap();
        fs::write(&pdf_path, b"%PDF-1.7").unwrap();

        let mut state = LocalState::default();
        let entry = state.add_local_entry(7, &typ_path.to_string_lossy(), None);
        assert_eq!(
            entry.pdf_path.as_deref(),
            Some(pdf_path.to_string_lossy().as_ref())
        );

        let custom_pdf = dir
            .path()
            .join("compiled.pdf")
            .to_string_lossy()
            .into_owned();
        assert!(state.set_local_pdf(7, entry.id, Some(custom_pdf.clone())));
        assert_eq!(
            state.local_entries(7)[0].pdf_path.as_deref(),
            Some(custom_pdf.as_str())
        );

        assert!(state.set_local_pdf(7, entry.id, None));
        assert_eq!(state.local_entries(7)[0].pdf_path, None);
    }
}
