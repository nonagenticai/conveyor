#![forbid(unsafe_code)]
//! The licensing service, in Rust: the served contract, the service and its database.
//!
//! The Rust service IS the contract now. The absorbed Python service's captured document was the
//! parity gate while the port was in progress; owner decision 2026-12-01 retired that lock, so the
//! served OpenAPI document (`--print-openapi`) is the surface and it may grow in this tree.
//!
//! The schema is still pinned: `migrations/0001_baseline.sql`, the live `licenses` database's
//! `pg_dump --schema-only`; `contract/schema-diff.sh` applies it to a throwaway Postgres 18.6 and
//! diffs the result against `contract/schema.lock.sql`.

pub mod auth;
pub mod billing;
pub mod commands;
pub mod config;
pub mod db;
pub mod error;
pub mod metrics;
pub mod router;
pub mod state;

/// The name the live service reports (and the captured `HealthResponse.service` carries).
pub const SERVICE_NAME: &str = "licensing-service";

/// The live service's defaults, reproduced when the environment does not override them.
pub const DEFAULT_VERSION: &str = "1.0.0";
pub const DEFAULT_ENVIRONMENT: &str = "production";
/// The container port the cluster Service targets.
pub const DEFAULT_PORT: u16 = 8544;
