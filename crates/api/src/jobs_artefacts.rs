//! The human read path for a job's artefacts: `GET /api/jobs/{job_id}/artefacts` and
//! `GET /api/jobs/{job_id}/artefacts/{name}`.
//!
//! A media executor job stores its outputs as `runner_artefact` rows whose bytes live in
//! conveyor's own object store under `object_key`. The pod-side routes in
//! [`crate::job_routes`] are for the pod, not for a browser: they speak a short-lived job token.
//! The human catalogue (`artifacts.list`) is the *document* catalogue, not a job's outputs. These
//! two routes are the missing read path, and nothing else: no new action, no registry change and
//! no schema change.
//!
//! # Contract
//!
//! | route | answer |
//! |---|---|
//! | `GET /api/jobs/{job_id}/artefacts` | `200` JSON array of `{name, content_type, bytes, sha256}` for the job's latest `runner_run.attempt`; `[]` for a known job that produced none; `404` for an unknown job in the tenant |
//! | `GET /api/jobs/{job_id}/artefacts/{name}` | `200` with the row's stored bytes (`Content-Type` = the row's `content_type`), `ETag: "<sha256>"`, `Cache-Control: private, no-cache`; `304` on a matching `If-None-Match`; `404` for an unknown job or an unknown artefact name; `503` when object storage is unconfigured |
//!
//! **Tenant scoped, always.** Both routes take the human extractors [`Caller`] and
//! [`RequireLicence`] (the same pair [`crate::models::render_model`] takes) and every store read
//! runs through `begin_scoped` / tenant-scoped store functions, so a caller can never see another
//! tenant's job, attempt or artefact.
//!
//! **The hash is the ETag.** `runner_artefact.sha256` was computed by conveyor from the bytes it
//! received on upload, so it is both the validator and the identity of the object: a second view
//! of the same artefact is a `304` and no object-store read.
//!
//! # Served-spec consequence
//!
//! These are `#[utoipa::path]` operations, so the served OpenAPI document gains two paths and
//! `served-spec.lock.json` must be regenerated:
//! `cargo run -q -p conveyor-server -- --print-openapi --write-lock` (then commit the lock;
//! `--check-lock` is the CI read). The walk census needs its route freeze refreshed in the same
//! change — both are the parent's step, not this module's.

use axum::Json;
use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use conveyor_actions::integrations::objects::{ObjectError, Objects};
use conveyor_store as store;
use conveyor_store::runner::ArtefactRow;

use crate::error::ApiError;
use crate::extract::{Caller, RequireLicence};
use crate::state::AppState;

/// One artefact row as the list route publishes it. Deliberately no `object_key`: the storage
/// key is conveyor's, never the caller's.
#[derive(Clone, Debug, Serialize, ToSchema)]
pub struct ArtefactInfo {
    pub name: String,
    pub content_type: String,
    pub bytes: i64,
    pub sha256: String,
}

impl From<ArtefactRow> for ArtefactInfo {
    fn from(row: ArtefactRow) -> Self {
        Self {
            name: row.name,
            content_type: row.content_type,
            bytes: row.bytes,
            sha256: row.sha256,
        }
    }
}

/// Whether the caller already holds these exact bytes.
fn is_fresh(headers: &HeaderMap, sha256: &str) -> bool {
    headers
        .get(header::IF_NONE_MATCH)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| {
            value.split(',').any(|candidate| {
                let candidate = candidate.trim().trim_matches('"');
                candidate == "*" || candidate == sha256
            })
        })
}

/// The job's artefacts for its latest attempt, after proving the job exists in the caller's
/// tenant. Unknown job is a `404`; a known job with no run (or no artefacts) is `[]`.
async fn artefacts_for(
    state: &AppState,
    caller: &Caller,
    job_id: Uuid,
) -> Result<Vec<ArtefactRow>, ApiError> {
    store::jobs::get(&state.pool, caller.tenant, job_id)
        .await?
        .ok_or_else(|| ApiError::not_found(format!("no such job {job_id} in this tenant")))?;
    Ok(store::runner::artefacts_for_job(&state.pool, caller.tenant, job_id).await?)
}

/// The artefacts a job's latest attempt produced.
#[utoipa::path(
    get,
    path = "/api/jobs/{job_id}/artefacts",
    tag = "jobs",
    params(("job_id" = Uuid, Path, description = "The job id")),
    responses(
        (status = 200, description = "The job's artefacts for its latest attempt, by name", body = Vec<ArtefactInfo>),
        (status = 401, description = "No credential, or one that is refused", body = crate::error::ProblemDetail),
        (status = 403, description = "The licence does not permit this tenant", body = crate::error::ProblemDetail),
        (status = 404, description = "No such job in this tenant", body = crate::error::ProblemDetail)
    )
)]
pub async fn list_job_artefacts(
    State(state): State<AppState>,
    caller: Caller,
    _licence: RequireLicence,
    Path(job_id): Path<Uuid>,
) -> Result<Json<Vec<ArtefactInfo>>, ApiError> {
    let rows = artefacts_for(&state, &caller, job_id).await?;
    Ok(Json(rows.into_iter().map(ArtefactInfo::from).collect()))
}

/// One artefact's bytes.
#[utoipa::path(
    get,
    path = "/api/jobs/{job_id}/artefacts/{name}",
    tag = "jobs",
    params(
        ("job_id" = Uuid, Path, description = "The job id"),
        ("name" = String, Path, description = "The artefact name")
    ),
    responses(
        (status = 200, description = "The artefact bytes, with the row's Content-Type and its sha256 as the ETag"),
        (status = 304, description = "If-None-Match matched the stored bytes"),
        (status = 401, description = "No credential, or one that is refused", body = crate::error::ProblemDetail),
        (status = 403, description = "The licence does not permit this tenant", body = crate::error::ProblemDetail),
        (status = 404, description = "No such job in this tenant, or no such artefact for it", body = crate::error::ProblemDetail),
        (status = 503, description = "Object storage is not configured", body = crate::error::ProblemDetail)
    )
)]
pub async fn get_job_artefact(
    State(state): State<AppState>,
    caller: Caller,
    _licence: RequireLicence,
    Path((job_id, name)): Path<(Uuid, String)>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let rows = artefacts_for(&state, &caller, job_id).await?;
    let artefact = rows
        .into_iter()
        .find(|row| row.name == name)
        .ok_or_else(|| ApiError::not_found(format!("job {job_id} has no artefact {name:?}")))?;

    if is_fresh(&headers, &artefact.sha256) {
        return Ok((
            StatusCode::NOT_MODIFIED,
            [
                (header::ETAG, format!("\"{}\"", artefact.sha256)),
                (header::CACHE_CONTROL, "private, no-cache".to_owned()),
            ],
        )
            .into_response());
    }

    let objects = Objects::from_env().ok_or_else(|| {
        ApiError::service_unavailable("object storage is not configured (CONVEYOR_S3_*)")
    })?;
    let bytes = objects
        .get(&artefact.object_key)
        .await
        .map_err(|error| match error {
            ObjectError::NotFound => {
                ApiError::not_found(format!("artefact {name:?} has no stored object"))
            }
            other => ApiError::service_unavailable(format!("object storage: {other}")),
        })?;

    Ok((
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, artefact.content_type),
            (header::ETAG, format!("\"{}\"", artefact.sha256)),
            (header::CACHE_CONTROL, "private, no-cache".to_owned()),
        ],
        Body::from(bytes),
    )
        .into_response())
}
