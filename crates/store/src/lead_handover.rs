#![forbid(unsafe_code)]
//! Lead qualification and handover records (M4 Wave D D4).
//!
//! A qualification is an append-only snapshot of the weighted criteria, the computed score,
//! the threshold and the band. A handover is the single immutable record per lead card that
//! carries the qualification snapshot and the named owner into the manual sales process.
//! Both tables carry RLS on `app_current_tenant()` and every query here also binds the tenant.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

/// The band a lead carries when its score meets the threshold.
pub const BAND_QUALIFIED: &str = "qualified";
/// The band a lead carries when its score is below the threshold.
pub const BAND_UNQUALIFIED: &str = "unqualified";

/// One `lead_qualification` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct QualificationRecord {
    /// The row id.
    pub id: Uuid,
    /// The lead card the qualification belongs to.
    pub card_id: Uuid,
    /// The weighted percentage score, 0–100.
    pub score: i16,
    /// The threshold the score was compared with, 0–100.
    pub threshold: i16,
    /// `qualified` or `unqualified`.
    pub band: String,
    /// The criteria snapshot.
    pub criteria: Value,
    /// The evidence snapshot, keyed by criterion.
    pub evidence: Value,
    /// The normalised address at qualification time.
    pub address: String,
    /// The source at qualification time.
    pub source: String,
    /// Whether the lead consented to contact at qualification time.
    pub consent_to_contact: bool,
    /// The user who recorded the qualification, when known.
    pub created_by: Option<Uuid>,
    /// When the qualification was recorded.
    pub created_at: DateTime<Utc>,
}

/// One `lead_handover` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct HandoverRecord {
    /// The row id.
    pub id: Uuid,
    /// The lead card handed over.
    pub card_id: Uuid,
    /// The qualification the handover snapshots.
    pub qualification_id: Uuid,
    /// The snapshot score.
    pub score: i16,
    /// The snapshot threshold.
    pub threshold: i16,
    /// The snapshot band (always `qualified`).
    pub band: String,
    /// The criteria snapshot.
    pub criteria: Value,
    /// The evidence snapshot.
    pub evidence: Value,
    /// The normalised address at handover time.
    pub address: String,
    /// The source at handover time.
    pub source: String,
    /// The active tenant member who owns the handover.
    pub owner_id: Uuid,
    /// The optional handover note.
    pub note: Option<String>,
    /// The user who recorded the handover, when known.
    pub created_by: Option<Uuid>,
    /// When the handover was recorded.
    pub created_at: DateTime<Utc>,
}

/// The lead facts read from a card's meta and custom fields.
#[derive(Clone, Debug, Default)]
pub struct LeadFacts {
    /// The address (meta `address`/`email`, then the `email`/`address` custom field).
    pub address: Option<String>,
    /// The source (meta `source`, then the `source` custom field).
    pub source: Option<String>,
    /// Whether consent to contact is recorded true.
    pub consent_to_contact: bool,
}

/// A qualification to insert.
#[derive(Clone, Debug)]
pub struct NewQualification<'a> {
    /// The lead card.
    pub card_id: Uuid,
    /// The weighted percentage score.
    pub score: i16,
    /// The threshold.
    pub threshold: i16,
    /// The band.
    pub band: &'a str,
    /// The criteria snapshot.
    pub criteria: Value,
    /// The evidence snapshot.
    pub evidence: Value,
    /// The normalised address.
    pub address: &'a str,
    /// The source.
    pub source: &'a str,
    /// Whether consent to contact is recorded.
    pub consent_to_contact: bool,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
}

/// A handover to insert.
#[derive(Clone, Debug)]
pub struct NewHandover<'a> {
    /// The lead card.
    pub card_id: Uuid,
    /// The qualification snapshot.
    pub qualification_id: Uuid,
    /// The score snapshot.
    pub score: i16,
    /// The threshold snapshot.
    pub threshold: i16,
    /// The band snapshot.
    pub band: &'a str,
    /// The criteria snapshot.
    pub criteria: Value,
    /// The evidence snapshot.
    pub evidence: Value,
    /// The normalised address.
    pub address: &'a str,
    /// The source.
    pub source: &'a str,
    /// The active tenant member who owns the handover.
    pub owner_id: Uuid,
    /// The optional handover note.
    pub note: Option<&'a str>,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
}

const QUALIFICATION_COLUMNS: &str = "id, card_id, score, threshold, band, criteria, evidence, \
                                     address, source, consent_to_contact, created_by, created_at";
