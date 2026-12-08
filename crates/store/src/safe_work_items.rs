//! The SAFe work-item taxonomy (#1595 P3; SPEC_V2 §8.2 D79, proposed).
//!
//! A **business capability** is a portfolio-level ability the organisation needs; an **epic** is a
//! portfolio-level hypothesis with the SAFe portfolio-kanban state; a **feature** is tranche-scoped
//! (the tranche is the ART), names its epic and its team, and is a business feature when
//! `enabler_kind` is null and an enabler otherwise.
//!
//! Every query is a `_tx` function on the caller's scoped connection, and every id is resolved
//! **in the caller's tenant before the write** — a single-column FK bypasses RLS, so a foreign id
//! would otherwise insert cleanly (CONTRACT §2). The module writes no event: the action layer
//! appends the one `portfolio.changed` row per mutation in the same transaction.
//!
//! `business_capability` is deliberately not named `capability`: the latter is the AI-agent
//! aggregate (`0020_capability.sql`), and renaming a live aggregate would be blast radius with no
//! conformance gain.

use chrono::{DateTime, Utc};
use conveyor_domain::{TenantId, Version};
use serde_json::Value;
use sqlx::{AssertSqlSafe, PgConnection};
use uuid::Uuid;

use crate::version_of;

/// Why a business-capability, epic or feature read/write failed.
#[derive(Debug, thiserror::Error)]
pub enum SafeWorkItemStoreError {
    /// No such row in this tenant.
    #[error("the {0} does not exist in this tenant")]
    NotFound(&'static str),
    /// The row moved; the caller's `If-Match` precondition is stale.
    #[error("the row is at version {current}, not the expected version")]
    VersionMismatch {
        /// The version the row holds now.
        current: Version,
    },
    /// The epic is not in the portfolio the feature's tranche belongs to.
    #[error("epic {epic} is not in portfolio {portfolio}")]
    EpicOutsidePortfolio {
        /// The epic the caller named.
        epic: Uuid,
        /// The portfolio the feature's tranche belongs to.
        portfolio: Uuid,
    },
    /// A parent capability is not in the same portfolio as its child.
    #[error("business capability {parent} is not in portfolio {portfolio}")]
    CapabilityOutsidePortfolio {
        /// The parent the caller named.
        parent: Uuid,
        /// The portfolio the child belongs to.
        portfolio: Uuid,
    },
    /// A parent edge would make a cycle.
    #[error("business capability {parent} is a descendant of {child}")]
    CapabilityCycle {
        /// The parent the caller named.
        parent: Uuid,
        /// The child being edited.
        child: Uuid,
    },
    /// The feature names a team that is not a member of its tranche.
    #[error("team {team} is not a member of tranche {tranche}")]
    FeatureTeamNotInTranche {
        /// The team the caller named.
        team: Uuid,
        /// The feature's tranche (the ART).
        tranche: Uuid,
    },
    /// The epic's value stream is not in the epic's portfolio.
    #[error("value stream {value_stream} is not in portfolio {portfolio}")]
    ValueStreamOutsidePortfolio {
        /// The value stream the caller named.
        value_stream: Uuid,
        /// The portfolio the epic belongs to.
        portfolio: Uuid,
    },
    /// A funding update names no value stream.
    #[error("funding an epic requires its value stream")]
    FundingMissingValueStream,
    /// A funding update names no amount.
    #[error("funding an epic requires the funded amount")]
    FundingMissingAmount,
    /// A funded amount was supplied while the epic is not funded.
    #[error("funded_cents requires funding_state = 'funded'")]
    FundingRequiresState,
    /// The value stream has no budget row to guard the funding.
    #[error("value stream {value_stream} has no budget")]
    BudgetMissing {
        /// The value stream the caller tried to fund from.
        value_stream: Uuid,
    },
    /// The funding would push the stream's funded total over its budget.
    #[error(
        "guardrail {guardrail_cents} cents, already funded {funded_cents}, requested {requested_cents}"
    )]
    FundingExceedsGuardrail {
        /// The budget's guardrail, in whole cents.
        guardrail_cents: i64,
        /// What the stream's other funded epics already commit, in whole cents.
        funded_cents: i64,
        /// What this epic asks for, in whole cents.
        requested_cents: i64,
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
) -> Result<(), SafeWorkItemStoreError> {
    let sql = format!("SELECT EXISTS (SELECT 1 FROM {table} WHERE tenant_id = $1 AND id = $2)");
    let present: bool = sqlx::query_scalar(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;
    if present {
        Ok(())
    } else {
        Err(SafeWorkItemStoreError::NotFound(what))
    }
}

// ── business capabilities ───────────────────────────────────────────────────────────────

/// A business capability as the `business_capabilities.*` actions return it.
#[derive(Clone, Debug, PartialEq)]
pub struct BusinessCapabilityRecord {
    /// The row id.
    pub id: Uuid,
    /// The portfolio the capability belongs to.
    pub portfolio_id: Uuid,
    /// The parent capability, when the capability is decomposed.
    pub parent_id: Option<Uuid>,
    /// The key, unique within the portfolio.
    pub key: String,
    /// Display name.
    pub name: String,
    /// What the capability enables.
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

/// A business capability to create.
#[derive(Clone, Debug)]
pub struct NewBusinessCapabilityRow {
    /// The portfolio it belongs to.
    pub portfolio_id: Uuid,
    /// The parent capability, when decomposed.
    pub parent_id: Option<Uuid>,
    /// The key, unique within the portfolio.
    pub key: String,
    /// Display name.
    pub name: String,
    /// What the capability enables.
    pub description: String,
    /// `active | retired`; `active` when absent.
    pub status: Option<String>,
    /// Free metadata; `{}` when absent.
    pub meta: Value,
}

/// The editable fields of a business capability. `None` leaves the column unchanged; `key` and
/// `portfolio_id` are identity, not editable fields.
#[derive(Clone, Debug, Default)]
pub struct BusinessCapabilityPatch {
    /// The new display name.
    pub name: Option<String>,
    /// The new description.
    pub description: Option<String>,
    /// The new parent.
    pub parent_id: Option<Uuid>,
    /// The new status.
    pub status: Option<String>,
    /// The new metadata.
    pub meta: Option<Value>,
}

#[derive(Debug, sqlx::FromRow)]
struct BusinessCapabilityRow {
    id: Uuid,
    portfolio_id: Uuid,
    parent_id: Option<Uuid>,
    key: String,
    name: String,
    description: String,
    status: String,
    meta: Value,
    version: i64,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<BusinessCapabilityRow> for BusinessCapabilityRecord {
    fn from(row: BusinessCapabilityRow) -> Self {
        Self {
            id: row.id,
            portfolio_id: row.portfolio_id,
            parent_id: row.parent_id,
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

const CAPABILITY_COLUMNS: &str = "id, portfolio_id, parent_id, key, name, description, status, \
     meta, version, created_at, updated_at";

/// Refuse a parent in another portfolio, or an edge that would close a cycle.
async fn ensure_capability_parent_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    portfolio_id: Uuid,
    child: Option<Uuid>,
    parent: Uuid,
) -> Result<(), SafeWorkItemStoreError> {
    let parent_portfolio: Option<Uuid> = sqlx::query_scalar(
        "SELECT portfolio_id FROM business_capability WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(parent)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(parent_portfolio) = parent_portfolio else {
        return Err(SafeWorkItemStoreError::NotFound("business capability"));
    };
    if parent_portfolio != portfolio_id {
        return Err(SafeWorkItemStoreError::CapabilityOutsidePortfolio {
            parent,
            portfolio: portfolio_id,
        });
    }
    if let Some(child) = child {
        // Walking up from the new parent, meeting the child means the edge closes a cycle.
        let closes: bool = sqlx::query_scalar(
            "WITH RECURSIVE ancestors (id, parent_id) AS (
                 SELECT id, parent_id FROM business_capability WHERE tenant_id = $1 AND id = $2
                 UNION ALL
                 SELECT c.id, c.parent_id
                   FROM business_capability c
                   JOIN ancestors a ON a.parent_id = c.id
                  WHERE c.tenant_id = $1
             )
             SELECT EXISTS (SELECT 1 FROM ancestors WHERE id = $3)",
        )
        .bind(tenant.as_uuid())
        .bind(parent)
        .bind(child)
        .fetch_one(&mut *conn)
        .await?;
        if closes {
            return Err(SafeWorkItemStoreError::CapabilityCycle { parent, child });
        }
    }
    Ok(())
}

/// Insert a business capability inside the caller's transaction.
pub async fn create_business_capability_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewBusinessCapabilityRow,
) -> Result<BusinessCapabilityRecord, SafeWorkItemStoreError> {
    ensure_exists_tx(conn, tenant, "portfolio", input.portfolio_id, "portfolio").await?;
    if let Some(parent) = input.parent_id {
        ensure_capability_parent_tx(conn, tenant, input.portfolio_id, None, parent).await?;
    }
    let sql = format!(
        "INSERT INTO business_capability
             (tenant_id, portfolio_id, parent_id, key, name, description, status, meta)
         VALUES ($1, $2, $3, $4, $5, $6, coalesce($7, 'active'), $8)
         RETURNING {CAPABILITY_COLUMNS}"
    );
    let row: BusinessCapabilityRow = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.portfolio_id)
        .bind(input.parent_id)
        .bind(&input.key)
        .bind(&input.name)
        .bind(&input.description)
        .bind(&input.status)
        .bind(&input.meta)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row.into())
}

/// Read one business capability inside the caller's tenant; another tenant's id is `None`.
pub async fn get_business_capability_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<BusinessCapabilityRecord>, SafeWorkItemStoreError> {
    let sql = format!(
        "SELECT {CAPABILITY_COLUMNS} FROM business_capability WHERE tenant_id = $1 AND id = $2"
    );
    let row: Option<BusinessCapabilityRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row.map(Into::into))
}

