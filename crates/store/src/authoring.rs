#![forbid(unsafe_code)]
//! Tenant asset authoring — the intake brief and the asset drafts it produces (SPEC_V2 §5.7,
//! §10.4; T17 #87, ported from #526, finding v1-w3b-3).
//!
//! The family is four writes and two reads around one lifecycle (`0064_authoring.sql`):
//!
//! ```text
//! intake_create ──► asset_draft (status='draft') ──► asset_review ──► asset_publish
//!       │                                              │ reviewed  ──► published
//!       └── intake_list (the queue)                    └ rejected
//! ```
//!
//! # The rules this module is the first lock for
//!
//! - **The chat surface does not decide.** `asset_review_tx` refuses everything except an
//!   `authoring.review` approval that names this asset in `meta.target` and whose latest HUMAN
//!   decision is `approve` (→ `reviewed`) or `reject` (→ `rejected`). A pending, absent or
//!   machine-only approval is [`AuthoringError::ReviewApprovalMissing`]. The SQL mirrors
//!   [`crate::spine::resume_tranche_tx`]'s gate check.
//! - **No draft widens authority.** A payload carrying `approval_policy`, `effect_ceiling`,
//!   `grants` or `self_approval` is refused (§5.7: a chat message or document can never grant a
//!   tool, widen an effect ceiling or change an approval policy); the migration repeats the rule
//!   as a CHECK so a hand-written INSERT obeys it too.
//! - **Dependencies are published first.** Every id in `depends_on` must be an asset of the same
//!   tenant with `status='published'`; `asset_publish_tx` re-checks, because §5.7's order is a
//!   property of the catalogue, not of one insert.
//! - **Publication is a release.** Only a `reviewed` row publishes; a published row is
//!   [`AuthoringError::AlreadyPublished`], and `uq_authoring_asset_published` refuses a second
//!   published row for the same `(tenant, kind, key)` even when two different drafts race.
//!
//! The actions (`authoring.intake|draft|review|publish`) live in `conveyor-actions`; this module
//! is the only SQL they may reach.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, PgConnection};
use uuid::Uuid;

pub mod classify;
pub mod questions;
pub mod sources;

/// The asset kinds §5.7 produces. The migration's CHECK repeats the set; this constant is what
/// a caller is refused against before a statement runs, so the refusal is typed.
pub const ASSET_KINDS: [&str; 9] = [
    "industry",
    "department",
    "job",
    "capability",
    "procedure",
    "knowledge_pack",
    "project_template",
    "policy",
    "tool_request",
];

/// The gate every asset review must cite.
pub const REVIEW_GATE: &str = "authoring.review";

/// The top-level payload keys no authored asset may carry (§5.7).
pub const FORBIDDEN_PAYLOAD_KEYS: [&str; 4] = [
    "approval_policy",
    "effect_ceiling",
    "grants",
    "self_approval",
];

/// The actions whose result is a video. Only M5V makes videos (SPEC_V2 D84; owner decision
/// `M5V-VIDEO`, 2026-12-30), through its own `studio.*` project, so no authored procedure may
/// carry one as a step. Renders of documents, decks, charts and stills are not video.
pub const VIDEO_ACTIONS: [&str; 9] = [
    "decks.animate",
    "media.compile_video",
    "media.generate_video",
    "media.mux_video",
    "media.produce_video",
    "media.record_browser",
    "media.render_segment",
    "media.render_timeline",
    "produce.render",
];

/// The step kinds an authored procedure may not declare, whatever action the step names.
const VIDEO_STEP_KINDS: [&str; 2] = ["video", "render"];

/// The columns every asset read returns.
const ASSET_COLUMNS: &str = "id, intake_id, kind, key, payload, depends_on, status, \
    review_approval_id, published_at, published_meeting_type_id, published_target_id, \
    published_target_table, version, created_by, created_at, updated_at";

/// The columns every intake read returns.
const INTAKE_COLUMNS: &str =
    "id, brief, sources, status, version, created_by, created_at, updated_at";

/// One intake, as stored.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct IntakeRecord {
    /// The row id.
    pub id: Uuid,
    /// The tenant's brief, already trimmed.
    pub brief: String,
    /// The supplied documents/references, as an array.
    pub sources: Value,
    /// `open` or `closed`.
    pub status: String,
    /// The change counter.
    pub version: i64,
    /// Who supplied the brief.
    pub created_by: Uuid,
    /// Insert time.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

/// One authored asset, as stored.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct AssetRecord {
    /// The row id.
    pub id: Uuid,
    /// The intake this asset was drafted from.
    pub intake_id: Option<Uuid>,
    /// One of [`ASSET_KINDS`].
    pub kind: String,
    /// The tenant's own identifier for the asset.
    pub key: String,
    /// The asset's content document.
    pub payload: Value,
    /// The asset ids this asset cites, in the tenant's dependency order.
    #[sqlx(json)]
    pub depends_on: Vec<Uuid>,
    /// `draft`, `reviewed`, `rejected` or `published`.
    pub status: String,
    /// The approval row that decided the review.
    pub review_approval_id: Option<Uuid>,
    /// When the row was published; NULL until then.
    pub published_at: Option<DateTime<Utc>>,
    /// The `meeting_type` version this policy asset published; NULL for every other kind.
    pub published_meeting_type_id: Option<Uuid>,
    /// The row id of the owning aggregate materialised at publication (NULL for the keyed
    /// `approval_policy` owner, which has no uuid id, and for every unpublished row).
    pub published_target_id: Option<Uuid>,
    /// The owning table materialised at publication; NULL until published.
    pub published_target_table: Option<String>,
    /// The change counter (a review and a publish each bump it).
    pub version: i64,
    /// Who drafted it.
    pub created_by: Uuid,
    /// Insert time.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

/// Why an authoring request breaks a §5.7 rule.
#[derive(Clone, Debug, thiserror::Error)]
pub enum AuthoringError {
    /// The brief was empty once trimmed.
    #[error("the intake brief is empty")]
    MissingBrief,
    /// The asset key was empty once trimmed.
    #[error("the asset key is empty")]
    MissingKey,
    /// The intake exists but is not `open`, so no draft may cite it.
    #[error("the intake is closed")]
    IntakeClosed,
    /// The payload is not a JSON object.
    #[error("the asset payload must be a JSON object")]
    PayloadNotObject,
    /// A payload key that would widen authority (§5.7).
    #[error("the payload may not carry {key:?}: a chat or document can never change authority")]
    PayloadForbidden {
        /// The offending top-level key.
        key: &'static str,
    },
    /// A procedure step that makes or renders a video (SPEC_V2 D84).
    #[error("the procedure may not carry the step {step:?}: only the M5V studio makes videos")]
    VideoStep {
        /// The refused action or step kind.
        step: String,
    },
    /// A kind outside §5.7's asset matrix.
    #[error("{kind:?} is not an authoring asset kind")]
    KindForbidden {
        /// The refused kind.
        kind: String,
    },
    /// A dependency that is not a published asset of this tenant.
    #[error("the asset depends on {asset}, which is not a published asset in this tenant")]
    DependencyUnpublished {
        /// The offending dependency.
        asset: Uuid,
    },
    /// Publishing needs a `reviewed` row.
    #[error("the asset is {status}, not reviewed")]
    NotReviewed {
        /// The row's current status.
        status: String,
    },
    /// Reviewing needs a `draft` row.
    #[error("the asset is {status}, not a draft")]
    NotDraft {
        /// The row's current status.
        status: String,
    },
    /// The cited approval is not a human `authoring.review` decision for this asset.
    #[error(
        "approval {approval_id} is not an approved human authoring.review decision for this asset"
    )]
    ReviewApprovalMissing {
        /// The approval the caller cited.
        approval_id: Uuid,
    },
    /// A row of this kind and key is already published.
    #[error("an asset of this kind and key is already published")]
    AlreadyPublished,
    /// A policy payload the meeting-type writer refused.
    #[error("{detail}")]
    PolicyInvalid {
        /// The refusal, verbatim.
        detail: String,
    },
    /// A kind whose owning aggregate or publish action does not exist yet (T17 P2, Q2).
    #[error("{kind:?} has no owning publish action in this build: {action} is missing")]
    OwnerMissing {
        /// The refused asset kind.
        kind: String,
        /// The owning action that does not exist.
        action: &'static str,
    },
    /// A payload that cannot be materialised into its owning aggregate.
    #[error("{kind} asset payload: {detail}")]
    PayloadInvalid {
        /// The asset kind.
        kind: String,
        /// What is wrong with the payload.
        detail: String,
    },
    /// The owning aggregate refused the materialisation (a duplicate key, a bad parent, …).
    #[error("the owning aggregate {owner} refused the asset: {detail}")]
    OwnerRefused {
        /// The owning action/aggregate that refused.
        owner: &'static str,
        /// The refusal text.
        detail: String,
    },
    /// A policy asset that would widen a tool grant (SPEC_V2 §5.7, D55).
    #[error(
        "no asset may change the approval policy for {action:?}: a chat message or document can \
         never widen a tool grant"
    )]
    ToolGrantWidening {
        /// The action the payload named.
        action: String,
    },
    /// The brief names no tenant asset kind the pipeline can draft.
    #[error("the brief names no tenant asset to draft")]
    NoAssetsInBrief,
    /// A blocking authoring question on the asset's intake is still `asked`.
    #[error(
        "blocking authoring question(s) still open: {}",
        .question_ids.iter().map(Uuid::to_string).collect::<Vec<_>>().join(", ")
    )]
    QuestionOpen {
        /// The open blocking question ids, in creation order.
        question_ids: Vec<Uuid>,
    },
    /// The intake already holds the maximum number of open questions.
    #[error("the intake already has {max} open authoring questions")]
    TooManyQuestions {
        /// The bound.
        max: i64,
    },
    /// The question is not in the state the requested transition needs.
    #[error("the authoring question is {state}, not open")]
    QuestionNotOpen {
        /// The current state.
        state: String,
    },
    /// An answer or waiver decision recorded no text where one was required.
    #[error("an authoring question answer must not be empty")]
    AnswerMissing,
    /// The approval does not name an authoring question in this tenant.
    #[error("the approval does not name an authoring question")]
    ApprovalNotQuestion,
    /// The suggestion's field path cannot be drafted as an authoring asset.
    #[error("{field_path:?} is not a draftable authoring suggestion field")]
    SuggestionUndraftable {
        /// The refused field path.
        field_path: String,
    },
}

