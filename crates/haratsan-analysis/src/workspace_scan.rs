use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::graph::extract::SupportedLanguage;

#[derive(Debug, Clone)]
pub struct SourceFile {
    pub path: PathBuf,
    pub rel: String,
    pub hash: String,
}

pub fn scan_workspace(workspace: &Path) -> Vec<SourceFile> {
    collect_source_files(workspace)
        .into_iter()
        .filter_map(|path| {
            let rel = path
                .strip_prefix(workspace)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            let content = std::fs::read_to_string(&path).ok()?;
            Some(SourceFile {
                path,
                rel,
                hash: sha256(&content),
            })
        })
        .collect()
}

pub fn sha256(content: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(content.as_bytes());
    hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn collect_source_files(workspace: &Path) -> Vec<PathBuf> {
    ignore::WalkBuilder::new(workspace)
        .hidden(true)
        .git_ignore(true)
        .build()
        .filter_map(|entry| {
            let path = entry.ok()?.into_path();
            if !path.is_file() {
                return None;
            }
            let ext = path.extension().and_then(|e| e.to_str())?;
            SupportedLanguage::from_extension(ext).map(|_| path)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_is_stable_and_content_sensitive() {
        assert_eq!(sha256("abc"), sha256("abc"));
        assert_ne!(sha256("abc"), sha256("abcd"));
    }

    #[test]
    fn scan_hashes_supported_files_with_relative_paths() {
        let workspace = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(workspace.path().join("src")).unwrap();
        std::fs::write(workspace.path().join("src/lib.rs"), "fn one() {}\n").unwrap();
        std::fs::write(workspace.path().join("notes.txt"), "not source\n").unwrap();

        let scan = scan_workspace(workspace.path());
        assert_eq!(scan.len(), 1);
        assert_eq!(scan[0].rel, "src/lib.rs");
        assert_eq!(scan[0].hash, sha256("fn one() {}\n"));
    }

    #[test]
    fn scan_honours_gitignore() {
        let workspace = tempfile::tempdir().unwrap();
        std::fs::create_dir(workspace.path().join(".git")).unwrap();
        std::fs::write(workspace.path().join(".gitignore"), "ignored.rs\n").unwrap();
        std::fs::write(workspace.path().join("kept.rs"), "fn kept() {}\n").unwrap();
        std::fs::write(workspace.path().join("ignored.rs"), "fn ignored() {}\n").unwrap();

        let scan = scan_workspace(workspace.path());
        let files: Vec<_> = scan.iter().map(|file| file.rel.as_str()).collect();
        assert!(files.contains(&"kept.rs"));
        assert!(!files.contains(&"ignored.rs"));
    }
}
