#![forbid(unsafe_code)]
//! S15's work-package memory store: the hot rows (the record) and the consolidation write.
//!
//! Every function takes the caller's connection and is `_tx`: a run records its memory in the
//! run's transaction, and a digest plus the `consolidated_at` stamps on the rows it covers commit
//! together or not at all. Every query also filters `tenant_id = $1` even though RLS is
//! FORCE-enabled — the explicit predicate is the first line of defence, the policy the second.
//!
//! `strata_rag` is never the system of record: hot rows are, and a digest is derived from them.

use std::collections::HashSet;

use chrono::{DateTime, Utc};
use conveyor_domain::memory::{
    DIGEST_HEADER_PREFIX, Digest, MemoryKind, MemoryLine, MemorySource, digest_source_id,
    rows_content_hash,
};
use conveyor_domain::prompt::MemorySelector;
use conveyor_domain::{IdError, TenantId};
use serde_json::{Value, json};
use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

use crate::parent::{Parent, ParentError, ensure_parent_tx};

/// Why a memory operation failed.
#[derive(Debug, thiserror::Error)]
pub enum MemoryStoreError {
    /// No such row in this tenant.
    #[error("the memory row does not exist in this tenant")]
    NotFound,
    /// A superseded row must belong to the same card (`work_package_memory` has no unique pair
    /// for this, so it is a store check, not a constraint).
    #[error("a memory row can only supersede another row of the same card")]
    SupersedesOtherCard,
    /// A memory row tried to supersede a derived digest row.
    #[error(
        "a derived digest cannot be superseded by a remembered row; rebuild the digest instead"
    )]
    SupersedesDigest,
    /// A memory row names a run that does not exist in the caller's tenant.
    #[error("the run {0} does not exist in this tenant")]
    RunNotFound(Uuid),
    /// A memory row names a run that belongs to a different card.
    #[error("the run {run_id} does not belong to card {card_id}")]
    RunOtherCard {
        /// The named run.
        run_id: Uuid,
        /// The card the memory row belongs to.
        card_id: Uuid,
    },
    /// A memory row names a run that belongs to a different project.
    #[error("the run {run_id} does not belong to the memory row's project")]
    RunOtherProject {
        /// The named run.
        run_id: Uuid,
    },
    /// A supplied `client_key` is blank.
    #[error("client_key must not be blank")]
    ClientKeyBlank,
    /// A supplied `client_key` is already held by a row of another card.
    #[error("client_key {0:?} is already used by another card's memory row")]
    ClientKeyTaken(String),
    /// A stored `kind` the vocabulary does not know (impossible under the column CHECK).
    #[error("unknown memory kind {0:?}")]
    UnknownKind(String),
    /// A stored `source` the vocabulary does not know (impossible under the column CHECK).
    #[error("unknown memory source {0:?}")]
    UnknownSource(String),
    /// A stored uuid could not be parsed (impossible under the column type).
    #[error(transparent)]
    Id(#[from] IdError),
    /// A named parent does not exist in this tenant.
    #[error(transparent)]
    Parent(#[from] ParentError),
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

const COLUMNS: &str = "id, project_id, card_id, run_id, capability_id, kind, source, body, \
     supersedes_id, consolidated_at, created_at, meta";

/// A `memory.remember` write, before it is stored.
#[derive(Clone, Debug)]
pub struct NewMemory<'a> {
    /// The work package: the card.
    pub card_id: Uuid,
    /// The run that learned it, when it came from a run.
    pub run_id: Option<Uuid>,
    /// The capability the run executed under, when one was resolved.
    pub capability_id: Option<Uuid>,
    /// What it records. Digests are written only through [`write_digest_with_provenance_tx`]
    /// (the consolidation job and `memory.digest_rebuild`); [`write_digest_tx`] is the test
    /// convenience wrapper. `memory.remember` refuses the digest kind.
    pub kind: MemoryKind,
    /// Who wrote it.
    pub source: MemorySource,
    /// The text; the caller has already validated it.
    pub body: &'a str,
    /// The row this one supersedes, if any.
    pub supersedes_id: Option<Uuid>,
    /// Why this row supersedes the named row, when recorded.
    pub supersedes_reason: Option<&'a str>,
    /// Free structured detail.
    pub meta: Value,
    /// Optional caller-supplied idempotency key; a repeat returns the existing row.
    pub client_key: Option<&'a str>,
}

/// The outcome of inserting a hot row: the stored row and whether this call created it.
#[derive(Clone, Debug)]
pub struct InsertedMemory {
    /// The stored row.
    pub record: MemoryRecord,
    /// True when this call inserted the row; false when a repeated `client_key` found it.
    pub created: bool,
}

/// A hot memory row as stored.
#[derive(Clone, Debug)]
pub struct MemoryRecord {
    /// Row id.
    pub id: Uuid,
    /// The owning project (derived from the card's board — never trusted from the caller).
    pub project_id: Uuid,
    /// The work package.
    pub card_id: Uuid,
    /// The run, when any.
    pub run_id: Option<Uuid>,
    /// The capability, when any.
    pub capability_id: Option<Uuid>,
    /// Parsed `kind`.
    pub kind: MemoryKind,
    /// Parsed `source`.
    pub source: MemorySource,
    /// The text.
    pub body: String,
    /// Free structured detail written with the row.
    pub meta: Value,
    /// The superseded row, when any.
    pub supersedes_id: Option<Uuid>,
    /// When a consolidation covered this row.
    pub consolidated_at: Option<DateTime<Utc>>,
    /// When it was written.
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
struct MemoryRow {
    id: Uuid,
    project_id: Uuid,
    card_id: Uuid,
    run_id: Option<Uuid>,
    capability_id: Option<Uuid>,
    kind: String,
    source: String,
    body: String,
    meta: Value,
    supersedes_id: Option<Uuid>,
    consolidated_at: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
}

impl TryFrom<MemoryRow> for MemoryRecord {
    type Error = MemoryStoreError;

    fn try_from(row: MemoryRow) -> Result<Self, Self::Error> {
        let kind = MemoryKind::parse(&row.kind)
            .ok_or_else(|| MemoryStoreError::UnknownKind(row.kind.clone()))?;
        let source = MemorySource::parse(&row.source)
            .ok_or_else(|| MemoryStoreError::UnknownSource(row.source.clone()))?;
        Ok(Self {
            id: row.id,
            project_id: row.project_id,
            card_id: row.card_id,
            run_id: row.run_id,
            capability_id: row.capability_id,
            kind,
            source,
            body: row.body,
            meta: row.meta,
            supersedes_id: row.supersedes_id,
            consolidated_at: row.consolidated_at,
            created_at: row.created_at,
        })
    }
}

/// Resolve the project a card belongs to inside the caller's tenant, with `FOR SHARE` so a
/// concurrent card/board deletion cannot invalidate the write between the check and the insert.
async fn project_for_card_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
) -> Result<Uuid, MemoryStoreError> {
    let row: Option<(Uuid,)> = sqlx::query_as(
        "SELECT b.project_id
           FROM card c
           JOIN board b ON b.id = c.board_id AND b.tenant_id = c.tenant_id
          WHERE c.tenant_id = $1 AND c.id = $2
          FOR SHARE OF c, b",
    )
    .bind(tenant.as_uuid())
    .bind(card_id)
    .fetch_optional(&mut *conn)
    .await?;
    row.map(|(project_id,)| project_id)
        .ok_or(MemoryStoreError::Parent(ParentError::NotFound {
            parent: Parent::Card,
        }))
}

/// The one shared ACTIVE-MEMORY predicate for a row aliased `m`, evaluated as of the bound
/// timestamp placeholder `as_of` (a caller-supplied timestamp, never SQL `now()` inside a
/// render). A row is active when it is not excluded, has no successor naming it in
/// `supersedes_id`, is not yet-before-valid (`valid_from <= as_of`) and has not expired
/// (`valid_until IS NULL OR valid_until > as_of`). NULL validity columns are treated as an
/// open-ended window, so rows written before the columns existed stay active.
pub(crate) fn active_memory_predicate(as_of: &str) -> String {
    format!(
        "NOT EXISTS (
             SELECT 1 FROM memory_record_exclusion e
              WHERE e.tenant_id = m.tenant_id
                AND e.record_kind = 'work_package_memory'
                AND e.record_id = m.id
         )
         AND NOT EXISTS (
             SELECT 1 FROM work_package_memory s
              WHERE s.tenant_id = m.tenant_id
                AND s.supersedes_id = m.id
         )
         AND (m.valid_from IS NULL OR m.valid_from <= {as_of})
         AND (m.valid_until IS NULL OR m.valid_until > {as_of})"
    )
}

