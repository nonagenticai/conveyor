//! The SAFe levels above and below the programme (#1595 P2; SPEC_V2 §8.2 D79, proposed).
//!
//! A **value stream** groups programmes under a portfolio; a **team** is a persistent row that
//! outlives a PI; a **tranche is the ART** and teams join it through `tranche_team`.
//!
//! Every query is a `_tx` function on the caller's scoped connection, and every scope/parent id
//! is resolved **in the caller's tenant before the write** — a single-column FK bypasses RLS, so
//! a foreign id would otherwise insert cleanly (CONTRACT §2). The module writes no event:
//! `conveyor_actions::portfolio::emit_portfolio_event` appends the one `portfolio.changed` row per
//! mutation in the same transaction, the same rule the rest of the portfolio surface follows.
//!
//! The lists are unpaged: value streams and teams are small tenant-owned vocabularies, like
//! `positions.list` and the programme baselines.

use chrono::{DateTime, Utc};
use conveyor_domain::{TenantId, Version};
use serde_json::Value;
use sqlx::{AssertSqlSafe, PgConnection};
use uuid::Uuid;

use crate::parent::{Parent, ParentError, ensure_optional_parent_tx};
use crate::version_of;

/// Why a value-stream, team or membership read/write failed.
#[derive(Debug, thiserror::Error)]
pub enum SafeLevelStoreError {
    /// No such row in this tenant.
    #[error("the {0} does not exist in this tenant")]
    NotFound(&'static str),
    /// The row moved; the caller's `If-Match` precondition is stale.
    #[error("the row is at version {current}, not the expected version")]
    VersionMismatch {
        /// The version the row holds now.
        current: Version,
    },
    /// The value stream does not belong to the portfolio the programme is placed in.
    #[error("value stream {value_stream} is not in portfolio {portfolio}")]
    ValueStreamOutsidePortfolio {
        /// The value stream the caller named.
        value_stream: Uuid,
        /// The portfolio it must belong to.
        portfolio: Uuid,
    },
    /// A feature in the tranche names the team; the membership cannot be removed first.
    #[error("team {team} is named by a feature in tranche {tranche}")]
    TeamInUseByFeature {
        /// The team the caller tried to remove.
        team: Uuid,
        /// The tranche whose feature names it.
        tranche: Uuid,
    },
    /// A referenced parent does not exist in this tenant.
    #[error(transparent)]
    Parent(#[from] ParentError),
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

/// One row of a static table must resolve in this tenant (a parent id, not user SQL).
async fn ensure_exists_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    table: &'static str,
    id: Uuid,
    what: &'static str,
) -> Result<(), SafeLevelStoreError> {
    let sql = format!("SELECT EXISTS (SELECT 1 FROM {table} WHERE tenant_id = $1 AND id = $2)");
    let present: bool = sqlx::query_scalar(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;
    if present {
        Ok(())
    } else {
        Err(SafeLevelStoreError::NotFound(what))
    }
}

// ── value streams ────────────────────────────────────────────────────────────────────────

/// A value stream as the `value_streams.*` actions return it.
#[derive(Clone, Debug, PartialEq)]
pub struct ValueStreamRecord {
    /// The row id.
    pub id: Uuid,
    /// The portfolio the value stream belongs to.
    pub portfolio_id: Uuid,
    /// The key, unique within the portfolio.
    pub key: String,
    /// Display name; unique within the portfolio.
    pub name: String,
    /// `active | paused | closed`.
    pub status: String,
    /// The accountable user.
    pub owner_user_id: Option<Uuid>,
    /// Free metadata, read and written whole.
    pub meta: Value,
    /// The optimistic-concurrency version (`ETag`).
    pub version: Version,
    /// When the row was created.
    pub created_at: DateTime<Utc>,
    /// When the row last changed.
    pub updated_at: DateTime<Utc>,
}

/// A value stream to create.
#[derive(Clone, Debug)]
pub struct NewValueStreamRow {
    /// The portfolio it belongs to.
    pub portfolio_id: Uuid,
    /// The key, unique within the portfolio.
    pub key: String,
    /// Display name; unique within the portfolio.
    pub name: String,
    /// Free-text status; `active` when absent.
    pub status: Option<String>,
    /// The accountable user.
    pub owner_user_id: Option<Uuid>,
    /// Free metadata; `{}` when absent.
    pub meta: Value,
}

/// The editable fields of a value stream. `None` leaves the column unchanged; `key` and
/// `portfolio_id` are identity, not editable fields.
#[derive(Clone, Debug, Default)]
pub struct ValueStreamPatch {
    /// The new display name.
    pub name: Option<String>,
    /// The new status.
    pub status: Option<String>,
    /// The new accountable user.
    pub owner_user_id: Option<Uuid>,
    /// The new metadata.
    pub meta: Option<Value>,
}

#[derive(Debug, sqlx::FromRow)]
struct ValueStreamRow {
    id: Uuid,
    portfolio_id: Uuid,
    key: String,
    name: String,
    status: String,
    owner_user_id: Option<Uuid>,
    meta: Value,
    version: i64,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<ValueStreamRow> for ValueStreamRecord {
    fn from(row: ValueStreamRow) -> Self {
        Self {
            id: row.id,
            portfolio_id: row.portfolio_id,
            key: row.key,
            name: row.name,
            status: row.status,
            owner_user_id: row.owner_user_id,
            meta: row.meta,
            version: version_of(row.version),
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

const VALUE_STREAM_COLUMNS: &str =
    "id, portfolio_id, key, name, status, owner_user_id, meta, version, created_at, updated_at";

/// Insert a value stream inside the caller's transaction.
pub async fn create_value_stream_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewValueStreamRow,
) -> Result<ValueStreamRecord, SafeLevelStoreError> {
    ensure_exists_tx(conn, tenant, "portfolio", input.portfolio_id, "portfolio").await?;
    ensure_optional_parent_tx(&mut *conn, tenant, Parent::AppUser, input.owner_user_id).await?;
    let sql = format!(
        "INSERT INTO value_stream (tenant_id, portfolio_id, key, name, status, owner_user_id, meta)
         VALUES ($1, $2, $3, $4, coalesce($5, 'active'), $6, $7)
         RETURNING {VALUE_STREAM_COLUMNS}"
    );
    let row: ValueStreamRow = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.portfolio_id)
        .bind(&input.key)
        .bind(&input.name)
        .bind(&input.status)
        .bind(input.owner_user_id)
        .bind(&input.meta)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row.into())
}

/// Read one value stream inside the caller's tenant; another tenant's id is `None`.
pub async fn get_value_stream_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<ValueStreamRecord>, SafeLevelStoreError> {
    let sql =
        format!("SELECT {VALUE_STREAM_COLUMNS} FROM value_stream WHERE tenant_id = $1 AND id = $2");
    let row: Option<ValueStreamRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row.map(Into::into))
}

/// Apply an edit guarded by `expected_version`, or write nothing.
pub async fn update_value_stream_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: Version,
    patch: &ValueStreamPatch,
) -> Result<ValueStreamRecord, SafeLevelStoreError> {
    ensure_optional_parent_tx(&mut *conn, tenant, Parent::AppUser, patch.owner_user_id).await?;
    let sql = format!(
        "SELECT {VALUE_STREAM_COLUMNS} FROM value_stream
          WHERE tenant_id = $1 AND id = $2 FOR UPDATE"
    );
    let row: Option<ValueStreamRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    let current: ValueStreamRecord = row
        .ok_or(SafeLevelStoreError::NotFound("value stream"))?
        .into();
    if current.version != expected_version {
        return Err(SafeLevelStoreError::VersionMismatch {
            current: current.version,
        });
    }
    let sql = format!(
        "UPDATE value_stream
            SET name = COALESCE($3, name),
                status = COALESCE($4, status),
                owner_user_id = COALESCE($5, owner_user_id),
                meta = COALESCE($6, meta),
                version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2
         RETURNING {VALUE_STREAM_COLUMNS}"
    );
    let row: Option<ValueStreamRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(patch.name.as_deref())
        .bind(patch.status.as_deref())
        .bind(patch.owner_user_id)
        .bind(patch.meta.as_ref())
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row
        .ok_or(SafeLevelStoreError::NotFound("value stream"))?
        .into())
}

/// Every value stream of the tenant, optionally narrowed to one portfolio.
pub async fn list_value_streams_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    portfolio_id: Option<Uuid>,
) -> Result<Vec<ValueStreamRecord>, SafeLevelStoreError> {
    let sql = format!(
        "SELECT {VALUE_STREAM_COLUMNS} FROM value_stream
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR portfolio_id = $2)
          ORDER BY key, id"
    );
    let rows: Vec<ValueStreamRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(portfolio_id)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

