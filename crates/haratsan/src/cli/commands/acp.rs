use anyhow::Result;
use haratsan_core::error::ExitCode;

pub(crate) fn cmd_acp() -> Result<ExitCode> {
    haratsan_server::run_acp()?;
    Ok(ExitCode::OK)
}