/// The newest LEAF digest row for a card, OVERALL — no active filter before the ordering/limit.
///
/// A leaf is a digest no row supersedes. Selecting the leaf before ordering prevents a digest
/// written by a transaction that started earlier (and therefore carries an earlier `created_at`
/// under `DEFAULT now()`) from being hidden by the digest it superseded: the superseded row can
/// have the later timestamp, but the leaf is still the current digest. The leaf filter also has
/// no effect on historical legacy rows (`supersedes_id NULL`, `valid_from NULL`), which are all
/// leaves: ordering by `created_at DESC` still picks the newest of them.
///
/// Pre-MEM-4 digest rows were written with `supersedes_id NULL` and `valid_from NULL`, so every
/// historical digest satisfies [`active_memory_predicate`]. Filtering by the active predicate
/// before `ORDER BY ... LIMIT 1` would therefore fall back to the next-oldest legacy digest
/// whenever the newest digest is excluded, expired or retired, reviving stale memory. Callers
/// wrap this subquery (aliased `m`) and apply the active predicate to the single newest leaf:
/// if that leaf is inactive they get no digest, never an older one.
///
/// Binds: `$1` tenant id, `$2` card id.
const NEWEST_DIGEST_SUBQUERY: &str = "(SELECT w.*
       FROM work_package_memory w
      WHERE w.tenant_id = $1 AND w.card_id = $2 AND w.kind = 'digest'
        AND NOT EXISTS (
              SELECT 1 FROM work_package_memory s
               WHERE s.tenant_id = w.tenant_id
                 AND s.supersedes_id = w.id)
      ORDER BY w.created_at DESC, w.id DESC
      LIMIT 1)";

/// Write one hot row. The project is derived from the card; every named id is resolved inside the
/// caller's tenant first (a single-column FK would accept another tenant's id).
///
/// The run provenance is checked against the tenant and the card's project, and a supplied
/// `client_key` makes the write idempotent: a repeat returns the existing row of the same card
/// instead of inserting a duplicate.
pub async fn insert_memory_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewMemory<'_>,
) -> Result<MemoryRecord, MemoryStoreError> {
    Ok(insert_memory_with_outcome_tx(conn, tenant, new)
        .await?
        .record)
}

