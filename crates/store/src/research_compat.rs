//! R9-B of the research capability (`docs/plans/research-capability/SCIENTIFIC-COMPAT.md`;
//! PLAN.md § R9; tracking issue #3423): the thin primitives that close the `apps/scientific`
//! evidence-review gap list.
//!
//! The `apps/scientific` evidence-review surface stays the review-lifecycle owner (owner
//! decision 2026-12-22); these store functions are the conveyor-kernel side of the compatibility
//! map and speak only to migrations 0247–0257:
//!
//! * **Reviewer queue / stage projection** — [`screening_queue_tx`] projects the protocol
//!   version's `research_screening_assignment` rows with per-stage pending/decided counts. It
//!   never reveals another seat's decision content: a decision is shown only when the screening
//!   is complete, the viewer recorded it, or the item's conflict is unblinded or adjudicated
//!   (holding the seat does not unblind a decision another member recorded — R18-D).
//! * **Bulk import and quarantine** — [`import_batch_create_tx`] validates each submitted
//!   bibliographic record and writes one `research_import_batch`, an imported
//!   `research_import_record` + `research_source` for every valid record, and a quarantined
//!   record with a closed-set reason for every invalid one. [`import_list_tx`],
//!   [`import_records_tx`] and [`quarantine_list_tx`] read them back.
//! * **Sealed export bundle** — [`export_create_tx`] freezes a bundle manifest and its content
//!   hash over a published `research_output` ([`export_bundle_manifest`]); [`export_verify_tx`]
//!   re-derives the hash from the pinned output and reports `verified` / `drifted` /
//!   `output_missing`.
//!
//! All queries bind `tenant_id` explicitly and run under the table's forced RLS.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use conveyor_domain::compare::content_hash;
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::research_output::{
    ResearchOutputRow, ResearchOutputStoreError, manifest_hash, output_evidence_rights_tx,
    output_get_tx,
};
use crate::research_screening::{
    ResearchScreeningStoreError, conflict_list_tx, position_held_by_tx, result_get_tx,
};
use crate::research_source::{NewResearchSource, source_register_tx};

/// The bundle manifest schema recorded by [`export_bundle_manifest`].
pub const EXPORT_BUNDLE_SCHEMA: &str = "conveyor.research.export_bundle/1";

/// The closed quarantine-reason vocabulary (the 0256 CHECK widened by 0276).
pub const QUARANTINE_REASONS: [&str; 7] = [
    "missing_title",
    "missing_identifier",
    "invalid_identifier",
    "duplicate_in_batch",
    "denied_identifier",
    "invalid_record",
    "rights_denied",
];

/// The closed source-kind vocabulary (the `research_source` CHECK, 0265): the union of the
/// core, business, computer-science, legal and health-technology-assessment kinds.
const SOURCE_KINDS: [&str; 28] = [
    "journal_article",
    "book",
    "book_chapter",
    "report",
    "guideline",
    "regulation",
    "statute",
    "standard",
    "preprint",
    "dataset",
    "web_page",
    "other",
    "market_report",
    "customer_data",
    "competitor_source",
    "survey",
    "internal_document",
    "web_capture",
    "paper",
    "repo",
    "benchmark",
    "case_law",
    "secondary",
    "clinical_trial",
    "systematic_review",
    "hta_report",
    "registry",
    "economic_model",
];