/// Apply an edit guarded by `expected_version`, or write nothing.
pub async fn update_business_capability_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: Version,
    patch: &BusinessCapabilityPatch,
) -> Result<BusinessCapabilityRecord, SafeWorkItemStoreError> {
    let sql = format!(
        "SELECT {CAPABILITY_COLUMNS} FROM business_capability
          WHERE tenant_id = $1 AND id = $2 FOR UPDATE"
    );
    let row: Option<BusinessCapabilityRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    let current: BusinessCapabilityRecord = row
        .ok_or(SafeWorkItemStoreError::NotFound("business capability"))?
        .into();
    if current.version != expected_version {
        return Err(SafeWorkItemStoreError::VersionMismatch {
            current: current.version,
        });
    }
    if let Some(parent) = patch.parent_id {
        ensure_capability_parent_tx(conn, tenant, current.portfolio_id, Some(id), parent).await?;
    }
    let sql = format!(
        "UPDATE business_capability
            SET name = COALESCE($3, name),
                description = COALESCE($4, description),
                parent_id = COALESCE($5::uuid, parent_id),
                status = COALESCE($6, status),
                meta = COALESCE($7, meta),
                version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2
         RETURNING {CAPABILITY_COLUMNS}"
    );
    let row: Option<BusinessCapabilityRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(patch.name.as_deref())
        .bind(patch.description.as_deref())
        .bind(patch.parent_id)
        .bind(patch.status.as_deref())
        .bind(patch.meta.as_ref())
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row
        .ok_or(SafeWorkItemStoreError::NotFound("business capability"))?
        .into())
}