const HANDOVER_COLUMNS: &str = "id, card_id, qualification_id, score, threshold, band, criteria, \
                                evidence, address, source, owner_id, note, created_by, created_at";

fn value_string(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.trim().to_owned()).filter(|text| !text.is_empty()),
        Value::Bool(flag) => Some(flag.to_string()),
        _ => None,
    }
}

fn value_bool(value: &Value) -> Option<bool> {
    match value {
        Value::Bool(flag) => Some(*flag),
        Value::String(text) => match text.trim().to_ascii_lowercase().as_str() {
            "true" | "1" | "yes" => Some(true),
            "false" | "0" | "no" => Some(false),
            _ => None,
        },
        Value::Number(number) => number.as_i64().map(|number| number != 0),
        _ => None,
    }
}

/// Read a lead card's facts from its meta and its custom fields.
///
/// `None` means the card does not exist in this tenant. `lead.capture` stores `address`, `source`
/// and `consent_to_contact` in the meta, which no action edits. People edit the custom fields, so
/// an `email` field replaces the address of the meta, also when it was made blank. An `address`
/// field may be a postal address: it counts only for a card whose meta has no address and whose
/// `email` field gives none. Consent needs a yes, and a no in either place wins: a withdrawal
/// counts wherever it was recorded.
pub async fn lead_facts_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
) -> Result<Option<LeadFacts>, sqlx::Error> {
    let meta: Option<Value> =
        sqlx::query_scalar("SELECT meta FROM card WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(card_id)
            .fetch_optional(&mut *conn)
            .await?;
    let Some(meta) = meta else {
        return Ok(None);
    };
    let mut facts = LeadFacts::default();
    let mut consents: Vec<bool> = Vec::new();
    if let Value::Object(map) = &meta {
        facts.address = map
            .get("address")
            .and_then(value_string)
            .or_else(|| map.get("email").and_then(value_string));
        facts.source = map.get("source").and_then(value_string);
        consents.extend(map.get("consent_to_contact").and_then(recorded_consent));
    }

    // `email` sorts before `address`, so it is read first.
    let rows: Vec<(String, Value)> = sqlx::query_as(
        "SELECT f.name, v.content
           FROM custom_field_value v
           JOIN custom_field f
             ON f.tenant_id = v.tenant_id AND f.id = v.custom_field_id
          WHERE v.tenant_id = $1 AND v.card_id = $2
            AND f.name IN ('email', 'address', 'source', 'consent_to_contact')
          ORDER BY f.name DESC",
    )
    .bind(tenant.as_uuid())
    .bind(card_id)
    .fetch_all(&mut *conn)
    .await?;
    let address_in_meta = facts.address.is_some();
    for (name, content) in rows {
        match name.as_str() {
            "email" if !content.is_null() => facts.address = value_string(&content),
            "address" if !address_in_meta && facts.address.is_none() => {
                facts.address = value_string(&content);
            }
            "source" if facts.source.is_none() => {
                facts.source = value_string(&content);
            }
            "consent_to_contact" => consents.extend(recorded_consent(&content)),
            _ => {}
        }
    }
    facts.consent_to_contact = !consents.is_empty() && !consents.contains(&false);
    Ok(Some(facts))
}

/// What one place says about consent. Nothing is recorded in a null; a value that is not
/// readable as a yes is a no.
fn recorded_consent(value: &Value) -> Option<bool> {
    (!value.is_null()).then(|| value_bool(value).unwrap_or(false))
}

/// Whether a lead may be contacted now, and where.
#[derive(Clone, Debug)]
pub struct LeadContact {
    /// The address on the card now, as recorded.
    pub address: Option<String>,
    /// Consent: the card says yes, and neither its typed `lead` row nor its latest qualification
    /// says no.
    pub consent: bool,
}

/// The one check before anybody contacts a lead; `None` when the card does not exist.
///
/// The card is the record people change. The typed `lead` row and the qualifications are copies
/// from an earlier moment: they can hold consent back, but never grant it, and their address is
/// never used for sending.
pub async fn lead_contact_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
) -> Result<Option<LeadContact>, sqlx::Error> {
    let Some(facts) = lead_facts_tx(&mut *conn, tenant, card_id).await? else {
        return Ok(None);
    };
    let held_back: bool = sqlx::query_scalar(
        "SELECT EXISTS (
            SELECT 1 FROM lead
             WHERE tenant_id = $1 AND card_id = $2 AND NOT consent_to_contact
         ) OR coalesce((
            SELECT NOT consent_to_contact FROM lead_qualification
             WHERE tenant_id = $1 AND card_id = $2
             ORDER BY created_at DESC, id DESC
             LIMIT 1
         ), false)",
    )
    .bind(tenant.as_uuid())
    .bind(card_id)
    .fetch_one(&mut *conn)
    .await?;
    Ok(Some(LeadContact {
        address: facts.address,
        consent: facts.consent_to_contact && !held_back,
    }))
}

