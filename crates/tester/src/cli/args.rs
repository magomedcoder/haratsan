use clap::{Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum OutputFormat {
    Text,
    Json,
}

#[derive(Debug, Parser)]
#[command(
    name = "tester",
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
    #[command(subcommand)]
    Test(TestCommands),

    Agent {
        path: PathBuf,
        prompt: String,
        #[arg(long)]
        dry_run: bool,
        #[arg(long)]
        resume: bool,
        #[arg(long, default_value_t = true)]
        stream: bool,
        #[arg(long)]
        no_stream: bool,

        #[arg(long)]
        json: bool,
    },

    Chat {
        path: PathBuf,
        #[arg(long)]
        dry_run: bool,
        #[arg(long, default_value_t = true)]
        stream: bool,
        #[arg(long)]
        no_stream: bool,
    },

    Sessions {
        #[command(subcommand)]
        action: SessionsCmd,
    },

    Debug {
        path: PathBuf,
        #[arg(long)]
        bug: Option<String>,
        #[arg(long)]
        bug_file: Option<PathBuf>,
        #[arg(long)]
        stdin: bool,
        #[arg(long)]
        reproduce_only: bool,
        #[arg(long)]
        dry_run: bool,
        #[arg(long)]
        update: bool,
        #[arg(long, default_value = "unit")]
        kind: String,
        #[arg(long, default_value_t = 5)]
        max_items: usize,
    },

    Doctor {
        path: PathBuf,
    },

    Version,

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

    #[command(subcommand)]
    Security(SecurityCommands),

    #[command(subcommand)]
    Wiki(WikiCommands),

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
pub enum WikiCommands {
    Sync {
        path: PathBuf,
        #[arg(long)]
        url: Option<String>,
        #[arg(long = "wiki-path", value_name = "DIR")]
        wiki_path: Option<PathBuf>,
        #[arg(long, default_value_t = 500)]
        max_pages: usize,
    },

    Analyze {
        path: PathBuf,
        #[arg(long, default_value_t = true)]
        llm: bool,
        #[arg(long)]
        no_llm: bool,
    },

    Plan {
        path: PathBuf,
        #[arg(long)]
        version: Option<String>,
        #[arg(long)]
        max_items: Option<usize>,
    },

    Run {
        path: PathBuf,
        #[arg(long)]
        url: Option<String>,
        #[arg(long = "wiki-path", value_name = "DIR")]
        wiki_path: Option<PathBuf>,
        #[arg(long)]
        version: Option<String>,
        #[arg(long, default_value_t = 500)]
        max_pages: usize,
        #[arg(long)]
        max_items: Option<usize>,
        #[arg(long)]
        write: bool,
        #[arg(long = "run")]
        run_tests: bool,
    },
}

#[derive(Debug, Subcommand)]
pub enum SecurityCommands {
    Scan {
        path: PathBuf,
        #[arg(long)]
        deep: bool,
        #[arg(long)]
        fetch_advisories: bool,
        #[arg(long, default_value = "high")]
        fail_on: String,
        #[arg(long, value_enum, default_value_t = OutputFormat::Text)]
        format: OutputFormat,
        #[arg(long)]
        md: bool,
    },
    Explain {
        path: PathBuf,
        finding: String,
        #[arg(long)]
        deep: bool,
    },
    Patch {
        path: PathBuf,
        #[arg(long)]
        finding: String,
        #[arg(long)]
        apply: bool,
        #[arg(long, default_value_t = true)]
        dry_run: bool,
        #[arg(long)]
        no_dry_run: bool,
        #[arg(long)]
        deep: bool,
        #[arg(long)]
        llm: bool,
    },
}

#[derive(Debug, Subcommand)]
pub enum TestCommands {
    Scan {
        path: PathBuf,
    },

    Plan {
        path: PathBuf,
        #[arg(long, default_value = "all")]
        kind: String,
        #[arg(long)]
        base: Option<String>,
        #[arg(long)]
        bug: Option<String>,
        #[arg(long)]
        bug_file: Option<PathBuf>,
        #[arg(long)]
        append: bool,
        #[arg(long)]
        package: Option<String>,
        #[arg(long)]
        max_items: Option<usize>,
        #[arg(long)]
        coverage: Option<PathBuf>,
        #[arg(long)]
        show: bool,
        #[arg(long)]
        apply: bool,
    },

    Generate {
        path: PathBuf,
        #[arg(long, default_value = "all")]
        kind: String,
        #[arg(long)]
        write: bool,
        #[arg(long)]
        update: bool,
        #[arg(long)]
        base: Option<String>,
        #[arg(long)]
        bug: Option<String>,
        #[arg(long)]
        bug_file: Option<PathBuf>,
        #[arg(long)]
        append: bool,
        #[arg(long)]
        package: Option<String>,
    },

    Run {
        path: PathBuf,
        #[arg(long, default_value = "all")]
        kind: String,
        #[arg(long)]
        dry_run: bool,
        #[arg(long)]
        update: bool,
        #[arg(long)]
        base: Option<String>,
        #[arg(long)]
        bug: Option<String>,
        #[arg(long)]
        bug_file: Option<PathBuf>,
        #[arg(long)]
        append: bool,
        #[arg(long)]
        package: Option<String>,
    },

    Repair {
        path: PathBuf,
    },

    Eval {
        path: PathBuf,
        #[arg(long, default_value_t = 3)]
        max_symbols: usize,
        #[arg(long)]
        suite: bool,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Debug, Subcommand)]
pub enum SessionsCmd {
    List {
        #[arg(long, value_name = "PATH")]
        workspace: Option<PathBuf>,
    },
    Prune {
        #[arg(value_name = "ID")]
        id: Option<String>,
        #[arg(long)]
        all: bool,
        #[arg(long, value_name = "PATH")]
        workspace: Option<PathBuf>,
        #[arg(long, value_name = "DAYS")]
        older_than: Option<u64>,
    },
}

#[derive(Debug, Subcommand)]
pub enum UiCommands {
    Init { path: PathBuf },
    Doctor { path: PathBuf },
}
