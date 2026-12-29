use std::path::{Path, PathBuf};

pub fn workspace_cache_dir(workspace: &Path, name: &str) -> PathBuf {
    haratsan_core::store::project_path(workspace, Path::new("workspace").join(name))
}
