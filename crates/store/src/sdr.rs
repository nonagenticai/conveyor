#![forbid(unsafe_code)]
//! Conversational SDR records (Wave E.1, migration `0248_sdr_conversation.sql`).
//!
//! Four tables and the typed reads/writes the `sdr.*` actions use:
//!
//! * `sdr_policy` — the tenant's SDR conversation policy (threshold, allowed channels, required
//!   criterion keys). `no_outbound_send` is pinned true by CHECK.
//! * `sdr_conversation_export` — the immutable export receipt keyed by
//!   `(tenant, conversation, content hash)`; an identical replay returns the existing row.
//! * `sdr_qualification` — append-only qualification-loop snapshots, each naming the reused
//!   `lead_qualification` row the existing `lead.handover` seam reads.
//! * `sdr_handover` — the one conversation→handover record per conversation, linking the
//!   conversation, the SDR qualification, the `lead_qualification` and the one immutable
//!   `lead_handover` row.
//!
//! Every table carries RLS ENABLE + FORCE on `app_current_tenant()` (migration 0248) and every
//! query here also binds `tenant_id` explicitly.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use serde_json::Value;
use sqlx::{AssertSqlSafe, PgConnection};
use uuid::Uuid;

use crate::copilot::{TURN_COLUMNS, Turn};

/// The policy key the SDR actions use when the caller names none.
pub const DEFAULT_POLICY_KEY: &str = "default";

/// The default qualification threshold, matching `lead.qualify`'s default.
pub const DEFAULT_THRESHOLD: i16 = 60;

/// The columns every `sdr_policy` row carries.
pub const POLICY_COLUMNS: &str = "id, policy_key, qualification_threshold, allowed_channels, \
                                  required_criteria, no_outbound_send, version, created_by, \
                                  created_at, updated_at";

/// The columns every `sdr_conversation_export` row carries.
pub const EXPORT_COLUMNS: &str = "id, conversation_id, content_hash, format, turn_count, payload, \
                                  created_by, created_at";

/// The columns every `sdr_qualification` row carries.
pub const QUALIFICATION_COLUMNS: &str = "id, conversation_id, card_id, policy_id, policy_version, \
                                         lead_qualification_id, score, threshold, band, criteria, \
                                         evidence, consent_to_contact, created_by, created_at";

/// The columns every `sdr_handover` row carries.
pub const HANDOVER_COLUMNS: &str = "id, conversation_id, card_id, sdr_qualification_id, \
                                    lead_qualification_id, lead_handover_id, owner_id, policy_id, \
                                    note, no_outbound_send, created_by, created_at";

/// One `sdr_policy` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct SdrPolicyRecord {
    /// Row id.
    pub id: Uuid,
    /// Caller-owned policy key, unique per tenant.
    pub policy_key: String,
    /// The weighted-criteria qualification threshold, 0–100.
    pub qualification_threshold: i16,
    /// Channels the SDR accepts (a JSON array of non-blank strings).
    pub allowed_channels: Value,
    /// Criterion keys the qualification loop requires (a JSON array of strings).
    pub required_criteria: Value,
    /// The boundary invariant: always true.
    pub no_outbound_send: bool,
    /// Monotonic policy revision; bumped on every update.
    pub version: i32,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// Last mutation instant.
    pub updated_at: DateTime<Utc>,
}

/// A policy to insert or update by `(tenant_id, policy_key)`.
#[derive(Clone, Debug)]
pub struct NewSdrPolicy<'a> {
    /// The policy key.
    pub policy_key: &'a str,
    /// The threshold, 0–100.
    pub qualification_threshold: i16,
    /// Allowed channels, a JSON array of strings.
    pub allowed_channels: &'a Value,
    /// Required criterion keys, a JSON array of strings.
    pub required_criteria: &'a Value,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
}

