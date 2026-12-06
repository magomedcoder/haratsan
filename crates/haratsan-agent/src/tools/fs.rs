use super::{Tool, ToolKind, arg_str, arg_str_opt, truncate};
use crate::AgentContext;
use anyhow::{Result, bail};
use haratsan_core::error::AppError;
use haratsan_core::i18n::{self, Msg};
use haratsan_core::security::{path_escapes_root, skip_dir_name};
use haratsan_fs::WorkspaceFs;
use regex::Regex;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

fn workspace_fs(ctx: &AgentContext) -> WorkspaceFs {
    WorkspaceFs::new(ctx.profile.root.clone())
}

fn resolve(ctx: &AgentContext, rel: &str) -> Result<PathBuf> {
    match workspace_fs(ctx).resolve(rel) {
        Err(_) if path_escapes_root(&ctx.profile.root, Path::new(rel)) => {
            Err(AppError::PathEscapesRoot {
                path: rel.to_string(),
            }
            .into())
        }
        other => other,
    }
}

fn ensure_write_path(ctx: &AgentContext, rel: &str) -> Result<PathBuf> {
    use haratsan_core::model::TestKind;
    use haratsan_pipeline::apply::ensure_path_write_allowed;
    let abs = resolve(ctx, rel)?;
    ensure_path_write_allowed(&ctx.profile, Path::new(rel), TestKind::Unit, ctx.mode)?;
    Ok(abs)
}

fn append_diagnostics(ctx: &AgentContext, rel: &str, base: String) -> String {
    match haratsan_fs::run_rust_diagnostics(&ctx.profile.root, rel) {
        Some(d) => format!("{base}{d}"),
        None => base,
    }
}

fn prepare_parent(abs: &Path, parents: bool) -> Result<()> {
    let Some(parent) = abs.parent() else {
        return Ok(());
    };
    if parent.exists() {
        return Ok(());
    }
    if parents {
        std::fs::create_dir_all(parent)?;
        Ok(())
    } else {
        bail!("parent directory missing: {}", parent.display())
    }
}

pub struct ReadFile;
impl Tool for ReadFile {
    fn name(&self) -> &str {
        "read_file"
    }
    fn description(&self) -> &str {
        "Прочитать файл проекта по относительному пути"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "path": {"type": "string", "description": "Относительный путь"},
                "max_chars": {"type": "integer", "description": "Лимит символов"},
                "start_line": {"type": "integer", "description": "Начальная строка (1-based)"},
                "end_line": {"type": "integer", "description": "Конечная строка (включительно)"}
            },
            "required": ["path"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::ReadOnly
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let rel = arg_str(args, "path")?;
        let abs = resolve(ctx, &rel)?;
        let max = args
            .get("max_chars")
            .and_then(|v| v.as_u64())
            .unwrap_or(20_000) as usize;
        let text = std::fs::read_to_string(&abs)?;
        let start = args
            .get("start_line")
            .and_then(|v| v.as_u64())
            .map(|n| n as usize);
        let end = args
            .get("end_line")
            .and_then(|v| v.as_u64())
            .map(|n| n as usize);
        let body = if start.is_some() || end.is_some() {
            let s = start.unwrap_or(1).max(1);
            let e = end.unwrap_or(usize::MAX);
            let mut out = String::new();
            for (i, line) in text.lines().enumerate() {
                let n = i + 1;
                if n < s {
                    continue;
                }
                if n > e {
                    break;
                }
                out.push_str(&format!("{n:>5}| {line}\n"));
            }
            out
        } else {
            text
        };
        ctx.audit.record("read_file", &rel, "ok");
        Ok(truncate(&body, max))
    }
}

pub struct ListDir;
impl Tool for ListDir {
    fn name(&self) -> &str {
        "list_dir"
    }
    fn description(&self) -> &str {
        "Список файлов и каталогов"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "path": {"type": "string", "description": "Относительный каталог (по умолчанию .)"}
            }
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::ReadOnly
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let rel = arg_str_opt(args, "path").unwrap_or_else(|| ".".into());
        let abs = resolve(ctx, &rel)?;
        let mut entries = Vec::new();
        for e in std::fs::read_dir(&abs)? {
            let e = e?;
            let name = e.file_name().to_string_lossy().into_owned();
            if skip_dir_name(&name) {
                continue;
            }
            let kind = if e.file_type()?.is_dir() {
                "dir"
            } else {
                "file"
            };
            entries.push(format!("{kind}\t{name}"));
        }
        entries.sort();
        ctx.audit.record("list_dir", &rel, "ok");
        Ok(entries.join("\n"))
    }
}

