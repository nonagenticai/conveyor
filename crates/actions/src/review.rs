#![forbid(unsafe_code)]
//! conveyor#1821 — the needs-review queue action family (W2V gap U3).
//!
//! Four actions over the `review_item` store (`crates/store/src/review.rs`):
//!
//! - `review.request` — a run enters the tenant's queue only by an explicit request. A repeated
//!   request on the same run returns the one open item (the store's partial unique index is the
//!   rule, not a handler check); an unknown run is a typed not-found.
//! - `review.inbox` — the tenant's open items, oldest first.
//! - `review.artifacts` — the cross-project review queue (conveyor#2122): one item per reviewable
//!   artefact the tenant holds — a document awaiting a publish decision, a `delivery-manifest`
//!   export, a run with an open review item, or an open run-stage annotation — each naming its
//!   project, kind, title, age and the id the opener needs. Optional `project_id`/`kind` filters.
//! - `review.dismiss` — moves an open item out of the queue, recording the actor, the instant and
//!   the reason. An unknown id is `404 not_found`; an item already dismissed is `412
//!   already_dismissed`.
//! - `review.remind` — one pass over the tenant's due items (open, not yet reminded, older than
//!   [`store::review::REMINDER_AFTER_HOURS`]); it emits one `review.reminder` outbox event per item
//!   and stamps `reminded_at`, so a second pass emits nothing.
//!
//! ⚠️ The reminder pass is tenant-scoped at the caller (RLS on `review_item`; no `BYPASSRLS`
//! role). A producer runs `review.remind` once per active tenant inside that tenant's scope.
//!
//! ⚠️ Scope vocabulary: this build's closed `Scope` enum has no `review:read`/`review:write`.
//! Until that vocabulary lands, the family reuses the run scopes — the queue is a view over runs
//! (`review.inbox` reads, the three writes write).

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use conveyor_store as store;
use conveyor_store::review::{REMINDER_AFTER_HOURS, ReviewItem, ReviewStoreError};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::control::{invalid, store_error};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;
use crate::views::EmptyIn;

/// `review.request`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReviewRequestIn {
    /// The run to queue for review.
    pub run_id: Uuid,
}

/// `review.dismiss`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReviewDismissIn {
    /// The open item to dismiss.
    pub item_id: Uuid,
    /// Why it is dismissed; recorded with the actor and the instant.
    pub reason: String,
}

/// One review item as the actions return it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ReviewItemView {
    /// Row id.
    pub id: String,
    /// The owning tenant.
    pub tenant_id: String,
    /// The run awaiting review.
    pub run_id: String,
    /// The principal who requested the review.
    pub requested_by: String,
    /// `open` or `dismissed`.
    pub state: String,
    /// Why it was dismissed, once it is.
    pub dismiss_reason: Option<String>,
    /// The principal who dismissed it, once dismissed.
    pub dismissed_by: Option<String>,
    /// When it was dismissed.
    pub dismissed_at: Option<DateTime<Utc>>,
    /// When the one reminder was emitted.
    pub reminded_at: Option<DateTime<Utc>>,
    /// When the run was queued; the age anchor the queue reports.
    pub created_at: DateTime<Utc>,
    /// When the row last changed.
    pub updated_at: DateTime<Utc>,
}

/// `review.inbox`'s output: the tenant's open items, oldest first.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ReviewInboxOut {
    /// The open queue.
    pub items: Vec<ReviewItemView>,
}

/// `review.remind`'s output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ReviewRemindOut {
    /// How many items this pass reminded (and stamped).
    pub reminded: i64,
}

/// `review.artifacts`'s input: the cross-project review queue, optionally narrowed.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReviewArtifactsIn {
    /// Only this project's artefacts, when set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<Uuid>,
    /// Only this class, when set: `document`, `delivery-manifest`, `run-review` or `annotation`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
}

