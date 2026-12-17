//! Build and capability discovery (`GET /version`).
//!
//! This is a public, unauthenticated liveness-shaped read, like `/health`: it answers from the
//! process's own `Config` and the compiled action registry, never from Postgres or a tenant.
//! It replaces binary-string forensics when an operator needs to know which build is answering
//! and which actions it carries.

use axum::Json;
use axum::extract::State;
use conveyor_actions::registry::registry;
use serde::Serialize;
use utoipa::ToSchema;

use crate::state::AppState;

/// One registered action's identity, read from the compiled registry.
#[derive(Debug, Serialize, ToSchema)]
pub struct ActionVersion {
    /// The action name (`produce.speech`).
    pub name: String,
    /// The integer version declared by the `ActionSpec`.
    pub version: u32,
    /// `internal`, `external` or `workflow`.
    pub kind: String,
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
    let actions = registry()
        .iter()
        .map(|spec| ActionVersion {
            name: spec.name.as_ref().to_owned(),
            version: spec.version,
            kind: spec.kind.as_str().to_owned(),
        })
        .collect();
    Json(VersionInfo {
        git_sha: build.git_sha,
        build_time: build.build_time,
        actions,
    })
}
