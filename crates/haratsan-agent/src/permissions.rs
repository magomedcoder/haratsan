use crate::tools::ToolKind;
use haratsan_core::config::{Config, PermissionsConfig};
use haratsan_core::i18n::{self, Msg};
use haratsan_core::shell_parse::parse_shell;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfirmAsk {
    pub tool: String,
    pub preview: String,
    pub argv: Vec<String>,
    pub cwd: String,
    pub diff: String,
    pub unparseable: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConfirmReply {
    Deny,
    AllowOnce,
    AllowSession,
    AllowProject,
    DenySession,
    DenyProject,
}

impl ConfirmReply {
    pub fn allowed(self) -> bool {
        matches!(
            self,
            Self::AllowOnce | Self::AllowSession | Self::AllowProject
        )
    }
}

pub type ConfirmFn = Arc<dyn Fn(&ConfirmAsk) -> ConfirmReply + Send + Sync>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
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

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct PersistRules {
    #[serde(default)]
    allow: Vec<String>,
    #[serde(default)]
    deny: Vec<String>,
}

#[derive(Clone)]
pub struct PermissionPolicy {
    pub mode: PermissionMode,
    confirm_fn: Option<ConfirmFn>,
    allowlist: Vec<String>,
    denylist: Vec<String>,
    session_allows: Arc<Mutex<HashSet<String>>>,
    session_denies: Arc<Mutex<HashSet<String>>>,
    project_allows: Arc<Mutex<HashSet<String>>>,
    project_denies: Arc<Mutex<HashSet<String>>>,
    project_file: Option<PathBuf>,
    session_file: Option<PathBuf>,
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
            session_denies: Arc::new(Mutex::new(HashSet::new())),
            project_allows: Arc::new(Mutex::new(HashSet::new())),
            project_denies: Arc::new(Mutex::new(HashSet::new())),
            project_file: None,
            session_file: None,
        }
    }

    pub fn with_confirm(mut self, confirm: ConfirmFn) -> Self {
        self.mode = PermissionMode::Prompt;
        self.confirm_fn = Some(confirm);
        self
    }

    pub fn with_project_root(mut self, root: &Path) -> Self {
        let path = haratsan_core::store::project_path(root, "permissions.json");
        let rules = load_rules(&path);
        self.project_file = Some(path);
        if let Ok(mut g) = self.project_allows.lock() {
            g.extend(rules.allow);
        }
        if let Ok(mut g) = self.project_denies.lock() {
            g.extend(rules.deny);
        }
        self
    }

    pub fn with_session_id(mut self, session_id: &str) -> Self {
        if session_id.trim().is_empty() {
            return self;
        }
        let path = haratsan_core::config::haratsan_home()
            .join("sessions")
            .join(session_id)
            .join("permissions.json");
        let rules = load_rules(&path);
        self.session_file = Some(path);
        if let Ok(mut g) = self.session_allows.lock() {
            g.extend(rules.allow);
        }
        if let Ok(mut g) = self.session_denies.lock() {
            g.extend(rules.deny);
        }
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
        if let Ok(mut g) = self.session_denies.lock() {
            g.clear();
        }
    }

    pub fn revoke(&mut self, tool: &str) -> bool {
        let mut removed = false;
        if let Ok(mut g) = self.session_allows.lock() {
            removed |= g.remove(tool);
        }
        if let Ok(mut g) = self.session_denies.lock() {
            removed |= g.remove(tool);
        }
        removed
    }

    pub fn allowlist(&self) -> &[String] {
        &self.allowlist
    }

    pub fn denylist(&self) -> &[String] {
        &self.denylist
    }

    pub fn session_allows(&self) -> Vec<String> {
        sorted_set(&self.session_allows)
    }

    fn persist_rules(path: &Path, allow: &Mutex<HashSet<String>>, deny: &Mutex<HashSet<String>>) {
        let rules = PersistRules {
            allow: sorted_set(allow),
            deny: sorted_set(deny),
        };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(bytes) = serde_json::to_vec_pretty(&rules) {
            let _ = std::fs::write(path, bytes);
        }
    }

    fn persist_project(&self) {
        if let Some(path) = &self.project_file {
            Self::persist_rules(path, &self.project_allows, &self.project_denies);
        }
    }

    fn persist_session(&self) {
        if let Some(path) = &self.session_file {
            Self::persist_rules(path, &self.session_allows, &self.session_denies);
        }
    }

    fn remember(&self, tool: &str, reply: ConfirmReply) {
        match reply {
            ConfirmReply::AllowSession => {
                if let Ok(mut g) = self.session_allows.lock() {
                    g.insert(tool.to_string());
                }
                if let Ok(mut g) = self.session_denies.lock() {
                    g.remove(tool);
                }
                self.persist_session();
            }
            ConfirmReply::DenySession => {
                if let Ok(mut g) = self.session_denies.lock() {
                    g.insert(tool.to_string());
                }
                if let Ok(mut g) = self.session_allows.lock() {
                    g.remove(tool);
                }
                self.persist_session();
            }
            ConfirmReply::AllowProject => {
                if let Ok(mut g) = self.project_allows.lock() {
                    g.insert(tool.to_string());
                }
                if let Ok(mut g) = self.project_denies.lock() {
                    g.remove(tool);
                }
                self.persist_project();
            }
            ConfirmReply::DenyProject => {
                if let Ok(mut g) = self.project_denies.lock() {
                    g.insert(tool.to_string());
                }
                if let Ok(mut g) = self.project_allows.lock() {
                    g.remove(tool);
                }
                self.persist_project();
            }
            _ => {}
        }
    }

    fn set_contains(set: &Mutex<HashSet<String>>, tool: &str) -> bool {
        set.lock().ok().is_some_and(|g| g.contains(tool))
    }

    pub fn allow(&self, kind: ToolKind, tool: &str, preview: &str) -> bool {
        self.allow_ask(kind, &confirm_ask(tool, preview, ".", ""))
    }

    pub fn allow_ask(&self, kind: ToolKind, ask: &ConfirmAsk) -> bool {
        let tool = ask.tool.as_str();
        if self.denylist.iter().any(|t| t == tool) {
            return false;
        }
        if Self::set_contains(&self.session_denies, tool)
            || Self::set_contains(&self.project_denies, tool)
        {
            return false;
        }
        if !self.allowlist.is_empty()
            && kind != ToolKind::ReadOnly
            && !self.allowlist.iter().any(|t| t == tool)
            && !Self::set_contains(&self.session_allows, tool)
            && !Self::set_contains(&self.project_allows, tool)
        {
            return false;
        }
        if kind == ToolKind::ReadOnly || self.mode == PermissionMode::DryRun {
            return true;
        }
        if !matches!(kind, ToolKind::Write | ToolKind::Shell) {
            return true;
        }
        let remembered = Self::set_contains(&self.session_allows, tool)
            || Self::set_contains(&self.project_allows, tool);
        let force_ask = ask.unparseable && kind == ToolKind::Shell;
        if !force_ask && remembered {
            return true;
        }
        if !force_ask && self.mode == PermissionMode::AutoYes {
            return true;
        }
        if self.mode == PermissionMode::DenyWrites && self.confirm_fn.is_none() && !force_ask {
            return false;
        }
        let reply = if let Some(f) = &self.confirm_fn {
            f(ask)
        } else {
            confirm_cli(ask)
        };
        self.remember(tool, reply);
        reply.allowed()
    }
}