/// Why an authoring read or write failed.
#[derive(Debug, thiserror::Error)]
pub enum AuthoringStoreError {
    /// No such row in this tenant.
    #[error("the {0} does not exist in this tenant")]
    NotFound(&'static str),
    /// The request breaks a §5.7 rule.
    #[error(transparent)]
    Illegal(#[from] AuthoringError),
    /// An approval row could not be opened or read.
    #[error(transparent)]
    Approval(#[from] crate::approval::ApprovalStoreError),
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

/// A unique-index violation is how a concurrent publisher loses the one-published-row race;
/// Postgres reports the constraint name, so the refusal can stay typed.
fn is_unique_violation(error: &sqlx::Error, constraint: &str) -> bool {
    error
        .as_database_error()
        .and_then(|database| database.constraint())
        .is_some_and(|name| name == constraint)
}

/// The first video or render step a payload carries: an object at any depth whose `action` or
/// `action_text` makes a video, or an entry of a `steps` array declared as a video step.
fn video_step(value: &Value) -> Option<String> {
    let spelled = |entry: &Value, key: &str| {
        entry
            .get(key)
            .and_then(Value::as_str)
            .map(|text| text.trim().to_ascii_lowercase())
    };
    match value {
        Value::Object(fields) => {
            for key in ["action", "action_text"] {
                if let Some(action) = spelled(value, key)
                    && (VIDEO_ACTIONS.contains(&action.as_str()) || action.starts_with("studio."))
                {
                    return Some(action);
                }
            }
            if let Some(Value::Array(steps)) = fields.get("steps") {
                for step in steps {
                    if let Some(kind) = spelled(step, "kind")
                        && VIDEO_STEP_KINDS.contains(&kind.as_str())
                    {
                        return Some(kind);
                    }
                }
            }
            fields.values().find_map(video_step)
        }
        Value::Array(items) => items.iter().find_map(video_step),
        _ => None,
    }
}

/// Refuse an authored procedure that makes or renders a video.
fn refuse_video_step(kind: &str, payload: &Value) -> Result<(), AuthoringError> {
    match video_step(payload) {
        Some(step) if kind == "procedure" => Err(AuthoringError::VideoStep { step }),
        _ => Ok(()),
    }
}

/// Apply §5.7's dependency rule: every cited id is a published asset of `tenant`.
///
/// A row being drafted cannot appear here (its id is assigned by the INSERT), so "a different
/// row" is structural for [`asset_draft_tx`]; on the publish re-check the asset's own id can
/// only match if a caller wrote a self-edge into `depends_on`, and the referenced row is then
/// itself (not yet published), which this refuses.
async fn ensure_dependencies_published(
    conn: &mut PgConnection,
    tenant: TenantId,
    depends_on: &[Uuid],
) -> Result<(), AuthoringStoreError> {
    for asset in depends_on {
        let status: Option<String> = sqlx::query_scalar(
            "SELECT status FROM authoring_asset WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(asset)
        .fetch_optional(&mut *conn)
        .await?;
        if status.as_deref() != Some("published") {
            return Err(AuthoringError::DependencyUnpublished { asset: *asset }.into());
        }
    }
    Ok(())
}

/// Record one intake: the tenant's brief and its documents.
///
/// The brief is trimmed and stored; an empty brief is [`AuthoringError::MissingBrief`]. The
/// `sources` document is the caller's array of document references (a URL, a `document.id`, an
/// uploaded object) and is stored verbatim.
pub async fn intake_create_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    actor: Uuid,
    brief: &str,
    sources: &Value,
) -> Result<IntakeRecord, AuthoringStoreError> {
    let brief = brief.trim();
    if brief.is_empty() {
        return Err(AuthoringError::MissingBrief.into());
    }
    let sql = format!(
        "INSERT INTO authoring_intake (tenant_id, brief, sources, created_by)
         VALUES ($1, $2, $3, $4)
         RETURNING {INTAKE_COLUMNS}"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(brief)
        .bind(sources)
        .bind(actor)
        .fetch_one(&mut *conn)
        .await?)
}

/// One intake by id, or `None` when it is not this tenant's.
pub async fn intake_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<IntakeRecord>, AuthoringStoreError> {
    let sql =
        format!("SELECT {INTAKE_COLUMNS} FROM authoring_intake WHERE tenant_id = $1 AND id = $2");
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?)
}

/// List the tenant's intakes, newest `created_at` first.
///
/// `status` is an optional exact-match filter (`open`/`closed`); a value outside the set simply
/// matches nothing — this is a read, not a write rule.
pub async fn intake_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    status: Option<&str>,
) -> Result<Vec<IntakeRecord>, AuthoringStoreError> {
    let sql = format!(
        "SELECT {INTAKE_COLUMNS} FROM authoring_intake
          WHERE tenant_id = $1
            AND ($2::text IS NULL OR status = $2)
          ORDER BY created_at DESC, id DESC"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(status)
        .fetch_all(&mut *conn)
        .await?)
}

/// Draft one asset from an intake.
///
/// The intake must exist in `tenant` and be `open`; the kind must be in [`ASSET_KINDS`]; the key
/// and brief are trimmed; the payload must be an object and must not carry one of
/// [`FORBIDDEN_PAYLOAD_KEYS`]. Every id in `depends_on` must already be a published asset of the
/// same tenant, which is §5.7's dependency order enforced at the draft, not at publish.
#[allow(clippy::too_many_arguments)] // one argument per column of the row it validates and writes
pub async fn asset_draft_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    actor: Uuid,
    intake_id: Uuid,
    kind: &str,
    key: &str,
    payload: &Value,
    depends_on: &[Uuid],
) -> Result<AssetRecord, AuthoringStoreError> {
    if !ASSET_KINDS.contains(&kind) {
        return Err(AuthoringError::KindForbidden {
            kind: kind.to_owned(),
        }
        .into());
    }
    let key = key.trim();
    if key.is_empty() {
        return Err(AuthoringError::MissingKey.into());
    }
    let Some(payload_object) = payload.as_object() else {
        return Err(AuthoringError::PayloadNotObject.into());
    };
    for forbidden in FORBIDDEN_PAYLOAD_KEYS {
        if payload_object.contains_key(forbidden) {
            return Err(AuthoringError::PayloadForbidden { key: forbidden }.into());
        }
    }
    refuse_video_step(kind, payload)?;
    let intake_status: Option<String> =
        sqlx::query_scalar("SELECT status FROM authoring_intake WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(intake_id)
            .fetch_optional(&mut *conn)
            .await?;
    let Some(intake_status) = intake_status else {
        return Err(AuthoringStoreError::NotFound("authoring intake"));
    };
    if intake_status != "open" {
        return Err(AuthoringError::IntakeClosed.into());
    }
    ensure_dependencies_published(&mut *conn, tenant, depends_on).await?;
    let sql = format!(
        "INSERT INTO authoring_asset
             (tenant_id, intake_id, kind, key, payload, depends_on, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         RETURNING {ASSET_COLUMNS}"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(intake_id)
        .bind(kind)
        .bind(key)
        .bind(payload)
        .bind(serde_json::json!(depends_on))
        .bind(actor)
        .fetch_one(&mut *conn)
        .await?)
}

/// Open one tool request: the `authoring_asset` of kind `tool_request` naming the operation, the
/// step and the procedure (§11.6.3).
///
/// Unlike [`asset_draft_tx`] this carries no intake. The request is raised by the engine while a
/// procedure is ingested, not by a caller drafting from an intake, so `intake_id` stays NULL and
/// the payload is the whole record. Re-opening the same request returns the open row instead of
/// drafting a second one, which is what makes a repeated validation idempotent.
pub async fn tool_request_open_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    actor: Uuid,
    key: &str,
    payload: &Value,
) -> Result<AssetRecord, AuthoringStoreError> {
    let key = key.trim();
    if key.is_empty() {
        return Err(AuthoringError::MissingKey.into());
    }
    let Some(payload_object) = payload.as_object() else {
        return Err(AuthoringError::PayloadNotObject.into());
    };
    for forbidden in FORBIDDEN_PAYLOAD_KEYS {
        if payload_object.contains_key(forbidden) {
            return Err(AuthoringError::PayloadForbidden { key: forbidden }.into());
        }
    }
    let open_sql = format!(
        "SELECT {ASSET_COLUMNS} FROM authoring_asset
          WHERE tenant_id = $1 AND kind = 'tool_request' AND key = $2
            AND status IN ('draft', 'reviewed')
          ORDER BY created_at DESC
          LIMIT 1"
    );
    let existing: Option<AssetRecord> = sqlx::query_as(AssertSqlSafe(open_sql))
        .bind(tenant.as_uuid())
        .bind(key)
        .fetch_optional(&mut *conn)
        .await?;
    if let Some(asset) = existing {
        return Ok(asset);
    }
    let insert_sql = format!(
        "INSERT INTO authoring_asset
             (tenant_id, kind, key, payload, depends_on, created_by)
         VALUES ($1, 'tool_request', $2, $3, '[]'::jsonb, $4)
         RETURNING {ASSET_COLUMNS}"
    );
    Ok(sqlx::query_as(AssertSqlSafe(insert_sql))
        .bind(tenant.as_uuid())
        .bind(key)
        .bind(payload)
        .bind(actor)
        .fetch_one(&mut *conn)
        .await?)
}

/// Record the review decision an approval carries for `asset_id`.
///
/// The asset must be a `draft`. The cited approval must exist in the tenant, carry the
/// [`REVIEW_GATE`] gate and name this asset in `meta.target`; then its latest HUMAN decision is
/// what decides: `approve` with an `approved` gate → `reviewed`; a latest human `reject` →
/// `rejected`. A pending, absent or machine-only decision is
/// [`AuthoringError::ReviewApprovalMissing`] — the gate the checks mirror is
/// [`crate::spine::resume_tranche_tx`]'s.
///
/// `review_approval_id` records the gate for either outcome, so a rejected asset still names the
/// decision that rejected it.
pub async fn asset_review_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    asset_id: Uuid,
    approval_id: Uuid,
) -> Result<AssetRecord, AuthoringStoreError> {
    let sql = format!(
        "SELECT {ASSET_COLUMNS} FROM authoring_asset
          WHERE tenant_id = $1 AND id = $2 FOR UPDATE"
    );
    let current: AssetRecord = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(asset_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(AuthoringStoreError::NotFound("authoring asset"))?;
    if current.status == "published" {
        return Err(AuthoringError::AlreadyPublished.into());
    }
    if current.status != "draft" {
        return Err(AuthoringError::NotDraft {
            status: current.status,
        }
        .into());
    }
    // P2 (#3353): a blocking doubt on the asset's intake still `asked` refuses the review
    // BEFORE the approval is consumed or the asset moves — the asset stays draft and the
    // approved review approval is left untouched for the retry after the question is answered
    // or waived.
    if let Some(intake_id) = current.intake_id {
        let open = questions::open_blocking_question_ids_tx(&mut *conn, tenant, intake_id).await?;
        if !open.is_empty() {
            return Err(AuthoringError::QuestionOpen { question_ids: open }.into());
        }
    }
    let approval_status: Option<String> = sqlx::query_scalar(
        "SELECT status FROM approval
          WHERE tenant_id = $1 AND id = $2 AND gate = $3 AND meta->>'target' = $4",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .bind(REVIEW_GATE)
    .bind(asset_id.to_string())
    .fetch_optional(&mut *conn)
    .await?;
    if approval_status.is_none() {
        return Err(AuthoringError::ReviewApprovalMissing { approval_id }.into());
    }
    // The LAST human decision is the answer: a later machine note must not overrule a person,
    // and an approval that only machines have decided is no review at all.
    let latest_human: Option<String> = sqlx::query_scalar(
        "SELECT decision FROM approval_decision
          WHERE tenant_id = $1 AND approval_id = $2 AND decided_by_kind = 'human'
          ORDER BY created_at DESC, id DESC
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .fetch_optional(&mut *conn)
    .await?;
    let next = match (approval_status.as_deref(), latest_human.as_deref()) {
        (Some("approved"), Some("approve")) => "reviewed",
        (_, Some("reject")) => "rejected",
        _ => {
            return Err(AuthoringError::ReviewApprovalMissing { approval_id }.into());
        }
    };
    let sql = format!(
        "UPDATE authoring_asset
            SET status = $3, review_approval_id = $4, version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND status = 'draft'
          RETURNING {ASSET_COLUMNS}"
    );
    let row: Option<AssetRecord> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(asset_id)
        .bind(next)
        .bind(approval_id)
        .fetch_optional(&mut *conn)
        .await?;
    // The row was locked above, so this is unreachable while the lock is held; a changed row
    // is still refused rather than reported as a successful review.
    row.ok_or_else(|| {
        AuthoringStoreError::Illegal(AuthoringError::NotDraft {
            status: "changed".to_owned(),
        })
    })
}

/// One owning aggregate row materialised for a published authoring asset.
struct OwnerTarget {
    /// The owning table the asset released.
    table: &'static str,
    /// The owning row's id, when the owner is keyed by a uuid (`approval_policy` is keyed by
    /// its action and leaves this NULL).
    id: Option<Uuid>,
    /// The `meeting_type` version a policy asset wrote, when any.
    meeting_type_id: Option<Uuid>,
}

fn invalid_payload(kind: &str, detail: impl Into<String>) -> AuthoringStoreError {
    AuthoringError::PayloadInvalid {
        kind: kind.to_owned(),
        detail: detail.into(),
    }
    .into()
}

/// The first non-blank string under one of `keys`, else the non-blank `fallback`.
fn payload_text(
    payload: &Value,
    keys: &[&str],
    fallback: &str,
    kind: &str,
) -> Result<String, AuthoringStoreError> {
    for key in keys {
        if let Some(text) = payload.get(*key).and_then(Value::as_str) {
            let trimmed = text.trim();
            if !trimmed.is_empty() {
                return Ok(trimmed.to_owned());
            }
        }
    }
    let fallback = fallback.trim();
    if fallback.is_empty() {
        return Err(invalid_payload(
            kind,
            format!("payload {} must not be blank", keys.join("/")),
        ));
    }
    Ok(fallback.to_owned())
}

fn payload_optional_text(payload: &Value, keys: &[&str]) -> Option<String> {
    keys.iter().find_map(|key| {
        payload
            .get(*key)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(str::to_owned)
    })
}

fn payload_uuid_option(
    payload: &Value,
    key: &str,
    kind: &str,
) -> Result<Option<Uuid>, AuthoringStoreError> {
    let Some(raw) = payload.get(key) else {
        return Ok(None);
    };
    if raw.is_null() {
        return Ok(None);
    }
    let Some(text) = raw.as_str() else {
        return Err(invalid_payload(
            kind,
            format!("{key} must be a uuid string"),
        ));
    };
    Uuid::parse_str(text.trim())
        .map(Some)
        .map_err(|_| invalid_payload(kind, format!("{key} is not a uuid: {text:?}")))
}

fn payload_object(payload: &Value, key: &str) -> Value {
    payload
        .get(key)
        .filter(|value| value.is_object())
        .cloned()
        .unwrap_or_else(|| json!({}))
}

fn payload_string_list(payload: &Value, key: &str) -> Option<Vec<String>> {
    payload.get(key).and_then(Value::as_array).map(|items| {
        items
            .iter()
            .filter_map(Value::as_str)
            .map(|item| item.trim().to_owned())
            .filter(|item| !item.is_empty())
            .collect()
    })
}

/// The owning row a published asset of `kind` and `key` released, when one exists.
async fn published_target_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    kind: &str,
    key: &str,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT published_target_id FROM authoring_asset
          WHERE tenant_id = $1 AND kind = $2 AND key = $3 AND status = 'published'
          ORDER BY published_at DESC NULLS LAST, id DESC
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(kind)
    .bind(key)
    .fetch_optional(&mut *conn)
    .await
}

/// An industry row id by key (an industry authored outside the pipeline still resolves).
async fn industry_by_key_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    key: &str,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar("SELECT id FROM industry WHERE tenant_id = $1 AND key = $2")
        .bind(tenant.as_uuid())
        .bind(key)
        .fetch_optional(&mut *conn)
        .await
}

/// The first published dependency of `kind` in `depends_on`, with its owning row id.
async fn dependency_target_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    depends_on: &[Uuid],
    kind: &str,
) -> Result<Option<Uuid>, sqlx::Error> {
    for asset in depends_on {
        let found: Option<Uuid> = sqlx::query_scalar(
            "SELECT published_target_id FROM authoring_asset
              WHERE tenant_id = $1 AND id = $2 AND kind = $3 AND status = 'published'
                AND published_target_id IS NOT NULL",
        )
        .bind(tenant.as_uuid())
        .bind(asset)
        .bind(kind)
        .fetch_optional(&mut *conn)
        .await?;
        if found.is_some() {
            return Ok(found);
        }
    }
    Ok(None)
}

async fn materialise_industry_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    asset: &AssetRecord,
) -> Result<OwnerTarget, AuthoringStoreError> {
    let name = payload_text(&asset.payload, &["name", "title"], &asset.key, "industry")?;
    let row = crate::organisation::industry_create_tx(
        conn,
        tenant,
        &crate::organisation::NewIndustry {
            key: asset.key.trim().to_owned(),
            name,
            meta: payload_object(&asset.payload, "meta"),
        },
    )
    .await
    .map_err(|error| match error {
        crate::organisation::OrganisationStoreError::Database(error) => {
            AuthoringStoreError::Database(error)
        }
        other => AuthoringError::OwnerRefused {
            owner: "industries.create",
            detail: other.to_string(),
        }
        .into(),
    })?;
    Ok(OwnerTarget {
        table: "industry",
        id: Some(row.id),
        meeting_type_id: None,
    })
}

