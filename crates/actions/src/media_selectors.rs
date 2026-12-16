//! `media.verify_selectors` — the job-backed selector probe and browser-pass action (#2745).
//!
//! The action validates the page targets and selector rows, including the Gherkin runner's
//! one-selector-form grammar (through `conveyor_media::browser::gherkin::probe_locator`) before
//! any browser can start, seals the write-only `session` and `login` payloads into job secrets
//! exactly like `media.record_browser`, reserves the late one-time-code secret name when the
//! login declares a human-answered challenge, and enqueues exactly one
//! `media.verify_selectors` job.
//!
//! The executor writes the declared outputs — `corpus.json`, `browser-pass.md` and one PNG per
//! requested scene/page id — carrying public evidence only. Once the job succeeds this action's
//! detached handler materialises each declared output as an active tenant document (pointing at
//! the runner's stored object, with its content hash and size) and names those documents in the
//! result. This module never copies a cookie, password, one-time code or TOTP secret into params,
//! the result, a document name or a document title.
//!
//! The handler is detached (#1735 P3): it holds the pool, never an invocation transaction, while
//! it waits for the runner job and then stores the documents in short scoped transactions.

use std::borrow::Cow;
use std::collections::BTreeSet;
use std::time::{Duration, Instant};

use conveyor_media::browser::{gherkin, selector_probe};
use conveyor_media::common::CapabilityError;
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::invoke::{ActionError, HandlerCtx};
use crate::media::{
    LOGIN_DOCUMENT, LOGIN_SECRET_PREFIX, OTP_DOCUMENT, OTP_SECRET_PREFIX, SESSION_DOCUMENT,
    SESSION_SECRET_PREFIX,
};
use crate::registry::ActionRegistration;
use crate::spec::{
    ActionKind, ActionSpec, AgentHints, Confirm, DetachedFuture, Effect, FieldError, HandlerOutput,
    HandlerRef, SchemaRef, Scope, Tenancy,
};

/// The action's name, as the broker and the registry spell it.
pub const ACTION: &str = "media.verify_selectors";

/// The action's budget. It covers the runner job and the document writes; it stops this much
/// before the engine's own deadline.
pub const TIMEOUT_MS: u32 = 900_000;

/// The chain stops this long before the engine's own deadline.
const SAFETY_MARGIN_MS: u64 = 30_000;

/// How often the job row is read while waiting for the executor.
const POLL_INTERVAL_MS: u64 = 100;

/// One page target the probe opens.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SelectorPageIn {
    /// The page id selector rows reference.
    pub id: String,
    /// The absolute `http(s)` or `file` URL to open.
    pub url: String,
    /// One screenshot is captured for this scene id; defaults to the page id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scene_id: Option<String>,
    /// Several scene ids captured from this page; wins over `scene_id` when present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scenes: Option<Vec<String>>,
    /// Whether the page requires the sealed session or login before it is probed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub requires_auth: Option<bool>,
}

/// One selector row to verify.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SelectorRowIn {
    /// The row id, unique in the corpus.
    pub id: String,
    /// The page target id this row is verified against.
    pub page: String,
    /// A human-readable element description.
    pub element: String,
    /// The selector, in the runner's one-selector-form grammar.
    pub selector: String,
    /// `proven_live` (default), `pending` or `failed`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_status: Option<String>,
    /// Whether the row names a click target whose first-match ordering is checked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub click_target: Option<bool>,
    /// The recorded reason a pending row stays pending (required when pending).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pending_reason: Option<String>,
}

/// `media.verify_selectors` input.
#[derive(Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct VerifySelectorsIn {
    /// The page targets the probe opens, in order.
    pub pages: Vec<SelectorPageIn>,
    /// The selector rows to verify.
    pub selectors: Vec<SelectorRowIn>,
    /// Selectors hidden with `display: none !important` by injected CSS with CSP bypass.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hidden_selectors: Option<Vec<String>>,
    /// Extra CSS injected into every document.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hide_css: Option<String>,
    /// Let documents load despite their CSP header (enabled automatically for hidden selectors).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bypass_csp: Option<bool>,
    /// The deployment's explicit permission to reach `http(s)` URLs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow_network: Option<bool>,
    /// The in-estate/test permission for private, loopback or local hosts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow_private_network: Option<bool>,
    /// A Playwright `storageState` JSON object applied to the browser. Write-only: sealed under a
    /// generated `media.session.<uuid>` name; only the work-directory path and secret name reach
    /// the job.
    #[serde(default, skip_serializing)]
    #[schemars(extend("x-secret" = true))]
    pub session: Option<Value>,
    /// The login object the executor drives, with an optional `otp` challenge. Write-only: sealed
    /// under a generated `media.login.<uuid>` name; only the work-directory path and secret name
    /// reach the job.
    #[serde(default, skip_serializing)]
    #[schemars(extend("x-secret" = true))]
    pub login: Option<Value>,
    /// The deployed revision SHA recorded in the corpus when supplied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deployed_sha: Option<String>,
}