/// One `sdr_conversation_export` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct SdrExportRecord {
    /// Row id.
    pub id: Uuid,
    /// The exported conversation.
    pub conversation_id: Uuid,
    /// Hex SHA-256 of the canonical export payload.
    pub content_hash: String,
    /// `json` or `jsonl`.
    pub format: String,
    /// Number of turns in the export.
    pub turn_count: i32,
    /// The immutable export payload.
    pub payload: Value,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

/// An export to insert idempotently on `(tenant_id, conversation_id, content_hash)`.
#[derive(Clone, Debug)]
pub struct NewSdrExport<'a> {
    /// The exported conversation.
    pub conversation_id: Uuid,
    /// Hex SHA-256 of the canonical payload.
    pub content_hash: &'a str,
    /// `json` or `jsonl`.
    pub format: &'a str,
    /// Number of turns in the export.
    pub turn_count: i32,
    /// The export payload.
    pub payload: &'a Value,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
}

/// One `sdr_qualification` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct SdrQualificationRecord {
    /// Row id.
    pub id: Uuid,
    /// The conversation the loop scored.
    pub conversation_id: Uuid,
    /// The lead card the conversation is qualified against.
    pub card_id: Uuid,
    /// The policy row the snapshot used.
    pub policy_id: Uuid,
    /// The policy revision the snapshot used.
    pub policy_version: i32,
    /// The reused `lead_qualification` row.
    pub lead_qualification_id: Uuid,
    /// The weighted percentage score, 0–100.
    pub score: i16,
    /// The threshold the score was compared with.
    pub threshold: i16,
    /// `qualified` or `unqualified`.
    pub band: String,
    /// The criteria snapshot.
    pub criteria: Value,
    /// The evidence snapshot, keyed by criterion.
    pub evidence: Value,
    /// Consent to contact recorded at qualification time.
    pub consent_to_contact: bool,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
    /// Recording instant.
    pub created_at: DateTime<Utc>,
}

/// An SDR qualification snapshot to append.
#[derive(Clone, Debug)]
pub struct NewSdrQualification<'a> {
    /// The conversation.
    pub conversation_id: Uuid,
    /// The lead card.
    pub card_id: Uuid,
    /// The policy row.
    pub policy_id: Uuid,
    /// The policy revision.
    pub policy_version: i32,
    /// The reused `lead_qualification` row.
    pub lead_qualification_id: Uuid,
    /// The score, 0–100.
    pub score: i16,
    /// The threshold, 0–100.
    pub threshold: i16,
    /// The band.
    pub band: &'a str,
    /// The criteria snapshot.
    pub criteria: &'a Value,
    /// The evidence snapshot.
    pub evidence: &'a Value,
    /// Consent to contact recorded at qualification time.
    pub consent_to_contact: bool,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
}

/// One `sdr_handover` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct SdrHandoverRecord {
    /// Row id.
    pub id: Uuid,
    /// The conversation the handover came from.
    pub conversation_id: Uuid,
    /// The lead card handed over.
    pub card_id: Uuid,
    /// The SDR qualification snapshot the procedure used.
    pub sdr_qualification_id: Uuid,
    /// The reused `lead_qualification` row.
    pub lead_qualification_id: Uuid,
    /// The one immutable `lead_handover` row.
    pub lead_handover_id: Uuid,
    /// The active tenant member who owns the handover.
    pub owner_id: Uuid,
    /// The policy row in force.
    pub policy_id: Uuid,
    /// The optional handover note.
    pub note: Option<String>,
    /// The boundary invariant: always true.
    pub no_outbound_send: bool,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
    /// Recording instant.
    pub created_at: DateTime<Utc>,
}

/// A conversation→handover procedure record to insert.
#[derive(Clone, Debug)]
pub struct NewSdrHandover<'a> {
    /// The conversation.
    pub conversation_id: Uuid,
    /// The lead card.
    pub card_id: Uuid,
    /// The SDR qualification snapshot.
    pub sdr_qualification_id: Uuid,
    /// The reused `lead_qualification` row.
    pub lead_qualification_id: Uuid,
    /// The one immutable `lead_handover` row.
    pub lead_handover_id: Uuid,
    /// The handover owner.
    pub owner_id: Uuid,
    /// The policy row in force.
    pub policy_id: Uuid,
    /// The optional note.
    pub note: Option<&'a str>,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
}

