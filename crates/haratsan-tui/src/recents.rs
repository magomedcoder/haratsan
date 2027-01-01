use anyhow::Result;
use std::path::{Path, PathBuf};

const MAX_RECENTS: usize = 20;

#[derive(Debug, Clone, Default)]
pub struct Recents {
    pub paths: Vec<PathBuf>,
}

impl Recents {
    pub fn load() -> Self {
        let paths = haratsan_core::db::recents_load().unwrap_or_default();
        let mut recents = Self { paths };
        recents.prune_missing();
        recents
    }

    pub fn save(&self) -> Result<()> {
        haratsan_core::db::recents_save(&self.paths)
    }

    pub fn push(&mut self, root: &Path) {
        let root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
        self.paths.retain(|p| p != &root);
        self.paths.insert(0, root);
        if self.paths.len() > MAX_RECENTS {
            self.paths.truncate(MAX_RECENTS);
        }
    }

    pub fn prune_missing(&mut self) {
        self.paths.retain(|p| p.is_dir());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn push_dedups_and_caps() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a");
        let b = dir.path().join("b");
        fs::create_dir_all(&a).unwrap();
        fs::create_dir_all(&b).unwrap();

        let mut r = Recents::default();
        r.push(&a);
        r.push(&b);
        r.push(&a);
        assert_eq!(r.paths[0], a.canonicalize().unwrap());
        assert_eq!(r.paths.len(), 2);
    }

    #[test]
    fn prune_drops_missing() {
        let mut r = Recents {
            paths: vec![PathBuf::from("/no/such/haratsan/path/xyz")],
        };
        r.prune_missing();
        assert!(r.paths.is_empty());
    }

    #[test]
    fn roundtrip_save_load() {
        let home = tempfile::tempdir().unwrap();
        let project = home.path().join("proj");
        fs::create_dir_all(&project).unwrap();
        haratsan_core::config::with_haratsan_home(home.path(), || {
            let mut r = Recents::default();
            r.push(&project);
            r.save().unwrap();
            let loaded = Recents::load();
            assert_eq!(loaded.paths.len(), 1);
            assert_eq!(loaded.paths[0], project.canonicalize().unwrap());
        });
    }
}