/// Why a research compat read or write failed.
#[derive(Debug, thiserror::Error)]
pub enum ResearchCompatStoreError {
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    /// No such row in this tenant.
    #[error("the {0} does not exist in this tenant")]
    NotFound(&'static str),
    /// The caller named a value the compat model refuses.
    #[error("research_compat_invalid: {0}")]
    Invalid(&'static str),
    /// The output is not published; only a published output may be exported.
    #[error("output_not_published: the output is {0}")]
    OutputNotPublished(String),
    /// An evidence row referenced by the output refuses export (its rights snapshot denies
    /// export or display, or is the `restricted` display class).
    #[error("rights_denied: evidence {0} refuses export")]
    RightsDenied(Uuid),
}

// ── reviewer queue / stage projection ────────────────────────────────────────────────────

/// One assignment row of the reviewer queue, blinded for the viewer.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ScreeningQueueRow {
    /// The assignment id.
    pub assignment_id: Uuid,
    /// The research source being screened.
    pub source_id: Uuid,
    /// `title_abstract | full_text`.
    pub stage: String,
    /// The screening round.
    pub round_number: i32,
    /// The reviewer seat.
    pub reviewer_position_id: Uuid,
    /// `assigned | completed | withdrawn`.
    pub assignment_status: String,
    /// Whether the assignment has a current (leaf) decision.
    pub decided: bool,
    /// The decision (`include | exclude | maybe`) when visible to the viewer, else `None`.
    pub decision: Option<String>,
}

/// Per-stage counts of the queue projection.
#[derive(Clone, Debug)]
pub struct ScreeningStageCount {
    /// `title_abstract | full_text`.
    pub stage: String,
    /// Assignments in the stage.
    pub total: i64,
    /// Assignments with a current decision.
    pub decided: i64,
    /// Assignments without a current decision.
    pub pending: i64,
}

/// The reviewer queue and stage projection of one protocol version.
#[derive(Clone, Debug)]
pub struct ScreeningQueueProjection {
    /// The assignments, blinded for the viewer.
    pub assignments: Vec<ScreeningQueueRow>,
    /// The per-stage counts over the returned assignments (empty while blinded: no aggregate is
    /// returned before the screening is complete).
    pub stages: Vec<ScreeningStageCount>,
    /// Whether the screening of the protocol version is complete.
    pub completed: bool,
    /// Whether the screening is still blinded (`!completed`): the queue is own-assignments-only
    /// and `stages` is empty.
    pub blinded: bool,
}

/// Raw queue row before blinding.
#[derive(Clone, Debug, sqlx::FromRow)]
struct RawQueueRow {
    assignment_id: Uuid,
    source_id: Uuid,
    stage: String,
    round_number: i32,
    reviewer_position_id: Uuid,
    assignment_status: String,
    decision_id: Option<Uuid>,
    decision: Option<String>,
    decided_by_user_id: Option<Uuid>,
}

const RAW_QUEUE_SQL: &str = "SELECT a.id AS assignment_id, a.source_id, a.stage, a.round_number, \
        a.reviewer_position_id, a.status AS assignment_status, \
        d.id AS decision_id, d.decision, d.decided_by_user_id \
   FROM research_screening_assignment a \
   LEFT JOIN research_screening_decision d \
     ON d.tenant_id = a.tenant_id AND d.assignment_id = a.id \
    AND NOT EXISTS ( \
        SELECT 1 FROM research_screening_decision s \
         WHERE s.tenant_id = d.tenant_id AND s.supersedes_decision_id = d.id) \
  WHERE a.tenant_id = $1 AND a.protocol_version_id = $2 \
    AND ($3::text IS NULL OR a.stage = $3) \
    AND ($4::uuid IS NULL OR a.reviewer_position_id = $4) \
  ORDER BY a.stage, a.round_number, a.created_at, a.id";

/// Project the reviewer queue and per-stage counts of one protocol version.
///
/// `viewer` is the acting user (the blinded seat basis). The projection never returns another
/// seat's decision content: a decision is shown only when the screening is complete, the viewer
/// recorded the decision, or the item's conflict is unblinded or adjudicated — the same
/// predicate `research.screen_decisions` applies. Holding the seat does not unblind a decision
/// another member recorded.
///
/// While the screening is still blinded (`!completed`) the queue is own-assignments-only (the
/// assignments of the seats the viewer holds and the assignments the viewer decided), no
/// aggregate stage count is returned (`stages` is empty), and a `position_id` the viewer does
/// not hold is not found rather than forbidden. Once the screening completes the full
/// assignment list and the stage counts are returned (`SCIENTIFIC-COMPAT.md`, R20-B).
pub async fn screening_queue_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protocol_version_id: Uuid,
    stage: Option<&str>,
    position_id: Option<Uuid>,
    viewer: Option<Uuid>,
) -> Result<ScreeningQueueProjection, ResearchCompatStoreError> {
    if let Some(stage) = stage
        && !matches!(stage, "title_abstract" | "full_text")
    {
        return Err(ResearchCompatStoreError::Invalid(
            "stage is title_abstract or full_text",
        ));
    }
    let version_exists: Option<i32> = sqlx::query_scalar(
        "SELECT 1 FROM research_protocol_version WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(protocol_version_id)
    .fetch_optional(&mut *conn)
    .await?;
    if version_exists.is_none() {
        return Err(ResearchCompatStoreError::NotFound(
            "research protocol version",
        ));
    }

    let completed = match result_get_tx(&mut *conn, tenant, protocol_version_id).await {
        Ok(Some(_)) => true,
        Ok(None) | Err(ResearchScreeningStoreError::NotFound(_)) => false,
        Err(ResearchScreeningStoreError::Database(error)) => {
            return Err(ResearchCompatStoreError::Database(error));
        }
        Err(_) => {
            return Err(ResearchCompatStoreError::Invalid(
                "the screening result could not be read",
            ));
        }
    };

    let conflicts = match conflict_list_tx(&mut *conn, tenant, protocol_version_id, None).await {
        Ok(conflicts) => conflicts,
        Err(ResearchScreeningStoreError::NotFound(_)) => Vec::new(),
        Err(ResearchScreeningStoreError::Database(error)) => {
            return Err(ResearchCompatStoreError::Database(error));
        }
        Err(_) => {
            return Err(ResearchCompatStoreError::Invalid(
                "the screening conflicts could not be read",
            ));
        }
    };
    let mut unblinded: BTreeSet<(Uuid, String, i32)> = BTreeSet::new();
    for conflict in conflicts {
        if conflict.status == "unblinded" || conflict.status == "adjudicated" {
            unblinded.insert((
                conflict.source_id,
                conflict.stage.clone(),
                conflict.round_number,
            ));
        }
    }

    let blinded = !completed;
    if blinded && let Some(position_id) = position_id {
        let held = match viewer {
            Some(viewer) => {
                position_held_by_tx(&mut *conn, tenant, position_id, Some(viewer)).await?
            }
            None => false,
        };
        if !held {
            return Err(ResearchCompatStoreError::NotFound("reviewer queue"));
        }
    }

    let raw: Vec<RawQueueRow> = sqlx::query_as(RAW_QUEUE_SQL)
        .bind(tenant.as_uuid())
        .bind(protocol_version_id)
        .bind(stage)
        .bind(position_id)
        .fetch_all(&mut *conn)
        .await?;

    let mut held_seats: BTreeMap<Uuid, bool> = BTreeMap::new();
    let mut assignments = Vec::with_capacity(raw.len());
    for row in raw {
        let holds_seat = match viewer {
            Some(viewer) => match held_seats.get(&row.reviewer_position_id) {
                Some(held) => *held,
                None => {
                    let held = position_held_by_tx(
                        &mut *conn,
                        tenant,
                        row.reviewer_position_id,
                        Some(viewer),
                    )
                    .await?;
                    held_seats.insert(row.reviewer_position_id, held);
                    held
                }
            },
            None => false,
        };
        let own_decision = viewer.is_some() && row.decided_by_user_id == viewer;
        if blinded && !holds_seat && !own_decision {
            continue;
        }
        let visible = completed
            || own_decision
            || unblinded.contains(&(row.source_id, row.stage.clone(), row.round_number));
        assignments.push(ScreeningQueueRow {
            assignment_id: row.assignment_id,
            source_id: row.source_id,
            stage: row.stage,
            round_number: row.round_number,
            reviewer_position_id: row.reviewer_position_id,
            assignment_status: row.assignment_status,
            decided: row.decision_id.is_some(),
            decision: if visible { row.decision } else { None },
        });
    }

    let mut stages: Vec<ScreeningStageCount> = Vec::new();
    if !blinded {
        for assignment in &assignments {
            let entry = match stages.iter_mut().find(|s| s.stage == assignment.stage) {
                Some(entry) => entry,
                None => {
                    stages.push(ScreeningStageCount {
                        stage: assignment.stage.clone(),
                        total: 0,
                        decided: 0,
                        pending: 0,
                    });
                    stages.last_mut().expect("just pushed")
                }
            };
            entry.total += 1;
            if assignment.decided {
                entry.decided += 1;
            } else {
                entry.pending += 1;
            }
        }
        stages.sort_by(|a, b| a.stage.cmp(&b.stage));
    }

    Ok(ScreeningQueueProjection {
        assignments,
        stages,
        completed,
        blinded,
    })
}

// ── bulk import and quarantine ───────────────────────────────────────────────────────────

/// One `research_import_batch` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchImportBatchRow {
    /// Row id.
    pub id: Uuid,
    /// The owning project.
    pub project_id: Uuid,
    /// The protocol version the import is anchored to.
    pub protocol_version_id: Uuid,
    /// The source system the records came from.
    pub source_system: String,
    /// Records submitted.
    pub record_count: i32,
    /// Records imported as `research_source` rows.
    pub imported_count: i32,
    /// Records quarantined.
    pub quarantined_count: i32,
    /// `user | agent | service`.
    pub created_by_kind: String,
    /// The creating actor.
    pub created_by: Option<Uuid>,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

const IMPORT_BATCH_COLUMNS: &str = "id, project_id, protocol_version_id, source_system, \
                                    record_count, imported_count, quarantined_count, \
                                    created_by_kind, created_by, created_at";

/// One `research_import_record` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchImportRecordRow {
    /// Row id.
    pub id: Uuid,
    /// The batch it belongs to.
    pub import_batch_id: Uuid,
    /// The record's 0-based position in the submitted batch (submission order).
    pub ordinal: i32,
    /// The created `research_source` row when imported, else `None`.
    pub research_source_id: Option<Uuid>,
    /// `imported | quarantined`.
    pub status: String,
    /// The closed-set quarantine reason when quarantined.
    pub quarantine_reason: Option<String>,
    /// The submitted record as received.
    pub raw_payload: Value,
    /// SHA-256 of the canonical raw payload.
    pub record_hash: String,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

const IMPORT_RECORD_COLUMNS: &str = "id, import_batch_id, ordinal, research_source_id, status, \
                                     quarantine_reason, raw_payload, record_hash, created_at";

/// The outcome of one import batch write.
#[derive(Clone, Debug)]
pub struct ImportBatchOutcome {
    /// The batch row.
    pub batch: ResearchImportBatchRow,
    /// The imported record ids, in submission order.
    pub imported_record_ids: Vec<Uuid>,
    /// The quarantined record ids, in submission order.
    pub quarantined_record_ids: Vec<Uuid>,
}

/// The decision for one submitted record before any write.
struct ValidatedImportRecord {
    source: Option<NewResearchSource>,
    reason: Option<&'static str>,
    raw: Value,
    hash: String,
}

/// Collect the identifier key/value pairs of one record's metadata.
fn import_identifiers(meta: &Value) -> Result<Vec<(String, String)>, &'static str> {
    const IDENTIFIER_KEYS: [&str; 5] = ["doi", "pmid", "arxiv", "isbn", "url"];
    let mut out = Vec::new();
    let nested = meta.get("identifiers");
    if let Some(nested) = nested
        && !nested.is_object()
    {
        return Err("invalid_record");
    }
    for key in IDENTIFIER_KEYS {
        let candidate = meta.get(key).filter(|value| !value.is_null()).or_else(|| {
            nested
                .and_then(|identifiers| identifiers.get(key))
                .filter(|value| !value.is_null())
        });
        if let Some(value) = candidate {
            let Some(text) = value.as_str() else {
                return Err("invalid_identifier");
            };
            let text = text.trim();
            if text.is_empty() {
                return Err("invalid_identifier");
            }
            out.push((key.to_owned(), text.to_owned()));
        }
    }
    if let Some(value) = meta.get("identifier") {
        let Some(text) = value.as_str() else {
            return Err("invalid_identifier");
        };
        let text = text.trim();
        if text.is_empty() {
            return Err("invalid_identifier");
        }
        out.push(("identifier".to_owned(), text.to_owned()));
    }
    Ok(out)
}

