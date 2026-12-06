//! The five item operations.
//!
//! Every one of them looks the row up under `(id, tenant_id)` first and answers `404 Media item
//! not found` before doing anything else — the capture pins that message on all four subject
//! operations, and the related/transcript/score ones never reach their own logic without a row.

use axum::Json;
use axum::extract::{Path, Query, State};
use chrono::Utc;
use serde::Deserialize;
use uuid::Uuid;

use crate::media::db::items as store;
use crate::media::error::ApiError;
use crate::media::models::{MediaItem, Score, Transcript};
use crate::media::scoring;
use crate::media::tenant::Tenant;
use crate::media::{AppState, transcript};

#[derive(Debug, Deserialize)]
pub struct RelatedQuery {
    #[serde(default = "default_limit")]
    pub limit: i64,
}

fn default_limit() -> i64 {
    10
}

const NOT_FOUND: &str = "Media item not found";

async fn load(state: &AppState, item_id: &str, tenant: Tenant) -> Result<store::Row, ApiError> {
    let pool = state.pool()?;
    store::find(pool, item_id, tenant.0)
        .await
        .map_err(ApiError::from)?
        .ok_or_else(|| ApiError::not_found(NOT_FOUND))
}

/// `GET /api/items/{item_id}`
pub async fn get_item(
    State(state): State<AppState>,
    Tenant(tenant): Tenant,
    Path(item_id): Path<String>,
) -> Result<Json<MediaItem>, ApiError> {
    item_of(&state, &item_id, Tenant(tenant)).await
}

/// One item, as both the path route and its body-carrying twin answer it.
async fn item_of(
    state: &AppState,
    item_id: &str,
    tenant: Tenant,
) -> Result<Json<MediaItem>, ApiError> {
    Ok(Json(load(state, item_id, tenant).await?.into_response()))
}

/// `GET /api/items/{item_id}/related`
pub async fn get_related(
    State(state): State<AppState>,
    Tenant(tenant): Tenant,
    Path(item_id): Path<String>,
    Query(query): Query<RelatedQuery>,
) -> Result<Json<Vec<MediaItem>>, ApiError> {
    related_of(&state, &item_id, query.limit, tenant).await
}

/// The related items, as both routes answer them.
async fn related_of(
    state: &AppState,
    item_id: &str,
    limit: i64,
    tenant: Uuid,
) -> Result<Json<Vec<MediaItem>>, ApiError> {
    let subject = load(state, item_id, Tenant(tenant)).await?;
    let rows = store::related(state.pool()?, &subject, limit.clamp(1, 100), tenant)
        .await
        .map_err(ApiError::from)?;
    Ok(Json(
        rows.into_iter().map(store::Row::into_response).collect(),
    ))
}

/// `GET /api/items/{item_id}/transcript`
pub async fn get_transcript(
    State(state): State<AppState>,
    Tenant(tenant): Tenant,
    Path(item_id): Path<String>,
) -> Result<Json<Transcript>, ApiError> {
    transcript_of(&state, &item_id, Tenant(tenant)).await
}

/// The transcript, as both routes answer it.
async fn transcript_of(
    state: &AppState,
    item_id: &str,
    tenant: Tenant,
) -> Result<Json<Transcript>, ApiError> {
    let item = load(state, item_id, tenant).await?;
    let found = transcript::get(&item).await;
    Ok(Json(Transcript {
        item_id: item.id,
        transcript: found.transcript,
        // No fallback to the item's own language: the capture pins `null` for an item that has
        // `language: "en"` but no transcript, because the reference passes the service's answer
        // through untouched.
        language: found.language,
        source: found.source,
    }))
}

/// The body the three item twins carry: the id the path would have named.
///
/// `HandlerRef::External` has no path templating and a GET carries no body
/// (`crates/actions/src/integrations/external.rs:17-20`), so the conveyor's action engine can
/// only reach these reads as a POST with the id in the document — the `coding_jobs.get` shape.
#[derive(Debug, Deserialize)]
pub struct ItemLookup {
    /// The item id the GET twin would take from its path.
    pub item_id: String,
    /// The related read's limit; ignored by the other two twins. The app's default when absent.
    #[serde(default = "default_limit")]
    pub limit: i64,
}

/// `POST /api/items/lookup` — the twin of `GET /api/items/{item_id}`.
pub async fn lookup_item(
    State(state): State<AppState>,
    Tenant(tenant): Tenant,
    Json(body): Json<ItemLookup>,
) -> Result<Json<MediaItem>, ApiError> {
    item_of(&state, &body.item_id, Tenant(tenant)).await
}

/// `POST /api/items/related` — the twin of `GET /api/items/{item_id}/related`.
pub async fn lookup_related(
    State(state): State<AppState>,
    Tenant(tenant): Tenant,
    Json(body): Json<ItemLookup>,
) -> Result<Json<Vec<MediaItem>>, ApiError> {
    related_of(&state, &body.item_id, body.limit, tenant).await
}

/// `POST /api/items/transcript` — the twin of `GET /api/items/{item_id}/transcript`.
pub async fn lookup_transcript(
    State(state): State<AppState>,
    Tenant(tenant): Tenant,
    Json(body): Json<ItemLookup>,
) -> Result<Json<Transcript>, ApiError> {
    transcript_of(&state, &body.item_id, Tenant(tenant)).await
}

/// `GET /api/items/{item_id}/score` — never writes.
///
/// The reference returns the stored score when both columns are populated, and otherwise computes
/// one in memory. That asymmetry is the contract: a caller can read without mutating the row, and
/// must use `POST` to store a score.
pub async fn get_item_score(
    State(state): State<AppState>,
    Tenant(tenant): Tenant,
    Path(item_id): Path<String>,
) -> Result<Json<Score>, ApiError> {
    let item = load(&state, &item_id, Tenant(tenant)).await?;

    if let (Some(score), Some(components)) = (item.quality_score, item.quality_components.clone()) {
        return Ok(Json(Score {
            item_id: item.id,
            quality_score: score,
            components: match components.0 {
                serde_json::Value::Object(map) => map,
                _ => Default::default(),
            },
        }));
    }

    let (score, components) = scoring::score_item(&item, Utc::now());
    Ok(Json(Score {
        item_id: item.id,
        quality_score: score,
        components,
    }))
}

/// `POST /api/items/{item_id}/score` — recomputes **and persists**.
pub async fn score_item(
    State(state): State<AppState>,
    Tenant(tenant): Tenant,
    Path(item_id): Path<String>,
) -> Result<Json<Score>, ApiError> {
    let item = load(&state, &item_id, Tenant(tenant)).await?;
    let (score, components) = scoring::score_item(&item, Utc::now());
    store::set_score(state.pool()?, &item.id, tenant, score, &components)
        .await
        .map_err(ApiError::from)?;
    Ok(Json(Score {
        item_id: item.id,
        quality_score: score,
        components,
    }))
}
