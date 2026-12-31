//! The platform runtime (F-UI6): the in-memory session, the manifest cache, the reads and
//! writes, the SSE subscription and the route state.
//!
//! Everything lives in a thread-local `RefCell` rather than a Bevy `Resource`: the bridge
//! handles and closures the JS side holds are not `Send`, and wasm is single-threaded, so a
//! resource would only add a lie. The Bevy systems ([`super::plugin`]) call in here; the
//! [`bridge`](super::bridge) surface publishes the state out.
//!
//! The token is a field of `Runtime` and nowhere else: it is never written to sessionStorage,
//! localStorage or the URL. The PKCE verifier and state do go to sessionStorage for the round
//! trip (they are not credentials), and the one-time code is stripped from the address bar
//! before the exchange.

use std::cell::RefCell;

use serde_json::{Value, json};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::{JsFuture, spawn_local};

use super::{manifest, pkce, problem, route, session, sse, tenant};

/// The PKCE verifier's sessionStorage key (cleared when the callback is consumed).
const VERIFIER_KEY: &str = "conveyor.walk.pkce.verifier";
/// The PKCE state's sessionStorage key.
const STATE_KEY: &str = "conveyor.walk.pkce.state";
/// The fragment a signed-out deep link restores after the callback.
const RETURN_KEY: &str = "conveyor.walk.return";
/// The development principal the sign-in button uses (`POST /__dev/login`).
const DEV_LOGIN: &str = "alice";

/// The bridge's lifecycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Status {
    /// The boot sequence is running.
    #[default]
    Booting,
    /// No session: the panel offers sign-in.
    SignedOut,
    /// `/api/me` answered with several memberships and no active tenant: the panel offers the
    /// choice, and nothing is loaded until one is named (the server never guesses — #1546).
    TenantRequired,
    /// `/api/me` answered; the manifest and the read model were loaded.
    SignedIn,
    /// The boot sequence failed; `error` says how.
    Error,
}

impl Status {
    /// The JSON word the bridge publishes.
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Booting => "booting",
            Status::SignedOut => "signed-out",
            Status::TenantRequired => "tenant-required",
            Status::SignedIn => "signed-in",
            Status::Error => "error",
        }
    }
}

/// One row of the read model the panel shows.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Decision {
    /// The asset id.
    pub id: String,
    /// The title.
    pub title: String,
    /// The optimistic-concurrency version (the next write's `If-Match`).
    pub version: i64,
}

/// The whole bridge state, in memory for the life of the page.
#[derive(Default)]
pub struct Runtime {
    /// Bumped on every change; the panel rebuilds when it moves.
    pub revision: u64,
    /// The lifecycle.
    pub status: Status,
    /// `dev`, `oidc` or `none`, from `/config.json`.
    pub auth_mode: &'static str,
    /// The issuer and client id `/config.json` named.
    pub issuer: String,
    /// The public client id.
    pub client_id: String,
    /// The access token — memory only, never serialised to storage or a URL.
    pub token: Option<String>,
    /// The active tenant id (sent as `X-Active-Tenant`).
    pub tenant: Option<String>,
    /// The principal's display name and subject.
    pub principal: Option<(String, String)>,
    principal_id: Option<String>,
    /// The active tenant's slug, for display.
    pub tenant_slug: String,
    /// Every tenant the principal belongs to (`/api/me`), in the server's order. The chooser
    /// draws these; a choice must name one of their ids.
    pub memberships: Vec<tenant::Membership>,
    /// The role-filtered manifest.
    pub manifest: Vec<manifest::ManifestEntry>,
    /// The read model (`decisions.list`).
    pub decisions: Vec<Decision>,
    /// The read model's generation: only the newest read may apply its answer, so a slow
    /// boot read can never overwrite a write's refetch.
    pub read_generation: u64,
    /// The record a write just produced (the edit button's subject).
    pub selected: Option<Decision>,
    /// The current route (what the URL says).
    pub route: route::Route,
    /// Whether the page loaded with a floor, room or destination in its address bar.
    pub boot_deep_link: bool,
    /// The subscribed topic, if a stream is open.
    pub sse_topic: Option<String>,
    /// The JS stream id, if a stream is open.
    pub sse_handle: Option<i32>,
    /// Complete frames received.
    pub sse_frames: u32,
    /// The last frame's event type.
    pub sse_last: String,
    /// The last real frame's id (the resume cursor).
    pub sse_last_id: String,
    /// The unconsumed SSE tail.
    pub sse_buffer: String,
    /// The last refusal, verbatim.
    pub problem: Option<problem::Problem>,
    /// A boot-level failure (no session, not a server refusal).
    pub error: Option<String>,
    /// Writes issued through the bridge.
    pub writes: u32,
    /// A fragment the browser restored; the plugin applies it to the world.
    pub pop: Option<String>,
    /// The PKCE callback read from the address bar at Startup (consumed by the boot task).
    pub pending_callback: Option<Value>,
    /// A route the plugin applied but the world has not caught up with yet (history must not
    /// push the old world's route over the restored deep link while it does).
    pub route_pending: bool,
    /// Whether the history has been written once (the first write replaces, never pushes).
    pub pushed: bool,
    /// The number of decisions the panel has drawn (a stable, human-visible count).
    pub listed: usize,
}

