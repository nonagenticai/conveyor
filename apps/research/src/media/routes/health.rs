//! The four health operations and the adapter listing.
//!
//! The four health answers do not touch the database: the reference's `/health` reports an empty
//! `services` object and `/health/ready` a bare `{"ready": true}` whatever the downstreams are
//! doing, and that is what the capture pins. `/api/search/sources` lists the enabled adapters and
//! probes each one's upstream; an adapter with no configured credential is not in the registry and
//! therefore not listed.

use axum::Json;
use axum::extract::State;

use crate::media::AppState;
use crate::media::models::{Health, Live, Ready, SourceStatus, Status};

pub async fn health() -> Json<Health> {
    Json(Health::healthy())
}

pub async fn health_ready() -> Json<Ready> {
    Json(Ready { ready: true })
}

pub async fn health_live() -> Json<Live> {
    Json(Live { alive: true })
}

pub async fn status() -> Json<Status> {
    Json(Status { status: "ok" })
}

/// One entry per enabled adapter, each with a fresh health probe. `[]` means no adapter has a
/// configured credential — not that the adapters are broken.
pub async fn search_sources(State(state): State<AppState>) -> Json<Vec<SourceStatus>> {
    Json(state.adapters.statuses().await)
}