/// The portfolio's `default` value stream id, created on demand.
///
/// The migration backfills one per existing portfolio and the `programme` BEFORE INSERT trigger
/// creates one for a raw writer; this is the explicit path the store uses when a caller names no
/// value stream.
pub async fn ensure_default_value_stream_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    portfolio_id: Uuid,
) -> Result<Uuid, SafeLevelStoreError> {
    ensure_exists_tx(conn, tenant, "portfolio", portfolio_id, "portfolio").await?;
    sqlx::query(
        "INSERT INTO value_stream (tenant_id, portfolio_id, key, name)
         VALUES ($1, $2, 'default', 'Default value stream')
         ON CONFLICT (tenant_id, portfolio_id, key) DO NOTHING",
    )
    .bind(tenant.as_uuid())
    .bind(portfolio_id)
    .execute(&mut *conn)
    .await?;
    let id: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM value_stream
          WHERE tenant_id = $1 AND portfolio_id = $2 AND key = 'default'",
    )
    .bind(tenant.as_uuid())
    .bind(portfolio_id)
    .fetch_optional(&mut *conn)
    .await?;
    id.ok_or(SafeLevelStoreError::NotFound("value stream"))
}

/// Refuse a value stream that is not in the programme's portfolio.
pub async fn ensure_value_stream_in_portfolio_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    portfolio_id: Uuid,
    value_stream_id: Uuid,
) -> Result<(), SafeLevelStoreError> {
    let present: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM value_stream
                         WHERE tenant_id = $1 AND portfolio_id = $2 AND id = $3)",
    )
    .bind(tenant.as_uuid())
    .bind(portfolio_id)
    .bind(value_stream_id)
    .fetch_one(&mut *conn)
    .await?;
    if present {
        Ok(())
    } else {
        Err(SafeLevelStoreError::ValueStreamOutsidePortfolio {
            value_stream: value_stream_id,
            portfolio: portfolio_id,
        })
    }
}