async fn materialise_department_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    asset: &AssetRecord,
) -> Result<OwnerTarget, AuthoringStoreError> {
    let name = payload_text(&asset.payload, &["name", "title"], &asset.key, "department")?;
    let parent_id = payload_uuid_option(&asset.payload, "parent_id", "department")?;
    let mut industry_id = payload_uuid_option(&asset.payload, "industry_id", "department")?;
    if industry_id.is_none()
        && let Some(key) = payload_optional_text(&asset.payload, &["industry_key"])
    {
        industry_id = match published_target_tx(conn, tenant, "industry", &key).await? {
            Some(id) => Some(id),
            None => industry_by_key_tx(conn, tenant, &key).await?,
        };
    }
    let ordinal = match asset.payload.get("ordinal") {
        None | Some(Value::Null) => None,
        Some(value) => {
            let Some(number) = value.as_i64() else {
                return Err(invalid_payload("department", "ordinal must be an integer"));
            };
            let ordinal = i32::try_from(number)
                .map_err(|_| invalid_payload("department", "ordinal is out of range"))?;
            Some(ordinal)
        }
    };
    let is_primary = asset
        .payload
        .get("is_primary")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let row = crate::actions::department_create(
        conn,
        tenant,
        &crate::actions::NewDepartment {
            name: &name,
            parent_id,
            industry_id,
            ordinal,
            is_primary,
        },
    )
    .await
    .map_err(|error| match error {
        crate::actions::ActionParentError::Database(error) => AuthoringStoreError::Database(error),
        crate::actions::ActionParentError::NotFound(what) => invalid_payload(
            "department",
            format!("the referenced {what} does not exist in this tenant"),
        ),
        other => AuthoringError::OwnerRefused {
            owner: "departments.create",
            detail: other.to_string(),
        }
        .into(),
    })?;
    Ok(OwnerTarget {
        table: "department",
        id: Some(row.id),
        meeting_type_id: None,
    })
}

