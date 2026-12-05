//! SAFe 6.0's portfolio governance instruments (#1595 P5; SPEC_V2 §8.2 D79, proposed).
//!
//! A **strategic theme** organises a portfolio's investment; a **value-stream budget** is the
//! funding guardrail for one value stream (exactly one row per stream, whole cents). The funding
//! rule itself lives in [`crate::safe_work_items::update_epic_tx`], which locks the budget row
//! before summing the stream's funded epics.
//!
//! Every query is a `_tx` function on the caller's scoped connection, and every scope id is
//! resolved **in the caller's tenant before the write** — a single-column FK bypasses RLS, so a
//! foreign id would otherwise insert cleanly (CONTRACT §2). The module writes no event: the action
//! layer appends the one `portfolio.changed` row per mutation in the same transaction.
//!
//! The lists are unpaged: themes and budgets are small tenant-owned vocabularies, like value
//! streams and teams.

use chrono::{DateTime, Utc};
use conveyor_domain::{TenantId, Version};
use serde_json::Value;
use sqlx::{AssertSqlSafe, PgConnection};
use uuid::Uuid;

use crate::version_of;

/// Why a strategic-theme or value-stream-budget read/write failed.
#[derive(Debug, thiserror::Error)]
pub enum PortfolioGovernanceStoreError {
    /// No such row in this tenant.
    #[error("the {0} does not exist in this tenant")]
    NotFound(&'static str),
    /// The row moved; the caller's `If-Match` precondition is stale.
    #[error("the row is at version {current}, not the expected version")]
    VersionMismatch {
        /// The version the row holds now.
        current: Version,
    },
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
) -> Result<(), PortfolioGovernanceStoreError> {
    let sql = format!("SELECT EXISTS (SELECT 1 FROM {table} WHERE tenant_id = $1 AND id = $2)");
    let present: bool = sqlx::query_scalar(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;
    if present {
        Ok(())
    } else {
        Err(PortfolioGovernanceStoreError::NotFound(what))
    }
}

// ── strategic themes ────────────────────────────────────────────────────────────────────

/// A strategic theme as the `strategic_themes.*` actions return it.
#[derive(Clone, Debug, PartialEq)]
pub struct StrategicThemeRecord {
    /// The row id.
    pub id: Uuid,
    /// The portfolio the theme belongs to.
    pub portfolio_id: Uuid,
    /// The key, unique within the portfolio.
    pub key: String,
    /// Display name.
    pub name: String,
    /// What the theme invests in; empty when absent.
    pub description: String,
    /// `active | retired`.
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

/// A strategic theme to create.
#[derive(Clone, Debug)]
pub struct NewStrategicThemeRow {
    /// The portfolio it belongs to.
    pub portfolio_id: Uuid,
    /// The key, unique within the portfolio.
    pub key: String,
    /// Display name.
    pub name: String,
    /// What the theme invests in; empty when absent.
    pub description: String,
    /// `active` when absent.
    pub status: Option<String>,
    /// Free metadata; `{}` when absent.
    pub meta: Value,
}

/// The editable fields of a strategic theme. `None` leaves the column unchanged; `key` and
/// `portfolio_id` are identity, not editable fields.
#[derive(Clone, Debug, Default)]
pub struct StrategicThemePatch {
    /// The new display name.
    pub name: Option<String>,
    /// The new description.
    pub description: Option<String>,
    /// The new status.
    pub status: Option<String>,
    /// The new metadata.
    pub meta: Option<Value>,
}

#[derive(Debug, sqlx::FromRow)]
struct StrategicThemeRow {
    id: Uuid,
    portfolio_id: Uuid,
    key: String,
    name: String,
    description: String,
    status: String,
    meta: Value,
    version: i64,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<StrategicThemeRow> for StrategicThemeRecord {
    fn from(row: StrategicThemeRow) -> Self {
        Self {
            id: row.id,
            portfolio_id: row.portfolio_id,
            key: row.key,
            name: row.name,
            description: row.description,
            status: row.status,
            meta: row.meta,
            version: version_of(row.version),
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

const STRATEGIC_THEME_COLUMNS: &str =
    "id, portfolio_id, key, name, description, status, meta, version, created_at, updated_at";

/// Insert a strategic theme inside the caller's transaction.
pub async fn create_strategic_theme_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewStrategicThemeRow,
) -> Result<StrategicThemeRecord, PortfolioGovernanceStoreError> {
    ensure_exists_tx(conn, tenant, "portfolio", input.portfolio_id, "portfolio").await?;
    let sql = format!(
        "INSERT INTO strategic_theme (tenant_id, portfolio_id, key, name, description, status, meta)
         VALUES ($1, $2, $3, $4, $5, coalesce($6, 'active'), $7)
         RETURNING {STRATEGIC_THEME_COLUMNS}"
    );
    let row: StrategicThemeRow = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.portfolio_id)
        .bind(&input.key)
        .bind(&input.name)
        .bind(&input.description)
        .bind(&input.status)
        .bind(&input.meta)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row.into())
}

/// Read one strategic theme inside the caller's tenant; another tenant's id is `None`.
pub async fn get_strategic_theme_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<StrategicThemeRecord>, PortfolioGovernanceStoreError> {
    let sql = format!(
        "SELECT {STRATEGIC_THEME_COLUMNS} FROM strategic_theme
          WHERE tenant_id = $1 AND id = $2"
    );
    let row: Option<StrategicThemeRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row.map(Into::into))
}

/// Apply an edit guarded by `expected_version`, or write nothing.
pub async fn update_strategic_theme_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: Version,
    patch: &StrategicThemePatch,
) -> Result<StrategicThemeRecord, PortfolioGovernanceStoreError> {
    let sql = format!(
        "SELECT {STRATEGIC_THEME_COLUMNS} FROM strategic_theme
          WHERE tenant_id = $1 AND id = $2 FOR UPDATE"
    );
    let row: Option<StrategicThemeRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    let current: StrategicThemeRecord = row
        .ok_or(PortfolioGovernanceStoreError::NotFound("strategic theme"))?
        .into();
    if current.version != expected_version {
        return Err(PortfolioGovernanceStoreError::VersionMismatch {
            current: current.version,
        });
    }
    let sql = format!(
        "UPDATE strategic_theme
            SET name = COALESCE($3, name),
                description = COALESCE($4, description),
                status = COALESCE($5, status),
                meta = COALESCE($6, meta),
                version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2
         RETURNING {STRATEGIC_THEME_COLUMNS}"
    );
    let row: Option<StrategicThemeRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(patch.name.as_deref())
        .bind(patch.description.as_deref())
        .bind(patch.status.as_deref())
        .bind(patch.meta.as_ref())
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row
        .ok_or(PortfolioGovernanceStoreError::NotFound("strategic theme"))?
        .into())
}

/// Every strategic theme of the tenant, optionally narrowed to one portfolio.
pub async fn list_strategic_themes_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    portfolio_id: Option<Uuid>,
) -> Result<Vec<StrategicThemeRecord>, PortfolioGovernanceStoreError> {
    let sql = format!(
        "SELECT {STRATEGIC_THEME_COLUMNS} FROM strategic_theme
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR portfolio_id = $2)
          ORDER BY portfolio_id, key, id"
    );
    let rows: Vec<StrategicThemeRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(portfolio_id)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

