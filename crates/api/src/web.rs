#![forbid(unsafe_code)]
//! The same-origin static UI (the approved one-image serving decision, 2026-11-09).
//!
//! The Leptos CSR bundle is baked into the image at `/srv/site`; `CONVEYOR_WEB_ROOT` overrides
//! that for a local run. With no root this build is API-only and every unmatched path keeps the
//! RFC 9457 404 — which is what the tests and a headless deployment see.
//!
//! `/config.json` is generated from the process configuration, never shipped as a file: a
//! browser must never read a stale `dev_auth: true` copied from the development assets.

use std::path::{Component, Path, PathBuf};

use axum::body::Body;
use axum::extract::{Query, Request, State};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, Uri, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use serde_json::json;

use crate::config::normalize_host;
use crate::state::AppState;

/// `POST /__dev/login?login=<name>` — the local dev cookie, the same contract `dev-server.mjs`
/// used to proxy.
#[derive(Debug, serde::Deserialize)]
pub(crate) struct DevLoginQuery {
    #[serde(default)]
    login: Option<String>,
}

/// Set the dev cookie and send the browser back to the app.
///
/// Registered on every build, but it only acts when dev authentication is actually enabled: in
/// production (or with `CONVEYOR_DEV_AUTH` unset) it is the same RFC 9457 404 as any unknown
/// route, so a deployed image cannot mint a dev session. The UI's `auth::dev_login` posts here.
pub(crate) async fn dev_login(
    State(state): State<AppState>,
    Query(query): Query<DevLoginQuery>,
) -> Response {
    let enabled =
        state.config.auth.dev_auth && conveyor_auth::is_development_env(&state.config.app_env);
    if !enabled {
        return crate::error::ApiError::not_found("no route for POST /__dev/login").into_response();
    }
    let login = query.login.unwrap_or_else(|| "alice".to_owned());
    let valid = !login.is_empty()
        && login.len() <= 128
        && login
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'));
    if !valid {
        return (StatusCode::BAD_REQUEST, "invalid dev login").into_response();
    }
    // The fetch follows the redirect; the screen then reloads into an authenticated boot. The
    // cookie is deliberately not HttpOnly/Secure: it is the dev-only transport and the page's
    // own API calls must not need it — the server resolves it from the cookie either way.
    let cookie = format!("conveyor_dev={login}; Path=/; SameSite=Lax");
    let mut headers = HeaderMap::new();
    headers.insert(header::LOCATION, HeaderValue::from_static("/"));
    if let Ok(value) = HeaderValue::from_str(&cookie) {
        headers.insert(header::SET_COOKIE, value);
    }
    (StatusCode::SEE_OTHER, headers).into_response()
}

/// What `/config.json` answers: the values the API's own OIDC validation used at startup.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SiteConfig {
    /// The realm issuer; empty when only dev authentication is configured.
    pub issuer: String,
    /// The public client the PKCE flow uses.
    pub client_id: String,
    /// True only in a development/test environment with `CONVEYOR_DEV_AUTH` set.
    pub dev_auth: bool,
    /// The configured Gemba Walk origin (`CONVEYOR_GAME_URL`), so the console can link to it;
    /// `None` on the game host itself and where no URL is configured.
    pub game_url: Option<String>,
}

/// The UI's `/config.json` view of the effective server configuration, for one host.
///
/// The game and walk hosts answer their own public client (the walk client); every other host
/// keeps the operator client.
pub(crate) fn site_config(state: &AppState, host: &str) -> SiteConfig {
    let auth = &state.config.auth;
    let walk_surface = state.config.is_game_host(host) || state.config.is_walk_host(host);
    let client_id = if walk_surface {
        state
            .config
            .game_client_id()
            .unwrap_or(auth.oidc_client_id.as_str())
            .to_owned()
    } else {
        auth.oidc_client_id.clone()
    };
    SiteConfig {
        issuer: auth.oidc_issuer.clone().unwrap_or_default(),
        client_id,
        dev_auth: auth.dev_auth && conveyor_auth::is_development_env(&state.config.app_env),
        game_url: if walk_surface {
            None
        } else {
            state.config.game_public_url.clone()
        },
    }
}

/// Which static tree a request is dispatched to, and the configured game origin.
#[derive(Clone, Copy, Debug)]
pub(crate) struct HostDispatch<'a> {
    pub game: bool,
    pub walk: bool,
    pub game_public_url: Option<&'a str>,
}

impl HostDispatch<'_> {
    #[cfg(test)]
    fn operator() -> Self {
        Self {
            game: false,
            walk: false,
            game_public_url: None,
        }
    }
}

/// HTTP/2 can carry the authority in the URI without a Host header. Both
/// the gate and the static router must make the same dispatch decision.
fn request_host(headers: &HeaderMap, uri: &Uri) -> String {
    match headers.get(header::HOST) {
        Some(host) => host.to_str().map(normalize_host).unwrap_or_default(),
        None => uri.host().map(normalize_host).unwrap_or_default(),
    }
}