async fn materialise_capability_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    asset: &AssetRecord,
) -> Result<OwnerTarget, AuthoringStoreError> {
    let code = payload_text(&asset.payload, &["code"], &asset.key, "capability")?;
    let label = payload_text(
        &asset.payload,
        &["label", "name", "title"],
        &code,
        "capability",
    )?;
    let record = crate::capability::create_capability_tx(
        conn,
        tenant,
        &crate::capability::NewCapability {
            portfolio_id: payload_uuid_option(&asset.payload, "portfolio_id", "capability")?,
            parent_id: payload_uuid_option(&asset.payload, "parent_id", "capability")?,
            domain_id: payload_uuid_option(&asset.payload, "domain_id", "capability")?,
            code,
            label,
            description: asset
                .payload
                .get("description")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned(),
            status: "draft".to_owned(),
            meta: payload_object(&asset.payload, "meta"),
            action_patterns: payload_string_list(&asset.payload, "action_patterns")
                .unwrap_or_default(),
        },
    )
    .await
    .map_err(|error| match error {
        crate::capability::CapabilityStoreError::Database(error) => {
            AuthoringStoreError::Database(error)
        }
        other => AuthoringError::OwnerRefused {
            owner: "capabilities.create",
            detail: other.to_string(),
        }
        .into(),
    })?;
    let published =
        crate::capability::publish_capability_tx(conn, tenant, record.id, record.version)
            .await
            .map_err(|error| match error {
                crate::capability::CapabilityStoreError::Database(error) => {
                    AuthoringStoreError::Database(error)
                }
                other => AuthoringError::OwnerRefused {
                    owner: "capabilities.publish",
                    detail: other.to_string(),
                }
                .into(),
            })?;
    Ok(OwnerTarget {
        table: "capability",
        id: Some(published.id),
        meeting_type_id: None,
    })
}

async fn materialise_procedure_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    asset: &AssetRecord,
) -> Result<OwnerTarget, AuthoringStoreError> {
    let title = payload_text(&asset.payload, &["title", "name"], &asset.key, "procedure")?;
    let acceptance_criteria = asset
        .payload
        .get("acceptance_criteria")
        .cloned()
        .unwrap_or_else(|| json!([]));
    let inspection = asset
        .payload
        .get("inspection")
        .cloned()
        .unwrap_or_else(|| json!({}));
    let outputs = asset
        .payload
        .get("outputs")
        .cloned()
        .unwrap_or_else(|| json!([]));
    // The same judge contract `procedures.publish` validates before the version is frozen.
    conveyor_domain::procedure::validate_publish(&acceptance_criteria, &inspection, &outputs)
        .map_err(|errors| {
            let detail = errors
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("; ");
            invalid_payload("procedure", detail)
        })?;
    let draft = crate::procedure::create_draft_tx(
        conn,
        tenant,
        &crate::procedure::NewSop {
            key: asset.key.trim().to_owned(),
            title,
            description: asset
                .payload
                .get("description")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned(),
            definition_of_ready: payload_object(&asset.payload, "definition_of_ready"),
            definition_of_done: payload_object(&asset.payload, "definition_of_done"),
            acceptance_criteria,
            inspection,
            outputs,
            source_asset_id: None,
            knowledge_pack_ref: asset
                .payload
                .get("knowledge_pack_ref")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned(),
            action_text: asset
                .payload
                .get("action_text")
                .and_then(Value::as_str)
                .map(str::to_owned),
        },
    )
    .await
    .map_err(|error| match error {
        crate::procedure::SopStoreError::Database(error) => AuthoringStoreError::Database(error),
        other => AuthoringError::OwnerRefused {
            owner: "procedures.publish",
            detail: other.to_string(),
        }
        .into(),
    })?;
    let published = crate::procedure::publish_tx(conn, tenant, draft.id)
        .await
        .map_err(|error| match error {
            crate::procedure::SopStoreError::Database(error) => {
                AuthoringStoreError::Database(error)
            }
            other => AuthoringError::OwnerRefused {
                owner: "procedures.publish",
                detail: other.to_string(),
            }
            .into(),
        })?;
    if let Some(approval_id) = asset.review_approval_id {
        crate::procedure::set_procedure_approval_tx(conn, tenant, published.id, approval_id)
            .await
            .map_err(|error| match error {
                crate::procedure::SopStoreError::Database(error) => {
                    AuthoringStoreError::Database(error)
                }
                other => AuthoringError::OwnerRefused {
                    owner: "procedures.publish",
                    detail: other.to_string(),
                }
                .into(),
            })?;
    }
    Ok(OwnerTarget {
        table: "procedure",
        id: Some(published.id),
        meeting_type_id: None,
    })
}

async fn materialise_job_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    asset: &AssetRecord,
) -> Result<OwnerTarget, AuthoringStoreError> {
    let title = payload_text(&asset.payload, &["title", "name"], &asset.key, "job")?;
    let family = asset
        .payload
        .get("family")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let mut industry_id = payload_uuid_option(&asset.payload, "industry_id", "job")?;
    if industry_id.is_none()
        && let Some(key) = payload_optional_text(&asset.payload, &["industry_key"])
    {
        industry_id = match published_target_tx(conn, tenant, "industry", &key).await? {
            Some(id) => Some(id),
            None => industry_by_key_tx(conn, tenant, &key).await?,
        };
    }
    if industry_id.is_none() {
        industry_id = dependency_target_tx(conn, tenant, &asset.depends_on, "industry").await?;
    }
    let Some(industry_id) = industry_id else {
        return Err(invalid_payload(
            "job",
            "a job asset must name its industry (industry_id, industry_key or a published \
             industry dependency)",
        ));
    };

    let mut departments: Vec<crate::organisation::PlacementIn> = Vec::new();
    if let Some(items) = asset.payload.get("departments").and_then(Value::as_array) {
        for (index, item) in items.iter().enumerate() {
            let Some(raw) = item
                .get("department_id")
                .and_then(Value::as_str)
                .map(str::trim)
            else {
                return Err(invalid_payload(
                    "job",
                    "each departments entry needs a department_id",
                ));
            };
            let department_id = Uuid::parse_str(raw).map_err(|_| {
                invalid_payload("job", format!("department_id is not a uuid: {raw:?}"))
            })?;
            let ordinal = item
                .get("ordinal")
                .and_then(Value::as_i64)
                .and_then(|value| i32::try_from(value).ok())
                .unwrap_or(i32::try_from(index + 1).unwrap_or(i32::MAX));
            let is_primary = item
                .get("is_primary")
                .and_then(Value::as_bool)
                .unwrap_or(index == 0);
            departments.push(crate::organisation::PlacementIn {
                department_id,
                ordinal,
                is_primary,
            });
        }
    }
    if departments.is_empty() {
        let keys: Vec<String> = payload_string_list(&asset.payload, "department_keys")
            .or_else(|| {
                payload_optional_text(&asset.payload, &["department_key"]).map(|key| vec![key])
            })
            .unwrap_or_default();
        for (index, key) in keys.iter().enumerate() {
            let Some(department_id) = published_target_tx(conn, tenant, "department", key).await?
            else {
                return Err(invalid_payload(
                    "job",
                    format!("the department {key:?} is not a published department"),
                ));
            };
            departments.push(crate::organisation::PlacementIn {
                department_id,
                ordinal: i32::try_from(index + 1).unwrap_or(i32::MAX),
                is_primary: index == 0,
            });
        }
    }
    if departments.is_empty() {
        for dependency in &asset.depends_on {
            let found: Option<Uuid> = sqlx::query_scalar(
                "SELECT published_target_id FROM authoring_asset
                  WHERE tenant_id = $1 AND id = $2 AND kind = 'department'
                    AND status = 'published' AND published_target_id IS NOT NULL",
            )
            .bind(tenant.as_uuid())
            .bind(dependency)
            .fetch_optional(&mut *conn)
            .await?;
            if let Some(department_id) = found {
                let is_primary = departments.is_empty();
                let ordinal = i32::try_from(departments.len() + 1).unwrap_or(i32::MAX);
                departments.push(crate::organisation::PlacementIn {
                    department_id,
                    ordinal,
                    is_primary,
                });
            }
        }
    }
    if departments.is_empty() {
        return Err(invalid_payload(
            "job",
            "a job asset must name its department placement (departments, department_keys or a \
             published department dependency)",
        ));
    }
    let job = crate::organisation::job_create_tx(
        conn,
        tenant,
        &crate::organisation::NewJob {
            job_key: asset.key.trim().to_owned(),
            industry_id,
            family,
            title,
            status: "active".to_owned(),
            definition: payload_object(&asset.payload, "definition"),
            meta: payload_object(&asset.payload, "meta"),
            departments,
        },
    )
    .await
    .map_err(|error| match error {
        crate::organisation::OrganisationStoreError::Database(error) => {
            AuthoringStoreError::Database(error)
        }
        other => AuthoringError::OwnerRefused {
            owner: "job_catalogue.create",
            detail: other.to_string(),
        }
        .into(),
    })?;
    let _release = crate::organisation::job_release_publish_tx(conn, tenant, job.id)
        .await
        .map_err(|error| match error {
            crate::organisation::OrganisationStoreError::Database(error) => {
                AuthoringStoreError::Database(error)
            }
            other => AuthoringError::OwnerRefused {
                owner: "job_releases.publish",
                detail: other.to_string(),
            }
            .into(),
        })?;
    Ok(OwnerTarget {
        table: "job_catalogue",
        id: Some(job.id),
        meeting_type_id: None,
    })
}

