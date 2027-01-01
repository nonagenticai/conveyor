#![forbid(unsafe_code)]
//! T8 — organisational memory: the lesson lifecycle (SPEC_V2 §7.6, §10.3, §10.4, §12 T8, D36;
//! issue #79).
//!
//! T10's 0056 owns the `lesson` row itself (a retro's proposal). This module owns the lifecycle
//! that turns a proposal into doctrine, and three invariants are implemented here rather than
//! left to the action layer:
//!
//! 1. **Independence is resolved, never claimed.** [`resolve_evidence_tx`] resolves every ref to
//!    a live row of its own kind in the caller's tenant; the independent count is the number of
//!    distinct `kind:id` anchors, so two refs to one card (or one run) are one reference.
//! 2. **A single reference is refused by the database too.** `0069_lesson_lifecycle.sql` carries
//!    `CHECK (independent_count <> 1)`. [`insert_tx`] stores the count the action measured and
//!    never invents one; a direct INSERT with one ref fails at the table.
//! 3. **Promotion creates a draft, never a live pack.** [`promote_tx`] inserts a
//!    `governed_asset(kind = 'lesson_source', status = 'draft')` and records its id on the
//!    lesson. It writes no `capability_knowledge` pin, no `inference_call` and no embedding —
//!    the conveyor hosts neither (§7.6, last rule).
//!
//! A rejection is durable: [`find_by_fingerprint_tx`] gives the action the rejected row, and
//! only a new independent anchor reopens it ([`reopen_rejected_tx`]); a reopened `execution`
//! lesson becomes a `propose` proposal.
//!
//! An execution lesson ([`record_execution_tx`]) is recorded with zero evidence refs: the failed
//! run is provenance, not an independent reference, so it can never be approved or promoted with
//! fewer than two independent refs (a person may still reject it). A human `lessons.propose` for
//! the same statement adopts that
//! row ([`adopt_execution_lesson_tx`]): the proposal attaches its independent evidence and the
//! row becomes an ordinary `propose` proposal that is reviewable and promotable. A duplicate
//! proposal for a statement that is already proposed or promoted still conflicts.
//!
//! Every function is `_tx`: the caller has opened the tenant-scoped transaction (CONTRACT §7).

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, PgConnection};
use uuid::Uuid;

/// The reference kinds this build can verify. `incident` resolves to a T7 incident card — a
/// card of the catalogue type `incident` (§9.2; §10.3 adds no incident table); a reference this
/// build cannot resolve is refused rather than stored unverified.
pub const EVIDENCE_KINDS: [&str; 3] = ["card", "run", "incident"];

/// The lesson states a list filter may name (the 0056 CHECK, verbatim).
pub const LESSON_STATES: [&str; 4] = ["proposed", "reviewed", "promoted", "rejected"];

/// The tenant column every row here carries.
const COLUMNS: &str = "id, tenant_id, programme_id, cadence_id, finding_key, statement, \
                       evidence, independent_count, state, source, meta, proposer_id, \
                       proposer_kind, reviewed_by, reviewed_at, review_note, promoted_asset_id, \
                       promoted_at, fingerprint, version, created_at, updated_at";

/// One evidence reference as the caller named it.
#[derive(Clone, Debug)]
pub struct EvidenceRef {
    /// `card`, `run` or `incident` (an incident card of the catalogue type `incident`).
    pub kind: String,
    /// The referenced row.
    pub id: Uuid,
}

/// A verified evidence reference and the identity the independence count uses.
#[derive(Clone, Debug)]
pub struct ResolvedEvidence {
    /// The resolved kind.
    pub kind: String,
    /// The resolved row id.
    pub id: Uuid,
    /// `kind:id` — the distinct identity, never a payload-supplied claim. An `incident`
    /// reference anchors to its card identity (`card:<id>`), so a card cited as `card` and as
    /// `incident` is one referenced object.
    pub anchor: String,
}

/// One `lesson` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct LessonRow {
    /// Row id.
    pub id: Uuid,
    /// The tenant.
    pub tenant_id: Uuid,
    /// The programme the lesson belongs to, when it came from a programme cadence.
    pub programme_id: Option<Uuid>,
    /// The cadence the retro was held under, when any.
    pub cadence_id: Option<Uuid>,
    /// The retro finding key, when any.
    pub finding_key: String,
    /// The lesson's statement.
    pub statement: String,
    /// The evidence refs, as stored.
    pub evidence: Value,
    /// Distinct independent refs. The DB refuses exactly 1.
    pub independent_count: i32,
    /// `proposed | reviewed | promoted | rejected`.
    pub state: String,
    /// `retro | propose | execution`.
    pub source: String,
    /// Free-form metadata.
    pub meta: Value,
    /// Who proposed it, when a principal is known.
    pub proposer_id: Option<Uuid>,
    /// `user | agent | service` of the proposer.
    pub proposer_kind: Option<String>,
    /// The person who reviewed it.
    pub reviewed_by: Option<Uuid>,
    /// When the review decision was recorded.
    pub reviewed_at: Option<DateTime<Utc>>,
    /// The reviewer's note.
    pub review_note: Option<String>,
    /// The governed-asset source draft promotion produced.
    pub promoted_asset_id: Option<Uuid>,
    /// When promotion happened.
    pub promoted_at: Option<DateTime<Utc>>,
    /// The statement hash that identifies a re-proposal.
    pub fingerprint: Option<String>,
    /// The row version.
    pub version: i64,
    /// When it was first recorded.
    pub created_at: DateTime<Utc>,
    /// When it last changed.
    pub updated_at: DateTime<Utc>,
}