/// The game and walk hosts' hard boundary, applied **outside** the router.
///
/// Axum routes pre-empt the fallback, so a check inside `not_found_or_web` could never stop
/// `/mcp` (a real route) or the live design window. This middleware runs before both: on a
/// configured game host, the operator-only surfaces are a 404; on a walk host the MCP transport
/// is a 404 (its `/design/*` paths are walk routes served from the walk SPA).
pub(crate) async fn game_host_gate(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Response {
    let host = request_host(request.headers(), request.uri());
    let path = request.uri().path();
    let refused = (state.config.is_game_host(&host) && is_operator_surface(path))
        || (state.config.is_walk_host(&host) && is_mcp_surface(path));
    if refused {
        let method = request.method().clone();
        let uri = request.uri().clone();
        return crate::not_found(method, uri).await.into_response();
    }
    next.run(request).await
}

/// The MCP transport, an operator/agent surface that no game or walk host serves.
fn is_mcp_surface(path: &str) -> bool {
    path == "/mcp" || path.starts_with("/mcp/")
}

/// The surfaces that exist only on the operator origin: the MCP transport and the live
/// design window. Everything else is judged by `serve_host` (walk tree vs operator tree).
fn is_operator_surface(path: &str) -> bool {
    is_mcp_surface(path) || path == "/design" || path.starts_with("/design/")
}

/// The router fallback: the live design window, then the static UI, then the API's 404.
pub(crate) async fn not_found_or_web(
    State(state): State<AppState>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
) -> Response {
    let host = request_host(&headers, &uri);
    let game = state.config.is_game_host(&host);
    let walk = state.config.is_walk_host(&host);
    // The live window answers first on the operator origin: these paths must come from
    // Postgres, never from a stale file baked into the image. It has no business on the game
    // host (the middleware refuses it there too; this is the belt-and-braces) or on the walk
    // host (whose own `/design/*` routes are served from the walk SPA).
    if !game
        && !walk
        && let Some(response) = crate::design::serve(&state, &method, &uri, &headers).await
    {
        return response;
    }
    let root = web_root();
    let design_root = design_pack_root();
    let dispatch = HostDispatch {
        game,
        walk,
        game_public_url: state.config.game_public_url.as_deref(),
    };
    if let Some(response) = serve_host(
        &site_config(&state, &host),
        dispatch,
        root.as_deref(),
        design_root.as_deref(),
        &method,
        &uri,
        &headers,
    )
    .await
    {
        return response;
    }
    crate::not_found(method, uri).await.into_response()
}

/// Answer an unmatched request from the site root, or `None` when this is not a UI request.
///
/// `/api`, `/mcp`, the health probes and `/metrics` never reach the static path, so an unknown
/// API route stays a JSON problem instead of a 200 `index.html` — the failure a SPA fallback
/// normally hides.
/// The pre-host test entry point: the operator shape with no game redirect configured.
///
/// `pub(crate)` so a sibling module's test can prove the router's static fallback with an
/// explicit root — env-based `CONVEYOR_WEB_ROOT` and `CONVEYOR_DESIGN_PACK_ROOT` cannot be set
/// from a test in edition 2024, so both roots are arguments here.
#[cfg(test)]
pub(crate) async fn serve(
    config: &SiteConfig,
    root: Option<&Path>,
    design_root: Option<&Path>,
    method: &Method,
    uri: &Uri,
) -> Option<Response> {
    serve_host(
        config,
        HostDispatch::operator(),
        root,
        design_root,
        method,
        uri,
        &HeaderMap::new(),
    )
    .await
}

/// `path` with exactly one slash in front: one way of reading paths, also for the legacy prefix.
/// A browser reads a backslash as a slash and skips control characters, so those go too.
fn on_this_host(path: &str) -> String {
    let rest = path.trim_start_matches(|character: char| {
        matches!(character, '/' | '\\') || character.is_control() || character.is_whitespace()
    });
    format!("/{rest}")
}

/// A permanent redirect to `location` (a path or an absolute URL), preserving the query.
fn redirect_to(location: &str, query: Option<&str>) -> Option<Response> {
    let location = match query {
        Some(query) => format!("{location}?{query}"),
        None => location.to_owned(),
    };
    let mut headers = HeaderMap::new();
    headers.insert(header::LOCATION, HeaderValue::from_str(&location).ok()?);
    Some((StatusCode::PERMANENT_REDIRECT, headers).into_response())
}

async fn serve_host(
    config: &SiteConfig,
    dispatch: HostDispatch<'_>,
    root: Option<&Path>,
    design_root: Option<&Path>,
    method: &Method,
    uri: &Uri,
    headers: &HeaderMap,
) -> Option<Response> {
    if *method != Method::GET && *method != Method::HEAD {
        return None;
    }
    let path = uri.path();
    if is_api_path(path) {
        return None;
    }
    if path == "/config.json" {
        return Some(config_response(config));
    }

    // A legacy /walk path on the game or walk host goes to the same host's root remainder.
    // This needs no web root, so it answers in an API-only build too.
    if (dispatch.game || dispatch.walk) && (path == "/walk" || path.starts_with("/walk/")) {
        return redirect_to(&on_this_host(&path["/walk".len()..]), uri.query());
    }

    // The operator origin: the old /walk prefix is a 308 to the configured game origin. It
    // is checked before any static lookup so `/walk` (no slash) does not 308 to `/walk/`
    // first. The target is configuration, never the request Host.
    if !dispatch.game
        && !dispatch.walk
        && let Some(base) = dispatch.game_public_url
        && (path == "/walk" || path.starts_with("/walk/"))
    {
        let rest = on_this_host(&path["/walk".len()..]);
        return redirect_to(&format!("{base}{rest}"), uri.query());
    }

    let root = root?;

    // The walk host is the cluster-reachable walk SPA: the baked walk tree (`apps/walk`, under
    // `/srv/site/walk`) is served at the root, with `/config.json` and the API. It never serves
    // the Bevy game tree, the operator index, a directory index or the design pack; a missing
    // asset is a 404, never the SPA entry.
    if dispatch.walk {
        let relative = sanitize(path)?;
        if relative.extension().is_some() {
            let file = root.join("walk").join(&relative);
            if let Ok(bytes) = tokio::fs::read(&file).await {
                return Some(file_response(
                    file.extension().and_then(|ext| ext.to_str()).unwrap_or(""),
                    bytes,
                    method,
                    &config.issuer,
                ));
            }
            return None;
        }
        let bytes = tokio::fs::read(root.join("walk/index.html")).await.ok()?;
        return Some(file_response("html", bytes, method, &config.issuer));
    }

    // The game host is a separate application: the game tree (the Bevy game, `web/` baked as
    // `/srv/site/game`) is at the root, with `/config.json` and the API. It never serves the
    // operator index, a directory index or the design pack.
    if dispatch.game {
        let relative = sanitize(path)?;
        if relative.extension().is_some() {
            let file = root.join("game").join(&relative);
            if let Some(ext @ ("wasm" | "js" | "css" | "glb")) =
                relative.extension().and_then(|ext| ext.to_str())
            {
                return game_asset(&file, ext, method, headers).await;
            }
            if let Ok(bytes) = tokio::fs::read(&file).await {
                return Some(file_response(
                    file.extension().and_then(|ext| ext.to_str()).unwrap_or(""),
                    bytes,
                    method,
                    &config.issuer,
                ));
            }
            // A missing game asset is a 404, never the SPA entry.
            return None;
        }
        let bytes = tokio::fs::read(root.join("game/index.html")).await.ok()?;
        return Some(file_response("html", bytes, method, &config.issuer));
    }

    let relative = sanitize(path)?;
    // The `design` subtree is the one surface the live pack may shadow; every other path is
    // resolved from the image root exactly as before. Both roots carry the same layout, so the
    // same sanitized relative path is joined to whichever root answers.
    let live_design = is_design_subtree(&relative);
    // One way of reading paths for both routes: the live route answers for its own paths.
    if crate::design::is_live(&relative) {
        return None;
    }
    if relative.extension().is_some() {
        let live = if live_design {
            live_design_file(design_root, &relative).await
        } else {
            None
        };
        let file = live.unwrap_or_else(|| root.join(&relative));
        if let Ok(bytes) = tokio::fs::read(&file).await {
            return Some(file_response(
                file.extension().and_then(|ext| ext.to_str()).unwrap_or(""),
                bytes,
                method,
                &config.issuer,
            ));
        }
        // A missing asset is a 404, never the SPA entry: a silently served HTML file where the
        // browser expected JavaScript is the hardest kind of bundle failure to diagnose.
        return None;
    }
    // A directory that carries its own index is a static sub-site (the design pack at
    // /design). The slashless form redirects first: the page's assets are relative, so the
    // document has to be served from the directory URL, not from the parent path. The live
    // pack's index wins when it exists; the image's index is the fallback.
    let live_index = if live_design {
        live_design_index(design_root, &relative).await
    } else {
        None
    };
    let directory = root.join(&relative);
    let image_index = (!relative.as_os_str().is_empty()
        && tokio::fs::metadata(directory.join("index.html"))
            .await
            .is_ok_and(|metadata| metadata.is_file()))
    .then(|| directory.join("index.html"));
    if let Some(index) = live_index.or(image_index) {
        if !path.ends_with('/') {
            let directory = on_this_host(relative.to_str()?);
            return redirect_to(&format!("{directory}/"), uri.query());
        }
        let bytes = tokio::fs::read(index).await.ok()?;
        return Some(file_response("html", bytes, method, &config.issuer));
    }
    // The no-host dev/CI shape: the walk remains a scoped sub-site under /walk/. On a
    // deployment with a game host configured the 308 above has already answered.
    if path.starts_with("/walk/") {
        let bytes = tokio::fs::read(root.join("walk/index.html")).await.ok()?;
        return Some(file_response("html", bytes, method, &config.issuer));
    }
    let bytes = tokio::fs::read(root.join("index.html")).await.ok()?;
    Some(file_response("html", bytes, method, &config.issuer))
}

/// The site root: `CONVEYOR_WEB_ROOT` when set, else `/srv/site` when the image carries one.
pub(crate) fn web_root() -> Option<PathBuf> {
    if let Ok(raw) = std::env::var("CONVEYOR_WEB_ROOT") {
        let raw = raw.trim();
        if !raw.is_empty() {
            return Some(PathBuf::from(raw));
        }
    }
    let default = PathBuf::from("/srv/site");
    default.is_dir().then_some(default)
}

fn is_api_path(path: &str) -> bool {
    path == "/api"
        || path.starts_with("/api/")
        || path == "/mcp"
        || path.starts_with("/mcp/")
        || path == "/health"
        || path.starts_with("/health/")
        || path == "/metrics"
        || path == "/__dev"
        || path.starts_with("/__dev/")
}

/// The live design pack root: `CONVEYOR_DESIGN_PACK_ROOT` when it names an existing directory.
///
/// The pack publisher writes `design-pack-live`; a pod sidecar materialises that ref into this
/// root. This is only the read side: unset, empty or a missing directory keeps the pack baked
/// into the image, so a failed sync is the previous behaviour, never an error.
pub(crate) fn design_pack_root() -> Option<PathBuf> {
    let raw = std::env::var("CONVEYOR_DESIGN_PACK_ROOT").ok()?;
    let raw = raw.trim();
    if raw.is_empty() {
        return None;
    }
    let root = PathBuf::from(raw);
    root.is_dir().then_some(root)
}

/// The first component is exactly `design` — the only subtree the live pack may shadow.
fn is_design_subtree(relative: &Path) -> bool {
    matches!(
        relative.components().next(),
        Some(Component::Normal(part)) if part == "design"
    )
}

/// A file under the live design pack, when the root is configured and the file exists.
///
/// `relative` is already `sanitize`d, so the join cannot leave the pack; a path outside the
/// `design` subtree never consults the live root at all.
async fn live_design_file(design_root: Option<&Path>, relative: &Path) -> Option<PathBuf> {
    let design_root = design_root?;
    if !is_design_subtree(relative) {
        return None;
    }
    let file = design_root.join(relative);
    tokio::fs::metadata(&file)
        .await
        .is_ok_and(|metadata| metadata.is_file())
        .then_some(file)
}

/// The live pack's `index.html` for a directory path, when it exists. The image root answers
/// when it does not, so a pack that lacks a page falls back rather than 404s.
async fn live_design_index(design_root: Option<&Path>, relative: &Path) -> Option<PathBuf> {
    let design_root = design_root?;
    if !is_design_subtree(relative) {
        return None;
    }
    let index = design_root.join(relative).join("index.html");
    tokio::fs::metadata(&index)
        .await
        .is_ok_and(|metadata| metadata.is_file())
        .then_some(index)
}

/// A path that cannot escape the site root: only normal components are accepted.
pub(crate) fn sanitize(path: &str) -> Option<PathBuf> {
    let mut out = PathBuf::new();
    for component in Path::new(path.trim_start_matches('/')).components() {
        match component {
            Component::Normal(part) => out.push(part),
            Component::CurDir => {}
            _ => return None,
        }
    }
    Some(out)
}

/// Stream the large game files with backpressure. Tower handles conditional
/// reads, HEAD, and gzip negotiation against the image's prebuilt sidecars.
/// Local checkouts with only the original files remain usable.
async fn game_asset(
    file: &Path,
    extension: &str,
    method: &Method,
    headers: &HeaderMap,
) -> Option<Response> {
    let mut request = Request::new(Body::empty());
    *request.method_mut() = method.clone();
    *request.headers_mut() = headers.clone();
    let mut service = tower_http::services::ServeFile::new(file);
    if headers.contains_key(header::ACCEPT_ENCODING) {
        // ServeFile also accepts an orphan .gz. A local rebuild or overlay can
        // leave yesterday's glue or module behind, so require a current pair.
        let (source, compressed) = tokio::join!(
            tokio::fs::metadata(file),
            tokio::fs::metadata(file.with_added_extension("gz"))
        );
        let source = source.ok()?;
        if let Ok(sidecar) = compressed
            && sidecar.is_file()
            && sidecar.len() > 0
            && let (Ok(raw), Ok(gzip)) = (source.modified(), sidecar.modified())
            // Some gzip implementations preserve timestamps only to
            // microseconds, even on nanosecond filesystems.
            && raw.duration_since(gzip).unwrap_or_default().as_micros() == 0
        {
            service = service.precompressed_gzip();
        }
    }
    let mut response = service.try_call(request).await.ok()?.map(Body::new);
    if response.status() == StatusCode::NOT_FOUND {
        return None;
    }
    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static(content_type(extension)),
    );
    // Include Vary on 304s too. Stable names must revalidate so a new
    // loader never compiles a cached previous version of its wasm module.
    headers.insert(header::VARY, HeaderValue::from_static("Accept-Encoding"));
    headers.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("public, no-cache"),
    );
    Some(response)
}