/// One reviewable artefact as the queue returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ReviewArtifactView {
    /// `document | delivery-manifest | run-review | annotation`.
    pub kind: String,
    /// The owning project, when the artefact is project-scoped.
    pub project_id: Option<String>,
    /// The project's display name.
    pub project_name: Option<String>,
    /// The artefact's display title.
    pub title: String,
    /// When it entered its reviewable state.
    pub created_at: DateTime<Utc>,
    /// How long it has waited, in seconds (never negative).
    pub age_seconds: i64,
    /// The document to open, for the two document classes.
    pub document_id: Option<String>,
    /// The run to open, for the run classes.
    pub run_id: Option<String>,
    /// The `review_item` or `run_annotation` row a decision acts on.
    pub item_id: Option<String>,
    /// The annotated `run_step`, when the class is an annotation.
    pub stage_id: Option<String>,
    /// The annotation body, when the class is `annotation`; null otherwise.
    pub body: Option<String>,
    /// The principal who wrote the annotation, when the class is `annotation`; null otherwise.
    pub author_id: Option<String>,
    /// The annotation timecode in milliseconds, when the class is `annotation`; null otherwise.
    pub timecode_ms: Option<i64>,
}

/// `review.artifacts`'s output: the tenant's cross-project queue, oldest first.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ReviewArtifactsOut {
    /// One item per reviewable artefact.
    pub items: Vec<ReviewArtifactView>,
}

fn view(item: ReviewItem) -> ReviewItemView {
    ReviewItemView {
        id: item.id.to_string(),
        tenant_id: item.tenant_id.to_string(),
        run_id: item.run_id.to_string(),
        requested_by: item.requested_by,
        state: item.state,
        dismiss_reason: item.dismiss_reason,
        dismissed_by: item.dismissed_by,
        dismissed_at: item.dismissed_at,
        reminded_at: item.reminded_at,
        created_at: item.created_at,
        updated_at: item.updated_at,
    }
}

/// The single reminder rule, kept pure so it is unit-testable without a database.
///
/// An item is due when it is still open, has not been reminded, and has sat in the queue for at
/// least [`REMINDER_AFTER_HOURS`]. The store's query applies the same rule; the handler re-applies
/// it so the decision has one explicit definition.
fn reminder_due(
    state: &str,
    reminded_at: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
    now: DateTime<Utc>,
) -> bool {
    state == "open"
        && reminded_at.is_none()
        && now.signed_duration_since(created_at) > chrono::Duration::hours(REMINDER_AFTER_HOURS)
}

fn review_error(error: ReviewStoreError, action: &str) -> ActionError {
    match error {
        ReviewStoreError::NotFound(id) => ActionError::new(
            404,
            "not_found",
            format!("no review item {id} in this tenant"),
        ),
        ReviewStoreError::NotOpen { id, state } => ActionError::new(
            412,
            "already_dismissed",
            format!("review item {id} is {state}, not open"),
        ),
        ReviewStoreError::Database(error) => store_error(error, action),
    }
}

fn run_lookup(error: store::RunStoreError) -> ActionError {
    match error {
        store::RunStoreError::Database(error) => store_error(error, "review.request"),
        other => {
            tracing::error!(?other, "review.request: run lookup");
            ActionError::internal()
        }
    }
}

/// Queue a run for review.
#[crate::action(
    name = "review.request",
    version = 1,
    kind = "internal",
    scopes = ["runs:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn review_request(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ReviewRequestIn,
) -> Result<HandlerOutput<ReviewItemView>, ActionError> {
    let run = store::run::get_run_tx(&mut *tx, ctx.tenant, input.run_id)
        .await
        .map_err(run_lookup)?;
    if run.is_none() {
        return Err(ActionError::resource_not_found("run"));
    }
    let item = store::review::request_tx(
        &mut *tx,
        ctx.tenant,
        input.run_id,
        &ctx.actor_id.to_string(),
    )
    .await
    .map_err(|error| review_error(error, "review.request"))?;
    Ok(HandlerOutput::ok(view(item)))
}

/// The tenant's needs-review queue, oldest first.
#[crate::action(
    name = "review.inbox",
    version = 1,
    kind = "internal",
    scopes = ["runs:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn review_inbox(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    _input: EmptyIn,
) -> Result<HandlerOutput<ReviewInboxOut>, ActionError> {
    let items = store::review::list_open_tx(&mut *tx, ctx.tenant)
        .await
        .map_err(|error| review_error(error, "review.inbox"))?;
    Ok(HandlerOutput::ok(ReviewInboxOut {
        items: items.into_iter().map(view).collect(),
    }))
}