pub struct GlobFiles;
impl Tool for GlobFiles {
    fn name(&self) -> &str {
        "glob"
    }
    fn description(&self) -> &str {
        "Найти файлы по шаблону (substring/suffix, напр. *.rs или test_)"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "pattern": {"type": "string"},
                "max": {"type": "integer"}
            },
            "required": ["pattern"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::ReadOnly
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let pattern = arg_str(args, "pattern")?;
        let max = args.get("max").and_then(|v| v.as_u64()).unwrap_or(200) as usize;
        let needle = pattern.replace('*', "");
        let mut out = Vec::new();
        for entry in WalkDir::new(&ctx.profile.root)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if !entry.file_type().is_file() {
                continue;
            }
            if entry
                .path()
                .components()
                .any(|c| c.as_os_str().to_str().map(skip_dir_name).unwrap_or(false))
            {
                continue;
            }
            let rel = entry
                .path()
                .strip_prefix(&ctx.profile.root)
                .unwrap_or(entry.path());
            let s = rel.to_string_lossy();
            let name = entry.file_name().to_string_lossy();
            let ok = if pattern.starts_with('*') {
                name.ends_with(needle.as_str()) || s.ends_with(needle.as_str())
            } else if pattern.ends_with('*') {
                name.starts_with(needle.as_str()) || s.starts_with(needle.as_str())
            } else {
                s.contains(&pattern) || name.contains(&pattern)
            };
            if ok {
                out.push(s.into_owned());
                if out.len() >= max {
                    break;
                }
            }
        }
        ctx.audit
            .record("glob", &pattern, &format!("{} hits", out.len()));
        Ok(out.join("\n"))
    }
}

