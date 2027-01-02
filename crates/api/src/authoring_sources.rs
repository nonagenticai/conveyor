#![forbid(unsafe_code)]
//! Authoring source upload routes (issue #3353 P1).
//!
//! `POST /api/authoring/intakes/{id}/sources` accepts one multipart file upload for a tenant's
//! open authoring intake: the bytes are stored through the one document writer and one
//! `authoring_artifact` row is recorded. Document/image types are handed to the existing
//! `documents.ingest` action (the real strata_ingest path, with the tenant's own token);
//! audio/video types are recorded `queued` with no ingest job and reported queued.
//!
//! `GET /api/authoring/intakes/{id}/sources` lists the intake's artifacts. It is a pure read —
//! it never lazily triggers ingest or mutates a row's state.
//!
//! `POST /api/authoring/intakes/{id}/sources/{artifact}/promote` (issue #3771) is the explicit
//! promotion route for a queued/failed audio or video source. It shares the one implementation
//! of `authoring.promote_source` with the action surface and refuses a wrong intake or a
//! foreign-tenant artifact with `404`.

use axum::Json;
use axum::extract::{Multipart, Path, State};
use axum::http::StatusCode;
use serde_json::{Value, json};
use uuid::Uuid;

use conveyor_actions::authoring::sources::{
    ArtifactOut, SourceUpload, is_ingestible, list_artifacts_tx, mark_failed_tx, mark_ingested_tx,
    store_upload_tx,
};
use conveyor_actions::{
    ActionError, Authority, InvokeRequest, UsageContext, invoke_with_build, registry,
};
use conveyor_domain::inference::CallerKind;
use conveyor_store as store;
use conveyor_store::TenantId;

use crate::error::ApiError;
use crate::extract::{Caller, RequireLicence};
use crate::memory::Claim;
use crate::state::AppState;

fn require_scope(caller: &Caller, scope: conveyor_actions::spec::Scope) -> Result<(), ApiError> {
    let default = scope.granted_to(caller.role);
    if caller.allows(scope.as_str(), default) {
        Ok(())
    } else {
        Err(ApiError::forbidden(format!(
            "the caller's role does not hold {}",
            scope.as_str()
        )))
    }
}

fn invalid(field: &str, detail: impl Into<String>) -> ApiError {
    ApiError::new(
        StatusCode::UNPROCESSABLE_ENTITY,
        "invalid_input",
        format!("{field}: {}", detail.into()),
    )
}

/// An action's typed refusal, carrying its field-level `errors[]` through the REST route.
fn action_refusal(error: ActionError) -> ApiError {
    let fields: Vec<crate::error::FieldError> = error
        .errors
        .iter()
        .map(|field| crate::error::FieldError {
            field: field.field.clone(),
            code: field.code.clone(),
            detail: field.detail.clone(),
        })
        .collect();
    let mapped = ApiError::from_action(error);
    if fields.is_empty() {
        mapped
    } else {
        mapped.with_errors(fields)
    }
}

fn infer_content_type(filename: &str) -> Option<&'static str> {
    let extension = filename.rsplit('.').next()?.to_ascii_lowercase();
    match extension.as_str() {
        "pdf" => Some("application/pdf"),
        "json" => Some("application/json"),
        "epub" => Some("application/epub+zip"),
        "xml" => Some("application/xml"),
        "gif" => Some("image/gif"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        "png" => Some("image/png"),
        "svg" => Some("image/svg+xml"),
        "csv" => Some("text/csv"),
        "srt" => Some("application/x-subrip"),
        "vtt" => Some("text/vtt"),
        "html" | "htm" => Some("text/html"),
        "md" | "markdown" => Some("text/markdown"),
        "txt" => Some("text/plain"),
        "mp4" => Some("video/mp4"),
        "webm" => Some("video/webm"),
        "mov" => Some("video/quicktime"),
        "flac" => Some("audio/flac"),
        "mp3" => Some("audio/mpeg"),
        "ogg" => Some("audio/ogg"),
        "wav" => Some("audio/wav"),
        "xlsx" => Some("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"),
        "pptx" => Some("application/vnd.openxmlformats-officedocument.presentationml.presentation"),
        "thmx" => Some("application/vnd.ms-officetheme"),
        "potx" => Some("application/vnd.openxmlformats-officedocument.presentationml.template"),
        "zip" => Some("application/zip"),
        _ => None,
    }
}

