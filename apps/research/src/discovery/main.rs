//! `conveyor-research-discovery`: the discovery service process.
//!
//! `--print-openapi` and `--check-lock` run before the environment is read and
//! never touch the network, so the contract check works in a bare workspace.

use std::process::ExitCode;

use clap::Parser;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

use conveyor_research::discovery::contract;
use conveyor_research::discovery::router::{self, AppState, Config, ROUTES};

#[derive(Debug, Parser)]
#[command(
    name = "conveyor-research-discovery",
    version,
    about = "Federated scholarly search across nine open sources."
)]
struct Cli {
    /// Print the served OpenAPI document as JSON to stdout and exit.
    #[arg(long, global = true)]
    print_openapi: bool,

    /// Exit non-zero when the served document drifts from the declared contract.
    #[arg(long, global = true)]
    check_lock: bool,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    if cli.print_openapi || cli.check_lock {
        return document(&cli);
    }
    match serve() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn document(cli: &Cli) -> ExitCode {
    let value = router::openapi();
    if cli.check_lock {
        match contract::check(&value, ROUTES) {
            Ok(()) => eprintln!("lock OK: {} operations", ROUTES.len()),
            Err(error) => {
                eprintln!("error: {error}");
                return ExitCode::FAILURE;
            }
        }
    }
    if cli.print_openapi {
        match serde_json::to_string_pretty(&value) {
            Ok(json) => println!("{json}"),
            Err(error) => {
                eprintln!("error: cannot serialise OpenAPI: {error}");
                return ExitCode::FAILURE;
            }
        }
    }
    ExitCode::SUCCESS
}

#[tokio::main]
async fn serve() -> Result<(), Box<dyn std::error::Error>> {
    init_tracing();
    let config = Config::from_env();
    let address = config.address();
    let state = AppState::new(config)
        .await
        .map_err(|error| -> Box<dyn std::error::Error> { error.into() })?;
    let app = router::build_app(state);

    let listener = tokio::net::TcpListener::bind(&address).await?;
    tracing::info!(%address, "conveyor-research-discovery ready");
    axum::serve(listener, app).await?;
    Ok(())
}

fn init_tracing() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::registry()
        .with(filter)
        .with(tracing_subscriber::fmt::layer())
        .init();
}
