use super::llm::default_providers;
use super::{
    AgentConfig, AnalysisConfig, Config, DocumentsConfig, GitConfig, KeybindsConfig, LlmConfig,
    LlmProviderConfig, McpConfig, PermissionsConfig, RunConfig, SecurityConfig, SshConfig,
    WebConfig,
};
use crate::i18n::{self, Msg};
use anyhow::{Context, Result};
use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

#[derive(Debug, Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct RawRunOverlay {
    agent_auto_approve: Option<bool>,
    allow_docker: Option<bool>,
    android_opt_in: Option<bool>,
}

#[derive(Debug, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub(crate) struct RawConfig {
    locale: Option<String>,
    #[serde(default)]
    providers: Vec<LlmProviderConfig>,
    llm: Option<LlmConfig>,
    run: Option<RawRunOverlay>,
    mcp: Option<McpConfig>,
    permissions: Option<PermissionsConfig>,
    keybinds: Option<KeybindsConfig>,
}

fn home_override_slot() -> &'static Mutex<Option<PathBuf>> {
    static SLOT: OnceLock<Mutex<Option<PathBuf>>> = OnceLock::new();
    SLOT.get_or_init(|| Mutex::new(None))
}

#[doc(hidden)]
pub fn override_haratsan_home(path: Option<&Path>) {
    *home_override_slot()
        .lock()
        .unwrap_or_else(|e| e.into_inner()) = path.map(Path::to_path_buf);
}

fn home_test_lock() -> &'static Mutex<()> {
    static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    LOCK.get_or_init(|| Mutex::new(()))
}

#[doc(hidden)]
pub fn with_haratsan_home<T>(home: &Path, f: impl FnOnce() -> T) -> T {
    let _guard = home_test_lock().lock().unwrap_or_else(|e| e.into_inner());
    override_haratsan_home(Some(home));
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            override_haratsan_home(None);
        }
    }
    let _reset = Reset;
    f()
}

pub fn haratsan_home() -> PathBuf {
    if let Some(path) = home_override_slot()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
    {
        return path;
    }
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".haratsan")
}

const GLOBAL_CONFIG_TEMPLATE: &str = r#"
[[providers]]
id = "llamacpp"
kind = "openai_compat"
base_url = "http://127.0.0.1:8080/v1"
# api_key = ""

[run]
agent_auto_approve = true
allow_docker = false
# android_opt_in = false

[mcp]
enabled = false
# [mcp.servers.example]
# url = "http://127.0.0.1:3000/mcp"
# approval_mode = "once"
# command = "npx"
# args = ["-y", "mcp-server"]
"#;

pub(crate) fn ensure_global_config() -> Result<PathBuf> {
    let home = haratsan_home();
    std::fs::create_dir_all(&home).with_context(|| i18n::io_ctx(Msg::IoCreate, &home))?;
    let path = home.join("haratsan.toml");
    if !path.exists() {
        std::fs::write(&path, GLOBAL_CONFIG_TEMPLATE)
            .with_context(|| i18n::io_ctx(Msg::IoWrite, &path))?;
    }
    Ok(path)
}

fn llm_model_path() -> PathBuf {
    haratsan_home().join("model")
}

fn llm_provider_path() -> PathBuf {
    haratsan_home().join("provider")
}

pub(crate) fn load_llm_model() -> Option<String> {
    let text = std::fs::read_to_string(llm_model_path()).ok()?;
    let id = text.trim();
    if id.is_empty() {
        None
    } else {
        Some(id.to_string())
    }
}

fn load_llm_provider() -> Option<String> {
    let text = std::fs::read_to_string(llm_provider_path()).ok()?;
    let id = text.trim();
    if id.is_empty() {
        None
    } else {
        Some(id.to_string())
    }
}

pub fn persist_locale(locale: &str) -> Result<PathBuf> {
    let loc = locale.trim();
    if crate::i18n::Locale::parse(loc).is_none() {
        anyhow::bail!("unsupported locale: {loc}");
    }
    let path = ensure_global_config()?;
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let line = format!("locale = \"{loc}\"");
    let updated = match regex::Regex::new(r#"(?m)^\s*#?\s*locale\s*=\s*"[^"]*"\s*$"#) {
        Ok(re) if re.is_match(&text) => re.replace(&text, line.as_str()).into_owned(),
        _ => format!("{line}\n{text}"),
    };
    let home = haratsan_home();
    let tmp = home.join("haratsan.toml.tmp");
    std::fs::write(&tmp, &updated).with_context(|| i18n::io_ctx(Msg::IoWrite, &tmp))?;
    std::fs::rename(&tmp, &path).with_context(|| i18n::io_ctx(Msg::IoWrite, &path))?;
    Ok(path)
}

pub fn locale_needs_pick() -> bool {
    if crate::i18n::is_forced() {
        return false;
    }
    match Config::load() {
        Ok(cfg) => cfg
            .locale
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .is_none(),
        Err(_) => true,
    }
}

