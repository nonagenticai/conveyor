//! Build and capability discovery (`GET /version`).
//!
//! This is a public, unauthenticated liveness-shaped read, like `/health`: it answers from the
//! process's own `Config` and the compiled action registry, never from Postgres or a tenant.
//! It replaces binary-string forensics when an operator needs to know which build is answering
//! and which actions it carries.

use std::sync::OnceLock;

use axum::Json;
use axum::extract::State;
use conveyor_actions::registry::registry;
use serde::Serialize;
use utoipa::ToSchema;

use crate::state::AppState;

/// The most top-level input field names one action entry carries in `/version`. The reference
/// is bounded: one fixed-size digest plus at most this many names per action, never the full
/// schema document.
pub const MAX_INPUT_FIELDS: usize = 32;

/// One registered action's identity, read from the compiled registry, plus a bounded reference
/// to its input schema.
#[derive(Clone, Debug, Serialize, ToSchema)]
pub struct ActionVersion {
    /// The action name (`produce.speech`).
    pub name: String,
    /// The integer version declared by the `ActionSpec`.
    pub version: u32,
    /// `internal`, `external` or `workflow`.
    pub kind: String,
    /// SHA-256 of the action's canonical input schema JSON, lowercase hex: the bounded reference
    /// an operator compares against the served OpenAPI document.
    pub input_schema_sha256: String,
    /// The action's top-level input field names, sorted and capped at [`MAX_INPUT_FIELDS`].
    pub input_fields: Vec<String>,
}

/// The `/version` document: the build the process carries and the compiled registry.
#[derive(Debug, Serialize, ToSchema)]
pub struct VersionInfo {
    /// `CONVEYOR_GIT_SHA`, or `null` when the image was not stamped.
    pub git_sha: Option<String>,
    /// `CONVEYOR_BUILD_TIME`, or `null` when the image was not stamped.
    pub build_time: Option<String>,
    /// Every registered action with its version and kind, in registry (name) order.
    pub actions: Vec<ActionVersion>,
}

/// Build identity and registered actions. No database and no token.
#[utoipa::path(
    get,
    path = "/version",
    tag = "health",
    responses((status = 200, description = "The build identity and every registered action", body = VersionInfo))
)]
pub async fn version(State(state): State<AppState>) -> Json<VersionInfo> {
    let build = state.config.build_identity();
    Json(VersionInfo {
        git_sha: build.git_sha,
        build_time: build.build_time,
        actions: action_versions().clone(),
    })
}

/// The compiled action list, projected once per process: the schema digests are static for the
/// life of the binary, and caching keeps the public read bounded in work as well as bytes.
fn action_versions() -> &'static Vec<ActionVersion> {
    static ACTIONS: OnceLock<Vec<ActionVersion>> = OnceLock::new();
    ACTIONS.get_or_init(|| {
        registry()
            .iter()
            .map(|spec| {
                let schema = spec.input_schema();
                let mut input_fields: Vec<String> = schema
                    .get("properties")
                    .and_then(serde_json::Value::as_object)
                    .map(|properties| properties.keys().cloned().collect())
                    .unwrap_or_default();
                input_fields.sort();
                input_fields.truncate(MAX_INPUT_FIELDS);
                let canonical = serde_json::to_vec(&schema).unwrap_or_default();
                ActionVersion {
                    name: spec.name.as_ref().to_owned(),
                    version: spec.version,
                    kind: spec.kind.as_str().to_owned(),
                    input_schema_sha256: conveyor_actions::spec::sha256_hex(&canonical),
                    input_fields,
                }
            })
            .collect()
    })
}