/// Every business capability of the tenant, optionally narrowed to one portfolio.
pub async fn list_business_capabilities_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    portfolio_id: Option<Uuid>,
) -> Result<Vec<BusinessCapabilityRecord>, SafeWorkItemStoreError> {
    let sql = format!(
        "SELECT {CAPABILITY_COLUMNS} FROM business_capability
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR portfolio_id = $2)
          ORDER BY portfolio_id, key, id"
    );
    let rows: Vec<BusinessCapabilityRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(portfolio_id)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

// ── epics ───────────────────────────────────────────────────────────────────────────────

/// An epic as the `epics.*` actions return it.
#[derive(Clone, Debug, PartialEq)]
pub struct EpicRecord {
    /// The row id.
    pub id: Uuid,
    /// The portfolio the epic belongs to.
    pub portfolio_id: Uuid,
    /// The key, unique within the portfolio.
    pub key: String,
    /// Display name.
    pub name: String,
    /// The hypothesis and its outcome.
    pub description: String,
    /// `funnel | reviewing | analyzing | portfolio_backlog | implementing | done`.
    pub state: String,
    /// The value stream the epic is funded from, when named (P5).
    pub value_stream_id: Option<Uuid>,
    /// `now | next | later` — the planning horizon (P5).
    pub horizon: String,
    /// The lean business case (P5); empty when absent.
    pub business_case: String,
    /// `unfunded | funded | closed` (P5).
    pub funding_state: String,
    /// The funded amount in whole cents, when funded (P5).
    pub funded_cents: Option<i64>,
    /// Free metadata, read and written whole.
    pub meta: Value,
    /// The optimistic-concurrency version (`ETag`).
    pub version: Version,
    /// When the row was created.
    pub created_at: DateTime<Utc>,
    /// When the row last changed.
    pub updated_at: DateTime<Utc>,
}