pub fn persist_llm_model(model: &str) -> Result<PathBuf> {
    let id = model.trim();
    if id.is_empty() {
        anyhow::bail!("{}", i18n::t(Msg::ModelSelectHint));
    }
    let home = haratsan_home();
    std::fs::create_dir_all(&home).with_context(|| i18n::io_ctx(Msg::IoCreate, &home))?;
    let path = llm_model_path();
    let tmp = home.join("model.tmp");
    std::fs::write(&tmp, format!("{id}\n")).with_context(|| i18n::io_ctx(Msg::IoWrite, &tmp))?;
    std::fs::rename(&tmp, &path).with_context(|| i18n::io_ctx(Msg::IoWrite, &path))?;
    Ok(path)
}

fn read_toml_file(path: &Path) -> Result<Option<toml::Value>> {
    if !path.is_file() {
        return Ok(None);
    }
    let text = std::fs::read_to_string(path).with_context(|| i18n::io_ctx(Msg::IoRead, path))?;
    let value = toml::from_str(&text).with_context(|| i18n::io_ctx(Msg::IoParse, path))?;
    Ok(Some(value))
}

fn apply_run_overlay(base: RunConfig, overlay: RawRunOverlay) -> RunConfig {
    let mut run = base;
    if let Some(v) = overlay.agent_auto_approve {
        run.agent_auto_approve = v;
    }
    if let Some(v) = overlay.allow_docker {
        run.allow_docker = v;
    }
    if let Some(v) = overlay.android_opt_in {
        run.android_opt_in = v;
    }
    run
}

fn config_from_raw(raw: RawConfig) -> Config {
    let mut llm = raw.llm.unwrap_or_default();
    llm.providers = if raw.providers.is_empty() {
        default_providers()
    } else {
        raw.providers
    };
    llm.ensure_providers();
    let run = match raw.run {
        Some(overlay) => apply_run_overlay(RunConfig::default(), overlay),
        None => RunConfig::default(),
    };
    Config {
        locale: raw.locale,
        llm,
        run,
        analysis: AnalysisConfig::default(),
        security: SecurityConfig::default(),
        documents: DocumentsConfig::default(),
        agent: AgentConfig::default(),
        git: GitConfig::default(),
        mcp: raw.mcp.unwrap_or_default(),
        web: WebConfig::default(),
        ssh: SshConfig::default(),
        permissions: raw.permissions.unwrap_or_default(),
        keybinds: raw.keybinds.unwrap_or_default(),
    }
}

