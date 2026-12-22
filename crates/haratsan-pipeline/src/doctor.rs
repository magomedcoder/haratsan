use anyhow::Result;
use haratsan_core::config::Config;
use haratsan_core::i18n::{self, Msg};
use haratsan_core::model::ProjectProfile;
use haratsan_lang::adapter;
use haratsan_lang::discover::discover;
use std::path::Path;
use std::process::Command;

#[derive(Debug)]
pub struct DoctorReport {
    pub checks: Vec<(String, bool, String)>,

    pub host_report: Option<String>,
}

impl DoctorReport {
    pub fn render_text(&self) -> String {
        use haratsan_core::i18n::{self, Msg};
        let mut out = String::from(i18n::t(Msg::DoctorTitle));
        for (name, ok, detail) in &self.checks {
            out.push_str(&format!(
                "- {} {}: {}\n",
                if *ok {
                    i18n::t(Msg::DoctorOk)
                } else {
                    i18n::t(Msg::DoctorFail)
                },
                name,
                detail
            ));
        }
        if let Some(host) = &self.host_report {
            out.push('\n');
            out.push_str(host);
            if !host.ends_with('\n') {
                out.push('\n');
            }
        }
        out
    }
}

pub fn run_doctor(path: &Path) -> Result<DoctorReport> {
    let profile = discover(path)?;
    let config = Config::load()?;
    let mut checks = Vec::new();

    checks.push(check_llm(&config));
    checks.push(check_toolchain(&profile));
    checks.push(check_ui(&profile));
    checks.push((
        i18n::t(Msg::DoctorCheckAndroid).into(),
        true,
        format!("{}", config.run.android_opt_in),
    ));
    checks.push((
        i18n::t(Msg::DoctorCheckDockerAllow).into(),
        true,
        format!("{}", config.run.allow_docker),
    ));
    if config.run.allow_docker {
        checks.push(check_docker());
    }
    if config.run.android_opt_in {
        checks.push(check_android(&profile));
    }
    checks.push((
        i18n::t(Msg::DoctorCheckSecurityRules).into(),
        true,
        i18n::tr(
            Msg::DoctorSecurityRules,
            &[
                ("n", &haratsan_security::rules_loaded_count().to_string()),
                ("enabled", &config.security.enabled.to_string()),
                ("deep", &config.security.deep.to_string()),
            ],
        ),
    ));
    checks.push(check_documents(&config));

    Ok(DoctorReport {
        checks,
        host_report: Some(haratsan_core::system::detect_and_format()),
    })
}

pub fn run_ui_doctor(path: &Path) -> Result<DoctorReport> {
    let profile = discover(path)?;
    let mut checks = Vec::new();
    checks.push(check_ui(&profile));
    let base = haratsan_core::ui_target::ui_base_url(&profile.root);
    checks.push((
        "ui.base_url".into(),
        base.is_some(),
        base.unwrap_or_else(|| i18n::t(Msg::ErrUiBaseMissing).into()),
    ));
    checks.push((
        i18n::t(Msg::DoctorCheckPlaywrightConfig).into(),
        profile.root.join("playwright.config.ts").exists()
            || profile.root.join("playwright.config.js").exists(),
        "playwright.config.ts|js".into(),
    ));
    checks.push((
        "e2e_dir".into(),
        profile.root.join("e2e").is_dir() || profile.root.join("tests/e2e").is_dir(),
        "e2e/".into(),
    ));
    let browsers = Command::new("npx")
        .args(["playwright", "--version"])
        .current_dir(&profile.root)
        .output();
    checks.push(match browsers {
        Ok(o) if o.status.success() => (
            i18n::t(Msg::DoctorCheckPlaywrightCli).into(),
            true,
            String::from_utf8_lossy(&o.stdout).trim().to_string(),
        ),
        Ok(o) => (
            i18n::t(Msg::DoctorCheckPlaywrightCli).into(),
            false,
            String::from_utf8_lossy(&o.stderr)
                .chars()
                .take(200)
                .collect(),
        ),
        Err(e) => (
            i18n::t(Msg::DoctorCheckPlaywrightCli).into(),
            false,
            e.to_string(),
        ),
    });
    Ok(DoctorReport {
        checks,
        host_report: None,
    })
}

