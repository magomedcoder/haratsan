use crate::cli::helpers::mirror_cancel;
use anyhow::Result;
use haratsan_agent::open_context;
use haratsan_commands::run_repl;
use haratsan_core::error::{AppError, ExitCode};
use haratsan_core::model::AgentMode;
use std::path::PathBuf;
use std::sync::Arc;

pub(crate) fn cmd_tui(
    path: Option<PathBuf>,
    dry_run: bool,
    session: Option<String>,
    plain: bool,
    mode: Option<AgentMode>,
    server: Option<String>,
    standalone: bool,
) -> Result<ExitCode> {
    let client = haratsan_server::resolve_mode(standalone, server.as_deref())?;
    if plain {
        let path = path.ok_or(AppError::PlainNeedsPath)?;
        if let Some(client) = client {
            haratsan_server::run_plain(&client, &path, session.as_deref(), dry_run, mode)?;
            return Ok(ExitCode::OK);
        }
        let mut ctx = open_context(&path, dry_run, true, false, None, mode)?;
        mirror_cancel(Arc::clone(&ctx.cancel));
        run_repl(&mut ctx)?;
        return Ok(ExitCode::OK);
    }
    haratsan_tui::run(haratsan_tui::TuiOptions {
        path,
        dry_run,
        session_id: session,
        mode,
        server: client,
    })?;
    Ok(ExitCode(0))
}