// ── value-stream budgets ────────────────────────────────────────────────────────────────

/// A value-stream budget as the `value_stream_budgets.*` actions return it.
#[derive(Clone, Debug, PartialEq)]
pub struct ValueStreamBudgetRecord {
    /// The row id.
    pub id: Uuid,
    /// The value stream the budget guards.
    pub value_stream_id: Uuid,
    /// The budget's display label; empty when absent.
    pub label: String,
    /// The guardrail, in whole cents.
    pub amount_cents: i64,
    /// Free metadata, read and written whole.
    pub meta: Value,
    /// The optimistic-concurrency version (`ETag`).
    pub version: Version,
    /// When the row was created.
    pub created_at: DateTime<Utc>,
    /// When the row last changed.
    pub updated_at: DateTime<Utc>,
}

/// A value-stream budget to create.
#[derive(Clone, Debug)]
pub struct NewValueStreamBudgetRow {
    /// The value stream it guards; it must resolve in the caller's tenant.
    pub value_stream_id: Uuid,
    /// The budget's display label; empty when absent.
    pub label: String,
    /// The guardrail, in whole cents.
    pub amount_cents: i64,
    /// Free metadata; `{}` when absent.
    pub meta: Value,
}

/// The editable fields of a value-stream budget. `None` leaves the column unchanged;
/// `value_stream_id` is identity, not an editable field.
#[derive(Clone, Debug, Default)]
pub struct ValueStreamBudgetPatch {
    /// The new display label.
    pub label: Option<String>,
    /// The new guardrail, in whole cents.
    pub amount_cents: Option<i64>,
    /// The new metadata.
    pub meta: Option<Value>,
}