pub struct GrepFiles;
impl Tool for GrepFiles {
    fn name(&self) -> &str {
        "grep"
    }
    fn description(&self) -> &str {
        "Поиск regex по исходникам: path:line:col + snippet; фильтры glob/path_prefix/lang"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "pattern": {"type": "string"},
                "path": {"type": "string", "description": "Каталог или path_prefix"},
                "path_prefix": {"type": "string"},
                "glob": {"type": "string", "description": "Напр. *.rs или *.ts"},
                "lang": {"type": "string", "description": "rust|ts|python|go|..."},
                "case_insensitive": {"type": "boolean"},
                "word": {"type": "boolean", "description": "Граница слова"},
                "context": {"type": "integer", "description": "Строк контекста -C"},
                "max": {"type": "integer"}
            },
            "required": ["pattern"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::ReadOnly
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let mut pattern = arg_str(args, "pattern")?;
        let word = args.get("word").and_then(|v| v.as_bool()).unwrap_or(false);
        if word {
            pattern = format!(r"\b(?:{pattern})\b");
        }
        let case_i = args
            .get("case_insensitive")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let re = if case_i {
            Regex::new(&format!("(?i){pattern}"))?
        } else {
            Regex::new(&pattern)?
        };
        let start = arg_str_opt(args, "path")
            .or_else(|| arg_str_opt(args, "path_prefix"))
            .map(|p| resolve(ctx, &p))
            .transpose()?
            .unwrap_or_else(|| ctx.profile.root.clone());
        let path_prefix = arg_str_opt(args, "path_prefix").unwrap_or_default();
        let glob = arg_str_opt(args, "glob");
        let lang = arg_str_opt(args, "lang");
        let context = args.get("context").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
        let max = args
            .get("max")
            .and_then(|v| v.as_u64())
            .unwrap_or(ctx.config.analysis.grep_max_hits as u64)
            .max(1) as usize;
        let mut hits = Vec::new();
        let mut total = 0usize;
        for entry in WalkDir::new(&start).into_iter().filter_map(|e| e.ok()) {
            if !entry.file_type().is_file() {
                continue;
            }
            if entry
                .path()
                .components()
                .any(|c| c.as_os_str().to_str().map(skip_dir_name).unwrap_or(false))
            {
                continue;
            }
            let rel = entry
                .path()
                .strip_prefix(&ctx.profile.root)
                .unwrap_or(entry.path());
            let rel_s = rel.to_string_lossy().replace('\\', "/");
            if !path_prefix.is_empty() && !rel_s.starts_with(&path_prefix) {
                continue;
            }
            if let Some(ref g) = glob {
                let g = g.replace('*', "");
                let name = entry.file_name().to_string_lossy();
                if !(name.contains(g.as_str())
                    || rel_s.ends_with(g.as_str())
                    || name.ends_with(g.as_str()))
                {
                    continue;
                }
            }
            if let Some(ref lang) = lang {
                let ext = entry
                    .path()
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("");
                let ok = match lang.to_lowercase().as_str() {
                    "rust" | "rs" => ext == "rs",
                    "ts" | "typescript" => matches!(ext, "ts" | "tsx"),
                    "js" | "javascript" => matches!(ext, "js" | "jsx"),
                    "python" | "py" => ext == "py",
                    "go" => ext == "go",
                    "kotlin" | "kt" => matches!(ext, "kt" | "kts"),
                    "java" => ext == "java",
                    "php" => ext == "php",
                    "dart" => ext == "dart",
                    other => ext == other,
                };
                if !ok {
                    continue;
                }
            }
            let Ok(text) = std::fs::read_to_string(entry.path()) else {
                continue;
            };
            let lines: Vec<&str> = text.lines().collect();
            for (i, line) in lines.iter().enumerate() {
                if let Some(m) = re.find(line) {
                    total += 1;
                    if hits.len() < max {
                        let col = m.start() + 1;
                        let mut block = format!("{rel_s}:{}:{col}:{}", i + 1, line.trim());
                        if context > 0 {
                            let a = i.saturating_sub(context);
                            let b = (i + context + 1).min(lines.len());
                            for (j, l) in lines.iter().enumerate().take(b).skip(a) {
                                if j == i {
                                    continue;
                                }
                                block.push_str(&format!("\n  {}:{}", j + 1, l.trim_end()));
                            }
                        }
                        hits.push(block);
                    }
                }
            }
        }
        ctx.audit.record("grep", &pattern, &format!("{total} hits"));
        if hits.is_empty() {
            Ok(i18n::t(Msg::ToolNoMatches).into())
        } else if total > hits.len() {
            Ok(i18n::tr(
                Msg::ToolGrepMore,
                &[
                    ("hits", &hits.join("\n")),
                    ("n", &(total - hits.len()).to_string()),
                ],
            ))
        } else {
            Ok(hits.join("\n"))
        }
    }
}

pub struct WriteFile;
impl Tool for WriteFile {
    fn name(&self) -> &str {
        "write_file"
    }
    fn description(&self) -> &str {
        "Записать файл (в mode=tests - только тестовые пути; в mode=coding - любой путь в корне проекта)"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "path": {"type": "string"},
                "content": {"type": "string"},
                "kind": {"type": "string", "description": "unit|integration|ui|contract"}
            },
            "required": ["path", "content"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::Write
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        use haratsan_core::model::{Draft, TestKind};
        use haratsan_pipeline::apply::apply_draft_mode;
        let rel = arg_str(args, "path")?;
        let content = arg_str(args, "content")?;
        let kind: TestKind = arg_str_opt(args, "kind")
            .unwrap_or_else(|| "unit".into())
            .parse()
            .map_err(|e: String| anyhow::anyhow!(e))?;
        let draft = Draft {
            path: PathBuf::from(&rel),
            content,
            kind,
            symbol_name: Path::new(&rel)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("test")
                .to_string(),
            filter_name: String::new(),
            append: false,
        };
        if ctx.dry_run {
            let out = apply_draft_mode(&ctx.profile, &draft, false, true, ctx.mode)?;
            ctx.audit.record("write_file", &rel, "dry_run");
            return Ok(format!("{out:?}"));
        }
        let out = apply_draft_mode(&ctx.profile, &draft, true, true, ctx.mode)?;
        ctx.audit.record("write_file", &rel, "written");
        Ok(append_diagnostics(ctx, &rel, format!("{out:?}")))
    }
}

fn replacement_content(args: &serde_json::Value) -> Result<String> {
    if let Some(s) = args.get("content").and_then(|v| v.as_str()) {
        return Ok(s.to_string());
    }
    if let Some(s) = args.get("new").and_then(|v| v.as_str()) {
        return Ok(s.to_string());
    }
    if args.get("start_line").is_some() {
        return Ok(String::new());
    }
    bail!("missing content or new")
}

