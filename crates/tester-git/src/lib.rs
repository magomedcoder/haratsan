use anyhow::{Result, bail};
use std::path::{Path, PathBuf};
use std::process::Command;
use tester_askpass::apply;

pub fn git(root: &Path, args: &[&str]) -> Result<String> {
    let mut cmd = Command::new("git");
    cmd.args(args).current_dir(root);
    apply(&mut cmd);
    let out = cmd.output()?;
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    if !out.status.success() {
        bail!("git {} failed: {stderr}", args.join(" "));
    }
    Ok(stdout)
}

pub fn git_ok(root: &Path, args: &[&str]) -> bool {
    let mut cmd = Command::new("git");
    cmd.args(args).current_dir(root);
    apply(&mut cmd);
    cmd.output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

pub fn in_git_repo(root: &Path) -> bool {
    git_ok(root, &["rev-parse", "--git-dir"])
}

pub fn git_dir(root: &Path) -> Result<PathBuf> {
    if !in_git_repo(root) {
        bail!("not inside a Git repository");
    }
    let out = git(root, &["rev-parse", "--git-dir"])?
        .trim()
        .to_string();
    let p = Path::new(&out);
    Ok(if p.is_absolute() {
        p.to_path_buf()
    } else {
        root.join(p)
    })
}

pub fn find_base_ref(root: &Path) -> Result<String> {
    for branch in ["origin/main", "origin/master", "main", "master"] {
        if git_ok(root, &["rev-parse", "--verify", branch]) {
            return Ok(branch.to_string());
        }
    }
    bail!("could not find base branch (tried origin/main, origin/master, main, master)");
}

pub fn current_branch(root: &Path) -> Result<String> {
    let out = git(root, &["rev-parse", "--abbrev-ref", "HEAD"])?;
    Ok(out.trim().to_string())
}

pub fn protected_branch(name: &str) -> bool {
    matches!(name, "main" | "master")
}

pub fn status_porcelain(root: &Path) -> Result<String> {
    if !in_git_repo(root) {
        bail!("status is only available inside a Git repository");
    }
    git(root, &["status", "--porcelain"])
}

pub fn status(root: &Path) -> Result<String> {
    let out = git(root, &["status", "--branch", "--short"])?;
    Ok(if out.trim().is_empty() {
        "Nothing to commit, working tree clean.".into()
    } else {
        out
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbortOp {
    Rebase,
    Merge,
    CherryPick,
    Revert,
}

impl AbortOp {
    fn git_verb(self) -> &'static str {
        match self {
            AbortOp::Rebase => "rebase",
            AbortOp::Merge => "merge",
            AbortOp::CherryPick => "cherry-pick",
            AbortOp::Revert => "revert",
        }
    }

    fn title(self) -> &'static str {
        match self {
            AbortOp::Rebase => "Rebase",
            AbortOp::Merge => "Merge",
            AbortOp::CherryPick => "Cherry-pick",
            AbortOp::Revert => "Revert",
        }
    }
}

pub fn parse_abort_op(op: &str) -> Option<AbortOp> {
    match op.trim().to_ascii_lowercase().as_str() {
        "rebase" => Some(AbortOp::Rebase),
        "merge" => Some(AbortOp::Merge),
        "cherry-pick" | "cherry_pick" | "cherrypick" => Some(AbortOp::CherryPick),
        "revert" => Some(AbortOp::Revert),
        _ => None,
    }
}

pub fn operation_in_progress(git_dir: &Path, op: AbortOp) -> bool {
    match op {
        AbortOp::Rebase => {
            git_dir.join("rebase-merge").is_dir() || git_dir.join("rebase-apply").is_dir()
        }
        AbortOp::Merge => git_dir.join("MERGE_HEAD").is_file(),
        AbortOp::CherryPick => git_dir.join("CHERRY_PICK_HEAD").is_file(),
        AbortOp::Revert => git_dir.join("REVERT_HEAD").is_file(),
    }
}

pub fn abort(root: &Path, op: &str) -> Result<String> {
    let operation = parse_abort_op(op)
        .ok_or_else(|| anyhow::anyhow!("unknown abort operation: {op} (use rebase|merge|cherry-pick|revert)"))?;
    let git_dir = git_dir(root)?;
    if !operation_in_progress(&git_dir, operation) {
        bail!("No {} is in progress", operation.git_verb());
    }
    git(root, &[operation.git_verb(), "--abort"])?;
    let branch = current_branch(root).unwrap_or_else(|_| "HEAD".into());
    let head = git(root, &["log", "-1", "--format=%h %s"]).unwrap_or_default();
    let head = head.trim();
    Ok(format!(
        "{} aborted: branch '{branch}' is back at {head}",
        operation.title()
    ))
}

pub fn log(root: &Path, n: u64) -> Result<String> {
    git(root, &["log", "--oneline", &format!("-{n}")])
}

pub fn show(root: &Path, git_ref: &str) -> Result<String> {
    git(root, &["show", "--stat", git_ref])
}

pub fn add(root: &Path, paths: &[&str]) -> Result<String> {
    let mut argv: Vec<&str> = vec!["add", "--"];
    argv.extend(paths);
    git(root, &argv)
}

pub fn commit(root: &Path, message: &str, amend: bool) -> Result<String> {
    if amend {
        git(root, &["commit", "--amend", "-m", message])
    } else {
        git(root, &["commit", "-m", message])
    }
}

pub fn push(
    root: &Path,
    remote: &str,
    branch: Option<&str>,
    force_with_lease: bool,
) -> Result<String> {
    let mut argv: Vec<String> = vec!["push".into(), remote.into()];
    if let Some(b) = branch {
        argv.push(b.to_string());
    }
    if force_with_lease {
        argv.push("--force-with-lease".into());
    }
    let refs: Vec<&str> = argv.iter().map(String::as_str).collect();
    git(root, &refs)
}

pub fn pull(root: &Path, remote: &str, rebase: bool) -> Result<String> {
    if rebase {
        git(root, &["pull", "--rebase", remote])
    } else {
        git(root, &["pull", remote])
    }
}

pub fn fetch(root: &Path, remote: &str) -> Result<String> {
    git(root, &["fetch", remote])
}

pub fn stash(root: &Path, action: &str, message: Option<&str>) -> Result<String> {
    match action {
        "list" => git(root, &["stash", "list"]),
        "pop" => git(root, &["stash", "pop"]),
        "push" => {
            let msg = message.unwrap_or("tester stash");
            git(root, &["stash", "push", "-m", msg])
        }
        other => bail!("unknown stash action: {other}"),
    }
}

pub fn checkout(root: &Path, branch: &str, create: bool) -> Result<String> {
    if create {
        git(root, &["checkout", "-b", branch])
    } else {
        git(root, &["checkout", branch])
    }
}

pub fn merge(root: &Path, branch: &str, merge_commit: bool) -> Result<String> {
    let mode = if merge_commit { "--ff" } else { "--ff-only" };
    git(root, &["merge", mode, branch])
}

pub fn rebase(root: &Path, target: &str) -> Result<String> {
    git(root, &["rebase", target])
}

pub fn squash(root: &Path, message: &str) -> Result<String> {
    let branch = current_branch(root)?;
    if protected_branch(&branch) {
        bail!("squash is not allowed on the '{branch}' branch");
    }
    let base_ref = find_base_ref(root)?;
    let merge_base = git(root, &["merge-base", "HEAD", &base_ref])?
        .trim()
        .to_string();
    if merge_base.is_empty() {
        bail!("could not find merge base with {base_ref}");
    }
    let count_s = git(
        root,
        &[
            "rev-list",
            "--count",
            &format!("{merge_base}..HEAD"),
        ],
    )?
    .trim()
    .to_string();
    let count: usize = count_s.parse().unwrap_or(0);
    if count == 0 {
        bail!("no commits to squash on current branch");
    }
    if count == 1 {
        bail!("nothing to squash: branch has only one commit");
    }
    git(root, &["reset", "--soft", &merge_base])?;
    let out = git(root, &["commit", "-m", message])?;
    Ok(if out.trim().is_empty() {
        format!("squashed {count} commits on '{branch}'")
    } else {
        out
    })
}

pub fn cherry_pick(root: &Path, commit: &str) -> Result<String> {
    git(root, &["cherry-pick", commit])
}

pub fn revert(root: &Path, commit: &str) -> Result<String> {
    git(root, &["revert", "--no-edit", commit])
}

pub fn restore(root: &Path, path: &str, staged: bool) -> Result<String> {
    if staged {
        git(root, &["restore", "--staged", path])
    } else {
        git(root, &["restore", path])
    }
}

pub fn init(root: &Path) -> Result<String> {
    git(root, &["init"])
}

pub fn bisect(root: &Path, action: &str, rev: Option<&str>, cmd: Option<&str>) -> Result<String> {
    match action {
        "start" => {
            let mut argv = vec!["bisect", "start"];
            if let Some(r) = rev {
                argv.extend(r.split_whitespace());
            }
            git(root, &argv)
        }
        "good" => {
            let r = rev.unwrap_or("HEAD");
            git(root, &["bisect", "good", r])
        }
        "bad" => {
            let r = rev.unwrap_or("HEAD");
            git(root, &["bisect", "bad", r])
        }
        "reset" => git(root, &["bisect", "reset"]),
        "run" => {
            let command = cmd.ok_or_else(|| anyhow::anyhow!("bisect run requires cmd"))?;
            git(root, &["bisect", "run", command])
        }
        other => bail!("unknown bisect action: {other} (start|good|bad|reset|run)"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn protected_branch_main_master() {
        assert!(protected_branch("main"));
        assert!(protected_branch("master"));
        assert!(!protected_branch("feature/x"));
    }

    #[test]
    fn parse_abort_op_aliases() {
        assert_eq!(parse_abort_op("rebase"), Some(AbortOp::Rebase));
        assert_eq!(parse_abort_op("cherry_pick"), Some(AbortOp::CherryPick));
        assert_eq!(parse_abort_op("CHERRY-PICK"), Some(AbortOp::CherryPick));
        assert!(parse_abort_op("fetch").is_none());
    }

    #[test]
    fn operation_in_progress_detects_merge_head() {
        let dir = tempdir().unwrap();
        let git_dir = dir.path().join(".git");
        fs::create_dir(&git_dir).unwrap();
        assert!(!operation_in_progress(&git_dir, AbortOp::Merge));
        fs::write(git_dir.join("MERGE_HEAD"), "abc\n").unwrap();
        assert!(operation_in_progress(&git_dir, AbortOp::Merge));
    }

    #[test]
    fn abort_errors_when_idle() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("marker.txt"), "").unwrap();
        let err = abort(dir.path(), "merge").unwrap_err();
        assert!(
            err.to_string().contains("Git repository") || err.to_string().contains("in progress"),
            "{err}"
        );
    }
}