/// The fields a T8 proposal writes.
pub struct NewLesson {
    /// Optional programme context.
    pub programme_id: Option<Uuid>,
    /// Optional cadence context.
    pub cadence_id: Option<Uuid>,
    /// Optional retro finding key.
    pub finding_key: String,
    /// The statement.
    pub statement: String,
    /// The verified refs.
    pub evidence: Vec<ResolvedEvidence>,
    /// The distinct count the action measured.
    pub independent_count: i32,
    /// `propose`.
    pub source: String,
    /// The statement hash.
    pub fingerprint: Option<String>,
    /// The proposer.
    pub proposer_id: Option<Uuid>,
    /// The proposer's principal kind.
    pub proposer_kind: Option<String>,
    /// Free-form metadata.
    pub meta: Value,
}

/// One run row read by [`record_execution_tx`]: status, parent, card, project, error class and
/// error message.
type ExecutionLessonRunRow = (
    String,
    Option<Uuid>,
    Option<Uuid>,
    Uuid,
    Option<String>,
    Option<String>,
);

/// The provenance a failed-run lesson records. The run is the origin, not yet an independent
/// evidence reference — a bad run alone never reaches doctrine.
pub struct NewExecutionLesson {
    /// The failed run.
    pub run_id: Uuid,
    /// Its card, when it has one.
    pub card_id: Option<Uuid>,
    /// Optional programme context.
    pub programme_id: Option<Uuid>,
    /// The lesson's statement.
    pub statement: String,
    /// The principal that recorded it.
    pub recorded_by: Option<Uuid>,
    /// That principal's kind.
    pub proposer_kind: Option<String>,
    /// Free-form metadata.
    pub meta: Value,
}

