use anyhow::{Context, Result, bail};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

fn truncate_chars(s: &str, max: usize) -> String {
    if s.len() <= max {
        return s.to_string();
    }
    let mut end = max;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}...", &s[..end])
}

pub fn ssh_allowed(tool: &str, preview: &str, permit: &dyn Fn(&str, &str) -> bool) -> Result<()> {
    if !permit(tool, preview) {
        bail!("ssh denied by permissions");
    }
    Ok(())
}

fn record_session(workspace_root: &Path, target: &str) -> Result<()> {
    haratsan_core::db::ssh_upsert(workspace_root, target)
}

fn remove_session(workspace_root: &Path, host: &str) -> Result<(usize, usize)> {
    let before = haratsan_core::db::ssh_list(workspace_root)?.len();
    let removed = haratsan_core::db::ssh_delete(workspace_root, host)?;
    Ok((before, before.saturating_sub(removed)))
}

fn apply_ssh_env(cmd: &mut Command) {
    haratsan_askpass::apply(cmd);
}

fn run_ssh(
    workspace_root: &Path,
    dry_run: bool,
    target: &str,
    remote_cmd: Option<&str>,
    permit: &dyn Fn(&str, &str) -> bool,
) -> Result<String> {
    let preview = format!("ssh {target} {:?}", remote_cmd.unwrap_or(""));
    ssh_allowed("ssh", &preview, permit)?;
    if dry_run {
        return Ok(format!("dry-run: ssh {target}"));
    }
    let mut cmd = Command::new("ssh");
    cmd.arg(target);
    if let Some(c) = remote_cmd {
        cmd.arg(c);
    }
    cmd.current_dir(workspace_root);
    apply_ssh_env(&mut cmd);
    let out = cmd.output().context("ssh failed to start")?;
    Ok(format!(
        "ssh {target}\nstatus: {}\n{}\n{}",
        out.status,
        truncate_chars(&String::from_utf8_lossy(&out.stdout), 8_000),
        truncate_chars(&String::from_utf8_lossy(&out.stderr), 2_000)
    ))
}

pub struct SshCommandRequest<'a> {
    pub workspace_root: &'a Path,
    pub dry_run: bool,
    pub host: &'a str,
    pub user: Option<&'a str>,
    pub command: &'a str,
    pub permit: &'a dyn Fn(&str, &str) -> bool,
}

pub fn use_ssh_command(req: &SshCommandRequest<'_>) -> Result<String> {
    let target = ssh_target(req.host, req.user);
    run_ssh(
        req.workspace_root,
        req.dry_run,
        &target,
        Some(req.command),
        req.permit,
    )
}

pub struct SshLoginRequest<'a> {
    pub workspace_root: &'a Path,
    pub dry_run: bool,
    pub host: &'a str,
    pub user: Option<&'a str>,
    pub permit: &'a dyn Fn(&str, &str) -> bool,
}

pub fn ssh_login(req: &SshLoginRequest<'_>) -> Result<String> {
    let target = ssh_target(req.host, req.user);
    let out = run_ssh(
        req.workspace_root,
        req.dry_run,
        &target,
        Some("echo ok"),
        req.permit,
    )?;
    record_session(req.workspace_root, &target)?;
    Ok(format!("logged session for {target}\n{out}"))
}

pub struct SshLogoutRequest<'a> {
    pub workspace_root: &'a Path,
    pub host: &'a str,
}

pub fn ssh_logout(req: &SshLogoutRequest<'_>) -> Result<String> {
    let (before, after) = remove_session(req.workspace_root, req.host)?;
    if before == 0 && after == 0 {
        return Ok(format!("nothing to remove for {}", req.host));
    }
    Ok(format!(
        "removed {} ({} -> {} entries)",
        req.host, before, after
    ))
}

pub struct SshCopyRequest<'a> {
    pub workspace_root: &'a Path,
    pub dry_run: bool,
    pub host: &'a str,
    pub user: Option<&'a str>,
    pub local_path: &'a str,
    pub remote_path: &'a str,
    pub direction: &'a str,
    pub permit: &'a dyn Fn(&str, &str) -> bool,
}

pub fn ssh_copy(req: &SshCopyRequest<'_>) -> Result<String> {
    let target = ssh_target(req.host, req.user);
    let preview = format!(
        "scp {} {} {target}:{}",
        req.direction, req.local_path, req.remote_path
    );
    ssh_allowed("ssh_copy", &preview, req.permit)?;
    if req.dry_run {
        return Ok(format!("dry-run: {preview}"));
    }
    let mut cmd = Command::new("scp");
    match req.direction {
        "download" => {
            cmd.arg(format!("{target}:{}", req.remote_path));
            cmd.arg(req.local_path);
        }
        _ => {
            cmd.arg(req.local_path);
            cmd.arg(format!("{target}:{}", req.remote_path));
        }
    }
    cmd.current_dir(req.workspace_root);
    apply_ssh_env(&mut cmd);
    let out = cmd.output()?;
    Ok(format!(
        "scp {}\nstatus: {}\n{}",
        req.direction,
        out.status,
        truncate_chars(&String::from_utf8_lossy(&out.stderr), 4_000)
    ))
}

pub struct SftpTransferRequest<'a> {
    pub workspace_root: &'a Path,
    pub dry_run: bool,
    pub host: &'a str,
    pub user: Option<&'a str>,
    pub local_path: &'a str,
    pub remote_path: &'a str,
    pub upload: bool,
    pub permit: &'a dyn Fn(&str, &str) -> bool,
}

pub fn sftp_transfer(req: &SftpTransferRequest<'_>) -> Result<String> {
    let target = ssh_target(req.host, req.user);
    let verb = if req.upload { "put" } else { "get" };
    let tool = if req.upload {
        "sftp_upload"
    } else {
        "sftp_download"
    };
    let preview = format!(
        "sftp {verb} {} {target}:{}",
        req.local_path, req.remote_path
    );
    ssh_allowed(tool, &preview, req.permit)?;
    if req.dry_run {
        return Ok(format!("dry-run: {preview}"));
    }
    let batch = if req.upload {
        format!("put {} {}\n", req.local_path, req.remote_path)
    } else {
        format!("get {} {}\n", req.remote_path, req.local_path)
    };
    let mut cmd = Command::new("sftp");
    cmd.arg("-b").arg("-").arg(&target);
    cmd.current_dir(req.workspace_root);
    apply_ssh_env(&mut cmd);
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(batch.as_bytes())?;
    }
    let out = child.wait_with_output()?;
    Ok(format!(
        "sftp {}\nstatus: {}\n{}",
        verb,
        out.status,
        truncate_chars(&String::from_utf8_lossy(&out.stderr), 4_000)
    ))
}

fn ssh_target(host: &str, user: Option<&str>) -> String {
    if let Some(u) = user {
        format!("{u}@{host}")
    } else {
        host.to_string()
    }
}
