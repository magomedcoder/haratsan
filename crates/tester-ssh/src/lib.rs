use anyhow::{Context, Result, bail};
use serde_json::{Value, json};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use tester_askpass;
use tester_core::config::SshConfig;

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

pub fn ssh_allowed(
    ssh: &SshConfig,
    tool: &str,
    preview: &str,
    permit: &dyn Fn(&str, &str) -> bool,
) -> Result<()> {
    let mode = ssh.mode.to_ascii_lowercase();
    match mode.as_str() {
        "off" | "disabled" | "0" | "false" => {
            bail!(
                "refused: SSH is disabled (set ssh.mode to ask or allow in ~/.tester/tester.toml)"
            )
        }
        "allow" | "on" | "true" | "yes" => Ok(()),
        _ => {
            if !permit(tool, preview) {
                bail!("ssh denied by permissions");
            }
            Ok(())
        }
    }
}

fn sessions_path(workspace_root: &Path) -> PathBuf {
    workspace_root
        .join(".tester")
        .join("ssh")
        .join("sessions.json")
}

fn record_session(workspace_root: &Path, target: &str) -> Result<()> {
    let path = sessions_path(workspace_root);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut list: Vec<Value> = fs::read_to_string(&path)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    list.push(json!({
        "host": target,
        "logged_at": format!("{:?}", std::time::SystemTime::now())
    }));
    fs::write(&path, serde_json::to_vec_pretty(&list)?)?;
    Ok(())
}

fn remove_session(workspace_root: &Path, host: &str) -> Result<(usize, usize)> {
    let path = sessions_path(workspace_root);
    if !path.is_file() {
        return Ok((0, 0));
    }
    let mut list: Vec<Value> = serde_json::from_slice(&fs::read(&path)?)?;
    let before = list.len();
    list.retain(|v| v.get("host").and_then(|h| h.as_str()) != Some(host));
    fs::write(&path, serde_json::to_vec_pretty(&list)?)?;
    Ok((before, list.len()))
}

fn apply_ssh_env(cmd: &mut Command, ssh: &SshConfig) {
    tester_askpass::apply(cmd);
    if let Some(askpass) = &ssh.askpass {
        cmd.env("SSH_ASKPASS", askpass);
        cmd.env("SSH_ASKPASS_REQUIRE", "force");
        cmd.env(
            "DISPLAY",
            ssh.display.clone().unwrap_or_else(|| ":0".into()),
        );
    }
}

fn ssh_base_args(ssh: &SshConfig) -> Vec<String> {
    let mut args = Vec::new();
    if let Some(kh) = &ssh.known_hosts {
        if !kh.is_empty() {
            args.push("-o".into());
            args.push(format!("UserKnownHostsFile={kh}"));
        }
    }
    let mode = ssh.mode.to_ascii_lowercase();
    if matches!(mode.as_str(), "allow" | "on" | "true" | "yes") {
        args.push("-o".into());
        args.push("StrictHostKeyChecking=accept-new".into());
    }
    args
}

fn run_ssh(
    ssh: &SshConfig,
    workspace_root: &Path,
    dry_run: bool,
    target: &str,
    remote_cmd: Option<&str>,
    permit: &dyn Fn(&str, &str) -> bool,
) -> Result<String> {
    let preview = format!("ssh {target} {:?}", remote_cmd.unwrap_or(""));
    ssh_allowed(ssh, "ssh", &preview, permit)?;
    if dry_run {
        return Ok(format!("dry-run: ssh {target}"));
    }
    let mut cmd = Command::new("ssh");
    for a in ssh_base_args(ssh) {
        cmd.arg(a);
    }
    cmd.arg(target);
    if let Some(c) = remote_cmd {
        cmd.arg(c);
    }
    cmd.current_dir(workspace_root);
    apply_ssh_env(&mut cmd, ssh);
    let out = cmd.output().context("ssh failed to start")?;
    Ok(format!(
        "ssh {target}\nstatus: {}\n{}\n{}",
        out.status,
        truncate_chars(&String::from_utf8_lossy(&out.stdout), 8_000),
        truncate_chars(&String::from_utf8_lossy(&out.stderr), 2_000)
    ))
}

pub struct SshCommandRequest<'a> {
    pub ssh: &'a SshConfig,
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
        req.ssh,
        req.workspace_root,
        req.dry_run,
        &target,
        Some(req.command),
        req.permit,
    )
}

pub struct SshLoginRequest<'a> {
    pub ssh: &'a SshConfig,
    pub workspace_root: &'a Path,
    pub dry_run: bool,
    pub host: &'a str,
    pub user: Option<&'a str>,
    pub permit: &'a dyn Fn(&str, &str) -> bool,
}

pub fn ssh_login(req: &SshLoginRequest<'_>) -> Result<String> {
    let target = ssh_target(req.host, req.user);
    let out = run_ssh(
        req.ssh,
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
        return Ok(format!(
            "no sessions file; nothing to remove for {}",
            req.host
        ));
    }
    Ok(format!(
        "removed {} ({} -> {} entries)",
        req.host, before, after
    ))
}

pub struct SshCopyRequest<'a> {
    pub ssh: &'a SshConfig,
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
    ssh_allowed(req.ssh, "ssh_copy", &preview, req.permit)?;
    if req.dry_run {
        return Ok(format!("dry-run: {preview}"));
    }
    let mut cmd = Command::new("scp");
    for a in ssh_base_args(req.ssh) {
        cmd.arg(a);
    }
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
    apply_ssh_env(&mut cmd, req.ssh);
    let out = cmd.output()?;
    Ok(format!(
        "scp {}\nstatus: {}\n{}",
        req.direction,
        out.status,
        truncate_chars(&String::from_utf8_lossy(&out.stderr), 4_000)
    ))
}

pub struct SftpTransferRequest<'a> {
    pub ssh: &'a SshConfig,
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
    ssh_allowed(req.ssh, tool, &preview, req.permit)?;
    if req.dry_run {
        return Ok(format!("dry-run: {preview}"));
    }
    let batch = if req.upload {
        format!("put {} {}\n", req.local_path, req.remote_path)
    } else {
        format!("get {} {}\n", req.remote_path, req.local_path)
    };
    let mut cmd = Command::new("sftp");
    for a in ssh_base_args(req.ssh) {
        cmd.arg(a);
    }
    cmd.arg("-b").arg("-").arg(&target);
    cmd.current_dir(req.workspace_root);
    apply_ssh_env(&mut cmd, req.ssh);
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