/// What the lesson store refuses.
#[derive(Debug, thiserror::Error)]
pub enum LessonStoreError {
    /// No such lesson in this tenant.
    #[error("lesson {0} does not exist in this tenant")]
    NotFound(Uuid),
    /// A reference did not resolve in this tenant.
    #[error("the {kind} evidence reference {id} does not exist in this tenant")]
    EvidenceUnknown {
        /// The claimed kind.
        kind: String,
        /// The claimed id.
        id: Uuid,
    },
    /// A reference kind this build cannot verify.
    #[error("evidence kind {0:?} cannot be verified by this build; use card, run or incident")]
    EvidenceKindUnsupported(String),
    /// Fewer than two independent refs.
    #[error("a lesson needs at least two independent evidence references; counted {0}")]
    EvidenceInsufficient(i32),
    /// The same statement is already proposed/reviewed/promoted.
    #[error("lesson {id} already holds this statement in state {state}")]
    FingerprintTaken {
        /// The existing row.
        id: Uuid,
        /// Its state.
        state: String,
    },
    /// Another lesson in the same cadence already holds this finding key.
    #[error("the cadence already has a lesson for finding key {finding_key:?}")]
    FindingKeyTaken {
        /// The cadence the duplicate belongs to, when the row carries one.
        cadence_id: Option<Uuid>,
        /// The non-blank key that collided.
        finding_key: String,
    },
    /// The lesson is excluded from recall; it cannot be reviewed, promoted or re-proposed.
    #[error("lesson {0} is excluded from recall")]
    Excluded(Uuid),
    /// An execution lesson can only be recorded for a terminal-failed run.
    #[error("run {id} is {status}, not failed")]
    RunNotFailed {
        /// The run.
        id: Uuid,
        /// Its stored status.
        status: String,
    },
    /// A child run's failure belongs to its root run's lesson.
    #[error("run {0} is a child run; execution lessons are recorded for root runs")]
    RunNotRoot(Uuid),
    /// The same statement was rejected and carries no new independent ref.
    #[error("lesson {0} was rejected; only a new independent evidence reference reopens it")]
    RejectedWithoutNewEvidence(Uuid),
    /// The lesson is not in a state the operation accepts.
    #[error("lesson {id} is {state}, not {expected}")]
    IllegalState {
        /// The row.
        id: Uuid,
        /// Its current state.
        state: String,
        /// What the operation required.
        expected: String,
    },
    /// The proposal names a programme that is not in this tenant.
    #[error("programme {0} does not exist in this tenant")]
    ProgrammeMissing(Uuid),
    /// The proposal names a cadence that is not in this tenant.
    #[error("cadence {0} does not exist in this tenant")]
    CadenceMissing(Uuid),
    /// A systemic lesson named a kata candidate the store refused to open.
    #[error("the lesson's kata candidate was refused")]
    KataCandidate,
    /// The kata candidate's prediction records a noise band no movement can be judged by.
    #[error("the lesson's kata candidate has an unusable noise band")]
    KataNoiseBand,
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

/// The distinct independent anchors in a stored evidence array.
///
/// `{"kind":"card","id":"…"}` (T8's shape), `{"card_id":"…"}` and `{"run_id":"…"}` (T10's retro
/// shape) all resolve. An `incident` reference anchors to its card identity (`card:<id>`): a T7
/// incident is a card of the catalogue type `incident` (§9.2, §10.3), so a card cited as `card`
/// and as `incident` is one object. A string ref (the retro shape `["retro:note-1", …]`) is
/// anchored by its trimmed value, and any other item by its canonical JSON, so two refs naming
/// one object — wherever they came from — are one anchor. Unrecognised items still count once
/// each.
pub fn independent_anchors(evidence: &Value) -> Vec<String> {
    let mut anchors: Vec<String> = Vec::new();
    let items = evidence.as_array().map(Vec::as_slice).unwrap_or_default();
    for item in items {
        let anchor = match item.as_object() {
            Some(object) => {
                if let (Some(kind), Some(id)) = (
                    object.get("kind").and_then(Value::as_str),
                    object.get("id").and_then(Value::as_str),
                ) {
                    let kind = kind.trim().to_ascii_lowercase();
                    let prefix = match kind.as_str() {
                        "incident" => "card",
                        _ => kind.as_str(),
                    };
                    format!("{prefix}:{}", canonical_anchor_id(id))
                } else {
                    let named = ["card_id", "run_id", "incident_id"]
                        .into_iter()
                        .find_map(|key| {
                            object.get(key).map(|value| {
                                let rendered = value
                                    .as_str()
                                    .map(canonical_anchor_id)
                                    .unwrap_or_else(|| value.to_string());
                                let prefix = match key {
                                    "incident_id" => "card",
                                    other => other.trim_end_matches("_id"),
                                };
                                format!("{prefix}:{rendered}")
                            })
                        });
                    named.unwrap_or_else(|| format!("json:{}", item))
                }
            }
            None => match item {
                Value::String(text) => format!("ref:{}", text.trim()),
                other => format!("value:{other}"),
            },
        };
        if !anchors.contains(&anchor) {
            anchors.push(anchor);
        }
    }
    anchors
}

/// Canonicalise an anchor id: trim it and, when it parses as a UUID, use the lowercase
/// hyphenated form so differently spelled UUIDs (case, hyphenless, padded) name one object.
fn canonical_anchor_id(raw: &str) -> String {
    let trimmed = raw.trim();
    match Uuid::parse_str(trimmed) {
        Ok(uuid) => uuid.to_string(),
        Err(_) => trimmed.to_owned(),
    }
}

/// The statement hash that identifies a lesson across the lifecycle (T8's fingerprint).
///
/// Kept in the store so the action layer, the retro spine and the execution recorder all
/// compute the same `lesson:v1` digest for the same trimmed statement.
pub fn statement_fingerprint(statement: &str) -> String {
    use sha2::{Digest, Sha256};
    let digest = Sha256::digest(format!("lesson:v1\0{}", statement.trim()).as_bytes());
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Whether a lesson has been excluded from recall through `memory_record_exclusion`.
pub async fn is_excluded_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<bool, LessonStoreError> {
    let excluded: bool = sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1
               FROM memory_record_exclusion
              WHERE tenant_id = $1 AND record_kind = 'lesson' AND record_id = $2
         )",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .fetch_one(&mut *conn)
    .await?;
    Ok(excluded)
}

/// The independent count of a stored evidence array, capped at `i32::MAX`.
pub fn independent_count(evidence: &Value) -> i32 {
    i32::try_from(independent_anchors(evidence).len()).unwrap_or(i32::MAX)
}

/// The evidence array a resolved proposal stores: one object per distinct ref.
pub fn evidence_json(evidence: &[ResolvedEvidence]) -> Value {
    Value::Array(
        evidence
            .iter()
            .map(|reference| json!({"kind": reference.kind, "id": reference.id}))
            .collect(),
    )
}

/// Resolve every claimed ref to a live row of its own kind in this tenant.
///
/// A claimed `kind` is never trusted as the identity: the query is per kind, and a missing row
/// refuses the whole proposal. `incident` resolves only to a card of the catalogue type
/// `incident` in this tenant — T7's incident is a card, not a table (§9.2, §10.3), so an
/// unknown, non-incident or another tenant's card is refused as `EvidenceUnknown`. Duplicate
/// `(kind, id)` pairs — and a card cited both as `card` and as `incident` — collapse to one.
pub async fn resolve_evidence_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    refs: &[EvidenceRef],
) -> Result<Vec<ResolvedEvidence>, LessonStoreError> {
    let mut resolved: Vec<ResolvedEvidence> = Vec::new();
    for reference in refs {
        let kind = reference.kind.trim().to_ascii_lowercase();
        let found: Option<Uuid> = match kind.as_str() {
            "card" => {
                sqlx::query_scalar("SELECT id FROM card WHERE tenant_id = $1 AND id = $2")
                    .bind(tenant.as_uuid())
                    .bind(reference.id)
                    .fetch_optional(&mut *conn)
                    .await?
            }
            "run" => {
                sqlx::query_scalar("SELECT id FROM run WHERE tenant_id = $1 AND id = $2")
                    .bind(tenant.as_uuid())
                    .bind(reference.id)
                    .fetch_optional(&mut *conn)
                    .await?
            }
            "incident" => {
                sqlx::query_scalar(
                    "SELECT c.id
                       FROM card c
                       JOIN card_type ct
                         ON ct.tenant_id = c.tenant_id AND ct.id = c.card_type_id
                      WHERE c.tenant_id = $1 AND c.id = $2 AND ct.code = 'incident'",
                )
                .bind(tenant.as_uuid())
                .bind(reference.id)
                .fetch_optional(&mut *conn)
                .await?
            }
            other => return Err(LessonStoreError::EvidenceKindUnsupported(other.to_owned())),
        };
        let Some(id) = found else {
            return Err(LessonStoreError::EvidenceUnknown {
                kind,
                id: reference.id,
            });
        };
        let anchor = if kind == "incident" {
            format!("card:{id}")
        } else {
            format!("{kind}:{id}")
        };
        if resolved.iter().any(|existing| existing.anchor == anchor) {
            continue;
        }
        resolved.push(ResolvedEvidence { kind, id, anchor });
    }
    Ok(resolved)
}

/// Whether a programme resolves in this tenant.
pub async fn programme_exists_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<bool, LessonStoreError> {
    let found: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM programme WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(id)
            .fetch_optional(&mut *conn)
            .await?;
    Ok(found.is_some())
}

/// Whether a cadence resolves in this tenant.
pub async fn cadence_exists_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<bool, LessonStoreError> {
    let found: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM programme_cadence WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(id)
            .fetch_optional(&mut *conn)
            .await?;
    Ok(found.is_some())
}

/// One lesson in this tenant.
pub async fn get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<LessonRow, LessonStoreError> {
    let sql = format!("SELECT {COLUMNS} FROM lesson WHERE tenant_id = $1 AND id = $2");
    let row = sqlx::query_as::<_, LessonRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    row.ok_or(LessonStoreError::NotFound(id))
}