fn valid_policy_action(action: &str) -> bool {
    let mut chars = action.chars();
    matches!(chars.next(), Some(c) if c.is_ascii_lowercase())
        && action.len() <= 64
        && chars.all(|c| {
            c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '.' || c == '-'
        })
}

async fn materialise_policy_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    asset: &AssetRecord,
) -> Result<OwnerTarget, AuthoringStoreError> {
    let payload = &asset.payload;
    let action = payload_optional_text(payload, &["action"]);
    let mut wrote_policy = false;
    let mut meeting_type_id: Option<Uuid> = None;
    if let Some(action) = action.as_deref() {
        if ["tools.", "toolkits.", "tool_bindings.", "tool_authoring."]
            .iter()
            .any(|prefix| action.starts_with(prefix))
        {
            return Err(AuthoringError::ToolGrantWidening {
                action: action.to_owned(),
            }
            .into());
        }
        if !valid_policy_action(action) {
            return Err(AuthoringError::PolicyInvalid {
                detail: format!("{action:?} is not an approval-policy action name"),
            }
            .into());
        }
        let approval = match payload_optional_text(payload, &["approval"]).as_deref() {
            None | Some("required") => crate::approval_policy::ApprovalRequirement::Required,
            Some("waived") => {
                return Err(AuthoringError::PolicyInvalid {
                    detail: "a policy authoring asset cannot waive a gate; an earned waiver is \
                             approval_policies.set's own gated act"
                        .to_owned(),
                }
                .into());
            }
            Some(other) => {
                return Err(AuthoringError::PolicyInvalid {
                    detail: format!("approval {other:?} must be required or waived"),
                }
                .into());
            }
        };
        // An authored policy keeps a human approver: a document can never hand a gate to an
        // automated approver (SPEC_V2 §5.7, §9.3). Another deciding kind is set only through
        // `approval_policies.set`'s own gated act.
        if let Some(kind) = payload_optional_text(payload, &["approver_kind"])
            && kind != "human"
        {
            return Err(AuthoringError::PolicyInvalid {
                detail: format!("a policy authoring asset keeps the human approver, not {kind:?}"),
            }
            .into());
        }
        let approver_kind = conveyor_domain::development::ApproverKind::Human;
        if let Some(conditions) = payload.get("conditions")
            && !conditions.is_null()
            && !conditions.is_object()
        {
            return Err(AuthoringError::PolicyInvalid {
                detail: "conditions must be a JSON object".to_owned(),
            }
            .into());
        }
        if payload
            .get("conditions")
            .and_then(Value::as_object)
            .is_some_and(|object| !object.is_empty())
        {
            return Err(AuthoringError::PolicyInvalid {
                detail: "a required policy carries no conditions; an auto policy is \
                         approval_policies.set's own gated act"
                    .to_owned(),
            }
            .into());
        }
        if payload
            .get("expires_at")
            .is_some_and(|value| !value.is_null())
        {
            return Err(AuthoringError::PolicyInvalid {
                detail: "a required policy carries no expiry".to_owned(),
            }
            .into());
        }
        let requested_decisions = match payload.get("required_decisions") {
            None | Some(Value::Null) => 1u16,
            Some(value) => {
                let Some(number) = value.as_u64() else {
                    return Err(AuthoringError::PolicyInvalid {
                        detail: "required_decisions must be an integer".to_owned(),
                    }
                    .into());
                };
                if !(1..=255).contains(&number) {
                    return Err(AuthoringError::PolicyInvalid {
                        detail: "a gate needs between 1 and 255 decisions".to_owned(),
                    }
                    .into());
                }
                u16::try_from(number).unwrap_or(1)
            }
        };
        // The tenant's self_approval is never taken from an authored payload: the stored row
        // (or the strict default) is carried unchanged. The quorum may be raised but never
        // lowered below what the tenant already requires.
        let stored: Option<(String, i32)> = sqlx::query_as(
            "SELECT self_approval, required_decisions FROM approval_policy
              WHERE tenant_id = $1 AND action = $2",
        )
        .bind(tenant.as_uuid())
        .bind(action)
        .fetch_optional(&mut *conn)
        .await?;
        let (stored_self, stored_decisions) = match stored {
            Some((self_approval, decisions)) => (Some(self_approval), decisions.clamp(1, 255)),
            None => (None, 1),
        };
        let required_decisions =
            requested_decisions.max(u16::try_from(stored_decisions).unwrap_or(1));
        let self_approval = match stored_self.as_deref() {
            None | Some("forbidden") => crate::approval_policy::SelfApproval::Forbidden,
            Some("allowed") => crate::approval_policy::SelfApproval::Allowed,
            Some(other) => {
                return Err(AuthoringError::PolicyInvalid {
                    detail: format!("the stored self_approval {other:?} is not understood"),
                }
                .into());
            }
        };
        let policy = crate::approval_policy::ApprovalPolicy {
            action: action.to_owned(),
            approval,
            self_approval,
            approver_kind,
            conditions: json!({}),
            expires_at: None,
            required_decisions,
        };
        crate::approval_policy::set(conn, tenant, &policy, None)
            .await
            .map_err(|error| match error {
                crate::approval_policy::ApprovalPolicyStoreError::Database(error) => {
                    AuthoringStoreError::Database(error)
                }
                crate::approval_policy::ApprovalPolicyStoreError::SelfApprovalAllowed => {
                    AuthoringError::PolicyInvalid {
                        detail: "the policy's self_approval cannot be changed by an authored asset"
                            .to_owned(),
                    }
                    .into()
                }
                other => AuthoringError::PolicyInvalid {
                    detail: other.to_string(),
                }
                .into(),
            })?;
        wrote_policy = true;
    }
    if let Some(policy) = meeting_type_policy(payload, &asset.key)? {
        let meeting_type =
            crate::meetings::create_meeting_type_tx(&mut *conn, tenant, &policy.as_new())
                .await
                .map_err(|error| AuthoringError::PolicyInvalid {
                    detail: error.to_string(),
                })?;
        meeting_type_id = Some(meeting_type.id);
    }
    if !wrote_policy && meeting_type_id.is_none() {
        return Err(AuthoringError::PolicyInvalid {
            detail: "a policy asset payload must name the `action` it governs or a `meeting_type`"
                .to_owned(),
        }
        .into());
    }
    if let Some(id) = meeting_type_id {
        Ok(OwnerTarget {
            table: "meeting_type",
            id: Some(id),
            meeting_type_id: Some(id),
        })
    } else {
        Ok(OwnerTarget {
            table: "approval_policy",
            id: None,
            meeting_type_id: None,
        })
    }
}

async fn materialise_template_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    asset: &AssetRecord,
) -> Result<OwnerTarget, AuthoringStoreError> {
    let title = payload_text(
        &asset.payload,
        &["title", "name"],
        &asset.key,
        "project_template",
    )?;
    let project_type_code = payload_text(
        &asset.payload,
        &["project_type_code", "project_type"],
        &asset.key,
        "project_template",
    )?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO asset_template
             (tenant_id, authoring_asset_id, key, project_type_code, title, payload)
         VALUES ($1, $2, $3, $4, $5, $6)
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(asset.id)
    .bind(asset.key.trim())
    .bind(&project_type_code)
    .bind(&title)
    .bind(&asset.payload)
    .fetch_one(&mut *conn)
    .await?;
    Ok(OwnerTarget {
        table: "asset_template",
        id: Some(id),
        meeting_type_id: None,
    })
}