/// The store a source upload ingests into.
///
/// An explicit `store_id` multipart field is the caller's tenant store handle. When absent the
/// tenant's cached strata store is used if one exists, else the tenant's own id is the
/// deterministic handle the upstream validates as this tenant's leaf.
async fn resolve_store_id(
    state: &AppState,
    tenant: TenantId,
    explicit: Option<Uuid>,
) -> Result<Uuid, ApiError> {
    if let Some(store_id) = explicit {
        return Ok(store_id);
    }
    let mut tx = store::begin_scoped(&state.pool, tenant).await?;
    let cached = conveyor_store::memory::tenant_memory_store_tx(&mut tx, tenant)
        .await
        .unwrap_or(None);
    let _ = tx.rollback().await;
    Ok(cached.unwrap_or_else(|| tenant.as_uuid()))
}

struct UploadedPart {
    filename: String,
    content_type: String,
    bytes: Vec<u8>,
}

/// `POST /api/authoring/intakes/{id}/sources` — upload one file for an intake.
#[utoipa::path(
    post,
    path = "/api/authoring/intakes/{id}/sources",
    tag = "authoring",
    params(("id" = Uuid, Path, description = "The authoring intake id")),
    responses(
        (status = 201, description = "The recorded authoring artifact"),
        (status = 401, description = "No credential, or one that is refused", body = crate::error::ProblemDetail),
        (status = 403, description = "The licence or role does not permit this upload", body = crate::error::ProblemDetail),
        (status = 404, description = "No such intake in this tenant", body = crate::error::ProblemDetail),
        (status = 409, description = "The intake is closed, or its ingest was refused", body = crate::error::ProblemDetail),
        (status = 413, description = "The file exceeds the document cap for its type", body = crate::error::ProblemDetail),
        (status = 415, description = "The file type is not on the document allowlist", body = crate::error::ProblemDetail),
        (status = 422, description = "A malformed upload field or an unconfigured ingest", body = crate::error::ProblemDetail)
    )
)]
pub async fn upload_source(
    State(state): State<AppState>,
    caller: Caller,
    _licence: RequireLicence,
    Path(id): Path<Uuid>,
    mut multipart: Multipart,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    require_scope(&caller, conveyor_actions::spec::Scope::OrganisationWrite)?;
    let mut file: Option<UploadedPart> = None;
    let mut store_id_raw: Option<String> = None;
    let mut title_raw: Option<String> = None;
    let mut content_type_raw: Option<String> = None;
    loop {
        let field = match multipart.next_field().await {
            Ok(Some(field)) => field,
            Ok(None) => break,
            Err(error) => {
                return Err(ApiError::bad_request(format!(
                    "malformed multipart body: {error}"
                )));
            }
        };
        let name = field.name().unwrap_or_default().to_owned();
        match name.as_str() {
            "file" => {
                let filename = field
                    .file_name()
                    .map(str::to_owned)
                    .unwrap_or_else(|| "upload".to_owned());
                let part_type = field.content_type().map(str::to_owned).unwrap_or_default();
                let bytes = field.bytes().await.map_err(|error| {
                    ApiError::bad_request(format!("unreadable file part: {error}"))
                })?;
                file = Some(UploadedPart {
                    filename,
                    content_type: part_type,
                    // Takes the buffer over: a copy would double what the request claimed.
                    bytes: Vec::from(bytes),
                });
            }
            "store_id" => {
                store_id_raw = Some(field.text().await.map_err(|error| {
                    ApiError::bad_request(format!("unreadable store_id field: {error}"))
                })?);
            }
            "title" => {
                title_raw = Some(field.text().await.map_err(|error| {
                    ApiError::bad_request(format!("unreadable title field: {error}"))
                })?);
            }
            "content_type" => {
                content_type_raw = Some(field.text().await.map_err(|error| {
                    ApiError::bad_request(format!("unreadable content_type field: {error}"))
                })?);
            }
            _ => {
                field
                    .bytes()
                    .await
                    .map_err(|error| ApiError::bad_request(format!("unreadable field: {error}")))?;
            }
        }
    }
    let Some(uploaded) = file else {
        return Err(invalid("file", "a multipart `file` part is required"));
    };
    let explicit_store = match store_id_raw.as_deref().map(str::trim) {
        None | Some("") => None,
        Some(raw) => Some(Uuid::parse_str(raw).map_err(|_| invalid("store_id", "must be a uuid"))?),
    };
    let declared = uploaded.content_type.trim().to_ascii_lowercase();
    let content_type = if declared.is_empty() || declared == "application/octet-stream" {
        content_type_raw
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(|value| value.to_ascii_lowercase())
            .or_else(|| infer_content_type(&uploaded.filename).map(str::to_owned))
            .ok_or_else(|| {
                invalid(
                    "file",
                    "a content type header or filename extension is required",
                )
            })?
    } else {
        declared
    };
    let actor_kind = caller.principal.kind.as_actor_kind().to_owned();
    let call_ctx = conveyor_actions::invoke::CallContext {
        tenant: caller.tenant,
        actor_id: caller.principal.user_id.as_uuid(),
        actor_kind,
        request_id: None,
    };
    let upload = SourceUpload {
        filename: uploaded.filename,
        content_type,
        title: title_raw,
        bytes: uploaded.bytes,
    };
    let artifact = {
        let mut tx = store::begin_scoped(&state.pool, caller.tenant).await?;
        let artifact = store_upload_tx(&mut tx, &call_ctx, id, upload)
            .await
            .map_err(ApiError::from_action)?;
        tx.commit().await?;
        artifact
    };
    // Audio/video: recorded `queued` with NO ingest job and reported queued.
    if !is_ingestible(&artifact.mime) {
        return Ok((
            StatusCode::CREATED,
            Json(serde_json::to_value(&artifact).unwrap_or(Value::Null)),
        ));
    }
    let store_id = resolve_store_id(&state, caller.tenant, explicit_store).await?;
    let request = InvokeRequest {
        credential_alias: None,
        action: "documents.ingest".to_owned(),
        input: json!({"id": artifact.document_id, "store_id": store_id}),
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: call_ctx.actor_id,
        actor_kind: call_ctx.actor_kind.clone(),
        role: caller.role,
        policy: caller.policy.clone(),
        authority: Authority::of(&caller),
        request_id: None,
        trace_id: None,
        depth: 0,
        app_key: state.config.app_key.clone(),
        usage: Some(UsageContext {
            caller_kind: CallerKind::Other,
            run_id: None,
            run_step_id: None,
            conversation_turn_id: None,
            eval_run_id: None,
            prompt_ref: None,
            prompt_version: None,
            prompt_sha256: None,
            call_role: None,
            correlation_id: Some(format!("authoring-source:{}", artifact.id)),
            benchmark_case_id: None,
        }),
    };
    let outcome = invoke_with_build(
        &state.pool,
        registry(),
        caller.tenant,
        request,
        state.config.build_identity(),
        state.config.integration_sources(),
    )
    .await;
    let artifact: ArtifactOut = match outcome {
        Ok(outcome) => {
            let external_ref = outcome.body["output"]["external_ref"]
                .as_str()
                .map(str::to_owned);
            let job_id = external_ref
                .as_deref()
                .and_then(|raw| Uuid::parse_str(raw).ok())
                .ok_or_else(|| {
                    ActionError::new(
                        502,
                        "ingest_upstream_failed",
                        "documents.ingest answered with no job id",
                    )
                });
            match job_id {
                Ok(job_id) => {
                    let mut tx = store::begin_scoped(&state.pool, caller.tenant).await?;
                    let updated = mark_ingested_tx(&mut tx, caller.tenant, artifact.id, job_id)
                        .await
                        .map_err(ApiError::from_action)?;
                    tx.commit().await?;
                    updated
                }
                Err(error) => {
                    let mut tx = store::begin_scoped(&state.pool, caller.tenant).await?;
                    let _ =
                        mark_failed_tx(&mut tx, caller.tenant, artifact.id, &error.detail).await;
                    let _ = tx.commit().await;
                    return Err(ApiError::from_action(error));
                }
            }
        }
        Err(error) => {
            let mut tx = store::begin_scoped(&state.pool, caller.tenant).await?;
            let _ = mark_failed_tx(&mut tx, caller.tenant, artifact.id, &error.detail).await;
            let _ = tx.commit().await;
            return Err(ApiError::from_action(error));
        }
    };
    Ok((
        StatusCode::CREATED,
        Json(serde_json::to_value(&artifact).unwrap_or(Value::Null)),
    ))
}