/// One page of lessons, newest first, optionally filtered by state.
///
/// An excluded lesson is omitted: `memory_record_exclusion` keeps the history but takes the
/// row out of the lesson reads exactly as it takes it out of recall.
pub async fn list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    state: Option<&str>,
    cursor: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
) -> Result<Vec<LessonRow>, LessonStoreError> {
    let sql = format!(
        "SELECT {COLUMNS}
           FROM lesson
          WHERE tenant_id = $1
            AND ($2::text IS NULL OR state = $2)
            AND NOT EXISTS (
                SELECT 1
                  FROM memory_record_exclusion exclusion
                 WHERE exclusion.tenant_id = lesson.tenant_id
                   AND exclusion.record_kind = 'lesson'
                   AND exclusion.record_id = lesson.id
            )
            AND ($3::timestamptz IS NULL OR (created_at, id) < ($3, $4))
          ORDER BY created_at DESC, id DESC
          LIMIT $5"
    );
    let rows = sqlx::query_as::<_, LessonRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(state)
        .bind(cursor.map(|c| c.0))
        .bind(cursor.map(|c| c.1))
        .bind(limit)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

/// The lesson carrying this statement hash among the reviewable proposal sources
/// (`propose`/`retro`), when one exists.
///
/// An `execution` row is deliberately excluded here: it starts with zero refs and is not yet a
/// proposal a person made. `lessons.propose` reads it through
/// [`find_any_by_fingerprint_tx`] and adopts it with [`adopt_execution_lesson_tx`] when the
/// statement matches.
pub async fn find_by_fingerprint_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    fingerprint: &str,
    statement: &str,
) -> Result<Option<LessonRow>, LessonStoreError> {
    let sql = format!(
        "SELECT {COLUMNS} FROM lesson \
          WHERE tenant_id = $1 \
            AND (fingerprint = $2 \
                 OR (fingerprint IS NULL AND btrim(statement) = $3)) \
            AND source IN ('propose', 'retro') \
          ORDER BY CASE WHEN fingerprint = $2 THEN 0 ELSE 1 END, created_at ASC, id ASC \
          LIMIT 1"
    );
    let row = sqlx::query_as::<_, LessonRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(fingerprint)
        .bind(statement.trim())
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}

/// The lesson carrying this statement hash, whatever its `source`.
///
/// The unique index `uq_lesson_fingerprint` spans every source; the execution recorder uses
/// this read to return the existing row when a failed run repeats a statement.
pub async fn find_any_by_fingerprint_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    fingerprint: &str,
    statement: &str,
) -> Result<Option<LessonRow>, LessonStoreError> {
    let sql = format!(
        "SELECT {COLUMNS} FROM lesson \
          WHERE tenant_id = $1 \
            AND (fingerprint = $2 \
                 OR (fingerprint IS NULL AND btrim(statement) = $3)) \
          ORDER BY CASE WHEN fingerprint = $2 THEN 0 ELSE 1 END, created_at ASC, id ASC \
          LIMIT 1"
    );
    let row = sqlx::query_as::<_, LessonRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(fingerprint)
        .bind(statement.trim())
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}

/// The constraint (or standalone unique index) a database error named.
fn constraint_of(error: &sqlx::Error) -> Option<String> {
    error
        .as_database_error()
        .and_then(|database| database.constraint())
        .map(str::to_owned)
}

/// Insert a proposal. The table's `independent_count <> 1` CHECK is the backstop: a caller that
/// tries to store a single-ref lesson gets a database error, never a row.
pub async fn insert_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: NewLesson,
) -> Result<LessonRow, LessonStoreError> {
    let evidence = evidence_json(&new.evidence);
    let finding_key = new.finding_key.trim().to_owned();
    let cadence_id = new.cadence_id;
    let fingerprint = new.fingerprint.clone();
    let statement = new.statement.trim();
    let sql = format!(
        "INSERT INTO lesson \
             (tenant_id, programme_id, cadence_id, finding_key, statement, evidence, \
              independent_count, state, source, meta, fingerprint, proposer_id, proposer_kind) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, 'proposed', $8, $9, $10, $11, $12) \
         RETURNING {COLUMNS}"
    );
    // A failed INSERT aborts the enclosing PostgreSQL transaction (25P02), so the duplicate
    // lookup after a unique violation must run after rolling back only this statement. The
    // savepoint keeps the caller's transaction alive and the typed conflict error reachable on
    // the race path the action's pre-check cannot cover.
    sqlx::query("SAVEPOINT lesson_insert")
        .execute(&mut *conn)
        .await?;
    let inserted = sqlx::query_as::<_, LessonRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.programme_id)
        .bind(cadence_id)
        .bind(&finding_key)
        .bind(statement)
        .bind(&evidence)
        .bind(new.independent_count)
        .bind(&new.source)
        .bind(&new.meta)
        .bind(&fingerprint)
        .bind(new.proposer_id)
        .bind(&new.proposer_kind)
        .fetch_one(&mut *conn)
        .await;
    let row = match inserted {
        Ok(row) => {
            sqlx::query("RELEASE SAVEPOINT lesson_insert")
                .execute(&mut *conn)
                .await?;
            row
        }
        Err(error) => {
            sqlx::query("ROLLBACK TO SAVEPOINT lesson_insert")
                .execute(&mut *conn)
                .await?;
            sqlx::query("RELEASE SAVEPOINT lesson_insert")
                .execute(&mut *conn)
                .await?;
            match constraint_of(&error).as_deref() {
                Some("uq_lesson_cadence_finding_key") => {
                    return Err(LessonStoreError::FindingKeyTaken {
                        cadence_id,
                        finding_key,
                    });
                }
                Some("uq_lesson_fingerprint") => {
                    if let Some(fingerprint) = fingerprint.as_deref()
                        && let Some(existing) =
                            find_any_by_fingerprint_tx(&mut *conn, tenant, fingerprint, statement)
                                .await?
                    {
                        return Err(LessonStoreError::FingerprintTaken {
                            id: existing.id,
                            state: existing.state,
                        });
                    }
                    return Err(LessonStoreError::Database(error));
                }
                _ => return Err(LessonStoreError::Database(error)),
            }
        }
    };
    open_kata_candidate_tx(&mut *conn, tenant, row, &new.meta).await
}

