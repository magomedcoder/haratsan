use anyhow::{Context, Result};
use haratsan_core::error::AppError;
use haratsan_core::i18n::{self, Msg};
use haratsan_core::model::{AgentMode, Draft, ProjectProfile};
use haratsan_core::security::path_escapes_root;
use haratsan_lang::adapter;
use haratsan_lang::cache;
use similar::{ChangeTag, TextDiff};
use std::path::PathBuf;

#[derive(Debug)]
pub enum ApplyOutcome {
    Diff(String),
    Written(PathBuf),
}

pub fn apply_draft_mode(
    profile: &ProjectProfile,
    draft: &Draft,
    write: bool,
    update: bool,
    mode: AgentMode,
) -> Result<ApplyOutcome> {
    ensure_allowed(profile, draft, mode)?;
    let abs = profile.root.join(&draft.path);
    if path_escapes_root(&profile.root, &draft.path) {
        return Err(AppError::PathEscapesRoot {
            path: draft.path.display().to_string(),
        }
        .into());
    }

    let old = if abs.exists() {
        std::fs::read_to_string(&abs).unwrap_or_default()
    } else {
        String::new()
    };

    let final_content = if draft.append && abs.exists() {
        merge_append(&old, &draft.content)
    } else {
        draft.content.clone()
    };

    if abs.exists() && !update && !draft.append && write {
        return Err(
            anyhow::Error::new(AppError::PathNeedsUpdate).context(draft.path.display().to_string())
        );
    }

    let diff = render_diff(&draft.path.display().to_string(), &old, &final_content);
    if !write {
        return Ok(ApplyOutcome::Diff(diff));
    }

    if let Some(parent) = abs.parent() {
        std::fs::create_dir_all(parent).with_context(|| i18n::io_ctx(Msg::IoCreate, parent))?;
    }
    std::fs::write(&abs, &final_content).with_context(|| i18n::io_ctx(Msg::IoWrite, &abs))?;
    let _ = cache::invalidate(&profile.root);
    let rel = draft.path.to_string_lossy().replace('\\', "/");
    let _ = haratsan_analysis::index_service::IndexService::touch(
        &profile.root,
        &[rel],
        &haratsan_core::config::AnalysisConfig::default(),
    );
    Ok(ApplyOutcome::Written(draft.path.clone()))
}

fn merge_append(old: &str, addition: &str) -> String {
    let add = addition.trim();
    if old.contains(add) {
        return old.to_string();
    }
    let mut out = old.trim_end().to_string();
    out.push_str("\n\n// --- дополнение haratsan ---\n");
    out.push_str(add);
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out
}

pub fn ensure_allowed(profile: &ProjectProfile, draft: &Draft, mode: AgentMode) -> Result<()> {
    ensure_path_write_allowed(profile, &draft.path, draft.kind, mode)
}

pub fn ensure_path_write_allowed(
    profile: &ProjectProfile,
    path: &std::path::Path,
    kind: haratsan_core::model::TestKind,
    mode: AgentMode,
) -> Result<()> {
    let s = path.to_string_lossy();

    if s.contains("..") {
        return Err(AppError::PathForbidden {
            detail: s.to_string(),
        }
        .into());
    }

    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
    if matches!(
        name,
        "Cargo.toml"
            | "package.json"
            | "go.mod"
            | "pubspec.yaml"
            | "pyproject.toml"
            | "composer.json"
            | "CMakeLists.txt"
            | "build.gradle"
            | "build.gradle.kts"
            | "pom.xml"
    ) {
        return Err(AppError::ManifestWriteRefused {
            name: name.to_string(),
        }
        .into());
    }

    if mode == AgentMode::Coding {
        return Ok(());
    }

    let adapter = adapter::adapter_for(profile.language)?;
    if !adapter.path_allowed(profile, kind, path) {
        return Err(AppError::PathForbidden {
            detail: format!("{}: {}", profile.language.as_str(), s),
        }
        .into());
    }
    Ok(())
}

fn color_enabled() -> bool {
    use std::io::IsTerminal;
    std::env::var_os("NO_COLOR").is_none() && std::io::stdout().is_terminal()
}

fn render_diff(path: &str, old: &str, new: &str) -> String {
    let color = color_enabled();
    let diff = TextDiff::from_lines(old, new);
    let mut out = format!("--- a/{path}\n+++ b/{path}\n");
    for change in diff.iter_all_changes() {
        let (sign, paint) = match change.tag() {
            ChangeTag::Delete => ("-", "\x1b[31m"),
            ChangeTag::Insert => ("+", "\x1b[32m"),
            ChangeTag::Equal => (" ", ""),
        };
        if color && !paint.is_empty() {
            out.push_str(paint);
        }
        out.push_str(sign);
        out.push_str(change.value());
        if !change.value().ends_with('\n') {
            out.push('\n');
        }
        if color && !paint.is_empty() {
            out.push_str("\x1b[0m");
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use haratsan_core::model::{Capabilities, Language, TestKind, TestStyle};
    use std::path::Path;

    fn profile_rust(root: &Path) -> ProjectProfile {
        ProjectProfile {
            root: root.to_path_buf(),
            language: Language::Rust,
            package_name: "demo".into(),
            edition: Some("2021".into()),
            supported: true,
            test_command: "cargo test".into(),
            test_style: TestStyle::InlineCfgTest,
            src_dir: Some(root.join("src")),
            tests_dir: Some(root.join("tests")),
            has_existing_tests: false,
            unit_framework: Some("cargo".into()),
            ui_framework: None,
            ui_ready: false,
            capabilities: Capabilities {
                unit: true,
                integration: true,
                contract: true,
                ui: false,
            },
            notes: vec![],
            android_opt_in: false,
            package_filter: None,
        }
    }

    #[test]
    fn refuses_lib_rs() {
        let dir = tempfile::tempdir().unwrap();
        let profile = profile_rust(dir.path());
        let draft = Draft {
            path: PathBuf::from("src/lib.rs"),
            content: "fn main(){}".into(),
            kind: TestKind::Unit,
            symbol_name: "x".into(),
            filter_name: "x".into(),
            append: false,
        };
        assert!(ensure_allowed(&profile, &draft, AgentMode::Tests).is_err());
        assert!(ensure_allowed(&profile, &draft, AgentMode::Coding).is_ok());
    }

    #[test]
    fn dry_run_does_not_write() {
        let dir = tempfile::tempdir().unwrap();
        let profile = profile_rust(dir.path());
        let draft = Draft {
            path: PathBuf::from("tests/foo_unit.rs"),
            content: "#[test] fn t(){ assert!(true); }\n".into(),
            kind: TestKind::Unit,
            symbol_name: "foo".into(),
            filter_name: "foo_unit".into(),
            append: false,
        };
        let out = apply_draft_mode(&profile, &draft, false, false, AgentMode::Tests).unwrap();
        assert!(matches!(out, ApplyOutcome::Diff(_)));
        assert!(!dir.path().join("tests/foo_unit.rs").exists());
    }
}
