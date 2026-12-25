#![forbid(unsafe_code)]
//! WP-M4.1 — the target discovery record store.
//!
//! One append-only `discovery_record` row records an M4.1 discovery/enrichment recording run:
//! the campaign and ICP target profile, the CRM board/lane/owner that received the typed
//! company/contact cards, and the payload naming each created card with the evidence documents
//! it cited. Every query binds `tenant_id` explicitly; the schema carries FORCE RLS and
//! migration 0261's trigger refuses UPDATE and DELETE.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use serde_json::Value;
use sqlx::{AssertSqlSafe, PgConnection};
use uuid::Uuid;

/// One `discovery_record` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct DiscoveryRecord {
    /// Row id.
    pub id: Uuid,
    /// The campaign the discovery run serves.
    pub campaign_id: Uuid,
    /// The ICP target profile the discovery targets.
    pub icp_profile_id: Uuid,
    /// The CRM board carrying the typed cards.
    pub board_id: Uuid,
    /// The lane the cards were born in.
    pub list_id: Uuid,
    /// The accountable owner (`app_user.id`).
    pub owner_id: Uuid,
    /// Number of typed company cards recorded.
    pub company_count: i32,
    /// Number of typed contact cards recorded.
    pub contact_count: i32,
    /// The immutable payload: companies, contacts and the evidence documents they cite.
    pub payload: Value,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
    /// Created at.
    pub created_at: DateTime<Utc>,
}

/// A discovery record to insert.
#[derive(Clone, Debug)]
pub struct NewDiscoveryRecord<'a> {
    /// The row id, minted by the caller so the cards can carry it in their meta.
    pub id: Uuid,
    /// The campaign the discovery run serves.
    pub campaign_id: Uuid,
    /// The ICP target profile the discovery targets.
    pub icp_profile_id: Uuid,
    /// The CRM board carrying the typed cards.
    pub board_id: Uuid,
    /// The lane the cards were born in.
    pub list_id: Uuid,
    /// The accountable owner.
    pub owner_id: Uuid,
    /// Number of typed company cards recorded.
    pub company_count: i32,
    /// Number of typed contact cards recorded.
    pub contact_count: i32,
    /// The immutable payload.
    pub payload: &'a Value,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
}

const DISCOVERY_COLUMNS: &str = "id, campaign_id, icp_profile_id, board_id, list_id, owner_id, \
                                 company_count, contact_count, payload, created_by, created_at";

/// Insert one append-only discovery record row.
pub async fn insert_discovery_record_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewDiscoveryRecord<'_>,
) -> Result<DiscoveryRecord, sqlx::Error> {
    let sql = format!(
        "INSERT INTO discovery_record
             (id, tenant_id, campaign_id, icp_profile_id, board_id, list_id, owner_id,
              company_count, contact_count, payload, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
         RETURNING {DISCOVERY_COLUMNS}"
    );
    sqlx::query_as::<_, DiscoveryRecord>(AssertSqlSafe(sql))
        .bind(new.id)
        .bind(tenant.as_uuid())
        .bind(new.campaign_id)
        .bind(new.icp_profile_id)
        .bind(new.board_id)
        .bind(new.list_id)
        .bind(new.owner_id)
        .bind(new.company_count)
        .bind(new.contact_count)
        .bind(new.payload)
        .bind(new.created_by)
        .fetch_one(&mut *conn)
        .await
}

/// Read one discovery record of one campaign in the caller's tenant.
pub async fn get_discovery_record_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    campaign_id: Uuid,
    record_id: Uuid,
) -> Result<Option<DiscoveryRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {DISCOVERY_COLUMNS} FROM discovery_record
          WHERE tenant_id = $1 AND campaign_id = $2 AND id = $3"
    );
    sqlx::query_as::<_, DiscoveryRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(campaign_id)
        .bind(record_id)
        .fetch_optional(&mut *conn)
        .await
}

/// One page of a campaign's discovery records in the caller's tenant, newest first.
pub async fn list_discovery_records_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    campaign_id: Uuid,
    cursor: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
) -> Result<Vec<DiscoveryRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {DISCOVERY_COLUMNS} FROM discovery_record
          WHERE tenant_id = $1
            AND campaign_id = $2
            AND ($3::timestamptz IS NULL OR (created_at, id) < ($3::timestamptz, $4::uuid))
          ORDER BY created_at DESC, id DESC
          LIMIT $5"
    );
    sqlx::query_as::<_, DiscoveryRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(campaign_id)
        .bind(cursor.map(|(at, _)| at))
        .bind(cursor.map(|(_, id)| id))
        .bind(limit.max(1))
        .fetch_all(&mut *conn)
        .await
}
