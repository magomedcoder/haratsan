use anyhow::Result;
use std::path::PathBuf;
use tester_core::config::Config;
use tester_core::error::ExitCode;
use tester_core::i18n::{self, Msg};

pub(crate) fn cmd_providers(path: Option<PathBuf>) -> Result<ExitCode> {
    let _root = path.unwrap_or_else(|| PathBuf::from("."));
    let config = Config::load()?;
    let llm = &config.llm;
    let active = llm.active_provider_id.as_str();
    if llm.providers.is_empty() {
        println!("{}", i18n::t(Msg::ProvidersNone));
        return Ok(ExitCode::OK);
    }
    for p in &llm.providers {
        let mark = if p.id == active { " *" } else { "" };
        println!(
            "{}",
            i18n::tr(
                Msg::ProvidersLine,
                &[
                    ("id", &p.id),
                    ("kind", &p.kind),
                    ("url", &p.base_url),
                    ("mark", mark),
                ],
            )
        );
    }
    Ok(ExitCode::OK)
}