/// An epic to create.
#[derive(Clone, Debug)]
pub struct NewEpicRow {
    /// The portfolio it belongs to.
    pub portfolio_id: Uuid,
    /// The key, unique within the portfolio.
    pub key: String,
    /// Display name.
    pub name: String,
    /// The hypothesis and its outcome.
    pub description: String,
    /// The initial kanban state; `funnel` when absent.
    pub state: Option<String>,
    /// The value stream to fund the epic from, when named (P5).
    pub value_stream_id: Option<Uuid>,
    /// `now | next | later`; `now` when absent (P5).
    pub horizon: Option<String>,
    /// The lean business case; empty when absent (P5).
    pub business_case: Option<String>,
    /// Free metadata; `{}` when absent.
    pub meta: Value,
}

/// The editable fields of an epic. `None` leaves the column unchanged; `key` and `portfolio_id`
/// are identity. The kanban transition is its own guarded action, so `state` is not a patch
/// field here — there is one way to move an epic, and it is reviewed. `funding_state` and
/// `funded_cents` carry the P5 funding rule: a funded epic is checked against its value stream's
/// budget under a row lock, and `unfunded` clears the amount.
#[derive(Clone, Debug, Default)]
pub struct EpicPatch {
    /// The new display name.
    pub name: Option<String>,
    /// The new description.
    pub description: Option<String>,
    /// The value stream the epic is funded from; absent leaves the column unchanged.
    pub value_stream_id: Option<Uuid>,
    /// The new planning horizon.
    pub horizon: Option<String>,
    /// The new lean business case.
    pub business_case: Option<String>,
    /// The new funding state.
    pub funding_state: Option<String>,
    /// The new funded amount, in whole cents.
    pub funded_cents: Option<i64>,
    /// The new metadata.
    pub meta: Option<Value>,
}

#[derive(Debug, sqlx::FromRow)]
struct EpicRow {
    id: Uuid,
    portfolio_id: Uuid,
    key: String,
    name: String,
    description: String,
    state: String,
    value_stream_id: Option<Uuid>,
    horizon: String,
    business_case: String,
    funding_state: String,
    funded_cents: Option<i64>,
    meta: Value,
    version: i64,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<EpicRow> for EpicRecord {
    fn from(row: EpicRow) -> Self {
        Self {
            id: row.id,
            portfolio_id: row.portfolio_id,
            key: row.key,
            name: row.name,
            description: row.description,
            state: row.state,
            value_stream_id: row.value_stream_id,
            horizon: row.horizon,
            business_case: row.business_case,
            funding_state: row.funding_state,
            funded_cents: row.funded_cents,
            meta: row.meta,
            version: version_of(row.version),
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

const EPIC_COLUMNS: &str = "id, portfolio_id, key, name, description, state, value_stream_id, \
     horizon, business_case, funding_state, funded_cents, meta, version, created_at, updated_at";

/// The value stream must exist in the tenant and belong to the epic's portfolio.
async fn ensure_value_stream_in_portfolio_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    value_stream: Uuid,
    portfolio: Uuid,
) -> Result<(), SafeWorkItemStoreError> {
    let row: Option<Uuid> = sqlx::query_scalar(
        "SELECT portfolio_id FROM value_stream WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(value_stream)
    .fetch_optional(&mut *conn)
    .await?;
    match row {
        None => Err(SafeWorkItemStoreError::NotFound("value stream")),
        Some(found) if found != portfolio => {
            Err(SafeWorkItemStoreError::ValueStreamOutsidePortfolio {
                value_stream,
                portfolio,
            })
        }
        Some(_) => Ok(()),
    }
}

/// Insert an epic inside the caller's transaction.
pub async fn create_epic_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewEpicRow,
) -> Result<EpicRecord, SafeWorkItemStoreError> {
    ensure_exists_tx(conn, tenant, "portfolio", input.portfolio_id, "portfolio").await?;
    if let Some(stream) = input.value_stream_id {
        ensure_value_stream_in_portfolio_tx(&mut *conn, tenant, stream, input.portfolio_id).await?;
    }
    let sql = format!(
        "INSERT INTO epic (tenant_id, portfolio_id, value_stream_id, key, name, description, state,
                           horizon, business_case, meta)
         VALUES ($1, $2, $3, $4, $5, $6, coalesce($7, 'funnel'), coalesce($8, 'now'),
                 coalesce($9, ''), $10)
         RETURNING {EPIC_COLUMNS}"
    );
    let row: EpicRow = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.portfolio_id)
        .bind(input.value_stream_id)
        .bind(&input.key)
        .bind(&input.name)
        .bind(&input.description)
        .bind(&input.state)
        .bind(&input.horizon)
        .bind(&input.business_case)
        .bind(&input.meta)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row.into())
}