pub fn confirm_ask(tool: &str, preview: &str, cwd: &str, diff: &str) -> ConfirmAsk {
    let parsed = if tool.contains("shell") {
        parse_shell(preview)
    } else {
        haratsan_core::shell_parse::ParsedShell {
            argv: preview.split_whitespace().map(str::to_string).collect(),
            unparseable: false,
        }
    };
    ConfirmAsk {
        tool: tool.to_string(),
        preview: preview.to_string(),
        argv: parsed.argv,
        cwd: cwd.to_string(),
        diff: diff.to_string(),
        unparseable: parsed.unparseable && tool.contains("shell"),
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

fn confirm_cli(ask: &ConfirmAsk) -> ConfirmReply {
    if haratsan_core::tty::is_active()
        || crossterm::terminal::is_raw_mode_enabled().unwrap_or(false)
    {
        return ConfirmReply::Deny;
    }
    let preview: String = ask.preview.chars().take(200).collect();
    eprint!(
        "{}",
        i18n::tr(
            Msg::PermPromptCli,
            &[("tool", &ask.tool), ("preview", &preview)]
        )
    );
    let _ = io::stderr().flush();
    let mut line = String::new();
    if io::stdin().read_line(&mut line).is_err() {
        return ConfirmReply::Deny;
    }
    match line.trim() {
        "y" | "Y" | "yes" | "д" | "Д" | "да" => ConfirmReply::AllowOnce,
        "s" | "S" => ConfirmReply::AllowSession,
        "p" | "P" => ConfirmReply::AllowProject,
        _ => ConfirmReply::Deny,
    }
}

fn load_rules(path: &Path) -> PersistRules {
    std::fs::read(path)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

fn sorted_set(set: &Mutex<HashSet<String>>) -> Vec<String> {
    let mut v: Vec<_> = set
        .lock()
        .map(|g| g.iter().cloned().collect())
        .unwrap_or_default();
    v.sort();
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unparseable_shell_asks_even_on_auto() {
        let policy = PermissionPolicy::from_config(&Config::default(), true, false, false)
            .with_confirm(Arc::new(|ask| {
                assert!(ask.unparseable);
                ConfirmReply::Deny
            }));
        let mut policy = policy;
        policy.set_mode(PermissionMode::AutoYes);
        let ask = confirm_ask("run_shell_command", "echo 'oops", ".", "");
        assert!(!policy.allow_ask(ToolKind::Shell, &ask));
    }
}