/// Open the kata candidate a systemic lesson carries (LIFE.13; GAP-2090-12).
///
/// The handover is the lesson's `meta.kata_candidate`: a signature, title, rationale, a
/// `target_ref` object, a pre-registered `prediction` and the `job_binding_id` the kata would
/// run on. When any of those is missing the marker stays the lesson's note and no candidate is
/// emitted; when all are present the store opens exactly one `proposed` candidate through the
/// same writer the retro close uses ([`crate::kata::open_retro_candidate_tx`]). This is the
/// lesson→kata bridge only — measurement stays `kata.open`'s six-Gets flow.
///
/// A prediction without a noise band opens no kata: the lesson keeps the candidate and says why
/// ([`keep_unopened_candidate_tx`]).
pub async fn open_kata_candidate_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    mut lesson: LessonRow,
    meta: &Value,
) -> Result<LessonRow, LessonStoreError> {
    let Some(kata) = meta.get("kata_candidate").filter(|value| value.is_object()) else {
        return Ok(lesson);
    };
    let signature = kata
        .get("signature")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .trim();
    let title = kata
        .get("title")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .trim();
    let rationale = kata
        .get("rationale")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let target_ref = kata.get("target_ref").cloned().unwrap_or(Value::Null);
    let prediction = kata.get("prediction").cloned().unwrap_or(Value::Null);
    let binding_id = kata
        .get("job_binding_id")
        .and_then(Value::as_str)
        .and_then(|raw| Uuid::parse_str(raw).ok());
    let (Some(binding_id), true) = (
        binding_id,
        prediction
            .as_object()
            .is_some_and(|object| !object.is_empty()),
    ) else {
        return Ok(lesson);
    };
    if signature.is_empty() || title.is_empty() || !target_ref.is_object() {
        return Ok(lesson);
    }
    let threshold = prediction.get("threshold").and_then(Value::as_f64);
    let opened = crate::kata::open_retro_candidate_tx(
        &mut *conn,
        tenant,
        signature,
        title,
        rationale,
        &target_ref,
        &prediction,
        binding_id,
        threshold,
    )
    .await
    .map_err(|error| match error {
        crate::kata::KataStoreError::NoiseBandUnusable => LessonStoreError::KataNoiseBand,
        error => {
            tracing::error!(?error, lesson_id = %lesson.id, "open the lesson's kata candidate");
            LessonStoreError::KataCandidate
        }
    })?;
    if opened.is_none() {
        lesson.meta = keep_unopened_candidate_tx(&mut *conn, tenant, lesson.id, binding_id).await?;
    }
    Ok(lesson)
}

/// Record on a lesson's `meta.kata_candidate` that no kata was opened for want of a noise band,
/// with the binding it named, so that a person can open the kata from the lesson. Returns the
/// lesson's new metadata.
pub(crate) async fn keep_unopened_candidate_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    lesson_id: Uuid,
    job_binding_id: Uuid,
) -> Result<Value, sqlx::Error> {
    sqlx::query_scalar(
        "UPDATE lesson
            SET meta = jsonb_set(meta, '{kata_candidate}', (meta->'kata_candidate') || $3)
          WHERE tenant_id = $1 AND id = $2
          RETURNING meta",
    )
    .bind(tenant.as_uuid())
    .bind(lesson_id)
    .bind(json!({
        "job_binding_id": job_binding_id,
        "not_opened": "no kata was opened, because the prediction records no noise band; \
                       measure it on the unchanged version and open the kata with kata.open",
    }))
    .fetch_one(&mut *conn)
    .await
}

/// Reopen a rejected lesson when — and only when — the caller supplies a new independent
/// anchor. The comparison is against the refs the rejected row already held.
///
/// A rejected `execution` lesson becomes a human proposal: its `source` flips to `propose`
/// alongside the state `proposed`. A `propose` or `retro` row keeps its source.
pub async fn reopen_rejected_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    evidence: Value,
    independent_count: i32,
    proposer: Option<(Uuid, String)>,
    meta: Value,
) -> Result<LessonRow, LessonStoreError> {
    let current = get_tx(&mut *conn, tenant, id).await?;
    if current.state != "rejected" {
        return Err(LessonStoreError::IllegalState {
            id,
            state: current.state,
            expected: "rejected".to_owned(),
        });
    }
    let old = independent_anchors(&current.evidence);
    let new: Vec<String> = independent_anchors(&evidence)
        .into_iter()
        .filter(|anchor| !old.iter().any(|existing| existing == anchor))
        .collect();
    if new.is_empty() {
        return Err(LessonStoreError::RejectedWithoutNewEvidence(id));
    }
    // A legacy row may predate the fingerprint column; fill it from the statement so the
    // reopened row joins `uq_lesson_fingerprint`.
    let fingerprint = statement_fingerprint(&current.statement);
    let sql = format!(
        "UPDATE lesson SET \
             state = 'proposed', \
             source = CASE WHEN source = 'execution' THEN 'propose' ELSE source END, \
             evidence = $3, independent_count = $4, proposer_id = $5, \
             proposer_kind = $6, meta = $7, fingerprint = COALESCE(fingerprint, $8), \
             reviewed_by = NULL, reviewed_at = NULL, \
             review_note = NULL, promoted_asset_id = NULL, promoted_at = NULL, \
             version = version + 1, updated_at = now() \
         WHERE tenant_id = $1 AND id = $2 AND state = 'rejected' \
         RETURNING {COLUMNS}"
    );
    let row = sqlx::query_as::<_, LessonRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(&evidence)
        .bind(independent_count)
        .bind(proposer.as_ref().map(|(id, _)| *id))
        .bind(proposer.as_ref().map(|(_, kind)| kind.as_str()))
        .bind(&meta)
        .bind(&fingerprint)
        .fetch_optional(&mut *conn)
        .await?;
    row.ok_or(LessonStoreError::IllegalState {
        id,
        state: "rejected".to_owned(),
        expected: "rejected".to_owned(),
    })
}