/// Read one epic inside the caller's tenant; another tenant's id is `None`.
pub async fn get_epic_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<EpicRecord>, SafeWorkItemStoreError> {
    let sql = format!("SELECT {EPIC_COLUMNS} FROM epic WHERE tenant_id = $1 AND id = $2");
    let row: Option<EpicRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row.map(Into::into))
}

/// Apply an edit guarded by `expected_version`, or write nothing.
///
/// The P5 funding rule: naming an amount (or moving a funded epic to another stream) re-checks
/// the value stream's guardrail under a `FOR UPDATE` lock of the budget row, so two concurrent
/// fundings cannot both pass; any over-allocation is a typed refusal, never a clamp.
pub async fn update_epic_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: Version,
    patch: &EpicPatch,
) -> Result<EpicRecord, SafeWorkItemStoreError> {
    let sql =
        format!("SELECT {EPIC_COLUMNS} FROM epic WHERE tenant_id = $1 AND id = $2 FOR UPDATE");
    let row: Option<EpicRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    let current: EpicRecord = row.ok_or(SafeWorkItemStoreError::NotFound("epic"))?.into();
    if current.version != expected_version {
        return Err(SafeWorkItemStoreError::VersionMismatch {
            current: current.version,
        });
    }

    if let Some(stream) = patch.value_stream_id {
        ensure_value_stream_in_portfolio_tx(&mut *conn, tenant, stream, current.portfolio_id)
            .await?;
    }

    let funding_state = patch
        .funding_state
        .as_deref()
        .unwrap_or(current.funding_state.as_str());
    if patch.funded_cents.is_some() && funding_state != "funded" {
        return Err(SafeWorkItemStoreError::FundingRequiresState);
    }
    let mut funded_cents = patch.funded_cents.or(current.funded_cents);
    let touches_funding = patch.funding_state.is_some()
        || patch.funded_cents.is_some()
        || (patch.value_stream_id.is_some() && funding_state == "funded");
    if touches_funding {
        match funding_state {
            "funded" => {
                let stream = patch
                    .value_stream_id
                    .or(current.value_stream_id)
                    .ok_or(SafeWorkItemStoreError::FundingMissingValueStream)?;
                let requested = funded_cents.ok_or(SafeWorkItemStoreError::FundingMissingAmount)?;
                // The budget row is the serialisation point: every funding of this stream locks
                // it before summing, so two concurrent fundings cannot both pass the guardrail.
                let guardrail: Option<i64> = sqlx::query_scalar(
                    "SELECT amount_cents FROM value_stream_budget
                      WHERE tenant_id = $1 AND value_stream_id = $2 FOR UPDATE",
                )
                .bind(tenant.as_uuid())
                .bind(stream)
                .fetch_optional(&mut *conn)
                .await?;
                let guardrail = guardrail.ok_or(SafeWorkItemStoreError::BudgetMissing {
                    value_stream: stream,
                })?;
                let funded: i64 = sqlx::query_scalar(
                    "SELECT COALESCE(SUM(funded_cents), 0)::bigint FROM epic
                      WHERE tenant_id = $1 AND value_stream_id = $2
                        AND funding_state = 'funded' AND id <> $3",
                )
                .bind(tenant.as_uuid())
                .bind(stream)
                .bind(id)
                .fetch_one(&mut *conn)
                .await?;
                if funded + requested > guardrail {
                    return Err(SafeWorkItemStoreError::FundingExceedsGuardrail {
                        guardrail_cents: guardrail,
                        funded_cents: funded,
                        requested_cents: requested,
                    });
                }
                funded_cents = Some(requested);
            }
            "unfunded" => funded_cents = None,
            // `closed` keeps the amount as history.
            _ => {}
        }
    }

    let sql = format!(
        "UPDATE epic
            SET name = COALESCE($3, name),
                description = COALESCE($4, description),
                meta = COALESCE($5, meta),
                value_stream_id = COALESCE($6, value_stream_id),
                horizon = COALESCE($7, horizon),
                business_case = COALESCE($8, business_case),
                funding_state = COALESCE($9, funding_state),
                funded_cents = $10,
                version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2
         RETURNING {EPIC_COLUMNS}"
    );
    let row: Option<EpicRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(patch.name.as_deref())
        .bind(patch.description.as_deref())
        .bind(patch.meta.as_ref())
        .bind(patch.value_stream_id)
        .bind(patch.horizon.as_deref())
        .bind(patch.business_case.as_deref())
        .bind(patch.funding_state.as_deref())
        .bind(funded_cents)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row.ok_or(SafeWorkItemStoreError::NotFound("epic"))?.into())
}

