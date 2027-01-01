use crate::cli::args::*;
use crate::cli::commands;
use crate::cli::helpers::{init_tracing, install_ctrlc};
use anyhow::Result;
use clap::{CommandFactory, FromArgMatches};
use haratsan_core::error::{ExitCode, exit_from_error};
use haratsan_core::i18n::{self, Msg};
use std::process::ExitCode as StdExitCode;

fn parse_cli() -> Cli {
    let early_locale = std::env::args()
        .skip(1)
        .zip(std::env::args().skip(2))
        .find_map(|(a, v)| (a == "--locale").then_some(v));
    haratsan_core::i18n::init_from_env(early_locale.as_deref());
    let mut cmd = Cli::command().about(i18n::t(Msg::CliAbout));
    let matches = cmd.get_matches_mut();
    Cli::from_arg_matches(&matches).unwrap_or_else(|e| e.exit())
}

pub fn run() -> StdExitCode {
    if let Some(code) = haratsan_agent::askpass_run_helper() {
        return code;
    }
    haratsan_core::tty::reset_sigpipe();
    let cli = parse_cli();
    haratsan_core::i18n::init_from_env(cli.locale.as_deref());
    if let Err(err) = haratsan_core::db::ensure() {
        eprintln!("{err:#}");
        return exit_from_error(&err).into();
    }
    let for_tui = cli.command.is_none() && !cli.plain;
    let acp = matches!(cli.command, Some(Commands::Acp));
    if acp {
        init_tracing(cli.debug, false);
        install_ctrlc();
        return match haratsan_server::run_acp() {
            Ok(()) => haratsan_core::error::ExitCode::OK.into(),
            Err(err) => {
                eprintln!("{err:#}");
                exit_from_error(&err).into()
            }
        };
    }
    init_tracing(cli.debug, for_tui);
    install_ctrlc();
    match run_cli(cli) {
        Ok(code) => code.into(),
        Err(err) => {
            eprintln!("{}{err:#}", i18n::t(Msg::ErrorPrefix));
            exit_from_error(&err).into()
        }
    }
}

fn run_cli(cli: Cli) -> Result<ExitCode> {
    if let Some(m) = cli
        .model
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        haratsan_core::config::persist_llm_model(m)?;
    }
    let mode = cli
        .mode
        .as_deref()
        .map(str::parse)
        .transpose()
        .map_err(anyhow::Error::msg)?;
    let Some(command) = cli.command else {
        return commands::tui::cmd_tui(
            cli.path,
            cli.dry_run,
            cli.session,
            cli.plain,
            mode,
            cli.server,
            cli.standalone,
        );
    };
    match command {
        Commands::Version { cached } => commands::version::cmd_version(cached),
        Commands::Update { check, force } => commands::update::cmd_update(check, force),
        Commands::Daemon {
            foreground,
            stop,
            status,
        } => commands::daemon::cmd_daemon(foreground, stop, status),
        Commands::Acp => commands::acp::cmd_acp(),
    }
}