/// Write one hot row and report whether it was newly created or an existing `client_key` row.
///
/// Superseding a derived digest row is refused ([`MemoryStoreError::SupersedesDigest`]): digest
/// rows are written only through the digest writer, not remembered.
pub async fn insert_memory_with_outcome_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewMemory<'_>,
) -> Result<InsertedMemory, MemoryStoreError> {
    if new.kind == MemoryKind::Digest {
        return Err(MemoryStoreError::UnknownKind("digest".to_owned()));
    }
    let client_key = match new.client_key.map(str::trim) {
        Some("") => return Err(MemoryStoreError::ClientKeyBlank),
        other => other,
    };
    ensure_parent_tx(conn, tenant, Parent::Card, new.card_id).await?;
    let project_id = project_for_card_tx(conn, tenant, new.card_id).await?;
    if let Some(run_id) = new.run_id {
        let run: Option<(Option<Uuid>, Uuid)> =
            sqlx::query_as("SELECT card_id, project_id FROM run WHERE tenant_id = $1 AND id = $2")
                .bind(tenant.as_uuid())
                .bind(run_id)
                .fetch_optional(&mut *conn)
                .await?;
        let Some((run_card, run_project)) = run else {
            return Err(MemoryStoreError::RunNotFound(run_id));
        };
        if run_card != Some(new.card_id) {
            return Err(MemoryStoreError::RunOtherCard {
                run_id,
                card_id: new.card_id,
            });
        }
        if run_project != project_id {
            return Err(MemoryStoreError::RunOtherProject { run_id });
        }
    }
    if let Some(capability_id) = new.capability_id {
        ensure_parent_tx(conn, tenant, Parent::Capability, capability_id).await?;
    }

    if let Some(supersedes_id) = new.supersedes_id {
        let row: Option<(Uuid, String)> = sqlx::query_as(
            "SELECT card_id, kind FROM work_package_memory WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(supersedes_id)
        .fetch_optional(&mut *conn)
        .await?;
        match row {
            None => return Err(MemoryStoreError::NotFound),
            Some((_, kind)) if kind == "digest" => {
                return Err(MemoryStoreError::SupersedesDigest);
            }
            Some((card_id, _)) if card_id != new.card_id => {
                return Err(MemoryStoreError::SupersedesOtherCard);
            }
            Some(_) => {}
        }
    }

    let sql = format!(
        "INSERT INTO work_package_memory
             (tenant_id, project_id, card_id, run_id, capability_id, kind, source, body,
              supersedes_id, supersedes_reason, meta, valid_from, client_key)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
         ON CONFLICT (tenant_id, client_key) WHERE client_key IS NOT NULL DO NOTHING
         RETURNING {COLUMNS}"
    );
    let inserted: Option<MemoryRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(project_id)
        .bind(new.card_id)
        .bind(new.run_id)
        .bind(new.capability_id)
        .bind(new.kind.as_str())
        .bind(new.source.as_str())
        .bind(new.body.trim())
        .bind(new.supersedes_id)
        .bind(new.supersedes_reason)
        .bind(&new.meta)
        .bind(Utc::now())
        .bind(client_key)
        .fetch_optional(&mut *conn)
        .await?;
    if let Some(row) = inserted {
        return Ok(InsertedMemory {
            record: row.try_into()?,
            created: true,
        });
    }
    let Some(key) = client_key else {
        return Err(MemoryStoreError::Database(sqlx::Error::RowNotFound));
    };
    let existing_sql = format!(
        "SELECT {COLUMNS} FROM work_package_memory WHERE tenant_id = $1 AND client_key = $2"
    );
    let existing: Option<MemoryRow> = sqlx::query_as(sqlx::AssertSqlSafe(existing_sql))
        .bind(tenant.as_uuid())
        .bind(key)
        .fetch_optional(&mut *conn)
        .await?;
    let Some(existing) = existing else {
        return Err(MemoryStoreError::Database(sqlx::Error::RowNotFound));
    };
    if existing.card_id != new.card_id {
        return Err(MemoryStoreError::ClientKeyTaken(key.to_owned()));
    }
    Ok(InsertedMemory {
        record: existing.try_into()?,
        created: false,
    })
}

/// The active hot rows for a card, newest first. `memory.recall` returns these before any
/// semantic hit; superseded, excluded, expired and not-yet-valid rows are not hot.
pub async fn hot_for_card_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    limit: i64,
) -> Result<Vec<MemoryRecord>, MemoryStoreError> {
    let as_of = Utc::now();
    let active = active_memory_predicate("$3");
    let sql = format!(
        "SELECT {COLUMNS}
           FROM work_package_memory m
          WHERE m.tenant_id = $1 AND m.card_id = $2
            AND m.kind <> 'digest'
            AND {active}
          ORDER BY m.created_at DESC, m.id DESC
          LIMIT $4"
    );
    let rows: Vec<MemoryRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(card_id)
        .bind(as_of)
        .bind(limit)
        .fetch_all(&mut *conn)
        .await?;
    rows.into_iter().map(TryInto::try_into).collect()
}

/// The memory a prompt section selects: newest active kind-matching rows first, then at most one
/// active digest, rendered oldest first.
///
/// Test convenience wrapper around [`select_for_prompt_with_manifest_tx`], which returns the
/// manifest's per-entry decisions; production callers use
/// [`select_for_prompt_with_manifest_tx`] directly so the decisions are recorded.
///
/// Hot rows are the record and the digest is derived, so a digest is appended only when the
/// selection leaves room — it never displaces a row. Consolidated active rows stay eligible when
/// the digest is disabled or no valid active digest is available; only an enabled, valid digest
/// suppresses the rows it covers, and only when the remaining non-covered kind-matching active
/// rows leave room for the digest within the row limit (see
/// [`select_for_prompt_with_manifest_tx`]). Otherwise the newest active rows are selected
/// directly and the digest is reported truncated, so no active memory is silently lost. The
/// selection is bounded by the recipe's `selector` (default 8, maximum 32) and by the `kinds`
/// filter; an empty filter means every kind. The outer ordering is chronological so the prompt
/// reads in the order the work happened.
#[doc(hidden)]
pub async fn select_for_prompt_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    selector: &MemorySelector,
) -> Result<Vec<MemoryLine>, MemoryStoreError> {
    Ok(
        select_for_prompt_with_manifest_tx(conn, tenant, card_id, selector)
            .await?
            .lines,
    )
}

/// One memory selection plus the manifest entries it decided (included, excluded, truncated).
#[derive(Clone, Debug)]
pub struct PromptMemorySelection {
    /// The selected lines, oldest first (hot rows then one digest).
    pub lines: Vec<MemoryLine>,
    /// Every candidate considered, with its decision, reason and budget.
    pub entries: Vec<Value>,
    /// The selector policy recorded in the run context manifest.
    pub eligible_memory: Value,
}

/// How many recent non-digest rows the prompt manifest may inspect for excluded/superseded/
/// expired/etc. decisions. The single snapshot read itself loads every active row (the content
/// hash covers the full active set) and the selection is bounded by the selector's limit in
/// Rust; this window bounds the explanation history too, and everything older collapses into
/// ONE `history_cap` entry instead of one entry per historical row.
const PROMPT_HISTORY_WINDOW: i64 = 16;

/// One tagged row of the single-snapshot prompt read: either an active non-digest row (the hash
/// inputs and the selection pool) or the newest active leaf digest candidate.
#[derive(Clone, Debug, sqlx::FromRow)]
struct PromptSnapshotRow {
    part: String,
    id: Uuid,
    kind: String,
    source: String,
    body: String,
    created_at: DateTime<Utc>,
    meta: Option<Value>,
    consolidated_at: Option<DateTime<Utc>>,
}

#[derive(Clone, Debug, sqlx::FromRow)]
struct ManifestHistoryRow {
    id: Uuid,
    kind: String,
    exclusion_reason: Option<String>,
    superseded: bool,
    expired: bool,
    not_yet_valid: bool,
    kind_ok: bool,
}

#[derive(Clone, Debug, sqlx::FromRow)]
struct DigestCandidateRow {
    id: Uuid,
    kind: String,
    source: String,
    body: String,
    created_at: DateTime<Utc>,
    meta: Value,
}

