use std::path::PathBuf;

use clap::{Parser, Subcommand};
use tm_core::doctor::run_doctor;
use tm_domain::{ErrorCode, TmError};
use tm_platform::{NativePlatform, Platform};
use tracing_subscriber::EnvFilter;

mod output;

use output::{VersionInfo, print_checks, print_version};

#[derive(Parser)]
#[command(name = "tm-app", version, about = "Local build & release manager")]
struct Cli {
    /// Increase log verbosity (logs go to stderr, never to stdout)
    #[arg(long, global = true)]
    verbose: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Print CLI, core and schema versions
    Version {
        /// Machine-readable output
        #[arg(long)]
        json: bool,
    },
    /// Check paths, settings and platform facts
    Doctor {
        /// Machine-readable output
        #[arg(long)]
        json: bool,
    },
}

fn main() {
    let cli = Cli::parse();
    let level = if cli.verbose { "debug" } else { "warn" };
    let _ = tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::new(level))
        .with_writer(std::io::stderr)
        .try_init();

    tracing::debug!(
        "tm-app {} on {}",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS
    );

    let code = match run(cli) {
        Ok(code) => code,
        Err(err) => {
            eprintln!("error: {err}");
            err.code()
        }
    };
    std::process::exit(code.as_i32());
}

fn settings_path() -> Result<PathBuf, TmError> {
    Ok(NativePlatform.config_dir()?.join("settings.json"))
}

fn run(cli: Cli) -> Result<ErrorCode, TmError> {
    match cli.command {
        Command::Version { json } => {
            let info = VersionInfo::current();
            if json {
                println!("{}", serde_json::to_string_pretty(&info).unwrap());
            } else {
                print_version(&info);
            }
            Ok(ErrorCode::Ok)
        }
        Command::Doctor { json } => {
            let report = run_doctor(&NativePlatform, &settings_path()?);
            if json {
                println!("{}", serde_json::to_string_pretty(&report).unwrap());
            } else {
                print_checks(&report);
            }
            Ok(if report.is_healthy() {
                ErrorCode::Ok
            } else {
                ErrorCode::DoctorUnhealthy
            })
        }
    }
}