/// Adopt a zero-ref execution proposal when a human `lessons.propose` names the same statement.
///
/// The failed-run row carries the statement fingerprint but no evidence refs: the run is
/// provenance, not an independent reference. Adoption merges the refs it already held with the
/// resolved evidence the proposal brings (deduped by anchor), requires at least two independent
/// refs, and turns the row into a `propose` proposal with that evidence, the proposer and the
/// proposal's meta. Its state stays `proposed`, its version bumps, a missing fingerprint is
/// filled from the statement, and an existing fingerprint, cadence and programme are left
/// unchanged. A row that is not an `execution` proposal, is not
/// `proposed`, or already carries independent refs is refused as [`LessonStoreError::IllegalState`].
pub async fn adopt_execution_lesson_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    evidence: &[ResolvedEvidence],
    proposer: Option<(Uuid, String)>,
    meta: Value,
) -> Result<LessonRow, LessonStoreError> {
    let current = get_tx(&mut *conn, tenant, id).await?;
    if current.source != "execution"
        || current.state != "proposed"
        || current.independent_count != 0
    {
        return Err(LessonStoreError::IllegalState {
            id,
            state: current.state,
            expected: "a zero-ref execution proposal".to_owned(),
        });
    }
    let mut known = independent_anchors(&current.evidence);
    let mut merged: Vec<Value> = current.evidence.as_array().cloned().unwrap_or_default();
    for reference in evidence {
        if known.iter().any(|anchor| anchor == &reference.anchor) {
            continue;
        }
        known.push(reference.anchor.clone());
        merged.push(json!({"kind": reference.kind, "id": reference.id}));
    }
    let merged = Value::Array(merged);
    let independent = independent_count(&merged);
    if independent < 2 {
        return Err(LessonStoreError::EvidenceInsufficient(independent));
    }
    // A legacy execution row may predate the fingerprint column; fill it from the statement so
    // the adopted row joins `uq_lesson_fingerprint`.
    let fingerprint = statement_fingerprint(&current.statement);
    let sql = format!(
        "UPDATE lesson SET \
             source = 'propose', evidence = $3, independent_count = $4, proposer_id = $5, \
             proposer_kind = $6, meta = $7, fingerprint = COALESCE(fingerprint, $8), \
             version = version + 1, updated_at = now() \
         WHERE tenant_id = $1 AND id = $2 \
           AND source = 'execution' AND state = 'proposed' AND independent_count = 0 \
         RETURNING {COLUMNS}"
    );
    let row = sqlx::query_as::<_, LessonRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(&merged)
        .bind(independent)
        .bind(proposer.as_ref().map(|(id, _)| *id))
        .bind(proposer.as_ref().map(|(_, kind)| kind.as_str()))
        .bind(&meta)
        .bind(&fingerprint)
        .fetch_optional(&mut *conn)
        .await?;
    row.ok_or_else(|| LessonStoreError::IllegalState {
        id,
        state: "proposed".to_owned(),
        expected: "a zero-ref execution proposal".to_owned(),
    })
}

/// Record a review decision on a proposed lesson: `approved` → `reviewed`, `rejected` →
/// `rejected`. The decision is durable; only [`reopen_rejected_tx`] can move a rejection.
///
/// Approval requires at least two independent evidence refs
/// ([`LessonStoreError::EvidenceInsufficient`] otherwise), so a zero-ref execution proposal can
/// be rejected but not approved; rejection has no such minimum.
pub async fn review_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    decision: &str,
    reviewer: Uuid,
    note: Option<&str>,
) -> Result<LessonRow, LessonStoreError> {
    if is_excluded_tx(&mut *conn, tenant, id).await? {
        return Err(LessonStoreError::Excluded(id));
    }
    let state = match decision {
        "approved" | "approve" => "reviewed",
        "rejected" | "reject" => "rejected",
        other => {
            return Err(LessonStoreError::IllegalState {
                id,
                state: other.to_owned(),
                expected: "approved | rejected".to_owned(),
            });
        }
    };
    // The state guard comes before the approval evidence guard: approving a lesson that is no
    // longer proposed is IllegalState (409), not EvidenceInsufficient (422).
    let current = get_tx(&mut *conn, tenant, id).await?;
    if current.state != "proposed" {
        return Err(LessonStoreError::IllegalState {
            id,
            state: current.state,
            expected: "proposed".to_owned(),
        });
    }
    let independent = if state == "reviewed" {
        let independent = independent_count(&current.evidence);
        if independent < 2 {
            return Err(LessonStoreError::EvidenceInsufficient(independent));
        }
        Some(independent)
    } else {
        None
    };
    let sql = format!(
        "UPDATE lesson SET \
             state = $3, reviewed_by = $4, reviewed_at = now(), review_note = $5, \
             independent_count = COALESCE($6, independent_count), \
             version = version + 1, updated_at = now() \
         WHERE tenant_id = $1 AND id = $2 AND state = 'proposed' \
         RETURNING {COLUMNS}"
    );
    let row = sqlx::query_as::<_, LessonRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(state)
        .bind(reviewer)
        .bind(note)
        .bind(independent)
        .fetch_optional(&mut *conn)
        .await?;
    match row {
        Some(row) => Ok(row),
        None => {
            let current = get_tx(&mut *conn, tenant, id).await?;
            Err(LessonStoreError::IllegalState {
                id,
                state: current.state,
                expected: "proposed".to_owned(),
            })
        }
    }
}