/// Select the prompt's memory with the manifest's per-entry decisions.
///
/// The content hash that validates the digest must cover the complete active non-digest row
/// set for the card, so a digest can never be paired with a different active set; therefore the
/// single snapshot statement loads every active non-digest row for the card (the shared
/// active-memory predicate is applied in SQL, and no kind, limit or consolidated filter is
/// pushed into SQL). Only the manifest and the selected lines are bounded afterwards in Rust.
///
/// One MVCC snapshot read loads every active non-digest row (the content hash covers the full
/// active set) plus the newest active leaf digest candidate; the selection itself is bounded in
/// Rust: newest active, kind-matching hot rows (the shared active-memory predicate as of the
/// caller clock), truncated to the selector's limit, rendered oldest first, then at most one
/// active digest when room remains and `include_digest` is true. While the selector enables a
/// valid active digest (one whose recorded `content_hash` matches the active rows), the active
/// rows listed in the digest's stored `meta.row_ids` — the rows actually rendered into the
/// digest body — are suppressed only when the remaining kind-matching active rows leave room for
/// the digest within the row limit: suppression happens when fewer than `limit` non-covered
/// kind-matching active rows remain. Otherwise covered rows stay in the candidate pool, the
/// newest active rows are selected directly, and the digest is reported truncated
/// (`memory_limit`) — so neither newer kept rows nor the digest are lost to older non-covered
/// rows filling the limit. Rows dropped by the extreme fallback (`meta.dropped_row_ids`) are not
/// in `row_ids` and remain hot, so no active row is silently lost. A legacy digest without a
/// readable `row_ids` array treats every consolidated row as covered. When no active digest is
/// available, the digest is disabled, or its recorded `content_hash` no longer matches the
/// active rows, all active rows (including consolidated ones) are eligible. A
/// rejected digest candidate (missing or differing hash, or an empty active set) is reported as
/// an excluded `digest_stale` entry instead of being selected. The manifest explains at most
/// `PROMPT_HISTORY_WINDOW` recent non-selected rows and collapses the rest into one
/// `history_cap` entry, so the manifest no longer grows with the card's age. The hash inputs,
/// digest candidate and selection share the single MVCC snapshot; the manifest's exclusion
/// explanations are read immediately after in a separate statement under READ COMMITTED and are
/// best-effort.
pub async fn select_for_prompt_with_manifest_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    selector: &MemorySelector,
) -> Result<PromptMemorySelection, MemoryStoreError> {
    let as_of = Utc::now();
    let kinds: Vec<String> = selector
        .kinds
        .iter()
        .map(|kind| kind.as_str().to_owned())
        .collect();
    let limit = i64::from(selector.limit);
    let active = active_memory_predicate("$3");

    // A digest is injectable only when its recorded content hash equals the hash of the current
    // active non-digest rows (computed the same way cold recall and consolidation do). A missing
    // or differing hash means the digest is stale — its rows were excluded, superseded, expired
    // or changed since it was built — so it is omitted rather than re-injecting dead memory.
    //
    // The hash inputs, the newest active leaf digest candidate and the active rows the bounded
    // selection is drawn from are read in ONE statement, so they share one MVCC snapshot. A
    // concurrent exclude/supersede committed between separate reads under READ COMMITTED can no
    // longer pair a stale digest with a different active set or select rows that contradict the
    // digest's validity.
    let snapshot_sql = format!(
        "SELECT 'active'::text AS part, m.id, m.kind, m.source, m.body, m.created_at,
                NULL::jsonb AS meta, m.consolidated_at
           FROM work_package_memory m
          WHERE m.tenant_id = $1 AND m.card_id = $2
            AND m.kind <> 'digest'
            AND {active}
         UNION ALL
         SELECT 'digest'::text AS part, m.id, m.kind, m.source, m.body, m.created_at,
                m.meta, m.consolidated_at
           FROM {NEWEST_DIGEST_SUBQUERY} m
          WHERE {active}"
    );
    let snapshot: Vec<PromptSnapshotRow> = sqlx::query_as(sqlx::AssertSqlSafe(snapshot_sql))
        .bind(tenant.as_uuid())
        .bind(card_id)
        .bind(as_of)
        .fetch_all(&mut *conn)
        .await?;
    let mut active_rows: Vec<(MemoryLine, Option<DateTime<Utc>>)> = Vec::new();
    let mut digest_candidate: Option<DigestCandidateRow> = None;
    for row in snapshot {
        match row.part.as_str() {
            "active" => {
                let kind = MemoryKind::parse(&row.kind)
                    .ok_or_else(|| MemoryStoreError::UnknownKind(row.kind.clone()))?;
                let source = MemorySource::parse(&row.source)
                    .ok_or_else(|| MemoryStoreError::UnknownSource(row.source.clone()))?;
                active_rows.push((
                    MemoryLine {
                        id: row.id,
                        kind,
                        source,
                        body: row.body,
                        created_at: row.created_at,
                    },
                    row.consolidated_at,
                ));
            }
            "digest" => {
                digest_candidate = Some(DigestCandidateRow {
                    id: row.id,
                    kind: row.kind,
                    source: row.source,
                    body: row.body,
                    created_at: row.created_at,
                    meta: row.meta.unwrap_or(Value::Null),
                });
            }
            other => {
                return Err(MemoryStoreError::Database(sqlx::Error::Protocol(format!(
                    "unexpected prompt snapshot part {other:?}"
                ))));
            }
        }
    }
    let active_lines: Vec<MemoryLine> = active_rows.iter().map(|(line, _)| line.clone()).collect();
    let current_hash = if active_lines.is_empty() {
        None
    } else {
        Some(rows_content_hash(&active_lines))
    };
    let (digest, stale_digest_candidate): (Option<DigestCandidateRow>, Option<DigestCandidateRow>) =
        match digest_candidate {
            Some(candidate) => {
                let hash_matches = current_hash.as_deref().is_some_and(|current_hash| {
                    candidate.meta.get("content_hash").and_then(Value::as_str) == Some(current_hash)
                });
                if hash_matches {
                    (Some(candidate), None)
                } else {
                    (None, Some(candidate))
                }
            }
            None => (None, None),
        };
    // A disabled digest is not selected, so its rows must remain available to the selection
    // below; only an enabled, valid digest suppresses the rows it actually rendered.
    let has_valid_digest = selector.include_digest && digest.is_some();
    // The rows the digest body actually rendered, from its stored `meta.row_ids` (the kept rows,
    // never `dropped_row_ids`). A legacy digest without a readable `row_ids` array falls back to
    // suppressing every consolidated row so older metadata keeps the previous behaviour.
    let digest_row_ids: Option<HashSet<Uuid>> = digest.as_ref().and_then(|candidate| {
        candidate
            .meta
            .get("row_ids")?
            .as_array()?
            .iter()
            .map(|value| value.as_str().and_then(|id| Uuid::parse_str(id).ok()))
            .collect::<Option<HashSet<Uuid>>>()
    });

    // The bounded selection itself, decided from the same snapshot: active, kind-matching hot
    // rows, newest first, one extra row so the first row over the limit can be reported as
    // truncated. Covered rows (those listed in the digest's rendered `row_ids`, or all
    // consolidated rows for a legacy digest without readable `row_ids`; rows dropped by the
    // extreme fallback are not covered and stay hot) are suppressed only when the remaining
    // non-covered kind-matching active rows leave room for the digest within the row limit. If
    // non-covered rows alone would fill or exceed the limit, covered rows stay in the candidate
    // pool: the newest active rows are selected directly and the digest is reported truncated
    // below, so the digest and newer kept rows cannot be displaced by older dropped rows. When
    // the selector disables the digest or no valid active digest is available (none exists, the
    // newest digest is inactive/excluded/expired, or it is stale), every active row is eligible.
    let mut kind_ok_rows: Vec<(MemoryLine, bool)> = Vec::new();
    for (line, consolidated_at) in active_rows {
        let kind_ok =
            kinds.is_empty() || kinds.iter().any(|kind| kind.as_str() == line.kind.as_str());
        if !kind_ok {
            continue;
        }
        let covered_by_digest = match &digest_row_ids {
            Some(covered) => covered.contains(&line.id),
            None => consolidated_at.is_some(),
        };
        kind_ok_rows.push((line, covered_by_digest));
    }
    let non_covered_kind_ok = kind_ok_rows
        .iter()
        .filter(|(_, covered_by_digest)| !covered_by_digest)
        .count() as i64;
    let suppress_covered = has_valid_digest && limit > 0 && non_covered_kind_ok < limit;
    let mut candidates: Vec<MemoryLine> = kind_ok_rows
        .into_iter()
        .filter(|(_, covered_by_digest)| !suppress_covered || !*covered_by_digest)
        .map(|(line, _)| line)
        .collect();
    candidates.sort_by(|left, right| {
        right
            .created_at
            .cmp(&left.created_at)
            .then_with(|| right.id.cmp(&left.id))
    });
    candidates.truncate((limit + 1) as usize);

    let mut selected: Vec<MemoryLine> = Vec::new();
    let mut entries: Vec<Value> = Vec::new();
    let mut emitted_ids: Vec<Uuid> = Vec::new();
    for (index, row) in candidates.into_iter().enumerate() {
        let budget = json!({
            "unit": "rows",
            "limit": selector.limit,
            "used": selected.len() as i64,
        });
        emitted_ids.push(row.id);
        if index as i64 >= limit {
            entries.push(json!({
                "kind": "memory",
                "id": row.id,
                "memory_kind": row.kind.as_str(),
                "decision": "truncated",
                "code": "memory_limit",
                "reason": "memory_limit",
                "budget": budget,
            }));
            continue;
        }
        entries.push(json!({
            "kind": "memory",
            "id": row.id,
            "memory_kind": row.kind.as_str(),
            "decision": "included",
            "code": "selected",
            "reason": "selected",
            "budget": budget,
        }));
        selected.push(row);
    }
    selected.sort_by_key(|line| (line.created_at, line.id));

    // Query B — a bounded, newest-first window that explains why recent rows were not
    // selected (excluded, superseded, expired, not yet valid, filtered by kind). Consolidated
    // rows and rows simply past the limit are historical residue: they are not emitted one by
    // one, they roll into the one history_cap entry below. It runs immediately after the
    // snapshot as a separate statement under READ COMMITTED, so these explanations are
    // best-effort: a concurrent exclusion/supersession/expiry between the two reads may change
    // an explanation without changing what was selected from the snapshot.
    let history_sql = format!(
        "SELECT m.id, m.kind, ex.reason AS exclusion_reason,
                EXISTS (
                    SELECT 1 FROM work_package_memory s
                     WHERE s.tenant_id = m.tenant_id AND s.supersedes_id = m.id
                ) AS superseded,
                COALESCE(m.valid_until <= $3, false) AS expired,
                COALESCE(m.valid_from > $3, false) AS not_yet_valid,
                (cardinality($4::text[]) = 0 OR m.kind = ANY($4::text[])) AS kind_ok
           FROM work_package_memory m
           LEFT JOIN LATERAL (
                 SELECT e.reason
                   FROM memory_record_exclusion e
                  WHERE e.tenant_id = m.tenant_id
                    AND e.record_kind = 'work_package_memory'
                    AND e.record_id = m.id
                  ORDER BY e.excluded_at DESC, e.id DESC
                  LIMIT 1
           ) ex ON true
          WHERE m.tenant_id = $1 AND m.card_id = $2 AND m.kind <> 'digest'
          ORDER BY m.created_at DESC, m.id DESC
          LIMIT $5"
    );
    let history: Vec<ManifestHistoryRow> = sqlx::query_as(sqlx::AssertSqlSafe(history_sql))
        .bind(tenant.as_uuid())
        .bind(card_id)
        .bind(as_of)
        .bind(&kinds)
        .bind(PROMPT_HISTORY_WINDOW)
        .fetch_all(&mut *conn)
        .await?;
    for row in history {
        if emitted_ids.contains(&row.id) {
            continue;
        }
        let kind = MemoryKind::parse(&row.kind)
            .ok_or_else(|| MemoryStoreError::UnknownKind(row.kind.clone()))?;
        let decision = if let Some(reason) = row.exclusion_reason {
            Some(("excluded", "excluded_from_recall", reason))
        } else if row.superseded {
            Some(("excluded", "superseded", "superseded".to_owned()))
        } else if row.expired {
            Some(("excluded", "expired", "expired".to_owned()))
        } else if row.not_yet_valid {
            Some(("excluded", "not_yet_valid", "not_yet_valid".to_owned()))
        } else if !row.kind_ok {
            Some(("excluded", "kind_filter", "kind_filter".to_owned()))
        } else {
            // Active beyond the limit, or historical consolidated residue: the history_cap
            // entry accounts for it without one manifest entry per row.
            None
        };
        let Some((decision, code, reason)) = decision else {
            continue;
        };
        entries.push(json!({
            "kind": "memory",
            "id": row.id,
            "memory_kind": kind.as_str(),
            "decision": decision,
            "code": code,
            "reason": reason,
            "budget": {
                "unit": "rows",
                "limit": PROMPT_HISTORY_WINDOW,
                "used": emitted_ids.len() as i64,
            },
        }));
        emitted_ids.push(row.id);
    }

    let total: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM work_package_memory
          WHERE tenant_id = $1 AND card_id = $2 AND kind <> 'digest'",
    )
    .bind(tenant.as_uuid())
    .bind(card_id)
    .fetch_one(&mut *conn)
    .await?;
    let omitted = (total - emitted_ids.len() as i64).max(0);
    if omitted > 0 {
        entries.push(json!({
            "kind": "memory",
            "decision": "truncated",
            "code": "history_cap",
            "reason": "history_cap",
            "omitted": omitted,
            "budget": {
                "unit": "rows",
                "limit": PROMPT_HISTORY_WINDOW,
                "used": emitted_ids.len() as i64,
            },
        }));
    }

    if let Some(digest) = digest {
        let kind = MemoryKind::parse(&digest.kind)
            .ok_or_else(|| MemoryStoreError::UnknownKind(digest.kind.clone()))?;
        let source = MemorySource::parse(&digest.source)
            .ok_or_else(|| MemoryStoreError::UnknownSource(digest.source.clone()))?;
        let budget = json!({
            "unit": "rows",
            "limit": selector.limit,
            "used": selected.len() as i64,
        });
        let digest_truncated = digest
            .meta
            .get("truncated")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        if !selector.include_digest {
            entries.push(json!({
                "kind": "memory",
                "id": digest.id,
                "memory_kind": kind.as_str(),
                "decision": "excluded",
                "code": "digest_disabled",
                "reason": "digest_disabled",
                "budget": budget,
            }));
        } else if selected.len() as u32 >= selector.limit {
            entries.push(json!({
                "kind": "memory",
                "id": digest.id,
                "memory_kind": kind.as_str(),
                "decision": "truncated",
                "code": "memory_limit",
                "reason": "memory_limit",
                "budget": budget,
            }));
        } else {
            selected.push(MemoryLine {
                id: digest.id,
                kind,
                source,
                body: digest.body,
                created_at: digest.created_at,
            });
            entries.push(json!({
                "kind": "memory",
                "id": digest.id,
                "memory_kind": kind.as_str(),
                "decision": "included",
                "code": "digest",
                "reason": "digest",
                "truncated": digest_truncated,
                "metadata": digest.meta,
                "budget": budget,
            }));
        }
    }

    // A digest candidate that exists but was rejected — missing or differing `content_hash`, or
    // an empty active set — is not a valid digest to disable, so even when `include_digest` is
    // false it is reported as `digest_stale` rather than staying silent about the rejected row.
    if let Some(stale) = stale_digest_candidate {
        let memory_kind = MemoryKind::parse(&stale.kind)
            .map(|kind| kind.as_str())
            .unwrap_or("digest");
        let budget = json!({
            "unit": "rows",
            "limit": selector.limit,
            "used": selected.len() as i64,
        });
        entries.push(json!({
            "kind": "memory",
            "id": stale.id,
            "memory_kind": memory_kind,
            "decision": "excluded",
            "code": "digest_stale",
            "reason": "digest_stale",
            "budget": budget,
        }));
    }

    let eligible_memory = json!({
        "card_id": card_id,
        "kinds": selector.kinds.iter().map(|kind| kind.as_str()).collect::<Vec<_>>(),
        "limit": selector.limit,
        "include_digest": selector.include_digest,
        "include_steps": selector.include_steps,
        "step_limit": selector.step_limit,
    });
    Ok(PromptMemorySelection {
        lines: selected,
        entries,
        eligible_memory,
    })
}