/// Validate one submitted record and its batch-unique identifiers.
fn validate_import_record(
    record: &Value,
    seen_identifiers: &mut BTreeSet<String>,
) -> Result<NewResearchSource, &'static str> {
    if !record.is_object() {
        return Err("invalid_record");
    }
    if crate::research_denylist::find_denied_identifier(record).is_some() {
        return Err("denied_identifier");
    }
    let title = record
        .get("title")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|title| !title.is_empty())
        .ok_or("missing_title")?;
    let kind = match record.get("kind") {
        None | Some(Value::Null) => "other",
        Some(Value::String(kind)) => kind.as_str(),
        Some(_) => return Err("invalid_record"),
    };
    if !SOURCE_KINDS.contains(&kind) {
        return Err("invalid_record");
    }
    let authors = match record.get("authors") {
        None | Some(Value::Null) => json!([]),
        Some(value) if value.is_array() => value.clone(),
        Some(_) => return Err("invalid_record"),
    };
    let year = match record.get("year") {
        None | Some(Value::Null) => None,
        Some(value) => {
            let Some(year) = value.as_i64() else {
                return Err("invalid_record");
            };
            if !(1000..=9999).contains(&year) {
                return Err("invalid_record");
            }
            Some(year as i32)
        }
    };
    let meta = match record.get("meta") {
        None | Some(Value::Null) => json!({}),
        Some(value) if value.is_object() => value.clone(),
        Some(_) => return Err("invalid_record"),
    };
    let rights = match record.get("rights") {
        None | Some(Value::Null) => json!({}),
        Some(value) if value.is_object() => value.clone(),
        Some(_) => return Err("invalid_record"),
    };
    // R19-A: a record whose rights snapshot explicitly denies storage (`store: false`) is
    // quarantined, the same refusal `research.source_register` and `research.evidence_capture`
    // apply when called directly.
    if !crate::research_rights::store_allowed(&rights) {
        return Err("rights_denied");
    }
    let origin = match record.get("origin") {
        None | Some(Value::Null) => json!({}),
        Some(value) if value.is_object() => value.clone(),
        Some(_) => return Err("invalid_record"),
    };
    let identifiers = import_identifiers(&meta)?;
    if identifiers.is_empty() {
        return Err("missing_identifier");
    }
    let mut keys = Vec::with_capacity(identifiers.len());
    for (key, value) in identifiers {
        keys.push(format!("{key}:{}", value.to_lowercase()));
    }
    if keys.iter().any(|key| seen_identifiers.contains(key)) {
        return Err("duplicate_in_batch");
    }
    for key in keys {
        seen_identifiers.insert(key);
    }
    Ok(NewResearchSource {
        kind: kind.to_owned(),
        title: title.to_owned(),
        authors,
        year,
        meta,
        rights,
        origin,
        source_id: None,
        document_id: None,
        created_by: None,
        authority_level: None,
    })
}

