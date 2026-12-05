use crate::cli::helpers::mirror_cancel;
use anyhow::Result;
use std::path::PathBuf;
use std::sync::Arc;
use tester_agent::open_context;
use tester_commands::run_repl;
use tester_core::error::{AppError, ExitCode};
use tester_core::model::AgentMode;

pub(crate) fn cmd_tui(
    path: Option<PathBuf>,
    dry_run: bool,
    session: Option<String>,
    plain: bool,
    mode: Option<AgentMode>,
) -> Result<ExitCode> {
    if plain {
        let path = path.ok_or(AppError::PlainNeedsPath)?;
        let mut ctx = open_context(&path, dry_run, true, false, None, mode)?;
        mirror_cancel(Arc::clone(&ctx.cancel));
        run_repl(&mut ctx)?;
        return Ok(ExitCode::OK);
    }
    tester_tui::run(tester_tui::TuiOptions {
        path,
        dry_run,
        session_id: session,
        mode,
    })?;
    Ok(ExitCode(0))
}
