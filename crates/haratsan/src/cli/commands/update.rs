use crate::cli::args::OutputFormat;
use crate::update;
use anyhow::Result;
use haratsan_core::error::ExitCode;
use haratsan_core::i18n::{self, Msg};

pub(crate) fn cmd_update(format: OutputFormat, check_only: bool, force: bool) -> Result<ExitCode> {
    let text = matches!(format, OutputFormat::Text);
    if check_only {
        return crate::cli::commands::version::cmd_version(format, false);
    }

    match update::apply(force) {
        Ok(result) => {
            update::print_result(&result, text);
            Ok(ExitCode::OK)
        }
        Err(err) => {
            if text {
                eprintln!(
                    "{}",
                    i18n::tr(Msg::VersionUpdateFailed, &[("err", &format!("{err:#}"))])
                );
            } else {
                println!(
                    "{}",
                    serde_json::json!({
                        "error": format!("{err:#}"),
                        "current": update::current_version(),
                    })
                );
            }
            Ok(ExitCode::ERROR)
        }
    }
}