fn split_trailing_newline(text: &str) -> (Vec<String>, bool) {
    let trailing = text.ends_with('\n');
    let lines: Vec<String> = text.lines().map(str::to_string).collect();
    (lines, trailing)
}

fn join_lines(lines: &[String], trailing_newline: bool) -> String {
    let mut out = lines.join("\n");
    if trailing_newline && !out.is_empty() {
        out.push('\n');
    }
    out
}

fn apply_line_range(
    text: &str,
    start_line: usize,
    end_line: usize,
    replacement: &str,
) -> Result<String> {
    if start_line == 0 {
        bail!("start_line must be >= 1");
    }
    let (mut lines, trailing) = split_trailing_newline(text);
    if start_line > lines.len().saturating_add(1) {
        bail!(
            "start_line {start_line} out of range (file has {} lines)",
            lines.len()
        );
    }
    if end_line < start_line.saturating_sub(1) {
        bail!("end_line must be >= start_line - 1");
    }
    if end_line > lines.len() && end_line != start_line.saturating_sub(1) {
        bail!(
            "end_line {end_line} out of range (file has {} lines)",
            lines.len()
        );
    }
    let start = start_line - 1;
    let end = end_line;
    let repl: Vec<String> = replacement.lines().map(str::to_string).collect();
    lines.splice(start..end, repl);
    Ok(join_lines(&lines, trailing))
}

pub struct ModifyFile;
impl Tool for ModifyFile {
    fn name(&self) -> &str {
        "modify_file"
    }
    fn description(&self) -> &str {
        "Modify a file: replace a line range (start_line/end_line + content/new) or a single old->new fragment"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "path": {"type": "string"},
                "start_line": {"type": "integer", "description": "First line (1-based)"},
                "end_line": {"type": "integer", "description": "Last line inclusive (1-based); start_line-1 inserts"},
                "old": {"type": "string", "description": "Fragment to replace once"},
                "content": {"type": "string", "description": "Replacement text"},
                "new": {"type": "string", "description": "Alias for content"}
            },
            "required": ["path"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::Write
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let rel = arg_str(args, "path")?;
        let abs = ensure_write_path(ctx, &rel)?;
        let start_line = args
            .get("start_line")
            .and_then(|v| v.as_u64())
            .map(|n| n as usize);
        let end_line = args
            .get("end_line")
            .and_then(|v| v.as_u64())
            .map(|n| n as usize);
        let old = arg_str_opt(args, "old");
        let written = !ctx.dry_run;
        if written {
            ctx.checkpoints.record_rels(std::slice::from_ref(&rel));
        }
        let text = if abs.is_file() {
            std::fs::read_to_string(&abs)?
        } else if start_line.is_some() || old.is_some() {
            bail!("no such file: {rel}");
        } else {
            String::new()
        };
        let new_text = if let Some(start) = start_line {
            let end = end_line.unwrap_or(start);
            let replacement = replacement_content(args)?;
            apply_line_range(&text, start, end, &replacement)?
        } else if let Some(old) = old {
            let new = replacement_content(args)?;
            if !text.contains(&old) {
                bail!(
                    "{}",
                    i18n::tr(Msg::ErrPatchFragmentNotFound, &[("path", &rel)])
                );
            }
            text.replacen(&old, &new, 1)
        } else {
            bail!("provide start_line or old");
        };
        if ctx.dry_run {
            ctx.audit.record("modify_file", &rel, "dry_run");
            return Ok(i18n::tr(
                Msg::ToolDryRunWrite,
                &[("bytes", &new_text.len().to_string()), ("rel", &rel)],
            ));
        }
        if let Some(parent) = abs.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&abs, &new_text)?;
        if crate::tools_ext::git_stage_enabled(ctx) {
            let _ = haratsan_fs::git_add(&ctx.profile.root, &rel);
        }
        ctx.audit.record("modify_file", &rel, "written");
        Ok(append_diagnostics(
            ctx,
            &rel,
            i18n::tr(
                Msg::ToolModified,
                &[("rel", &rel), ("bytes", &new_text.len().to_string())],
            ),
        ))
    }
}