impl Runtime {
    /// The authenticated app_user id used by attendance and position records.
    pub fn principal_id(&self) -> Option<&str> {
        self.principal_id.as_deref()
    }
}

/// Only an anonymous guest or a fresh offline boot may use local samples.
/// A failed sign-in, tenant selection or lost manifest must never substitute samples.
pub(crate) fn demo_available() -> bool {
    with(|rt| {
        (rt.status == Status::SignedOut || (rt.status == Status::Error && rt.auth_mode.is_empty()))
            && rt.token.is_none()
            && rt.principal.is_none()
            && rt.tenant.is_none()
            && rt.manifest.is_empty()
            && rt.memberships.is_empty()
            && rt.problem.is_none()
    })
}

/// Scope for keeping tenant-specific UI data and in-flight requests independent.
pub fn session_key() -> Option<(String, String)> {
    with(|rt| {
        if rt.status != Status::SignedIn {
            return None;
        }
        let principal = rt.principal_id().unwrap_or(&rt.principal.as_ref()?.1);
        Some((rt.tenant.clone()?, principal.to_owned()))
    })
}

thread_local! {
    static RT: RefCell<Runtime> = RefCell::new(Runtime::default());
    /// The live SSE callback. One stream at a time; replaced on re-subscribe.
    static SSE_CALLBACK: RefCell<Option<Closure<dyn FnMut(JsValue)>>> = const { RefCell::new(None) };
    /// The `popstate` callback, installed once at boot.
    static POP_CALLBACK: RefCell<Option<Closure<dyn FnMut(JsValue)>>> = const { RefCell::new(None) };
}

/// Reads the runtime.
pub fn with<R>(f: impl FnOnce(&mut Runtime) -> R) -> R {
    RT.with(|rt| f(&mut rt.borrow_mut()))
}

/// The current revision (what the panel rebuild watches).
pub fn revision() -> u64 {
    with(|rt| rt.revision)
}

fn touch() {
    with(|rt| rt.revision += 1);
}

// ── the JS bridge ─────────────────────────────────────────────────────────────────────────

fn error_text(value: &JsValue) -> String {
    value
        .as_string()
        .or_else(|| js_sys::JSON::stringify(value).ok().map(String::from))
        .unwrap_or_else(|| "the bridge failed".to_string())
}

/// The host page installs the module's namespace as `__platform` (see `web/index.html`).
fn bridge_function(name: &str) -> Result<js_sys::Function, String> {
    let global = js_sys::global();
    let module = js_sys::Reflect::get(&global, &JsValue::from_str("__platform"))
        .map_err(|_| "the host page did not install __platform".to_string())?;
    let value = js_sys::Reflect::get(&module, &JsValue::from_str(name))
        .map_err(|_| format!("platform.{name} is absent"))?;
    value
        .dyn_into::<js_sys::Function>()
        .map_err(|_| format!("platform.{name} is not a function"))
}

fn call(name: &str, args: &[JsValue]) -> Result<JsValue, String> {
    let function = bridge_function(name)?;
    let list = js_sys::Array::new();
    for arg in args {
        list.push(arg);
    }
    function
        .apply(&JsValue::NULL, &list)
        .map_err(|error| error_text(&error))
}

async fn call_async(name: &str, args: &[JsValue]) -> Result<JsValue, String> {
    let value = call(name, args)?;
    let promise: js_sys::Promise = value
        .dyn_into()
        .map_err(|_| format!("platform.{name} did not return a promise"))?;
    JsFuture::from(promise)
        .await
        .map_err(|error| error_text(&error))
}

/// Unwraps the bridge's `{ok, value}` / `{ok, error}` envelope.
fn envelope(value: JsValue) -> Result<Value, String> {
    let text = value
        .as_string()
        .ok_or_else(|| "the bridge returned a non-string".to_string())?;
    let parsed: Value = serde_json::from_str(&text).map_err(|error| error.to_string())?;
    if parsed.get("ok").and_then(Value::as_bool) == Some(true) {
        Ok(parsed.get("value").cloned().unwrap_or(Value::Null))
    } else {
        Err(parsed
            .get("error")
            .and_then(Value::as_str)
            .unwrap_or("the bridge failed")
            .to_string())
    }
}

fn string_call(name: &str) -> String {
    call(name, &[])
        .ok()
        .and_then(|value| value.as_string())
        .unwrap_or_default()
}

fn bool_call(name: &str, argument: &str) -> bool {
    call(name, &[JsValue::from_str(argument)])
        .ok()
        .map(|value| value.as_bool().unwrap_or(false))
        .unwrap_or(false)
}

// ── requests ─────────────────────────────────────────────────────────────────────────────

/// A response the bridge delivered: status and text body.
struct Reply {
    status: u16,
    body: String,
}