async fn materialise_tool_request_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    asset: &AssetRecord,
) -> Result<OwnerTarget, AuthoringStoreError> {
    let key = asset.key.trim().to_owned();
    let tool_key = payload_optional_text(&asset.payload, &["tool_key", "tool"]).unwrap_or_default();
    let toolkit_key =
        payload_optional_text(&asset.payload, &["toolkit_key", "toolkit"]).unwrap_or_default();
    let effect_class = payload_optional_text(&asset.payload, &["effect_class"])
        .unwrap_or_else(|| "read".to_owned());
    if !matches!(
        effect_class.as_str(),
        "read" | "write" | "spend" | "destructive"
    ) {
        return Err(invalid_payload(
            "tool_request",
            "effect_class must be read, write, spend or destructive",
        ));
    }
    let justification = payload_text(
        &asset.payload,
        &["justification", "reason", "title", "name"],
        &key,
        "tool_request",
    )?;
    // The ONLY row a tool_request asset writes is its inert request: no tool, toolkit,
    // tool_binding or tool_call row exists on this path (T17 P2.3, D5).
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO tool_request
             (tenant_id, authoring_asset_id, key, tool_key, toolkit_key, effect_class,
              justification, payload)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(asset.id)
    .bind(&key)
    .bind(&tool_key)
    .bind(&toolkit_key)
    .bind(&effect_class)
    .bind(&justification)
    .bind(&asset.payload)
    .fetch_one(&mut *conn)
    .await?;
    Ok(OwnerTarget {
        table: "tool_request",
        id: Some(id),
        meeting_type_id: None,
    })
}

/// Materialise one reviewed authoring asset into its owning aggregate (T17 P2).
///
/// Every one of the nine [`ASSET_KINDS`] is mapped here to the same store writer its owning
/// action uses, or refused by name when no owning publish action exists. The write runs in the
/// caller's transaction: a refusal or failure rolls the whole publish back.
async fn materialise_owner_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    asset: &AssetRecord,
) -> Result<OwnerTarget, AuthoringStoreError> {
    match asset.kind.as_str() {
        "industry" => materialise_industry_tx(conn, tenant, asset).await,
        "department" => materialise_department_tx(conn, tenant, asset).await,
        "job" => materialise_job_tx(conn, tenant, asset).await,
        "capability" => materialise_capability_tx(conn, tenant, asset).await,
        "procedure" => materialise_procedure_tx(conn, tenant, asset).await,
        "knowledge_pack" => Err(AuthoringError::OwnerMissing {
            kind: "knowledge_pack".to_owned(),
            action: "knowledge_packs.publish",
        }
        .into()),
        "project_template" => materialise_template_tx(conn, tenant, asset).await,
        "policy" => materialise_policy_tx(conn, tenant, asset).await,
        "tool_request" => materialise_tool_request_tx(conn, tenant, asset).await,
        other => Err(AuthoringError::OwnerMissing {
            kind: other.to_owned(),
            action: "authoring.publish",
        }
        .into()),
    }
}

/// Publish a reviewed asset (§5.7's release).
///
/// `draft` and `rejected` rows are [`AuthoringError::NotReviewed`]; an already-published row is
/// [`AuthoringError::AlreadyPublished`]. Every dependency is re-checked for `published` because
/// the catalogue's order must still hold at the release. The owning aggregate row is written in
/// the SAME transaction before the asset flips to `published`, and the asset records its
/// provenance (`published_target_id` / `published_target_table`) so no published authoring asset
/// exists without its owner. `uq_authoring_asset_published` (one published row per
/// `(tenant, kind, key)`) is the concurrency guarantee: a second published row for the same
/// kind and key — even a different draft — surfaces as `AlreadyPublished`.
pub async fn asset_publish_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    asset_id: Uuid,
) -> Result<AssetRecord, AuthoringStoreError> {
    let sql = format!(
        "SELECT {ASSET_COLUMNS} FROM authoring_asset
          WHERE tenant_id = $1 AND id = $2 FOR UPDATE"
    );
    let current: AssetRecord = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(asset_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(AuthoringStoreError::NotFound("authoring asset"))?;
    if current.status == "published" {
        return Err(AuthoringError::AlreadyPublished.into());
    }
    if current.status != "reviewed" {
        return Err(AuthoringError::NotReviewed {
            status: current.status,
        }
        .into());
    }
    ensure_dependencies_published(&mut *conn, tenant, &current.depends_on).await?;
    // A draft stored before this rule existed is refused at the release.
    refuse_video_step(&current.kind, &current.payload)?;

    // The owning aggregate is written in THIS transaction, before the asset flips to published:
    // an owning-write failure rolls the whole transaction back and leaves the asset `reviewed`
    // with no partial owning row (T17 P2.1).
    let target = materialise_owner_tx(&mut *conn, tenant, &current).await?;

    let sql = format!(
        "UPDATE authoring_asset
            SET status = 'published', published_at = now(), version = version + 1,
                published_target_id = $3, published_target_table = $4,
                published_meeting_type_id = $5, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND status = 'reviewed'
          RETURNING {ASSET_COLUMNS}"
    );
    let outcome: Result<Option<AssetRecord>, sqlx::Error> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(asset_id)
        .bind(target.id)
        .bind(target.table)
        .bind(target.meeting_type_id)
        .fetch_optional(&mut *conn)
        .await;
    match outcome {
        Ok(Some(row)) => Ok(row),
        // The row was locked above, so this is unreachable while the lock is held.
        Ok(None) => Err(AuthoringError::NotReviewed {
            status: "changed".to_owned(),
        }
        .into()),
        Err(error) if is_unique_violation(&error, "uq_authoring_asset_published") => {
            Err(AuthoringError::AlreadyPublished.into())
        }
        Err(error) if is_unique_violation(&error, "uq_authoring_asset_published_target") => {
            Err(AuthoringError::OwnerRefused {
                owner: target.table,
                detail: "another published asset already released this owning row".to_owned(),
            }
            .into())
        }
        Err(error) => Err(error.into()),
    }
}

/// One policy payload, owned so the borrowed [`crate::meetings::NewMeetingType`] can live for
/// the insert.
struct OwnedPolicy {
    key: String,
    name: String,
    purpose: String,
    agenda_sources: Value,
    required_participation: Value,
    quorum: i32,
    decision_rule: String,
    evidence_minimum: i32,
    decision_window_seconds: i64,
    timebox_seconds: i64,
    allowed_outcomes: Vec<String>,
    convener_authority: Value,
}

impl OwnedPolicy {
    fn as_new(&self) -> crate::meetings::NewMeetingType<'_> {
        crate::meetings::NewMeetingType {
            key: &self.key,
            name: &self.name,
            purpose: &self.purpose,
            agenda_sources: &self.agenda_sources,
            required_participation: &self.required_participation,
            quorum: self.quorum,
            decision_rule: &self.decision_rule,
            evidence_minimum: self.evidence_minimum,
            decision_window_seconds: self.decision_window_seconds,
            timebox_seconds: self.timebox_seconds,
            allowed_outcomes: &self.allowed_outcomes,
            convener_authority: &self.convener_authority,
        }
    }
}

const POLICY_OUTCOMES: [&str; 5] = [
    "decision",
    "commitment",
    "action",
    "information",
    "deferred",
];

