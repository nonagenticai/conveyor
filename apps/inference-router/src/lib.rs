//! conveyor-inference-router — the workspace's OpenAI-compatible inference router.
//!
//! The wire contract is fixed by `contract/openapi.lock.json`, captured from the live service at
//! image `sha256:723671a9…` (26 paths, 35 schemas). The lock is embedded and **never regenerated
//! from this implementation**: `--check-lock` builds the document from the router and compares it
//! to the capture, so the check can fail for the reason it exists.
#![forbid(unsafe_code)]

pub mod admin_auth;
pub mod admin_policy;
pub mod auth;
pub mod billing;
pub mod catalog;
pub mod config;
pub mod contract;
pub mod db;
pub mod empty;
pub mod internal;
pub mod laya;
pub mod ledger;
pub mod metering;
pub mod metrics;
pub mod policy;
pub mod provider;
pub mod reads;
pub mod route_hint;
pub mod router;
pub mod routing;
pub mod scheduler;
pub mod state;
pub mod stream;
pub mod tenant_provider;
pub mod write_queue;

/// The service name reported by `/` and the `service` log field.
pub const SERVICE_NAME: &str = "inference-router";