/// Move an epic one step along the portfolio kanban, guarded by `expected_version`.
///
/// The action layer owns the edge table; this writes the state the action admitted.
pub async fn transition_epic_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: Version,
    to_state: &str,
) -> Result<EpicRecord, SafeWorkItemStoreError> {
    let sql =
        format!("SELECT {EPIC_COLUMNS} FROM epic WHERE tenant_id = $1 AND id = $2 FOR UPDATE");
    let row: Option<EpicRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    let current: EpicRecord = row.ok_or(SafeWorkItemStoreError::NotFound("epic"))?.into();
    if current.version != expected_version {
        return Err(SafeWorkItemStoreError::VersionMismatch {
            current: current.version,
        });
    }
    let sql = format!(
        "UPDATE epic
            SET state = $3, version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2
         RETURNING {EPIC_COLUMNS}"
    );
    let row: Option<EpicRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(to_state)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row.ok_or(SafeWorkItemStoreError::NotFound("epic"))?.into())
}

/// Every epic of the tenant, optionally narrowed to one portfolio and one state.
pub async fn list_epics_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    portfolio_id: Option<Uuid>,
    state: Option<&str>,
) -> Result<Vec<EpicRecord>, SafeWorkItemStoreError> {
    let sql = format!(
        "SELECT {EPIC_COLUMNS} FROM epic
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR portfolio_id = $2)
            AND ($3::text IS NULL OR state = $3)
          ORDER BY portfolio_id, key, id"
    );
    let rows: Vec<EpicRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(portfolio_id)
        .bind(state.map(str::to_owned))
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

// ── features ────────────────────────────────────────────────────────────────────────────

