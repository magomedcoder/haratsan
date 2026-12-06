use anyhow::Result;
use haratsan_core::config::Config;
use haratsan_core::error::ExitCode;
use haratsan_core::i18n::{self, Msg};
use haratsan_providers::list_models;
use std::path::PathBuf;

pub(crate) fn cmd_models(path: Option<PathBuf>) -> Result<ExitCode> {
    let _root = path.unwrap_or_else(|| PathBuf::from("."));
    let config = Config::load()?;
    let models = list_models(&config.llm)?;
    if models.is_empty() {
        eprintln!("{}", i18n::t(Msg::ErrNoModels));
        return Ok(ExitCode::LLM_UNAVAILABLE);
    }
    let current = config.llm.model.trim();
    for id in &models {
        if !current.is_empty() && id == current {
            println!("{id} *");
        } else {
            println!("{id}");
        }
    }
    Ok(ExitCode::OK)
}