#[derive(Debug, sqlx::FromRow)]
struct ValueStreamBudgetRow {
    id: Uuid,
    value_stream_id: Uuid,
    label: String,
    amount_cents: i64,
    meta: Value,
    version: i64,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<ValueStreamBudgetRow> for ValueStreamBudgetRecord {
    fn from(row: ValueStreamBudgetRow) -> Self {
        Self {
            id: row.id,
            value_stream_id: row.value_stream_id,
            label: row.label,
            amount_cents: row.amount_cents,
            meta: row.meta,
            version: version_of(row.version),
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

const VALUE_STREAM_BUDGET_COLUMNS: &str =
    "id, value_stream_id, label, amount_cents, meta, version, created_at, updated_at";

/// Insert a value-stream budget inside the caller's transaction.
pub async fn create_value_stream_budget_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewValueStreamBudgetRow,
) -> Result<ValueStreamBudgetRecord, PortfolioGovernanceStoreError> {
    ensure_exists_tx(
        conn,
        tenant,
        "value_stream",
        input.value_stream_id,
        "value stream",
    )
    .await?;
    let sql = format!(
        "INSERT INTO value_stream_budget (tenant_id, value_stream_id, label, amount_cents, meta)
         VALUES ($1, $2, $3, $4, $5)
         RETURNING {VALUE_STREAM_BUDGET_COLUMNS}"
    );
    let row: ValueStreamBudgetRow = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.value_stream_id)
        .bind(&input.label)
        .bind(input.amount_cents)
        .bind(&input.meta)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row.into())
}

/// Read one value-stream budget inside the caller's tenant; another tenant's id is `None`.
pub async fn get_value_stream_budget_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<ValueStreamBudgetRecord>, PortfolioGovernanceStoreError> {
    let sql = format!(
        "SELECT {VALUE_STREAM_BUDGET_COLUMNS} FROM value_stream_budget
          WHERE tenant_id = $1 AND id = $2"
    );
    let row: Option<ValueStreamBudgetRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row.map(Into::into))
}

/// Apply an edit guarded by `expected_version`, or write nothing.
pub async fn update_value_stream_budget_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: Version,
    patch: &ValueStreamBudgetPatch,
) -> Result<ValueStreamBudgetRecord, PortfolioGovernanceStoreError> {
    let sql = format!(
        "SELECT {VALUE_STREAM_BUDGET_COLUMNS} FROM value_stream_budget
          WHERE tenant_id = $1 AND id = $2 FOR UPDATE"
    );
    let row: Option<ValueStreamBudgetRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    let current: ValueStreamBudgetRecord = row
        .ok_or(PortfolioGovernanceStoreError::NotFound(
            "value-stream budget",
        ))?
        .into();
    if current.version != expected_version {
        return Err(PortfolioGovernanceStoreError::VersionMismatch {
            current: current.version,
        });
    }
    let sql = format!(
        "UPDATE value_stream_budget
            SET label = COALESCE($3, label),
                amount_cents = COALESCE($4, amount_cents),
                meta = COALESCE($5, meta),
                version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2
         RETURNING {VALUE_STREAM_BUDGET_COLUMNS}"
    );
    let row: Option<ValueStreamBudgetRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(patch.label.as_deref())
        .bind(patch.amount_cents)
        .bind(patch.meta.as_ref())
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row
        .ok_or(PortfolioGovernanceStoreError::NotFound(
            "value-stream budget",
        ))?
        .into())
}

/// Every value-stream budget of the tenant, optionally narrowed to one value stream.
pub async fn list_value_stream_budgets_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    value_stream_id: Option<Uuid>,
) -> Result<Vec<ValueStreamBudgetRecord>, PortfolioGovernanceStoreError> {
    let sql = format!(
        "SELECT {VALUE_STREAM_BUDGET_COLUMNS} FROM value_stream_budget
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR value_stream_id = $2)
          ORDER BY value_stream_id, id"
    );
    let rows: Vec<ValueStreamBudgetRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(value_stream_id)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}
