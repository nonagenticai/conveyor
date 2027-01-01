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
use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

use serde_json::{Value, json};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::{JsFuture, spawn_local};

use super::session_flow::{
    self, EXPIRED_NOTICE, REFRESH_KEY, RefreshOutcome, TENANT_KEY, TenantState,
};
use super::{manifest, pkce, problem, route, session, sse, tenant};
use crate::model::single_flight::{LatestWrite, Run};

/// The PKCE verifier's sessionStorage key (cleared when the callback is consumed).
const VERIFIER_KEY: &str = "conveyor.walk.pkce.verifier";
/// The PKCE state's sessionStorage key.
const STATE_KEY: &str = "conveyor.walk.pkce.state";
/// The fragment a signed-out deep link restores after the callback.
const RETURN_KEY: &str = "conveyor.walk.return";
/// The workspace that fragment's record ids belong to, when a session ended on it.
const RETURN_TENANT_KEY: &str = "conveyor.walk.return.tenant";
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
    /// `/api/me` answered with zero memberships for an authenticated human: there is no
    /// workspace to load, so nothing tenant-scoped is sent and the panel offers Sign out
    /// (#4430). Never a signed-in state without a tenant and never a dead-end error.
    NoWorkspace,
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
            Status::NoWorkspace => "no-workspace",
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
    /// The refresh token — session-scoped, mirrored in sessionStorage under `REFRESH_KEY`.
    /// Never the access token: that stays in `token` only.
    refresh_token: Option<String>,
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
    /// The manifest load's generation: only the newest load may settle the session.
    manifest_generation: u64,
    /// The session the held manifest was answered for.
    manifest_for: Option<(String, String)>,
    /// Bumped whenever the session ends, so an exchange or identity read that was already in
    /// flight cannot bring the ended session back.
    session_epoch: u64,
    /// The record a write just produced (the edit button's subject).
    pub selected: Option<Decision>,
    /// The current route (what the URL says).
    pub route: route::Route,
    /// The workspace an ended session left the route in, for the next choice to compare.
    route_tenant: Option<String>,
    /// The workspace each history entry that names records belongs to, by normalised fragment:
    /// a popped entry owned by another workspace is scrubbed, never restored.
    history_owner: HashMap<String, String>,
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
    /// The access token the open stream was started with (401 recovery compares against it).
    sse_sent_token: Option<String>,
    /// The open stream's one-retry state (`session_flow::StreamAuth`): a fresh stream may
    /// renew once; a reopened stream resets on its first chunk, so the next expiry renews.
    sse_auth: session_flow::StreamAuth,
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