pub struct ApplyPatch;
impl Tool for ApplyPatch {
    fn name(&self) -> &str {
        "apply_patch"
    }
    fn description(&self) -> &str {
        "Применить простой unified-like patch: заменить old на new в файле"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "path": {"type": "string"},
                "old": {"type": "string"},
                "new": {"type": "string"},
                "kind": {"type": "string"}
            },
            "required": ["path", "old", "new"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::Write
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        use haratsan_core::model::{Draft, TestKind};
        use haratsan_pipeline::apply::apply_draft_mode;
        let rel = arg_str(args, "path")?;
        let old = arg_str(args, "old")?;
        let new = arg_str(args, "new")?;
        let abs = resolve(ctx, &rel)?;
        let text = std::fs::read_to_string(&abs)?;
        if !text.contains(&old) {
            bail!(
                "{}",
                i18n::tr(Msg::ErrPatchFragmentNotFound, &[("path", &rel)])
            );
        }
        let content = text.replacen(&old, &new, 1);
        let kind: TestKind = arg_str_opt(args, "kind")
            .unwrap_or_else(|| "unit".into())
            .parse()
            .map_err(|e: String| anyhow::anyhow!(e))?;
        let draft = Draft {
            path: PathBuf::from(&rel),
            content,
            kind,
            symbol_name: "patch".into(),
            filter_name: String::new(),
            append: false,
        };
        let written = !ctx.dry_run;
        let out = apply_draft_mode(&ctx.profile, &draft, written, true, ctx.mode)?;
        ctx.audit.record(
            "apply_patch",
            &rel,
            if written { "written" } else { "dry_run" },
        );
        let body = format!("{out:?}");
        Ok(if written {
            append_diagnostics(ctx, &rel, body)
        } else {
            body
        })
    }
}

pub struct MoveFile;
impl Tool for MoveFile {
    fn name(&self) -> &str {
        "move_file"
    }
    fn description(&self) -> &str {
        "Move or rename a file within the project root"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "from": {"type": "string"},
                "to": {"type": "string"},
                "overwrite": {"type": "boolean"},
                "parents": {"type": "boolean", "description": "Create parent dirs for destination"}
            },
            "required": ["from", "to"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::Write
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let from_rel = arg_str(args, "from")?;
        let to_rel = arg_str(args, "to")?;
        let overwrite = args
            .get("overwrite")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let parents = args
            .get("parents")
            .and_then(|v| v.as_bool())
            .unwrap_or(true);
        let from = ensure_write_path(ctx, &from_rel)?;
        let to = ensure_write_path(ctx, &to_rel)?;
        if !from.exists() {
            bail!("no such file: {from_rel}");
        }
        if !from.is_file() {
            bail!("not a regular file: {from_rel}");
        }
        if to.exists() {
            if !to.is_file() {
                bail!("destination exists and is not a file: {to_rel}");
            }
            if !overwrite {
                bail!("destination already exists (pass overwrite=true): {to_rel}");
            }
        }
        if ctx.dry_run {
            ctx.audit
                .record("move_file", &format!("{from_rel}->{to_rel}"), "dry_run");
            return Ok(i18n::tr(
                Msg::ToolDryRunMove,
                &[("from", &from_rel), ("to", &to_rel)],
            ));
        }
        prepare_parent(&to, parents)?;
        if overwrite && to.exists() {
            std::fs::remove_file(&to)?;
        }
        std::fs::rename(&from, &to)?;
        ctx.audit
            .record("move_file", &format!("{from_rel}->{to_rel}"), "ok");
        Ok(i18n::tr(
            Msg::ToolMoved,
            &[("from", &from_rel), ("to", &to_rel)],
        ))
    }
}

pub struct DeleteFile;
impl Tool for DeleteFile {
    fn name(&self) -> &str {
        "delete_file"
    }
    fn description(&self) -> &str {
        "Delete a file (not a directory) within the project root"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "path": {"type": "string"}
            },
            "required": ["path"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::Write
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let rel = arg_str(args, "path")?;
        let abs = ensure_write_path(ctx, &rel)?;
        if !abs.exists() {
            bail!("no such file: {rel}");
        }
        if !abs.is_file() {
            bail!("not a regular file (use delete_directory for dirs): {rel}");
        }
        if ctx.dry_run {
            ctx.audit.record("delete_file", &rel, "dry_run");
            return Ok(i18n::tr(Msg::ToolDryRunDelete, &[("rel", &rel)]));
        }
        std::fs::remove_file(&abs)?;
        ctx.audit.record("delete_file", &rel, "ok");
        Ok(i18n::tr(Msg::ToolDeleted, &[("rel", &rel)]))
    }
}