fn content_type(extension: &str) -> &'static str {
    match extension {
        "html" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "wasm" => "application/wasm",
        "css" => "text/css; charset=utf-8",
        "json" | "map" => "application/json; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "glb" => "model/gltf-binary",
        "jpg" | "jpeg" => "image/jpeg",
        "ico" => "image/x-icon",
        "woff2" => "font/woff2",
        "ttf" => "font/ttf",
        "txt" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

/// The browser exchanges the OIDC code with Keycloak directly (`apps/web/src/auth.rs`, and the
/// walk client's `pkce.js`), so `connect-src` has to include the issuer's origin: `'self'`
/// alone would refuse the token POST and every real sign-in. The issuer is configuration,
/// never the request Host; a malformed or empty one contributes nothing.
fn issuer_origin(issuer: &str) -> Option<String> {
    let (scheme, rest) = issuer.trim().split_once("://")?;
    let authority = rest.split(['/', '?', '#']).next()?;
    (!scheme.is_empty() && !authority.is_empty()).then(|| format!("{scheme}://{authority}"))
}

/// The enforcing Content-Security-Policy for a served document. `'wasm-unsafe-eval'` is the
/// wasm-bindgen compile permission; inline styles stay allowed because the UI sets style
/// attributes; `blob:` covers the game's workers and object URLs.
fn content_security_policy(issuer: &str) -> String {
    let connect_src = match issuer_origin(issuer) {
        Some(origin) => format!("'self' {origin}"),
        None => "'self'".to_owned(),
    };
    format!(
        "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; font-src 'self' data:; connect-src {connect_src}; worker-src 'self' blob:; object-src 'none'; base-uri 'self'; frame-ancestors 'self'; form-action 'self'; report-uri https://csp.nonagentic.ai/csp-report; report-to csp"
    )
}

fn file_response(extension: &str, bytes: Vec<u8>, method: &Method, issuer: &str) -> Response {
    let length = bytes.len();
    let mut headers = HeaderMap::new();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static(content_type(extension)),
    );
    if extension == "html"
        && let Ok(policy) = HeaderValue::from_str(&content_security_policy(issuer))
    {
        headers.insert(header::CONTENT_SECURITY_POLICY, policy);
    }
    headers.insert(
        header::CONTENT_LENGTH,
        HeaderValue::from_str(&length.to_string())
            .unwrap_or_else(|_| HeaderValue::from_static("0")),
    );
    // The bundle's file names are not content-hashed, so assets get a short cache and the
    // entry document none at all: a deploy is visible on the next reload.
    headers.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static(if extension == "html" {
            "no-cache"
        } else {
            "public, max-age=300"
        }),
    );
    let body = if *method == Method::HEAD {
        Body::empty()
    } else {
        Body::from(bytes)
    };
    (StatusCode::OK, headers, body).into_response()
}

