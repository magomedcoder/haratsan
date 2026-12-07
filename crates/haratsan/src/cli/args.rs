use clap::{Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum OutputFormat {
    Text,
    Json,
}

#[derive(Debug, Parser)]
#[command(
    name = "haratsan",
    version = env!("CARGO_PKG_VERSION"),
    about = "Console coding agent with a dedicated tests mode",
    subcommand_negates_reqs = true
)]
pub struct Cli {
    #[arg(long, global = true, default_value = "text")]
    pub format: OutputFormat,

    #[arg(long, global = true)]
    pub debug: bool,

    #[arg(long, global = true, value_name = "LOCALE")]
    pub locale: Option<String>,

    #[arg(long, global = true, value_name = "MODEL")]
    pub model: Option<String>,

    #[arg(short = 'c', long = "config", global = true, value_name = "PATH")]
    pub config: Option<PathBuf>,

    #[arg(long, global = true, value_name = "MODE")]
    pub mode: Option<String>,

    #[arg(short = 'w', value_name = "PATH")]
    pub path: Option<PathBuf>,

    #[arg(long)]
    pub dry_run: bool,

    #[arg(long = "session", value_name = "ID")]
    pub session: Option<String>,

    #[arg(long)]
    pub plain: bool,

    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    Doctor {
        path: PathBuf,
    },

    Version {
        #[arg(long, hide = true)]
        cached: bool,
    },

    Update {
        #[arg(long)]
        check: bool,
        #[arg(long)]
        force: bool,
    },

    Models {
        #[arg(value_name = "PATH")]
        path: Option<PathBuf>,
    },

    Providers {
        #[arg(value_name = "PATH")]
        path: Option<PathBuf>,
    },

    #[command(subcommand)]
    Ui(UiCommands),

    Completions {
        #[arg(value_name = "SHELL", default_value = "bash")]
        shell: String,
    },

    Init {
        path: PathBuf,
    },

    Workflow {
        path: PathBuf,

        #[arg(value_name = "FILE")]
        file: String,
        #[arg(long)]
        dry_run: bool,
    },
}

#[derive(Debug, Subcommand)]
pub enum UiCommands {
    Init { path: PathBuf },
    Doctor { path: PathBuf },
}