/// Insert or update the tenant's policy by `(tenant_id, policy_key)`.
///
/// An existing row keeps its id, bumps `version` by one and records the new settings; the
/// `no_outbound_send` column stays at its CHECK-pinned true default.
pub async fn upsert_policy_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewSdrPolicy<'_>,
) -> Result<SdrPolicyRecord, sqlx::Error> {
    let sql = format!(
        "INSERT INTO sdr_policy
             (tenant_id, policy_key, qualification_threshold, allowed_channels,
              required_criteria, created_by)
         VALUES ($1, $2, $3, $4, $5, $6)
         ON CONFLICT (tenant_id, policy_key) DO UPDATE SET
             qualification_threshold = EXCLUDED.qualification_threshold,
             allowed_channels = EXCLUDED.allowed_channels,
             required_criteria = EXCLUDED.required_criteria,
             version = sdr_policy.version + 1,
             created_by = COALESCE(EXCLUDED.created_by, sdr_policy.created_by),
             updated_at = now()
         RETURNING {POLICY_COLUMNS}"
    );
    sqlx::query_as::<_, SdrPolicyRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.policy_key)
        .bind(input.qualification_threshold)
        .bind(input.allowed_channels)
        .bind(input.required_criteria)
        .bind(input.created_by)
        .fetch_one(&mut *conn)
        .await
}

/// Read one policy by its tenant-scoped key.
pub async fn get_policy_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    policy_key: &str,
) -> Result<Option<SdrPolicyRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {POLICY_COLUMNS} FROM sdr_policy
          WHERE tenant_id = $1 AND policy_key = $2"
    );
    sqlx::query_as::<_, SdrPolicyRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(policy_key)
        .fetch_optional(&mut *conn)
        .await
}

/// Read one policy by its row id.
pub async fn get_policy_by_id_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<SdrPolicyRecord>, sqlx::Error> {
    let sql = format!("SELECT {POLICY_COLUMNS} FROM sdr_policy WHERE tenant_id = $1 AND id = $2");
    sqlx::query_as::<_, SdrPolicyRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await
}

/// Insert an export snapshot, or return the existing snapshot for the same content hash.
///
/// The second tuple element is `true` when the identical snapshot already existed and this
/// call wrote nothing (an idempotent replay). The unique index on
/// `(tenant_id, conversation_id, content_hash)` is the arbiter.
pub async fn insert_or_replay_export_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewSdrExport<'_>,
) -> Result<(SdrExportRecord, bool), sqlx::Error> {
    let insert_sql = format!(
        "INSERT INTO sdr_conversation_export
             (tenant_id, conversation_id, content_hash, format, turn_count, payload, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         ON CONFLICT (tenant_id, conversation_id, content_hash) DO NOTHING
         RETURNING {EXPORT_COLUMNS}"
    );
    let inserted: Option<SdrExportRecord> = sqlx::query_as(AssertSqlSafe(insert_sql))
        .bind(tenant.as_uuid())
        .bind(input.conversation_id)
        .bind(input.content_hash)
        .bind(input.format)
        .bind(input.turn_count)
        .bind(input.payload)
        .bind(input.created_by)
        .fetch_optional(&mut *conn)
        .await?;
    if let Some(row) = inserted {
        return Ok((row, false));
    }
    let select_sql = format!(
        "SELECT {EXPORT_COLUMNS} FROM sdr_conversation_export
          WHERE tenant_id = $1 AND conversation_id = $2 AND content_hash = $3"
    );
    let existing: SdrExportRecord = sqlx::query_as(AssertSqlSafe(select_sql))
        .bind(tenant.as_uuid())
        .bind(input.conversation_id)
        .bind(input.content_hash)
        .fetch_one(&mut *conn)
        .await?;
    Ok((existing, true))
}

/// Read every turn of a conversation in ascending `seq` order.
///
/// The export is a full transcript snapshot; `turns_page` is the paginated copilot read and
/// takes a caller-chosen limit, so the export uses this unbounded ordered read instead.
pub async fn all_conversation_turns_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    conversation_id: Uuid,
) -> Result<Vec<Turn>, sqlx::Error> {
    let sql = format!(
        "SELECT {TURN_COLUMNS} FROM conversation_turn
          WHERE tenant_id = $1 AND conversation_id = $2
          ORDER BY seq ASC"
    );
    sqlx::query_as::<_, Turn>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(conversation_id)
        .fetch_all(&mut *conn)
        .await
}