/// A feature as the `features.*` actions return it.
#[derive(Clone, Debug, PartialEq)]
pub struct FeatureRecord {
    /// The row id.
    pub id: Uuid,
    /// The tranche (the ART) the feature is scoped to.
    pub tranche_id: Uuid,
    /// The epic the feature decomposes, when one is named.
    pub epic_id: Option<Uuid>,
    /// The team that delivers the feature, when one is named.
    pub team_id: Option<Uuid>,
    /// The key, unique within the tranche.
    pub key: String,
    /// Display name.
    pub name: String,
    /// What the feature delivers.
    pub description: String,
    /// `exploration | architecture | infrastructure | compliance`; null is a business feature.
    pub enabler_kind: Option<String>,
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

/// A feature to create.
#[derive(Clone, Debug)]
pub struct NewFeatureRow {
    /// The tranche (the ART) it is scoped to.
    pub tranche_id: Uuid,
    /// The epic it decomposes, when named.
    pub epic_id: Option<Uuid>,
    /// The team that delivers it, when named; it must be in the tranche.
    pub team_id: Option<Uuid>,
    /// The key, unique within the tranche.
    pub key: String,
    /// Display name.
    pub name: String,
    /// What the feature delivers.
    pub description: String,
    /// The enabler kind; null is a business feature.
    pub enabler_kind: Option<String>,
    /// `active | retired`; `active` when absent.
    pub status: Option<String>,
    /// Free metadata; `{}` when absent.
    pub meta: Value,
}

/// The editable fields of a feature. `None` leaves the column unchanged; `tranche_id` and `key`
/// are identity. Absent does not clear an optional column (the `job_binding_id` precedent).
#[derive(Clone, Debug, Default)]
pub struct FeaturePatch {
    /// The new epic.
    pub epic_id: Option<Uuid>,
    /// The new team; it must be a member of the feature's tranche.
    pub team_id: Option<Uuid>,
    /// The new display name.
    pub name: Option<String>,
    /// The new description.
    pub description: Option<String>,
    /// The new enabler kind.
    pub enabler_kind: Option<String>,
    /// The new status.
    pub status: Option<String>,
    /// The new metadata.
    pub meta: Option<Value>,
}

#[derive(Debug, sqlx::FromRow)]
struct FeatureRow {
    id: Uuid,
    tranche_id: Uuid,
    epic_id: Option<Uuid>,
    team_id: Option<Uuid>,
    key: String,
    name: String,
    description: String,
    enabler_kind: Option<String>,
    status: String,
    meta: Value,
    version: i64,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<FeatureRow> for FeatureRecord {
    fn from(row: FeatureRow) -> Self {
        Self {
            id: row.id,
            tranche_id: row.tranche_id,
            epic_id: row.epic_id,
            team_id: row.team_id,
            key: row.key,
            name: row.name,
            description: row.description,
            enabler_kind: row.enabler_kind,
            status: row.status,
            meta: row.meta,
            version: version_of(row.version),
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

const FEATURE_COLUMNS: &str = "id, tranche_id, epic_id, team_id, key, name, description, \
     enabler_kind, status, meta, version, created_at, updated_at";

/// The portfolio a tranche belongs to (through its programme), or `None` when it is absent.
async fn tranche_portfolio_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    tranche_id: Uuid,
) -> Result<Option<Uuid>, SafeWorkItemStoreError> {
    let portfolio: Option<Uuid> = sqlx::query_scalar(
        "SELECT pr.portfolio_id
           FROM programme_tranche t
           JOIN programme pr ON pr.tenant_id = t.tenant_id AND pr.id = t.programme_id
          WHERE t.tenant_id = $1 AND t.id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(tranche_id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(portfolio)
}

/// The several ways a feature's epic/team must agree with its tranche.
async fn ensure_feature_shape_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    tranche_id: Uuid,
    epic_id: Option<Uuid>,
    team_id: Option<Uuid>,
) -> Result<(), SafeWorkItemStoreError> {
    let Some(portfolio) = tranche_portfolio_tx(conn, tenant, tranche_id).await? else {
        return Err(SafeWorkItemStoreError::NotFound("tranche"));
    };
    if let Some(epic) = epic_id {
        let in_portfolio: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM epic
                             WHERE tenant_id = $1 AND portfolio_id = $2 AND id = $3)",
        )
        .bind(tenant.as_uuid())
        .bind(portfolio)
        .bind(epic)
        .fetch_one(&mut *conn)
        .await?;
        if !in_portfolio {
            return Err(SafeWorkItemStoreError::EpicOutsidePortfolio { epic, portfolio });
        }
    }
    if let Some(team) = team_id {
        let member: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM tranche_team
                             WHERE tenant_id = $1 AND tranche_id = $2 AND team_id = $3)",
        )
        .bind(tenant.as_uuid())
        .bind(tranche_id)
        .bind(team)
        .fetch_one(&mut *conn)
        .await?;
        if !member {
            return Err(SafeWorkItemStoreError::FeatureTeamNotInTranche {
                team,
                tranche: tranche_id,
            });
        }
    }
    Ok(())
}

/// Insert a feature inside the caller's transaction.
pub async fn create_feature_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewFeatureRow,
) -> Result<FeatureRecord, SafeWorkItemStoreError> {
    ensure_feature_shape_tx(conn, tenant, input.tranche_id, input.epic_id, input.team_id).await?;
    let sql = format!(
        "INSERT INTO feature
             (tenant_id, tranche_id, epic_id, team_id, key, name, description, enabler_kind,
              status, meta)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, coalesce($9, 'active'), $10)
         RETURNING {FEATURE_COLUMNS}"
    );
    let row: FeatureRow = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.tranche_id)
        .bind(input.epic_id)
        .bind(input.team_id)
        .bind(&input.key)
        .bind(&input.name)
        .bind(&input.description)
        .bind(&input.enabler_kind)
        .bind(&input.status)
        .bind(&input.meta)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row.into())
}

/// Read one feature inside the caller's tenant; another tenant's id is `None`.
pub async fn get_feature_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<FeatureRecord>, SafeWorkItemStoreError> {
    let sql = format!("SELECT {FEATURE_COLUMNS} FROM feature WHERE tenant_id = $1 AND id = $2");
    let row: Option<FeatureRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row.map(Into::into))
}

