#![forbid(unsafe_code)]
//! conveyor#1992 — the app-review capture and scoring actions (W2V gap U6).
//!
//! Three actions over the `app_capture` / `app_review` store
//! (`crates/store/src/app_review.rs`):
//!
//! - `app_review.capture` — store a screenshot or recording through the one document upload path
//!   ([`create_from_bytes`]) and bind the resulting document to the app it came from. A media
//!   type outside `image/*` / `video/*` is a typed `422 invalid_media_type` and nothing is
//!   written; the store enforces the same rule as a CHECK as the backstop.
//! - `app_review.start` — open a review row and run the deterministic app critique over the
//!   capture's document. The analysis is the same library path `analyse.assess` uses for its
//!   `app` rubric: [`fetch_bytes`] → [`Document`] → [`conveyor_analysis::app::analyse`] with
//!   empty HTTP evidence. There is no model call and no second engine. The review completes in
//!   the same transaction, so a capture can never be left with a `running` row whose analysis
//!   failed.
//! - `app_review.report` — the completed review's `{capture_id, scores, findings}`. A review
//!   still `running` is a `409 review_incomplete`; scores are never invented for it.
//!
//! Scope vocabulary: this build's closed `Scope` enum has no `app-review:*` pair, so the family
//! reuses the document scopes it derives from — capture and start write (`documents:write`),
//! report reads (`documents:read`).

use base64::Engine as _;
use chrono::{DateTime, Utc};
use conveyor_analysis::app::{PageEvidence, analyse};
use conveyor_analysis::model::Document;
use conveyor_store::app_review::{
    CaptureView, ReviewStoreError, ReviewView, complete_review_tx, create_capture_tx,
    create_review_tx, get_capture_tx, get_review_tx,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::control::{invalid, store_error};
use crate::documents::actions::{NewBytesDocument, create_from_bytes, fetch_bytes};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

/// `app_review.capture`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AppReviewCaptureIn {
    /// The app the capture belongs to (bundle id, package name or display name).
    pub app_identifier: String,
    /// The screenshot or recording, base64 (standard alphabet, padded).
    pub content_base64: String,
    /// The MIME type. Must be `image/*` or `video/*`; the document allowlist applies after.
    pub content_type: String,
    /// The stored document's display title; defaults to the app identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// `app_review.start`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AppReviewStartIn {
    /// The capture to review.
    pub capture_id: Uuid,
}

/// `app_review.report`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AppReviewReportIn {
    /// The completed review to report.
    pub review_id: Uuid,
}

/// One capture as the actions return it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AppCaptureOut {
    /// Row id.
    pub id: Uuid,
    /// The app the capture belongs to.
    pub app_identifier: String,
    /// The store document holding the screenshot or recording.
    pub document_id: Uuid,
    /// The document's media type.
    pub media_type: String,
    /// When the capture was recorded.
    pub created_at: DateTime<Utc>,
}

impl From<CaptureView> for AppCaptureOut {
    fn from(view: CaptureView) -> Self {
        Self {
            id: view.id,
            app_identifier: view.app_identifier,
            document_id: view.document_id,
            media_type: view.media_type,
            created_at: view.created_at,
        }
    }
}

/// One review as `start` returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AppReviewOut {
    /// Row id.
    pub id: Uuid,
    /// The capture this review analyses.
    pub capture_id: Uuid,
    /// `running` or `complete` (`complete` for a successful `start`).
    pub status: String,
    /// The report's scorecard document.
    pub scores: Value,
    /// The report's findings list.
    pub findings: Value,
    /// When the review started.
    pub created_at: DateTime<Utc>,
}

impl From<ReviewView> for AppReviewOut {
    fn from(view: ReviewView) -> Self {
        Self {
            id: view.id,
            capture_id: view.capture_id,
            status: view.status,
            scores: view.scores,
            findings: view.findings,
            created_at: view.created_at,
        }
    }
}

/// `app_review.report`'s output: the completed review's figures and findings.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AppReviewReportOut {
    /// The capture the review analysed.
    pub capture_id: Uuid,
    /// The report's scorecard document.
    pub scores: Value,
    /// The report's findings list.
    pub findings: Value,
}

/// The media rule this flow may inspect: a still image or a recording.
///
/// The same rule is a CHECK on `app_capture.media_type`; this copy exists so the caller gets a
/// typed refusal before any document is stored.
fn is_inspectable_media_type(media_type: &str) -> bool {
    media_type.starts_with("image/") || media_type.starts_with("video/")
}

fn invalid_media_type(media_type: String) -> ActionError {
    ActionError::new(
        422,
        "invalid_media_type",
        format!("media type {media_type:?} is neither image/* nor video/*"),
    )
}

/// A store refusal on the capture path.
fn capture_error(error: ReviewStoreError, action: &str) -> ActionError {
    match error {
        ReviewStoreError::InvalidMediaType(media_type) => invalid_media_type(media_type),
        ReviewStoreError::NotFound(id) => ActionError::new(
            404,
            "capture_not_found",
            format!("no app capture {id} in this tenant"),
        ),
        ReviewStoreError::Incomplete { id, status } => ActionError::new(
            409,
            "review_incomplete",
            format!("app review {id} is {status}, not running"),
        ),
        ReviewStoreError::Database(error) => store_error(error, action),
    }
}

