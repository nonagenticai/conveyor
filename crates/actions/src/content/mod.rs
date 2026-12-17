//! CONTENT WP1 (conveyor#2941) — the channel-neutral content contract.
//!
//! The content core stores its records as tenant-scoped, versioned conveyor documents. This module
//! holds the evidence ledger, corrections and benchmark/leaderboard actions; the page-spec `/2`
//! hook lives beside W1 in `crate::site::page_spec`.
//!
//! - `evidence`: `content.evidence_ingest` and `content.evidence_revise` over pinned committed
//!   sources and `content.architecture_audit/1` corrections.
//! - `benchmarks`: pure `content.benchmark_record` normalisation and
//!   `content.leaderboard_snapshot`.

pub mod benchmarks;
pub mod evidence;
