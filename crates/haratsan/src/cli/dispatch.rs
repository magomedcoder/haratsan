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
    let cli = parse_cli();
    if let Some(path) = &cli.config {
        unsafe { std::env::set_var("HARATSAN_CONFIG", path.as_os_str()) };
    }
    haratsan_core::i18n::init_from_env(cli.locale.as_deref());
    haratsan_core::panic_capture::install();
    let for_tui = cli.command.is_none() && !cli.plain;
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
    let format = cli.format;
    let model = cli.model.clone();
    if let Some(m) = model.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        haratsan_core::config::persist_llm_model(m)?;
    }
    let model = model.as_deref();
    let mode = cli
        .mode
        .as_deref()
        .map(str::parse)
        .transpose()
        .map_err(anyhow::Error::msg)?;
    let Some(command) = cli.command else {
        return commands::tui::cmd_tui(cli.path, cli.dry_run, cli.session, cli.plain, mode);
    };
    match command {
        Commands::Doctor { path } => commands::doctor::cmd_doctor(&path, format),
        Commands::Version { cached } => commands::version::cmd_version(format, cached),
        Commands::Update { check, force } => commands::update::cmd_update(format, check, force),
        Commands::Models { path } => commands::models::cmd_models(path),
        Commands::Providers { path } => commands::providers::cmd_providers(path),
        Commands::Ui(UiCommands::Init { path }) => commands::ui::cmd_ui_init(&path, format),
        Commands::Ui(UiCommands::Doctor { path }) => commands::ui::cmd_ui_doctor(&path, format),
        Commands::Completions { shell } => {
            print!("{}", haratsan_commands::completion_script(&shell));
            Ok(haratsan_core::error::ExitCode::OK)
        }
        Commands::Init { path } => {
            let mut ctx = haratsan_agent::open_context(&path, true, false, false, None, mode)?;
            match haratsan_commands::handle(&mut ctx, "init")? {
                Some(msg) => {
                    println!("{msg}");
                    Ok(haratsan_core::error::ExitCode::OK)
                }
                None => Ok(haratsan_core::error::ExitCode::ERROR),
            }
        }
        Commands::Workflow {
            path,
            file,
            dry_run,
        } => {
            let ctx = haratsan_agent::open_context(&path, dry_run, false, false, model, mode)?;
            let wf = haratsan_workflows::resolve_workflow(&file);
            let root = ctx.profile.root.clone();
            let result = haratsan_workflows::run_workflow(&root, &wf, dry_run, |prompt| {
                Ok(haratsan_agent::run_one_shot(
                    &ctx,
                    prompt,
                    haratsan_agent::RunOneShotOpts::resume(false),
                )?
                .final_text)
            })?;
            println!(
                "{}",
                haratsan_core::i18n::tr(
                    haratsan_core::i18n::Msg::WorkflowRunResult,
                    &[
                        ("name", &result.name),
                        ("ok", &result.steps_ok.to_string()),
                        ("fail", &result.steps_failed.to_string()),
                        ("log", &result.log),
                    ],
                )
            );
            if result.steps_failed > 0 {
                Ok(haratsan_core::error::ExitCode::ERROR)
            } else {
                Ok(haratsan_core::error::ExitCode::OK)
            }
        }
    }
}