fn config_response(config: &SiteConfig) -> Response {
    let body = json!({
        "issuer": config.issuer,
        "client_id": config.client_id,
        "dev_auth": config.dev_auth,
        "game_url": config.game_url,
    });
    let mut headers = HeaderMap::new();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/json; charset=utf-8"),
    );
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    (StatusCode::OK, headers, Body::from(body.to_string())).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> SiteConfig {
        SiteConfig {
            issuer: "https://auth.example/realms/conveyor".to_owned(),
            client_id: "conveyor-web".to_owned(),
            dev_auth: false,
            game_url: None,
        }
    }

    async fn body_text(response: Response) -> String {
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("the response body");
        String::from_utf8(bytes.to_vec()).expect("utf-8")
    }

    #[tokio::test]
    async fn the_entry_document_and_a_route_shaped_path_serve_index_html() {
        let root = std::env::temp_dir().join(format!("conveyor-web-unit-{}", std::process::id()));
        tokio::fs::create_dir_all(root.join("pkg"))
            .await
            .expect("the temp site");
        tokio::fs::write(root.join("index.html"), "<!doctype html><title>c</title>")
            .await
            .expect("index");
        tokio::fs::write(root.join("pkg/conveyor-web.js"), "console.log(1)")
            .await
            .expect("asset");

        for path in ["/", "/boards", "/runs/01a1"] {
            let response = serve(
                &config(),
                Some(&root),
                None,
                &Method::GET,
                &Uri::from_static(path),
            )
            .await
            .unwrap_or_else(|| panic!("{path} is a UI path"));
            assert_eq!(response.status(), StatusCode::OK, "{path}");
            assert!(
                body_text(response).await.contains("<!doctype html>"),
                "{path}"
            );
        }

        let asset = serve(
            &config(),
            Some(&root),
            None,
            &Method::GET,
            &Uri::from_static("/pkg/conveyor-web.js"),
        )
        .await
        .expect("the asset");
        assert_eq!(
            asset.headers().get(header::CONTENT_TYPE).unwrap(),
            "text/javascript; charset=utf-8"
        );

        // A missing asset is not the SPA entry, and API-shaped paths never reach the site.
        assert!(
            serve(
                &config(),
                Some(&root),
                None,
                &Method::GET,
                &Uri::from_static("/pkg/missing.js")
            )
            .await
            .is_none()
        );
        assert!(
            serve(
                &config(),
                Some(&root),
                None,
                &Method::GET,
                &Uri::from_static("/api/nope")
            )
            .await
            .is_none()
        );
        // Without a root the build is API-only.
        assert!(
            serve(&config(), None, None, &Method::GET, &Uri::from_static("/"))
                .await
                .is_none()
        );

        let _ = tokio::fs::remove_dir_all(&root).await;
    }

    #[tokio::test]
    async fn documents_carry_the_enforcing_policy_and_assets_do_not() {
        let root =
            std::env::temp_dir().join(format!("conveyor-web-unit-csp-{}", std::process::id()));
        tokio::fs::create_dir_all(root.join("pkg"))
            .await
            .expect("the temp site");
        tokio::fs::write(root.join("index.html"), "<!doctype html><title>c</title>")
            .await
            .expect("index");
        tokio::fs::write(root.join("pkg/conveyor-web.js"), "console.log(1)")
            .await
            .expect("asset");

        let document = serve(
            &config(),
            Some(&root),
            None,
            &Method::GET,
            &Uri::from_static("/"),
        )
        .await
        .expect("the entry document");
        assert_eq!(
            document
                .headers()
                .get(header::CONTENT_SECURITY_POLICY)
                .expect("the document's policy"),
            "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; font-src 'self' data:; connect-src 'self' https://auth.example; worker-src 'self' blob:; object-src 'none'; base-uri 'self'; frame-ancestors 'self'; form-action 'self'; report-uri https://csp.nonagentic.ai/csp-report; report-to csp"
        );

        let asset = serve(
            &config(),
            Some(&root),
            None,
            &Method::GET,
            &Uri::from_static("/pkg/conveyor-web.js"),
        )
        .await
        .expect("the asset");
        assert!(
            asset
                .headers()
                .get(header::CONTENT_SECURITY_POLICY)
                .is_none()
        );

        let _ = tokio::fs::remove_dir_all(&root).await;
    }

    #[tokio::test]
    async fn walk_deep_links_serve_the_walk_index() {
        let root =
            std::env::temp_dir().join(format!("conveyor-web-unit-walk-{}", std::process::id()));
        tokio::fs::create_dir_all(root.join("walk/src"))
            .await
            .expect("the walk site");
        tokio::fs::write(root.join("index.html"), "<!doctype html><title>app</title>")
            .await
            .expect("the app index");
        tokio::fs::write(
            root.join("walk/index.html"),
            "<!doctype html><title>walk</title>",
        )
        .await
        .expect("the walk index");
        tokio::fs::write(root.join("walk/src/main.js"), "console.log('walk')")
            .await
            .expect("the walk asset");

        for path in [
            "/walk/",
            "/walk/portfolio",
            "/walk/portfolio/01a1",
            "/walk/board/01a1",
        ] {
            let response = serve(
                &config(),
                Some(&root),
                None,
                &Method::GET,
                &Uri::from_static(path),
            )
            .await
            .unwrap_or_else(|| panic!("{path} is a walk path"));
            assert_eq!(response.status(), StatusCode::OK, "{path}");
            assert!(
                body_text(response).await.contains("<title>walk</title>"),
                "{path} must serve the walk entry, not the operator app"
            );
        }

        let slashless = serve(
            &config(),
            Some(&root),
            None,
            &Method::GET,
            &Uri::from_static("/walk"),
        )
        .await
        .expect("the slashless walk path");
        assert_eq!(slashless.status(), StatusCode::PERMANENT_REDIRECT);
        assert_eq!(slashless.headers().get(header::LOCATION).unwrap(), "/walk/");

        let asset = serve(
            &config(),
            Some(&root),
            None,
            &Method::GET,
            &Uri::from_static("/walk/src/main.js"),
        )
        .await
        .expect("the walk asset");
        assert_eq!(
            asset.headers().get(header::CONTENT_TYPE).unwrap(),
            "text/javascript; charset=utf-8"
        );

        assert!(
            serve(
                &config(),
                Some(&root),
                None,
                &Method::GET,
                &Uri::from_static("/walk/src/missing.js"),
            )
            .await
            .is_none(),
            "a missing walk asset is a 404, never the fallback"
        );
        assert!(
            serve(
                &config(),
                Some(&root),
                None,
                &Method::GET,
                &Uri::from_static("/api/actions"),
            )
            .await
            .is_none(),
            "/api never reaches the walk fallback"
        );

        let _ = tokio::fs::remove_dir_all(&root).await;
    }

    #[tokio::test]
    async fn a_directory_with_an_index_is_served_under_its_trailing_slash() {
        let root =
            std::env::temp_dir().join(format!("conveyor-web-unit-design-{}", std::process::id()));
        tokio::fs::create_dir_all(root.join("design/assets"))
            .await
            .expect("the temp site");
        tokio::fs::create_dir_all(root.join("design/data"))
            .await
            .expect("the design data directory");
        tokio::fs::create_dir_all(root.join("design/architecture/diagrams"))
            .await
            .expect("the design diagram directory");
        tokio::fs::create_dir_all(root.join("pkg"))
            .await
            .expect("a directory without an index");
        tokio::fs::write(root.join("index.html"), "<!doctype html><title>app</title>")
            .await
            .expect("index");
        tokio::fs::write(
            root.join("design/index.html"),
            "<!doctype html><title>design index</title>",
        )
        .await
        .expect("the design index");
        tokio::fs::write(root.join("design/data/coverage.json"), "{}")
            .await
            .expect("the design data file");
        tokio::fs::write(root.join("design/assets/plex.css"), "body{}")
            .await
            .expect("the design asset");
        tokio::fs::write(
            root.join("design/architecture/diagrams/run-sequence.light.svg"),
            "<svg xmlns=\"http://www.w3.org/2000/svg\"></svg>",
        )
        .await
        .expect("the design diagram");
        tokio::fs::write(root.join("pkg/conveyor-web.js"), "console.log(1)")
            .await
            .expect("a site asset");

        // The slashless form redirects, preserving the query: the sub-site's assets are
        // relative, so the document must be served from /design/.
        let response = serve(
            &config(),
            Some(&root),
            None,
            &Method::GET,
            &Uri::from_static("/design"),
        )
        .await
        .expect("the slashless design path");
        assert_eq!(response.status(), StatusCode::PERMANENT_REDIRECT);
        assert_eq!(
            response.headers().get(header::LOCATION).unwrap(),
            "/design/"
        );

        let response = serve(
            &config(),
            Some(&root),
            None,
            &Method::GET,
            &Uri::from_static("/design?tab=portfolio"),
        )
        .await
        .expect("the slashless design path with a query");
        assert_eq!(
            response.headers().get(header::LOCATION).unwrap(),
            "/design/?tab=portfolio"
        );

        let response = serve(
            &config(),
            Some(&root),
            None,
            &Method::GET,
            &Uri::from_static("/design/"),
        )
        .await
        .expect("the design index");
        assert_eq!(response.status(), StatusCode::OK);
        assert!(
            body_text(response)
                .await
                .contains("<title>design index</title>")
        );

        let response = serve(
            &config(),
            Some(&root),
            None,
            &Method::GET,
            &Uri::from_static("/design/data/coverage.json"),
        )
        .await
        .expect("the design data file");
        assert_eq!(response.status(), StatusCode::OK);

        let response = serve(
            &config(),
            Some(&root),
            None,
            &Method::GET,
            &Uri::from_static("/design/assets/plex.css"),
        )
        .await
        .expect("the nested design asset");
        assert_eq!(
            response.headers().get(header::CONTENT_TYPE).unwrap(),
            "text/css; charset=utf-8"
        );

        let response = serve(
            &config(),
            Some(&root),
            None,
            &Method::GET,
            &Uri::from_static("/design/architecture/diagrams/run-sequence.light.svg"),
        )
        .await
        .expect("the nested design diagram");
        assert_eq!(
            response.headers().get(header::CONTENT_TYPE).unwrap(),
            "image/svg+xml"
        );

        // A missing file inside the sub-site is a 404, never the SPA entry.
        assert!(
            serve(
                &config(),
                Some(&root),
                None,
                &Method::GET,
                &Uri::from_static("/design/missing.css")
            )
            .await
            .is_none()
        );

        // A directory without its own index does not become a sub-site: the SPA entry stands.
        for path in ["/pkg", "/boards"] {
            let response = serve(
                &config(),
                Some(&root),
                None,
                &Method::GET,
                &Uri::from_static(path),
            )
            .await
            .unwrap_or_else(|| panic!("{path} is a UI path"));
            assert_eq!(response.status(), StatusCode::OK, "{path}");
            assert!(
                body_text(response).await.contains("<title>app</title>"),
                "{path}"
            );
        }

        let _ = tokio::fs::remove_dir_all(&root).await;
    }

    #[tokio::test]
    async fn config_json_is_generated_with_dev_auth_off_in_production() {
        let response = serve(
            &config(),
            None,
            None,
            &Method::GET,
            &Uri::from_static("/config.json"),
        )
        .await
        .expect("the config");
        assert_eq!(response.status(), StatusCode::OK);
        let body = body_text(response).await;
        assert!(body.contains("\"dev_auth\":false"), "{body}");
        assert!(body.contains("conveyor-web"), "{body}");
    }

    fn game_config() -> SiteConfig {
        SiteConfig {
            issuer: "https://auth.example/realms/conveyor".to_owned(),
            client_id: "conveyor-game".to_owned(),
            dev_auth: false,
            game_url: None,
        }
    }

    fn game_dispatch() -> HostDispatch<'static> {
        HostDispatch {
            game: true,
            walk: false,
            game_public_url: None,
        }
    }

    #[test]
    fn http2_authority_selects_the_same_host_as_http1() {
        let uri = Uri::from_static("https://GAME.example:443/config.json");
        let mut headers = HeaderMap::new();
        assert_eq!(request_host(&headers, &uri), "game.example");
        headers.insert(header::HOST, HeaderValue::from_static("game.example:443"));
        assert_eq!(
            request_host(&headers, &Uri::from_static("/config.json")),
            "game.example"
        );
        assert_eq!(request_host(&HeaderMap::new(), &Uri::from_static("/")), "");
    }

    #[tokio::test]
    async fn game_assets_negotiate_gzip_and_revalidate() {
        let root =
            std::env::temp_dir().join(format!("conveyor-web-game-gzip-{}", std::process::id()));
        tokio::fs::create_dir_all(&root).await.unwrap();
        let file = root.join("game.wasm");
        tokio::fs::write(&file, b"raw").await.unwrap();
        let mut headers = HeaderMap::new();
        headers.insert(
            header::ACCEPT_ENCODING,
            HeaderValue::from_static("br, gzip"),
        );
        let raw = game_asset(&file, "wasm", &Method::GET, &headers)
            .await
            .unwrap();
        assert!(!raw.headers().contains_key(header::CONTENT_ENCODING));
        assert_eq!(body_text(raw).await, "raw");
        tokio::fs::write(root.join("game.wasm.gz"), b"compressed")
            .await
            .unwrap();
        for method in [Method::GET, Method::HEAD] {
            let response = game_asset(&file, "wasm", &method, &headers).await.unwrap();
            assert_eq!(response.headers()[header::CONTENT_TYPE], "application/wasm");
            assert_eq!(response.headers()[header::CONTENT_ENCODING], "gzip");
            assert_eq!(response.headers()[header::VARY], "Accept-Encoding");
            assert_eq!(response.headers()[header::CONTENT_LENGTH], "10");
            let modified = response.headers()[header::LAST_MODIFIED].clone();
            assert_eq!(
                body_text(response).await,
                if method == Method::HEAD {
                    ""
                } else {
                    "compressed"
                }
            );
            let mut cached = headers.clone();
            cached.insert(header::IF_MODIFIED_SINCE, modified);
            let fresh = game_asset(&file, "wasm", &method, &cached).await.unwrap();
            assert_eq!(fresh.status(), StatusCode::NOT_MODIFIED);
            assert_eq!(fresh.headers()[header::VARY], "Accept-Encoding");
        }
        headers.insert(
            header::ACCEPT_ENCODING,
            HeaderValue::from_static("gzip;q=0"),
        );
        let raw = game_asset(&file, "wasm", &Method::GET, &headers)
            .await
            .unwrap();
        assert!(!raw.headers().contains_key(header::CONTENT_ENCODING));
        assert_eq!(body_text(raw).await, "raw");

        headers.insert(header::ACCEPT_ENCODING, HeaderValue::from_static("gzip"));
        std::fs::File::open(root.join("game.wasm.gz"))
            .unwrap()
            .set_modified(std::time::SystemTime::UNIX_EPOCH)
            .unwrap();
        let stale = game_asset(&file, "wasm", &Method::GET, &headers)
            .await
            .unwrap();
        assert_eq!(body_text(stale).await, "raw");
        tokio::fs::remove_file(&file).await.unwrap();
        assert!(
            game_asset(&file, "wasm", &Method::GET, &headers)
                .await
                .is_none()
        );
        let _ = tokio::fs::remove_dir_all(&root).await;
    }

    #[tokio::test]
    async fn the_game_host_serves_the_game_tree() {
        let root =
            std::env::temp_dir().join(format!("conveyor-web-unit-game-{}", std::process::id()));
        tokio::fs::create_dir_all(root.join("game/pkg"))
            .await
            .expect("the game tree");
        tokio::fs::write(
            root.join("index.html"),
            "<!doctype html><title>operator</title>",
        )
        .await
        .expect("the operator index");
        tokio::fs::write(
            root.join("game/index.html"),
            "<!doctype html><title>game</title>",
        )
        .await
        .expect("the game index");
        tokio::fs::write(root.join("game/platform.js"), "console.log('game')")
            .await
            .expect("the platform bridge");
        let wasm = b"\0asm\x01\0\0\0";
        tokio::fs::write(root.join("game/pkg/walk_game_bg.wasm"), wasm)
            .await
            .expect("the game wasm");

        // Every non-asset path is the game entry, never the operator index.
        for path in ["/", "/portfolio", "/board/01a1"] {
            let response = serve_host(
                &game_config(),
                game_dispatch(),
                Some(&root),
                None,
                &Method::GET,
                &Uri::from_static(path),
                &HeaderMap::new(),
            )
            .await
            .unwrap_or_else(|| panic!("{path} is a game path"));
            assert_eq!(response.status(), StatusCode::OK, "{path}");
            let body = body_text(response).await;
            assert!(body.contains("<title>game</title>"), "{path}: {body}");
        }

        let platform = serve_host(
            &game_config(),
            game_dispatch(),
            Some(&root),
            None,
            &Method::GET,
            &Uri::from_static("/platform.js"),
            &HeaderMap::new(),
        )
        .await
        .expect("the platform bridge");
        assert_eq!(platform.status(), StatusCode::OK);
        assert_eq!(
            platform.headers().get(header::CONTENT_TYPE).unwrap(),
            "text/javascript; charset=utf-8"
        );
        assert_eq!(body_text(platform).await, "console.log('game')");

        let wasm_response = serve_host(
            &game_config(),
            game_dispatch(),
            Some(&root),
            None,
            &Method::GET,
            &Uri::from_static("/pkg/walk_game_bg.wasm"),
            &HeaderMap::new(),
        )
        .await
        .expect("the game wasm");
        assert_eq!(wasm_response.status(), StatusCode::OK);
        assert_eq!(
            wasm_response.headers().get(header::CONTENT_TYPE).unwrap(),
            "application/wasm"
        );
        let bytes = axum::body::to_bytes(wasm_response.into_body(), usize::MAX)
            .await
            .expect("the wasm body");
        assert_eq!(&bytes[..], &wasm[..]);

        assert!(
            serve_host(
                &game_config(),
                game_dispatch(),
                Some(&root),
                None,
                &Method::GET,
                &Uri::from_static("/pkg/missing.js"),
                &HeaderMap::new(),
            )
            .await
            .is_none(),
            "a missing game asset is a 404, never the entry"
        );

        // `/config.json` answers the game client, without needing a web root.
        let response = serve_host(
            &game_config(),
            game_dispatch(),
            None,
            None,
            &Method::GET,
            &Uri::from_static("/config.json"),
            &HeaderMap::new(),
        )
        .await
        .expect("the config");
        let body = body_text(response).await;
        assert!(body.contains("conveyor-game"), "{body}");

        // A legacy /walk path on the game host goes to the same host's root remainder.
        let legacy = serve_host(
            &game_config(),
            game_dispatch(),
            None,
            None,
            &Method::GET,
            &Uri::from_static("/walk/portfolio?x=1"),
            &HeaderMap::new(),
        )
        .await
        .expect("the legacy redirect");
        assert_eq!(legacy.status(), StatusCode::PERMANENT_REDIRECT);
        assert_eq!(
            legacy.headers().get(header::LOCATION).unwrap(),
            "/portfolio?x=1"
        );

        let _ = tokio::fs::remove_dir_all(&root).await;
    }

    #[tokio::test]
    async fn the_game_host_walk_prefix_maps_to_the_game() {
        let response = serve_host(
            &game_config(),
            game_dispatch(),
            None,
            None,
            &Method::GET,
            &Uri::from_static("/walk/portfolio"),
            &HeaderMap::new(),
        )
        .await
        .expect("the legacy redirect");
        assert_eq!(response.status(), StatusCode::PERMANENT_REDIRECT);
        assert_eq!(
            response.headers().get(header::LOCATION).unwrap(),
            "/portfolio"
        );
    }

    #[tokio::test]
    async fn the_walk_host_serves_the_walk_tree_at_the_root() {
        let root =
            std::env::temp_dir().join(format!("conveyor-web-unit-walkhost-{}", std::process::id()));
        tokio::fs::create_dir_all(root.join("src"))
            .await
            .expect("the operator src");
        tokio::fs::create_dir_all(root.join("walk/src"))
            .await
            .expect("the walk src");
        tokio::fs::create_dir_all(root.join("walk/data"))
            .await
            .expect("the walk data");
        tokio::fs::write(
            root.join("index.html"),
            "<!doctype html><title>operator</title>",
        )
        .await
        .expect("operator index");
        tokio::fs::write(root.join("src/main.js"), "console.log('operator')")
            .await
            .expect("operator asset");
        tokio::fs::write(
            root.join("walk/index.html"),
            "<!doctype html><title>walk</title>",
        )
        .await
        .expect("walk index");
        tokio::fs::write(root.join("walk/style.css"), "body{}")
            .await
            .expect("walk style");
        tokio::fs::write(root.join("walk/src/main.js"), "console.log('walk')")
            .await
            .expect("walk asset");
        tokio::fs::write(root.join("walk/data/world.json"), "{\"rooms\":[]}")
            .await
            .expect("walk data");

        let dispatch = HostDispatch {
            game: false,
            walk: true,
            game_public_url: Some("https://game.nonagentic.ai"),
        };
        // Deep links, including the walk's own /design/* routes, serve the walk SPA entry —
        // never the operator index and never a 308 to the public game host.
        for path in ["/", "/portfolio", "/design/adm", "/boards"] {
            let response = serve_host(
                &game_config(),
                dispatch,
                Some(&root),
                None,
                &Method::GET,
                &Uri::from_static(path),
                &HeaderMap::new(),
            )
            .await
            .unwrap_or_else(|| panic!("{path} is a walk path"));
            assert_eq!(response.status(), StatusCode::OK, "{path}");
            let body = body_text(response).await;
            assert!(body.contains("<title>walk</title>"), "{path}: {body}");
        }

        for (path, content_type, body) in [
            ("/style.css", "text/css; charset=utf-8", "body{}"),
            (
                "/src/main.js",
                "text/javascript; charset=utf-8",
                "console.log('walk')",
            ),
            (
                "/data/world.json",
                "application/json; charset=utf-8",
                "{\"rooms\":[]}",
            ),
        ] {
            let response = serve_host(
                &game_config(),
                dispatch,
                Some(&root),
                None,
                &Method::GET,
                &Uri::from_static(path),
                &HeaderMap::new(),
            )
            .await
            .unwrap_or_else(|| panic!("{path} is a walk asset"));
            assert_eq!(response.status(), StatusCode::OK, "{path}");
            assert_eq!(
                response.headers().get(header::CONTENT_TYPE).unwrap(),
                content_type,
                "{path}"
            );
            assert_eq!(body_text(response).await, body, "{path}");
        }

        assert!(
            serve_host(
                &game_config(),
                dispatch,
                Some(&root),
                None,
                &Method::GET,
                &Uri::from_static("/src/missing.js"),
                &HeaderMap::new(),
            )
            .await
            .is_none(),
            "a missing walk asset is a 404, never the SPA entry"
        );

        // The legacy prefix on the walk host maps to the same host's root.
        let legacy = serve_host(
            &game_config(),
            dispatch,
            None,
            None,
            &Method::GET,
            &Uri::from_static("/walk/portfolio?x=1"),
            &HeaderMap::new(),
        )
        .await
        .expect("the legacy redirect");
        assert_eq!(legacy.status(), StatusCode::PERMANENT_REDIRECT);
        assert_eq!(
            legacy.headers().get(header::LOCATION).unwrap(),
            "/portfolio?x=1"
        );

        let _ = tokio::fs::remove_dir_all(&root).await;
    }

    #[tokio::test]
    async fn the_operator_host_redirects_walk_to_the_configured_game_origin() {
        let dispatch = HostDispatch {
            game: false,
            walk: false,
            game_public_url: Some("https://game.nonagentic.ai"),
        };
        for (path, want) in [
            ("/walk", "https://game.nonagentic.ai/"),
            ("/walk/", "https://game.nonagentic.ai/"),
            ("/walk/portfolio", "https://game.nonagentic.ai/portfolio"),
            (
                "/walk/portfolio?x=1",
                "https://game.nonagentic.ai/portfolio?x=1",
            ),
            (
                "/walk/src/main.js",
                "https://game.nonagentic.ai/src/main.js",
            ),
        ] {
            let response = serve_host(
                &config(),
                dispatch,
                None,
                None,
                &Method::GET,
                &Uri::from_static(path),
                &HeaderMap::new(),
            )
            .await
            .unwrap_or_else(|| panic!("{path} is a redirect"));
            assert_eq!(response.status(), StatusCode::PERMANENT_REDIRECT, "{path}");
            assert_eq!(
                response.headers().get(header::LOCATION).unwrap(),
                want,
                "{path}"
            );
        }
    }

    #[test]
    fn the_game_host_gate_refuses_only_operator_surfaces() {
        assert!(is_operator_surface("/mcp"));
        assert!(is_operator_surface("/mcp/"));
        assert!(is_operator_surface("/design"));
        assert!(is_operator_surface("/design/data/snapshot.js"));
        assert!(!is_operator_surface("/"));
        assert!(!is_operator_surface("/portfolio"));
        assert!(!is_operator_surface("/api/actions"));
        assert!(!is_operator_surface("/config.json"));
        assert!(!is_operator_surface("/health/ready"));
    }

    #[test]
    fn a_traversal_path_cannot_escape_the_root() {
        assert!(sanitize("/../../etc/passwd").is_none());
        assert!(sanitize("/a/../../b").is_none());
        assert_eq!(sanitize("/pkg/app.js"), Some(PathBuf::from("pkg/app.js")));
        assert_eq!(sanitize("/"), Some(PathBuf::new()));
    }

    /// An image root and a live pack root side by side, under a base unique to the test: the
    /// tests share one process, so the process id alone is not unique.
    async fn design_pack_roots(tag: &str) -> (PathBuf, PathBuf, PathBuf) {
        let base =
            std::env::temp_dir().join(format!("conveyor-web-unit-{tag}-{}", std::process::id()));
        let image = base.join("image");
        let live = base.join("live");
        tokio::fs::create_dir_all(&image)
            .await
            .expect("the image root");
        tokio::fs::create_dir_all(&live)
            .await
            .expect("the live root");
        (base, image, live)
    }

    /// design-pack-P1.1: a file the live pack carries is served from it, not from the image.
    #[tokio::test]
    async fn design_pack_live_root_wins() {
        let (base, image, live) = design_pack_roots("live-wins").await;
        tokio::fs::create_dir_all(image.join("design/docs"))
            .await
            .expect("the image control directory");
        tokio::fs::create_dir_all(live.join("design/docs"))
            .await
            .expect("the live control directory");
        tokio::fs::write(
            image.join("design/docs/control.json"),
            r#"{"measured_at":"older-image"}"#,
        )
        .await
        .expect("the image reading");
        tokio::fs::write(
            live.join("design/docs/control.json"),
            r#"{"measured_at":"newer-live"}"#,
        )
        .await
        .expect("the live reading");

        let response = serve(
            &config(),
            Some(&image),
            Some(&live),
            &Method::GET,
            &Uri::from_static("/design/docs/control.json"),
        )
        .await
        .expect("the live control reading");
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response.headers().get(header::CONTENT_TYPE).unwrap(),
            "application/json; charset=utf-8"
        );
        assert_eq!(
            body_text(response).await,
            tokio::fs::read_to_string(live.join("design/docs/control.json"))
                .await
                .expect("the live file"),
            "the served bytes are the live root's bytes"
        );

        let _ = tokio::fs::remove_dir_all(&base).await;
    }

    /// design-pack-P1.2: a file the live pack lacks is answered from the image, unchanged.
    #[tokio::test]
    async fn design_pack_image_fallback() {
        let (base, image, live) = design_pack_roots("image-fallback").await;
        tokio::fs::create_dir_all(image.join("design"))
            .await
            .expect("the image design directory");
        tokio::fs::create_dir_all(live.join("design"))
            .await
            .expect("the live design directory");
        tokio::fs::write(image.join("design/docs.css"), "body{}")
            .await
            .expect("the image asset");
        tokio::fs::write(live.join("design/live-only.js"), "window.live = true;")
            .await
            .expect("a live-only asset");

        // The live root is configured and carries the sibling file, yet the missing file still
        // comes from the image bytes unchanged.
        let response = serve(
            &config(),
            Some(&image),
            Some(&live),
            &Method::GET,
            &Uri::from_static("/design/docs.css"),
        )
        .await
        .expect("the image fallback");
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            body_text(response).await,
            tokio::fs::read_to_string(image.join("design/docs.css"))
                .await
                .expect("the image file"),
            "the image bytes are served unchanged"
        );

        // The fallback is per path: the live pack still answers what it does carry.
        let response = serve(
            &config(),
            Some(&image),
            Some(&live),
            &Method::GET,
            &Uri::from_static("/design/live-only.js"),
        )
        .await
        .expect("the live asset");
        assert_eq!(body_text(response).await, "window.live = true;");

        let _ = tokio::fs::remove_dir_all(&base).await;
    }

    /// design-pack-P1.3: with no configured live root the image pack answers as it did before.
    #[tokio::test]
    async fn design_pack_unset_serves_image() {
        let (base, image, live) = design_pack_roots("unset").await;
        tokio::fs::create_dir_all(image.join("design"))
            .await
            .expect("the image design directory");
        tokio::fs::create_dir_all(live.join("design"))
            .await
            .expect("the live design directory");
        tokio::fs::write(
            image.join("design/index.html"),
            "<!doctype html><title>image pack</title>",
        )
        .await
        .expect("the image index");
        // The live tree exists on disk but is not configured: only the setting selects it.
        tokio::fs::write(
            live.join("design/index.html"),
            "<!doctype html><title>live pack</title>",
        )
        .await
        .expect("the live index");

        let response = serve(
            &config(),
            Some(&image),
            None,
            &Method::GET,
            &Uri::from_static("/design/"),
        )
        .await
        .expect("the image directory index");
        assert_eq!(response.status(), StatusCode::OK);
        assert!(
            body_text(response)
                .await
                .contains("<title>image pack</title>")
        );

        // The slashless form keeps its redirect: the sub-site's assets are relative.
        let response = serve(
            &config(),
            Some(&image),
            None,
            &Method::GET,
            &Uri::from_static("/design"),
        )
        .await
        .expect("the slashless design path");
        assert_eq!(response.status(), StatusCode::PERMANENT_REDIRECT);
        assert_eq!(
            response.headers().get(header::LOCATION).unwrap(),
            "/design/"
        );

        let _ = tokio::fs::remove_dir_all(&base).await;
    }

    /// design-pack-P1.4: a `..` path is refused before either root is joined.
    #[tokio::test]
    async fn design_pack_refuses_traversal() {
        let (base, image, live) = design_pack_roots("traversal").await;
        tokio::fs::create_dir_all(image.join("design"))
            .await
            .expect("the image design directory");
        tokio::fs::write(
            image.join("design/ok.html"),
            "<!doctype html><title>ok</title>",
        )
        .await
        .expect("the image page");
        // A file outside both roots whose path a traversal would land on if `sanitize` let a
        // `..` through: `design/../..` from either root reaches the base directory.
        tokio::fs::write(
            base.join("outside.html"),
            "<!doctype html><title>outside</title>",
        )
        .await
        .expect("the outside file");

        for path in [
            "/design/../outside.html",
            "/design/../../outside.html",
            "/design/docs/../../outside.html",
        ] {
            assert!(
                serve(
                    &config(),
                    Some(&image),
                    Some(&live),
                    &Method::GET,
                    &Uri::from_static(path),
                )
                .await
                .is_none(),
                "{path} must be refused, never resolved against either root"
            );
        }

        // The same seam still serves a clean path: the refusal is the traversal, not the route.
        let response = serve(
            &config(),
            Some(&image),
            Some(&live),
            &Method::GET,
            &Uri::from_static("/design/ok.html"),
        )
        .await
        .expect("a clean design path");
        assert_eq!(response.status(), StatusCode::OK);
        assert!(
            !body_text(response).await.contains("<title>outside</title>"),
            "no file outside either root is read"
        );

        let _ = tokio::fs::remove_dir_all(&base).await;
    }

    /// The ways in which the test below writes a path; it also combines every two of them.
    const WAYS: [fn(&str) -> String; 16] = [
        |path| path.to_owned(),
        |path| format!("/{path}"),
        |path| path.replacen("design/", "design//", 1),
        |path| format!("{path}/"),
        |path| format!("{path}//"),
        |path| format!("{path}/."),
        |path| path.replacen("design/", "design/./", 1),
        |path| path.replacen("design/", "design/docs/../", 1),
        |path| path.replacen("design/", "design/%2e%2e/design/", 1),
        |path| path.replacen("design/", "design%2F", 1),
        |path| path.replacen("design/", "design%252f", 1),
        |path| path.replacen('.', "%2E", 1),
        |path| path.replacen("design", "%64esign", 1),
        |path| path.replacen("design/", "design\\", 1),
        |path| path.to_uppercase(),
        |path| format!("{path}."),
    ];

    /// @verify=DPATH.1 — the static lookup leaves the paths of the live route to it, for GET and HEAD.
    #[tokio::test]
    async fn both_routes_read_a_path_the_same_way() {
        let (base, image, live) = design_pack_roots("one-reading").await;
        let id = uuid::Uuid::nil();
        let files = [
            "design/data/snapshot.js".to_owned(),
            "design/data/programme.json".to_owned(),
            "design/data/programme.csv".to_owned(),
            "design/data/standards.json".to_owned(),
            "design/data/standards.js".to_owned(),
            "design/data/issues.json".to_owned(),
            "design/docs/outputs.js".to_owned(),
            format!("design/docs/output-{id}.html"),
            format!("design/docs/attachment-{id}"),
            format!("design/docs/attachment-{id}.pdf"),
        ];
        for root in [&image, &live] {
            for folder in ["design/data", "design/docs/standards"] {
                tokio::fs::create_dir_all(root.join(folder))
                    .await
                    .expect("a folder");
            }
            for file in files.iter().map(String::as_str).chain([
                "index.html",
                "design/docs/control.json",
                "design/docs/standards/std-made-up.html",
            ]) {
                tokio::fs::write(root.join(file), "a file")
                    .await
                    .expect("a file");
            }
        }
        let status = async |path: &str, method: &Method| {
            let uri: Uri = path.parse().expect("a uri");
            serve(&config(), Some(&image), Some(&live), method, &uri)
                .await
                .map(|response| response.status())
        };
        for file in &files {
            for first in WAYS {
                for second in WAYS {
                    let path = second(&first(&format!("/{file}")));
                    for method in [Method::GET, Method::HEAD] {
                        assert_eq!(status(&path, &method).await, None, "{method} {path}");
                    }
                }
            }
        }

        // The files beside them, and the declared fallback of a standards page, still answer.
        for path in [
            "/design/docs/control.json",
            "/design//docs/control.json",
            "/design/docs/standards/std-made-up.html",
            "/design/docs//standards/std-made-up.html",
        ] {
            let found = status(path, &Method::GET).await;
            assert_eq!(found, Some(StatusCode::OK), "{path}");
        }
        for path in [
            "/design/docs/standards/STD-MADE-UP.HTML",
            "/design/docs/standards/std-made-up.html.",
            "/design/docs/standards%2Fstd-made-up.html",
            "/design/docs/standards\\std-made-up.html",
        ] {
            assert_eq!(status(path, &Method::GET).await, None, "{path}");
        }
        let _ = tokio::fs::remove_dir_all(&base).await;
    }

    /// The target of the redirect for `path` with the query `x=1`, or `None` when it has another
    /// answer.
    async fn redirect_target(
        root: &Path,
        dispatch: HostDispatch<'_>,
        path: &str,
    ) -> Option<String> {
        let uri: Uri = format!("{path}?x=1").parse().expect("a uri");
        let headers = HeaderMap::new();
        let response = serve_host(
            &config(),
            dispatch,
            Some(root),
            None,
            &Method::GET,
            &uri,
            &headers,
        )
        .await?;
        let target = response.headers().get(header::LOCATION)?;
        assert_eq!(response.status(), StatusCode::PERMANENT_REDIRECT, "{path}");
        Some(target.to_str().expect("the target").to_owned())
    }

    /// @verify=DPATH.5 — one way of reading paths, also for the legacy prefix: every redirect has a
    /// target on its own host and keeps the query.
    #[tokio::test]
    async fn a_redirect_reads_a_path_the_same_way() {
        let (base, image, _) = design_pack_roots("redirects").await;
        tokio::fs::create_dir_all(image.join("design"))
            .await
            .expect("a folder");
        tokio::fs::write(image.join("design/index.html"), "a file")
            .await
            .expect("a file");
        for (rest, plain) in [
            ("", "/"),
            ("/", "/"),
            ("/portfolio", "/portfolio"),
            ("/portfolio//a", "/portfolio//a"),
            ("//example.test", "/example.test"),
            ("///example.test/a", "/example.test/a"),
            ("/\\example.test", "/example.test"),
            ("/\\/example.test", "/example.test"),
            ("//\\\\example.test", "/example.test"),
            ("/%2Fexample.test", "/%2Fexample.test"),
            ("/%5Cexample.test", "/%5Cexample.test"),
            ("/%09/example.test", "/%09/example.test"),
        ] {
            let path = format!("/walk{rest}");
            for game in [true, false] {
                let legacy = HostDispatch {
                    game,
                    walk: !game,
                    game_public_url: None,
                };
                assert_eq!(
                    redirect_target(&image, legacy, &path).await,
                    Some(format!("{plain}?x=1")),
                    "{path}"
                );
            }
            let operator = HostDispatch {
                game_public_url: Some("https://game.test"),
                ..HostDispatch::operator()
            };
            assert_eq!(
                redirect_target(&image, operator, &path).await,
                Some(format!("https://game.test{plain}?x=1")),
                "{path}"
            );
        }
        for path in ["/design", "//design", "///design", "/./design"] {
            assert_eq!(
                redirect_target(&image, HostDispatch::operator(), path).await,
                Some("/design/?x=1".to_owned()),
                "{path}"
            );
        }
        // A request line cannot hold these characters; the function does not rely on that.
        for path in [
            "\t/example.test",
            "/\n/example.test",
            "\\\r\t\\ example.test",
        ] {
            assert_eq!(super::on_this_host(path), "/example.test", "{path:?}");
        }
        let _ = tokio::fs::remove_dir_all(&base).await;
    }

    /// @verify=DPATH.6 — the legacy prefix can occur more than once. Each redirect leads to the next,
    /// every step is on a configured host, and the last one keeps the query.
    #[tokio::test]
    async fn a_chain_of_redirects_stays_on_the_configured_hosts() {
        const GAME: &str = "https://game.test";
        let (base, image, _) = design_pack_roots("redirect-chain").await;
        for (path, last) in [
            ("/walk/walk//example.test/a", "/example.test/a"),
            ("/walk//walk//example.test/a", "/example.test/a"),
            ("/walk/walk/walk/walk//example.test/a", "/example.test/a"),
            ("/walk/walk/\\example.test/a", "/example.test/a"),
            ("/walk/\\walk/\\/example.test/a", "/example.test/a"),
            ("/walk/walk/%2Fexample.test/a", "/%2Fexample.test/a"),
            ("/walk/walk%2F/example.test/a", "/walk%2F/example.test/a"),
            ("/walk/walk/%5C%5Cexample.test", "/%5C%5Cexample.test"),
            ("/walk/walk", "/"),
        ] {
            let operator = HostDispatch {
                game_public_url: Some(GAME),
                ..HostDispatch::operator()
            };
            let first = redirect_target(&image, operator, path)
                .await
                .expect("the first redirect");
            let mut target = first.strip_prefix(GAME).expect("the game host").to_owned();
            for _ in 0..8 {
                assert!(target.starts_with('/'), "{path} leads to {target}");
                assert!(!target[1..].starts_with(['/', '\\']), "{path}: {target}");
                let plain = target.strip_suffix("?x=1").expect("the query").to_owned();
                let game = HostDispatch {
                    game: true,
                    walk: false,
                    game_public_url: Some(GAME),
                };
                match redirect_target(&image, game, &plain).await {
                    Some(next) => target = next,
                    None => break,
                }
            }
            assert_eq!(target, format!("{last}?x=1"), "{path}");
        }
        let _ = tokio::fs::remove_dir_all(&base).await;
    }
}
