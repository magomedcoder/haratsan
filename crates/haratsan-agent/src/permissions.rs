use crate::tools::ToolKind;
use haratsan_core::config::{Config, PermissionsConfig};
use haratsan_core::i18n::{self, Msg};
use std::collections::HashSet;
use std::io::{self, Write};
use std::sync::{Arc, Mutex};

pub type ConfirmFn = Arc<dyn Fn(&str, &str) -> bool + Send + Sync>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PermissionMode {
    AutoYes,
    Prompt,
    DryRun,
    DenyWrites,
}

impl PermissionMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::AutoYes => "auto",
            Self::Prompt => "prompt",
            Self::DryRun => "dry-run",
            Self::DenyWrites => "readonly",
        }
    }
}

impl std::str::FromStr for PermissionMode {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "auto" | "yes" | "yolo" | "allow" => Ok(Self::AutoYes),
            "prompt" | "ask" | "confirm" => Ok(Self::Prompt),
            "dry-run" | "dry_run" | "dryrun" => Ok(Self::DryRun),
            "readonly" | "read-only" | "deny" | "safe" => Ok(Self::DenyWrites),
            other => Err(i18n::tr(Msg::PermUnknownMode, &[("mode", other)])),
        }
    }
}

#[derive(Clone)]
pub struct PermissionPolicy {
    pub mode: PermissionMode,
    confirm_fn: Option<ConfirmFn>,
    allowlist: Vec<String>,
    denylist: Vec<String>,
    session_allows: Arc<Mutex<HashSet<String>>>,
}

impl std::fmt::Debug for PermissionPolicy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PermissionPolicy")
            .field("mode", &self.mode)
            .field("allowlist", &self.allowlist)
            .field("denylist", &self.denylist)
            .field("session_allows", &self.session_allows)
            .field("confirm_fn", &self.confirm_fn.as_ref().map(|_| "Some(..)"))
            .finish()
    }
}

impl PermissionPolicy {
    pub fn from_flags(yes: bool, dry_run: bool) -> Self {
        Self::from_permissions_and_flags(&PermissionsConfig::default(), yes, dry_run, false)
    }

    pub fn for_tui(yes: bool, dry_run: bool) -> Self {
        Self::from_permissions_and_flags(&PermissionsConfig::default(), yes, dry_run, true)
    }

    pub fn from_config(config: &Config, yes: bool, dry_run: bool, tui_safe: bool) -> Self {
        Self::from_permissions_and_flags(&config.permissions, yes, dry_run, tui_safe)
    }

    fn from_permissions_and_flags(
        perms: &PermissionsConfig,
        yes: bool,
        dry_run: bool,
        tui_safe: bool,
    ) -> Self {
        let mode = if dry_run {
            PermissionMode::DryRun
        } else if yes {
            PermissionMode::AutoYes
        } else if tui_safe {
            PermissionMode::DenyWrites
        } else {
            PermissionMode::Prompt
        };
        Self {
            mode,
            confirm_fn: None,
            allowlist: perms.tool_allowlist.clone(),
            denylist: perms.tool_denylist.clone(),
            session_allows: Arc::new(Mutex::new(HashSet::new())),
        }
    }

    pub fn with_confirm(mut self, confirm: ConfirmFn) -> Self {
        self.mode = PermissionMode::Prompt;
        self.confirm_fn = Some(confirm);
        self
    }

    pub fn set_mode(&mut self, mode: PermissionMode) {
        self.mode = mode;
    }

    pub fn set_allowlist(&mut self, tools: Vec<String>) {
        self.allowlist = tools;
    }

    pub fn clear_session_allows(&mut self) {
        if let Ok(mut g) = self.session_allows.lock() {
            g.clear();
        }
    }

    pub fn revoke(&mut self, tool: &str) -> bool {
        self.session_allows
            .lock()
            .ok()
            .is_some_and(|mut g| g.remove(tool))
    }

    pub fn allowlist(&self) -> &[String] {
        &self.allowlist
    }

    pub fn denylist(&self) -> &[String] {
        &self.denylist
    }

    pub fn session_allows(&self) -> Vec<String> {
        let mut v: Vec<_> = self
            .session_allows
            .lock()
            .map(|g| g.iter().cloned().collect())
            .unwrap_or_default();
        v.sort();
        v
    }