/// Write one import batch and its records in the caller's transaction.
///
/// Every valid record becomes a `research_source` row and an `imported` record; every invalid
/// record becomes a `quarantined` record carrying its closed-set reason. The batch row records
/// the counts. `created_by` is stamped on the sources it creates.
#[allow(clippy::too_many_arguments)]
pub async fn import_batch_create_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
    protocol_version_id: Uuid,
    source_system: &str,
    records: &[Value],
    created_by_kind: &str,
    created_by: Option<Uuid>,
) -> Result<ImportBatchOutcome, ResearchCompatStoreError> {
    if !matches!(created_by_kind, "user" | "agent" | "service") {
        return Err(ResearchCompatStoreError::Invalid(
            "created_by_kind is user, agent or service",
        ));
    }
    let source_system = source_system.trim();
    if source_system.is_empty() {
        return Err(ResearchCompatStoreError::Invalid(
            "source_system must not be empty",
        ));
    }
    if records.is_empty() {
        return Err(ResearchCompatStoreError::Invalid(
            "at least one record is required",
        ));
    }
    if records.len() > 1000 {
        return Err(ResearchCompatStoreError::Invalid(
            "at most 1000 records per batch",
        ));
    }
    let project_exists: Option<i32> =
        sqlx::query_scalar("SELECT 1 FROM project WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(project_id)
            .fetch_optional(&mut *conn)
            .await?;
    if project_exists.is_none() {
        return Err(ResearchCompatStoreError::NotFound("project"));
    }
    // `research_protocol.project_id` is nullable: a protocol not anchored to a project reads as
    // `Some(None)` (found, unanchored) and is refused as not belonging to this project.
    let version_project: Option<Option<Uuid>> = sqlx::query_scalar(
        "SELECT p.project_id \
           FROM research_protocol_version v \
           JOIN research_protocol p \
             ON p.tenant_id = v.tenant_id AND p.id = v.protocol_id \
          WHERE v.tenant_id = $1 AND v.id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(protocol_version_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(version_project) = version_project else {
        return Err(ResearchCompatStoreError::NotFound(
            "research protocol version",
        ));
    };
    if version_project != Some(project_id) {
        return Err(ResearchCompatStoreError::Invalid(
            "the protocol version does not belong to the project",
        ));
    }

    let mut seen_identifiers: BTreeSet<String> = BTreeSet::new();
    let mut validated = Vec::with_capacity(records.len());
    for record in records {
        let hash = content_hash(record);
        let mut source = None;
        let mut reason = None;
        match validate_import_record(record, &mut seen_identifiers) {
            Ok(mut candidate) => {
                candidate.created_by = created_by;
                source = Some(candidate);
            }
            Err(record_reason) => reason = Some(record_reason),
        }
        validated.push(ValidatedImportRecord {
            source,
            reason,
            raw: record.clone(),
            hash,
        });
    }
    let record_count = validated.len() as i32;
    let imported_count = validated
        .iter()
        .filter(|entry| entry.source.is_some())
        .count() as i32;
    let quarantined_count = record_count - imported_count;

    let batch_sql = format!(
        "INSERT INTO research_import_batch \
             (tenant_id, project_id, protocol_version_id, source_system, record_count, \
              imported_count, quarantined_count, created_by_kind, created_by) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) \
         RETURNING {IMPORT_BATCH_COLUMNS}"
    );
    let batch: ResearchImportBatchRow = sqlx::query_as(sqlx::AssertSqlSafe(batch_sql))
        .bind(tenant.as_uuid())
        .bind(project_id)
        .bind(protocol_version_id)
        .bind(source_system)
        .bind(record_count)
        .bind(imported_count)
        .bind(quarantined_count)
        .bind(created_by_kind)
        .bind(created_by)
        .fetch_one(&mut *conn)
        .await?;

    let mut imported_record_ids = Vec::new();
    let mut quarantined_record_ids = Vec::new();
    for (ordinal, entry) in validated.into_iter().enumerate() {
        // `raw_payload` is a jsonb object column: a submitted non-object (a number, a string, an
        // array, null) is kept wrapped rather than failing the CHECK; the hash is over the
        // submitted value as received.
        let raw_payload = if entry.raw.is_object() {
            entry.raw.clone()
        } else {
            json!({"value": entry.raw.clone()})
        };
        let source_id = match &entry.source {
            Some(source) => {
                let row = source_register_tx(&mut *conn, tenant, source)
                    .await
                    .map_err(|error| match error {
                        crate::research_source::ResearchSourceStoreError::Database(error) => {
                            ResearchCompatStoreError::Database(error)
                        }
                        _ => {
                            ResearchCompatStoreError::Invalid("the source could not be registered")
                        }
                    })?;
                Some(row.id)
            }
            None => None,
        };
        let (status, reason) = match source_id {
            Some(_) => ("imported", None),
            None => (
                "quarantined",
                Some(entry.reason.unwrap_or("invalid_record")),
            ),
        };
        let record_sql = format!(
            "INSERT INTO research_import_record \
                 (tenant_id, import_batch_id, ordinal, research_source_id, status, \
                  quarantine_reason, raw_payload, record_hash) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8) \
             RETURNING {IMPORT_RECORD_COLUMNS}"
        );
        let row: ResearchImportRecordRow = sqlx::query_as(sqlx::AssertSqlSafe(record_sql))
            .bind(tenant.as_uuid())
            .bind(batch.id)
            .bind(ordinal as i32)
            .bind(source_id)
            .bind(status)
            .bind(reason)
            .bind(&raw_payload)
            .bind(&entry.hash)
            .fetch_one(&mut *conn)
            .await?;
        if source_id.is_some() {
            imported_record_ids.push(row.id);
        } else {
            quarantined_record_ids.push(row.id);
        }
    }

    Ok(ImportBatchOutcome {
        batch,
        imported_record_ids,
        quarantined_record_ids,
    })
}

/// Read one import batch by id in the caller's tenant.
pub async fn import_batch_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    batch_id: Uuid,
) -> Result<ResearchImportBatchRow, ResearchCompatStoreError> {
    let sql = format!(
        "SELECT {IMPORT_BATCH_COLUMNS} FROM research_import_batch \
          WHERE tenant_id = $1 AND id = $2"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(batch_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(ResearchCompatStoreError::NotFound("research import batch"))
}

/// List import batches of the tenant, newest first, optionally narrowed by project.
pub async fn import_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Option<Uuid>,
    limit: i64,
) -> Result<Vec<ResearchImportBatchRow>, ResearchCompatStoreError> {
    let sql = format!(
        "SELECT {IMPORT_BATCH_COLUMNS} FROM research_import_batch \
          WHERE tenant_id = $1 AND ($2::uuid IS NULL OR project_id = $2) \
          ORDER BY created_at DESC, id DESC LIMIT $3"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(project_id)
        .bind(limit)
        .fetch_all(&mut *conn)
        .await?)
}

/// List the records of one import batch, in submission order.
pub async fn import_records_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    batch_id: Uuid,
) -> Result<Vec<ResearchImportRecordRow>, ResearchCompatStoreError> {
    import_batch_get_tx(&mut *conn, tenant, batch_id).await?;
    let sql = format!(
        "SELECT {IMPORT_RECORD_COLUMNS} FROM research_import_record \
          WHERE tenant_id = $1 AND import_batch_id = $2 \
          ORDER BY ordinal ASC"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(batch_id)
        .fetch_all(&mut *conn)
        .await?)
}

/// List quarantined records, narrowed by batch and/or protocol version, newest first.
pub async fn quarantine_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    batch_id: Option<Uuid>,
    protocol_version_id: Option<Uuid>,
    limit: i64,
) -> Result<Vec<ResearchImportRecordRow>, ResearchCompatStoreError> {
    let sql = "SELECT r.id, r.import_batch_id, r.ordinal, r.research_source_id, r.status, \
                r.quarantine_reason, r.raw_payload, r.record_hash, r.created_at \
           FROM research_import_record r \
           JOIN research_import_batch b \
             ON b.tenant_id = r.tenant_id AND b.id = r.import_batch_id \
          WHERE r.tenant_id = $1 AND r.status = 'quarantined' \
            AND ($2::uuid IS NULL OR r.import_batch_id = $2) \
            AND ($3::uuid IS NULL OR b.protocol_version_id = $3) \
          ORDER BY r.created_at DESC, r.id DESC LIMIT $4";
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(batch_id)
        .bind(protocol_version_id)
        .bind(limit)
        .fetch_all(&mut *conn)
        .await?)
}

// ── sealed export bundle ─────────────────────────────────────────────────────────────────

/// One `research_export` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchExportRow {
    /// Row id.
    pub id: Uuid,
    /// The published research output the bundle pins.
    pub output_id: Uuid,
    /// The pinned JSON artifact document.
    pub document_id: Uuid,
    /// The canonical bundle manifest.
    pub bundle_manifest: Value,
    /// SHA-256 of the canonical bundle manifest.
    pub bundle_hash: String,
    /// `user | agent | service`.
    pub created_by_kind: String,
    /// The creating actor.
    pub created_by: Option<Uuid>,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

const EXPORT_COLUMNS: &str = "id, output_id, document_id, bundle_manifest, bundle_hash, \
                              created_by_kind, created_by, created_at";

/// The canonical bundle manifest of one research output.
///
/// It pins the output's identity, its pinned protocol/corpus versions and claim/observation/run
/// ids, the snapshot and template identity, the three rendered document hashes, the artifact and
/// manifest hashes and the publication approval. Timestamps and the publisher are excluded so
/// identical published content hashes identically.
pub fn export_bundle_manifest(row: &ResearchOutputRow) -> Value {
    json!({
        "schema": EXPORT_BUNDLE_SCHEMA,
        "output_id": row.id,
        "project_id": row.project_id,
        "protocol_version_id": row.protocol_version_id,
        "corpus_version_id": row.corpus_version_id,
        "claim_ids": row.claim_ids,
        "observation_ids": row.observation_ids,
        "analysis_run_ids": row.analysis_run_ids,
        "snapshot_hash": row.snapshot_hash,
        "template": {
            "name": row.template_name,
            "profile_version_id": row.template_profile_version_id,
            "content_hash": row.template_content_hash,
        },
        "documents": row.documents,
        "artifact_hash": row.artifact_hash,
        "manifest_hash": row.manifest_hash,
        "publication_approval_id": row.publication_approval_id,
    })
}