// ── teams ───────────────────────────────────────────────────────────────────────────────

/// A team as the `teams.*` actions return it.
#[derive(Clone, Debug, PartialEq)]
pub struct TeamRecord {
    /// The row id.
    pub id: Uuid,
    /// The tenant-unique key.
    pub key: String,
    /// Display name; unique per tenant.
    pub name: String,
    /// `active | paused | closed`.
    pub status: String,
    /// Free metadata, read and written whole.
    pub meta: Value,
    /// The optimistic-concurrency version (`ETag`).
    pub version: Version,
    /// When the row was created.
    pub created_at: DateTime<Utc>,
    /// When the row last changed.
    pub updated_at: DateTime<Utc>,
}

/// A team to create.
#[derive(Clone, Debug)]
pub struct NewTeamRow {
    /// The tenant-unique key.
    pub key: String,
    /// Display name; unique per tenant.
    pub name: String,
    /// Free-text status; `active` when absent.
    pub status: Option<String>,
    /// Free metadata; `{}` when absent.
    pub meta: Value,
}

/// The editable fields of a team. `None` leaves the column unchanged; `key` is identity.
#[derive(Clone, Debug, Default)]
pub struct TeamPatch {
    /// The new display name.
    pub name: Option<String>,
    /// The new status.
    pub status: Option<String>,
    /// The new metadata.
    pub meta: Option<Value>,
}

