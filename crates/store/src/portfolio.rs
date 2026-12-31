//! The portfolio surface that survives: `project_stakeholder` and the S03 `programme` rows the
//! `programmes.*` actions own (S08 Part A, data-arch §2.9).
//!
//! ⚠️ 2026-11-08: `project_capability`, `deliverable` and `register_item` lived here until migration 0011
//! dropped them — the S00 usage inventory measured all three at zero. Their store families, their catalogue
//! resolution and their `UnknownKind`/`UnknownCode` refusals went with the tables.
//!
//! Every query here is a `_tx` function: it takes an open `&mut PgConnection` the caller has
//! already scoped with [`crate::begin_scoped`], plus the [`TenantId`] it binds explicitly, so
//! the write and its `portfolio.changed` outbox row commit together (CONTRACT §7). **This
//! module writes no event** — the action layer emits `portfolio.changed` in that same
//! transaction, through `conveyor_actions::portfolio::emit_portfolio_event`, so a caller
//! still cannot separate a row from its announcement.
//!
//! **Every `project_id` is resolved in the caller's tenant before a write.** A single-column
//! FK does not enforce tenancy — referential-integrity checks bypass RLS, so a `tenant_id=A`
//! row can name tenant B's project and the FK accepts it (CONTRACT §2). [`crate::parent`] is
//! the one resolver; a miss is [`PortfolioStoreError::Parent`], never a row.
//!
//! **`meta` is read and written whole.** Nothing filters on a jsonb path, so no index is
//! implied and no caller can build a query the table cannot serve.
//!
//! **This module writes no event; the action layer emits.** Every create, update and delete
//! here returns the row it wrote and announces nothing. The one `portfolio.changed` row per
//! mutation is appended by `conveyor_actions::portfolio::emit_portfolio_event` in the same
//! transaction, so one pattern holds across the workspace: actions emit, the store never does
//! (S08 §5.11, CONTRACT §7). The payload is `{entity, id, op}`; the topic is
//! `<aggregate>:<id>`; the event type is [`PORTFOLIO_CHANGED`].
//!
//! The version is optimistic-concurrency, exactly as every other mutable aggregate in this
//! workspace: every `update_*_tx` and `delete_*_tx` takes the version the caller read and a
//! mismatch writes nothing (CONTRACT §3).

use chrono::{DateTime, NaiveDate, Utc};
use conveyor_domain::{TenantId, Version};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::parent::{Parent, ParentError, ensure_optional_parent_tx, ensure_parent_tx};
use crate::project::{decode_cursor, encode_cursor};
use crate::version_of;

// 2026-11-08: `REGISTER_KINDS`, `is_register_kind`, `DELIVERABLE_KINDS` and `CAPABILITY_KINDS` lived here.
// They described the three families that migration 0011 dropped (S00 day-2 verdicts), so they went with the
// tables; a vocabulary for a table that does not exist is a second source of truth.

/// The one event type every portfolio mutation emits (S08 §5.11).
pub const PORTFOLIO_CHANGED: &str = "portfolio.changed";