/// `POST /api/authoring/intakes/{id}/sources/{artifact}/promote` — promote one queued or failed source.
#[utoipa::path(
    post,
    path = "/api/authoring/intakes/{id}/sources/{artifact}/promote",
    tag = "authoring",
    params(
        ("id" = Uuid, Path, description = "The authoring intake id"),
        ("artifact" = Uuid, Path, description = "The authoring artifact id")
    ),
    request_body = inline(Value),
    responses(
        (status = 200, description = "The promoted authoring artifact"),
        (status = 401, description = "No credential, or one that is refused", body = crate::error::ProblemDetail),
        (status = 403, description = "The licence or role does not permit this promotion", body = crate::error::ProblemDetail),
        (status = 404, description = "No such intake or artifact in this tenant", body = crate::error::ProblemDetail),
        (status = 409, description = "The artifact is not queued", body = crate::error::ProblemDetail),
        (status = 422, description = "A malformed store_id or an unconfigured ingest", body = crate::error::ProblemDetail),
        (status = 503, description = "The ingest service is unavailable", body = crate::error::ProblemDetail)
    )
)]
pub async fn promote_source(
    State(state): State<AppState>,
    caller: Caller,
    _licence: RequireLicence,
    Path((id, artifact)): Path<(Uuid, Uuid)>,
    claim: axum::Extension<Claim>,
    body: axum::body::Bytes,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    require_scope(&caller, conveyor_actions::spec::Scope::OrganisationWrite)?;
    let mut input = serde_json::Map::new();
    input.insert("artifact_id".to_owned(), json!(artifact));
    input.insert("intake_id".to_owned(), json!(id));
    if !body.is_empty() {
        claim.admit(&body)?;
        let Json(parsed) = Json::<Value>::from_bytes(&body).map_err(|error| {
            ApiError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "action-invalid-input",
                format!(
                    "store_id: the request body is not a JSON object ({})",
                    error.body_text()
                ),
            )
        })?;
        let Some(object) = parsed.as_object() else {
            return Err(invalid(
                "store_id",
                "the request body must be a JSON object",
            ));
        };
        if let Some(store_id) = object.get("store_id")
            && !store_id.is_null()
        {
            input.insert("store_id".to_owned(), store_id.clone());
        }
    }
    let actor_kind = caller.principal.kind.as_actor_kind().to_owned();
    let request = InvokeRequest {
        credential_alias: None,
        action: "authoring.promote_source".to_owned(),
        input: Value::Object(input),
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: caller.principal.user_id.as_uuid(),
        actor_kind,
        role: caller.role,
        policy: caller.policy.clone(),
        authority: Authority::of(&caller),
        request_id: None,
        trace_id: None,
        depth: 0,
        app_key: state.config.app_key.clone(),
        usage: Some(UsageContext {
            caller_kind: CallerKind::Other,
            run_id: None,
            run_step_id: None,
            conversation_turn_id: None,
            eval_run_id: None,
            prompt_ref: None,
            prompt_version: None,
            prompt_sha256: None,
            call_role: None,
            correlation_id: Some(format!("authoring-source:{artifact}")),
            benchmark_case_id: None,
        }),
    };
    let outcome = invoke_with_build(
        &state.pool,
        registry(),
        caller.tenant,
        request,
        state.config.build_identity(),
        state.config.integration_sources(),
    )
    .await
    .map_err(action_refusal)?;
    let status = StatusCode::from_u16(outcome.status).unwrap_or(StatusCode::OK);
    let output = outcome.body.get("output").cloned().unwrap_or(Value::Null);
    Ok((status, Json(output)))
}