/// The canonical bundle hash.
pub fn export_bundle_hash(manifest: &Value) -> String {
    content_hash(manifest)
}

fn output_read_error(error: ResearchOutputStoreError) -> ResearchCompatStoreError {
    match error {
        ResearchOutputStoreError::Database(error) => ResearchCompatStoreError::Database(error),
        _ => ResearchCompatStoreError::Invalid("the research output could not be read"),
    }
}

/// Load the output of one export.
async fn output_for_export_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    output_id: Uuid,
) -> Result<ResearchOutputRow, ResearchCompatStoreError> {
    output_get_tx(&mut *conn, tenant, output_id)
        .await
        .map_err(output_read_error)?
        .ok_or(ResearchCompatStoreError::NotFound("research output"))
}

/// Read one export by id in the caller's tenant.
pub async fn export_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    export_id: Uuid,
) -> Result<ResearchExportRow, ResearchCompatStoreError> {
    let sql = format!(
        "SELECT {EXPORT_COLUMNS} FROM research_export \
          WHERE tenant_id = $1 AND id = $2"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(export_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(ResearchCompatStoreError::NotFound("research export"))
}

/// List sealed export bundles in the caller's tenant, newest first (R18-D: the compat
/// `exports` create/list/verify/get surface; `research.output_export_list`).
pub async fn export_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    output_id: Option<Uuid>,
    limit: i64,
) -> Result<Vec<ResearchExportRow>, ResearchCompatStoreError> {
    let limit = limit.clamp(1, 200);
    let sql = format!(
        "SELECT {EXPORT_COLUMNS} FROM research_export
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR output_id = $2)
          ORDER BY created_at DESC, id DESC
          LIMIT $3"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(output_id)
        .bind(limit)
        .fetch_all(&mut *conn)
        .await?)
}

/// Create (or return the existing) sealed export bundle over a published research output.
pub async fn export_create_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    output_id: Uuid,
    created_by_kind: &str,
    created_by: Option<Uuid>,
) -> Result<ResearchExportRow, ResearchCompatStoreError> {
    if !matches!(created_by_kind, "user" | "agent" | "service") {
        return Err(ResearchCompatStoreError::Invalid(
            "created_by_kind is user, agent or service",
        ));
    }
    let row = output_for_export_tx(&mut *conn, tenant, output_id).await?;
    if row.status != "published" {
        return Err(ResearchCompatStoreError::OutputNotPublished(row.status));
    }
    // Rights are checked at export (README §4.1 principle 6): an evidence row referenced by the
    // output snapshot whose rights snapshot refuses export (export: false, display: false or
    // the restricted display class) refuses the whole bundle with a typed error.
    let evidence_rights = output_evidence_rights_tx(&mut *conn, tenant, &row).await?;
    if let Some((evidence_id, _)) = evidence_rights
        .iter()
        .find(|(_, rights)| !crate::research_rights::export_allowed(rights))
    {
        return Err(ResearchCompatStoreError::RightsDenied(*evidence_id));
    }
    let document_id = row
        .documents
        .get("json")
        .and_then(|entry| entry.get("document_id"))
        .and_then(Value::as_str)
        .and_then(|id| Uuid::parse_str(id).ok())
        .ok_or(ResearchCompatStoreError::Invalid(
            "the published output carries no JSON document",
        ))?;
    let document_exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM document WHERE tenant_id = $1 AND id = $2)",
    )
    .bind(tenant.as_uuid())
    .bind(document_id)
    .fetch_one(&mut *conn)
    .await?;
    if !document_exists {
        return Err(ResearchCompatStoreError::Invalid(
            "the published output's JSON document does not exist in this tenant",
        ));
    }
    let manifest = export_bundle_manifest(&row);
    let bundle_hash = export_bundle_hash(&manifest);

    let existing_sql = format!(
        "SELECT {EXPORT_COLUMNS} FROM research_export \
          WHERE tenant_id = $1 AND output_id = $2 AND bundle_hash = $3"
    );
    if let Some(existing) =
        sqlx::query_as::<_, ResearchExportRow>(sqlx::AssertSqlSafe(existing_sql.clone()))
            .bind(tenant.as_uuid())
            .bind(output_id)
            .bind(&bundle_hash)
            .fetch_optional(&mut *conn)
            .await?
    {
        return Ok(existing);
    }

    // Idempotent under a concurrent duplicate: the content key is unique, so a losing insert
    // inserts nothing and the existing row is read back.
    let insert_sql = format!(
        "INSERT INTO research_export \
             (tenant_id, output_id, document_id, bundle_manifest, bundle_hash, \
              created_by_kind, created_by) \
         VALUES ($1, $2, $3, $4, $5, $6, $7) \
         ON CONFLICT (tenant_id, output_id, bundle_hash) DO NOTHING \
         RETURNING {EXPORT_COLUMNS}"
    );
    let inserted: Option<ResearchExportRow> = sqlx::query_as(sqlx::AssertSqlSafe(insert_sql))
        .bind(tenant.as_uuid())
        .bind(output_id)
        .bind(document_id)
        .bind(&manifest)
        .bind(&bundle_hash)
        .bind(created_by_kind)
        .bind(created_by)
        .fetch_optional(&mut *conn)
        .await?;
    if let Some(export) = inserted {
        return Ok(export);
    }
    let existing: ResearchExportRow =
        sqlx::query_as::<_, ResearchExportRow>(sqlx::AssertSqlSafe(existing_sql))
            .bind(tenant.as_uuid())
            .bind(output_id)
            .bind(&bundle_hash)
            .fetch_one(&mut *conn)
            .await?;
    Ok(existing)
}

/// The re-derived state of one sealed export bundle.
#[derive(Clone, Debug)]
pub struct ExportVerifyOutcome {
    /// The stored export row.
    pub export: ResearchExportRow,
    /// `verified | drifted | output_missing`.
    pub verdict: &'static str,
    /// The stored bundle hash.
    pub stored_hash: String,
    /// The hash re-derived from the current output, when the output still exists.
    pub recomputed_hash: Option<String>,
    /// The current output status, when the output still exists.
    pub output_status: Option<String>,
}

/// Verify one sealed export bundle against the current state of its output.
///
/// The verdict is `verified` only when the output still exists, its re-derived bundle hash
/// equals the stored hash, its snapshot still hashes to `snapshot_hash` and its manifest still
/// hashes to `manifest_hash`. A missing output is `output_missing`; any other mismatch is
/// `drifted`.
pub async fn export_verify_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    export_id: Uuid,
) -> Result<ExportVerifyOutcome, ResearchCompatStoreError> {
    let export = export_get_tx(&mut *conn, tenant, export_id).await?;
    let current = output_get_tx(&mut *conn, tenant, export.output_id)
        .await
        .map_err(output_read_error)?;
    let Some(row) = current else {
        return Ok(ExportVerifyOutcome {
            stored_hash: export.bundle_hash.clone(),
            export,
            verdict: "output_missing",
            recomputed_hash: None,
            output_status: None,
        });
    };
    let recomputed = export_bundle_hash(&export_bundle_manifest(&row));
    let snapshot_ok = content_hash(&row.snapshot) == row.snapshot_hash;
    let manifest_ok = row
        .manifest_hash
        .as_deref()
        .is_some_and(|stored| manifest_hash(&row.manifest) == stored);
    let verdict = if recomputed == export.bundle_hash && snapshot_ok && manifest_ok {
        "verified"
    } else {
        "drifted"
    };
    Ok(ExportVerifyOutcome {
        stored_hash: export.bundle_hash.clone(),
        export,
        verdict,
        recomputed_hash: Some(recomputed),
        output_status: Some(row.status),
    })
}