/// The ONE canonical cumulative consolidation selector: every active non-digest row for the
/// card (whether or not an earlier consolidation stamped it), oldest first, as of `as_of`.
///
/// Used by the consolidation job and any rebuild path. Digest rows are excluded because they are
/// derived; superseded, excluded, expired and not-yet-valid rows never enter a new digest.
pub async fn active_for_consolidation_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    as_of: DateTime<Utc>,
) -> Result<Vec<MemoryLine>, MemoryStoreError> {
    let active = active_memory_predicate("$3");
    let sql = format!(
        "SELECT m.id, m.kind, m.source, m.body, m.created_at
           FROM work_package_memory m
          WHERE m.tenant_id = $1 AND m.card_id = $2
            AND m.kind <> 'digest'
            AND {active}
          ORDER BY m.created_at, m.id"
    );
    let rows: Vec<(Uuid, String, String, String, DateTime<Utc>)> =
        sqlx::query_as(sqlx::AssertSqlSafe(sql))
            .bind(tenant.as_uuid())
            .bind(card_id)
            .bind(as_of)
            .fetch_all(&mut *conn)
            .await?;
    rows.into_iter()
        .map(|(id, kind, source, body, created_at)| {
            let kind = MemoryKind::parse(&kind)
                .ok_or_else(|| MemoryStoreError::UnknownKind(kind.clone()))?;
            let source = MemorySource::parse(&source)
                .ok_or_else(|| MemoryStoreError::UnknownSource(source.clone()))?;
            Ok(MemoryLine {
                id,
                kind,
                source,
                body,
                created_at,
            })
        })
        .collect()
}

