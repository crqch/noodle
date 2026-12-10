use std::{collections::BTreeSet, fs, io, path::PathBuf};

use serde::{Deserialize, Serialize};

use crate::paths;

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct LocalState {
    pub done_sections: BTreeSet<u64>,
    pub done_modules: BTreeSet<u64>,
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
}

fn state_path() -> Option<PathBuf> {
    paths::data_dir().map(|dir| dir.join("state.json"))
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
}