// ── R12: screening stages, evidence snapshot, dedupe run (0257) ─────────────────────────

/// The evidence snapshot manifest schema recorded by [`evidence_snapshot_manifest_tx`].
pub const EVIDENCE_SNAPSHOT_SCHEMA: &str = "conveyor.research.evidence_snapshot/1";

/// One screening stage of a protocol version with its reviewer requirement and counts.
#[derive(Clone, Debug)]
pub struct ScreenStageRow {
    /// `title_abstract | full_text`.
    pub stage: String,
    /// The number of blinded reviewer seats the protocol version requires per source.
    pub reviewers_required: i64,
    /// Assignments in the stage.
    pub total: i64,
    /// Assignments with a current decision.
    pub decided: i64,
    /// Assignments without a current decision.
    pub pending: i64,
}

/// The stage resource of one protocol version.
#[derive(Clone, Debug)]
pub struct ScreenStagesProjection {
    /// The stages, in the protocol's declared order (title_abstract before full_text).
    pub stages: Vec<ScreenStageRow>,
    /// Whether the screening of the protocol version is complete.
    pub completed: bool,
    /// Whether the screening is still blinded (`!completed`): per-stage counts are withheld
    /// (zero) and `blinded` tells the caller why.
    pub blinded: bool,
}

/// Project the screening stages of one protocol version: the stage keys the version's
/// `screening` block declares (or the closed `title_abstract | full_text` fallback), the
/// `reviewers_required` the flow uses (default 2), and per-stage total/decided/pending counts
/// derived from the assignment and decision rows. While the screening is still blinded
/// (`!completed`) no aggregate is returned: the counts are withheld as zero and
/// `blinded` is true (R20-B, `SCIENTIFIC-COMPAT.md`).
pub async fn screen_stages_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protocol_version_id: Uuid,
) -> Result<ScreenStagesProjection, ResearchCompatStoreError> {
    let definition: Option<Value> = sqlx::query_scalar(
        "SELECT definition FROM research_protocol_version WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(protocol_version_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(definition) = definition else {
        return Err(ResearchCompatStoreError::NotFound(
            "research protocol version",
        ));
    };
    let screening = definition.get("screening");
    let reviewers_required = screening
        .and_then(|screening| screening.get("reviewers_required"))
        .and_then(Value::as_i64)
        .filter(|count| *count >= 1)
        .unwrap_or(2);
    let mut declared: Vec<String> = screening
        .and_then(|screening| screening.get("stages"))
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(Value::as_str)
                .filter(|stage| matches!(*stage, "title_abstract" | "full_text"))
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    if declared.is_empty() {
        declared = vec!["title_abstract".to_owned(), "full_text".to_owned()];
    }

    let completed = match result_get_tx(&mut *conn, tenant, protocol_version_id).await {
        Ok(Some(_)) => true,
        Ok(None) | Err(ResearchScreeningStoreError::NotFound(_)) => false,
        Err(ResearchScreeningStoreError::Database(error)) => {
            return Err(ResearchCompatStoreError::Database(error));
        }
        Err(_) => {
            return Err(ResearchCompatStoreError::Invalid(
                "the screening result could not be read",
            ));
        }
    };

    // While the screening is still blinded no aggregate count is returned (R20-B): the counts
    // are withheld as zero and `blinded` tells the caller why.
    let blinded = !completed;
    let counts: Vec<(String, i64, i64)> = if blinded {
        Vec::new()
    } else {
        sqlx::query_as(
            "SELECT a.stage, count(*), \
                    count(*) FILTER (WHERE EXISTS ( \
                        SELECT 1 FROM research_screening_decision d \
                         WHERE d.tenant_id = a.tenant_id AND d.assignment_id = a.id \
                           AND NOT EXISTS ( \
                               SELECT 1 FROM research_screening_decision s \
                                WHERE s.tenant_id = d.tenant_id \
                                  AND s.supersedes_decision_id = d.id))) \
               FROM research_screening_assignment a \
              WHERE a.tenant_id = $1 AND a.protocol_version_id = $2 \
              GROUP BY a.stage",
        )
        .bind(tenant.as_uuid())
        .bind(protocol_version_id)
        .fetch_all(&mut *conn)
        .await?
    };

    let mut stages: Vec<ScreenStageRow> = Vec::with_capacity(declared.len());
    for stage in &declared {
        let (total, decided) = counts
            .iter()
            .find(|(row_stage, _, _)| row_stage == stage)
            .map(|(_, total, decided)| (*total, *decided))
            .unwrap_or((0, 0));
        stages.push(ScreenStageRow {
            stage: stage.clone(),
            reviewers_required,
            total,
            decided,
            pending: total - decided,
        });
    }
    let mut extra: Vec<String> = counts
        .iter()
        .map(|(stage, _, _)| stage.clone())
        .filter(|stage| !declared.contains(stage))
        .collect();
    extra.sort();
    for stage in extra {
        let (total, decided) = counts
            .iter()
            .find(|(row_stage, _, _)| row_stage == &stage)
            .map(|(_, total, decided)| (*total, *decided))
            .unwrap_or((0, 0));
        stages.push(ScreenStageRow {
            stage,
            reviewers_required,
            total,
            decided,
            pending: total - decided,
        });
    }
    Ok(ScreenStagesProjection {
        stages,
        completed,
        blinded,
    })
}

/// One `research_evidence_snapshot` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchEvidenceSnapshotRow {
    /// Row id.
    pub id: Uuid,
    /// The protocol version whose accepted evidence spine the snapshot pins.
    pub protocol_version_id: Uuid,
    /// The canonical snapshot manifest.
    pub manifest: Value,
    /// SHA-256 of the canonical manifest.
    pub content_hash: String,
    /// Members pinned (observations + claims + evidence rows).
    pub member_count: i32,
    /// `user | agent | service`.
    pub created_by_kind: String,
    /// The creating actor.
    pub created_by: Option<Uuid>,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

const SNAPSHOT_COLUMNS: &str = "id, protocol_version_id, manifest, content_hash, member_count, \
                                created_by_kind, created_by, created_at";

