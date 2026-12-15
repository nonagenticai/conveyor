#![forbid(unsafe_code)]
//! `sources.list` and `sources.get` — the source transformation read (conveyor#2671;
//! `docs/design/STUDIO-SPEC.md` § Sources and retrieval).
//!
//! Each source returns its record, its extracted passages with locator and review state, and the
//! seven-state chain (`imported`, `extracted`, `reviewed`, `published`, `eligible`, `retrieved`,
//! `included`) derived from the source/passage rows, the published pack membership, the
//! capability pin and the run context manifest.

use chrono::{DateTime, Utc};
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::control::invalid;
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;
use crate::views::{Page, PageIn};

/// The source kinds the record vocabulary accepts.
pub const SOURCE_KINDS: [&str; 5] = ["document", "url", "text", "lesson", "pack"];

/// The derived seven-state chain.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SourceChainOut {
    /// The source was imported.
    pub imported: bool,
    /// Parsing preserved the content (passages exist).
    pub extracted: bool,
    /// A person reviewed the extracted passages.
    pub reviewed: bool,
    /// A published pack names the source.
    pub published: bool,
    /// A capability pins that published pack.
    pub eligible: bool,
    /// A retrieval returned the source for a query.
    pub retrieved: bool,
    /// The source was included in a compiled call's context manifest.
    pub included: bool,
}

/// One extracted passage.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SourcePassageOut {
    /// Passage row id.
    pub id: Uuid,
    /// 0-based order within the source.
    pub ordinal: i32,
    /// Page/section locator.
    pub locator: String,
    /// The preserved content.
    pub content: String,
    /// `extracted | failed | duplicate`.
    pub extract_state: String,
    /// `unreviewed | reviewed | rejected`.
    pub review_state: String,
    /// Whether the passage is enabled for retrieval.
    pub enabled: bool,
    /// The reviewing person, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reviewed_by: Option<Uuid>,
    /// When reviewed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reviewed_at: Option<DateTime<Utc>>,
    /// Free-form structured detail.
    pub meta: Value,
    /// When recorded.
    pub created_at: DateTime<Utc>,
    /// When last changed.
    pub updated_at: DateTime<Utc>,
}

/// One source with its passages and chain.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SourceOut {
    /// Source row id.
    pub id: Uuid,
    /// Tenant-unique key.
    pub key: String,
    /// Human title.
    pub title: String,
    /// `document | url | text | lesson | pack`.
    pub kind: String,
    /// Media type, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media_type: Option<String>,
    /// Provenance object.
    pub origin: Value,
    /// Licence, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub licence: Option<String>,
    /// Named verifier, when assigned.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verifier: Option<String>,
    /// Next review date, when scheduled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_review_at: Option<DateTime<Utc>>,
    /// When imported.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub imported_at: Option<DateTime<Utc>>,
    /// When extraction finished.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extracted_at: Option<DateTime<Utc>>,
    /// `pending | extracted | failed`.
    pub extraction_state: String,
    /// The extraction failure, when failed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extraction_error: Option<String>,
    /// When the source review completed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reviewed_at: Option<DateTime<Utc>>,
    /// Structured detail.
    pub meta: Value,
    /// Row version.
    pub version: i64,
    /// When recorded.
    pub created_at: DateTime<Utc>,
    /// When last changed.
    pub updated_at: DateTime<Utc>,
    /// The extracted passages.
    pub passages: Vec<SourcePassageOut>,
    /// The derived seven-state chain.
    pub chain: SourceChainOut,
}

/// `sources.list`'s input.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
pub struct SourcesListIn {
    /// Filter by source kind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Evaluate eligibility against this capability's pins (any capability when absent).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capability_id: Option<Uuid>,
    /// Evaluate retrieval/inclusion against this run's manifest (any run when absent).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run_id: Option<Uuid>,
    /// The shared pagination envelope.
    #[serde(flatten)]
    pub page: PageIn,
}