/// The session and login are secrets: no `{:?}`, log line or error may print a cookie or password.
impl std::fmt::Debug for VerifySelectorsIn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VerifySelectorsIn")
            .field("pages", &self.pages)
            .field("selectors", &self.selectors)
            .field("hidden_selectors", &self.hidden_selectors)
            .field("hide_css", &self.hide_css)
            .field("bypass_csp", &self.bypass_csp)
            .field("allow_network", &self.allow_network)
            .field("allow_private_network", &self.allow_private_network)
            .field("session", &self.session.as_ref().map(|_| "[redacted]"))
            .field("login", &self.login.as_ref().map(|_| "[redacted]"))
            .field("deployed_sha", &self.deployed_sha)
            .finish()
    }
}

/// One stored tenant document for a selector-verification output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct VerifySelectorsDocumentOut {
    /// The executor output name (`corpus.json`, `browser-pass.md`, `<scene>.png`).
    pub name: String,
    /// The stored document's MIME type.
    pub content_type: String,
    /// The stored tenant document id.
    pub document_id: Uuid,
    /// The SHA-256 of the stored bytes, lowercase hex.
    pub content_hash: String,
    /// The stored byte size.
    pub size_bytes: i64,
    /// The scene id when the document is a screenshot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scene_id: Option<String>,
}

/// `media.verify_selectors` result: the job and the tenant documents it stored.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct VerifySelectorsOut {
    /// The `job` row the runner dispatched.
    pub job_id: Uuid,
    /// The capability kind, exactly the action's own name.
    pub kind: String,
    /// The stored selector-corpus document (`application/json`).
    pub corpus_document: VerifySelectorsDocumentOut,
    /// The stored browser-pass document (`text/markdown`).
    pub browser_pass_document: VerifySelectorsDocumentOut,
    /// The stored screenshot documents, one per requested scene id, in request order.
    pub screenshots: Vec<VerifySelectorsDocumentOut>,
}

fn field_error(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}

fn invalid(field: &str, detail: impl Into<String>) -> ActionError {
    field_error(field, "invalid_value", detail)
}

fn capability_error(field: &str, error: CapabilityError) -> ActionError {
    match error {
        CapabilityError::Refused { code, message } => field_error(field, &code, message),
        other => invalid(field, other.to_string()),
    }
}