/// Why a portfolio read or write failed.
#[derive(Debug, thiserror::Error)]
pub enum PortfolioStoreError {
    /// No such row in this tenant.
    #[error("the portfolio row does not exist in this tenant")]
    NotFound,
    /// The row moved; the caller's `If-Match` precondition is stale.
    #[error("the row is at version {current}, not the expected version")]
    VersionMismatch {
        /// The version the row holds now.
        current: Version,
    },
    /// The page cursor is not one this module issued.
    #[error("the page cursor is malformed")]
    BadCursor,
    /// The kind is not one of the programme baseline trio.
    #[error("a programme baseline kind is management, governance or boundary")]
    UnknownBaselineKind,
    /// The baseline already carries an approver.
    #[error("the baseline is already approved")]
    AlreadyApproved,
    /// A referenced parent does not exist in this tenant.
    #[error(transparent)]
    Parent(#[from] ParentError),
    /// The programme stream does not exist in this tenant.
    #[error("the programme stream does not exist in this tenant")]
    StreamNotFound,
    /// The stream and the project belong to different programmes.
    #[error("the stream belongs to a different programme than the project")]
    StreamProgrammeMismatch,
    /// The tranche and the project belong to different programmes.
    #[error("the tranche belongs to a different programme than the project")]
    TrancheProgrammeMismatch,
    /// The stream is retired; it cannot take new work.
    #[error("the stream is retired")]
    StreamRetired,
    /// The project has no active membership to close.
    #[error("the project has no active {what} membership")]
    NoActiveMembership {
        /// `stream` or `tranche`.
        what: &'static str,
    },
    /// The programme tranche does not exist in this tenant.
    #[error("the programme tranche does not exist in this tenant")]
    TrancheNotFound,
    /// The stream's owning job does not exist in this tenant.
    #[error("the owner job does not exist in this tenant")]
    StreamOwnerNotFound,
    /// The programme's closure gate refused the write.
    #[error(transparent)]
    Closure(#[from] crate::spine::PlanStoreError),
    /// The safe-levels family (value stream / team / membership) refused the write.
    #[error(transparent)]
    SafeLevels(#[from] crate::safe_levels::SafeLevelStoreError),
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

// ── pagination ──────────────────────────────────────────────────────────────────────────

/// A portfolio page request: an opaque `(updated_at, id)` cursor and a limit.
///
/// `limit` is clamped by the caller (the action layer uses [`crate::actions::clamp_limit`]);
/// `cursor` is the opaque value the previous page returned and is never interpreted by a
/// client (CONTRACT §5).
#[derive(Clone, Debug, Default)]
pub struct PortfolioPage {
    /// The previous page's cursor, or `None` for the first page.
    pub cursor: Option<String>,
    /// The page size.
    pub limit: i64,
}

impl PortfolioPage {
    /// A first page of `limit` rows with no cursor.
    pub fn new(limit: i64) -> Self {
        Self {
            cursor: None,
            limit,
        }
    }
}

/// Decode a `(updated_at, id)` cursor: base64url of `"<rfc3339>|<uuid>"`.
///
/// This is [`crate::project::encode_cursor`]'s pair, read by the same decoder the governed
/// assets use; a malformed value is a refusal, never a silent first page.
fn decode_time_cursor(raw: &str) -> Option<(DateTime<Utc>, Uuid)> {
    let (at, id) = decode_cursor(raw)?;
    Some((
        DateTime::parse_from_rfc3339(&at).ok()?.with_timezone(&Utc),
        id,
    ))
}

/// The bindings a keyset list needs: the cursor's two halves and `limit + 1`.
///
/// One row more than the caller asked for is what lets a full page say whether another one
/// exists without a second query.
pub(crate) struct PageBindings {
    /// The cursor's `updated_at`, or `None` for the first page.
    pub(crate) at: Option<DateTime<Utc>>,
    /// The cursor's `id`, or `None` for the first page.
    pub(crate) after_id: Option<Uuid>,
    /// `limit + 1`.
    pub(crate) fetch: i64,
}

/// Decode the page's cursor and compute the fetch size.
pub(crate) fn page_bindings(page: &PortfolioPage) -> Result<PageBindings, PortfolioStoreError> {
    let limit = page.limit.max(1);
    let cursor = match page.cursor.as_deref() {
        None => None,
        Some(raw) => Some(decode_time_cursor(raw).ok_or(PortfolioStoreError::BadCursor)?),
    };
    Ok(PageBindings {
        at: cursor.map(|(at, _)| at),
        after_id: cursor.map(|(_, id)| id),
        fetch: limit.saturating_add(1),
    })
}

/// Split `limit + 1` rows into the page and its `next_cursor`.
pub(crate) fn page_split<Row>(
    mut rows: Vec<Row>,
    limit: i64,
    sort_key: impl Fn(&Row) -> (DateTime<Utc>, Uuid),
) -> (Vec<Row>, Option<String>) {
    if rows.len() as i64 > limit {
        rows.pop();
        let next = rows.last().map(|row| {
            let (at, id) = sort_key(row);
            encode_cursor(&at.to_rfc3339(), id)
        });
        (rows, next)
    } else {
        (rows, None)
    }
}

fn version_i64(version: Version) -> i64 {
    i64::try_from(version.get()).unwrap_or(i64::MAX)
}

// ── portfolio (D78's first-class row) ────────────────────────────────────────────────────

/// A first-class portfolio as the `portfolios.*` actions return it.
#[derive(Clone, Debug, PartialEq)]
pub struct PortfolioRecord {
    /// The row id.
    pub id: Uuid,
    /// The tenant-unique key.
    pub key: String,
    /// Display name; unique per tenant.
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

/// A portfolio to create.
#[derive(Clone, Debug)]
pub struct NewPortfolioRow {
    /// The tenant-unique key.
    pub key: String,
    /// Display name; unique per tenant.
    pub name: String,
    /// Free-text status; `active` when absent.
    pub status: Option<String>,
    /// The accountable user.
    pub owner_user_id: Option<Uuid>,
    /// Free metadata; `{}` when absent.
    pub meta: Value,
}

/// The editable fields of a portfolio. `None` leaves the column unchanged; `key` is immutable
/// identity, not an editable field.
#[derive(Clone, Debug, Default)]
pub struct PortfolioPatch {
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
struct PortfolioRow {
    id: Uuid,
    key: String,
    name: String,
    status: String,
    owner_user_id: Option<Uuid>,
    meta: Value,
    version: i64,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<PortfolioRow> for PortfolioRecord {
    fn from(row: PortfolioRow) -> Self {
        Self {
            id: row.id,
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

const PORTFOLIO_COLUMNS: &str = "id, key, name, status, owner_user_id, meta, version, \
                                 created_at, updated_at";

/// Insert a portfolio inside the caller's transaction.
pub async fn create_portfolio_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewPortfolioRow,
) -> Result<PortfolioRecord, PortfolioStoreError> {
    ensure_optional_parent_tx(&mut *conn, tenant, Parent::AppUser, input.owner_user_id).await?;
    let sql = format!(
        "INSERT INTO portfolio (tenant_id, key, name, status, owner_user_id, meta)
         VALUES ($1, $2, $3, coalesce($4, 'active'), $5, $6)
         RETURNING {PORTFOLIO_COLUMNS}"
    );
    let row: PortfolioRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(&input.key)
        .bind(&input.name)
        .bind(&input.status)
        .bind(input.owner_user_id)
        .bind(&input.meta)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row.into())
}

/// Read one portfolio inside the caller's tenant; another tenant's id is `None`.
pub async fn get_portfolio_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<PortfolioRecord>, PortfolioStoreError> {
    let sql = format!("SELECT {PORTFOLIO_COLUMNS} FROM portfolio WHERE tenant_id = $1 AND id = $2");
    let row: Option<PortfolioRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row.map(Into::into))
}

/// Apply an edit guarded by `expected_version`, or write nothing.
pub async fn update_portfolio_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: Version,
    patch: &PortfolioPatch,
) -> Result<PortfolioRecord, PortfolioStoreError> {
    ensure_optional_parent_tx(&mut *conn, tenant, Parent::AppUser, patch.owner_user_id).await?;
    let sql = format!(
        "SELECT {PORTFOLIO_COLUMNS} FROM portfolio WHERE tenant_id = $1 AND id = $2 FOR UPDATE"
    );
    let row: Option<PortfolioRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    let current: PortfolioRecord = row.ok_or(PortfolioStoreError::NotFound)?.into();
    if current.version != expected_version {
        return Err(PortfolioStoreError::VersionMismatch {
            current: current.version,
        });
    }
    let sql = format!(
        "UPDATE portfolio
            SET name = COALESCE($3, name),
                status = COALESCE($4, status),
                owner_user_id = COALESCE($5, owner_user_id),
                meta = COALESCE($6, meta),
                version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2
         RETURNING {PORTFOLIO_COLUMNS}"
    );
    let row: Option<PortfolioRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(patch.name.as_deref())
        .bind(patch.status.as_deref())
        .bind(patch.owner_user_id)
        .bind(patch.meta.as_ref())
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row.ok_or(PortfolioStoreError::NotFound)?.into())
}

/// One keyset page of portfolios, newest `updated_at` first.
pub async fn list_portfolios_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    page: &PortfolioPage,
) -> Result<(Vec<PortfolioRecord>, Option<String>), PortfolioStoreError> {
    let limit = page.limit.max(1);
    let bindings = page_bindings(page)?;
    let sql = format!(
        "SELECT {PORTFOLIO_COLUMNS} FROM portfolio
          WHERE tenant_id = $1
            AND ($2::timestamptz IS NULL OR (updated_at, id) < ($2::timestamptz, $3::uuid))
          ORDER BY updated_at DESC, id DESC
          LIMIT $4"
    );
    let rows: Vec<PortfolioRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(bindings.at)
        .bind(bindings.after_id)
        .bind(bindings.fetch)
        .fetch_all(&mut *conn)
        .await?;
    let (rows, next) = page_split(rows, limit, |row| (row.updated_at, row.id));
    Ok((rows.into_iter().map(Into::into).collect(), next))
}

/// The tenant's `default` portfolio id, without creating one.
pub async fn default_portfolio_id_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Option<Uuid>, PortfolioStoreError> {
    let id: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM portfolio WHERE tenant_id = $1 AND key = 'default'")
            .bind(tenant.as_uuid())
            .fetch_optional(&mut *conn)
            .await?;
    Ok(id)
}

/// The tenant's `default` portfolio id, created on demand.
///
/// 0122 backfills one per existing tenant and 0123's trigger creates one for a raw writer; this
/// is the explicit path the store uses for a programme or solo project that names no portfolio.
pub async fn ensure_default_portfolio_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Uuid, PortfolioStoreError> {
    sqlx::query(
        "INSERT INTO portfolio (tenant_id, key, name)
         VALUES ($1, 'default', 'Default portfolio')
         ON CONFLICT (tenant_id, key) DO NOTHING",
    )
    .bind(tenant.as_uuid())
    .execute(&mut *conn)
    .await?;
    default_portfolio_id_tx(conn, tenant)
        .await?
        .ok_or(PortfolioStoreError::NotFound)
}

/// Refuse a portfolio id that does not exist in the caller's tenant (the FK cannot see RLS).
pub async fn ensure_portfolio_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<(), PortfolioStoreError> {
    let present: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM portfolio WHERE tenant_id = $1 AND id = $2)",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .fetch_one(&mut *conn)
    .await?;
    if present {
        Ok(())
    } else {
        Err(PortfolioStoreError::NotFound)
    }
}

// ── programme (S03's table, the `programmes.*` actions) ─────────────────────────────────

/// A programme as every `programmes.*` action returns it.
///
/// S03's [`conveyor_domain::Programme`] is the slim aggregate; this is the full row, because
/// the action representation carries the timestamps and the `ETag`.
#[derive(Clone, Debug, PartialEq)]
pub struct ProgrammeRecord {
    /// The row id.
    pub id: Uuid,
    /// The first-class portfolio this programme belongs to (D78).
    pub portfolio_id: Uuid,
    /// The value stream this programme belongs to (#1595 P2; SAFe LPM).
    pub value_stream_id: Uuid,
    /// Display name; unique per tenant.
    pub name: String,
    /// Free-text status (`active` unless the caller said otherwise).
    pub status: String,
    /// The accountable user.
    pub owner_user_id: Option<Uuid>,
    /// The programme's shared values and the keys it locks against per-project override
    /// (`{ "values": {...}, "locked": [...] }`; a flat object is values with no locks).
    pub shared_config: Value,
    /// The optimistic-concurrency version (`ETag`).
    pub version: Version,
    /// When the row was created.
    pub created_at: DateTime<Utc>,
    /// When the row last changed.
    pub updated_at: DateTime<Utc>,
}

/// A programme to create.
#[derive(Clone, Debug)]
pub struct NewProgrammeRow {
    /// Display name; unique per tenant.
    pub name: String,
    /// Free-text status; `active` when absent.
    pub status: Option<String>,
    /// The accountable user.
    pub owner_user_id: Option<Uuid>,
    /// The portfolio to place the programme in; the tenant's default when absent.
    pub portfolio_id: Option<Uuid>,
    /// The value stream to place the programme in; the portfolio's `default` when absent.
    pub value_stream_id: Option<Uuid>,
    /// The programme's shared values and locked keys; `{}` when absent.
    pub shared_config: Value,
}

/// The editable fields of a programme. `None` leaves the column unchanged.
#[derive(Clone, Debug, Default)]
pub struct ProgrammePatch {
    /// The new display name.
    pub name: Option<String>,
    /// The new status.
    pub status: Option<String>,
    /// The new accountable user.
    pub owner_user_id: Option<Uuid>,
    /// The portfolio the programme moves to; `None` leaves it in place.
    pub portfolio_id: Option<Uuid>,
    /// The value stream the programme moves to; `None` leaves it in place (and moves it to the
    /// new portfolio's `default` when the portfolio changes).
    pub value_stream_id: Option<Uuid>,
    /// The new shared configuration; `None` leaves the column unchanged.
    pub shared_config: Option<Value>,
}

#[derive(Debug, sqlx::FromRow)]
struct ProgrammeRow {
    id: Uuid,
    portfolio_id: Uuid,
    value_stream_id: Uuid,
    name: String,
    status: String,
    owner_user_id: Option<Uuid>,
    shared_config: Value,
    version: i64,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<ProgrammeRow> for ProgrammeRecord {
    fn from(row: ProgrammeRow) -> Self {
        Self {
            id: row.id,
            portfolio_id: row.portfolio_id,
            value_stream_id: row.value_stream_id,
            name: row.name,
            status: row.status,
            owner_user_id: row.owner_user_id,
            shared_config: row.shared_config,
            version: version_of(row.version),
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

/// Resolve a programme's shared configuration against one project's overrides.
///
/// The stored shape is `{ "values": { key: value }, "locked": [key, ...] }`; a flat object is
/// read as the values with no locks, so an older caller that stored `{ "pi": 8 }` still
/// resolves. A **locked** key keeps the programme's value — a project override of a locked key
/// is ignored, not an error, because the programme is the authority (SPEC_V2 §8.2). Every other
/// key takes the override when supplied. The result always carries both `values` and `locked`,
/// so a reader never branches on which shape was written.
pub fn resolve_shared_config(programme: &Value, overrides: &Value) -> Value {
    let (mut values, locked) = shared_config_parts(programme);
    if let (Some(target), Some(source)) = (values.as_object_mut(), overrides.as_object()) {
        for (key, value) in source {
            if locked.iter().any(|locked_key| locked_key == key) {
                continue;
            }
            target.insert(key.clone(), value.clone());
        }
    }
    serde_json::json!({ "values": values, "locked": locked })
}

/// Split a stored shared configuration into its values object and its locked keys.
fn shared_config_parts(config: &Value) -> (Value, Vec<String>) {
    let object = config.as_object();
    let values = match object {
        Some(object) => match object.get("values") {
            Some(values) if values.is_object() => values.clone(),
            Some(_) => serde_json::json!({}),
            None => config.clone(),
        },
        None => serde_json::json!({}),
    };
    let locked = object
        .and_then(|object| object.get("locked"))
        .and_then(Value::as_array)
        .map(|keys| {
            keys.iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    (values, locked)
}

/// Resolve one project's effective configuration from its programme's `shared_config` and the
/// project's own overrides (`project.meta.shared_config`), keeping every locked programme key
/// (SPEC_V2 §5.1). Returns `None` for a project that does not exist in the caller's tenant.
///
/// This is the production resolver the project, binding, policy, budget and cadence read paths
/// consume; [`resolve_shared_config`] is its pure core.
pub async fn effective_project_config_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
) -> Result<Option<Value>, PortfolioStoreError> {
    let row: Option<(Option<Uuid>, Value)> = sqlx::query_as(
        "SELECT programme_id, COALESCE(meta, '{}'::jsonb)
           FROM project
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((programme_id, meta)) = row else {
        return Ok(None);
    };
    let overrides = meta
        .get("shared_config")
        .cloned()
        .unwrap_or_else(|| serde_json::json!({}));
    let programme_config = match programme_id {
        Some(id) => sqlx::query_scalar::<_, Value>(
            "SELECT shared_config FROM programme WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?
        .unwrap_or_else(|| serde_json::json!({})),
        None => serde_json::json!({}),
    };
    Ok(Some(resolve_shared_config(&programme_config, &overrides)))
}

/// The project read path's effective configuration: the resolved `{values, locked}` document.
pub async fn project_effective_config_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
) -> Result<Option<Value>, PortfolioStoreError> {
    effective_project_config_tx(conn, tenant, project_id).await
}

/// The binding read path's effective configuration: the resolved `{values, locked}` document.
pub async fn binding_effective_config_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
) -> Result<Option<Value>, PortfolioStoreError> {
    effective_project_config_tx(conn, tenant, project_id).await
}

/// The policy read path's effective configuration: the resolved `{values, locked}` document.
pub async fn policy_effective_config_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
) -> Result<Option<Value>, PortfolioStoreError> {
    effective_project_config_tx(conn, tenant, project_id).await
}

/// The budget read path's effective configuration: the resolved `{values, locked}` document.
pub async fn budget_effective_config_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
) -> Result<Option<Value>, PortfolioStoreError> {
    effective_project_config_tx(conn, tenant, project_id).await
}

/// The cadence read path's effective configuration: the resolved `{values, locked}` document.
pub async fn cadence_effective_config_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
) -> Result<Option<Value>, PortfolioStoreError> {
    effective_project_config_tx(conn, tenant, project_id).await
}

/// The first project of one programme in creation order — the project whose effective
/// configuration a programme-scoped cadence read resolves against.
pub async fn first_project_of_programme_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    programme_id: Uuid,
) -> Result<Option<Uuid>, PortfolioStoreError> {
    Ok(sqlx::query_scalar(
        "SELECT id FROM project
          WHERE tenant_id = $1 AND programme_id = $2
          ORDER BY created_at, id
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(programme_id)
    .fetch_optional(&mut *conn)
    .await?)
}

const PROGRAMME_COLUMNS: &str = "id, portfolio_id, value_stream_id, name, status, owner_user_id, \
                                 shared_config, version, created_at, updated_at";

/// A programme status as it is stored: trimmed and lower case, so ` Closed ` is `closed` for every
/// condition that compares it.
pub fn programme_status(status: &str) -> String {
    status.trim().to_lowercase()
}

/// Insert a programme inside the caller's transaction.
///
/// A programme is not created closed: a new one has no closure asset, so the closure conditions
/// [`update_programme_tx`] checks cannot hold.
pub async fn create_programme_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewProgrammeRow,
) -> Result<ProgrammeRecord, PortfolioStoreError> {
    let status = input.status.as_deref().map(programme_status);
    if status.as_deref() == Some("closed") {
        return Err(PortfolioStoreError::Closure(
            crate::spine::PlanStoreError::Illegal(
                conveyor_domain::spine::PlanError::ClosureAssetMissing,
            ),
        ));
    }
    ensure_optional_parent_tx(&mut *conn, tenant, Parent::AppUser, input.owner_user_id).await?;
    let portfolio_id = match input.portfolio_id {
        Some(id) => {
            ensure_portfolio_tx(&mut *conn, tenant, id).await?;
            id
        }
        None => ensure_default_portfolio_tx(&mut *conn, tenant).await?,
    };
    let value_stream_id = match input.value_stream_id {
        Some(id) => {
            crate::safe_levels::ensure_value_stream_in_portfolio_tx(
                &mut *conn,
                tenant,
                portfolio_id,
                id,
            )
            .await?;
            id
        }
        None => {
            crate::safe_levels::ensure_default_value_stream_tx(&mut *conn, tenant, portfolio_id)
                .await?
        }
    };
    let sql = format!(
        "INSERT INTO programme
            (tenant_id, portfolio_id, value_stream_id, name, status, owner_user_id, shared_config)
         VALUES ($1, $2, $3, $4, coalesce($5, 'active'), $6, $7)
         RETURNING {PROGRAMME_COLUMNS}"
    );
    let row: ProgrammeRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(portfolio_id)
        .bind(value_stream_id)
        .bind(&input.name)
        .bind(&status)
        .bind(input.owner_user_id)
        .bind(&input.shared_config)
        .fetch_one(&mut *conn)
        .await?;
    let record: ProgrammeRecord = row.into();
    Ok(record)
}

/// Read one programme inside the caller's tenant; another tenant's id is `None`.
pub async fn get_programme_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<ProgrammeRecord>, PortfolioStoreError> {
    let sql = format!("SELECT {PROGRAMME_COLUMNS} FROM programme WHERE tenant_id = $1 AND id = $2");
    let row: Option<ProgrammeRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row.map(Into::into))
}

/// Apply an edit guarded by `expected_version`, or write nothing.
pub async fn update_programme_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: Version,
    patch: &ProgrammePatch,
) -> Result<ProgrammeRecord, PortfolioStoreError> {
    ensure_optional_parent_tx(&mut *conn, tenant, Parent::AppUser, patch.owner_user_id).await?;
    let sql = format!(
        "SELECT {PROGRAMME_COLUMNS} FROM programme WHERE tenant_id = $1 AND id = $2 FOR UPDATE"
    );
    let row: Option<ProgrammeRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    let current: ProgrammeRecord = row.ok_or(PortfolioStoreError::NotFound)?.into();
    if current.version != expected_version {
        return Err(PortfolioStoreError::VersionMismatch {
            current: current.version,
        });
    }
    // A `closed` status is a transition, not an editable field: the closure conditions
    // must hold before the status can move, and the refusal writes nothing.
    let status = patch.status.as_deref().map(programme_status);
    if status.as_deref() == Some("closed") {
        crate::spine::assert_programme_can_close_tx(&mut *conn, tenant, id)
            .await
            .map_err(PortfolioStoreError::Closure)?;
    }
    if let Some(portfolio_id) = patch.portfolio_id {
        ensure_portfolio_tx(&mut *conn, tenant, portfolio_id).await?;
    }
    if let Some(value_stream_id) = patch.value_stream_id {
        let portfolio_id = patch.portfolio_id.unwrap_or(current.portfolio_id);
        crate::safe_levels::ensure_value_stream_in_portfolio_tx(
            &mut *conn,
            tenant,
            portfolio_id,
            value_stream_id,
        )
        .await?;
    }
    // A programme always sits in a value stream: when its portfolio moves and the caller names
    // no value stream, it moves to the new portfolio's `default` row.
    let next_value_stream_id = match (patch.portfolio_id, patch.value_stream_id) {
        (Some(portfolio_id), None) if portfolio_id != current.portfolio_id => Some(
            crate::safe_levels::ensure_default_value_stream_tx(&mut *conn, tenant, portfolio_id)
                .await?,
        ),
        (_, Some(value_stream_id)) => Some(value_stream_id),
        _ => None,
    };
    let sql = format!(
        "UPDATE programme
            SET name = COALESCE($3, name),
                status = COALESCE($4, status),
                owner_user_id = COALESCE($5, owner_user_id),
                portfolio_id = COALESCE($7, portfolio_id),
                value_stream_id = COALESCE($8, value_stream_id),
                shared_config = COALESCE($6, shared_config),
                version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2
         RETURNING {PROGRAMME_COLUMNS}"
    );
    let row: Option<ProgrammeRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(patch.name.as_deref())
        .bind(status.as_deref())
        .bind(patch.owner_user_id)
        .bind(patch.shared_config.as_ref())
        .bind(patch.portfolio_id)
        .bind(next_value_stream_id)
        .fetch_optional(&mut *conn)
        .await?;
    let record: ProgrammeRecord = row.ok_or(PortfolioStoreError::NotFound)?.into();
    // A project belongs to its programme's portfolio: moving the programme moves its projects,
    // in the same transaction, so no project is left in the old portfolio.
    if let Some(portfolio_id) = patch.portfolio_id
        && portfolio_id != current.portfolio_id
    {
        sqlx::query(
            "UPDATE project
                SET portfolio_id = $3, version = version + 1, updated_at = now()
              WHERE tenant_id = $1 AND programme_id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(portfolio_id)
        .execute(&mut *conn)
        .await?;
    }
    Ok(record)
}

/// One keyset page of programmes, newest `updated_at` first.
pub async fn list_programmes_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    page: &PortfolioPage,
) -> Result<(Vec<ProgrammeRecord>, Option<String>), PortfolioStoreError> {
    let limit = page.limit.max(1);
    let bindings = page_bindings(page)?;
    let sql = format!(
        "SELECT {PROGRAMME_COLUMNS} FROM programme
          WHERE tenant_id = $1
            AND ($2::timestamptz IS NULL OR (updated_at, id) < ($2::timestamptz, $3::uuid))
          ORDER BY updated_at DESC, id DESC
          LIMIT $4"
    );
    let rows: Vec<ProgrammeRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(bindings.at)
        .bind(bindings.after_id)
        .bind(bindings.fetch)
        .fetch_all(&mut *conn)
        .await?;
    let (rows, next) = page_split(rows, limit, |row| (row.updated_at, row.id));
    Ok((rows.into_iter().map(Into::into).collect(), next))
}

// ── programme_baseline (the MSP management/governance/boundary trio) ─────────────────────

/// The three kinds a programme baseline records.
pub const PROGRAMME_BASELINE_KINDS: [&str; 3] = ["management", "governance", "boundary"];

/// Whether `kind` names one of the trio.
pub fn is_programme_baseline_kind(kind: &str) -> bool {
    PROGRAMME_BASELINE_KINDS.contains(&kind)
}

/// A programme baseline as the `programmes.baseline*` actions return it.
#[derive(Clone, Debug, PartialEq)]
pub struct ProgrammeBaselineRecord {
    /// The row id.
    pub id: Uuid,
    /// The programme the baseline belongs to.
    pub programme_id: Uuid,
    /// `management | governance | boundary`.
    pub kind: String,
    /// The frozen snapshot: the programme, its tranches and its projects.
    pub snapshot: Value,
    /// When it was taken.
    pub taken_at: DateTime<Utc>,
    /// Who took it.
    pub taken_by: Uuid,
    /// Who approved it, if anyone. A distinct approver is the action layer's rule.
    pub approved_by: Option<Uuid>,
    /// The optimistic-concurrency version (`ETag`).
    pub version: Version,
    /// When the row was created.
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, sqlx::FromRow)]
struct ProgrammeBaselineRow {
    id: Uuid,
    programme_id: Uuid,
    kind: String,
    snapshot: Value,
    taken_at: DateTime<Utc>,
    taken_by: Uuid,
    approved_by: Option<Uuid>,
    version: i64,
    created_at: DateTime<Utc>,
}

impl From<ProgrammeBaselineRow> for ProgrammeBaselineRecord {
    fn from(row: ProgrammeBaselineRow) -> Self {
        Self {
            id: row.id,
            programme_id: row.programme_id,
            kind: row.kind,
            snapshot: row.snapshot,
            taken_at: row.taken_at,
            taken_by: row.taken_by,
            approved_by: row.approved_by,
            version: version_of(row.version),
            created_at: row.created_at,
        }
    }
}

const PROGRAMME_BASELINE_COLUMNS: &str = "id, programme_id, kind, snapshot, taken_at, taken_by, \
                                          approved_by, version, created_at";

/// Freeze the programme, its tranches and its projects as one baseline.
///
/// Everything the snapshot holds is read INSIDE the caller's transaction, so the rows that
/// commit with the baseline are the rows the snapshot describes. A later edit never rewrites
/// it — that is why a test can change a project and read the same snapshot back.
pub async fn take_programme_baseline_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    programme_id: Uuid,
    kind: &str,
    taken_by: Uuid,
) -> Result<ProgrammeBaselineRecord, PortfolioStoreError> {
    if !is_programme_baseline_kind(kind) {
        return Err(PortfolioStoreError::UnknownBaselineKind);
    }
    let programme = get_programme_tx(&mut *conn, tenant, programme_id)
        .await?
        .ok_or(PortfolioStoreError::NotFound)?;
    // The single-column FKs bypass RLS, so the taker is resolved in the caller's tenant
    // before the insert (CONTRACT §2) rather than left to the FK.
    ensure_parent_tx(&mut *conn, tenant, Parent::AppUser, taken_by).await?;
    let tranches: Value = sqlx::query_scalar(
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.number), '[]'::jsonb) FROM (
             SELECT id, programme_id, number, state, entry_criteria, exit_criteria, baseline_ref,
                    review_at, authorised_at, authorisation_review_id,
                    authorisation_approval_id, version, created_at, updated_at
               FROM programme_tranche
              WHERE tenant_id = $1 AND programme_id = $2
         ) t",
    )
    .bind(tenant.as_uuid())
    .bind(programme_id)
    .fetch_one(&mut *conn)
    .await?;
    let projects: Value = sqlx::query_scalar(
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.key), '[]'::jsonb) FROM (
             SELECT id, key, name, description, status, programme_id, project_type_code,
                    phase_code, owner_user_id, repo_url, meta, version, created_at, updated_at
               FROM project
              WHERE tenant_id = $1 AND programme_id = $2
         ) t",
    )
    .bind(tenant.as_uuid())
    .bind(programme_id)
    .fetch_one(&mut *conn)
    .await?;
    let snapshot = serde_json::json!({
        "programme": {
            "id": programme.id,
            "name": programme.name,
            "status": programme.status,
            "owner_user_id": programme.owner_user_id,
            "version": version_i64(programme.version),
            "created_at": programme.created_at,
            "updated_at": programme.updated_at,
        },
        "tranches": tranches,
        "projects": projects,
    });
    let sql = format!(
        "INSERT INTO programme_baseline (tenant_id, programme_id, kind, snapshot, taken_by)
         VALUES ($1, $2, $3, $4, $5)
         RETURNING {PROGRAMME_BASELINE_COLUMNS}"
    );
    let row: ProgrammeBaselineRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(programme_id)
        .bind(kind)
        .bind(&snapshot)
        .bind(taken_by)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row.into())
}

