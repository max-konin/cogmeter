//! The `cogmeter` binary: parses arguments, calls the library, prints.

use std::{
    path::{Path, PathBuf},
    process::ExitCode,
};

use clap::{Parser, Subcommand};
use cogmeter::{
    config::Config,
    report::{self, DiffOptions, RepoOptions},
};

#[derive(Debug, Parser)]
#[command(
    version,
    about = "Cognitive complexity that a code change adds, per function"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Score what <head> adds on top of its merge base with <base>.
    Diff {
        #[arg(default_value = "origin/main")]
        base: String,
        #[arg(default_value = "HEAD")]
        head: String,
        #[command(flatten)]
        common: DiffArgs,
        /// Policy file (default: cogmeter.toml at the top of the checkout, else built-in).
        #[arg(long)]
        config: Option<PathBuf>,
    },
    /// Score one diff under the defaults and each given policy.
    Compare {
        base: String,
        head: String,
        policies: Vec<PathBuf>,
        #[command(flatten)]
        common: DiffArgs,
    },
    /// The heaviest functions of the tracked files in a repo.
    Repo {
        #[arg(default_value = ".")]
        root: PathBuf,
        /// Git pathspecs to limit the files.
        pathspecs: Vec<String>,
        #[arg(long, default_value_t = 50)]
        top: usize,
        #[arg(long, default_value_t = 0.0)]
        min: f64,
        #[arg(long)]
        include_tests: bool,
        #[arg(long)]
        config: Option<PathBuf>,
    },
    /// Whole-file scores of the given files, relative to <root>.
    Files {
        root: PathBuf,
        #[arg(required = true)]
        files: Vec<String>,
        #[arg(long)]
        config: Option<PathBuf>,
    },
    /// Validate a policy file and print the effective policy.
    Config {
        /// Default: cogmeter.toml at the top of this checkout, else the built-in defaults.
        path: Option<PathBuf>,
    },
}

#[derive(Debug, clap::Args)]
struct DiffArgs {
    /// Git checkout to score (default: the current directory).
    #[arg(long, default_value = ".")]
    repo_root: PathBuf,
    /// Also score the test files (`tests` in the policy).
    #[arg(long)]
    include_tests: bool,
    /// PR number, echoed into the signals.
    #[arg(long)]
    pr: Option<String>,
    /// owner/name; with --head-sha turns on GitHub blob links.
    #[arg(long)]
    repo: Option<String>,
    #[arg(long)]
    head_sha: Option<String>,
}

impl DiffArgs {
    fn into_options(self, base: String, head: String) -> Result<DiffOptions, String> {
        Ok(DiffOptions {
            base,
            head,
            repo_root: report::repo_toplevel(&self.repo_root)?,
            include_tests: self.include_tests,
            pr: self.pr,
            repo: self.repo,
            head_sha: self.head_sha,
        })
    }
}

/// Where `cogmeter.toml` is looked up: the top of the checkout that holds `dir`,
/// so a run from a subfolder scores like a run from the root. `dir` itself when
/// it is not in a checkout.
fn policy_root(dir: &Path) -> PathBuf {
    report::repo_toplevel(dir).unwrap_or_else(|_| dir.to_path_buf())
}

fn run(command: Command) -> Result<String, String> {
    match command {
        Command::Diff {
            base,
            head,
            common,
            config,
        } => {
            let options = common.into_options(base, head)?;
            let config = Config::load(&options.repo_root, config.as_deref())?;

            Ok(report::diff(&options, &config)?.markdown + "\n")
        }
        Command::Compare {
            base,
            head,
            policies,
            common,
        } => report::compare(&common.into_options(base, head)?, &policies),
        Command::Repo {
            root,
            pathspecs,
            top,
            min,
            include_tests,
            config,
        } => {
            let config = Config::load(&policy_root(&root), config.as_deref())?;
            let options = RepoOptions {
                top,
                min,
                include_tests,
                pathspecs,
            };

            report::repo(&root, &options, &config)
        }
        Command::Files {
            root,
            files,
            config,
        } => {
            let config = Config::load(&policy_root(&root), config.as_deref())?;
            report::files(&root, &files, &config)
        }
        Command::Config { path } => {
            let config = Config::load(&policy_root(Path::new(".")), path.as_deref())?;
            toml::to_string(&config).map_err(|error| format!("cannot print config: {error}"))
        }
    }
}

fn main() -> ExitCode {
    match run(Cli::parse().command) {
        Ok(output) => {
            print!("{output}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("cogmeter: {message}");
            ExitCode::FAILURE
        }
    }
}
