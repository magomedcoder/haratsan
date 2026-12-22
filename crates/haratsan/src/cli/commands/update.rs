use crate::update;
use anyhow::Result;
use haratsan_core::error::ExitCode;
use haratsan_core::i18n::{self, Msg};

pub(crate) fn cmd_update(check_only: bool, force: bool) -> Result<ExitCode> {
    if check_only {
        return crate::cli::commands::version::cmd_version(false);
    }

    match update::apply(force) {
        Ok(result) => {
            update::print_result(&result);
            Ok(ExitCode::OK)
        }
        Err(err) => {
            eprintln!(
                "{}",
                i18n::tr(Msg::VersionUpdateFailed, &[("err", &format!("{err:#}"))])
            );
            Ok(ExitCode::ERROR)
        }
    }
}