/// The `meeting_type` payload of a policy asset. A payload without it publishes as before; a
/// malformed one is refused before the version is written.
fn meeting_type_policy(
    payload: &Value,
    asset_key: &str,
) -> Result<Option<OwnedPolicy>, AuthoringError> {
    let Some(raw) = payload.get("meeting_type") else {
        return Ok(None);
    };
    let Some(object) = raw.as_object() else {
        return Err(AuthoringError::PolicyInvalid {
            detail: "payload.meeting_type must be an object".to_owned(),
        });
    };
    let key = object
        .get("meeting_type_key")
        .or_else(|| object.get("key"))
        .and_then(Value::as_str)
        .unwrap_or(asset_key)
        .trim()
        .to_owned();
    if key.is_empty() {
        return Err(AuthoringError::PolicyInvalid {
            detail: "the meeting_type key is blank".to_owned(),
        });
    }
    let decision_rule = object
        .get("decision_rule")
        .and_then(Value::as_str)
        .unwrap_or("majority")
        .to_owned();
    if !matches!(decision_rule.as_str(), "unanimous" | "majority" | "chair") {
        return Err(AuthoringError::PolicyInvalid {
            detail: "decision_rule must be unanimous, majority or chair".to_owned(),
        });
    }
    let allowed_outcomes: Vec<String> = object
        .get("allowed_outcomes")
        .and_then(Value::as_array)
        .map(|values| {
            values
                .iter()
                .filter_map(|value| value.as_str())
                .filter(|outcome| POLICY_OUTCOMES.contains(outcome))
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .filter(|values| !values.is_empty())
        .unwrap_or_else(|| {
            POLICY_OUTCOMES
                .iter()
                .map(|outcome| (*outcome).to_owned())
                .collect()
        });
    let name = object
        .get("name")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .unwrap_or(key.as_str())
        .to_owned();
    Ok(Some(OwnedPolicy {
        key,
        name,
        purpose: object
            .get("purpose")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        agenda_sources: object
            .get("agenda_sources")
            .filter(|value| value.is_array())
            .cloned()
            .unwrap_or_else(|| json!([])),
        required_participation: object
            .get("required_participation")
            .filter(|value| value.is_array())
            .cloned()
            .unwrap_or_else(|| json!([])),
        quorum: object
            .get("quorum")
            .and_then(Value::as_i64)
            .unwrap_or(1)
            .clamp(1, i64::from(i32::MAX)) as i32,
        decision_rule,
        evidence_minimum: object
            .get("evidence_minimum")
            .and_then(Value::as_i64)
            .unwrap_or(0)
            .clamp(0, i64::from(i32::MAX)) as i32,
        decision_window_seconds: object
            .get("decision_window_seconds")
            .and_then(Value::as_i64)
            .filter(|seconds| *seconds > 0)
            .unwrap_or(7 * 24 * 60 * 60),
        timebox_seconds: object
            .get("timebox_seconds")
            .and_then(Value::as_i64)
            .filter(|seconds| *seconds > 0)
            .unwrap_or(60 * 60),
        allowed_outcomes,
        convener_authority: object
            .get("convener_authority")
            .filter(|value| value.is_object())
            .cloned()
            .unwrap_or_else(|| json!({})),
    }))
}

/// List the tenant's assets, newest `updated_at` first.
///
/// `kind` and `status` are optional exact-match filters; a kind outside [`ASSET_KINDS`] simply
/// matches nothing (this is a read, not a write rule).
pub async fn asset_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    kind: Option<&str>,
    status: Option<&str>,
) -> Result<Vec<AssetRecord>, AuthoringStoreError> {
    let sql = format!(
        "SELECT {ASSET_COLUMNS} FROM authoring_asset
          WHERE tenant_id = $1
            AND ($2::text IS NULL OR kind = $2)
            AND ($3::text IS NULL OR status = $3)
          ORDER BY updated_at DESC, id DESC"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(kind)
        .bind(status)
        .fetch_all(&mut *conn)
        .await?)
}

// ── the authoring pipeline's drafting step (T17 P3, #3138) ─────────────────────────────

/// One asset the pipeline derives from an intake brief and its source documents.
struct CatalogueDraft {
    kind: &'static str,
    key: String,
    payload: Value,
}

/// One asset named by an intake brief, before its key and payload are derived.
struct RawDraft {
    kind: &'static str,
    title: String,
    action: Option<String>,
}

/// The words a brief uses to name an asset kind, mapped to [`ASSET_KINDS`].
const KIND_KEYWORDS: &[(&str, &str)] = &[
    ("industry", "industry"),
    ("industries", "industry"),
    ("department", "department"),
    ("departments", "department"),
    ("job", "job"),
    ("jobs", "job"),
    ("position", "job"),
    ("positions", "job"),
    ("capability", "capability"),
    ("capabilities", "capability"),
    ("procedure", "procedure"),
    ("procedures", "procedure"),
    ("sop", "procedure"),
    ("sops", "procedure"),
    ("knowledge_pack", "knowledge_pack"),
    ("knowledge pack", "knowledge_pack"),
    ("knowledge packs", "knowledge_pack"),
    ("project_template", "project_template"),
    ("project template", "project_template"),
    ("project templates", "project_template"),
    ("template", "project_template"),
    ("templates", "project_template"),
    ("policy", "policy"),
    ("policies", "policy"),
    ("tool_request", "tool_request"),
    ("tool request", "tool_request"),
    ("tool requests", "tool_request"),
];

/// Words a clause may lead with that are not part of the asset's title.
const TITLE_FILLER: &[&str] = &[
    "we", "need", "want", "create", "draft", "add", "please", "a", "an", "the", "for", "of", "to",
    "our", "and", "with", "new", "should",
];

/// Draft the tenant asset catalogue from one intake's brief and recorded source documents.
///
/// The authoring pipeline's drafting step (T17 P3): the caller supplies the intake id — the
/// brief and documents recorded through `authoring.intake` — never an asset payload. Every draft
/// lands `draft` from [`asset_draft_tx`], so nothing here can review, publish or widen authority.
///
/// Drafts are created in the §5.7 dependency order (the order of [`ASSET_KINDS`]). Re-running
/// the same intake reuses the draft already created for the same `(intake, kind, key)`.
pub async fn draft_catalogue_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    actor: Uuid,
    intake_id: Uuid,
) -> Result<Vec<AssetRecord>, AuthoringStoreError> {
    let sql =
        format!("SELECT {INTAKE_COLUMNS} FROM authoring_intake WHERE tenant_id = $1 AND id = $2");
    let intake: IntakeRecord = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(intake_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(AuthoringStoreError::NotFound("authoring intake"))?;
    if intake.status != "open" {
        return Err(AuthoringError::IntakeClosed.into());
    }
    let drafts = catalogue_from_brief(&intake.brief, &intake.sources)?;
    if drafts.is_empty() {
        return Err(AuthoringError::NoAssetsInBrief.into());
    }
    let mut records = Vec::with_capacity(drafts.len());
    for draft in drafts {
        let existing: Option<AssetRecord> = sqlx::query_as(AssertSqlSafe(format!(
            "SELECT {ASSET_COLUMNS} FROM authoring_asset
              WHERE tenant_id = $1 AND intake_id = $2 AND kind = $3 AND key = $4
                AND status <> 'rejected'
              ORDER BY created_at ASC, id ASC
              LIMIT 1"
        )))
        .bind(tenant.as_uuid())
        .bind(intake_id)
        .bind(draft.kind)
        .bind(&draft.key)
        .fetch_optional(&mut *conn)
        .await?;
        if let Some(record) = existing {
            records.push(record);
            continue;
        }
        let record = asset_draft_tx(
            &mut *conn,
            tenant,
            actor,
            intake_id,
            draft.kind,
            &draft.key,
            &draft.payload,
            &[],
        )
        .await?;
        records.push(record);
    }
    Ok(records)
}

fn catalogue_from_brief(
    brief: &str,
    sources: &Value,
) -> Result<Vec<CatalogueDraft>, AuthoringStoreError> {
    let raws = match structured_brief(brief)? {
        Some(raws) => raws,
        None => clauses_from_brief(brief),
    };
    if raws.is_empty() {
        return Ok(Vec::new());
    }

    // Keys are unique per (kind, key) so two clauses naming the same thing get a suffix instead
    // of colliding on the payload identity.
    let mut used: std::collections::HashSet<(String, String)> = std::collections::HashSet::new();
    let mut keyed: Vec<(&RawDraft, String)> = Vec::with_capacity(raws.len());
    for raw in &raws {
        let base = slug_key(&raw.title, raw.kind);
        let mut key = base.clone();
        let mut suffix = 1u32;
        while !used.insert((raw.kind.to_owned(), key.clone())) {
            suffix += 1;
            key = format!("{base}_{suffix}");
        }
        keyed.push((raw, key));
    }
    let first_industry_key = keyed
        .iter()
        .find(|(raw, _)| raw.kind == "industry")
        .map(|(_, key)| key.clone());
    let first_department_key = keyed
        .iter()
        .find(|(raw, _)| raw.kind == "department")
        .map(|(_, key)| key.clone());

    let mut drafts: Vec<CatalogueDraft> = Vec::with_capacity(keyed.len());
    for (raw, key) in &keyed {
        let mut payload = match raw.kind {
            "industry" => json!({"name": raw.title}),
            "department" => {
                let mut payload = json!({"name": raw.title});
                if let Some(industry) = &first_industry_key {
                    payload["industry_key"] = json!(industry);
                }
                payload
            }
            "job" => {
                let mut payload = json!({"title": raw.title, "family": "operations"});
                if let Some(industry) = &first_industry_key {
                    payload["industry_key"] = json!(industry);
                }
                if let Some(department) = &first_department_key {
                    payload["department_keys"] = json!([department]);
                }
                payload
            }
            "capability" => json!({
                "code": key,
                "label": raw.title,
                "description": format!(
                    "Capability drafted from the intake brief for {}.",
                    raw.title
                ),
            }),
            "procedure" => json!({
                "title": raw.title,
                "description": format!(
                    "Procedure drafted from the intake brief and its source documents for {}.",
                    raw.title
                ),
                "definition_of_ready": {"checks": []},
                "definition_of_done": {"checks": []},
                "acceptance_criteria": [
                    format!("the {} procedure completes its documented steps", raw.title)
                ],
                "inspection": {"kind": "checker", "rule": "non_empty"},
                "outputs": [],
            }),
            "knowledge_pack" => json!({"title": raw.title, "knowledge_pack_ref": ""}),
            "project_template" => json!({
                "title": raw.title,
                "project_type_code": key,
            }),
            "policy" => {
                let mut payload = json!({"title": raw.title, "approval": "required"});
                if let Some(action) = &raw.action {
                    payload["action"] = json!(action);
                }
                payload
            }
            "tool_request" => json!({
                "title": raw.title,
                "tool_key": key,
                "toolkit_key": "requested",
                "effect_class": "read",
                "justification": format!("requested by the intake brief: {}", raw.title),
            }),
            _ => json!({"title": raw.title}),
        };
        if let Some(source) = matching_source(sources, raw.kind, &raw.title) {
            payload["source_document"] = source;
        }
        if sources.as_array().is_some_and(|items| !items.is_empty()) {
            payload["source_documents"] = sources.clone();
        }
        drafts.push(CatalogueDraft {
            kind: raw.kind,
            key: key.clone(),
            payload,
        });
    }
    // §5.7 dependency order: the order of ASSET_KINDS.
    drafts.sort_by_key(|draft| {
        ASSET_KINDS
            .iter()
            .position(|kind| *kind == draft.kind)
            .unwrap_or(usize::MAX)
    });
    Ok(drafts)
}

/// A structured brief (`{"assets": [{"kind": …, "title": …}]}`), when the brief is JSON.
fn structured_brief(brief: &str) -> Result<Option<Vec<RawDraft>>, AuthoringStoreError> {
    let trimmed = brief.trim();
    if !trimmed.starts_with('{') {
        return Ok(None);
    }
    let Ok(value) = serde_json::from_str::<Value>(trimmed) else {
        return Ok(None);
    };
    let Some(items) = value.get("assets").and_then(Value::as_array) else {
        return Ok(None);
    };
    let mut drafts = Vec::with_capacity(items.len());
    for item in items {
        let Some(raw_kind) = item.get("kind").and_then(Value::as_str) else {
            return Err(invalid_payload(
                "intake",
                "each brief.assets entry needs a kind",
            ));
        };
        let Some(kind) = canonical_kind(raw_kind) else {
            return Err(invalid_payload(
                "intake",
                format!("{raw_kind:?} is not an authoring asset kind"),
            ));
        };
        let title = item
            .get("title")
            .or_else(|| item.get("name"))
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|title| !title.is_empty())
            .unwrap_or(kind)
            .to_owned();
        let action = item
            .get("action")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|action| !action.is_empty())
            .map(str::to_owned);
        drafts.push(RawDraft {
            kind,
            title,
            action,
        });
    }
    Ok(Some(drafts))
}

