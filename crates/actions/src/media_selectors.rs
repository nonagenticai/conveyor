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
//! requested scene/page id — carrying public evidence only. This module never copies a cookie,
//! password, one-time code or TOTP secret into params, the result or a document name.

use std::collections::BTreeSet;

use conveyor_media::browser::{gherkin, selector_probe};
use conveyor_media::common::CapabilityError;
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::{ActionError, HandlerCtx};
use crate::media::{
    LOGIN_DOCUMENT, LOGIN_SECRET_PREFIX, OTP_DOCUMENT, OTP_SECRET_PREFIX, SESSION_DOCUMENT,
    SESSION_SECRET_PREFIX,
};
use crate::spec::FieldError;

/// The action's name, as the broker and the registry spell it.
pub const ACTION: &str = "media.verify_selectors";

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

/// `media.verify_selectors` result: the job and the artefacts the executor will write.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct VerifySelectorsOut {
    /// The `job` row the runner dispatches.
    pub job_id: Uuid,
    /// The capability kind, exactly the action's own name.
    pub kind: String,
    /// The declared selector-corpus document name.
    pub corpus_document: String,
    /// The declared browser-pass document name.
    pub browser_pass_document: String,
    /// The declared screenshot file names, one per requested scene/page id.
    pub screenshots: Vec<String>,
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
                outputs.push((selector_probe::screenshot_name(&scene), "image/png"));
            }
        }
    }
    outputs
}

/// Probe the selector corpus against the target pages and store the corpus and browser-pass
/// documents as job artefacts.
#[crate::action(
    name = "media.verify_selectors",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn media_verify_selectors(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: VerifySelectorsIn,
) -> Result<VerifySelectorsOut, ActionError> {
    let session = input.session.clone();
    let login = input.login.clone();
    // Validate everything before sealing a secret or enqueuing a job.
    let mut params = input.params()?;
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
    let screenshots: Vec<String> = declared_outputs(&params)
        .into_iter()
        .filter(|(_, content_type)| *content_type == "image/png")
        .map(|(name, _)| name)
        .collect();
    let job = crate::media::enqueue_job(tx, &ctx, ACTION, params, None).await?;
    Ok(VerifySelectorsOut {
        job_id: job.job_id,
        kind: job.kind,
        corpus_document: selector_probe::CORPUS_DOCUMENT.to_string(),
        browser_pass_document: selector_probe::BROWSER_PASS_DOCUMENT.to_string(),
        screenshots,
    })
}