/// Read one baseline inside the caller's tenant; another tenant's id is `None`.
pub async fn get_programme_baseline_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<ProgrammeBaselineRecord>, PortfolioStoreError> {
    let sql = format!(
        "SELECT {PROGRAMME_BASELINE_COLUMNS} FROM programme_baseline
          WHERE tenant_id = $1 AND id = $2"
    );
    let row: Option<ProgrammeBaselineRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row.map(Into::into))
}

/// A programme's baselines, newest `taken_at` first.
pub async fn list_programme_baselines_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    programme_id: Uuid,
) -> Result<Vec<ProgrammeBaselineRecord>, PortfolioStoreError> {
    let sql = format!(
        "SELECT {PROGRAMME_BASELINE_COLUMNS} FROM programme_baseline
          WHERE tenant_id = $1 AND programme_id = $2
          ORDER BY taken_at DESC, id DESC"
    );
    let rows: Vec<ProgrammeBaselineRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(programme_id)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

/// Mark a baseline approved by `approver`.
///
/// The row is locked first so two approvals cannot both read "unapproved": absent is
/// [`PortfolioStoreError::NotFound`], an already-approved row is
/// [`PortfolioStoreError::AlreadyApproved`], and only then does the write bump the version.
pub async fn approve_programme_baseline_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    approver: Uuid,
) -> Result<ProgrammeBaselineRecord, PortfolioStoreError> {
    ensure_parent_tx(&mut *conn, tenant, Parent::AppUser, approver).await?;
    let sql = format!(
        "SELECT {PROGRAMME_BASELINE_COLUMNS} FROM programme_baseline
          WHERE tenant_id = $1 AND id = $2 FOR UPDATE"
    );
    let row: Option<ProgrammeBaselineRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    let current: ProgrammeBaselineRecord = row.ok_or(PortfolioStoreError::NotFound)?.into();
    if current.approved_by.is_some() {
        return Err(PortfolioStoreError::AlreadyApproved);
    }
    let sql = format!(
        "UPDATE programme_baseline
            SET approved_by = $3, version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2
         RETURNING {PROGRAMME_BASELINE_COLUMNS}"
    );
    let row: Option<ProgrammeBaselineRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(approver)
        .fetch_optional(&mut *conn)
        .await?;
    let record: ProgrammeBaselineRecord = row.ok_or(PortfolioStoreError::NotFound)?.into();
    Ok(record)
}