#[derive(Debug, sqlx::FromRow)]
struct TeamRow {
    id: Uuid,
    key: String,
    name: String,
    status: String,
    meta: Value,
    version: i64,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<TeamRow> for TeamRecord {
    fn from(row: TeamRow) -> Self {
        Self {
            id: row.id,
            key: row.key,
            name: row.name,
            status: row.status,
            meta: row.meta,
            version: version_of(row.version),
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

const TEAM_COLUMNS: &str = "id, key, name, status, meta, version, created_at, updated_at";

/// Insert a team inside the caller's transaction.
pub async fn create_team_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewTeamRow,
) -> Result<TeamRecord, SafeLevelStoreError> {
    let sql = format!(
        "INSERT INTO team (tenant_id, key, name, status, meta)
         VALUES ($1, $2, $3, coalesce($4, 'active'), $5)
         RETURNING {TEAM_COLUMNS}"
    );
    let row: TeamRow = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(&input.key)
        .bind(&input.name)
        .bind(&input.status)
        .bind(&input.meta)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row.into())
}

/// Read one team inside the caller's tenant; another tenant's id is `None`.
pub async fn get_team_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<TeamRecord>, SafeLevelStoreError> {
    let sql = format!("SELECT {TEAM_COLUMNS} FROM team WHERE tenant_id = $1 AND id = $2");
    let row: Option<TeamRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row.map(Into::into))
}

/// Apply an edit guarded by `expected_version`, or write nothing.
pub async fn update_team_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: Version,
    patch: &TeamPatch,
) -> Result<TeamRecord, SafeLevelStoreError> {
    let sql =
        format!("SELECT {TEAM_COLUMNS} FROM team WHERE tenant_id = $1 AND id = $2 FOR UPDATE");
    let row: Option<TeamRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    let current: TeamRecord = row.ok_or(SafeLevelStoreError::NotFound("team"))?.into();
    if current.version != expected_version {
        return Err(SafeLevelStoreError::VersionMismatch {
            current: current.version,
        });
    }
    let sql = format!(
        "UPDATE team
            SET name = COALESCE($3, name),
                status = COALESCE($4, status),
                meta = COALESCE($5, meta),
                version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2
         RETURNING {TEAM_COLUMNS}"
    );
    let row: Option<TeamRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(patch.name.as_deref())
        .bind(patch.status.as_deref())
        .bind(patch.meta.as_ref())
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row.ok_or(SafeLevelStoreError::NotFound("team"))?.into())
}

