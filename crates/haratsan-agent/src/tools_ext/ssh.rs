use crate::AgentContext;
use crate::tools::{Tool, ToolKind, arg_str, arg_str_opt};
use anyhow::Result;
use serde_json::{Value, json};

fn ssh_permit(ctx: &AgentContext) -> impl Fn(&str, &str) -> bool + '_ {
    |tool, preview| ctx.permissions.allow(ToolKind::Shell, tool, preview)
}

pub struct UseSsh;
impl Tool for UseSsh {
    fn name(&self) -> &str {
        "use_ssh"
    }
    fn description(&self) -> &str {
        "Run a remote command via ssh (host from config or args); uses SSH_ASKPASS if set"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "host": {"type": "string"},
                "command": {"type": "string"},
                "user": {"type": "string"}
            },
            "required": ["host", "command"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::Shell
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let host = arg_str(args, "host")?;
        let command = arg_str(args, "command")?;
        let user = arg_str_opt(args, "user");
        let permit = ssh_permit(ctx);
        let summary = haratsan_ssh::use_ssh_command(&haratsan_ssh::SshCommandRequest {
            ssh: &ctx.config.ssh,
            workspace_root: &ctx.profile.root,
            dry_run: ctx.dry_run,
            host: &host,
            user: user.as_deref(),
            command: &command,
            permit: &permit,
        })?;
        ctx.audit.record("use_ssh", &host, "ok");
        Ok(summary)
    }
}

pub struct SshLogin;
impl Tool for SshLogin {
    fn name(&self) -> &str {
        "ssh_login"
    }
    fn description(&self) -> &str {
        "Verify SSH connectivity and record host in .haratsan/ssh/sessions.json"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "host": {"type": "string"},
                "user": {"type": "string"}
            },
            "required": ["host"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::Shell
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let host = arg_str(args, "host")?;
        let user = arg_str_opt(args, "user");
        let permit = ssh_permit(ctx);
        let out = haratsan_ssh::ssh_login(&haratsan_ssh::SshLoginRequest {
            ssh: &ctx.config.ssh,
            workspace_root: &ctx.profile.root,
            dry_run: ctx.dry_run,
            host: &host,
            user: user.as_deref(),
            permit: &permit,
        })?;
        ctx.audit.record("ssh_login", &host, "ok");
        Ok(out)
    }
}

pub struct SshLogout;
impl Tool for SshLogout {
    fn name(&self) -> &str {
        "ssh_logout"
    }
    fn description(&self) -> &str {
        "Remove a host from .haratsan/ssh/sessions.json"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "host": {"type": "string"}
            },
            "required": ["host"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::Write
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let host = arg_str(args, "host")?;
        let out = haratsan_ssh::ssh_logout(&haratsan_ssh::SshLogoutRequest {
            workspace_root: &ctx.profile.root,
            host: &host,
        })?;
        ctx.audit.record("ssh_logout", &host, "ok");
        Ok(out)
    }
}

pub struct SshCopy;
impl Tool for SshCopy {
    fn name(&self) -> &str {
        "ssh_copy"
    }
    fn description(&self) -> &str {
        "Copy files via scp (direction: upload=local->remote or download=remote->local)"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "host": {"type": "string"},
                "local_path": {"type": "string"},
                "remote_path": {"type": "string"},
                "direction": {"type": "string", "enum": ["upload", "download"]},
                "user": {"type": "string"}
            },
            "required": ["host", "local_path", "remote_path"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::Shell
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let host = arg_str(args, "host")?;
        let local = arg_str(args, "local_path")?;
        let remote = arg_str(args, "remote_path")?;
        let direction = arg_str_opt(args, "direction").unwrap_or_else(|| "upload".into());
        let user = arg_str_opt(args, "user");
        let permit = ssh_permit(ctx);
        let out = haratsan_ssh::ssh_copy(&haratsan_ssh::SshCopyRequest {
            ssh: &ctx.config.ssh,
            workspace_root: &ctx.profile.root,
            dry_run: ctx.dry_run,
            host: &host,
            user: user.as_deref(),
            local_path: &local,
            remote_path: &remote,
            direction: &direction,
            permit: &permit,
        })?;
        ctx.audit.record("ssh_copy", &host, "ok");
        Ok(out)
    }
}

pub struct SftpUpload;
impl Tool for SftpUpload {
    fn name(&self) -> &str {
        "sftp_upload"
    }
    fn description(&self) -> &str {
        "Upload a local file via sftp batch put"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "host": {"type": "string"},
                "local_path": {"type": "string"},
                "remote_path": {"type": "string"},
                "user": {"type": "string"}
            },
            "required": ["host", "local_path", "remote_path"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::Shell
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        sftp_tool(ctx, args, true)
    }
}

pub struct SftpDownload;
impl Tool for SftpDownload {
    fn name(&self) -> &str {
        "sftp_download"
    }
    fn description(&self) -> &str {
        "Download a remote file via sftp batch get"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "host": {"type": "string"},
                "local_path": {"type": "string"},
                "remote_path": {"type": "string"},
                "user": {"type": "string"}
            },
            "required": ["host", "local_path", "remote_path"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::Shell
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        sftp_tool(ctx, args, false)
    }
}

fn sftp_tool(ctx: &AgentContext, args: &Value, upload: bool) -> Result<String> {
    let host = arg_str(args, "host")?;
    let local = arg_str(args, "local_path")?;
    let remote = arg_str(args, "remote_path")?;
    let user = arg_str_opt(args, "user");
    let permit = ssh_permit(ctx);
    let out = haratsan_ssh::sftp_transfer(&haratsan_ssh::SftpTransferRequest {
        ssh: &ctx.config.ssh,
        workspace_root: &ctx.profile.root,
        dry_run: ctx.dry_run,
        host: &host,
        user: user.as_deref(),
        local_path: &local,
        remote_path: &remote,
        upload,
        permit: &permit,
    })?;
    let tool = if upload {
        "sftp_upload"
    } else {
        "sftp_download"
    };
    ctx.audit.record(tool, &host, "ok");
    Ok(out)
}
