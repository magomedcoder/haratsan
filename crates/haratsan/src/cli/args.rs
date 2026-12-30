use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(
    name = "haratsan",
    version = env!("CARGO_PKG_VERSION"),
    about = "Console coding agent with a dedicated tests mode",
    subcommand_negates_reqs = true
)]
pub struct Cli {
    #[arg(long, global = true)]
    pub debug: bool,

    #[arg(long, global = true, value_name = "LOCALE")]
    pub locale: Option<String>,

    #[arg(long, global = true, value_name = "MODEL")]
    pub model: Option<String>,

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

    #[arg(long, value_name = "URL", num_args = 0..=1, default_missing_value = "")]
    pub server: Option<String>,

    #[arg(long)]
    pub standalone: bool,

    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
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

    Daemon {
        #[arg(long)]
        foreground: bool,
        #[arg(long)]
        stop: bool,
        #[arg(long)]
        status: bool,
    },

    Acp,
}
