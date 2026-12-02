use crate::cli::args::*;
use crate::cli::commands;
use crate::cli::helpers::{init_tracing, install_ctrlc};
use anyhow::Result;
use clap::{CommandFactory, FromArgMatches};
use std::process::ExitCode as StdExitCode;
use tester_core::error::{ExitCode, exit_from_error};
use tester_core::i18n::{self, Msg};

fn parse_cli() -> Cli {
    let early_locale = std::env::args()
        .skip(1)
        .zip(std::env::args().skip(2))
        .find_map(|(a, v)| (a == "--locale").then_some(v));
    tester_core::i18n::init_from_env(early_locale.as_deref());
    let mut cmd = Cli::command().about(i18n::t(Msg::CliAbout));
    let matches = cmd.get_matches_mut();
    Cli::from_arg_matches(&matches).unwrap_or_else(|e| e.exit())
}

pub fn run() -> StdExitCode {
    if let Some(code) = tester_agent::askpass_run_helper() {
        return code;
    }
    let cli = parse_cli();
    if let Some(path) = &cli.config {
        unsafe { std::env::set_var("TESTER_CONFIG", path.as_os_str()) };
    }
    tester_core::i18n::init_from_env(cli.locale.as_deref());
    tester_core::panic_capture::install();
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
        tester_core::config::persist_llm_model(m)?;
    }
    let model = model.as_deref();
    let mode = cli
        .mode
        .as_deref()
        .map(str::parse)
        .transpose()
        .map_err(anyhow::Error::msg)?;
    let Some(command) = cli.command else {
        return commands::agent::cmd_tui(cli.path, cli.dry_run, cli.session, cli.plain, mode);
    };
    match command {
        Commands::Test(cmd) => commands::test::dispatch_test(cmd, format, model),
        Commands::Agent {
            path,
            prompt,
            dry_run,
            resume,
            stream,
            no_stream,
            json,
        } => commands::agent::cmd_agent(
            &path,
            &prompt,
            dry_run,
            resume,
            stream && !no_stream,
            model,
            mode,
            json,
        ),
        Commands::Chat {
            path,
            dry_run,
            stream,
            no_stream,
        } => commands::agent::cmd_chat(&path, dry_run, stream && !no_stream, model, mode),
        Commands::Sessions { action } => commands::sessions::cmd_sessions(action),
        Commands::Debug {
            path,
            bug,
            bug_file,
            stdin,
            reproduce_only,
            dry_run,
            update,
            kind,
            max_items,
        } => commands::debug::cmd_debug(
            &path,
            bug,
            bug_file.as_deref(),
            stdin,
            reproduce_only,
            dry_run,
            update,
            &kind,
            max_items,
            format,
            model,
        ),
        Commands::Doctor { path } => commands::doctor::cmd_doctor(&path, format),
        Commands::Version => commands::version::cmd_version(format),
        Commands::Models { path } => commands::models::cmd_models(path),
        Commands::Providers { path } => commands::providers::cmd_providers(path),
        Commands::Ui(UiCommands::Init { path }) => commands::ui::cmd_ui_init(&path, format),
        Commands::Ui(UiCommands::Doctor { path }) => commands::ui::cmd_ui_doctor(&path, format),
        Commands::Security(cmd) => commands::security::dispatch_security(cmd, model),
        Commands::Wiki(cmd) => commands::wiki::dispatch_wiki(cmd, format, model),
        Commands::Completions { shell } => {
            print!("{}", tester_commands::completion_script(&shell));
            Ok(tester_core::error::ExitCode::OK)
        }
        Commands::Init { path } => {
            let ctx = crate::cli::helpers::build_agent_ctx_mode(&path, true, false, None, mode)?;
            let mut ctx = ctx;
            match tester_commands::handle(&mut ctx, "init")? {
                Some(msg) => {
                    println!("{msg}");
                    Ok(tester_core::error::ExitCode::OK)
                }
                None => Ok(tester_core::error::ExitCode::ERROR),
            }
        }
        Commands::Workflow {
            path,
            file,
            dry_run,
        } => {
            let ctx =
                crate::cli::helpers::build_agent_ctx_mode(&path, dry_run, false, model, mode)?;
            let wf = tester_workflows::resolve_workflow(&file);
            let root = ctx.profile.root.clone();
            let result = tester_workflows::run_workflow(&root, &wf, dry_run, |prompt| {
                Ok(tester_agent::run_one_shot(&ctx, prompt, false)?.final_text)
            })?;
            println!(
                "{}",
                tester_core::i18n::tr(
                    tester_core::i18n::Msg::WorkflowRunResult,
                    &[
                        ("name", &result.name),
                        ("ok", &result.steps_ok.to_string()),
                        ("fail", &result.steps_failed.to_string()),
                        ("log", &result.log),
                    ],
                )
            );
            if result.steps_failed > 0 {
                Ok(tester_core::error::ExitCode::ERROR)
            } else {
                Ok(tester_core::error::ExitCode::OK)
            }
        }
    }
}
