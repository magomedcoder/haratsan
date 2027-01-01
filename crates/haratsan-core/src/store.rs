use crate::config::haratsan_home;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

pub fn project_key(root: &Path) -> String {
    let canon = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let mut hasher = Sha256::new();
    hasher.update(canon.to_string_lossy().as_bytes());
    format!("{:x}", hasher.finalize())
}

pub fn project_dir(root: &Path) -> PathBuf {
    haratsan_home().join("projects").join(project_key(root))
}

pub fn project_path(root: &Path, rel: impl AsRef<Path>) -> PathBuf {
    project_dir(root).join(rel)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_dir_lives_under_home_projects() {
        let home = tempfile::tempdir().unwrap();
        let project = tempfile::tempdir().unwrap();
        crate::config::with_haratsan_home(home.path(), || {
            let dir = project_dir(project.path());
            assert!(dir.starts_with(home.path().join("projects")));
            assert!(!dir.starts_with(project.path()));
            assert_eq!(
                project_path(project.path(), "plan.json"),
                dir.join("plan.json")
            );
        });
    }
}