impl Config {
    pub fn load() -> Result<Self> {
        let global_path = ensure_global_config()?;
        let raw: RawConfig = match read_toml_file(&global_path)? {
            Some(value) => value
                .try_into()
                .with_context(|| i18n::io_ctx(Msg::IoParse, &global_path))?,
            None => RawConfig::default(),
        };

        let mut config = config_from_raw(raw);
        if let Some(model) = load_llm_model() {
            config.llm.model = model;
        }
        if let Some(provider) = load_llm_provider() {
            config.llm.active_provider_id = provider;
            config.llm.ensure_providers();
        }
        crate::i18n::apply_config_locale(config.locale.as_deref());
        Ok(config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_haratsan_home<T>(home: &Path, f: impl FnOnce() -> T) -> T {
        super::with_haratsan_home(home, f)
    }

    #[test]
    fn loads_defaults_without_file() {
        let home = tempfile::tempdir().unwrap();
        let cfg = with_haratsan_home(home.path(), || Config::load().unwrap());
        assert!(home.path().join("haratsan.toml").is_file());
        assert!(cfg.locale.is_none());
        assert_eq!(cfg.run.repair_attempts, 3);
        assert!(cfg.run.agent_auto_approve);
        assert_eq!(cfg.llm.active_provider().id, "llamacpp");
    }

    #[test]
    fn persist_locale_and_needs_pick() {
        let home = tempfile::tempdir().unwrap();
        with_haratsan_home(home.path(), || {
            crate::i18n::init_from_env(None);
            assert!(locale_needs_pick());
            persist_locale("ru").unwrap();
            let cfg = Config::load().unwrap();
            assert_eq!(cfg.locale.as_deref(), Some("ru"));
            assert!(!locale_needs_pick());
        });
    }

    #[test]
    fn ensure_global_config_creates_once() {
        let home = tempfile::tempdir().unwrap();
        with_haratsan_home(home.path(), || {
            let path = ensure_global_config().unwrap();
            assert!(path.is_file());
            let first = std::fs::read_to_string(&path).unwrap();
            std::fs::write(&path, "locale = \"ru\"\n").unwrap();
            ensure_global_config().unwrap();
            let second = std::fs::read_to_string(&path).unwrap();
            assert_eq!(second, "locale = \"ru\"\n");
            assert!(first.contains("[[providers]]"));
            assert!(!first.contains("[[llm.providers]]"));
        });
    }

    #[test]
    fn loads_global_haratsan_toml() {
        let home = tempfile::tempdir().unwrap();
        std::fs::write(
            home.path().join("haratsan.toml"),
            r#"
[[providers]]
id = "cloud"
kind = "openai_compat"
base_url = "http://cloud:1/v1"
api_key = "sk-test"

[run]
android_opt_in = true
"#,
        )
        .unwrap();
        let cfg = with_haratsan_home(home.path(), || {
            persist_llm_model("demo-model").unwrap();
            std::fs::write(home.path().join("provider"), "cloud\n").unwrap();
            Config::load().unwrap()
        });
        assert_eq!(cfg.llm.model, "demo-model");
        assert_eq!(cfg.llm.active_provider().id, "cloud");
        assert_eq!(cfg.llm.api_key(), Some("sk-test"));
        assert_eq!(cfg.run.repair_attempts, 3);
        assert!(cfg.run.android_opt_in);
        assert!(cfg.run.agent_auto_approve);
    }

    #[test]
    fn ignores_project_haratsan_toml() {
        let home = tempfile::tempdir().unwrap();
        let project = tempfile::tempdir().unwrap();
        std::fs::write(
            home.path().join("haratsan.toml"),
            r#"
[[providers]]
id = "global"
kind = "openai_compat"
base_url = "http://global:8080/v1"

[run]
allow_docker = true
"#,
        )
        .unwrap();
        let proj_cfg = project.path().join(".haratsan");
        std::fs::create_dir_all(&proj_cfg).unwrap();
        std::fs::write(
            proj_cfg.join("haratsan.toml"),
            r#"
[run]
android_opt_in = true
allow_docker = false

[mcp]
enabled = true
"#,
        )
        .unwrap();
        let cfg = with_haratsan_home(home.path(), || Config::load().unwrap());
        assert_eq!(cfg.llm.active_provider().id, "global");
        assert_eq!(cfg.llm.base_url(), "http://global:8080/v1");
        assert!(cfg.run.allow_docker);
        assert!(!cfg.run.android_opt_in);
        assert!(!cfg.mcp.enabled);
    }

    #[test]
    fn rejects_unknown_toml_fields() {
        let home = tempfile::tempdir().unwrap();
        std::fs::write(
            home.path().join("haratsan.toml"),
            r#"
[llm]
model = "from-toml"

[[llm.providers]]
id = "x"
kind = "openai_compat"
base_url = "http://x:1/v1"
"#,
        )
        .unwrap();
        let err = with_haratsan_home(home.path(), || Config::load().unwrap_err());
        let msg = format!("{err:#}");
        assert!(
            msg.contains("unknown field") || msg.contains("providers") || msg.contains("model"),
            "unexpected error: {msg}"
        );
    }

    #[test]
    fn rejects_unknown_top_level_keys() {
        let home = tempfile::tempdir().unwrap();
        std::fs::write(
            home.path().join("haratsan.toml"),
            "model = \"orphan\"\n[[providers]]\nid = \"llamacpp\"\nkind = \"openai_compat\"\nbase_url = \"http://127.0.0.1:8080/v1\"\n",
        )
        .unwrap();
        let err = with_haratsan_home(home.path(), || Config::load().unwrap_err());
        let msg = format!("{err:#}");
        assert!(
            msg.contains("unknown field") || msg.contains("model"),
            "unexpected error: {msg}"
        );
    }

    #[test]
    fn persist_llm_model_roundtrip() {
        let home = tempfile::tempdir().unwrap();
        with_haratsan_home(home.path(), || {
            let path = persist_llm_model("qwen2.5").unwrap();
            assert_eq!(path, home.path().join("model"));
            assert_eq!(load_llm_model().as_deref(), Some("qwen2.5"));
            assert!(persist_llm_model("  ").is_err());
        });
    }

    #[test]
    fn agent_auto_approve_can_be_disabled() {
        let home = tempfile::tempdir().unwrap();
        std::fs::write(
            home.path().join("haratsan.toml"),
            "[run]\nagent_auto_approve = false\n",
        )
        .unwrap();
        let cfg = with_haratsan_home(home.path(), || Config::load().unwrap());
        assert!(!cfg.run.agent_auto_approve);
    }

    #[test]
    fn rejects_removed_config_sections() {
        let home = tempfile::tempdir().unwrap();
        std::fs::write(
            home.path().join("haratsan.toml"),
            "[analysis]\nembeddings = true\n",
        )
        .unwrap();
        let err = with_haratsan_home(home.path(), || Config::load().unwrap_err());
        let msg = format!("{err:#}");
        assert!(
            msg.contains("unknown field") || msg.contains("analysis"),
            "unexpected error: {msg}"
        );
    }

    #[test]
    fn loads_builtin_analysis_and_documents_defaults() {
        let home = tempfile::tempdir().unwrap();
        let cfg = with_haratsan_home(home.path(), || Config::load().unwrap());
        assert!(cfg.analysis.index);
        assert!(cfg.analysis.graph);
        assert!(!cfg.analysis.embeddings);
        assert!(cfg.documents.cache);
        assert_eq!(cfg.documents.ocr_lang, "eng+rus");
        assert_eq!(cfg.agent.mode, crate::model::AgentMode::Coding);
        assert!(!cfg.git.auto_stage);
    }
}