/// Append one SDR qualification snapshot.
pub async fn insert_sdr_qualification_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewSdrQualification<'_>,
) -> Result<SdrQualificationRecord, sqlx::Error> {
    let sql = format!(
        "INSERT INTO sdr_qualification
             (tenant_id, conversation_id, card_id, policy_id, policy_version,
              lead_qualification_id, score, threshold, band, criteria, evidence,
              consent_to_contact, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
         RETURNING {QUALIFICATION_COLUMNS}"
    );
    sqlx::query_as::<_, SdrQualificationRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.conversation_id)
        .bind(input.card_id)
        .bind(input.policy_id)
        .bind(input.policy_version)
        .bind(input.lead_qualification_id)
        .bind(input.score)
        .bind(input.threshold)
        .bind(input.band)
        .bind(input.criteria)
        .bind(input.evidence)
        .bind(input.consent_to_contact)
        .bind(input.created_by)
        .fetch_one(&mut *conn)
        .await
}

/// Read one SDR qualification by id.
pub async fn get_sdr_qualification_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<SdrQualificationRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {QUALIFICATION_COLUMNS} FROM sdr_qualification
          WHERE tenant_id = $1 AND id = $2"
    );
    sqlx::query_as::<_, SdrQualificationRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await
}

/// The latest SDR qualification for a conversation, newest first.
pub async fn latest_sdr_qualification_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    conversation_id: Uuid,
) -> Result<Option<SdrQualificationRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {QUALIFICATION_COLUMNS} FROM sdr_qualification
          WHERE tenant_id = $1 AND conversation_id = $2
          ORDER BY created_at DESC, id DESC
          LIMIT 1"
    );
    sqlx::query_as::<_, SdrQualificationRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(conversation_id)
        .fetch_optional(&mut *conn)
        .await
}

/// Insert the one conversation→handover record for a conversation.
pub async fn insert_sdr_handover_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewSdrHandover<'_>,
) -> Result<SdrHandoverRecord, sqlx::Error> {
    let sql = format!(
        "INSERT INTO sdr_handover
             (tenant_id, conversation_id, card_id, sdr_qualification_id,
              lead_qualification_id, lead_handover_id, owner_id, policy_id, note, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
         RETURNING {HANDOVER_COLUMNS}"
    );
    sqlx::query_as::<_, SdrHandoverRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.conversation_id)
        .bind(input.card_id)
        .bind(input.sdr_qualification_id)
        .bind(input.lead_qualification_id)
        .bind(input.lead_handover_id)
        .bind(input.owner_id)
        .bind(input.policy_id)
        .bind(input.note)
        .bind(input.created_by)
        .fetch_one(&mut *conn)
        .await
}

/// The SDR handover record for a conversation, when one exists.
pub async fn get_sdr_handover_by_conversation_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    conversation_id: Uuid,
) -> Result<Option<SdrHandoverRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {HANDOVER_COLUMNS} FROM sdr_handover
          WHERE tenant_id = $1 AND conversation_id = $2"
    );
    sqlx::query_as::<_, SdrHandoverRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(conversation_id)
        .fetch_optional(&mut *conn)
        .await
}