// ── project_stakeholder ─────────────────────────────────────────────────────────────────

/// A stakeholder as `stakeholders.*` returns it.
#[derive(Clone, Debug, PartialEq)]
pub struct ProjectStakeholderRecord {
    /// The row id.
    pub id: Uuid,
    /// The owning project.
    pub project_id: Uuid,
    /// The linked `app_user`, when the stakeholder has an account.
    pub user_id: Option<Uuid>,
    /// The display name (empty is legal: a stakeholder may be recorded before they are known).
    pub name: String,
    /// The contact email.
    pub email: Option<String>,
    /// Their role on the project.
    pub role: String,
    /// The optimistic-concurrency version (`ETag`).
    pub version: Version,
    /// When the row was created.
    pub created_at: DateTime<Utc>,
    /// When the row last changed.
    pub updated_at: DateTime<Utc>,
}

/// A stakeholder to create.
#[derive(Clone, Debug)]
pub struct NewStakeholder {
    /// The owning project, resolved in the caller's tenant.
    pub project_id: Uuid,
    /// The linked `app_user`.
    pub user_id: Option<Uuid>,
    /// The display name.
    pub name: String,
    /// The contact email.
    pub email: Option<String>,
    /// Their role on the project.
    pub role: String,
}

/// The editable fields of a stakeholder. `None` leaves the column unchanged.
#[derive(Clone, Debug, Default)]
pub struct StakeholderPatch {
    /// The new linked user.
    pub user_id: Option<Uuid>,
    /// The new display name.
    pub name: Option<String>,
    /// The new contact email.
    pub email: Option<String>,
    /// The new role.
    pub role: Option<String>,
}