/// Only an anonymous guest or a fresh offline boot may use local samples
/// ([`session_flow::SampleGate`]).
pub(crate) fn demo_available() -> bool {
    with(|rt| {
        session_flow::SampleGate {
            signed_out: rt.status == Status::SignedOut,
            offline_boot: rt.status == Status::Error && rt.auth_mode.is_empty(),
            credential: rt.token.is_some() || rt.refresh_token.is_some(),
            identity: rt.principal.is_some()
                || rt.tenant.is_some()
                || !rt.memberships.is_empty()
                || !rt.manifest.is_empty(),
            notice: rt.error.is_some(),
            refused: rt.problem.is_some(),
        }
        .open()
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

/// Who the viewer's own local state belongs to: the tenant and person, or an empty string for a
/// guest. `None` while the session is not settled (booting, choosing a tenant, or failed).
pub(crate) fn owner() -> Option<String> {
    match with(|rt| rt.status) {
        Status::SignedIn => session_key().map(|(tenant, person)| format!("{tenant}/{person}")),
        Status::SignedOut | Status::NoWorkspace => Some(String::new()),
        Status::Booting | Status::TenantRequired | Status::Error => None,
    }
}

/// The single-flight refresh state (see `REFRESH`).
#[derive(Default)]
struct RefreshFlight {
    running: bool,
    generation: u64,
    outcome: Option<RefreshOutcome>,
}

/// A caller awaiting the in-flight refresh exchange.
struct RefreshWait {
    since: u64,
}

impl Future for RefreshWait {
    type Output = RefreshOutcome;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<RefreshOutcome> {
        let ready = REFRESH.with(|state| {
            let state = state.borrow();
            if state.generation != self.since {
                Some(state.outcome.clone().unwrap_or(RefreshOutcome::Refused))
            } else {
                None
            }
        });
        if let Some(outcome) = ready {
            return Poll::Ready(outcome);
        }
        REFRESH_WAKERS.with(|slot| slot.borrow_mut().push(cx.waker().clone()));
        Poll::Pending
    }
}

thread_local! {
    static RT: RefCell<Runtime> = RefCell::new(Runtime::default());
    /// One token-endpoint exchange serves every concurrent 401 caller: a caller that arrives
    /// while an exchange runs awaits its outcome instead of sending a second grant.
    static REFRESH: RefCell<RefreshFlight> = RefCell::new(RefreshFlight::default());
    /// Wakers of the callers awaiting the in-flight exchange.
    static REFRESH_WAKERS: RefCell<Vec<Waker>> = const { RefCell::new(Vec::new()) };
    /// The latest write, joined by a second click that asks for it again before it answers.
    static WRITES: RefCell<LatestWrite<Write, Answer>> = RefCell::new(LatestWrite::default());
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

/// The credential pair one request was sent with: a 401 retry reuses the SAME tenant header.
#[derive(Clone)]
struct SentSession {
    token: Option<String>,
    tenant: Option<String>,
}

fn sent_session() -> SentSession {
    with(|rt| SentSession {
        token: rt.token.clone(),
        tenant: rt.tenant.clone(),
    })
}

fn build_headers(sent: &SentSession, extra: &[(String, String)]) -> Vec<(String, String)> {
    let mut headers = session::headers(sent.token.as_deref(), sent.tenant.as_deref());
    headers.extend(extra.iter().cloned());
    headers
}

fn session_epoch() -> u64 {
    with(|rt| rt.session_epoch)
}

/// Ends the session `epoch` names; a refusal that arrives after that session already ended
/// says nothing about the state the player is in now.
fn expire_session(epoch: u64) {
    if session_epoch() == epoch {
        end_session(Some(EXPIRED_NOTICE));
    }
}

fn store_refresh_token(value: &str) {
    session_set(REFRESH_KEY, value);
    with(|rt| rt.refresh_token = Some(value.to_string()));
}

fn clear_refresh_token() {
    session_remove(REFRESH_KEY);
    with(|rt| rt.refresh_token = None);
}

/// Exchanges the stored refresh token once. Updates the in-memory access token and the stored
/// refresh token (when rotated); a refusal drops the refresh key. Never writes the access
/// token to storage.
async fn exchange_refresh_token() -> RefreshOutcome {
    let refresh = with(|rt| rt.refresh_token.clone())
        .filter(|value| !value.is_empty())
        .or_else(|| {
            let stored = session_get(REFRESH_KEY);
            (!stored.is_empty()).then_some(stored)
        });
    let Some(refresh) = refresh else {
        clear_refresh_token();
        return RefreshOutcome::Refused;
    };
    let (issuer, client_id) = with(|rt| (rt.issuer.clone(), rt.client_id.clone()));
    if issuer.is_empty() || client_id.is_empty() {
        clear_refresh_token();
        return RefreshOutcome::Refused;
    }
    let headers = vec![
        (
            "content-type".to_string(),
            "application/x-www-form-urlencoded".to_string(),
        ),
        ("accept".to_string(), "application/json".to_string()),
    ];
    let body = pkce::refresh_body(&client_id, &refresh);
    let epoch = session_epoch();
    let reply = match request("POST", &pkce::token_url(&issuer), &headers, Some(body)).await {
        Ok(reply) => reply,
        Err(_) => return RefreshOutcome::Unavailable,
    };
    // The player signed out while the exchange ran: its tokens belong to the ended session.
    if session_epoch() != epoch {
        return RefreshOutcome::Unavailable;
    }
    let outcome = session_flow::refresh_outcome(reply.status, &reply.body);
    match &outcome {
        RefreshOutcome::Renewed {
            access_token,
            refresh_token,
        } => {
            with(|rt| rt.token = Some(access_token.clone()));
            if let Some(rotated) = refresh_token.as_deref().filter(|value| !value.is_empty()) {
                store_refresh_token(rotated);
            }
        }
        RefreshOutcome::Refused => clear_refresh_token(),
        RefreshOutcome::Unavailable => {}
    }
    outcome
}

/// Runs the refresh grant, or awaits the one already in flight.
async fn refresh_access_token() -> RefreshOutcome {
    let lead = REFRESH.with(|state| {
        let mut state = state.borrow_mut();
        if state.running {
            false
        } else {
            state.running = true;
            true
        }
    });
    if !lead {
        let since = REFRESH.with(|state| state.borrow().generation);
        return RefreshWait { since }.await;
    }
    let outcome = exchange_refresh_token().await;
    REFRESH.with(|state| {
        let mut state = state.borrow_mut();
        state.running = false;
        state.generation += 1;
        state.outcome = Some(outcome.clone());
    });
    REFRESH_WAKERS.with(|slot| {
        for waker in slot.borrow_mut().drain(..) {
            waker.wake();
        }
    });
    outcome
}

/// Recovers from a 401: if another caller already renewed the token since `sent` was built,
/// reuse the new token; otherwise run the single-flight refresh. `Err(())` means no retry is
/// possible — a refusal has already ended the session with the expiry notice, while an
/// unreachable token endpoint leaves the session as it was.
async fn recover_session(sent: &SentSession) -> Result<String, ()> {
    if matches!(
        with(|rt| rt.status),
        Status::SignedOut | Status::NoWorkspace | Status::Error
    ) {
        return Err(());
    }
    if let Some(current) = with(|rt| rt.token.clone())
        && Some(current.as_str()) != sent.token.as_deref()
    {
        return Ok(current);
    }
    let epoch = session_epoch();
    match refresh_access_token().await {
        RefreshOutcome::Renewed { access_token, .. } if session_epoch() == epoch => {
            Ok(access_token)
        }
        RefreshOutcome::Renewed { .. } => Err(()),
        RefreshOutcome::Refused => {
            expire_session(epoch);
            Err(())
        }
        RefreshOutcome::Unavailable => Err(()),
    }
}

/// Sends one authenticated request; on 401 runs [`recover_session`] once and retries the
/// original call once with the new bearer and the same active-tenant header. A refused renewal
/// or a second 401 ends the session cleanly.
async fn request_authenticated(
    method: &str,
    path: &str,
    extra: &[(String, String)],
    body: Option<String>,
) -> Result<Reply, String> {
    let sent = sent_session();
    let epoch = session_epoch();
    let headers = build_headers(&sent, extra);
    let reply = request(method, path, &headers, body.clone()).await?;
    if reply.status != 401 {
        return Ok(reply);
    }
    let Ok(token) = recover_session(&sent).await else {
        return Ok(reply);
    };
    let retry = SentSession {
        token: Some(token),
        tenant: sent.tenant,
    };
    let headers = build_headers(&retry, extra);
    let reply = request(method, path, &headers, body).await?;
    if reply.status == 401 {
        expire_session(epoch);
    }
    Ok(reply)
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
    let extra = session::with_idempotency_key(
        session::with_if_match(
            vec![("content-type".to_string(), "application/json".to_string())],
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
    match request_authenticated("POST", &path, &extra, Some(body)).await {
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

/// What an invocation answers: its `output`, or the mapped refusal.
type Answer = Result<Value, problem::Problem>;

/// What makes two writes the same one. The epoch keeps a write the last session left hanging
/// from answering for the next.
#[derive(PartialEq)]
struct Write {
    epoch: u64,
    session: Option<(String, String)>,
    name: String,
    input: Value,
    if_match: Option<i64>,
    approval_id: Option<String>,
}

impl Write {
    fn new(name: &str, input: Value, if_match: Option<i64>, approval_id: Option<&str>) -> Self {
        Self {
            epoch: session_epoch(),
            session: session_key(),
            name: name.to_string(),
            input,
            if_match,
            approval_id: approval_id.map(str::to_string),
        }
    }

    fn running(&self) -> bool {
        WRITES.with(|writes| writes.borrow().running(self).is_some())
    }

    /// Sends this write, or awaits the identical one already in flight and returns its answer.
    fn join(self, send: impl Future<Output = Answer> + 'static) -> Run<Answer> {
        WRITES.with(|writes| writes.borrow_mut().join(self, send))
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
/// `approval_id` is sent only when the caller holds one (a destructive action's gate). A write
/// repeated while it is in flight is sent once, and both callers get its answer.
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
    if !with(|rt| manifest::is_write(&rt.manifest, name)) {
        return invoke_with(name, input, if_match, key.as_deref(), approval_id).await;
    }
    let write = Write::new(name, input.clone(), if_match, approval_id);
    let (name, approval_id) = (name.to_string(), approval_id.map(str::to_string));
    write
        .join(async move {
            invoke_with(
                &name,
                input,
                if_match,
                key.as_deref(),
                approval_id.as_deref(),
            )
            .await
        })
        .await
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
    let extra = vec![("accept".to_string(), "application/json".to_string())];
    match request_authenticated("GET", path, &extra, None).await {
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
    let sent = sent_session();
    let epoch = session_epoch();
    let (status, value) = download_once(&sent, path, name)
        .await
        .map_err(bridge_problem)?;
    if status != 401 {
        return download_result(status, &value);
    }
    match recover_session(&sent).await {
        Ok(token) => {
            let retry = SentSession {
                token: Some(token),
                tenant: sent.tenant,
            };
            let (status, value) = download_once(&retry, path, name)
                .await
                .map_err(bridge_problem)?;
            if status == 401 {
                expire_session(epoch);
            }
            download_result(status, &value)
        }
        Err(()) => download_result(status, &value),
    }
}

async fn download_once(sent: &SentSession, path: &str, name: &str) -> Result<(u16, Value), String> {
    let headers = build_headers(sent, &[("accept".to_string(), "*/*".to_string())]);
    let mut map = serde_json::Map::new();
    for (header, value) in &headers {
        map.insert(header.clone(), Value::String(value.clone()));
    }
    let spec = json!({
        "path": path,
        "headers": map,
        "name": name,
    });
    let value = call_async("download", &[JsValue::from_str(&spec.to_string())]).await?;
    let value = envelope(value)?;
    let status = value.get("status").and_then(Value::as_u64).unwrap_or(0) as u16;
    Ok((status, value))
}

fn download_result(status: u16, value: &Value) -> Result<(), problem::Problem> {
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

/// Whether the current session's manifest has been answered. An empty manifest is an answer;
/// a manifest still in flight is not, and a grant must not be read as refused before it lands.
pub(crate) fn manifest_ready() -> bool {
    let session = session_key();
    session.is_some() && with(|rt| rt.manifest_for == session)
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
    let has_callback = callback.get("present").and_then(Value::as_bool) == Some(true);
    if has_callback {
        complete_callback(&callback).await?;
    }

    // Reload resume: a stored refresh token (sessionStorage) is exchanged for a fresh access
    // token before `/api/me` is read. A refused refresh lands on the signed-out screen without
    // a request; the access token is never persisted anywhere.
    let (mode, has_token) = with(|rt| (rt.auth_mode, rt.token.is_some()));
    let stored_refresh = session_get(REFRESH_KEY);
    if session_flow::should_resume(mode, has_callback, has_token, &stored_refresh) {
        store_refresh_token(&stored_refresh);
        match refresh_access_token().await {
            RefreshOutcome::Renewed { .. } => {}
            RefreshOutcome::Refused => {
                end_session(None);
                return Ok(());
            }
            RefreshOutcome::Unavailable => {
                return Err(
                    "the token endpoint could not be reached to resume the session".to_string(),
                );
            }
        }
    }

    // The chosen workspace is read before `/api/me` so the identity read carries its header.
    let stored_tenant = session_get(TENANT_KEY);
    if !stored_tenant.is_empty() {
        with(|rt| rt.tenant = Some(stored_tenant));
    }

    refresh_me().await?;
    // A tenant is named before anything tenant-scoped is called: a multi-membership sign-in
    // stops at the choice instead of sending a manifest request the server must refuse
    // (measured 400 `active_tenant_required`, #1546).
    let ready = with(|rt| rt.status == Status::SignedIn && rt.tenant.is_some());
    if ready && load_manifest().await? {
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
    let return_tenant = session_get(RETURN_TENANT_KEY);
    session_remove(RETURN_TENANT_KEY);
    with(|rt| rt.route_tenant = Some(return_tenant).filter(|id| !id.is_empty()));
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
    let pair = session_flow::parse_token_payload(&reply.body)?;
    with(|rt| rt.token = Some(pair.access_token));
    match pair
        .refresh_token
        .as_deref()
        .filter(|value| !value.is_empty())
    {
        Some(refresh) => store_refresh_token(refresh),
        None => clear_refresh_token(),
    }
    if !return_hash.is_empty() {
        call("replaceHash", &[JsValue::from_str(&return_hash)])?;
    }
    Ok(())
}

/// `GET /api/me`; one membership is named automatically so every later call carries a tenant.
async fn refresh_me() -> Result<(), String> {
    refresh_me_flow(MeRetry::default()).await
}

/// The bounded retries `/api/me` may take: the single-membership pick, a 401 renewal and a
/// stale stored workspace. Each runs at most once, so a server that never settles terminates.
#[derive(Clone, Copy, Default)]
struct MeRetry {
    pick: bool,
    unauthorized: bool,
    stale_tenant: bool,
}

async fn refresh_me_flow(retry: MeRetry) -> Result<(), String> {
    // No credential can exist yet, so the request would only ever be a 401: in dev mode
    // without the dev cookie, and in every mode while the token is not in memory. Asking
    // anyway would paint a failed request the player did nothing to cause.
    let credentialless = with(|rt| rt.token.is_none())
        && (with(|rt| rt.auth_mode) != "dev" || !bool_call("hasCookie", "conveyor_dev"));
    if credentialless {
        with(|rt| {
            rt.status = Status::SignedOut;
            // Reached by a boot or an explicit "Try again": the earlier notice is answered.
            rt.error = None;
            rt.principal = None;
            rt.principal_id = None;
            rt.memberships.clear();
            rt.tenant = None;
            rt.tenant_slug.clear();
            rt.manifest.clear();
        });
        return Ok(());
    }
    let sent = sent_session();
    let epoch = session_epoch();
    let reply = request("GET", "/api/me", &build_headers(&sent, &[]), None).await;
    // Signed out while the identity read ran: its answer must not sign the player back in.
    if session_epoch() != epoch {
        return Ok(());
    }
    let reply = reply?;
    if reply.status == 401 {
        let renewable = with(|rt| rt.token.is_some() || rt.refresh_token.is_some())
            || !session_get(REFRESH_KEY).is_empty();
        if renewable {
            if retry.unauthorized {
                // A second 401 after a successful renewal ends the session cleanly.
                end_session(Some(EXPIRED_NOTICE));
                return Ok(());
            }
            match recover_session(&sent).await {
                Ok(_) => {
                    return Box::pin(refresh_me_flow(MeRetry {
                        unauthorized: true,
                        ..retry
                    }))
                    .await;
                }
                Err(()) => {
                    if with(|rt| rt.status) == Status::SignedOut {
                        return Ok(());
                    }
                    return Err("/api/me answered 401".to_string());
                }
            }
        }
        // Dev cookie mode with no refresh token has no way to renew: the credential-less
        // boot returned above, so a 401 here is a session the server rejected (GATE.6).
        with(|rt| {
            rt.principal = None;
            rt.principal_id = None;
            rt.memberships.clear();
            if let Some(tenant) = rt.tenant.take() {
                rt.route_tenant = Some(tenant);
            }
            rt.tenant_slug.clear();
            rt.manifest.clear();
            rt.status = Status::Error;
            rt.error = Some("Your session could not be verified; sign in again.".to_string());
        });
        return Ok(());
    }
    if reply.status == 400 || reply.status == 403 {
        let problem = problem::Problem::from_body(reply.status, &reply.body);
        if session_flow::stale_tenant(&problem) && !retry.stale_tenant {
            // The stored workspace is stale or forged: drop it and re-read `/api/me` without
            // the header, so the player gets the picker instead of a failed action.
            session_remove(TENANT_KEY);
            with(|rt| {
                if let Some(tenant) = rt.tenant.take() {
                    rt.route_tenant = Some(tenant);
                }
                rt.tenant_slug.clear();
            });
            return Box::pin(refresh_me_flow(MeRetry {
                stale_tenant: true,
                ..retry
            }))
            .await;
        }
        if session_flow::tenant_required(&problem) {
            if with(|rt| rt.tenant.is_some()) && !retry.stale_tenant {
                // Re-read without the header to learn the memberships; the picker needs them.
                session_remove(TENANT_KEY);
                with(|rt| {
                    if let Some(tenant) = rt.tenant.take() {
                        rt.route_tenant = Some(tenant);
                    }
                    rt.tenant_slug.clear();
                });
                return Box::pin(refresh_me_flow(MeRetry {
                    stale_tenant: true,
                    ..retry
                }))
                .await;
            }
            with(|rt| {
                rt.status = Status::TenantRequired;
                rt.error = None;
            });
            return Ok(());
        }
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
    // /api/actions for a 2-membership sign-in). Zero memberships is the separate honest
    // no-workspace state (#4430).
    let state = session_flow::tenant_state(active.as_deref(), &memberships);
    let must_choose = state == TenantState::TenantRequired;
    let tenant = if must_choose || memberships.is_empty() {
        None
    } else {
        tenant::choose_active(active.as_deref(), &memberships)
            .or_else(|| with(|rt| rt.tenant.clone()))
    };
    let slug = if tenant.is_none() {
        String::new()
    } else if active.is_some() || memberships.len() == 1 {
        active_slug
    } else {
        with(|rt| rt.tenant_slug.clone())
    };
    let status = match state {
        TenantState::NoWorkspace => Status::NoWorkspace,
        TenantState::TenantRequired => Status::TenantRequired,
        TenantState::Ready => {
            if tenant.is_some() {
                Status::SignedIn
            } else {
                Status::TenantRequired
            }
        }
    };
    // The workspace the route was selected in, before this read replaces it.
    let left = if status == Status::SignedIn {
        with(|rt| rt.tenant.clone().or_else(|| rt.route_tenant.clone()))
    } else {
        None
    };
    with(|rt| {
        if rt.tenant != tenant || rt.principal_id != principal_id {
            rt.manifest.clear();
        }
        rt.status = status;
        rt.principal = Some((display.clone(), subject.clone()));
        rt.principal_id = principal_id;
        rt.tenant = tenant.clone();
        rt.tenant_slug = slug;
        rt.memberships = memberships;
        if status != Status::SignedIn {
            rt.manifest.clear();
        }
        rt.error = None;
    });
    // Show who is signed in, and Sign out, now: the reads that follow may be slow or never end.
    touch();
    if status == Status::SignedIn {
        if let Some(tenant) = tenant.as_deref() {
            session_set(TENANT_KEY, tenant);
            leave_workspace(left.as_deref(), tenant);
        }
    } else if status == Status::NoWorkspace || tenant.is_none() {
        session_remove(TENANT_KEY);
    }
    // The single-membership pick needs a second read so the server's answer names the tenant.
    // Only a pick that has not already been retried recurses: a server that never names the
    // tenant must terminate, not spin.
    if picked && !retry.pick {
        let _ = Box::pin(refresh_me_flow(MeRetry {
            pick: true,
            ..retry
        }))
        .await;
    }
    Ok(())
}

/// `GET /api/actions`: the role-filtered manifest, cached for the page's life. `Ok(false)`
/// means the session it was asked for has ended or was replaced: neither its answer nor its
/// failure says anything about the session the player holds now.
async fn load_manifest() -> Result<bool, String> {
    let Some(session) = session_key() else {
        return Ok(false);
    };
    let generation = with(|rt| {
        rt.manifest_generation += 1;
        rt.manifest_generation
    });
    let extra = vec![("accept".to_string(), "application/json".to_string())];
    let reply = request_authenticated("GET", "/api/actions", &extra, None).await;
    if session_key().as_ref() != Some(&session) || with(|rt| rt.manifest_generation) != generation {
        return Ok(false);
    }
    let reply = reply?;
    if reply.status != 200 {
        return Err(format!("/api/actions answered {}", reply.status));
    }
    let entries = manifest::parse(&reply.body);
    with(|rt| {
        rt.manifest = entries;
        rt.manifest_for = Some(session);
        rt.error = None;
    });
    Ok(true)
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
        session_set(
            RETURN_TENANT_KEY,
            &with(|rt| rt.route_tenant.clone()).unwrap_or_default(),
        );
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
    let Some(session) = session_key() else {
        return;
    };
    spawn_local(async move {
        let name = "decisions.create";
        // Every click is a decision of its own: the title differs, so the shared-write join in
        // `invoke_action` does not merge two of them, and WALK.SESSION.1 relies on two racing.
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
        // The record belongs to the session that wrote it, never to the one that replaced it.
        if session_key().as_ref() != Some(&session) {
            return;
        }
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
                if session_key().as_ref() == Some(&session) {
                    let _ = subscribe(&decision.id).await;
                }
            }
            Err(problem) => with(|rt| rt.problem = Some(problem)),
        }
        touch();
    });
}

/// Ends the in-memory session: clears the access token, the stored refresh token, the chosen
/// workspace, the identity, the manifest, the read model and the stream, and lands on
/// `Status::SignedOut` with the optional notice. `session_key()` then returns `None`, so every
/// tenant-scoped poller stops on its own.
pub fn end_session(notice: Option<&str>) {
    close_stream();
    with(|rt| {
        rt.session_epoch += 1;
        // An in-flight `decisions.list` must not land its rows after the session ended.
        rt.read_generation += 1;
        rt.manifest_for = None;
        rt.token = None;
        rt.refresh_token = None;
        rt.principal = None;
        rt.principal_id = None;
        rt.memberships.clear();
        if let Some(tenant) = rt.tenant.take() {
            rt.route_tenant = Some(tenant);
        }
        rt.tenant_slug.clear();
        rt.manifest.clear();
        rt.decisions.clear();
        rt.selected = None;
        rt.listed = 0;
        rt.sse_topic = None;
        rt.sse_handle = None;
        rt.sse_frames = 0;
        rt.sse_last.clear();
        rt.sse_last_id.clear();
        rt.sse_buffer.clear();
        rt.sse_sent_token = None;
        rt.sse_auth = session_flow::StreamAuth::Live;
        rt.problem = None;
        rt.status = Status::SignedOut;
        rt.error = notice.map(str::to_string);
    });
    session_remove(REFRESH_KEY);
    session_remove(TENANT_KEY);
    touch();
}

/// Signs out: clears the local session and storage keys first, then ends the credential — the
/// dev cookie through `POST /__dev/logout` (followed by a reload of `/`), or the OIDC session
/// through the issuer's end-session endpoint with this origin as the post-logout redirect.
pub fn sign_out() {
    let (mode, issuer, client_id) =
        with(|rt| (rt.auth_mode, rt.issuer.clone(), rt.client_id.clone()));
    session_remove(VERIFIER_KEY);
    session_remove(STATE_KEY);
    session_remove(RETURN_KEY);
    end_session(None);
    spawn_local(async move {
        if mode == "dev" {
            let reply = request(
                "POST",
                "/__dev/logout",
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
                rt.error = Some("the dev sign-out was refused".to_string());
                rt.status = Status::Error;
            });
            touch();
            return;
        }
        if mode == "oidc" && !issuer.is_empty() && !client_id.is_empty() {
            let origin = string_call("currentOrigin");
            let url = pkce::logout_url(&issuer, &client_id, &pkce::redirect_uri(&origin));
            let _ = call("assign", &[JsValue::from_str(&url)]);
            return;
        }
        let _ = call("assign", &[JsValue::from_str("/")]);
    });
}

/// Records the workspace the route belongs to, and drops the record ids it still names when the
/// workspace changed: a station or detail screen named by a record id means nothing in another
/// workspace. An unknown previous workspace (`None`) keeps the route as it is.
fn leave_workspace(left: Option<&str>, now: &str) {
    if left.is_some_and(|left| left != now) {
        let current = route_now();
        let route = current.clone().without_records();
        if route != current {
            // Replace, never push: the entry that named the old workspace's records is the one
            // that must stop naming them, so Back cannot land on the pre-scrub fragment.
            // Pending, or the mirror would write the still selected station back.
            replace_route(route.clone());
            mark_pending(route);
        }
    }
    with(|rt| {
        rt.route_tenant = Some(now.to_owned());
        // A route that survived the change (a guest deep link, the same workspace signing in
        // again) now belongs to this workspace.
        if has_records(&rt.route) {
            let hash = rt.route.hash();
            rt.history_owner.insert(hash, now.to_owned());
        }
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
///
/// The same workspace chosen again after an expiry returns the player to where they were; a
/// different one drops the record ids the route still names.
pub fn choose_tenant(tenant_id: &str) {
    let Some(membership) = with(|rt| tenant::find(&rt.memberships, tenant_id).cloned()) else {
        return;
    };
    let left = with(|rt| rt.tenant.clone().or_else(|| rt.route_tenant.clone()));
    leave_workspace(left.as_deref(), &membership.id);
    session_set(TENANT_KEY, &membership.id);
    close_stream();
    with(|rt| {
        // Invalidate any in-flight `refresh_decisions` for the previous tenant so its answer
        // cannot land in the newly cleared read model.
        rt.read_generation += 1;
        rt.manifest_for = None;
        rt.manifest.clear();
        rt.decisions.clear();
        rt.selected = None;
        rt.listed = 0;
        rt.sse_topic = None;
        rt.sse_handle = None;
        rt.sse_frames = 0;
        rt.sse_last.clear();
        rt.sse_last_id.clear();
        rt.sse_buffer.clear();
        rt.sse_sent_token = None;
        rt.sse_auth = session_flow::StreamAuth::Live;
        rt.tenant = Some(membership.id.clone());
        rt.tenant_slug = membership.slug.clone();
        rt.status = Status::SignedIn;
        rt.error = None;
        rt.problem = None;
    });
    touch();
    spawn_local(async move {
        match load_manifest().await {
            Ok(true) => {
                let _ = refresh_decisions().await;
            }
            // Signed out, or another workspace was chosen: that flow owns the state.
            Ok(false) => return,
            Err(message) => with(|rt| {
                rt.status = Status::Error;
                rt.error = Some(message);
                rt.manifest.clear();
            }),
        }
        touch();
    });
}

/// The `If-Match` write: `decisions.update` on the record the create produced, at the version
/// the read model holds. A stale version is refused `412` and shown verbatim.
pub fn edit_decision() {
    let Some(session) = session_key() else {
        return;
    };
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
        let (name, version) = ("decisions.update", Some(decision.version));
        let write = Write::new(name, input.clone(), version, None);
        if write.running() {
            return;
        }
        let result = write
            .join(async move { invoke(name, input, version, None).await })
            .await;
        if session_key().as_ref() != Some(&session) {
            return;
        }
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
    with(|rt| {
        rt.sse_topic = Some(topic.clone());
        rt.sse_handle = None;
        rt.sse_frames = 0;
        rt.sse_last.clear();
        rt.sse_last_id.clear();
        rt.sse_buffer.clear();
        rt.sse_sent_token = None;
        rt.sse_auth = session_flow::StreamAuth::Live;
    });
    open_stream(&topic, None)?;
    touch();
    Ok(())
}

/// Opens one SSE request with the current session headers, optionally resuming from a
/// `Last-Event-ID` cursor. The stream callback is replaced on every open.
fn open_stream(topic: &str, last_id: Option<&str>) -> Result<(), String> {
    let encoded = topic.replace(':', "%3A");
    let path = format!("/api/events?topics={encoded}");
    let mut extra = vec![("accept".to_string(), "text/event-stream".to_string())];
    if let Some(last_id) = last_id.filter(|value| !value.is_empty()) {
        extra.push(("last-event-id".to_string(), last_id.to_string()));
    }
    let sent = sent_session();
    let headers = build_headers(&sent, &extra);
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
        rt.sse_handle = Some(id);
        rt.sse_sent_token = sent.token;
    });
    Ok(())
}

fn close_stream() {
    if let Some(id) = with(|rt| rt.sse_handle.take()) {
        let _ = call("sseClose", &[JsValue::from_f64(f64::from(id))]);
    }
    with(|rt| rt.sse_sent_token = None);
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
            rt.sse_auth = rt.sse_auth.on_chunk();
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
        let status = message.get("status").and_then(Value::as_u64).unwrap_or(0) as u16;
        with(|rt| {
            rt.sse_handle = None;
            rt.sse_last = format!("stream: {error}");
        });
        if status == 401 {
            recover_stream();
        }
        touch();
    }
}

/// Handles a 401 on the stream: renews the token once through the same single-flight path and
/// re-opens the topic with the new bearer and the `Last-Event-ID` cursor. A refusal (or a 401 on
/// the reopened stream before its first chunk proves it live) ends the session cleanly; once a
/// chunk arrives the stream is live again and a later expiry renews once more.
fn recover_stream() {
    let (topic, last_id, sent_token, auth) = with(|rt| {
        (
            rt.sse_topic.clone(),
            rt.sse_last_id.clone(),
            rt.sse_sent_token.clone(),
            rt.sse_auth,
        )
    });
    let Some(topic) = topic else {
        return;
    };
    let (renew, next) = auth.on_unauthorized();
    if !renew {
        end_session(Some(EXPIRED_NOTICE));
        return;
    }
    with(|rt| rt.sse_auth = next);
    let session = session_key();
    spawn_local(async move {
        let sent = SentSession {
            token: sent_token,
            tenant: with(|rt| rt.tenant.clone()),
        };
        // Reopen only for the session that lost it, and never over a stream that replaced it.
        if recover_session(&sent).await.is_ok()
            && session.is_some()
            && session_key() == session
            && with(|rt| rt.sse_handle.is_none() && rt.sse_topic.as_deref() == Some(topic.as_str()))
        {
            let _ = open_stream(&topic, Some(&last_id));
            touch();
        }
    });
}

// ── history ─────────────────────────────────────────────────────────────────────────────

/// Whether the route names workspace records: a tenant station room or a destination's record
/// parameter. [`route::Route::without_records`] is the single rule for what belongs to a
/// workspace, so a shared fragment like `#/floor/4/room/op9` never counts as records.
fn has_records(route: &route::Route) -> bool {
    route.clone().without_records() != *route
}

/// Takes the fragment the browser restored (`None` when nothing is pending). An entry that
/// names records owned by another workspace is scrubbed and replaced in place before it reaches
/// the world, so Back can never restore the old workspace's record ids.
pub fn take_pop() -> Option<String> {
    let hash = with(|rt| rt.pop.take())?;
    let route = route::Route::parse(&hash);
    let key = route.hash();
    let (current, owner) = with(|rt| {
        let current = if rt.status == Status::SignedIn {
            rt.tenant.clone()
        } else {
            None
        };
        (current, rt.history_owner.get(&key).cloned())
    });
    let Some(current) = current else {
        return Some(hash);
    };
    if !has_records(&route) {
        return Some(hash);
    }
    if owner.as_deref().is_some_and(|owner| owner != current) {
        let clean = route.without_records();
        let clean_hash = clean.hash();
        let _ = call("replaceHash", &[JsValue::from_str(&clean_hash)]);
        with(|rt| {
            rt.route = clean;
            rt.route_tenant = Some(current);
        });
        touch();
        return Some(clean_hash);
    }
    with(|rt| {
        rt.history_owner.insert(key, current);
    });
    Some(hash)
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
    write_history(value, false);
}

/// Replaces the current history entry instead of pushing one: a workspace change scrubs its
/// record ids this way so the entry that named them is overwritten, not left behind for Back.
fn replace_route(value: route::Route) {
    write_history(value, true);
}

fn write_history(value: route::Route, replace: bool) {
    let hash = value.hash();
    let records = has_records(&value);
    let replace = with(|rt| {
        let replace = replace || !rt.pushed;
        rt.pushed = true;
        rt.route = value;
        if records
            && rt.status == Status::SignedIn
            && let Some(tenant) = rt.tenant.clone()
        {
            rt.history_owner.insert(hash.clone(), tenant);
        }
        replace
    });
    let _ = call(
        if replace { "replaceHash" } else { "pushHash" },
        &[JsValue::from_str(&hash)],
    );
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