/// A store refusal on the review path.
fn review_error(error: ReviewStoreError, action: &str) -> ActionError {
    match error {
        ReviewStoreError::NotFound(id) => ActionError::new(
            404,
            "review_not_found",
            format!("no app review {id} in this tenant"),
        ),
        ReviewStoreError::Incomplete { id, status } => ActionError::new(
            409,
            "review_incomplete",
            format!("app review {id} is {status}, not complete"),
        ),
        ReviewStoreError::InvalidMediaType(media_type) => invalid_media_type(media_type),
        ReviewStoreError::Database(error) => store_error(error, action),
    }
}

/// Store one app screen capture as a tenant document and record the capture row.
#[crate::action(
    name = "app_review.capture",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = false,
    timeout_ms = 60000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn app_review_capture(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AppReviewCaptureIn,
) -> Result<HandlerOutput<AppCaptureOut>, ActionError> {
    let action = "app_review.capture";
    let app_identifier = input.app_identifier.trim();
    if app_identifier.is_empty() {
        return Err(invalid("app_identifier", "required", "must not be empty"));
    }
    let content_type = input.content_type.trim().to_ascii_lowercase();
    if !is_inspectable_media_type(&content_type) {
        return Err(invalid_media_type(content_type));
    }
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(input.content_base64.trim())
        .map_err(|_| invalid("content_base64", "invalid_value", "not base64"))?;
    let title = input
        .title
        .as_deref()
        .map(str::trim)
        .filter(|title| !title.is_empty())
        .unwrap_or(app_identifier);

    let call = ctx.call();
    let (document, _version) = create_from_bytes(
        &mut *tx,
        &call,
        NewBytesDocument {
            action,
            title,
            content_type: &content_type,
            kind: "document",
            project_id: None,
            card_id: None,
            parent_document_id: None,
            category: None,
            unit: None,
            meta: Some(serde_json::json!({"app_identifier": app_identifier})),
        },
        bytes,
    )
    .await?;
    let document_id = Uuid::parse_str(&document.id).map_err(|error| {
        tracing::error!(%error, "app_review.capture: the stored document id is not a UUID");
        ActionError::internal()
    })?;

    let capture = create_capture_tx(
        &mut *tx,
        ctx.tenant,
        app_identifier,
        document_id,
        &content_type,
        &ctx.actor_id.to_string(),
    )
    .await
    .map_err(|error| capture_error(error, action))?;
    Ok(HandlerOutput::created(AppCaptureOut::from(capture)))
}

/// Run the app critique over a capture's document and complete its review row.
#[crate::action(
    name = "app_review.start",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn app_review_start(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AppReviewStartIn,
) -> Result<HandlerOutput<AppReviewOut>, ActionError> {
    let action = "app_review.start";
    let capture = get_capture_tx(&mut *tx, ctx.tenant, input.capture_id)
        .await
        .map_err(|error| capture_error(error, action))?
        .ok_or_else(|| {
            ActionError::new(
                404,
                "capture_not_found",
                format!("no app capture {} in this tenant", input.capture_id),
            )
        })?;
    let review = create_review_tx(&mut *tx, ctx.tenant, capture.id, &ctx.actor_id.to_string())
        .await
        .map_err(|error| capture_error(error, action))?;

    // The exact `analyse.assess` rubric-`app` path: verified bytes decoded lossily and handed to
    // the pure library with empty HTTP evidence. No model, no second engine.
    let loaded = fetch_bytes(&mut *tx, ctx.tenant, capture.document_id, action).await?;
    let html = String::from_utf8_lossy(&loaded.bytes).into_owned();
    let document = Document::new(String::new(), html);
    let report = analyse(&PageEvidence::new(document, Default::default()));
    let scores = serde_json::to_value(&report.scorecard).map_err(|error| {
        tracing::error!(%error, "app_review.start: the scorecard does not serialise");
        ActionError::internal()
    })?;
    let findings = serde_json::to_value(&report.findings).map_err(|error| {
        tracing::error!(%error, "app_review.start: the findings do not serialise");
        ActionError::internal()
    })?;

    let completed = complete_review_tx(&mut *tx, ctx.tenant, review.id, scores, findings)
        .await
        .map_err(|error| review_error(error, action))?;
    Ok(HandlerOutput::ok(AppReviewOut::from(completed)))
}

/// The completed review's scorecard and findings.
#[crate::action(
    name = "app_review.report",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn app_review_report(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AppReviewReportIn,
) -> Result<HandlerOutput<AppReviewReportOut>, ActionError> {
    let action = "app_review.report";
    let review = get_review_tx(&mut *tx, ctx.tenant, input.review_id)
        .await
        .map_err(|error| review_error(error, action))?
        .ok_or_else(|| {
            ActionError::new(
                404,
                "review_not_found",
                format!("no app review {} in this tenant", input.review_id),
            )
        })?;
    if review.status != "complete" {
        return Err(ActionError::new(
            409,
            "review_incomplete",
            format!(
                "app review {} is {}, not complete",
                review.id, review.status
            ),
        ));
    }
    Ok(HandlerOutput::ok(AppReviewReportOut {
        capture_id: review.capture_id,
        scores: review.scores,
        findings: review.findings,
    }))
}