#[derive(Debug, sqlx::FromRow)]
struct StakeholderRow {
    id: Uuid,
    project_id: Uuid,
    user_id: Option<Uuid>,
    name: String,
    email: Option<String>,
    role: String,
    version: i64,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<StakeholderRow> for ProjectStakeholderRecord {
    fn from(row: StakeholderRow) -> Self {
        Self {
            id: row.id,
            project_id: row.project_id,
            user_id: row.user_id,
            name: row.name,
            email: row.email,
            role: row.role,
            version: version_of(row.version),
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

const STAKEHOLDER_COLUMNS: &str = "id, project_id, user_id, name, email, role, version, \
                                   created_at, updated_at";

/// Insert a stakeholder, resolving the project and the linked user in the caller's tenant.
pub async fn create_stakeholder_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewStakeholder,
) -> Result<ProjectStakeholderRecord, PortfolioStoreError> {
    ensure_parent_tx(&mut *conn, tenant, Parent::Project, input.project_id).await?;
    ensure_optional_parent_tx(&mut *conn, tenant, Parent::AppUser, input.user_id).await?;
    let sql = format!(
        "INSERT INTO project_stakeholder (tenant_id, project_id, user_id, name, email, role)
         VALUES ($1, $2, $3, $4, $5, $6)
         RETURNING {STAKEHOLDER_COLUMNS}"
    );
    let row: StakeholderRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.project_id)
        .bind(input.user_id)
        .bind(&input.name)
        .bind(&input.email)
        .bind(&input.role)
        .fetch_one(&mut *conn)
        .await?;
    let record: ProjectStakeholderRecord = row.into();
    Ok(record)
}

/// Read one stakeholder inside the caller's tenant; another tenant's id is `None`.
pub async fn get_stakeholder_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<ProjectStakeholderRecord>, PortfolioStoreError> {
    let sql = format!(
        "SELECT {STAKEHOLDER_COLUMNS} FROM project_stakeholder WHERE tenant_id = $1 AND id = $2"
    );
    let row: Option<StakeholderRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row.map(Into::into))
}

/// Apply an edit guarded by `expected_version`, or write nothing.
pub async fn update_stakeholder_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: Version,
    patch: &StakeholderPatch,
) -> Result<ProjectStakeholderRecord, PortfolioStoreError> {
    ensure_optional_parent_tx(&mut *conn, tenant, Parent::AppUser, patch.user_id).await?;
    let sql = format!(
        "SELECT {STAKEHOLDER_COLUMNS} FROM project_stakeholder
          WHERE tenant_id = $1 AND id = $2 FOR UPDATE"
    );
    let row: Option<StakeholderRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    let current: ProjectStakeholderRecord = row.ok_or(PortfolioStoreError::NotFound)?.into();
    if current.version != expected_version {
        return Err(PortfolioStoreError::VersionMismatch {
            current: current.version,
        });
    }
    let sql = format!(
        "UPDATE project_stakeholder
            SET user_id = COALESCE($3, user_id),
                name = COALESCE($4, name),
                email = COALESCE($5, email),
                role = COALESCE($6, role),
                version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2
         RETURNING {STAKEHOLDER_COLUMNS}"
    );
    let row: Option<StakeholderRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(patch.user_id)
        .bind(patch.name.as_deref())
        .bind(patch.email.as_deref())
        .bind(patch.role.as_deref())
        .fetch_optional(&mut *conn)
        .await?;
    let record: ProjectStakeholderRecord = row.ok_or(PortfolioStoreError::NotFound)?.into();
    Ok(record)
}