/// `GET /api/authoring/intakes/{id}/sources` — list an intake's uploaded artifacts.
///
/// A pure read: it never lazily ingests or changes a row's state.
#[utoipa::path(
    get,
    path = "/api/authoring/intakes/{id}/sources",
    tag = "authoring",
    params(("id" = Uuid, Path, description = "The authoring intake id")),
    responses(
        (status = 200, description = "The intake's artifacts, oldest first"),
        (status = 401, description = "No credential, or one that is refused", body = crate::error::ProblemDetail),
        (status = 403, description = "The licence or role does not permit this read", body = crate::error::ProblemDetail),
        (status = 404, description = "No such intake in this tenant", body = crate::error::ProblemDetail)
    )
)]
pub async fn list_sources(
    State(state): State<AppState>,
    caller: Caller,
    _licence: RequireLicence,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    require_scope(&caller, conveyor_actions::spec::Scope::OrganisationRead)?;
    let mut tx = store::begin_scoped(&state.pool, caller.tenant).await?;
    let artifacts = list_artifacts_tx(&mut tx, caller.tenant, id)
        .await
        .map_err(ApiError::from_action)?;
    let _ = tx.rollback().await;
    Ok(Json(json!({
        "items": artifacts,
        "next_cursor": Value::Null,
    })))
}
