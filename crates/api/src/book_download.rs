#![forbid(unsafe_code)]
//! `GET /api/downloads/file?h=<signed handle>` — the public short-lived delivery stream for a
//! book EPUB or audiobook MP3 (#2377 U2).
//!
//! The signed HMAC handle is the authority: it carries the tenant id and expiry, so this route
//! needs no bearer. It verifies the handle, resolves the tenant's service actor and invokes
//! `book.delivery_read` on the internal lane with `include_bytes`, then streams the bytes with
//! the recorded MIME type and a no-store cache header. Nothing is written by this route.

use axum::extract::{Query, State};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use base64::Engine;
use serde::Deserialize;

use crate::state::AppState;

/// The query string: only the signed handle.
#[derive(Debug, Deserialize)]
pub struct FileQuery {
    /// The signed short-lived delivery handle.
    pub h: String,
}

fn problem(status: StatusCode, code: &str, detail: &str) -> Response {
    (
        status,
        axum::Json(serde_json::json!({
            "type": "about:blank",
            "title": code,
            "status": status.as_u16(),
            "detail": detail,
        })),
    )
        .into_response()
}

/// `GET /api/downloads/file?h=<handle>`.
pub async fn file(State(state): State<AppState>, Query(query): Query<FileQuery>) -> Response {
    let (tenant_id, _exp) = match conveyor_actions::book::inspect_delivery_handle(&query.h) {
        Ok(found) => found,
        Err(error) => {
            return problem(
                StatusCode::from_u16(error.status).unwrap_or(StatusCode::GONE),
                error.code,
                &error.detail,
            );
        }
    };
    let tenant = match conveyor_domain::TenantId::from_uuid(tenant_id) {
        Ok(tenant) => tenant,
        Err(_) => return problem(StatusCode::GONE, "delivery_handle_invalid", "no tenant"),
    };
    let actor = match conveyor_store::identity::tenant_actor(&state.pool, tenant).await {
        Ok(Some(actor)) => actor,
        Ok(None) => {
            return problem(
                StatusCode::NOT_FOUND,
                "delivery_handle_invalid",
                "the tenant has no active member to deliver as",
            );
        }
        Err(error) => {
            tracing::error!(%error, "book download: read the tenant actor");
            return problem(StatusCode::INTERNAL_SERVER_ERROR, "internal_error", "actor");
        }
    };
    let request = conveyor_actions::invoke::InvokeRequest {
        credential_alias: None,
        action: "book.delivery_read".to_owned(),
        input: serde_json::json!({ "h": query.h, "include_bytes": true }),
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: actor,
        actor_kind: "service".to_owned(),
        role: conveyor_auth::Role::Member,
        policy: Default::default(),
        authority: conveyor_actions::invoke::Authority::Internal,
        request_id: Some(format!("book.delivery_read:{}", uuid::Uuid::now_v7())),
        trace_id: None,
        depth: 1,
        app_key: state.config.app_key.clone(),
        usage: None,
    };
    let outcome = match conveyor_actions::invoke::invoke(
        &state.pool,
        conveyor_actions::registry(),
        tenant,
        request,
    )
    .await
    {
        Ok(outcome) => outcome,
        Err(error) => {
            if (400..500).contains(&error.status) {
                let status = StatusCode::from_u16(error.status).unwrap_or(StatusCode::GONE);
                return problem(status, error.code, &error.detail);
            }
            tracing::error!(%error, "book download: delivery_read failed");
            return problem(
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal_error",
                "delivery",
            );
        }
    };
    if !(200..300).contains(&outcome.status) {
        let status = StatusCode::from_u16(outcome.status).unwrap_or(StatusCode::GONE);
        let detail = outcome
            .body
            .get("detail")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("the signed handle is invalid or expired");
        let code = outcome
            .body
            .get("code")
            .or_else(|| outcome.body.get("type"))
            .and_then(serde_json::Value::as_str)
            .filter(|value| *value != "about:blank")
            .unwrap_or("delivery_handle_invalid");
        return problem(status, code, detail);
    }
    let output = &outcome.body["output"];
    let encoded = match output
        .get("content_base64")
        .and_then(serde_json::Value::as_str)
    {
        Some(value) => value,
        None => {
            return problem(
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal_error",
                "the delivery read returned no bytes",
            );
        }
    };
    let bytes = match base64::engine::general_purpose::STANDARD.decode(encoded) {
        Ok(bytes) => bytes,
        Err(_) => {
            return problem(
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal_error",
                "the delivered bytes are not valid base64",
            );
        }
    };
    let content_type = output
        .get("content_type")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("application/octet-stream");
    let filename = output
        .get("filename")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("download.bin")
        .replace(['"', '\r', '\n'], "_");
    let mut response = bytes.into_response();
    let headers = response.headers_mut();
    if let Ok(value) = header::HeaderValue::from_str(content_type) {
        headers.insert(header::CONTENT_TYPE, value);
    }
    if let Ok(value) =
        header::HeaderValue::from_str(&format!("attachment; filename=\"{filename}\""))
    {
        headers.insert(header::CONTENT_DISPOSITION, value);
    }
    headers.insert(
        header::CACHE_CONTROL,
        header::HeaderValue::from_static("no-store"),
    );
    response
}