async fn request(
    method: &str,
    path: &str,
    headers: &[(String, String)],
    body: Option<String>,
) -> Result<Reply, String> {
    let mut map = serde_json::Map::new();
    for (name, value) in headers {
        map.insert(name.clone(), Value::String(value.clone()));
    }
    let spec = json!({
        "method": method,
        "path": path,
        "headers": map,
        "body": body,
    });
    let value = call_async("request", &[JsValue::from_str(&spec.to_string())]).await?;
    let value = envelope(value)?;
    Ok(Reply {
        status: value.get("status").and_then(Value::as_u64).unwrap_or(0) as u16,
        body: value
            .get("body")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
    })
}

fn session_headers() -> Vec<(String, String)> {
    with(|rt| session::headers(rt.token.as_deref(), rt.tenant.as_deref()))
}

fn json_headers(extra: &[(&str, &str)]) -> Vec<(String, String)> {
    let mut headers = session_headers();
    for (name, value) in extra {
        headers.push((name.to_string(), value.to_string()));
    }
    headers
}

/// Invokes one action (`POST /api/actions/{name}/invocations`) and returns its `output`.
/// A refusal becomes the mapped problem, verbatim (SPEC §5).
async fn invoke(
    name: &str,
    input: Value,
    if_match: Option<i64>,
    idempotency_key: Option<&str>,
) -> Result<Value, problem::Problem> {
    invoke_with(name, input, if_match, idempotency_key, None).await
}

/// The same call with the `approval_id` a destructive action carries in its body.
async fn invoke_with(
    name: &str,
    input: Value,
    if_match: Option<i64>,
    idempotency_key: Option<&str>,
    approval_id: Option<&str>,
) -> Result<Value, problem::Problem> {
    let headers = session::with_idempotency_key(
        session::with_if_match(
            json_headers(&[("content-type", "application/json")]),
            if_match,
        ),
        idempotency_key,
    );
    let body = match approval_id.filter(|value| !value.is_empty()) {
        Some(approval_id) => json!({ "input": input, "approval_id": approval_id }),
        None => json!({ "input": input }),
    }
    .to_string();
    let path = format!("/api/actions/{name}/invocations");
    match request("POST", &path, &headers, Some(body)).await {
        Ok(reply) if (200..300).contains(&reply.status) => {
            let value: Value = serde_json::from_str(&reply.body).unwrap_or(Value::Null);
            Ok(value.get("output").cloned().unwrap_or(value))
        }
        Ok(reply) => Err(problem::Problem::from_body(reply.status, &reply.body)),
        Err(message) => Err(problem::Problem {
            status: 0,
            detail: message,
            ..Default::default()
        }),
    }
}

/// Keep one key for retries of the same draft within an open notebook.
#[derive(Clone)]
pub(crate) struct DocumentDraft {
    pub input: Value,
    key: Option<String>,
}

impl DocumentDraft {
    pub fn new(input: Value) -> Self {
        let key = with(|rt| manifest::needs_idempotency_key(&rt.manifest, "documents.compose"))
            .then(|| random_string(16));
        Self { input, key }
    }

    pub async fn save(self) -> Result<Value, problem::Problem> {
        invoke("documents.compose", self.input, None, self.key.as_deref()).await
    }
}

/// Opens one served notice or licence path in the browser tab (#3527 BGG.5). Only the game's
/// own `assets/` paths are reachable; no action, credential or tenant data is sent.
pub fn open_notice(path: &str) {
    if path.starts_with("assets/") && !path.contains("..") {
        let _ = call("assign", &[JsValue::from_str(&format!("/{path}"))]);
    }
}

/// The generic action call (P6, `platform/API.md`): any action the manifest grants. The
/// idempotency rule is the manifest's own, `if_match` is the caller's held version, and
/// `approval_id` is sent only when the caller holds one (a destructive action's gate).
pub async fn invoke_action(
    name: &str,
    input: Value,
    if_match: Option<i64>,
    approval_id: Option<&str>,
) -> Result<Value, problem::Problem> {
    let needs_key = with(|rt| manifest::needs_idempotency_key(&rt.manifest, name));
    let key = if needs_key {
        Some(random_string(16))
    } else {
        None
    };
    invoke_with(name, input, if_match, key.as_deref(), approval_id).await
}

/// `actions.describe {name}`: the action's input/output schema, effect and tenancy — the
/// schema-form source. `actions.describe` is a read and idempotent, so it carries no key.
pub async fn describe(name: &str) -> Result<Value, problem::Problem> {
    invoke("actions.describe", json!({ "name": name }), None, None).await
}

/// A literal `GET` read (SPEC §14: the app's read contract where one exists, e.g.
/// `/api/boards/<id>`), with the same session headers and the same verbatim refusal mapping
/// as an action invocation.
pub async fn get_json(path: &str) -> Result<Value, problem::Problem> {
    let headers = json_headers(&[("accept", "application/json")]);
    match request("GET", path, &headers, None).await {
        Ok(reply) if (200..300).contains(&reply.status) => {
            Ok(serde_json::from_str(&reply.body).unwrap_or(Value::Null))
        }
        Ok(reply) => Err(problem::Problem::from_body(reply.status, &reply.body)),
        Err(message) => Err(problem::Problem {
            status: 0,
            detail: message,
            ..Default::default()
        }),
    }
}