/// `sources.get`'s input.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SourcesGetIn {
    /// The source id.
    pub id: Uuid,
    /// Evaluate eligibility against this capability's pins (any capability when absent).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capability_id: Option<Uuid>,
    /// Evaluate retrieval/inclusion against this run's manifest (any run when absent).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run_id: Option<Uuid>,
}

fn source_out(view: store::source::SourceView) -> SourceOut {
    let chain = view.chain;
    SourceOut {
        id: view.source.id,
        key: view.source.key,
        title: view.source.title,
        kind: view.source.kind,
        media_type: view.source.media_type,
        origin: view.source.origin,
        licence: view.source.licence,
        verifier: view.source.verifier,
        next_review_at: view.source.next_review_at,
        imported_at: view.source.imported_at,
        extracted_at: view.source.extracted_at,
        extraction_state: view.source.extraction_state,
        extraction_error: view.source.extraction_error,
        reviewed_at: view.source.reviewed_at,
        meta: view.source.meta,
        version: view.source.version,
        created_at: view.source.created_at,
        updated_at: view.source.updated_at,
        passages: view
            .passages
            .into_iter()
            .map(|passage| SourcePassageOut {
                id: passage.id,
                ordinal: passage.ordinal,
                locator: passage.locator,
                content: passage.content,
                extract_state: passage.extract_state,
                review_state: passage.review_state,
                enabled: passage.enabled,
                reviewed_by: passage.reviewed_by,
                reviewed_at: passage.reviewed_at,
                meta: passage.meta,
                created_at: passage.created_at,
                updated_at: passage.updated_at,
            })
            .collect(),
        chain: SourceChainOut {
            imported: chain.imported,
            extracted: chain.extracted,
            reviewed: chain.reviewed,
            published: chain.published,
            eligible: chain.eligible,
            retrieved: chain.retrieved,
            included: chain.included,
        },
    }
}

fn store_error(error: sqlx::Error, action: &str) -> ActionError {
    tracing::error!(%error, action, "source read failed");
    ActionError::internal()
}

/// List sources with their passages and derived chain.
#[crate::action(
    name = "sources.list",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn sources_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: SourcesListIn,
) -> Result<Page<SourceOut>, ActionError> {
    const ACTION: &str = "sources.list";
    if let Some(kind) = input.kind.as_deref()
        && !SOURCE_KINDS.contains(&kind)
    {
        return Err(invalid(
            "kind",
            "invalid_value",
            format!("{kind:?} is not one of {}", SOURCE_KINDS.join(", ")),
        ));
    }
    let limit = store::actions::clamp_limit(input.page.limit);
    let cursor = match input.page.cursor.as_deref() {
        None => None,
        Some(raw) => Some(store::actions::decode_time_cursor(raw).ok_or_else(|| {
            invalid(
                "cursor",
                "invalid_cursor",
                "not a cursor this service issued",
            )
        })?),
    };
    let mut rows = store::source::list_sources_tx(
        &mut *tx,
        ctx.tenant,
        input.kind.as_deref(),
        cursor,
        limit + 1,
        input.capability_id,
        input.run_id,
    )
    .await
    .map_err(|error| store_error(error, ACTION))?;
    let next_cursor = if rows.len() as i64 > limit {
        rows.pop();
        rows.last()
            .map(|view| store::actions::encode_time_cursor(view.source.created_at, view.source.id))
    } else {
        None
    };
    Ok(Page {
        items: rows.into_iter().map(source_out).collect(),
        next_cursor,
    })
}

/// Read one source with its passages and derived chain.
#[crate::action(
    name = "sources.get",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn sources_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: SourcesGetIn,
) -> Result<HandlerOutput<SourceOut>, ActionError> {
    const ACTION: &str = "sources.get";
    let view = store::source::get_source_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        input.capability_id,
        input.run_id,
    )
    .await
    .map_err(|error| store_error(error, ACTION))?
    .ok_or_else(|| ActionError::resource_not_found("source"))?;
    Ok(HandlerOutput::ok(source_out(view)))
}
