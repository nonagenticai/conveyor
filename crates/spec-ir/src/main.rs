//! `spec-ir` — build, check and report the deterministic spec IR.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use conveyor_spec_ir::{
    build, build_contracts, build_rules, check_committed, check_contracts_outputs, check_generated,
    check_rules_outputs, write, write_contracts_outputs, write_generated, write_rules_outputs,
};

#[derive(Parser)]
#[command(
    name = "spec-ir",
    about = "Build, check and report the deterministic spec IR (v2)"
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
        /// The per-repo vocabulary that types each step and binds each scenario.
        #[arg(long, default_value = "proof/vocabulary.toml")]
        vocabulary: PathBuf,
        /// Rebuild in memory and fail when the committed file differs; write nothing.
        #[arg(long)]
        check: bool,
    },
    /// Print one line per scenario and a totals line for a fresh build.
    Report {
        /// Directory of committed .feature files.
        #[arg(long, default_value = "proof/features")]
        features: PathBuf,
        /// The per-repo vocabulary that types each step and binds each scenario.
        #[arg(long, default_value = "proof/vocabulary.toml")]
        vocabulary: PathBuf,
    },
    /// Generate the Lean statements and their manifest, or check the committed files.
    EmitLean {
        /// Directory of committed .feature files.
        #[arg(long, default_value = "proof/features")]
        features: PathBuf,
        /// The generated Lean file to write or check.
        #[arg(long, default_value = "proof/generated/Spec.lean")]
        out: PathBuf,
        /// The generated manifest to write or check.
        #[arg(long, default_value = "proof/generated/manifest.json")]
        manifest: PathBuf,
        /// The per-repo vocabulary that types each step and binds each scenario.
        #[arg(long, default_value = "proof/vocabulary.toml")]
        vocabulary: PathBuf,
        /// Rebuild in memory and fail when a committed file differs; write nothing.
        #[arg(long)]
        check: bool,
    },
    /// Compile the acceptance contracts and Lean scenarios, or check the committed files.
    Contracts {
        /// Directory of committed AS-*.md service architecture documents.
        #[arg(long, default_value = "docs/plans/architecture/services")]
        services: PathBuf,
        /// Directory of acceptance step binding files (*.toml).
        #[arg(long, default_value = "proof/bindings")]
        bindings: PathBuf,
        /// The contracts document to write or check.
        #[arg(long, default_value = "proof/contracts/contracts.json")]
        out: PathBuf,
        /// The generated Lean scenarios file to write or check.
        #[arg(long, default_value = "proof/lean/Conveyor/Scenarios.lean")]
        lean_out: PathBuf,
        /// Rebuild in memory and fail when either committed file is absent or differs; write nothing.
        #[arg(long)]
        check: bool,
    },
    /// Compile the decision tables under proof/rules into Lean, runtime JSON, vectors and Python.
    Rules {
        /// Directory of authored decision tables (*.toml).
        #[arg(long, default_value = "proof/rules")]
        table_dir: PathBuf,
        /// Directory for the generated Lean rule modules (<Name>.lean).
        #[arg(long, default_value = "proof/lean/Conveyor/Rules")]
        lean_dir: PathBuf,
        /// Directory for the canonical runtime JSON and vectors (<name>.json, <name>.vectors.json).
        #[arg(long, default_value = "proof/rules")]
        data_dir: PathBuf,
        /// Directory for the generated pure-Python modules (<name>_rules.py).
        #[arg(long, default_value = "scripts/ci")]
        python_dir: PathBuf,
        /// Rebuild in memory and fail when any committed artefact is absent or differs; write nothing.
        #[arg(long, conflicts_with = "write")]
        check: bool,
        /// Write every generated artefact.
        #[arg(long, conflicts_with = "check")]
        write: bool,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match cli.command {
        Command::Build {
            features,
            out,
            vocabulary,
            check,
        } => build_command(&features, &out, &vocabulary, check),
        Command::Report {
            features,
            vocabulary,
        } => report_command(&features, &vocabulary),
        Command::EmitLean {
            features,
            out,
            manifest,
            vocabulary,
            check,
        } => emit_lean_command(&features, &out, &manifest, &vocabulary, check),
        Command::Contracts {
            services,
            bindings,
            out,
            lean_out,
            check,
        } => contracts_command(&services, &bindings, &out, &lean_out, check),
        Command::Rules {
            table_dir,
            lean_dir,
            data_dir,
            python_dir,
            check,
            write,
        } => rules_command(&table_dir, &lean_dir, &data_dir, &python_dir, check, write),
    }
}