/// Assemble the canonical snapshot manifest over one protocol version's accepted evidence spine.
///
/// The manifest pins every accepted observation, every accepted claim and every evidence row
/// those rows rest on, ordered by id, with their content hashes; it returns the manifest and
/// its member count.
pub async fn evidence_snapshot_manifest_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protocol_version_id: Uuid,
    intended_use: Option<&str>,
) -> Result<(Value, i64), ResearchCompatStoreError> {
    let exists: Option<i32> = sqlx::query_scalar(
        "SELECT 1 FROM research_protocol_version WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(protocol_version_id)
    .fetch_optional(&mut *conn)
    .await?;
    if exists.is_none() {
        return Err(ResearchCompatStoreError::NotFound(
            "research protocol version",
        ));
    }
    let observations: Vec<(Uuid, String)> = sqlx::query_as(
        "SELECT id, content_hash FROM research_observation \
          WHERE tenant_id = $1 AND protocol_version_id = $2 AND state = 'accepted' \
          ORDER BY id",
    )
    .bind(tenant.as_uuid())
    .bind(protocol_version_id)
    .fetch_all(&mut *conn)
    .await?;
    let claims: Vec<(Uuid, String, String, Option<String>)> = sqlx::query_as(
        "SELECT id, kind, content_hash, interpretation_state FROM research_claim \
          WHERE tenant_id = $1 AND protocol_version_id = $2 AND state = 'accepted' \
          ORDER BY id",
    )
    .bind(tenant.as_uuid())
    .bind(protocol_version_id)
    .fetch_all(&mut *conn)
    .await?;
    let evidence: Vec<(Uuid, String, Option<Uuid>, Option<Uuid>)> = sqlx::query_as(
        "SELECT DISTINCT e.id, e.content_hash, e.research_source_id, e.document_id \
           FROM research_evidence e \
          WHERE e.tenant_id = $1 \
            AND (EXISTS ( \
                    SELECT 1 FROM research_observation o \
                     WHERE o.tenant_id = e.tenant_id AND o.evidence_id = e.id \
                       AND o.protocol_version_id = $2 AND o.state = 'accepted') \
              OR EXISTS ( \
                    SELECT 1 FROM research_claim_evidence ce \
                      JOIN research_claim c \
                        ON c.tenant_id = ce.tenant_id AND c.id = ce.claim_id \
                     WHERE ce.tenant_id = e.tenant_id AND ce.evidence_id = e.id \
                       AND c.protocol_version_id = $2 AND c.state = 'accepted')) \
          ORDER BY e.id",
    )
    .bind(tenant.as_uuid())
    .bind(protocol_version_id)
    .fetch_all(&mut *conn)
    .await?;

    let observation_rows: Vec<Value> = observations
        .iter()
        .map(|(id, hash)| json!({"id": id, "content_hash": hash}))
        .collect();
    let claim_rows: Vec<Value> = claims
        .iter()
        .map(|(id, kind, hash, interpretation_state)| {
            json!({
                "id": id,
                "kind": kind,
                "content_hash": hash,
                "interpretation_state": interpretation_state
            })
        })
        .collect();
    let evidence_rows: Vec<Value> = evidence
        .iter()
        .map(|(id, hash, source, document)| {
            json!({
                "id": id,
                "content_hash": hash,
                "research_source_id": source,
                "document_id": document
            })
        })
        .collect();
    let member_count = (observation_rows.len() + claim_rows.len() + evidence_rows.len()) as i64;
    // R20-F (S6): the snapshot records the gates it evaluated and the protocol/corpus pins it
    // was taken under, so a later reader can tell a fully gated snapshot from a partial one.
    let protocol_pin: Option<(i32, String, String)> = sqlx::query_as(
        "SELECT version_no, content_hash, status FROM research_protocol_version
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(protocol_version_id)
    .fetch_optional(&mut *conn)
    .await?;
    let corpus_pin: Option<(Uuid, Uuid, i32, Option<String>)> = sqlx::query_as(
        "SELECT v.id, v.corpus_id, v.version_no, v.content_hash
           FROM research_corpus_version v
           JOIN research_corpus c
             ON c.tenant_id = v.tenant_id AND c.id = v.corpus_id
           JOIN research_protocol_version pv
             ON pv.tenant_id = c.tenant_id AND pv.id = $2
           JOIN research_protocol p
             ON p.tenant_id = pv.tenant_id AND p.id = pv.protocol_id
          WHERE v.tenant_id = $1 AND p.project_id = c.project_id AND v.status = 'sealed'
          ORDER BY v.sealed_at DESC NULLS LAST, v.version_no DESC
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(protocol_version_id)
    .fetch_optional(&mut *conn)
    .await?;
    let screening_complete: bool = sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1 FROM research_screening_result
              WHERE tenant_id = $1 AND protocol_version_id = $2
         )",
    )
    .bind(tenant.as_uuid())
    .bind(protocol_version_id)
    .fetch_one(&mut *conn)
    .await?;
    let protocol_pinned = protocol_pin.is_some();
    let evidence_present = !evidence_rows.is_empty();
    let fully_gated = screening_complete && protocol_pinned && evidence_present;
    let protocol_value = protocol_pin
        .map(|(version_no, content_hash, status)| {
            json!({
                "version_id": protocol_version_id,
                "version_no": version_no,
                "content_hash": content_hash,
                "status": status
            })
        })
        .unwrap_or(Value::Null);
    let corpus_value = corpus_pin
        .map(|(version_id, corpus_id, version_no, content_hash)| {
            json!({
                "version_id": version_id,
                "corpus_id": corpus_id,
                "version_no": version_no,
                "content_hash": content_hash
            })
        })
        .unwrap_or(Value::Null);
    let manifest = json!({
        "schema": EVIDENCE_SNAPSHOT_SCHEMA,
        "hash_profile": crate::research_hash_profile::pin(),
        "protocol_version_id": protocol_version_id,
        "intended_use": intended_use.unwrap_or(""),
        "protocol": protocol_value,
        "corpus": corpus_value,
        "gates_evaluated": ["screening_complete", "protocol_pinned", "evidence_present"],
        "gates": {
            "screening_complete": screening_complete,
            "protocol_pinned": protocol_pinned,
            "evidence_present": evidence_present
        },
        "fully_gated": fully_gated,
        "observations": observation_rows,
        "claims": claim_rows,
        "evidence": evidence_rows
    });
    Ok((manifest, member_count))
}

/// Create one immutable evidence snapshot of a protocol version's accepted evidence spine.
///
/// Append-only: every call records a new snapshot row pinned by its manifest content hash.
pub async fn evidence_snapshot_create_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protocol_version_id: Uuid,
    intended_use: Option<&str>,
    created_by_kind: &str,
    created_by: Option<Uuid>,
) -> Result<ResearchEvidenceSnapshotRow, ResearchCompatStoreError> {
    if !matches!(created_by_kind, "user" | "agent" | "service") {
        return Err(ResearchCompatStoreError::Invalid(
            "created_by_kind is user, agent or service",
        ));
    }
    let (manifest, member_count) =
        evidence_snapshot_manifest_tx(&mut *conn, tenant, protocol_version_id, intended_use)
            .await?;
    let snapshot_hash = content_hash(&manifest);
    let sql = format!(
        "INSERT INTO research_evidence_snapshot \
             (tenant_id, protocol_version_id, manifest, content_hash, member_count, \
              created_by_kind, created_by) \
         VALUES ($1, $2, $3, $4, $5, $6, $7) \
         RETURNING {SNAPSHOT_COLUMNS}"
    );
    let row: ResearchEvidenceSnapshotRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(protocol_version_id)
        .bind(&manifest)
        .bind(&snapshot_hash)
        .bind(member_count as i32)
        .bind(created_by_kind)
        .bind(created_by)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row)
}

/// Read one evidence snapshot by id in the caller's tenant.
pub async fn evidence_snapshot_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    snapshot_id: Uuid,
) -> Result<ResearchEvidenceSnapshotRow, ResearchCompatStoreError> {
    let sql = format!(
        "SELECT {SNAPSHOT_COLUMNS} FROM research_evidence_snapshot \
          WHERE tenant_id = $1 AND id = $2"
    );
    let row: Option<ResearchEvidenceSnapshotRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(snapshot_id)
        .fetch_optional(&mut *conn)
        .await?;
    row.ok_or(ResearchCompatStoreError::NotFound(
        "research evidence snapshot",
    ))
}

