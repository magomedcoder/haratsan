use anyhow::Result;
use haratsan_core::error::ExitCode;
use haratsan_core::i18n::{self, Msg};

pub(crate) fn cmd_daemon(foreground: bool, stop: bool, status: bool) -> Result<ExitCode> {
    if stop {
        haratsan_server::stop_background()?;
        println!("{}", i18n::t(Msg::DaemonStopped));
        return Ok(ExitCode::OK);
    }
    if status {
        match haratsan_server::status()? {
            Some(info) => {
                println!(
                    "{}",
                    i18n::tr(
                        Msg::DaemonStatus,
                        &[
                            ("pid", &info.pid.to_string()),
                            ("http", &info.http),
                            ("socket", info.socket.as_deref().unwrap_or("-"),),
                        ],
                    )
                );
            }
            None => println!("{}", i18n::t(Msg::DaemonNotRunning)),
        }
        return Ok(ExitCode::OK);
    }
    if foreground {
        haratsan_server::run_foreground()?;
        return Ok(ExitCode::OK);
    }
    let info = haratsan_server::start_background()?;
    println!(
        "{}",
        i18n::tr(
            Msg::DaemonStarted,
            &[("http", &info.http), ("pid", &info.pid.to_string())],
        )
    );
    Ok(ExitCode::OK)
}