fn rules_command(
    table_dir: &Path,
    lean_dir: &Path,
    data_dir: &Path,
    python_dir: &Path,
    check: bool,
    write: bool,
) -> ExitCode {
    if check == write {
        eprintln!("spec-ir: rules requires exactly one of --check or --write");
        return ExitCode::from(2);
    }
    let tables = match build_rules(table_dir) {
        Ok(tables) => tables,
        Err(error) => {
            eprintln!("spec-ir: {error}");
            return ExitCode::FAILURE;
        }
    };
    if check {
        return match check_rules_outputs(&tables, lean_dir, data_dir, python_dir) {
            Ok(()) => {
                println!(
                    "{} decision table(s) up to date in {}, {}, {}",
                    tables.len(),
                    lean_dir.display(),
                    data_dir.display(),
                    python_dir.display()
                );
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("spec-ir: {error}");
                ExitCode::from(1)
            }
        };
    }
    match write_rules_outputs(&tables, lean_dir, data_dir, python_dir) {
        Ok(()) => {
            for table in &tables {
                println!(
                    "wrote rules `{}` ({} input(s), {} rule(s), {} outcome(s))",
                    table.name,
                    table.inputs.len(),
                    table.rules.len(),
                    table.outcomes.len()
                );
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("spec-ir: {error}");
            ExitCode::FAILURE
        }
    }
}

fn contracts_command(
    services: &Path,
    bindings: &Path,
    out: &Path,
    lean_out: &Path,
    check: bool,
) -> ExitCode {
    let root = match std::env::current_dir() {
        Ok(root) => root,
        Err(error) => {
            eprintln!("spec-ir: {error}");
            return ExitCode::FAILURE;
        }
    };
    let document = match build_contracts(services, bindings, &root) {
        Ok(document) => document,
        Err(error) => {
            eprintln!("spec-ir: {error}");
            return ExitCode::FAILURE;
        }
    };

    if check {
        return match check_contracts_outputs(&document, out, lean_out) {
            Ok(()) => {
                println!(
                    "{} and {} are up to date",
                    out.display(),
                    lean_out.display()
                );
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("spec-ir: {error}");
                ExitCode::from(1)
            }
        };
    }

    match write_contracts_outputs(&document, out, lean_out) {
        Ok(()) => {
            println!(
                "wrote {} ({} contract(s), {} gap(s))",
                out.display(),
                document.contracts.len(),
                document.gaps.len()
            );
            println!("wrote {}", lean_out.display());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("spec-ir: {error}");
            ExitCode::FAILURE
        }
    }
}

fn build_command(features: &Path, out: &Path, vocabulary: &Path, check: bool) -> ExitCode {
    let root = match std::env::current_dir() {
        Ok(root) => root,
        Err(error) => {
            eprintln!("spec-ir: {error}");
            return ExitCode::FAILURE;
        }
    };
    let ir = match build(features, &root, vocabulary) {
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

fn emit_lean_command(
    features: &Path,
    out: &Path,
    manifest: &Path,
    vocabulary: &Path,
    check: bool,
) -> ExitCode {
    let root = match std::env::current_dir() {
        Ok(root) => root,
        Err(error) => {
            eprintln!("spec-ir: {error}");
            return ExitCode::FAILURE;
        }
    };
    let ir = match build(features, &root, vocabulary) {
        Ok(ir) => ir,
        Err(error) => {
            eprintln!("spec-ir: {error}");
            return ExitCode::FAILURE;
        }
    };
    let extracted = Path::new("proof/extracted/ProofCore.lean");

    if check {
        return match check_generated(&ir, out, manifest, extracted) {
            Ok(()) => {
                println!(
                    "{} and {} are up to date",
                    out.display(),
                    manifest.display()
                );
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("spec-ir: {error}");
                ExitCode::from(1)
            }
        };
    }

    match write_generated(&ir, out, manifest, extracted) {
        Ok(()) => {
            println!("wrote {}", out.display());
            println!("wrote {}", manifest.display());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("spec-ir: {error}");
            ExitCode::FAILURE
        }
    }
}

fn report_command(features: &Path, vocabulary: &Path) -> ExitCode {
    let root = match std::env::current_dir() {
        Ok(root) => root,
        Err(error) => {
            eprintln!("spec-ir: {error}");
            return ExitCode::FAILURE;
        }
    };
    let ir = match build(features, &root, vocabulary) {
        Ok(ir) => ir,
        Err(error) => {
            eprintln!("spec-ir: {error}");
            return ExitCode::FAILURE;
        }
    };

    let mut formal = 0usize;
    let mut steps_mapped = 0usize;
    let mut steps_total = 0usize;
    for scenario in &ir.scenarios {
        let mapped = scenario
            .steps
            .iter()
            .filter(|step| step.action.is_some())
            .count();
        steps_mapped += mapped;
        steps_total += scenario.steps.len();
        if scenario.formal {
            formal += 1;
        }
        let link = scenario
            .obligation
            .as_ref()
            .map_or("none", |obligation| obligation.link.backend.as_str());
        println!(
            "{} formal={} mapped={mapped}/{} link={link}",
            scenario.verify,
            scenario.formal,
            scenario.steps.len()
        );
    }
    let executed_only = ir.scenarios.len() - formal;
    println!(
        "totals scenarios={} formal={formal} executed_only={executed_only} steps_mapped={steps_mapped}/{steps_total}",
        ir.scenarios.len()
    );
    ExitCode::SUCCESS
}