/// Downloads one job artefact through the authenticated host fetch and hands the blob to the
/// browser (the walk holds no raw-byte read of its own). Only the outcome is returned: a 200 is
/// the browser's saved file, and a refusal is the mapped problem, verbatim (a 503 unconfigured
/// store included).
pub async fn download_artefact(path: &str, name: &str) -> Result<(), problem::Problem> {
    let headers = json_headers(&[("accept", "*/*")]);
    let mut map = serde_json::Map::new();
    for (header, value) in &headers {
        map.insert(header.clone(), Value::String(value.clone()));
    }
    let spec = json!({
        "path": path,
        "headers": map,
        "name": name,
    });
    let value = call_async("download", &[JsValue::from_str(&spec.to_string())])
        .await
        .map_err(bridge_problem)?;
    let value = envelope(value).map_err(bridge_problem)?;
    let status = value.get("status").and_then(Value::as_u64).unwrap_or(0) as u16;
    if (200..300).contains(&status) && value.get("saved").and_then(Value::as_bool) == Some(true) {
        return Ok(());
    }
    let body = value.get("body").and_then(Value::as_str).unwrap_or("");
    Err(problem::Problem::from_body(status, body))
}

fn bridge_problem(message: String) -> problem::Problem {
    problem::Problem {
        status: 0,
        detail: message,
        ..Default::default()
    }
}

/// Whether the session's manifest grants an action.
pub fn granted(name: &str) -> bool {
    with(|rt| rt.manifest.iter().any(|entry| entry.name == name))
}

/// The manifest's action names, in the server's order.
pub fn manifest_names() -> Vec<String> {
    with(|rt| rt.manifest.iter().map(|entry| entry.name.clone()).collect())
}

/// The manifest's size (the screens reload their reads when it moves, e.g. on sign-in).
pub fn manifest_len() -> usize {
    with(|rt| rt.manifest.len())
}

/// The bridge's lifecycle.
pub fn status() -> Status {
    with(|rt| rt.status)
}

/// The current error message, if one should be shown.
pub fn error_message() -> Option<String> {
    with(|rt| rt.error.clone())
}

/// Every tenant the principal belongs to (the chooser's rows).
pub fn memberships() -> Vec<tenant::Membership> {
    with(|rt| rt.memberships.clone())
}

/// The principal's display name, if known.
pub fn principal_label() -> Option<String> {
    with(|rt| rt.principal.as_ref().map(|(name, _)| name.clone()))
}

/// The frames the current stream has delivered (the destination screens refetch on a change).
pub fn sse_frames() -> u32 {
    with(|rt| rt.sse_frames)
}

/// Whether the page loaded with a floor, room or destination in its address bar; a deep link
/// wins over the saved viewpoint, even after the history mirror has written the start floor.
pub fn boot_deep_link() -> bool {
    with(|rt| rt.boot_deep_link)
}

/// The session and stream facts the HUD connection line draws (#3547 BGG.6).
pub fn presence() -> crate::model::journal::Presence {
    with(|rt| crate::model::journal::Presence {
        signed_in: rt.status == Status::SignedIn,
        principal: rt.principal.as_ref().map(|(name, _)| name.clone()),
        tenant: if rt.tenant_slug.is_empty() {
            rt.tenant.clone().unwrap_or_default()
        } else {
            rt.tenant_slug.clone()
        },
        stream_open: rt.sse_handle.is_some(),
        stream_topic: rt.sse_topic.clone(),
        stream_failed: rt.sse_last.starts_with("stream:"),
    })
}

// ── the flows ────────────────────────────────────────────────────────────────────────────

/// Runs the boot sequence: config, the PKCE callback if one is present, `/api/me`, the
/// manifest and the read model. A failure is shown on the panel; it never wedges the game.
pub fn boot() {
    install_pop();
    // Read the address bar synchronously, before the world's first frame can mirror its own
    // state into the history and overwrite the deep link: the callback (if any) is stripped
    // from the query now, and the fragment it saved is the one the world must restore.
    let callback = string_call("takeCallback");
    let callback: Value = serde_json::from_str(&callback).unwrap_or(Value::Null);
    let hash = if callback.get("present").and_then(Value::as_bool) == Some(true) {
        session_get(RETURN_KEY)
    } else {
        string_call("currentHash")
    };
    with(|rt| {
        if !hash.is_empty() {
            rt.route = route::Route::parse(&hash);
            rt.pop = Some(hash.clone());
        }
        rt.boot_deep_link =
            rt.route.level.is_some() || rt.route.room.is_some() || rt.route.dest.is_some();
        rt.pending_callback = Some(callback);
    });
    spawn_local(async move {
        let outcome = boot_inner().await;
        match outcome {
            Ok(()) => {}
            Err(message) => with(|rt| {
                rt.status = Status::Error;
                rt.error = Some(message);
            }),
        }
        touch();
    });
}

