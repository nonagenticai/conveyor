//! `spec-ir` — build, check and report the deterministic spec IR.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use conveyor_spec_ir::{build, check_committed, write};

#[derive(Parser)]
#[command(
    name = "spec-ir",
    about = "Build, check and report the deterministic spec IR (v1)"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Build the IR and write it, or compare it with the committed file.
    Build {
        /// Directory of committed .feature files.
        #[arg(long, default_value = "proof/features")]
        features: PathBuf,
        /// The IR document to write or check.
        #[arg(long, default_value = "proof/generated/spec.ir.json")]
        out: PathBuf,
        /// Rebuild in memory and fail when the committed file differs; write nothing.
        #[arg(long)]
        check: bool,
    },
    /// Print the sources and scenarios of a fresh build.
    Report {
        /// Directory of committed .feature files.
        #[arg(long, default_value = "proof/features")]
        features: PathBuf,
        /// The IR document the report is measured against.
        #[arg(long, default_value = "proof/generated/spec.ir.json")]
        out: PathBuf,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match cli.command {
        Command::Build {
            features,
            out,
            check,
        } => build_command(&features, &out, check),
        Command::Report { features, out } => report_command(&features, &out),
    }
}

fn build_command(features: &Path, out: &Path, check: bool) -> ExitCode {
    let root = match std::env::current_dir() {
        Ok(root) => root,
        Err(error) => {
            eprintln!("spec-ir: {error}");
            return ExitCode::FAILURE;
        }
    };
    let ir = match build(features, &root) {
        Ok(ir) => ir,
        Err(error) => {
            eprintln!("spec-ir: {error}");
            return ExitCode::FAILURE;
        }
    };

    if !check {
        return match write(&ir, out) {
            Ok(()) => {
                println!("wrote {}", out.display());
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("spec-ir: {error}");
                ExitCode::FAILURE
            }
        };
    }

    let committed = match fs::read(out) {
        Ok(bytes) => bytes,
        Err(error) => {
            eprintln!("spec-ir: cannot read {}: {error}", out.display());
            return ExitCode::from(1);
        }
    };
    match check_committed(&ir, &committed) {
        Ok(()) => {
            println!("{} is up to date", out.display());
            ExitCode::SUCCESS
        }
        Err(_) => {
            eprintln!("{} differs from a fresh build", out.display());
            ExitCode::from(1)
        }
    }
}

fn report_command(features: &Path, out: &Path) -> ExitCode {
    let root = match std::env::current_dir() {
        Ok(root) => root,
        Err(error) => {
            eprintln!("spec-ir: {error}");
            return ExitCode::FAILURE;
        }
    };
    let ir = match build(features, &root) {
        Ok(ir) => ir,
        Err(error) => {
            eprintln!("spec-ir: {error}");
            return ExitCode::FAILURE;
        }
    };

    println!("ir_version {}", ir.ir_version);
    println!("sources {}", ir.sources.len());
    println!("scenarios {}", ir.scenarios.len());
    println!("output {}", out.display());
    for scenario in &ir.scenarios {
        println!("{} {} {}", scenario.verify, scenario.key, scenario.file);
    }
    ExitCode::SUCCESS
}
