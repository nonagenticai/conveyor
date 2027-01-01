#![forbid(unsafe_code)]
//! Binary entry point: `serve`, plus `--print-openapi` / `--check-lock`.
//!
//! The document flags run BEFORE configuration is read and never touch a database: `--check-lock`
//! must be runnable in a bare workspace (and in CI) with no environment at all.

use std::process::ExitCode;
use std::sync::Arc;

use clap::{Parser, Subcommand};
use conveyor_inference_router::SERVICE_NAME;
use conveyor_inference_router::catalog::Catalog;
use conveyor_inference_router::config::{Config, LayaMode, RouteHintMode};
use conveyor_inference_router::contract;
use conveyor_inference_router::db;
use conveyor_inference_router::router::{self, ROUTES};
use conveyor_inference_router::routing::RouterService;
use conveyor_inference_router::state::{AppDeps, AppState};
use conveyor_inference_router::write_queue::{
    DEFAULT_WRITE_QUEUE_CAPACITY, SHUTDOWN_DRAIN_TIMEOUT, TelemetryWriter,
};

#[derive(Debug, Parser)]
#[command(
    name = "conveyor-inference-router",
    version,
    about = "OpenAI-compatible inference router: the captured contract, provider routing and the inference ledger."
)]
struct Cli {
    /// Print the served OpenAPI document as JSON to stdout and exit.
    #[arg(long, global = true)]
    print_openapi: bool,