pub struct CreateDirectory;
impl Tool for CreateDirectory {
    fn name(&self) -> &str {
        "create_directory"
    }
    fn description(&self) -> &str {
        "Create a directory; fails if the path already exists"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "path": {"type": "string"},
                "parents": {"type": "boolean", "description": "Create missing parents"}
            },
            "required": ["path"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::Write
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let rel = arg_str(args, "path")?;
        let parents = args
            .get("parents")
            .and_then(|v| v.as_bool())
            .unwrap_or(true);
        let abs = ensure_write_path(ctx, &rel)?;
        if abs.exists() {
            bail!("already exists: {rel}");
        }
        if ctx.dry_run {
            ctx.audit.record("create_directory", &rel, "dry_run");
            return Ok(i18n::tr(Msg::ToolDryRunMkdir, &[("rel", &rel)]));
        }
        prepare_parent(&abs, parents)?;
        std::fs::create_dir(&abs)?;
        ctx.audit.record("create_directory", &rel, "ok");
        Ok(i18n::tr(Msg::ToolCreatedDir, &[("rel", &rel)]))
    }
}

pub struct MoveDirectory;
impl Tool for MoveDirectory {
    fn name(&self) -> &str {
        "move_directory"
    }
    fn description(&self) -> &str {
        "Move a directory to a path that does not exist yet"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "from": {"type": "string"},
                "to": {"type": "string"},
                "parents": {"type": "boolean"}
            },
            "required": ["from", "to"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::Write
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let from_rel = arg_str(args, "from")?;
        let to_rel = arg_str(args, "to")?;
        let parents = args
            .get("parents")
            .and_then(|v| v.as_bool())
            .unwrap_or(true);
        let from = ensure_write_path(ctx, &from_rel)?;
        let to = ensure_write_path(ctx, &to_rel)?;
        if !from.exists() {
            bail!("no such directory: {from_rel}");
        }
        if !from.is_dir() {
            bail!("not a directory: {from_rel}");
        }
        if from.canonicalize().ok().as_ref() == Some(&ctx.profile.root.canonicalize()?) {
            bail!("cannot move the project root");
        }
        if to.exists() {
            bail!("destination already exists: {to_rel}");
        }
        if to.starts_with(&from) {
            bail!("cannot move a directory into itself");
        }
        if ctx.dry_run {
            ctx.audit.record(
                "move_directory",
                &format!("{from_rel}->{to_rel}"),
                "dry_run",
            );
            return Ok(i18n::tr(
                Msg::ToolDryRunMoveDir,
                &[("from", &from_rel), ("to", &to_rel)],
            ));
        }
        prepare_parent(&to, parents)?;
        std::fs::rename(&from, &to)?;
        ctx.audit
            .record("move_directory", &format!("{from_rel}->{to_rel}"), "ok");
        Ok(i18n::tr(
            Msg::ToolMovedDir,
            &[("from", &from_rel), ("to", &to_rel)],
        ))
    }
}

pub struct DeleteDirectory;
impl Tool for DeleteDirectory {
    fn name(&self) -> &str {
        "delete_directory"
    }
    fn description(&self) -> &str {
        "Delete an empty directory within the project root"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "path": {"type": "string"}
            },
            "required": ["path"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::Write
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let rel = arg_str(args, "path")?;
        let abs = ensure_write_path(ctx, &rel)?;
        if !abs.exists() {
            bail!("no such directory: {rel}");
        }
        if !abs.is_dir() {
            bail!("not a directory: {rel}");
        }
        if abs.canonicalize().ok().as_ref() == Some(&ctx.profile.root.canonicalize()?) {
            bail!("cannot delete the project root");
        }
        let mut entries = std::fs::read_dir(&abs)?;
        if entries.next().is_some() {
            bail!("directory is not empty: {rel}");
        }
        if ctx.dry_run {
            ctx.audit.record("delete_directory", &rel, "dry_run");
            return Ok(i18n::tr(Msg::ToolDryRunRmdir, &[("rel", &rel)]));
        }
        std::fs::remove_dir(&abs)?;
        ctx.audit.record("delete_directory", &rel, "ok");
        Ok(i18n::tr(Msg::ToolDeletedDir, &[("rel", &rel)]))
    }
}