/// The context a digest's metadata records: the project and the distinct runs/capabilities the
/// active non-digest rows name.
#[derive(Clone, Debug)]
pub struct MemoryContext {
    /// The owning project (derived from the card).
    pub project_id: Uuid,
    /// Distinct runs the rows came from.
    pub run_ids: Vec<Uuid>,
    /// Distinct capabilities the runs executed under.
    pub capability_ids: Vec<Uuid>,
}

/// Resolve the digest metadata for a card in one read, over the same active non-digest rows the
/// canonical cumulative selector digests. The distinct `run_ids` and `capability_ids` are
/// returned in active-row `created_at, id` order (deterministic).
pub async fn context_for_card_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
) -> Result<MemoryContext, MemoryStoreError> {
    let project_id = project_for_card_tx(conn, tenant, card_id).await?;
    let as_of = Utc::now();
    let active = active_memory_predicate("$3");
    let sql = format!(
        "SELECT m.run_id, m.capability_id
           FROM work_package_memory m
          WHERE m.tenant_id = $1 AND m.card_id = $2
            AND m.kind <> 'digest'
            AND {active}
          ORDER BY m.created_at, m.id"
    );
    let rows: Vec<(Option<Uuid>, Option<Uuid>)> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(card_id)
        .bind(as_of)
        .fetch_all(&mut *conn)
        .await?;
    let mut run_ids = Vec::new();
    let mut capability_ids = Vec::new();
    for (run_id, capability_id) in rows {
        if let Some(run_id) = run_id
            && !run_ids.contains(&run_id)
        {
            run_ids.push(run_id);
        }
        if let Some(capability_id) = capability_id
            && !capability_ids.contains(&capability_id)
        {
            capability_ids.push(capability_id);
        }
    }
    Ok(MemoryContext {
        project_id,
        run_ids,
        capability_ids,
    })
}