/// Whether a normalised address is on the tenant's suppression list.
pub async fn is_suppressed_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    address: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS(
            SELECT 1 FROM email_suppression WHERE tenant_id = $1 AND address = $2
         )",
    )
    .bind(tenant.as_uuid())
    .bind(address)
    .fetch_one(&mut *conn)
    .await
}

/// Whether a user is an active member of this tenant.
pub async fn is_active_member_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    user_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS(
            SELECT 1
              FROM membership m
              JOIN app_user u ON u.id = m.user_id
             WHERE m.tenant_id = $1 AND m.user_id = $2 AND u.status = 'active'
         )",
    )
    .bind(tenant.as_uuid())
    .bind(user_id)
    .fetch_one(&mut *conn)
    .await
}

/// Insert one qualification snapshot.
pub async fn insert_qualification_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewQualification<'_>,
) -> Result<QualificationRecord, sqlx::Error> {
    let sql = format!(
        "INSERT INTO lead_qualification
             (tenant_id, card_id, score, threshold, band, criteria, evidence, address, source,
              consent_to_contact, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
         RETURNING {QUALIFICATION_COLUMNS}"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.card_id)
        .bind(input.score)
        .bind(input.threshold)
        .bind(input.band)
        .bind(&input.criteria)
        .bind(&input.evidence)
        .bind(input.address)
        .bind(input.source)
        .bind(input.consent_to_contact)
        .bind(input.created_by)
        .fetch_one(&mut *conn)
        .await
}

/// The latest qualification for a card, newest first.
pub async fn latest_qualification_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
) -> Result<Option<QualificationRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {QUALIFICATION_COLUMNS}
           FROM lead_qualification
          WHERE tenant_id = $1 AND card_id = $2
          ORDER BY created_at DESC, id DESC
          LIMIT 1"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(card_id)
        .fetch_optional(&mut *conn)
        .await
}

/// Read one qualification by id.
pub async fn get_qualification_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<QualificationRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {QUALIFICATION_COLUMNS} FROM lead_qualification
          WHERE tenant_id = $1 AND id = $2"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await
}

/// Insert the one handover record for a lead card.
pub async fn insert_handover_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewHandover<'_>,
) -> Result<HandoverRecord, sqlx::Error> {
    let sql = format!(
        "INSERT INTO lead_handover
             (tenant_id, card_id, qualification_id, score, threshold, band, criteria, evidence,
              address, source, owner_id, note, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
         RETURNING {HANDOVER_COLUMNS}"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.card_id)
        .bind(input.qualification_id)
        .bind(input.score)
        .bind(input.threshold)
        .bind(input.band)
        .bind(&input.criteria)
        .bind(&input.evidence)
        .bind(input.address)
        .bind(input.source)
        .bind(input.owner_id)
        .bind(input.note)
        .bind(input.created_by)
        .fetch_one(&mut *conn)
        .await
}

/// The handover for a card, when one exists.
pub async fn get_handover_by_card_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
) -> Result<Option<HandoverRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {HANDOVER_COLUMNS} FROM lead_handover
          WHERE tenant_id = $1 AND card_id = $2"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(card_id)
        .fetch_optional(&mut *conn)
        .await
}

/// Read one handover by id.
pub async fn get_handover_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<HandoverRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {HANDOVER_COLUMNS} FROM lead_handover
          WHERE tenant_id = $1 AND id = $2"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await
}

/// One keyset page of handovers, newest first.
pub async fn list_handovers_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Option<Uuid>,
    owner_id: Option<Uuid>,
    cursor: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
) -> Result<Vec<HandoverRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {HANDOVER_COLUMNS}
           FROM lead_handover
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR card_id = $2)
            AND ($3::uuid IS NULL OR owner_id = $3)
            AND ($4::timestamptz IS NULL OR (created_at, id) < ($4, $5))
          ORDER BY created_at DESC, id DESC
          LIMIT $6"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(card_id)
        .bind(owner_id)
        .bind(cursor.map(|(at, _)| at))
        .bind(cursor.map(|(_, id)| id))
        .bind(limit)
        .fetch_all(&mut *conn)
        .await
}