    pub fn allow(&self, kind: ToolKind, tool: &str, preview: &str) -> bool {
        if self.denylist.iter().any(|t| t == tool) {
            return false;
        }
        if !self.allowlist.is_empty()
            && kind != ToolKind::ReadOnly
            && !self.allowlist.iter().any(|t| t == tool)
            && !self
                .session_allows
                .lock()
                .ok()
                .is_some_and(|g| g.contains(tool))
        {
            return false;
        }
        let ok = match (self.mode, kind) {
            (_, ToolKind::ReadOnly) => true,
            (PermissionMode::AutoYes, _) => true,
            (PermissionMode::DryRun, _) => true,
            (PermissionMode::DenyWrites, ToolKind::Write | ToolKind::Shell) => {
                if let Some(f) = &self.confirm_fn {
                    f(tool, preview)
                } else {
                    false
                }
            }
            (PermissionMode::Prompt, ToolKind::Write | ToolKind::Shell) => {
                if let Some(f) = &self.confirm_fn {
                    f(tool, preview)
                } else {
                    confirm(tool, preview)
                }
            }
        };
        if ok && (kind == ToolKind::Write || kind == ToolKind::Shell) {
            if let Ok(mut g) = self.session_allows.lock() {
                g.insert(tool.to_string());
            }
        }
        ok
    }
}

pub fn handle_permissions(cmd_rest: &str, policy: &mut PermissionPolicy) -> String {
    let rest = cmd_rest.trim();
    if rest.is_empty() || rest == "show" {
        return format_permissions_show(policy);
    }
    let mut parts = rest.split_whitespace();
    let sub = parts.next().unwrap_or("show");
    match sub {
        "show" => format_permissions_show(policy),
        "mode" => {
            let raw = parts.next().unwrap_or("");
            if raw.is_empty() {
                return i18n::tr(Msg::PermShowMode, &[("mode", policy.mode.as_str())]);
            }
            match raw.parse::<PermissionMode>() {
                Ok(m) => {
                    policy.set_mode(m);
                    i18n::tr(Msg::PermModeSet, &[("mode", m.as_str())])
                }
                Err(e) => e,
            }
        }
        "revoke" => {
            let tool = parts.next().unwrap_or("");
            if tool.is_empty() {
                return i18n::t(Msg::PermUsageRevoke).to_string();
            }
            if policy.revoke(tool) {
                i18n::tr(Msg::PermRevoked, &[("tool", tool)])
            } else {
                i18n::tr(Msg::PermNoSessionAllow, &[("tool", tool)])
            }
        }
        "clear" => {
            policy.clear_session_allows();
            i18n::t(Msg::PermSessionCleared).to_string()
        }
        "allowlist" => {
            let arg = parts.collect::<Vec<_>>().join(" ");
            if arg.is_empty() {
                let list = policy.allowlist();
                if list.is_empty() {
                    return i18n::t(Msg::PermAllowlistEmpty).to_string();
                }
                return i18n::tr(Msg::PermAllowlistList, &[("list", &list.join("\n"))]);
            }
            let tools: Vec<String> = arg.split(',').map(|s| s.trim().to_string()).collect();
            policy.set_allowlist(tools.clone());
            i18n::tr(Msg::PermAllowlistSet, &[("n", &tools.len().to_string())])
        }
        other => {
            if let Ok(m) = other.parse::<PermissionMode>() {
                policy.set_mode(m);
                i18n::tr(Msg::PermModeSet, &[("mode", m.as_str())])
            } else {
                i18n::t(Msg::PermUsageFull).to_string()
            }
        }
    }
}

fn format_permissions_show(policy: &PermissionPolicy) -> String {
    let mut lines = vec![i18n::tr(
        Msg::PermShowMode,
        &[("mode", policy.mode.as_str())],
    )];
    if !policy.denylist().is_empty() {
        lines.push(i18n::tr(
            Msg::PermDenylistLine,
            &[("list", &policy.denylist().join(", "))],
        ));
    }
    if !policy.allowlist().is_empty() {
        lines.push(i18n::tr(
            Msg::PermAllowlistLine,
            &[("list", &policy.allowlist().join(", "))],
        ));
    }
    let session = policy.session_allows();
    if !session.is_empty() {
        lines.push(i18n::tr(
            Msg::PermSessionAllowsLine,
            &[("list", &session.join(", "))],
        ));
    }
    lines.join("\n")
}

fn confirm(tool: &str, preview: &str) -> bool {
    if haratsan_core::tty::is_active()
        || crossterm::terminal::is_raw_mode_enabled().unwrap_or(false)
    {
        return false;
    }
    let preview: String = preview.chars().take(200).collect();
    eprint!(
        "{}",
        i18n::tr(Msg::PermPromptCli, &[("tool", tool), ("preview", &preview)])
    );
    let _ = io::stderr().flush();
    let mut line = String::new();
    if io::stdin().read_line(&mut line).is_err() {
        return false;
    }
    matches!(line.trim(), "y" | "Y" | "yes" | "д" | "Д" | "да")
}