/// Apply an edit guarded by `expected_version`, or write nothing.
pub async fn update_feature_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: Version,
    patch: &FeaturePatch,
) -> Result<FeatureRecord, SafeWorkItemStoreError> {
    let sql = format!(
        "SELECT {FEATURE_COLUMNS} FROM feature WHERE tenant_id = $1 AND id = $2 FOR UPDATE"
    );
    let row: Option<FeatureRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    let current: FeatureRecord = row
        .ok_or(SafeWorkItemStoreError::NotFound("feature"))?
        .into();
    if current.version != expected_version {
        return Err(SafeWorkItemStoreError::VersionMismatch {
            current: current.version,
        });
    }
    ensure_feature_shape_tx(
        conn,
        tenant,
        current.tranche_id,
        patch.epic_id.or(current.epic_id),
        patch.team_id.or(current.team_id),
    )
    .await?;
    let sql = format!(
        "UPDATE feature
            SET epic_id = COALESCE($3::uuid, epic_id),
                team_id = COALESCE($4::uuid, team_id),
                name = COALESCE($5, name),
                description = COALESCE($6, description),
                enabler_kind = COALESCE($7, enabler_kind),
                status = COALESCE($8, status),
                meta = COALESCE($9, meta),
                version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2
         RETURNING {FEATURE_COLUMNS}"
    );
    let row: Option<FeatureRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(patch.epic_id)
        .bind(patch.team_id)
        .bind(patch.name.as_deref())
        .bind(patch.description.as_deref())
        .bind(patch.enabler_kind.as_deref())
        .bind(patch.status.as_deref())
        .bind(patch.meta.as_ref())
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row
        .ok_or(SafeWorkItemStoreError::NotFound("feature"))?
        .into())
}

/// Every feature of the tenant, optionally narrowed to one tranche, epic or team.
pub async fn list_features_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    tranche_id: Option<Uuid>,
    epic_id: Option<Uuid>,
    team_id: Option<Uuid>,
) -> Result<Vec<FeatureRecord>, SafeWorkItemStoreError> {
    let sql = format!(
        "SELECT {FEATURE_COLUMNS} FROM feature
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR tranche_id = $2)
            AND ($3::uuid IS NULL OR epic_id = $3)
            AND ($4::uuid IS NULL OR team_id = $4)
          ORDER BY tranche_id, key, id"
    );
    let rows: Vec<FeatureRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(tranche_id)
        .bind(epic_id)
        .bind(team_id)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

// ── the story → feature link ────────────────────────────────────────────────────────────

/// Why a card cannot name a feature.
#[derive(Debug, thiserror::Error)]
pub enum FeatureLinkError {
    /// The feature does not exist in this tenant.
    #[error("the feature does not exist in this tenant")]
    FeatureNotFound,
    /// The card does not exist in this tenant.
    #[error("the card does not exist in this tenant")]
    CardNotFound,
    /// The card's board project names no tranche (the ART).
    #[error("the card's project is not in a tranche")]
    ProjectWithoutTranche,
    /// The feature is in another tranche than the card's project.
    #[error("the feature is not in the card's project tranche")]
    OutsideTranche,
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

/// Refuse a feature that is not in the tranche of the card's board project.
///
/// The card reaches its project through `list → board → project`; the invariant is
/// `project.tranche_id = feature.tranche_id`. A project with no tranche cannot link a feature —
/// the link would claim a delivery the ART cannot see.
pub async fn ensure_feature_in_card_tranche_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    list_id: Uuid,
    feature_id: Uuid,
) -> Result<(), FeatureLinkError> {
    let feature_tranche: Option<Uuid> =
        sqlx::query_scalar("SELECT tranche_id FROM feature WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(feature_id)
            .fetch_optional(&mut *conn)
            .await?;
    let Some(feature_tranche) = feature_tranche else {
        return Err(FeatureLinkError::FeatureNotFound);
    };
    let project_tranche: Option<Option<Uuid>> = sqlx::query_scalar(
        "SELECT p.tranche_id
           FROM list l
           JOIN board b ON b.tenant_id = l.tenant_id AND b.id = l.board_id
           JOIN project p ON p.tenant_id = b.tenant_id AND p.id = b.project_id
          WHERE l.tenant_id = $1 AND l.id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(list_id)
    .fetch_optional(&mut *conn)
    .await?;
    match project_tranche {
        Some(Some(project)) if project == feature_tranche => Ok(()),
        Some(Some(_)) => Err(FeatureLinkError::OutsideTranche),
        Some(None) | None => Err(FeatureLinkError::ProjectWithoutTranche),
    }
}

/// Refuse a card update that would move a card's feature off its project's tranche.
///
/// A feature patch names a feature directly; this resolves the card's current lane so the same
/// invariant as [`ensure_feature_in_card_tranche_tx`] applies.
pub async fn ensure_feature_in_card_tranche_for_card_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    feature_id: Uuid,
) -> Result<(), FeatureLinkError> {
    let list_id: Option<Uuid> =
        sqlx::query_scalar("SELECT list_id FROM card WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(card_id)
            .fetch_optional(&mut *conn)
            .await?;
    let Some(list_id) = list_id else {
        return Err(FeatureLinkError::CardNotFound);
    };
    ensure_feature_in_card_tranche_tx(conn, tenant, list_id, feature_id).await
}
