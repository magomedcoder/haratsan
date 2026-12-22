use crate::update;
use anyhow::Result;
use haratsan_core::error::ExitCode;
use haratsan_core::i18n::{self, Msg};

pub(crate) fn cmd_version(cached: bool) -> Result<ExitCode> {
    let status = if cached {
        update::check_cached()
    } else {
        update::check()
    };
    match status {
        Ok(status) => {
            update::print_status(&status);
            Ok(ExitCode::OK)
        }
        Err(err) => {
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
            Ok(ExitCode::ERROR)
        }
    }
}