/// Delete one stakeholder, returning the row as it was.
///
/// The parent is resolved first (CONTRACT §2 — a delete is not an exemption), then the row is
/// removed with the caller's version in the predicate, so a concurrent edit is a
/// [`PortfolioStoreError::VersionMismatch`] rather than a lost update.
pub async fn delete_stakeholder_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: Version,
) -> Result<ProjectStakeholderRecord, PortfolioStoreError> {
    let prior = get_stakeholder_tx(&mut *conn, tenant, id)
        .await?
        .ok_or(PortfolioStoreError::NotFound)?;
    ensure_parent_tx(&mut *conn, tenant, Parent::Project, prior.project_id).await?;
    if prior.version != expected_version {
        return Err(PortfolioStoreError::VersionMismatch {
            current: prior.version,
        });
    }
    let sql = format!(
        "DELETE FROM project_stakeholder
          WHERE tenant_id = $1 AND id = $2 AND version = $3
         RETURNING {STAKEHOLDER_COLUMNS}"
    );
    let row: Option<StakeholderRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(version_i64(expected_version))
        .fetch_optional(&mut *conn)
        .await?;
    match row {
        Some(row) => {
            let record: ProjectStakeholderRecord = row.into();
            Ok(record)
        }
        None => Err(stale_or_missing(
            get_stakeholder_tx(&mut *conn, tenant, id).await?,
        )),
    }
}

/// The filters `stakeholders.list` accepts.
#[derive(Clone, Debug, Default)]
pub struct StakeholderFilter {
    /// Only stakeholders of this project.
    pub project_id: Option<Uuid>,
}

/// One keyset page of stakeholders, newest `updated_at` first.
pub async fn list_stakeholders_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    filter: &StakeholderFilter,
    page: &PortfolioPage,
) -> Result<(Vec<ProjectStakeholderRecord>, Option<String>), PortfolioStoreError> {
    let limit = page.limit.max(1);
    let bindings = page_bindings(page)?;
    let sql = format!(
        "SELECT {STAKEHOLDER_COLUMNS} FROM project_stakeholder
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR project_id = $2)
            AND ($3::timestamptz IS NULL OR (updated_at, id) < ($3::timestamptz, $4::uuid))
          ORDER BY updated_at DESC, id DESC
          LIMIT $5"
    );
    let rows: Vec<StakeholderRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(filter.project_id)
        .bind(bindings.at)
        .bind(bindings.after_id)
        .bind(bindings.fetch)
        .fetch_all(&mut *conn)
        .await?;
    let (rows, next) = page_split(rows, limit, |row| (row.updated_at, row.id));
    Ok((rows.into_iter().map(Into::into).collect(), next))
}

/// `(current)` when a concurrent change beat the caller's delete, `NotFound` when the row is
/// gone. One expression, used by every family's delete so the two outcomes cannot diverge.
fn stale_or_missing<Record>(current: Option<Record>) -> PortfolioStoreError
where
    Record: HasVersion,
{
    match current {
        Some(record) => PortfolioStoreError::VersionMismatch {
            current: record.version(),
        },
        None => PortfolioStoreError::NotFound,
    }
}

/// The version accessor `stale_or_missing` needs; implemented by every record above.
pub trait HasVersion {
    /// The row's optimistic-concurrency version.
    fn version(&self) -> Version;
}

macro_rules! has_version {
    ($($record:ty),+ $(,)?) => {
        $(
            impl HasVersion for $record {
                fn version(&self) -> Version {
                    self.version
                }
            }
        )+
    };
}

has_version!(
    ProgrammeRecord,
    ProgrammeBaselineRecord,
    ProjectStakeholderRecord,
);

// ── programme streams and the stream × tranche matrix (#1592) ───────────────────────────

/// A programme stream — the guide's workstream: related work grouped over time.
#[derive(Clone, Debug)]
pub struct StreamRecord {
    /// The row id.
    pub id: Uuid,
    /// The programme the stream belongs to.
    pub programme_id: Uuid,
    /// The stable code within the programme.
    pub code: String,
    /// The display title.
    pub title: String,
    /// The accountable job.
    pub owner_job_id: Option<Uuid>,
    /// When the stream was retired; `None` while it can take new work.
    pub retired_at: Option<DateTime<Utc>>,
    /// The optimistic-concurrency version.
    pub version: Version,
    /// When the row was created.
    pub created_at: DateTime<Utc>,
    /// When the row last changed.
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, sqlx::FromRow)]
struct StreamRow {
    id: Uuid,
    programme_id: Uuid,
    code: String,
    title: String,
    owner_job_id: Option<Uuid>,
    retired_at: Option<DateTime<Utc>>,
    version: i64,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<StreamRow> for StreamRecord {
    fn from(row: StreamRow) -> Self {
        Self {
            id: row.id,
            programme_id: row.programme_id,
            code: row.code,
            title: row.title,
            owner_job_id: row.owner_job_id,
            retired_at: row.retired_at,
            version: version_of(row.version),
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

const STREAM_COLUMNS: &str = "id, programme_id, code, title, owner_job_id, retired_at, version, \
                              created_at, updated_at";

/// The fields a new stream carries.
#[derive(Clone, Debug)]
pub struct NewStreamRow {
    /// The programme.
    pub programme_id: Uuid,
    /// The stable code within the programme.
    pub code: String,
    /// The display title.
    pub title: String,
    /// The accountable job.
    pub owner_job_id: Option<Uuid>,
}

/// Create one stream; a duplicate code in the programme is the store's `409`.
pub async fn create_stream_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewStreamRow,
) -> Result<StreamRecord, PortfolioStoreError> {
    ensure_parent_tx(&mut *conn, tenant, Parent::Programme, input.programme_id).await?;
    if let Some(owner) = input.owner_job_id {
        let found: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM job_catalogue WHERE tenant_id = $1 AND id = $2)",
        )
        .bind(tenant.as_uuid())
        .bind(owner)
        .fetch_one(&mut *conn)
        .await?;
        if !found {
            return Err(PortfolioStoreError::StreamOwnerNotFound);
        }
    }
    let sql = format!(
        "INSERT INTO programme_stream (tenant_id, programme_id, code, title, owner_job_id)
         VALUES ($1, $2, $3, $4, $5)
         RETURNING {STREAM_COLUMNS}"
    );
    let row: StreamRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.programme_id)
        .bind(&input.code)
        .bind(&input.title)
        .bind(input.owner_job_id)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row.into())
}