    /// Exit non-zero when the served routes or document drift from the captured contract.
    #[arg(long, global = true)]
    check_lock: bool,

    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Serve HTTP. Never migrates implicitly.
    Serve,
    /// Apply the embedded migrations to a fresh database.
    Migrate {
        /// Stamp `_sqlx_migrations` on a database already at the Python service's alembic head;
        /// runs no DDL, and refuses a database that is not at that head.
        #[arg(long)]
        baseline: bool,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    if cli.print_openapi || cli.check_lock {
        return document(&cli);
    }
    match cli.command.unwrap_or(Command::Serve) {
        Command::Serve => serve(),
        Command::Migrate { baseline } => migrate(baseline),
    }
}

fn document(cli: &Cli) -> ExitCode {
    let value = match serde_json::to_value(router::openapi()) {
        Ok(value) => value,
        Err(error) => {
            eprintln!("error: cannot serialise OpenAPI: {error}");
            return ExitCode::FAILURE;
        }
    };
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

fn serve() -> ExitCode {
    match serve_inner() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            // Also to stderr, not only tracing: a startup refusal must be visible even when the
            // log subscriber is not configured.
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

#[tokio::main]
async fn serve_inner() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::from_env()?;
    // The service cannot serve without its own database. Refuse at startup, not at the first
    // request; the pool this guard protects is opened immediately below.
    let database_url = config.database_url()?.to_owned();
    conveyor_platform::telemetry::init(SERVICE_NAME);

    // The catalog is deployment config and its refusals are part of the contract: an ambiguous
    // alias or a missing owner-hardware credential fails the boot, exactly as it does live.
    let catalog = Catalog::load(&config.providers_config_path)?;
    // The enabled catalog is the bounded `provider` label set. Collect it before the catalog moves
    // into the router service: the metrics pre-seed needs it before the scrape listener starts.
    let provider_names: Vec<String> = catalog
        .enabled()
        .map(|provider| provider.name.clone())
        .collect();
    let router_service = RouterService::from_config(catalog, &config)?;
    if config.catalog_reload_seconds > 0.0 {
        router_service.spawn_catalog_poller(
            config.providers_config_path.clone(),
            std::time::Duration::from_secs_f64(config.catalog_reload_seconds),
        );
        tracing::info!(
            interval_s = config.catalog_reload_seconds,
            "provider catalog hot reload armed"
        );
    }
    let pool = db::connect(&database_url, 5).await?;
    let sealer = if config.secret_kek.is_none() {
        tracing::warn!("INFERENCE_ROUTER_SECRET_KEK is unset; BYO provider writes will be refused");
        None
    } else {
        match conveyor_inference_router::tenant_provider::Sealer::from_config(&config) {
            Ok(sealer) => sealer,
            Err(error) => {
                tracing::error!(
                    %error,
                    "INFERENCE_ROUTER_SECRET_KEK ring is not a valid base64 32-byte key set; BYO provider writes will be refused"
                );
                None
            }
        }
    };
    // The operator's paid-model selections, before the first request. A read that fails here is
    // retried by the poller; the catalog's own providers serve meanwhile.
    if let Err(error) =
        conveyor_inference_router::platform_model::refresh(&router_service, &pool, sealer.as_ref())
            .await
    {
        tracing::error!(%error, "platform model selections not loaded at boot");
    }
    conveyor_inference_router::platform_model::spawn_poller(
        router_service.clone(),
        pool.clone(),
        sealer.clone(),
    );
    let slot_wait = std::time::Duration::from_secs_f64(config.provider_slot_wait_seconds);
    let tenant_providers = std::sync::Arc::new(
        conveyor_inference_router::tenant_provider::TenantProviderStore::new(
            Some(pool.clone()),
            sealer,
            std::time::Duration::from_secs_f64(config.policy_cache_ttl_seconds),
            slot_wait,
        ),
    );
    tokio::spawn(std::sync::Arc::clone(&tenant_providers).run_epoch_poller(
        std::time::Duration::from_secs_f64(config.policy_epoch_poll_seconds),
    ));
    let router_service =
        router_service.with_tenant_providers(std::sync::Arc::clone(&tenant_providers));
    // The policy store polls `policy_epoch` and clears its cache when it moves; no LISTEN/NOTIFY
    // (the database is reached through a transaction-pooling pgbouncer).
    let policy = std::sync::Arc::new(conveyor_inference_router::policy::PolicyStore::new(
        Some(pool.clone()),
        std::time::Duration::from_secs_f64(config.policy_cache_ttl_seconds),
    ));
    tokio::spawn(std::sync::Arc::clone(&policy).run_epoch_poller(
        std::time::Duration::from_secs_f64(config.policy_epoch_poll_seconds),
    ));
    // The Laya policy cache is preloaded from the audited table before serving; the periodic
    // updater refreshes it whenever it stores a new version.
    let laya_policy_cache =
        Arc::new(conveyor_inference_router::laya_policy::LayaPolicyCache::new());
    match conveyor_inference_router::laya_policy::load_policy_snapshot(&pool).await {
        Ok(snapshot) => laya_policy_cache.replace_snapshot(snapshot),
        Err(error) => tracing::warn!(
            %error,
            "laya policy cache preload failed; the gate stays empty until the updater refreshes it"
        ),
    }
    if config.route_hint_mode == RouteHintMode::Enforce {
        tracing::warn!(
            "INFERENCE_ROUTER_ROUTE_HINT=enforce is record-only; prompt length does not reroute"
        );
    }
    tracing::info!(
        environment = %config.environment,
        providers = %config.providers_config_path.display(),
        docs = config.docs_enabled,
        policy = ?config.policy_mode,
        budget_gate = ?config.budget_gate_mode,
        paid_addon_required = config.paid_addon_required,
        chain_deadline_s = config.chain_deadline_seconds,
        chain_min_hop_s = config.chain_min_hop_seconds,
        "serving"
    );
    // The Laya shadow is observation-only; a shadow armed without its licence token is a
    // misconfigured observation, not an inference failure, so it is named at boot and skipped
    // per request rather than refusing to serve. In enforce mode the synchronous gate falls back
    // to the normal route when the token is absent.
    match (config.laya_mode, config.laya_licence_token.is_some()) {
        (LayaMode::Shadow, false) => tracing::warn!(
            "laya shadow is on but INFERENCE_ROUTER_LAYA_LICENCE_TOKEN is absent; every observation is skipped"
        ),
        (LayaMode::Shadow, true) => tracing::info!(model = %config.laya_model, "laya shadow armed"),
        (LayaMode::Enforce, false) => tracing::warn!(
            "laya enforce is on but INFERENCE_ROUTER_LAYA_LICENCE_TOKEN is absent; every gate call falls back"
        ),
        (LayaMode::Enforce, true) => {
            tracing::info!(model = %config.laya_model, "laya enforce armed")
        }
        (LayaMode::Off, _) => tracing::info!("laya shadow off"),
    }
    if config.laya_mode != LayaMode::Off && config.vllm_licence_token.is_none() {
        tracing::warn!(
            "INFERENCE_ROUTER_VLLM_LICENCE_TOKEN is absent; the Laya judge worker skips pending samples"
        );
    }
    // The budget gate makes no call at all when the mode is off; otherwise it is one POST with a
    // hard total timeout and no retries.
    let budget: std::sync::Arc<dyn conveyor_inference_router::billing::BudgetGate> =
        match config.budget_gate_mode {
            conveyor_inference_router::config::GateMode::Off => {
                std::sync::Arc::new(conveyor_inference_router::billing::AllowAllGate)
            }
            mode => std::sync::Arc::new(
                conveyor_inference_router::billing::HttpBudgetGate::new(
                    config.budget_gate_billing_base_url.clone(),
                    std::time::Duration::from_secs_f64(config.budget_gate_timeout_seconds),
                    config.budget_gate_reserve_ttl_seconds,
                    mode,
                )?
                .with_breaker(
                    config.budget_gate_breaker_threshold,
                    std::time::Duration::from_secs_f64(config.budget_gate_breaker_cooldown_seconds),
                ),
            ),
        };
    // The cost sink is a stated degradation when no URL is configured, never a silent no-op.
    let cost: std::sync::Arc<dyn conveyor_inference_router::metering::CostSink> = match (
        &config.metering_redis_url,
        config.metering_costs_enabled,
    ) {
        (Some(url), true) => match conveyor_inference_router::metering::RedisCostSink::connect(
            url,
            config.metering_costs_stream.clone(),
        )
        .await
        {
            Ok(sink) => std::sync::Arc::new(sink),
            Err(error) => {
                // `connect` is lazy, so this arm is a malformed URL/config error. A Redis that is
                // merely down at boot keeps the real sink, which reconnects on the next emit.
                tracing::warn!(%error, "metering is configured but the Redis URL is invalid; cost events are dropped");
                std::sync::Arc::new(conveyor_inference_router::metering::NoopCostSink)
            }
        },
        _ => {
            tracing::info!(
                "metering off: no INFERENCE_ROUTER_METERING_REDIS_URL or costs disabled"
            );
            std::sync::Arc::new(conveyor_inference_router::metering::NoopCostSink)
        }
    };
    // The non-streaming telemetry writer starts only after the pool and the cost sink exist: it
    // owns cloned handles to both and never touches AppState. Its bounded queue keeps a slow
    // database or Redis off the request path.
    let writer = Arc::new(TelemetryWriter::spawn(
        Some(pool.clone()),
        Arc::clone(&cost),
        DEFAULT_WRITE_QUEUE_CAPACITY,
    ));
    // The scrape listener is a dedicated port: the API listener's document is the captured
    // contract, so `/metrics` must never appear there. A bind failure fails the boot.
    if config.metrics_port != 0 {
        let address =
            std::net::SocketAddr::from((std::net::Ipv4Addr::UNSPECIFIED, config.metrics_port));
        let metrics_listener = tokio::net::TcpListener::bind(address).await?;
        // Every family exists at zero from the first scrape: absent and zero must never look alike.
        conveyor_inference_router::metrics::preseed(&provider_names);
        let metrics_router = conveyor_inference_router::metrics::router();
        tracing::info!(port = config.metrics_port, "serving /metrics");
        tokio::spawn(async move {
            if let Err(error) = axum::serve(metrics_listener, metrics_router).await {
                tracing::error!(%error, "metrics listener stopped");
            }
        });
    }
    // The budget gate and the cost sink are wired to their real implementations by the slices
    // that add them; until then the defaults are explicit rather than absent.
    let worker_pool = pool.clone();
    let worker_config = config.clone();
    let deps = AppDeps {
        ledger: Some(pool),
        policy,
        budget,
        cost,
        laya: std::sync::Arc::new(conveyor_inference_router::laya::LayaClient::from_config(
            &config,
        )),
        laya_policy: Arc::clone(&laya_policy_cache),
        writer: Some(Arc::clone(&writer)),
    };
    let state = AppState::with_deps(config, router_service, deps);
    let laya_workers = conveyor_inference_router::laya_worker::spawn_laya_workers(
        worker_pool,
        laya_policy_cache,
        worker_config,
    );
    let laya_cancel = laya_workers.cancel_handle();
    let stream_tasks = state.stream_tasks();
    let paid_shutdown_drain = state.config().paid_shutdown_drain;
    let listener = tokio::net::TcpListener::bind(state.config().bind).await?;
    // Connect info is what /api/whoami rate-limits on: the CLIENT HOST, never the token.
    // SIGTERM cancels the Laya background loops IMMEDIATELY, concurrently with the HTTP server's
    // graceful drain: long in-flight streams must not delay judge/updater/retention shutdown or
    // leave their leases held.
    let serve_result = conveyor_inference_router::serve::serve(
        listener,
        state,
        async move {
            shutdown_signal().await;
            laya_cancel.cancel();
        },
        paid_shutdown_drain,
    )
    .await;
    // Stop the Laya background loops and let them release their leases before the pool drains.
    let laya_clean = laya_workers.shutdown(SHUTDOWN_DRAIN_TIMEOUT).await;
    tracing::info!(clean = laya_clean, "laya workers shutdown complete");
    // Wait for in-flight stream ledger finalisation before the runtime exits: a stream can finish
    // normally (HTTP 200, message_stop) while its detached finaliser is still inserting the row.
    if stream_tasks.wait_idle(SHUTDOWN_DRAIN_TIMEOUT).await {
        tracing::info!("stream finalisation drained on shutdown");
    } else {
        tracing::warn!(
            pending = stream_tasks.pending(),
            "stream finalisation drain timed out on shutdown"
        );
    }
    // Drain queued telemetry for a bounded window, then account for whatever could not be written.
    let report = writer.shutdown(SHUTDOWN_DRAIN_TIMEOUT).await;
    tracing::info!(
        drained = report.drained,
        dropped = report.dropped,
        "telemetry writer shutdown complete"
    );
    serve_result?;
    Ok(())
}

/// Resolve when the process receives Ctrl-C or SIGTERM, so `axum::serve` stops accepting requests
/// and the writer can drain its queued telemetry before the binary exits.
async fn shutdown_signal() {
    let ctrl_c = async {
        if let Err(error) = tokio::signal::ctrl_c().await {
            tracing::warn!(%error, "failed to install Ctrl-C handler");
            std::future::pending::<()>().await;
        }
    };
    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(error) => {
                tracing::warn!(%error, "failed to install SIGTERM handler");
                std::future::pending::<()>().await;
            }
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        _ = ctrl_c => {}
        _ = terminate => {}
    }
}

fn migrate(baseline: bool) -> ExitCode {
    match migrate_inner(baseline) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

#[tokio::main]
async fn migrate_inner(baseline: bool) -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::from_env()?;
    let url = config.database_url()?.to_owned();
    let pool = db::connect(&url, 5).await?;
    if baseline {
        let stamped = db::baseline(&pool).await?;
        eprintln!(
            "baseline OK: {stamped} migration(s) stamped at {}",
            db::ALEMBIC_HEAD
        );
    } else {
        db::migrate(&pool).await?;
        eprintln!(
            "migrate OK: {} migration(s) embedded",
            db::MIGRATOR.iter().count()
        );
    }
    Ok(())
}
