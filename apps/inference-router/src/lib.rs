//! conveyor-inference-router — the workspace's OpenAI-compatible inference router.
//!
//! The wire contract is fixed by `contract/openapi.lock.json`, captured from the live service at
//! image `sha256:723671a9…` (29 paths, 36 schemas; BYO provider admin routes added 2026-12-17).
//! The lock is embedded and `--check-lock` builds the document from the router and compares it
//! to the lock, so a route or schema drift fails the check.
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
pub mod laya_gate;
pub mod laya_policy;
pub mod laya_worker;
pub mod ledger;
pub mod metering;
pub mod metrics;
pub mod paid_calls;
pub mod platform_model;
pub mod policy;
pub mod provider;
pub mod quality;
pub mod reads;
pub mod route_hint;
pub mod router;
pub mod routing;
pub mod scheduler;
pub mod serve;
pub mod state;
pub mod stream;
pub mod tenant_provider;
pub mod tiers;
pub mod write_queue;

/// The service name reported by `/` and the `service` log field.
pub const SERVICE_NAME: &str = "inference-router";