impl VerifySelectorsIn {
    /// Validate the input and build the executor params. Selector rows pass the same
    /// one-selector-form parser the Gherkin runner uses before any secret or job exists.
    pub fn params(self) -> Result<Value, ActionError> {
        if self.pages.is_empty() {
            return Err(invalid("pages", "must name at least one page target"));
        }
        if self.selectors.is_empty() {
            return Err(invalid("selectors", "must name at least one selector row"));
        }
        let allow_network = self.allow_network.unwrap_or(false);
        let allow_private_network = self.allow_private_network.unwrap_or(false);
        let mut page_ids: BTreeSet<String> = BTreeSet::new();
        let mut scene_ids: BTreeSet<String> = BTreeSet::new();
        let mut screenshot_names: BTreeSet<String> = BTreeSet::new();
        for (index, page) in self.pages.iter().enumerate() {
            let field = format!("pages[{index}]");
            if page.id.trim().is_empty() {
                return Err(invalid(&format!("{field}.id"), "must not be empty"));
            }
            if !page_ids.insert(page.id.clone()) {
                return Err(invalid(
                    &format!("{field}.id"),
                    format!("duplicate page id {:?}", page.id),
                ));
            }
            selector_probe::check_page_url(&page.url, allow_network, allow_private_network)
                .map_err(|error| capability_error(&format!("{field}.url"), error))?;
            if let Some(scene) = page.scene_id.as_deref()
                && scene.is_empty()
            {
                return Err(invalid(&format!("{field}.scene_id"), "must not be empty"));
            }
            if let Some(list) = page.scenes.as_deref() {
                if list.is_empty() {
                    return Err(invalid(&format!("{field}.scenes"), "must not be empty"));
                }
                if list.iter().any(|scene| scene.is_empty()) {
                    return Err(invalid(
                        &format!("{field}.scenes"),
                        "entries must be non-empty strings",
                    ));
                }
            }
            let scenes = selector_probe::resolved_scene_ids(
                &page.id,
                page.scene_id.as_deref(),
                page.scenes.as_deref(),
            );
            for scene in scenes {
                if !scene_ids.insert(scene.clone()) {
                    return Err(invalid(
                        &format!("{field}.scenes"),
                        format!("duplicate scene id {scene:?}"),
                    ));
                }
                let file = selector_probe::screenshot_name(&scene);
                if !screenshot_names.insert(file.clone()) {
                    return Err(invalid(
                        &format!("{field}.scenes"),
                        format!("scene id {scene:?} collides on screenshot file {file:?}"),
                    ));
                }
            }
        }
        let mut row_ids: BTreeSet<String> = BTreeSet::new();
        for (index, row) in self.selectors.iter().enumerate() {
            let field = format!("selectors[{index}]");
            if row.id.trim().is_empty() {
                return Err(invalid(&format!("{field}.id"), "must not be empty"));
            }
            if !row_ids.insert(row.id.clone()) {
                return Err(invalid(
                    &format!("{field}.id"),
                    format!("duplicate selector row id {:?}", row.id),
                ));
            }
            if !page_ids.contains(&row.page) {
                return Err(invalid(
                    &format!("{field}.page"),
                    format!("page {:?} names no page target", row.page),
                ));
            }
            if row.element.trim().is_empty() {
                return Err(invalid(&format!("{field}.element"), "must not be empty"));
            }
            if row.selector.trim().is_empty() {
                return Err(invalid(&format!("{field}.selector"), "must not be empty"));
            }
            gherkin::probe_locator(&row.selector)
                .map_err(|error| capability_error(&format!("{field}.selector"), error))?;
            if let Some(status) = row.expected_status.as_deref()
                && !matches!(status, "proven_live" | "pending" | "failed")
            {
                return Err(invalid(
                    &format!("{field}.expected_status"),
                    "must be proven_live, pending or failed",
                ));
            }
            let pending =
                row.expected_status.as_deref() == Some("pending") || row.pending_reason.is_some();
            if pending
                && row
                    .pending_reason
                    .as_deref()
                    .is_none_or(|reason| reason.trim().is_empty())
            {
                return Err(invalid(
                    &format!("{field}.pending_reason"),
                    "is required for a pending row",
                ));
            }
        }
        if let Some(hidden) = &self.hidden_selectors
            && hidden.iter().any(|selector| selector.trim().is_empty())
        {
            return Err(invalid(
                "hidden_selectors",
                "entries must be non-empty strings",
            ));
        }
        if let Some(session) = &self.session
            && !session.is_object()
        {
            return Err(invalid(
                "session",
                "must be the Playwright storageState JSON object",
            ));
        }
        if let Some(login) = &self.login
            && !login.is_object()
        {
            return Err(invalid(
                "login",
                "must be the login object the executor drives",
            ));
        }
        let otp_needs_answer = crate::media::login_otp(self.login.as_ref())?
            .is_some_and(|otp| !crate::media::otp_declares_totp(otp));
        let has_session = self.session.is_some();
        let has_login = self.login.is_some();
        let mut params = serde_json::to_value(&self).map_err(|_| ActionError::internal())?;
        if has_session {
            params["session"] = Value::String(format!("inputs/{SESSION_DOCUMENT}"));
        }
        if has_login {
            params["login"] = Value::String(format!("inputs/{LOGIN_DOCUMENT}"));
        }
        if otp_needs_answer {
            params["otp"] = Value::String(format!("inputs/{OTP_DOCUMENT}"));
        }
        Ok(params)
    }
}

/// The `(scene_id, file_name)` pairs the request resolves: an explicit `scenes` list wins, then
/// `scene_id`, then the page id itself.
fn scene_screenshots(params: &Value) -> Vec<(String, String)> {
    let mut out = Vec::new();
    if let Some(pages) = params.get("pages").and_then(Value::as_array) {
        for page in pages {
            let id = page.get("id").and_then(Value::as_str).unwrap_or("");
            let single = page.get("scene_id").and_then(Value::as_str);
            let list: Option<Vec<String>> =
                page.get("scenes").and_then(Value::as_array).map(|items| {
                    items
                        .iter()
                        .filter_map(Value::as_str)
                        .map(str::to_string)
                        .collect()
                });
            for scene in selector_probe::resolved_scene_ids(id, single, list.as_deref()) {
                out.push((scene.clone(), selector_probe::screenshot_name(&scene)));
            }
        }
    }
    out
}