async fn boot_inner() -> Result<(), String> {
    let config = envelope(call_async("loadConfig", &[]).await?)?;
    let issuer = config
        .get("issuer")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let client_id = config
        .get("clientId")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let dev = config
        .get("devAuth")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let mode = if dev {
        "dev"
    } else if !issuer.is_empty() && !client_id.is_empty() {
        "oidc"
    } else {
        "none"
    };
    with(|rt| {
        rt.auth_mode = mode;
        rt.issuer = issuer.clone();
        rt.client_id = client_id.clone();
    });

    let callback = with(|rt| rt.pending_callback.take()).unwrap_or(Value::Null);
    if callback.get("present").and_then(Value::as_bool) == Some(true) {
        complete_callback(&callback).await?;
    }

    refresh_me().await?;
    // A tenant is named before anything tenant-scoped is called: a multi-membership sign-in
    // stops at the choice instead of sending a manifest request the server must refuse
    // (measured 400 `active_tenant_required`, #1546).
    let ready = with(|rt| rt.status == Status::SignedIn && rt.tenant.is_some());
    if ready {
        load_manifest().await?;
        let _ = refresh_decisions().await;
    }
    touch();
    Ok(())
}

/// Completes the authorization-code + PKCE round trip: state check, token exchange, the
/// access token into memory. The one-time code is already out of the URL (`takeCallback`).
async fn complete_callback(callback: &Value) -> Result<(), String> {
    let received_state = callback
        .get("state")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let code = callback
        .get("code")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let error = callback
        .get("error")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let expected = session_get(STATE_KEY);
    let verifier = session_get(VERIFIER_KEY);
    let return_hash = session_get(RETURN_KEY);
    session_remove(STATE_KEY);
    session_remove(VERIFIER_KEY);
    session_remove(RETURN_KEY);
    if !error.is_empty() {
        return Err(format!("sign-in refused: {error}"));
    }
    if code.is_empty() || expected.is_empty() || received_state != expected || verifier.is_empty() {
        return Err("sign-in state did not match".to_string());
    }
    let (issuer, client_id) = with(|rt| (rt.issuer.clone(), rt.client_id.clone()));
    let origin = string_call("currentOrigin");
    let body = pkce::token_body(&client_id, &pkce::redirect_uri(&origin), &code, &verifier);
    let reply = request(
        "POST",
        &pkce::token_url(&issuer),
        &[
            (
                "content-type".to_string(),
                "application/x-www-form-urlencoded".to_string(),
            ),
            ("accept".to_string(), "application/json".to_string()),
        ],
        Some(body),
    )
    .await?;
    if reply.status != 200 {
        return Err(format!("token exchange refused ({})", reply.status));
    }
    let payload: Value = serde_json::from_str(&reply.body).map_err(|error| error.to_string())?;
    let token = payload
        .get("access_token")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    if token.is_empty() {
        return Err("token exchange returned no access token".to_string());
    }
    with(|rt| rt.token = Some(token));
    if !return_hash.is_empty() {
        call("replaceHash", &[JsValue::from_str(&return_hash)])?;
    }
    Ok(())
}

/// `GET /api/me`; one membership is named automatically so every later call carries a tenant.
async fn refresh_me() -> Result<(), String> {
    refresh_me_with(false).await
}

async fn refresh_me_with(retried: bool) -> Result<(), String> {
    // No credential can exist yet, so the request would only ever be a 401: in dev mode
    // without the dev cookie, and in every mode while the token is not in memory. Asking
    // anyway would paint a failed request the player did nothing to cause.
    let credentialless = with(|rt| rt.token.is_none())
        && (with(|rt| rt.auth_mode) != "dev" || !bool_call("hasCookie", "conveyor_dev"));
    if credentialless {
        with(|rt| {
            rt.status = Status::SignedOut;
            rt.principal = None;
            rt.principal_id = None;
            rt.tenant = None;
            rt.manifest.clear();
        });
        return Ok(());
    }
    let reply = request("GET", "/api/me", &session_headers(), None).await?;
    if reply.status == 401 {
        // The credential-less boot returned above, so any 401 here had a credential to
        // present — an in-memory token or the dev cookie. That is not "never signed in":
        // it is a session the server rejected (unprovisioned, expired, rotated), and the
        // player can only recover if the door says so.
        with(|rt| {
            rt.principal = None;
            rt.principal_id = None;
            rt.tenant = None;
            rt.manifest.clear();
            rt.status = Status::Error;
            rt.error = Some("Your session could not be verified; sign in again.".to_string());
        });
        return Ok(());
    }
    if reply.status != 200 {
        return Err(format!("/api/me answered {}", reply.status));
    }
    let me: Value = serde_json::from_str(&reply.body).map_err(|error| error.to_string())?;
    let principal_id = me
        .pointer("/principal/id")
        .and_then(Value::as_str)
        .filter(|id| !id.is_empty())
        .map(str::to_owned);
    let display = me
        .pointer("/principal/display_name")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let subject = me
        .pointer("/principal/subject")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let active = me
        .pointer("/active_tenant/tenant_id")
        .and_then(Value::as_str)
        .map(str::to_string);
    let active_slug = me
        .pointer("/active_tenant/slug")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let memberships = tenant::memberships_from(&me);
    let picked = active.is_none() && memberships.len() == 1;
    // The server never guesses a tenant: several memberships and no active tenant is the one
    // answer this client must not act on until the player names one (#1546, measured 400 on
    // /api/actions for a 2-membership sign-in).
    let must_choose = tenant::needs_choice(active.as_deref(), &memberships);
    let tenant = tenant::choose_active(active.as_deref(), &memberships)
        .or_else(|| with(|rt| rt.tenant.clone()));
    with(|rt| {
        if rt.tenant != tenant || rt.principal_id != principal_id {
            rt.manifest.clear();
        }
        rt.status = if must_choose && tenant.is_none() {
            Status::TenantRequired
        } else {
            Status::SignedIn
        };
        rt.principal = Some((display.clone(), subject.clone()));
        rt.principal_id = principal_id;
        rt.tenant = tenant;
        rt.tenant_slug = active_slug;
        rt.memberships = memberships;
        rt.error = None;
    });
    // The single-membership pick needs a second read so the server's answer names the tenant.
    // Only a pick that has not already been retried recurses: a server that never names the
    // tenant must terminate, not spin.
    if picked && !retried {
        let _ = Box::pin(refresh_me_with(true)).await;
    }
    Ok(())
}