/// Whether the lesson's derived source projection already exists and is current: a
/// `source(kind = 'lesson', key = 'lesson/{id}')` row with an ordinal-0 `source_passage` that is
/// enabled, reviewed and carries the lesson's current statement.
async fn lesson_source_projection_current_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    key: &str,
    statement: &str,
) -> Result<bool, sqlx::Error> {
    let current: bool = sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1
               FROM source s
               JOIN source_passage p
                 ON p.tenant_id = s.tenant_id AND p.source_id = s.id
              WHERE s.tenant_id = $1
                AND s.kind = 'lesson'
                AND s.key = $2
                AND p.ordinal = 0
                AND p.enabled = true
                AND p.review_state = 'reviewed'
                AND p.content = $3
         )",
    )
    .bind(tenant.as_uuid())
    .bind(key)
    .bind(statement)
    .fetch_one(&mut *conn)
    .await?;
    Ok(current)
}

/// Promote a reviewed lesson to a `governed_asset(kind = 'lesson_source', status = 'draft')`
/// and project it into the source read model.
///
/// In the same transaction as the asset and lesson update, the lesson becomes a
/// `source(kind = 'lesson', key = 'lesson/{id}')` with one ordinal-0 enabled reviewed
/// `source_passage` carrying the statement. Idempotent on an already-promoted row: when the
/// source row and its ordinal-0 enabled reviewed passage already carry the lesson's current
/// statement the call is a true no-op (no version bump); when the projection is missing or
/// stale it is re-projected in place against the recorded `promoted_asset_id`, persisting the
/// recomputed independent count and leaving the lesson row's state and version unchanged; a
/// recomputed count below two is refused as [`LessonStoreError::EvidenceInsufficient`] before
/// any source is written. No `source_pack`, no `capability_knowledge` pin,
/// nothing is published, and no model is called: publication stays a separate gate.
pub async fn promote_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    reviewer: Option<Uuid>,
) -> Result<LessonRow, LessonStoreError> {
    let current = get_tx(&mut *conn, tenant, id).await?;
    if is_excluded_tx(&mut *conn, tenant, id).await? {
        return Err(LessonStoreError::Excluded(id));
    }
    let key = format!("lesson/{id}");
    if current.state == "promoted" {
        if lesson_source_projection_current_tx(&mut *conn, tenant, &key, &current.statement).await?
        {
            return Ok(current);
        }
        // The derived source projection is missing or stale (e.g. the source rows were deleted,
        // or its passage no longer matches the statement): rebuild it in place against the
        // governed asset the lesson already recorded. The lesson row's state and version are
        // unchanged — no state transition and no version bump; only the recomputed
        // `independent_count` and `updated_at` are stamped.
        let asset_id = current
            .promoted_asset_id
            .ok_or_else(|| LessonStoreError::IllegalState {
                id,
                state: current.state.clone(),
                expected: "promoted with a promoted_asset_id".to_owned(),
            })?;
        let reviewer = current.reviewed_by.or(reviewer);
        let title = asset_title(&current.statement);
        let independent = independent_count(&current.evidence);
        if independent < 2 {
            return Err(LessonStoreError::EvidenceInsufficient(independent));
        }
        crate::source::upsert_lesson_source_tx(
            &mut *conn,
            tenant,
            &crate::source::LessonSourceDraft {
                key,
                title,
                statement: current.statement.clone(),
                origin: json!({
                    "lesson_id": id,
                    "governed_asset_id": asset_id,
                    "programme_id": current.programme_id,
                    "cadence_id": current.cadence_id,
                    "source": &current.source,
                    "fingerprint": &current.fingerprint,
                }),
                meta: json!({
                    "lesson_id": id,
                    "governed_asset_id": asset_id,
                    "independent_count": independent,
                    "evidence": &current.evidence,
                }),
                reviewer,
            },
        )
        .await?;
        // Persist the recomputed count the projection was built from (state and version stay
        // unchanged; `updated_at` advances to the write instant).
        let sql = format!(
            "UPDATE lesson SET independent_count = $3, updated_at = $4 \
             WHERE tenant_id = $1 AND id = $2 \
             RETURNING {COLUMNS}"
        );
        let updated = sqlx::query_as::<_, LessonRow>(AssertSqlSafe(sql))
            .bind(tenant.as_uuid())
            .bind(id)
            .bind(independent)
            .bind(Utc::now())
            .fetch_one(&mut *conn)
            .await?;
        return Ok(updated);
    }
    if current.state != "reviewed" {
        return Err(LessonStoreError::IllegalState {
            id,
            state: current.state,
            expected: "reviewed".to_owned(),
        });
    }
    let independent = independent_count(&current.evidence);
    if independent < 2 {
        return Err(LessonStoreError::EvidenceInsufficient(independent));
    }
    let reviewer = current.reviewed_by.or(reviewer);
    let title = asset_title(&current.statement);
    let asset_id: Uuid = sqlx::query_scalar(
        "INSERT INTO governed_asset \
             (tenant_id, kind, key, title, body, status, owner_user_id, links, meta) \
         VALUES ($1, 'lesson_source', $2, $3, $4, 'draft', $5, $6, $7) \
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(&key)
    .bind(&title)
    .bind(&current.statement)
    .bind(reviewer)
    .bind(json!({"lesson_id": id}))
    .bind(json!({
        "lesson_id": id,
        "evidence": current.evidence,
        "independent_count": independent,
    }))
    .fetch_one(&mut *conn)
    .await?;
    crate::source::upsert_lesson_source_tx(
        &mut *conn,
        tenant,
        &crate::source::LessonSourceDraft {
            key,
            title,
            statement: current.statement.clone(),
            origin: json!({
                "lesson_id": id,
                "governed_asset_id": asset_id,
                "programme_id": current.programme_id,
                "cadence_id": current.cadence_id,
                "source": current.source,
                "fingerprint": current.fingerprint,
            }),
            meta: json!({
                "lesson_id": id,
                "governed_asset_id": asset_id,
                "independent_count": independent,
                "evidence": current.evidence,
            }),
            reviewer,
        },
    )
    .await?;
    let sql = format!(
        "UPDATE lesson SET \
             state = 'promoted', promoted_asset_id = $3, promoted_at = now(), \
             reviewed_by = COALESCE(reviewed_by, $4), \
             reviewed_at = COALESCE(reviewed_at, now()), \
             independent_count = $5, \
             version = version + 1, updated_at = now() \
         WHERE tenant_id = $1 AND id = $2 AND state = 'reviewed' \
         RETURNING {COLUMNS}"
    );
    let row = sqlx::query_as::<_, LessonRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(asset_id)
        .bind(reviewer)
        .bind(independent)
        .fetch_optional(&mut *conn)
        .await?;
    row.ok_or(LessonStoreError::IllegalState {
        id,
        state: "reviewed".to_owned(),
        expected: "reviewed".to_owned(),
    })
}

/// Record a failed run's lesson as `proposed`.
///
/// Only a terminal-failed **root** run may record execution provenance: its child failures are
/// part of the root's outcome, and a run that did not fail teaches no failure lesson. The run
/// is provenance, not an independent reference: the row is stored with zero refs, so it can
/// never be approved or promoted until two genuinely independent refs arrive (it may still be
/// rejected). A human
/// `lessons.propose` for the same statement adopts the row through
/// [`adopt_execution_lesson_tx`]: the proposal attaches its independent evidence, changes the
/// source to `propose`, and the lesson becomes reviewable and promotable (promotion still
/// requires two independent refs). No execution path reviews or promotes a lesson, and no
/// `capability_knowledge` pin is touched.
///
/// Parity with `lessons.propose`: the statement carries the `lesson:v1` fingerprint, a repeat
/// (for this run or another, including a legacy pre-fingerprint row matched by its trimmed
/// statement) returns the existing row instead of failing on `uq_lesson_fingerprint`, and a
/// systemic `meta.kata_candidate` opens its kata candidate through the one writer.
pub async fn record_execution_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: NewExecutionLesson,
) -> Result<LessonRow, LessonStoreError> {
    let run: Option<ExecutionLessonRunRow> = sqlx::query_as(
        "SELECT status, parent_run_id, card_id, project_id, error_class, error_message
               FROM run WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(new.run_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((status, parent_run_id, card_id, project_id, error_class, error_message)) = run else {
        return Err(LessonStoreError::EvidenceUnknown {
            kind: "run".to_owned(),
            id: new.run_id,
        });
    };
    if status != "failed" {
        return Err(LessonStoreError::RunNotFailed {
            id: new.run_id,
            status,
        });
    }
    if parent_run_id.is_some() {
        return Err(LessonStoreError::RunNotRoot(new.run_id));
    }
    let card_id = new.card_id.or(card_id);
    let programme_id = match new.programme_id {
        Some(programme_id) => Some(programme_id),
        None => sqlx::query_scalar::<_, Option<Uuid>>(
            "SELECT programme_id FROM project WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(project_id)
        .fetch_optional(&mut *conn)
        .await?
        .flatten(),
    };
    let mut meta = new.meta;
    if !meta.is_object() {
        meta = json!({});
    }
    if let Some(object) = meta.as_object_mut() {
        object.insert("run_id".to_owned(), json!(new.run_id));
        if let Some(card_id) = card_id {
            object.insert("card_id".to_owned(), json!(card_id));
        }
        if let Some(error_class) = &error_class {
            object.insert("error_class".to_owned(), json!(error_class));
        }
        if let Some(error_message) = &error_message {
            object.insert("error_message".to_owned(), json!(error_message));
        }
    }
    let trimmed = new.statement.trim();
    let statement = if trimmed.is_empty() {
        format!(
            "Run {} failed{}",
            new.run_id,
            error_class
                .as_deref()
                .map(|class| format!(" with {class}"))
                .unwrap_or_default()
        )
    } else {
        trimmed.to_owned()
    };
    let fingerprint = statement_fingerprint(&statement);
    // A legacy pre-fingerprint row has no unique index entry to conflict on; match it by its
    // trimmed statement too, so a repeat returns it instead of inserting a second execution
    // lesson (and opens no kata candidate, matching the conflict branch below).
    if let Some(existing) =
        find_any_by_fingerprint_tx(&mut *conn, tenant, &fingerprint, &statement).await?
    {
        return Ok(existing);
    }
    let sql = format!(
        "INSERT INTO lesson \
             (tenant_id, programme_id, statement, evidence, independent_count, state, source, \
              meta, proposer_id, proposer_kind, fingerprint) \
         VALUES ($1, $2, $3, '[]'::jsonb, 0, 'proposed', 'execution', $4, $5, $6, $7) \
         ON CONFLICT (tenant_id, fingerprint) WHERE fingerprint IS NOT NULL DO NOTHING \
         RETURNING {COLUMNS}"
    );
    let inserted = sqlx::query_as::<_, LessonRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(programme_id)
        .bind(&statement)
        .bind(&meta)
        .bind(new.recorded_by)
        .bind(&new.proposer_kind)
        .bind(&fingerprint)
        .fetch_optional(&mut *conn)
        .await?;
    let Some(row) = inserted else {
        return find_any_by_fingerprint_tx(&mut *conn, tenant, &fingerprint, &statement)
            .await?
            .ok_or_else(|| LessonStoreError::Database(sqlx::Error::RowNotFound));
    };
    open_kata_candidate_tx(&mut *conn, tenant, row, &meta).await
}

/// The governed asset's title: the statement, whitespace-collapsed and bounded.
fn asset_title(statement: &str) -> String {
    let one_line = statement.split_whitespace().collect::<Vec<_>>().join(" ");
    if one_line.chars().count() <= 160 {
        return one_line;
    }
    let mut title: String = one_line.chars().take(159).collect();
    title.push('…');
    title
}
