use crate::cli::args::OutputFormat;
use crate::update;
use anyhow::Result;
use haratsan_core::error::ExitCode;
use haratsan_core::i18n::{self, Msg};

pub(crate) fn cmd_version(format: OutputFormat, cached: bool) -> Result<ExitCode> {
    let text = matches!(format, OutputFormat::Text);
    let status = if cached {
        update::check_cached()
    } else {
        update::check()
    };
    match status {
        Ok(status) => {
            update::print_status(&status, text);
            Ok(ExitCode::OK)
        }
        Err(err) => {
            if text {
                println!(
                    "{}",
                    i18n::tr(
                        Msg::VersionCurrent,
                        &[("version", &update::current_version())],
                    )
                );
                eprintln!(
                    "{}",
                    i18n::tr(Msg::VersionCheckFailed, &[("err", &format!("{err:#}"))])
                );
            } else {
                println!(
                    "{}",
                    serde_json::json!({
                        "current": update::current_version(),
                        "latest": serde_json::Value::Null,
                        "update_available": serde_json::Value::Null,
                        "error": format!("{err:#}"),
                    })
                );
            }
            Ok(ExitCode::ERROR)
        }
    }
}