/// What the executor writes for one validated request: the corpus and browser-pass documents
/// plus one screenshot per resolved scene id. Shared with `media::declared_outputs`.
pub(crate) fn declared_outputs(params: &Value) -> Vec<(String, &'static str)> {
    let mut outputs = vec![
        (
            selector_probe::CORPUS_DOCUMENT.to_string(),
            "application/json",
        ),
        (
            selector_probe::BROWSER_PASS_DOCUMENT.to_string(),
            "text/markdown",
        ),
    ];
    for (_, file) in scene_screenshots(params) {
        outputs.push((file, "image/png"));
    }
    outputs
}

// ── the detached handler and the stored documents ────────────────────────────────────────────

fn media_verify_selectors_handler(
    pool: &PgPool,
    ctx: HandlerCtx,
    input: Value,
) -> DetachedFuture<'_> {
    Box::pin(async move {
        let input: VerifySelectorsIn =
            serde_json::from_value(input).map_err(ActionError::from_serde)?;
        let outcome = compose(pool, &ctx, input).await?;
        let value = serde_json::to_value(outcome).map_err(ActionError::serialize)?;
        Ok(HandlerOutput::ok(value))
    })
}

async fn compose(
    pool: &PgPool,
    ctx: &HandlerCtx,
    input: VerifySelectorsIn,
) -> Result<VerifySelectorsOut, ActionError> {
    let session = input.session.clone();
    let login = input.login.clone();
    // Validate everything before sealing a secret or enqueuing a job.
    let mut params = input.params()?;
    let shots = scene_screenshots(&params);
    let mut tx = store::begin_scoped(pool, ctx.tenant)
        .await
        .map_err(|error| {
            tracing::error!(%error, "media.verify_selectors: scope the enqueue transaction");
            ActionError::internal()
        })?;
    if let Some(session) = session {
        let name = format!("{SESSION_SECRET_PREFIX}{}", Uuid::now_v7());
        let bytes = serde_json::to_vec(&session).map_err(|_| ActionError::internal())?;
        store::secret::create_secret_tx(&mut *tx, ctx.tenant, &name, &bytes, "job")
            .await
            .map_err(|error| crate::documents::secret_error(error, ACTION))?;
        params["session_secret"] = Value::String(name);
    }
    if let Some(login) = login {
        let name = format!("{LOGIN_SECRET_PREFIX}{}", Uuid::now_v7());
        let bytes = serde_json::to_vec(&login).map_err(|_| ActionError::internal())?;
        store::secret::create_secret_tx(&mut *tx, ctx.tenant, &name, &bytes, "job")
            .await
            .map_err(|error| crate::documents::secret_error(error, ACTION))?;
        params["login_secret"] = Value::String(name);
    }
    if params.get("otp").is_some() {
        params["otp_secret"] = Value::String(format!("{OTP_SECRET_PREFIX}{}", Uuid::now_v7()));
    }
    let job = crate::media::enqueue_job(&mut *tx, ctx, ACTION, params, None).await?;
    tx.commit().await.map_err(|error| {
        tracing::error!(%error, "media.verify_selectors: commit the enqueue transaction");
        ActionError::internal()
    })?;
    let job_id = job.job_id;
    let kind = job.kind;
    wait_for_selector_job(pool, ctx.tenant, job_id).await?;
    let stored = store_selector_documents(pool, ctx, job_id, &shots).await?;
    Ok(VerifySelectorsOut {
        job_id,
        kind,
        corpus_document: stored.corpus,
        browser_pass_document: stored.browser_pass,
        screenshots: stored.screenshots,
    })
}

