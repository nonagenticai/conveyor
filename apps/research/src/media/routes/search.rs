//! `POST /api/search` — the federated search.
//!
//! Two captured behaviours shape this handler:
//!
//! * a body without `query` answers the reference's **pydantic** 422 — `VALIDATION_ERROR`, plus a
//!   `details` string that is pydantic's own `repr` of the error list, not prose of ours;
//! * an unknown `media_type` is **not** a validation error. It matches nothing and the answer is
//!   the same envelope as a search that found nothing.
//!
//! The deployed adapter set comes from configuration (`adapters::Registry`). A search queries
//! every enabled adapter, or only the sources the request names; a name this deployment does not
//! have is `sources_unknown`. An adapter that runs and errors is `sources_failed`, never an empty
//! success. A successful item is persisted to `media_items` under the caller's tenant and returned
//! in the captured `MediaItemResponse` shape, so `/api/items/{id}` reads it afterwards.

use std::time::Instant;

use axum::Json;
use axum::body::Bytes;
use axum::extract::State;
use serde_json::Value;

use crate::media::AppState;
use crate::media::adapters::Adapter;
use crate::media::db::items as store;
use crate::media::error::ApiError;
use crate::media::models::{SearchRequest, SearchResponse};
use crate::media::tenant::Tenant;

/// `POST /api/search`
pub async fn search(
    State(state): State<AppState>,
    Tenant(tenant): Tenant,
    body: Bytes,
) -> Result<Json<SearchResponse>, ApiError> {
    let started = Instant::now();

    let raw: Value = axum::Json::<Value>::from_bytes(&body)
        .map(|axum::Json(value)| value)
        .unwrap_or(Value::Object(Default::default()));

    let Some(query) = raw.get("query").and_then(Value::as_str) else {
        return Err(ApiError::validation(missing_field("query", &raw)));
    };

    let request: SearchRequest = serde_json::from_value(raw.clone()).map_err(|error| {
        ApiError::validation(format!("[{{'type': 'value_error', 'msg': '{}'}}]", error))
    })?;

    if !(1..=100).contains(&request.limit) {
        return Err(ApiError::validation(format!(
            "[{{'type': 'less_than_equal', 'loc': ('body', 'limit'), 'msg': 'Input should be less than or equal to 100', 'input': {}}}]",
            request.limit
        )));
    }

    // An unknown media type is a filter that matches nothing, never a 400. The adapter decides
    // whether the filter names its own media type; a source that does not is still "queried" and
    // found nothing.
    let media_types = request.media_types.clone().unwrap_or_default();

    // A named source this deployment does not have lands in `sources_unknown`; no named source
    // (or an empty list, the reference's falsy value) means every enabled adapter.
    let requested = request.sources.clone().unwrap_or_default();
    let mut sources_unknown = Vec::new();
    let mut targets: Vec<&dyn Adapter> = Vec::new();
    if requested.is_empty() {
        targets.extend(state.adapters.iter());
    } else {
        for name in &requested {
            match state.adapters.find(name) {
                Some(adapter) => targets.push(adapter),
                None => sources_unknown.push(name.clone()),
            }
        }
    }

    let pool = state.pool()?;
    let mut results = Vec::new();
    let mut sources_queried = Vec::new();
    let mut sources_failed = Vec::new();

    for adapter in targets {
        sources_queried.push(adapter.name().to_string());
        match adapter.search(query, &media_types, request.limit).await {
            Ok(items) => {
                for item in items {
                    let row = store::upsert(pool, tenant, &item)
                        .await
                        .map_err(ApiError::from)?;
                    results.push(row.into_response());
                }
            }
            Err(error) => {
                // The reference answers the search with the reached sources and names the failures;
                // it never turns an upstream outage into a quiet empty result.
                tracing::warn!(
                    source = adapter.name(),
                    error = %error,
                    "media: adapter search failed"
                );
                sources_failed.push(adapter.name().to_string());
            }
        }
    }

    let total = results.len() as i32;
    Ok(Json(SearchResponse {
        results,
        total,
        sources_queried,
        sources_failed,
        sources_unknown,
        sources_skipped: Vec::new(),
        search_time_ms: started.elapsed().as_secs_f64() * 1000.0,
    }))
}

/// The pydantic `details` string for a missing required field.
///
/// `input` is the body as pydantic echoes it, which for the captured case is `{}`. The rest of the
/// string is pydantic's own `repr` of one `missing` error, reproduced verbatim because the golden
/// pins it.
fn missing_field(field: &str, input: &Value) -> String {
    format!(
        "[{{'type': 'missing', 'loc': ('body', '{field}'), 'msg': 'Field required', 'input': {}}}]",
        python_repr(input)
    )
}

/// A Python `repr` of a JSON value, close enough to pydantic's echo of the request body.
fn python_repr(value: &Value) -> String {
    match value {
        Value::Null => "None".to_string(),
        Value::Bool(true) => "True".to_string(),
        Value::Bool(false) => "False".to_string(),
        Value::Number(number) => number.to_string(),
        Value::String(text) => format!("'{text}'"),
        Value::Array(items) => format!(
            "[{}]",
            items.iter().map(python_repr).collect::<Vec<_>>().join(", ")
        ),
        Value::Object(map) => format!(
            "{{{}}}",
            map.iter()
                .map(|(key, inner)| format!("'{key}': {}", python_repr(inner)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_captured_missing_query_detail_is_byte_identical() {
        let captured =
            "[{'type': 'missing', 'loc': ('body', 'query'), 'msg': 'Field required', 'input': {}}]";
        assert_eq!(
            missing_field("query", &Value::Object(Default::default())),
            captured
        );
    }
}