/// The cross-project review queue: one item per reviewable artefact the tenant holds.
#[crate::action(
    name = "review.artifacts",
    version = 1,
    kind = "internal",
    scopes = ["documents:read", "runs:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn review_artifacts(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ReviewArtifactsIn,
) -> Result<HandlerOutput<ReviewArtifactsOut>, ActionError> {
    const KINDS: [&str; 4] = ["document", "delivery-manifest", "run-review", "annotation"];
    let kind = input
        .kind
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    if let Some(kind) = kind
        && !KINDS.contains(&kind)
    {
        return Err(invalid(
            "kind",
            "unknown",
            "kind must be document, delivery-manifest, run-review or annotation",
        ));
    }
    let now = Utc::now();
    let rows = store::review::list_artifacts_tx(&mut *tx, ctx.tenant, input.project_id, kind)
        .await
        .map_err(|error| review_error(error, "review.artifacts"))?;
    let items = rows
        .into_iter()
        .map(|row| ReviewArtifactView {
            kind: row.kind,
            project_id: row.project_id.map(|id| id.to_string()),
            project_name: row.project_name,
            title: row.title,
            created_at: row.created_at,
            age_seconds: now
                .signed_duration_since(row.created_at)
                .num_seconds()
                .max(0),
            document_id: row.document_id.map(|id| id.to_string()),
            run_id: row.run_id.map(|id| id.to_string()),
            item_id: row.item_id.map(|id| id.to_string()),
            stage_id: row.stage_id.map(|id| id.to_string()),
            body: row.body,
            author_id: row.author_id.map(|id| id.to_string()),
            timecode_ms: row.timecode_ms,
        })
        .collect();
    Ok(HandlerOutput::ok(ReviewArtifactsOut { items }))
}

/// Dismiss an open item with a recorded reason.
#[crate::action(
    name = "review.dismiss",
    version = 1,
    kind = "internal",
    scopes = ["runs:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn review_dismiss(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ReviewDismissIn,
) -> Result<HandlerOutput<ReviewItemView>, ActionError> {
    let reason = input.reason.trim();
    if reason.is_empty() {
        return Err(invalid("reason", "required", "must not be empty"));
    }
    let item = store::review::dismiss_tx(
        &mut *tx,
        ctx.tenant,
        input.item_id,
        &ctx.actor_id.to_string(),
        reason,
    )
    .await
    .map_err(|error| review_error(error, "review.dismiss"))?;
    Ok(HandlerOutput::ok(view(item)))
}

/// Emit one reminder per due item and stamp it reminded.
#[crate::action(
    name = "review.remind",
    version = 1,
    kind = "internal",
    scopes = ["runs:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn review_remind(
    tx: &mut PgConnection,
    _ctx: HandlerCtx,
    _input: EmptyIn,
) -> Result<HandlerOutput<ReviewRemindOut>, ActionError> {
    let now = Utc::now();
    let due = store::review::due_reminders_tx(&mut *tx, now)
        .await
        .map_err(|error| review_error(error, "review.remind"))?;
    let mut reminded = 0i64;
    for item in due {
        if !reminder_due(&item.state, item.reminded_at, item.created_at, now) {
            continue;
        }
        let tenant = TenantId::from_uuid(item.tenant_id).map_err(|error| {
            tracing::error!(?error, "review.remind: item tenant");
            ActionError::internal()
        })?;
        store::outbox::append_occurrence(
            &mut *tx,
            tenant,
            &store::NewEvent {
                topic: format!("review:{}", item.id),
                event_type: "review.reminder".to_owned(),
                aggregate_type: "review".to_owned(),
                aggregate_id: item.id,
                payload: json!({"review_item_id": item.id, "run_id": item.run_id}),
                correlation_id: None,
                causation_id: None,
            },
        )
        .await
        .map_err(|error| {
            tracing::error!(?error, "review.remind: append the event");
            ActionError::internal()
        })?;
        store::review::mark_reminded_tx(&mut *tx, item.id, now)
            .await
            .map_err(|error| review_error(error, "review.remind"))?;
        reminded += 1;
    }
    Ok(HandlerOutput::ok(ReviewRemindOut { reminded }))
}