fn canonical_kind(raw: &str) -> Option<&'static str> {
    let normalized = raw.trim().to_ascii_lowercase().replace(['-', ' '], "_");
    ASSET_KINDS.iter().copied().find(|kind| *kind == normalized)
}

/// Every asset-naming clause of a prose brief, in brief order.
fn clauses_from_brief(brief: &str) -> Vec<RawDraft> {
    let mut drafts: Vec<RawDraft> = Vec::new();
    let mut pending = String::new();
    // A period is NOT a clause separator: action tokens such as `ops.k8s_scale` carry dots.
    for line in brief.split(['\n', '\r', ';', ',']) {
        for fragment in split_on_conjunctions(line) {
            let fragment = fragment.trim();
            if fragment.is_empty() {
                continue;
            }
            if find_kind(fragment).is_none() {
                if !pending.is_empty() {
                    pending.push(' ');
                }
                pending.push_str(fragment);
                continue;
            }
            let clause = if pending.is_empty() {
                fragment.to_owned()
            } else {
                format!("{pending} {fragment}")
            };
            pending.clear();
            let Some((kind, start, end)) = find_kind(&clause) else {
                continue;
            };
            let without_keyword = format!("{}{}", &clause[..start], &clause[end..]);
            let (action, cleaned) = extract_action(&without_keyword);
            let title = clean_title(&cleaned, kind);
            drafts.push(RawDraft {
                kind,
                title,
                action,
            });
        }
    }
    drafts
}

fn split_on_conjunctions(line: &str) -> Vec<String> {
    let lower = line.to_ascii_lowercase();
    let mut parts = Vec::new();
    let mut start = 0usize;
    let mut index = 0usize;
    while index < lower.len() {
        let rest = &lower[index..];
        let mut cut: Option<usize> = None;
        let mut matched = 0usize;
        for pattern in [" and ", " & ", " plus "] {
            if rest.starts_with(pattern) {
                cut = Some(index);
                matched = pattern.len();
                break;
            }
        }
        if let Some(cut) = cut {
            parts.push(line[start..cut].to_owned());
            index = cut + matched;
            start = index;
        } else {
            index += rest.chars().next().map(char::len_utf8).unwrap_or(1);
        }
    }
    parts.push(line[start..].to_owned());
    parts
}

/// The first asset-kind keyword in a clause, with its byte span. Word boundaries treat `_` as
/// part of a word so `job_key` does not read as `job`.
fn find_kind(clause: &str) -> Option<(&'static str, usize, usize)> {
    let lower = clause.to_ascii_lowercase();
    let mut best: Option<(&'static str, usize, usize)> = None;
    for (keyword, kind) in KIND_KEYWORDS {
        let mut from = 0usize;
        while let Some(offset) = lower[from..].find(keyword) {
            let start = from + offset;
            let end = start + keyword.len();
            let word_char = |c: char| c.is_ascii_alphanumeric() || c == '_';
            let before_ok = lower[..start]
                .chars()
                .next_back()
                .is_none_or(|c| !word_char(c));
            let after_ok = lower[end..].chars().next().is_none_or(|c| !word_char(c));
            if before_ok && after_ok {
                let better = match best {
                    None => true,
                    Some((_, best_start, best_end)) => {
                        start < best_start || (start == best_start && end > best_end)
                    }
                };
                if better {
                    best = Some((kind, start, end));
                }
                break;
            }
            from = end;
        }
    }
    best
}

/// Pull an explicit `<resource>.<verb>` action token out of a clause (e.g. a policy clause).
fn extract_action(text: &str) -> (Option<String>, String) {
    let mut action = None;
    let mut kept: Vec<&str> = Vec::new();
    for word in text.split_whitespace() {
        let bare = word.trim_matches(|c: char| {
            matches!(
                c,
                ',' | '.' | ';' | '(' | ')' | ':' | '`' | '"' | '\'' | '!'
            )
        });
        let looks_like_action = bare.contains('.')
            && bare.chars().next().is_some_and(|c| c.is_ascii_lowercase())
            && bare
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '.');
        if action.is_none() && looks_like_action {
            action = Some(bare.to_owned());
        } else {
            kept.push(word);
        }
    }
    (action, kept.join(" "))
}

fn clean_title(text: &str, kind: &str) -> String {
    let mut words: Vec<&str> = text.split_whitespace().collect();
    while let Some(first) = words.first() {
        let bare = first.trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '_');
        let filler = bare.is_empty() || TITLE_FILLER.contains(&bare.to_ascii_lowercase().as_str());
        if !filler {
            break;
        }
        words.remove(0);
    }
    while let Some(last) = words.last() {
        let bare = last.trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '_');
        let filler = bare.is_empty() || TITLE_FILLER.contains(&bare.to_ascii_lowercase().as_str());
        if !filler {
            break;
        }
        words.pop();
    }
    let joined = words.join(" ");
    let cleaned = joined
        .trim_matches(|c: char| matches!(c, ',' | ';' | ':' | '.' | '(' | ')' | '`' | '"' | '\''));
    if cleaned.is_empty() {
        title_from_kind(kind)
    } else {
        cleaned.to_owned()
    }
}

fn title_from_kind(kind: &str) -> String {
    let mut chars = kind.chars();
    match chars.next() {
        Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
        None => kind.to_owned(),
    }
}

/// A lowercase ASCII slug that satisfies the owning tables' key patterns.
fn slug_key(title: &str, fallback: &str) -> String {
    let mut raw = String::new();
    for ch in title.chars() {
        if ch.is_ascii_alphanumeric() {
            raw.push(ch.to_ascii_lowercase());
        } else if !raw.is_empty() && !raw.ends_with('_') {
            raw.push('_');
        }
    }
    let mut key = raw.trim_matches('_').to_owned();
    if key.is_empty() {
        key = fallback.to_owned();
    }
    if !key.chars().next().is_some_and(|c| c.is_ascii_lowercase()) {
        key = format!("a_{key}");
    }
    while key.len() < 2 {
        key.push('_');
    }
    if key.len() > 60 {
        key.truncate(60);
        while key.ends_with('_') {
            key.pop();
        }
    }
    key
}

/// The source document a drafted asset cites: a kind-matching source first, then a title-word
/// match, then the first recorded source.
fn matching_source(sources: &Value, kind: &str, title: &str) -> Option<Value> {
    let items = sources.as_array()?;
    if items.is_empty() {
        return None;
    }
    let fields = |item: &Value| {
        format!(
            "{} {}",
            item.get("title")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_ascii_lowercase(),
            item.get("reference")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_ascii_lowercase()
        )
    };
    for item in items {
        let haystack = fields(item);
        let kind_match = match kind {
            "procedure" => haystack.contains("sop") || haystack.contains("procedure"),
            "policy" => haystack.contains("policy"),
            "knowledge_pack" => haystack.contains("know") || haystack.contains("owl"),
            _ => false,
        };
        if kind_match {
            return Some(item.clone());
        }
    }
    let words: Vec<String> = title
        .split_whitespace()
        .map(|word| {
            word.trim_matches(|c: char| !c.is_ascii_alphanumeric())
                .to_ascii_lowercase()
        })
        .filter(|word| word.len() >= 3)
        .collect();
    for item in items {
        let haystack = fields(item);
        if words.iter().any(|word| haystack.contains(word)) {
            return Some(item.clone());
        }
    }
    Some(items[0].clone())
}