async fn wait_for_selector_job(
    pool: &PgPool,
    tenant: conveyor_domain::TenantId,
    job_id: Uuid,
) -> Result<(), ActionError> {
    let deadline = Instant::now()
        + Duration::from_millis(u64::from(TIMEOUT_MS).saturating_sub(SAFETY_MARGIN_MS));
    loop {
        let job = store::jobs::get(pool, tenant, job_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, %job_id, "media.verify_selectors: read the job");
                ActionError::internal()
            })?
            .ok_or_else(|| {
                ActionError::new(
                    500,
                    "selector_job_missing",
                    format!("the selector job {job_id} disappeared"),
                )
            })?;
        match job.status.as_str() {
            "succeeded" => return Ok(()),
            "failed" | "dead" | "cancelled" => {
                let detail = job.last_error.as_deref().unwrap_or("no error was recorded");
                return Err(ActionError::new(
                    502,
                    "selector_job_failed",
                    format!("the selector job {job_id} ended {}: {detail}", job.status),
                ));
            }
            _ => {}
        }
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(ActionError::new(
                504,
                "selector_job_timeout",
                format!("the selector job {job_id} did not finish inside the action's budget"),
            ));
        }
        tokio::time::sleep(Duration::from_millis(POLL_INTERVAL_MS).min(left)).await;
    }
}

struct StoredSelectorDocuments {
    corpus: VerifySelectorsDocumentOut,
    browser_pass: VerifySelectorsDocumentOut,
    screenshots: Vec<VerifySelectorsDocumentOut>,
}

fn missing_document_error(job_id: Uuid, name: &str) -> ActionError {
    ActionError::new(
        502,
        "selector_document_missing",
        format!("selector job {job_id} succeeded without storing the declared output {name:?}"),
    )
}

async fn store_selector_documents(
    pool: &PgPool,
    ctx: &HandlerCtx,
    job_id: Uuid,
    shots: &[(String, String)],
) -> Result<StoredSelectorDocuments, ActionError> {
    let run = store::runner::latest(pool, ctx.tenant, job_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, %job_id, "media.verify_selectors: read the runner attempt");
            ActionError::internal()
        })?
        .ok_or_else(|| {
            ActionError::new(
                502,
                "selector_artefacts_missing",
                format!("selector job {job_id} has no runner attempt to materialise"),
            )
        })?;
    let artefacts = store::runner::artefacts(pool, ctx.tenant, run.id)
        .await
        .map_err(|error| {
            tracing::error!(%error, %job_id, "media.verify_selectors: read the runner artefacts");
            ActionError::internal()
        })?;
    let mut tx = store::begin_scoped(pool, ctx.tenant)
        .await
        .map_err(|error| {
            tracing::error!(%error, %job_id, "media.verify_selectors: scope the document writes");
            ActionError::internal()
        })?;
    let corpus_artefact = artefacts
        .iter()
        .find(|artefact| artefact.name == selector_probe::CORPUS_DOCUMENT)
        .ok_or_else(|| missing_document_error(job_id, selector_probe::CORPUS_DOCUMENT))?;
    let corpus = store_selector_document_tx(
        &mut *tx,
        ctx,
        job_id,
        corpus_artefact,
        "application/json",
        "corpus",
        &format!("Selector corpus {job_id}"),
        None,
    )
    .await?;
    let pass_artefact = artefacts
        .iter()
        .find(|artefact| artefact.name == selector_probe::BROWSER_PASS_DOCUMENT)
        .ok_or_else(|| missing_document_error(job_id, selector_probe::BROWSER_PASS_DOCUMENT))?;
    let browser_pass = store_selector_document_tx(
        &mut *tx,
        ctx,
        job_id,
        pass_artefact,
        "text/markdown",
        "browser-pass",
        &format!("Browser pass {job_id}"),
        None,
    )
    .await?;
    let mut screenshots = Vec::with_capacity(shots.len());
    for (scene_id, file) in shots {
        let artefact = artefacts
            .iter()
            .find(|artefact| artefact.name == *file)
            .ok_or_else(|| missing_document_error(job_id, file))?;
        let stored = store_selector_document_tx(
            &mut *tx,
            ctx,
            job_id,
            artefact,
            "image/png",
            "screenshot",
            &format!("Selector screenshot {file} {job_id}"),
            Some(scene_id),
        )
        .await?;
        screenshots.push(stored);
    }
    tx.commit().await.map_err(|error| {
        tracing::error!(%error, %job_id, "media.verify_selectors: commit the document writes");
        ActionError::internal()
    })?;
    Ok(StoredSelectorDocuments {
        corpus,
        browser_pass,
        screenshots,
    })
}