/// The `source_run` of a digest that was actually ingested into the tenant's strata store, when
/// `meta` (the active digest row's metadata) proves it: the canonical `source_id` for `card_id`,
/// a non-empty `source_run`, and the `content_hash` of the live active rows. Consolidation's
/// no-op check and cold recall's identity use this same predicate, so a digest rebuilt locally
/// without an ingest (`source_run` absent) is never mistaken for a consolidated one.
pub fn ingested_digest_source_run(
    meta: &Value,
    card_id: Uuid,
    content_hash: &str,
) -> Option<String> {
    let source_id = digest_source_id(card_id);
    if meta.get("source_id").and_then(Value::as_str) != Some(source_id.as_str()) {
        return None;
    }
    let source_run = meta
        .get("source_run")
        .and_then(Value::as_str)
        .filter(|run| !run.is_empty())?;
    if meta.get("content_hash").and_then(Value::as_str) != Some(content_hash) {
        return None;
    }
    Some(source_run.to_owned())
}

/// The `content_hash` recorded by the newest active leaf digest row for a card, when one exists.
/// The selected digest is the newest leaf (a digest no row supersedes, see
/// `NEWEST_DIGEST_SUBQUERY`); if that leaf is inactive (excluded, expired, retired or
/// otherwise) this returns `None`, never an older legacy digest. The consolidation job compares
/// its freshly built digest hash with this to make an unchanged rebuild a no-op.
pub async fn latest_digest_content_hash_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    as_of: DateTime<Utc>,
) -> Result<Option<String>, MemoryStoreError> {
    let active = active_memory_predicate("$3");
    let sql = format!(
        "SELECT NULLIF(m.meta->>'content_hash', '')
           FROM {NEWEST_DIGEST_SUBQUERY} m
          WHERE {active}"
    );
    let hash: Option<Option<String>> = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(card_id)
        .bind(as_of)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(hash.flatten())
}

/// The metadata object of the newest active leaf digest row for a card, when one exists. The
/// selected digest is the newest leaf (a digest no row supersedes, see
/// `NEWEST_DIGEST_SUBQUERY`); if that leaf is inactive, returns `None`, never an older legacy
/// digest.
pub async fn latest_digest_meta_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    as_of: DateTime<Utc>,
) -> Result<Option<Value>, MemoryStoreError> {
    let active = active_memory_predicate("$3");
    let sql = format!(
        "SELECT m.meta
           FROM {NEWEST_DIGEST_SUBQUERY} m
          WHERE {active}"
    );
    let meta: Option<Value> = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(card_id)
        .bind(as_of)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(meta)
}

/// Retire the card's active digest when the active memory set is empty.
///
/// `digest(card, &[])` refuses an empty set, so instead of inventing a rendered digest this
/// writes an empty-state marker digest row that supersedes the active digest and is born ended
/// (`valid_until = valid_from`): the shared active-memory predicate selects neither the old
/// digest nor the marker for the prompt or cold recall. Returns the marker row id when an active
/// digest was retired, or `None` when the card already had no active digest.
pub async fn retire_active_digest_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    as_of: DateTime<Utc>,
) -> Result<Option<Uuid>, MemoryStoreError> {
    let Some(active_id) = latest_digest_id_tx(&mut *conn, tenant, card_id, as_of).await? else {
        return Ok(None);
    };
    let project_id = project_for_card_tx(&mut *conn, tenant, card_id).await?;
    let now = Utc::now();
    let body = format!("{DIGEST_HEADER_PREFIX}{card_id}");
    let meta = json!({
        "empty": true,
        "row_ids": [],
        "last_row_id": null,
        "truncated": false,
        "rows_offered": 0,
        "rows_kept": 0,
        "dropped_row_ids": [],
        "content_hash": null,
    });
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO work_package_memory
             (tenant_id, project_id, card_id, kind, source, body, consolidated_at, valid_from,
              valid_until, supersedes_id, supersedes_reason, meta, created_at)
         VALUES ($1, $2, $3, 'digest', 'system', $4, $5, $5, $5, $6, 'no active memory', $7,
                 $5)
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .bind(card_id)
    .bind(&body)
    .bind(now)
    .bind(active_id)
    .bind(&meta)
    .fetch_one(&mut *conn)
    .await?;
    Ok(Some(id))
}

