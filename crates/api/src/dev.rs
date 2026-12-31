#![forbid(unsafe_code)]
//! The development-only auth endpoints: `/__dev/login` (in `web.rs`) and `/__dev/logout`.
//!
//! Both are registered on every build, but they only act when dev authentication is actually
//! enabled (`state.config.auth.dev_auth && conveyor_auth::is_development_env(&state.config.app_env)`).
//! In production they are the same RFC 9457 404 as any unknown route, so a deployed image can
//! never mint or clear a dev session.

use axum::extract::State;
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};

use crate::state::AppState;

/// Whether the development-only auth endpoints are enabled for this process.
fn enabled(state: &AppState) -> bool {
    state.config.auth.dev_auth && conveyor_auth::is_development_env(&state.config.app_env)
}

/// `POST /__dev/logout` — clear the dev cookie and send the browser back to the app.
///
/// The UI's `auth::sign_out` posts here in dev mode, then reloads into a signed-out boot. The
/// cookie is expired with `Max-Age=0` and the same `Path=/` the login endpoint set.
pub(crate) async fn dev_logout(State(state): State<AppState>) -> Response {
    if !enabled(&state) {
        return crate::error::ApiError::not_found("no route for POST /__dev/logout")
            .into_response();
    }
    let mut headers = HeaderMap::new();
    headers.insert(header::LOCATION, HeaderValue::from_static("/"));
    headers.insert(
        header::SET_COOKIE,
        HeaderValue::from_static("conveyor_dev=; Path=/; Max-Age=0; SameSite=Lax"),
    );
    (StatusCode::SEE_OTHER, headers).into_response()
}