#[allow(clippy::too_many_arguments)]
async fn store_selector_document_tx(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    job_id: Uuid,
    artefact: &store::runner::ArtefactRow,
    declared_content_type: &str,
    role: &str,
    title: &str,
    scene_id: Option<&str>,
) -> Result<VerifySelectorsDocumentOut, ActionError> {
    if !artefact
        .content_type
        .eq_ignore_ascii_case(declared_content_type)
    {
        return Err(ActionError::new(
            502,
            "selector_artefact_mismatch",
            format!(
                "selector job {job_id}: artefact {:?} has content type {:?}, expected {declared_content_type:?}",
                artefact.name, artefact.content_type
            ),
        ));
    }
    let document_id = Uuid::new_v5(
        &Uuid::NAMESPACE_URL,
        format!(
            "conveyor:media-selectors:{}:{}:{}:{}",
            ctx.tenant.as_uuid(),
            job_id,
            artefact.name,
            artefact.sha256
        )
        .as_bytes(),
    );
    let recorded_by = (!ctx.actor_id.is_nil()).then_some(ctx.actor_id);
    if let Some(existing) = store::document::get_document_tx(&mut *conn, ctx.tenant, document_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, %job_id, "media.verify_selectors: read the existing document");
            crate::documents::document_error(error, ACTION)
        })?
    {
        if existing.status == "active"
            && existing.content_hash.as_deref() == Some(artefact.sha256.as_str())
        {
            return Ok(VerifySelectorsDocumentOut {
                name: artefact.name.clone(),
                content_type: artefact.content_type.clone(),
                document_id,
                content_hash: artefact.sha256.clone(),
                size_bytes: artefact.bytes,
                scene_id: scene_id.map(str::to_owned),
            });
        }
        return Err(ActionError::new(
            409,
            "document_conflict",
            format!(
                "the selector document for job {job_id} ({:?}) already exists as {} ({})",
                artefact.name, existing.id, existing.status
            ),
        ));
    }
    let mut meta = serde_json::json!({
        "content_type": artefact.content_type.clone(),
        "size_bytes": artefact.bytes,
        "sha256": artefact.sha256.clone(),
        "job_id": job_id.to_string(),
        "job_kind": ACTION,
        "artefact": artefact.name.clone(),
        "role": role,
        "action": ACTION,
    });
    if let Some(scene_id) = scene_id {
        meta["scene_id"] = Value::String(scene_id.to_owned());
    }
    let record = store::document::create_document_tx(
        &mut *conn,
        ctx.tenant,
        &store::document::NewDocument {
            id: document_id,
            project_id: None,
            card_id: None,
            parent_document_id: None,
            kind: "document".to_owned(),
            title: title.to_owned(),
            status: "active".to_owned(),
            object_key: Some(artefact.object_key.clone()),
            content_hash: Some(artefact.sha256.clone()),
            body: None,
            external_ref: None,
            meta,
            publishable: false,
            category: None,
            unit: None,
            created_by: recorded_by,
            updated_by: recorded_by,
        },
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, %job_id, "media.verify_selectors: store the selector document");
        crate::documents::document_error(error, ACTION)
    })?;
    store::document::write_document_revision_tx(
        &mut *conn,
        ctx.tenant,
        &record,
        "created",
        recorded_by,
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, %job_id, "media.verify_selectors: append the document revision");
        crate::documents::document_error(error, ACTION)
    })?;
    Ok(VerifySelectorsDocumentOut {
        name: artefact.name.clone(),
        content_type: artefact.content_type.clone(),
        document_id,
        content_hash: artefact.sha256.clone(),
        size_bytes: artefact.bytes,
        scene_id: scene_id.map(str::to_owned),
    })
}

// ── registration ───────────────────────────────────────────────────────────────────────────

fn verify_selectors_input() -> schemars::Schema {
    schemars::schema_for!(VerifySelectorsIn)
}

fn verify_selectors_output() -> schemars::Schema {
    schemars::schema_for!(VerifySelectorsOut)
}

fn verify_selectors_spec() -> ActionSpec {
    ActionSpec {
        name: Cow::Borrowed(ACTION),
        version: 1,
        kind: ActionKind::Internal,
        input: SchemaRef::Compiled(verify_selectors_input),
        output: SchemaRef::Compiled(verify_selectors_output),
        scopes: Cow::Borrowed(&[Scope::CapabilitiesWrite]),
        idempotent: true,
        timeout_ms: TIMEOUT_MS,
        effect: Effect::Write,
        confirm: Confirm::None,
        tenancy: Tenancy::Tenant,
        agent: AgentHints::default(),
        task_capable: false,
        captures_usage: false,
        artefact: None,
        approval_target: None,
        // Detached: no invocation transaction is held while the probe job runs (#1735 P3).
        handler: HandlerRef::Detached(media_verify_selectors_handler),
    }
}
inventory::submit! { ActionRegistration::new(verify_selectors_spec) }