/// `GET /api/actions`: the role-filtered manifest, cached for the page's life.
async fn load_manifest() -> Result<(), String> {
    let Some(session) = session_key() else {
        return Ok(());
    };
    let reply = request("GET", "/api/actions", &session_headers(), None).await?;
    if reply.status != 200 {
        return Err(format!("/api/actions answered {}", reply.status));
    }
    let entries = manifest::parse(&reply.body);
    if session_key().as_ref() == Some(&session) {
        with(|rt| {
            rt.manifest = entries;
            rt.error = None;
        });
    }
    Ok(())
}

/// `decisions.list`: the read model the panel shows and a write refetches.
pub async fn refresh_decisions() -> Result<(), problem::Problem> {
    if !granted("decisions.list") {
        return Ok(());
    }
    // Only the newest read applies. A boot read that resolves after a write's refetch has
    // issued would otherwise overwrite the newer answer with the older one.
    let generation = with(|rt| {
        rt.read_generation += 1;
        rt.read_generation
    });
    let output = invoke("decisions.list", json!({}), None, None).await?;
    let rows: Vec<Decision> = output
        .get("items")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|row| {
                    Some(Decision {
                        id: row.get("id")?.as_str()?.to_string(),
                        title: row.get("title")?.as_str()?.to_string(),
                        version: row.get("version").and_then(Value::as_i64).unwrap_or(1),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    with(|rt| {
        if rt.read_generation != generation {
            return;
        }
        rt.listed = rows.len();
        rt.decisions = rows;
    });
    touch();
    Ok(())
}

fn random_string(bytes: u32) -> String {
    call("randomString", &[JsValue::from_f64(f64::from(bytes))])
        .ok()
        .and_then(|value| value.as_string())
        .unwrap_or_default()
}

/// Signs in: the dev cookie through `POST /__dev/login`, or the PKCE redirect to the issuer.
pub fn sign_in() {
    spawn_local(async move {
        let (mode, issuer, client_id) =
            with(|rt| (rt.auth_mode, rt.issuer.clone(), rt.client_id.clone()));
        if mode == "dev" {
            let path = format!("/__dev/login?login={DEV_LOGIN}");
            let reply = request(
                "POST",
                &path,
                &[("accept".to_string(), "application/json".to_string())],
                None,
            )
            .await;
            if let Ok(reply) = reply
                && (200..400).contains(&reply.status)
            {
                let _ = call("assign", &[JsValue::from_str("/")]);
                return;
            }
            with(|rt| {
                rt.error = Some("the dev sign-in was refused".to_string());
                rt.status = Status::Error;
            });
            touch();
            return;
        }
        // OIDC: the verifier and state go to sessionStorage (not credentials); the token
        // never does.
        let verifier = random_string(64);
        let challenge = match call_async("sha256Base64Url", &[JsValue::from_str(&verifier)]).await {
            Ok(value) => value.as_string().unwrap_or_default(),
            Err(message) => {
                with(|rt| rt.error = Some(message));
                touch();
                return;
            }
        };
        let state = random_string(32);
        session_set(VERIFIER_KEY, &verifier);
        session_set(STATE_KEY, &state);
        session_set(RETURN_KEY, &string_call("currentHash"));
        let origin = string_call("currentOrigin");
        let url = pkce::authorize_url(
            &issuer,
            &client_id,
            &pkce::redirect_uri(&origin),
            &challenge,
            &state,
        );
        let _ = call("assign", &[JsValue::from_str(&url)]);
    });
}

/// The primary write: `decisions.create` with the manifest's Idempotency-Key rule, then the
/// read model refetch and the live subscription on the new record's topic.
pub fn create_decision() {
    if with(|rt| rt.status) != Status::SignedIn {
        return;
    }
    spawn_local(async move {
        let name = "decisions.create";
        let needs_key = with(|rt| manifest::needs_idempotency_key(&rt.manifest, name));
        let key = if needs_key {
            random_string(16)
        } else {
            String::new()
        };
        let suffix: String = key.chars().take(6).collect();
        let title = format!("Bridge decision {suffix}");
        let input = json!({
            "title": title,
            "body": "created by the game's platform bridge (P5)",
        });
        let result = invoke(
            name,
            input,
            None,
            if needs_key { Some(key.as_str()) } else { None },
        )
        .await;
        match result {
            Ok(output) => {
                let decision = Decision {
                    id: output
                        .get("id")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string(),
                    title: output
                        .get("title")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string(),
                    version: output.get("version").and_then(Value::as_i64).unwrap_or(1),
                };
                with(|rt| {
                    rt.writes += 1;
                    rt.problem = None;
                    rt.error = None;
                    rt.selected = Some(decision.clone());
                });
                let _ = refresh_decisions().await;
                let _ = subscribe(&decision.id).await;
            }
            Err(problem) => with(|rt| rt.problem = Some(problem)),
        }
        touch();
    });
}

/// The player's tenant choice (#1546): names one of their own memberships and then loads what
/// the boot withheld. An id outside the caller's rows is ignored — the picker only draws real
/// rows, and a forged id must never become a request header.
///
/// The choice is the session: `Status::SignedIn` before the manifest request, because
/// `session_key()` — the guard that decides whether a tenant-scoped call may be sent at all —
/// only names a session for a signed-in tenant. A failed load therefore ends in
/// `Status::Error`, never in `SignedIn` with an empty manifest.
pub fn choose_tenant(tenant_id: &str) {
    let Some(membership) = with(|rt| tenant::find(&rt.memberships, tenant_id).cloned()) else {
        return;
    };
    with(|rt| {
        if rt.tenant.as_deref() != Some(membership.id.as_str()) {
            rt.manifest.clear();
        }
        rt.tenant = Some(membership.id.clone());
        rt.tenant_slug = membership.slug.clone();
        rt.status = Status::SignedIn;
        rt.error = None;
        rt.problem = None;
    });
    touch();
    spawn_local(async move {
        if let Err(message) = load_manifest().await {
            with(|rt| {
                rt.status = Status::Error;
                rt.error = Some(message);
                rt.manifest.clear();
            });
        } else {
            with(|rt| {
                rt.status = Status::SignedIn;
                rt.error = None;
            });
            let _ = refresh_decisions().await;
        }
        touch();
    });
}

/// The `If-Match` write: `decisions.update` on the record the create produced, at the version
/// the read model holds. A stale version is refused `412` and shown verbatim.
pub fn edit_decision() {
    if with(|rt| rt.status) != Status::SignedIn {
        return;
    }
    spawn_local(async move {
        let Some(decision) = with(|rt| rt.selected.clone()) else {
            with(|rt| {
                rt.problem = Some(problem::Problem {
                    status: 0,
                    detail: "no decision to edit yet: create one first".to_string(),
                    ..Default::default()
                })
            });
            touch();
            return;
        };
        let title = edit_title(&decision.title);
        let input = json!({ "id": decision.id, "title": title });
        let result = invoke("decisions.update", input, Some(decision.version), None).await;
        match result {
            Ok(output) => {
                let updated = Decision {
                    id: decision.id.clone(),
                    title: output
                        .get("title")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string(),
                    version: output.get("version").and_then(Value::as_i64).unwrap_or(1),
                };
                with(|rt| {
                    rt.writes += 1;
                    rt.problem = None;
                    rt.error = None;
                    rt.selected = Some(updated.clone());
                });
                let _ = refresh_decisions().await;
            }
            Err(problem) => with(|rt| rt.problem = Some(problem)),
        }
        touch();
    });
}

/// The edited title: one stable suffix, so a second edit does not grow it.
fn edit_title(title: &str) -> String {
    let base = title.trim_end_matches(" (edited)");
    format!("{base} (edited)")
}

// ── SSE ──────────────────────────────────────────────────────────────────────────────────

/// Subscribes to `governed_asset:<id>` and replays from the server's own cursor (no
/// `Last-Event-ID` on the first connect: the stream replays the record's history, then
/// `stream.live`, then live frames).
async fn subscribe(asset_id: &str) -> Result<(), String> {
    if asset_id.is_empty() {
        return Err("cannot subscribe without a record".to_string());
    }
    subscribe_topic(&format!("governed_asset:{asset_id}"))
}

/// Subscribes to any topic (`run`, `board:<id>`, …) under the same contract as [`subscribe`]:
/// one stream at a time, a new call replaces the old, frames are parsed by [`sse`].
pub fn subscribe_topic(topic: &str) -> Result<(), String> {
    if topic.is_empty() {
        return Err("cannot subscribe without a topic".to_string());
    }
    close_stream();
    let topic = topic.to_string();
    let encoded = topic.replace(':', "%3A");
    let path = format!("/api/events?topics={encoded}");
    let headers = json_headers(&[("accept", "text/event-stream")]);
    let callback =
        Closure::<dyn FnMut(JsValue)>::new(move |value: JsValue| on_stream_message(value));
    let function: js_sys::Function = callback
        .as_ref()
        .unchecked_ref::<js_sys::Function>()
        .clone();
    SSE_CALLBACK.with(|slot| *slot.borrow_mut() = Some(callback));
    let mut map = serde_json::Map::new();
    for (name, value) in &headers {
        map.insert(name.clone(), Value::String(value.clone()));
    }
    let spec = json!({ "path": path, "headers": map }).to_string();
    let handle = call("sse", &[JsValue::from_str(&spec), function.into()])?;
    let id = handle.as_f64().unwrap_or(0.0) as i32;
    with(|rt| {
        rt.sse_topic = Some(topic);
        rt.sse_handle = Some(id);
        rt.sse_frames = 0;
        rt.sse_last.clear();
        rt.sse_last_id.clear();
        rt.sse_buffer.clear();
    });
    touch();
    Ok(())
}

fn close_stream() {
    if let Some(id) = with(|rt| rt.sse_handle.take()) {
        let _ = call("sseClose", &[JsValue::from_f64(f64::from(id))]);
    }
    SSE_CALLBACK.with(|slot| {
        *slot.borrow_mut() = None;
    });
}

/// One chunk (or one transport error) from the stream. Parsing is [`sse::parse_buffer`].
fn on_stream_message(value: JsValue) {
    let Some(text) = value.as_string() else {
        return;
    };
    let Ok(message) = serde_json::from_str::<Value>(&text) else {
        return;
    };
    if let Some(chunk) = message.get("chunk").and_then(Value::as_str) {
        let frames = with(|rt| {
            rt.sse_buffer.push_str(chunk);
            let (frames, rest) = sse::parse_buffer(&rt.sse_buffer);
            rt.sse_buffer = rest;
            frames
        });
        let mut touched = false;
        for frame in frames {
            if frame.event == "stream.live" {
                continue;
            }
            with(|rt| {
                rt.sse_frames += 1;
                rt.sse_last = frame.event.clone();
                if !frame.id.is_empty() {
                    rt.sse_last_id = frame.id.clone();
                }
            });
            touched = true;
        }
        // A keepalive comment (the server pings every 15 s) changes nothing the panel draws.
        // Rebuilding on it despawns and respawns every control, which swallows a click whose
        // press and release straddle the rebuild — measured in runs 47540069521, 47557160816
        // and 47562659981, where the panel's edit click never left an invocation under the
        // software renderer's ~1–2 s frames.
        if touched {
            touch();
        }
    } else if let Some(error) = message.get("error").and_then(Value::as_str) {
        with(|rt| {
            rt.sse_handle = None;
            rt.sse_last = format!("stream: {error}");
        });
        touch();
    }
}

// ── history ─────────────────────────────────────────────────────────────────────────────

/// Takes the fragment the browser restored (`None` when nothing is pending).
pub fn take_pop() -> Option<String> {
    with(|rt| rt.pop.take())
}

/// The route the URL currently names.
pub fn route_now() -> route::Route {
    with(|rt| rt.route.clone())
}

/// Marks a route as applied; history waits for the world before writing over it.
pub fn mark_pending(value: route::Route) {
    with(|rt| {
        rt.route = value;
        rt.route_pending = true;
    });
    touch();
}

/// Whether a route application is still waiting for the world.
pub fn route_pending() -> bool {
    with(|rt| rt.route_pending)
}

/// Clears the pending flag once the world matches, and records the route as settled.
pub fn settle_route(value: route::Route) {
    with(|rt| {
        rt.route_pending = false;
        rt.route = value;
    });
}

/// Records the route the world settled on and writes it to the history. The first write
/// replaces the entry state; later ones push.
pub fn write_route(value: route::Route) {
    let hash = value.hash();
    let first = with(|rt| {
        let first = !rt.pushed;
        rt.pushed = true;
        rt.route = value;
        first
    });
    if first {
        let _ = call("replaceHash", &[JsValue::from_str(&hash)]);
    } else {
        let _ = call("pushHash", &[JsValue::from_str(&hash)]);
    }
    touch();
}

fn install_pop() {
    let callback = Closure::<dyn FnMut(JsValue)>::new(move |value: JsValue| {
        if let Some(hash) = value.as_string() {
            with(|rt| rt.pop = Some(hash));
            touch();
        }
    });
    let function: js_sys::Function = callback
        .as_ref()
        .unchecked_ref::<js_sys::Function>()
        .clone();
    let _ = call("onPopState", &[function.into()]);
    POP_CALLBACK.with(|slot| *slot.borrow_mut() = Some(callback));
}

pub(crate) fn session_get(key: &str) -> String {
    call("sessionGet", &[JsValue::from_str(key)])
        .ok()
        .and_then(|value| value.as_string())
        .unwrap_or_default()
}

pub(crate) fn session_set(key: &str, value: &str) {
    let _ = call(
        "sessionSet",
        &[JsValue::from_str(key), JsValue::from_str(value)],
    );
}

pub(crate) fn session_remove(key: &str) {
    let _ = call("sessionRemove", &[JsValue::from_str(key)]);
}

/// The per-viewer preference under `key` in localStorage, or `""` (storage may throw or be
/// disabled in a private window — a preference is a convenience, never required to render).
pub(crate) fn storage_get(key: &str) -> String {
    call("storageGet", &[JsValue::from_str(key)])
        .ok()
        .and_then(|value| value.as_string())
        .unwrap_or_default()
}

/// Stores a per-viewer preference under `key` in localStorage (best effort; never a credential).
pub(crate) fn storage_set(key: &str, value: &str) {
    let _ = call(
        "storageSet",
        &[JsValue::from_str(key), JsValue::from_str(value)],
    );
}