/// List a protocol version's evidence snapshots, newest first.
pub async fn evidence_snapshot_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protocol_version_id: Uuid,
    limit: i64,
) -> Result<Vec<ResearchEvidenceSnapshotRow>, ResearchCompatStoreError> {
    let sql = format!(
        "SELECT {SNAPSHOT_COLUMNS} FROM research_evidence_snapshot \
          WHERE tenant_id = $1 AND protocol_version_id = $2 \
          ORDER BY created_at DESC, id DESC LIMIT $3"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(protocol_version_id)
        .bind(limit)
        .fetch_all(&mut *conn)
        .await?)
}

/// One `research_dedupe_run` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchDedupeRunRow {
    /// Row id.
    pub id: Uuid,
    /// The protocol version the pass ran over.
    pub protocol_version_id: Uuid,
    /// The pass configuration.
    pub config: Value,
    /// SHA-256 of the canonical configuration.
    pub config_hash: String,
    /// Candidate sources in the pass's clusters.
    pub candidate_count: i32,
    /// Clusters of the protocol version at record time.
    pub cluster_count: i32,
    /// `user | agent | service`.
    pub created_by_kind: String,
    /// The creating actor.
    pub created_by: Option<Uuid>,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

const DEDUPE_RUN_COLUMNS: &str = "id, protocol_version_id, config, config_hash, candidate_count, \
                                  cluster_count, created_by_kind, created_by, created_at";

/// Record one dedupe pass over a protocol version.
///
/// The counts are derived from the rows: the candidate sources are the distinct
/// `research_dedupe_member.research_source_id` values across the protocol version's clusters and
/// the cluster count is the protocol version's cluster rows. Append-only: every call records a
/// new run pinned by the configuration's content hash.
pub async fn dedupe_run_create_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protocol_version_id: Uuid,
    config: &Value,
    created_by_kind: &str,
    created_by: Option<Uuid>,
) -> Result<ResearchDedupeRunRow, ResearchCompatStoreError> {
    if !matches!(created_by_kind, "user" | "agent" | "service") {
        return Err(ResearchCompatStoreError::Invalid(
            "created_by_kind is user, agent or service",
        ));
    }
    if !config.is_object() {
        return Err(ResearchCompatStoreError::Invalid("config is a JSON object"));
    }
    let exists: Option<i32> = sqlx::query_scalar(
        "SELECT 1 FROM research_protocol_version WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(protocol_version_id)
    .fetch_optional(&mut *conn)
    .await?;
    if exists.is_none() {
        return Err(ResearchCompatStoreError::NotFound(
            "research protocol version",
        ));
    }
    let candidate_count: i64 = sqlx::query_scalar(
        "SELECT count(DISTINCT m.research_source_id) \
           FROM research_dedupe_member m \
           JOIN research_dedupe_cluster c \
             ON c.tenant_id = m.tenant_id AND c.id = m.cluster_id \
          WHERE m.tenant_id = $1 AND c.protocol_version_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(protocol_version_id)
    .fetch_one(&mut *conn)
    .await?;
    let cluster_count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM research_dedupe_cluster \
          WHERE tenant_id = $1 AND protocol_version_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(protocol_version_id)
    .fetch_one(&mut *conn)
    .await?;
    let config_hash = content_hash(config);
    let sql = format!(
        "INSERT INTO research_dedupe_run \
             (tenant_id, protocol_version_id, config, config_hash, candidate_count, \
              cluster_count, created_by_kind, created_by) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8) \
         RETURNING {DEDUPE_RUN_COLUMNS}"
    );
    let row: ResearchDedupeRunRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(protocol_version_id)
        .bind(config)
        .bind(&config_hash)
        .bind(candidate_count as i32)
        .bind(cluster_count as i32)
        .bind(created_by_kind)
        .bind(created_by)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row)
}

/// List a protocol version's dedupe runs, newest first.
pub async fn dedupe_run_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protocol_version_id: Uuid,
    limit: i64,
) -> Result<Vec<ResearchDedupeRunRow>, ResearchCompatStoreError> {
    let sql = format!(
        "SELECT {DEDUPE_RUN_COLUMNS} FROM research_dedupe_run \
          WHERE tenant_id = $1 AND protocol_version_id = $2 \
          ORDER BY created_at DESC, id DESC LIMIT $3"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(protocol_version_id)
        .bind(limit)
        .fetch_all(&mut *conn)
        .await?)
}

// ── R16-A: evidence snapshot verification ────────────────────────────────────────────────

/// The verification result of one evidence snapshot.
#[derive(Clone, Debug)]
pub struct EvidenceSnapshotVerifyReport {
    /// The snapshot verified.
    pub snapshot_id: Uuid,
    /// Whether the snapshot hash and every recorded member hash verified.
    pub verified: bool,
    /// Every mismatch found (empty when verified).
    pub mismatches: Vec<String>,
}

/// Recompute the snapshot hash over its recorded member hashes and compare it with the stored
/// snapshot hash, and re-check each recorded member row's content hash against the manifest.
/// Read-only; a missing snapshot is [`ResearchCompatStoreError::NotFound`].
pub async fn verify_evidence_snapshot_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    snapshot_id: Uuid,
) -> Result<EvidenceSnapshotVerifyReport, ResearchCompatStoreError> {
    let row = evidence_snapshot_get_tx(&mut *conn, tenant, snapshot_id).await?;
    let mut mismatches = Vec::new();
    let recomputed = content_hash(&row.manifest);
    if recomputed != row.content_hash {
        mismatches.push(format!(
            "snapshot hash {} does not match the canonical manifest hash {recomputed}",
            row.content_hash
        ));
    }
    let mut member_count = 0i64;
    for (kind, table) in [
        ("observations", "research_observation"),
        ("claims", "research_claim"),
        ("evidence", "research_evidence"),
    ] {
        let Some(members) = row.manifest.get(kind).and_then(Value::as_array) else {
            continue;
        };
        for member in members {
            member_count += 1;
            let id = member
                .get("id")
                .and_then(Value::as_str)
                .and_then(|text| Uuid::parse_str(text).ok());
            let recorded = member
                .get("content_hash")
                .and_then(Value::as_str)
                .unwrap_or("");
            let Some(id) = id else {
                mismatches.push(format!("{kind}: a member has no parseable id"));
                continue;
            };
            let sql = format!("SELECT content_hash FROM {table} WHERE tenant_id = $1 AND id = $2");
            let current: Option<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
                .bind(tenant.as_uuid())
                .bind(id)
                .fetch_optional(&mut *conn)
                .await?;
            match current {
                Some(current) if current == recorded => {}
                Some(current) => mismatches.push(format!(
                    "{kind} {id}: content hash {current} does not match recorded {recorded}"
                )),
                None => mismatches.push(format!("{kind} {id}: member row is missing")),
            }
        }
    }
    if member_count != i64::from(row.member_count) {
        mismatches.push(format!(
            "member_count: the manifest carries {member_count} members, the row records {}",
            row.member_count
        ));
    }
    Ok(EvidenceSnapshotVerifyReport {
        snapshot_id: row.id,
        verified: mismatches.is_empty(),
        mismatches,
    })
}