fn check_llm(config: &Config) -> (String, bool, String) {
    match haratsan_providers::list_models(&config.llm) {
        Ok(models) => {
            let selected = config.llm.model.trim();
            let (ok, model) = if !selected.is_empty() {
                (true, selected.to_string())
            } else {
                match models.as_slice() {
                    [] => (false, i18n::t(Msg::DoctorNone).into()),
                    [one] => (true, i18n::tr(Msg::DoctorAuto, &[("model", one)])),
                    _ => (
                        false,
                        i18n::tr(Msg::DoctorAvailable, &[("n", &models.len().to_string())]),
                    ),
                }
            };
            (
                i18n::t(Msg::DoctorCheckLlm).into(),
                ok,
                i18n::tr(
                    Msg::DoctorLlmLine,
                    &[
                        ("url", config.llm.base_url()),
                        ("id", &config.llm.active_provider().id),
                        ("model", &model),
                        ("n", &models.len().to_string()),
                    ],
                ),
            )
        }
        Err(e) => (
            i18n::t(Msg::DoctorCheckLlm).into(),
            false,
            i18n::tr(
                Msg::DoctorLlmErr,
                &[("err", &format!("{e:#}")), ("url", config.llm.base_url())],
            ),
        ),
    }
}

fn check_toolchain(profile: &ProjectProfile) -> (String, bool, String) {
    let Ok(adapter) = adapter::adapter_for(profile.language) else {
        return (
            i18n::t(Msg::DoctorCheckToolchain).into(),
            false,
            i18n::t(Msg::DoctorNoAdapter).into(),
        );
    };
    let bin = adapter.toolchain_bin(profile);
    let ok = which_ok(bin) || profile.root.join(bin).exists() || bin.starts_with("./");
    (
        i18n::t(Msg::DoctorCheckToolchain).into(),
        ok || !bin.is_empty(),
        format!("{} ({})", bin, profile.test_command),
    )
}

fn check_ui(profile: &ProjectProfile) -> (String, bool, String) {
    if !profile.capabilities.ui {
        return (
            i18n::t(Msg::DoctorCheckUi).into(),
            true,
            i18n::t(Msg::DoctorNotRequired).into(),
        );
    }
    let ready = profile.ui_ready
        || profile.root.join("playwright.config.ts").exists()
        || profile.language == haratsan_core::model::Language::Flutter;
    (
        i18n::t(Msg::DoctorCheckUi).into(),
        ready,
        i18n::tr(
            Msg::DoctorUiState,
            &[
                ("framework", &format!("{:?}", profile.ui_framework)),
                ("ready", &profile.ui_ready.to_string()),
            ],
        ),
    )
}

fn check_docker() -> (String, bool, String) {
    match Command::new("docker")
        .args(["info", "--format", "{{.ServerVersion}}"])
        .output()
    {
        Ok(o) if o.status.success() => (
            i18n::t(Msg::DoctorCheckDocker).into(),
            true,
            String::from_utf8_lossy(&o.stdout).trim().to_string(),
        ),
        Ok(o) => (
            i18n::t(Msg::DoctorCheckDocker).into(),
            false,
            String::from_utf8_lossy(&o.stderr)
                .chars()
                .take(120)
                .collect(),
        ),
        Err(e) => (i18n::t(Msg::DoctorCheckDocker).into(), false, e.to_string()),
    }
}

fn check_documents(config: &Config) -> (String, bool, String) {
    let configured = [
        config.documents.pdftotext.as_deref(),
        config.documents.soffice.as_deref(),
        config.documents.tesseract.as_deref(),
        config.documents.pandoc.as_deref(),
    ];
    let defaults = ["pdftotext", "soffice", "tesseract", "pandoc"];
    let any = configured
        .iter()
        .flatten()
        .any(|b| !b.is_empty() && which_ok(b))
        || defaults.iter().any(|b| which_ok(b));
    (
        i18n::t(Msg::DoctorCheckDocuments).into(),
        any,
        if any {
            i18n::t(Msg::DocsToolchainOk).into()
        } else {
            i18n::t(Msg::DocsToolchainMissing).into()
        },
    )
}

fn check_android(profile: &ProjectProfile) -> (String, bool, String) {
    let gradlew = profile.root.join("gradlew").exists();
    (
        "android".into(),
        gradlew,
        if gradlew {
            i18n::t(Msg::DoctorGradlewFound).into()
        } else {
            i18n::t(Msg::DoctorGradlewMissing).into()
        },
    )
}

fn which_ok(bin: &str) -> bool {
    Command::new("bash")
        .args(["-lc", &format!("command -v {bin}")])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doctor_runs_on_rust_demo() {
        let dir = tempfile::tempdir().unwrap();
        let home = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("Cargo.toml"),
            "[package]\nname=\"d\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[lib]\npath=\"src/lib.rs\"\n",
        )
        .unwrap();
        std::fs::create_dir_all(dir.path().join("src")).unwrap();
        std::fs::write(
            dir.path().join("src/lib.rs"),
            "pub fn add(a:i32,b:i32)->i32{a+b}\n",
        )
        .unwrap();
        haratsan_core::config::override_haratsan_home(Some(home.path()));
        let report = run_doctor(dir.path()).unwrap();
        haratsan_core::config::override_haratsan_home(None);
        let text = report.render_text();
        assert!(
            text.contains("toolchain") || text.contains("doctor"),
            "{text}"
        );
    }
}
