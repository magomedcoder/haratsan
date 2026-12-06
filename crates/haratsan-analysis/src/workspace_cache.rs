use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

fn workspace_hash(workspace: &Path) -> String {
    let mut h = DefaultHasher::new();
    workspace.to_string_lossy().hash(&mut h);
    format!("{:x}", h.finish())
}

pub fn workspace_cache_dir(workspace: &Path, name: &str) -> PathBuf {
    workspace
        .join(".haratsan")
        .join("workspace")
        .join(workspace_hash(workspace))
        .join(name)
}