/// Read one stream of this tenant.
pub async fn get_stream_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<StreamRecord>, PortfolioStoreError> {
    let sql =
        format!("SELECT {STREAM_COLUMNS} FROM programme_stream WHERE tenant_id = $1 AND id = $2");
    let row: Option<StreamRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row.map(Into::into))
}

/// List a programme's streams, retired rows included when asked.
pub async fn list_streams_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    programme_id: Uuid,
    include_retired: bool,
) -> Result<Vec<StreamRecord>, PortfolioStoreError> {
    let sql = format!(
        "SELECT {STREAM_COLUMNS} FROM programme_stream
          WHERE tenant_id = $1 AND programme_id = $2
            AND ($3 OR retired_at IS NULL)
          ORDER BY code"
    );
    let rows: Vec<StreamRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(programme_id)
        .bind(include_retired)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

/// Retire a stream. A repeat retirement is the same fact: the row is returned unchanged.
pub async fn retire_stream_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: Version,
) -> Result<StreamRecord, PortfolioStoreError> {
    let sql = format!(
        "SELECT {STREAM_COLUMNS} FROM programme_stream
          WHERE tenant_id = $1 AND id = $2 FOR UPDATE"
    );
    let row: Option<StreamRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    let current: StreamRecord = row.ok_or(PortfolioStoreError::StreamNotFound)?.into();
    if current.version != expected_version {
        return Err(PortfolioStoreError::VersionMismatch {
            current: current.version,
        });
    }
    if current.retired_at.is_some() {
        return Ok(current);
    }
    let sql = format!(
        "UPDATE programme_stream
            SET retired_at = now(), version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2
          RETURNING {STREAM_COLUMNS}"
    );
    let row: StreamRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row.into())
}