/// Write the derived digest row and stamp the rendered rows it covers, in one transaction.
///
/// The new digest supersedes the previous digest row (`supersedes_id`), so only the newest
/// digest satisfies the active-memory predicate. Previously stamped rows keep their original
/// `consolidated_at`; newly rendered rows are stamped with the same `written_at` instant as the
/// digest row's `created_at`/`valid_from`/`consolidated_at` — every row a digest rendered is
/// stamped, and a rebuild that renders the same rows changes no stamp.
pub async fn write_digest_with_provenance_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    digest: &Digest,
    source_id: Option<&str>,
    source_run: Option<&str>,
) -> Result<Uuid, MemoryStoreError> {
    let project_id = project_for_card_tx(conn, tenant, card_id).await?;
    // Supersede the current LEAF digest, not whichever digest happens to carry the latest
    // `created_at` (a slower transaction can carry an earlier timestamp than the digest it
    // supersedes). Legacy rows are all leaves, so the newest legacy row is still chosen.
    let previous_digest: Option<Uuid> = sqlx::query_scalar(
        "SELECT w.id
           FROM work_package_memory w
          WHERE w.tenant_id = $1 AND w.card_id = $2 AND w.kind = 'digest'
            AND NOT EXISTS (
                  SELECT 1 FROM work_package_memory s
                   WHERE s.tenant_id = w.tenant_id
                     AND s.supersedes_id = w.id)
          ORDER BY w.created_at DESC, w.id DESC
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(card_id)
    .fetch_optional(&mut *conn)
    .await?;

    let mut meta = json!({
        "row_ids": digest.row_ids,
        "last_row_id": digest.last_row_id,
        "truncated": digest.truncated,
        "rows_offered": digest.rows_offered,
        "rows_kept": digest.rows_kept,
        "dropped_row_ids": digest.dropped_row_ids,
        "content_hash": digest.content_hash,
    });
    if let Some(source_id) = source_id {
        meta["source_id"] = json!(source_id);
    }
    if let Some(source_run) = source_run {
        meta["source_run"] = json!(source_run);
    }
    // Stamp every timestamp at the actual write, not at transaction start (`now()`): a
    // transaction that waited on the consolidation lock would otherwise write an earlier digest
    // timestamp than the digest it supersedes. One `written_at` instant feeds the digest row's
    // `consolidated_at`, `valid_from` and `created_at`, and the stamping UPDATE below, so the
    // digest row and the rows it newly stamps agree.
    let written_at = Utc::now();
    let sql = format!(
        "INSERT INTO work_package_memory
             (tenant_id, project_id, card_id, kind, source, body, consolidated_at, valid_from,
              supersedes_id, meta, created_at)
         VALUES ($1, $2, $3, 'digest', 'system', $4, $5, $5, $6, $7, $8)
         RETURNING {COLUMNS}"
    );
    let row: MemoryRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(project_id)
        .bind(card_id)
        .bind(&digest.body)
        .bind(written_at)
        .bind(previous_digest)
        .bind(&meta)
        .bind(written_at)
        .fetch_one(&mut *conn)
        .await?;

    // Only the rendered rows are stamped: a row dropped by the extreme fallback is not stamped by
    // this write, and its earlier stamp, if any, is kept (the COALESCE only fills gaps; nothing is
    // cleared). A dropped row therefore stays active and un-stamped when it was never stamped, is
    // offered again by the next consolidation and may be dropped again until the active set fits;
    // a row stamped by an earlier consolidation keeps its original timestamp. Prompt selection
    // suppresses only rows in the digest's `meta.row_ids`, so a previously stamped dropped row is
    // still surfaced as a hot row rather than lost.
    sqlx::query(
        "UPDATE work_package_memory
            SET consolidated_at = COALESCE(consolidated_at, $4::timestamptz)
          WHERE tenant_id = $1 AND card_id = $2
            AND kind <> 'digest'
            AND id = ANY($3)",
    )
    .bind(tenant.as_uuid())
    .bind(card_id)
    .bind(&digest.row_ids)
    .bind(written_at)
    .execute(&mut *conn)
    .await?;

    Ok(row.id)
}

/// Take the transaction-scoped advisory lock that serialises consolidation/rebuild for one
/// `(tenant, card)`. The lock is released when the transaction ends.
pub async fn lock_memory_consolidation_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
) -> Result<(), MemoryStoreError> {
    let key = format!(
        "conveyor:memory.consolidate:{}:{}",
        tenant.as_uuid(),
        card_id
    );
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(key)
        .execute(&mut *conn)
        .await?;
    Ok(())
}

/// Take the transaction-scoped advisory lock that serialises first-use memory-store creation
/// for one tenant.
pub async fn lock_memory_store_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<(), MemoryStoreError> {
    let key = format!("conveyor:memory.store:{}", tenant.as_uuid());
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(key)
        .execute(&mut *conn)
        .await?;
    Ok(())
}

/// The tenant's recorded memory store id, when one has been resolved.
pub async fn tenant_memory_store_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Option<Uuid>, MemoryStoreError> {
    let store: Option<Uuid> =
        sqlx::query_scalar("SELECT store_id FROM tenant_memory_store WHERE tenant_id = $1")
            .bind(tenant.as_uuid())
            .fetch_optional(&mut *conn)
            .await?;
    Ok(store)
}

/// Record (or re-record) the tenant's memory store id idempotently.
pub async fn set_tenant_memory_store_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    store_id: Uuid,
) -> Result<Uuid, MemoryStoreError> {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO tenant_memory_store (tenant_id, store_id) VALUES ($1, $2)
         ON CONFLICT (tenant_id) DO UPDATE SET store_id = EXCLUDED.store_id
         RETURNING store_id",
    )
    .bind(tenant.as_uuid())
    .bind(store_id)
    .fetch_one(&mut *conn)
    .await?;
    Ok(id)
}

/// The newest active leaf digest row id for a card, when one exists. The selected digest is the
/// newest leaf (a digest no row supersedes, see `NEWEST_DIGEST_SUBQUERY`); if that leaf is
/// inactive, returns `None`, never an older legacy digest.
pub async fn latest_digest_id_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    as_of: DateTime<Utc>,
) -> Result<Option<Uuid>, MemoryStoreError> {
    let active = active_memory_predicate("$3");
    let sql = format!(
        "SELECT m.id
           FROM {NEWEST_DIGEST_SUBQUERY} m
          WHERE {active}"
    );
    let id: Option<Uuid> = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(card_id)
        .bind(as_of)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(id)
}

/// Enqueue one `memory.consolidate` job for a card, keyed by the card and the trigger row/run so
/// a new trigger arriving while a previous job is in flight is not swallowed. The payload
/// carries the consolidation identity so a retry reuses the same `source_run`.
pub async fn enqueue_consolidation_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    trigger_id: Uuid,
    run_id: Option<Uuid>,
) -> Result<Option<Uuid>, sqlx::Error> {
    let consolidation_id = Uuid::now_v7();
    let source_run = conveyor_domain::memory::digest_source_run(consolidation_id);
    let dedupe_key = format!("memory.consolidate:{card_id}:{trigger_id}");
    let payload = json!({
        "card_id": card_id,
        "run_id": run_id,
        "trigger_id": trigger_id,
        "consolidation_id": consolidation_id,
        "source_run": source_run,
    });
    crate::jobs::enqueue_tx(
        conn,
        tenant,
        "memory.consolidate",
        &dedupe_key,
        payload,
        None,
        5,
    )
    .await
}

/// Write a digest row without a caller-supplied `source_run` (tests and pure store callers).
/// `source_id` is always derived from the card, as the consolidation job does.
#[doc(hidden)]
pub async fn write_digest_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    digest: &Digest,
) -> Result<Uuid, MemoryStoreError> {
    let source_id = conveyor_domain::memory::digest_source_id(card_id);
    write_digest_with_provenance_tx(conn, tenant, card_id, digest, Some(&source_id), None).await
}