/// Every team of the tenant, newest first by key.
pub async fn list_teams_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    status: Option<&str>,
) -> Result<Vec<TeamRecord>, SafeLevelStoreError> {
    let sql = format!(
        "SELECT {TEAM_COLUMNS} FROM team
          WHERE tenant_id = $1
            AND ($2::text IS NULL OR status = $2)
          ORDER BY key, id"
    );
    let rows: Vec<TeamRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(status.map(str::to_owned))
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

// ── the tranche ↔ team membership ───────────────────────────────────────────────────────

/// One membership row.
#[derive(Clone, Copy, Debug, PartialEq, Eq, sqlx::FromRow)]
pub struct TrancheTeamRecord {
    /// The membership row id.
    pub id: Uuid,
    /// The tranche (the ART).
    pub tranche_id: Uuid,
    /// The team.
    pub team_id: Uuid,
    /// When the team joined the tranche.
    pub created_at: DateTime<Utc>,
}

/// One member team of a tranche, with the team's own identity.
#[derive(Clone, Debug, PartialEq, Eq, sqlx::FromRow)]
pub struct TrancheTeamMemberRecord {
    /// The membership row id.
    pub id: Uuid,
    /// The tranche (the ART).
    pub tranche_id: Uuid,
    /// The team.
    pub team_id: Uuid,
    /// The team's key.
    pub team_key: String,
    /// The team's display name.
    pub team_name: String,
    /// When the team joined the tranche.
    pub created_at: DateTime<Utc>,
}

const TRANCHETEAM_COLUMNS: &str = "id, tranche_id, team_id, created_at";

/// Join a team to a tranche. A second join is the same membership, not a conflict.
pub async fn add_tranche_team_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    tranche_id: Uuid,
    team_id: Uuid,
) -> Result<TrancheTeamRecord, SafeLevelStoreError> {
    ensure_exists_tx(conn, tenant, "programme_tranche", tranche_id, "tranche").await?;
    ensure_exists_tx(conn, tenant, "team", team_id, "team").await?;
    let sql = format!(
        "INSERT INTO tranche_team (tenant_id, tranche_id, team_id)
         VALUES ($1, $2, $3)
         ON CONFLICT (tenant_id, tranche_id, team_id) DO NOTHING
         RETURNING {TRANCHETEAM_COLUMNS}"
    );
    let row: Option<TrancheTeamRecord> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(tranche_id)
        .bind(team_id)
        .fetch_optional(&mut *conn)
        .await?;
    match row {
        Some(record) => Ok(record),
        None => {
            let existing: Option<TrancheTeamRecord> = sqlx::query_as(AssertSqlSafe(format!(
                "SELECT {TRANCHETEAM_COLUMNS} FROM tranche_team
                  WHERE tenant_id = $1 AND tranche_id = $2 AND team_id = $3"
            )))
            .bind(tenant.as_uuid())
            .bind(tranche_id)
            .bind(team_id)
            .fetch_optional(&mut *conn)
            .await?;
            existing.ok_or(SafeLevelStoreError::NotFound("tranche team membership"))
        }
    }
}

/// Remove a team from a tranche; the removed membership is the response.
pub async fn remove_tranche_team_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    tranche_id: Uuid,
    team_id: Uuid,
) -> Result<TrancheTeamRecord, SafeLevelStoreError> {
    // A feature in the tranche names the team; removing the membership first would leave the
    // feature pointing at a team the ART no longer contains.
    let used: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM feature
                         WHERE tenant_id = $1 AND tranche_id = $2 AND team_id = $3)",
    )
    .bind(tenant.as_uuid())
    .bind(tranche_id)
    .bind(team_id)
    .fetch_one(&mut *conn)
    .await?;
    if used {
        return Err(SafeLevelStoreError::TeamInUseByFeature {
            team: team_id,
            tranche: tranche_id,
        });
    }
    let sql = format!(
        "DELETE FROM tranche_team
          WHERE tenant_id = $1 AND tranche_id = $2 AND team_id = $3
         RETURNING {TRANCHETEAM_COLUMNS}"
    );
    let row: Option<TrancheTeamRecord> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(tranche_id)
        .bind(team_id)
        .fetch_optional(&mut *conn)
        .await?;
    row.ok_or(SafeLevelStoreError::NotFound("tranche team membership"))
}

/// Every team joined to one tranche, ordered by team key.
pub async fn list_tranche_teams_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    tranche_id: Uuid,
) -> Result<Vec<TrancheTeamMemberRecord>, SafeLevelStoreError> {
    ensure_exists_tx(conn, tenant, "programme_tranche", tranche_id, "tranche").await?;
    let rows: Vec<TrancheTeamMemberRecord> = sqlx::query_as(
        "SELECT m.id, m.tranche_id, m.team_id, t.key AS team_key, t.name AS team_name,
                m.created_at
           FROM tranche_team m
           JOIN team t ON t.id = m.team_id AND t.tenant_id = m.tenant_id
          WHERE m.tenant_id = $1 AND m.tranche_id = $2
          ORDER BY t.key, t.id",
    )
    .bind(tenant.as_uuid())
    .bind(tranche_id)
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows)
}