/// Assign a project to a stream, closing the previous stream's active row when it changes.
///
/// The repeat of the same assignment is idempotent: it returns the open row. A different
/// stream closes the old membership at the new one's start date and inserts the new row, so
/// the stream history survives the move.
pub async fn assign_project_stream_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
    stream_id: Uuid,
    effective_from: Option<NaiveDate>,
) -> Result<StreamMembershipRecord, PortfolioStoreError> {
    let project_programme: Option<Option<Uuid>> =
        sqlx::query_scalar("SELECT programme_id FROM project WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(project_id)
            .fetch_optional(&mut *conn)
            .await?;
    let Some(project_programme) = project_programme else {
        return Err(PortfolioStoreError::Parent(ParentError::NotFound {
            parent: Parent::Project,
        }));
    };
    let stream: Option<(Uuid, Option<DateTime<Utc>>)> = sqlx::query_as(
        "SELECT programme_id, retired_at FROM programme_stream
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(stream_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((stream_programme, retired_at)) = stream else {
        return Err(PortfolioStoreError::StreamNotFound);
    };
    if project_programme != Some(stream_programme) {
        return Err(PortfolioStoreError::StreamProgrammeMismatch);
    }
    if retired_at.is_some() {
        return Err(PortfolioStoreError::StreamRetired);
    }
    let start = effective_from.unwrap_or_else(|| Utc::now().date_naive());
    let active: Option<(Uuid, Uuid)> = sqlx::query_as(
        "SELECT id, stream_id FROM project_stream_membership
          WHERE tenant_id = $1 AND project_id = $2 AND effective_to IS NULL
          FOR UPDATE",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .fetch_optional(&mut *conn)
    .await?;
    if let Some((membership_id, current_stream)) = active {
        if current_stream == stream_id {
            return active_stream_membership_tx(&mut *conn, tenant, project_id).await;
        }
        sqlx::query(
            "UPDATE project_stream_membership
                SET effective_to = $3, version = version + 1, updated_at = now()
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(membership_id)
        .bind(start)
        .execute(&mut *conn)
        .await?;
    }
    sqlx::query(
        "INSERT INTO project_stream_membership
             (tenant_id, project_id, stream_id, effective_from)
         VALUES ($1, $2, $3, $4)",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .bind(stream_id)
    .bind(start)
    .execute(&mut *conn)
    .await?;
    active_stream_membership_tx(&mut *conn, tenant, project_id).await
}

/// The project's active stream membership.
pub async fn active_stream_membership_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
) -> Result<StreamMembershipRecord, PortfolioStoreError> {
    let sql = "SELECT id, project_id, stream_id, effective_from, effective_to
                 FROM project_stream_membership
                WHERE tenant_id = $1 AND project_id = $2 AND effective_to IS NULL";
    let row: Option<StreamMembershipRecord> = sqlx::query_as(sql)
        .bind(tenant.as_uuid())
        .bind(project_id)
        .fetch_optional(&mut *conn)
        .await?;
    row.ok_or(PortfolioStoreError::NoActiveMembership { what: "stream" })
}

/// Close the project's active stream membership.
pub async fn unassign_project_stream_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
) -> Result<(), PortfolioStoreError> {
    let removed = sqlx::query(
        "UPDATE project_stream_membership
            SET effective_to = GREATEST(current_date, effective_from),
                version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND project_id = $2 AND effective_to IS NULL",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .execute(&mut *conn)
    .await?
    .rows_affected();
    if removed == 0 {
        return Err(PortfolioStoreError::NoActiveMembership { what: "stream" });
    }
    Ok(())
}

/// Assign a project to one of its programme's tranches, with the same close-and-open history.
pub async fn assign_project_tranche_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
    tranche_id: Uuid,
    effective_from: Option<NaiveDate>,
) -> Result<TrancheMembershipRecord, PortfolioStoreError> {
    let project: Option<(Option<Uuid>, Option<Uuid>)> = sqlx::query_as(
        "SELECT programme_id, tranche_id FROM project WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((project_programme, project_tranche)) = project else {
        return Err(PortfolioStoreError::Parent(ParentError::NotFound {
            parent: Parent::Project,
        }));
    };
    let tranche_programme: Option<Uuid> = sqlx::query_scalar(
        "SELECT programme_id FROM programme_tranche WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(tranche_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(tranche_programme) = tranche_programme else {
        return Err(PortfolioStoreError::TrancheNotFound);
    };
    if project_programme != Some(tranche_programme) {
        return Err(PortfolioStoreError::TrancheProgrammeMismatch);
    }
    let start = effective_from.unwrap_or_else(|| Utc::now().date_naive());
    let active: Option<(Uuid, Uuid)> = sqlx::query_as(
        "SELECT id, tranche_id FROM project_tranche_membership
          WHERE tenant_id = $1 AND project_id = $2 AND effective_to IS NULL
          FOR UPDATE",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .fetch_optional(&mut *conn)
    .await?;
    if let Some((membership_id, current_tranche)) = active {
        if current_tranche == tranche_id {
            // The membership is already open; keep the project's tranche column pointing at
            // the same row it names (the start gate reads the column, the matrix the history).
            if project_tranche != Some(tranche_id) {
                crate::project::set_project_tranche_tx(
                    &mut *conn,
                    tenant,
                    project_id,
                    Some(tranche_id),
                )
                .await?;
            }
            return active_tranche_membership_tx(&mut *conn, tenant, project_id).await;
        }
        sqlx::query(
            "UPDATE project_tranche_membership
                SET effective_to = $3, version = version + 1, updated_at = now()
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(membership_id)
        .bind(start)
        .execute(&mut *conn)
        .await?;
    }
    sqlx::query(
        "INSERT INTO project_tranche_membership
             (tenant_id, project_id, tranche_id, effective_from)
         VALUES ($1, $2, $3, $4)",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .bind(tranche_id)
    .bind(start)
    .execute(&mut *conn)
    .await?;
    // Keep the denormalized column consistent with the active membership the matrix reads.
    if project_tranche != Some(tranche_id) {
        crate::project::set_project_tranche_tx(&mut *conn, tenant, project_id, Some(tranche_id))
            .await?;
    }
    active_tranche_membership_tx(&mut *conn, tenant, project_id).await
}

/// The project's active tranche membership.
pub async fn active_tranche_membership_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
) -> Result<TrancheMembershipRecord, PortfolioStoreError> {
    let sql = "SELECT id, project_id, tranche_id, effective_from, effective_to
                 FROM project_tranche_membership
                WHERE tenant_id = $1 AND project_id = $2 AND effective_to IS NULL";
    let row: Option<TrancheMembershipRecord> = sqlx::query_as(sql)
        .bind(tenant.as_uuid())
        .bind(project_id)
        .fetch_optional(&mut *conn)
        .await?;
    row.ok_or(PortfolioStoreError::NoActiveMembership { what: "tranche" })
}

/// Close the project's active tranche membership and clear its tranche column.
pub async fn unassign_project_tranche_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
) -> Result<(), PortfolioStoreError> {
    let removed = sqlx::query(
        "UPDATE project_tranche_membership
            SET effective_to = GREATEST(current_date, effective_from),
                version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND project_id = $2 AND effective_to IS NULL",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .execute(&mut *conn)
    .await?
    .rows_affected();
    if removed == 0 {
        return Err(PortfolioStoreError::NoActiveMembership { what: "tranche" });
    }
    // No active membership means no tranche assignment: clearing the column keeps the start
    // gate (which prefers it) in step with the matrix (which reads memberships).
    crate::project::set_project_tranche_tx(&mut *conn, tenant, project_id, None).await?;
    Ok(())
}

/// One project's active stream membership.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct StreamMembershipRecord {
    /// The membership row.
    pub id: Uuid,
    /// The project.
    pub project_id: Uuid,
    /// The stream.
    pub stream_id: Uuid,
    /// The first day of the membership.
    pub effective_from: NaiveDate,
    /// The last day; `None` while active.
    pub effective_to: Option<NaiveDate>,
}

/// One project's active tranche membership.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct TrancheMembershipRecord {
    /// The membership row.
    pub id: Uuid,
    /// The project.
    pub project_id: Uuid,
    /// The tranche.
    pub tranche_id: Uuid,
    /// The first day of the membership.
    pub effective_from: NaiveDate,
    /// The last day; `None` while active.
    pub effective_to: Option<NaiveDate>,
}

/// One tranche of the matrix's columns.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct MatrixTranche {
    /// The tranche id.
    pub id: Uuid,
    /// The programme-scoped tranche number.
    pub number: i32,
    /// The tranche state.
    pub state: String,
}

/// One project of the matrix's cells.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct MatrixProject {
    /// The project id.
    pub id: Uuid,
    /// The stable key.
    pub key: String,
    /// The display name.
    pub name: String,
}

/// One stream × tranche cell.
#[derive(Clone, Debug)]
pub struct MatrixCell {
    /// The stream.
    pub stream_id: Uuid,
    /// The tranche.
    pub tranche_id: Uuid,
    /// The projects whose active memberships meet in this cell.
    pub projects: Vec<MatrixProject>,
}

/// The stream × tranche matrix, including the projects with no complete membership.
#[derive(Clone, Debug)]
pub struct StreamMatrix {
    /// The programme.
    pub programme_id: Uuid,
    /// Every stream of the programme, retired rows included.
    pub streams: Vec<StreamRecord>,
    /// Every live tranche of the programme, in number order.
    pub tranches: Vec<MatrixTranche>,
    /// Every stream × tranche cell, empty cells included.
    pub cells: Vec<MatrixCell>,
    /// Projects missing an active stream or tranche membership.
    pub unassigned: Vec<MatrixProject>,
}

/// Read the matrix from the record: memberships decide, never `project.meta.tranche`.
pub async fn stream_matrix_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    programme_id: Uuid,
) -> Result<StreamMatrix, PortfolioStoreError> {
    ensure_parent_tx(&mut *conn, tenant, Parent::Programme, programme_id).await?;
    let streams = list_streams_tx(&mut *conn, tenant, programme_id, true).await?;
    let tranches: Vec<MatrixTranche> = sqlx::query_as(
        "SELECT id, number, state FROM programme_tranche
          WHERE tenant_id = $1 AND programme_id = $2
          ORDER BY number",
    )
    .bind(tenant.as_uuid())
    .bind(programme_id)
    .fetch_all(&mut *conn)
    .await?;
    let projects: Vec<MatrixProject> = sqlx::query_as(
        "SELECT id, key, name FROM project
          WHERE tenant_id = $1 AND programme_id = $2
          ORDER BY key",
    )
    .bind(tenant.as_uuid())
    .bind(programme_id)
    .fetch_all(&mut *conn)
    .await?;
    let stream_by_project: Vec<(Uuid, Uuid)> = sqlx::query_as(
        "SELECT m.project_id, m.stream_id
           FROM project_stream_membership m
           JOIN project p ON p.tenant_id = m.tenant_id AND p.id = m.project_id
          WHERE m.tenant_id = $1 AND p.programme_id = $2 AND m.effective_to IS NULL",
    )
    .bind(tenant.as_uuid())
    .bind(programme_id)
    .fetch_all(&mut *conn)
    .await?;
    let tranche_by_project: Vec<(Uuid, Uuid)> = sqlx::query_as(
        "SELECT m.project_id, m.tranche_id
           FROM project_tranche_membership m
           JOIN project p ON p.tenant_id = m.tenant_id AND p.id = m.project_id
          WHERE m.tenant_id = $1 AND p.programme_id = $2 AND m.effective_to IS NULL",
    )
    .bind(tenant.as_uuid())
    .bind(programme_id)
    .fetch_all(&mut *conn)
    .await?;
    let stream_of: std::collections::HashMap<Uuid, Uuid> = stream_by_project.into_iter().collect();
    let tranche_of: std::collections::HashMap<Uuid, Uuid> =
        tranche_by_project.into_iter().collect();
    let mut cells = Vec::with_capacity(streams.len() * tranches.len());
    for stream in &streams {
        for tranche in &tranches {
            let in_cell = projects
                .iter()
                .filter(|project| {
                    stream_of.get(&project.id) == Some(&stream.id)
                        && tranche_of.get(&project.id) == Some(&tranche.id)
                })
                .cloned()
                .collect();
            cells.push(MatrixCell {
                stream_id: stream.id,
                tranche_id: tranche.id,
                projects: in_cell,
            });
        }
    }
    let unassigned = projects
        .iter()
        .filter(|project| {
            !stream_of.contains_key(&project.id) || !tranche_of.contains_key(&project.id)
        })
        .cloned()
        .collect();
    Ok(StreamMatrix {
        programme_id,
        streams,
        tranches,
        cells,
        unassigned,
    })
}
