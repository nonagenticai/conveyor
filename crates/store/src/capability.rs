#![forbid(unsafe_code)]
//! S15's capability store: the aggregate, its configured executor, the knowledge bindings, the
//! relation edges and the two queries a run resolves through.
//!
//! Every function is `_tx` and takes the caller's connection: a capability write and the event it
//! emits belong to one transaction, and readiness is resolved before a run row exists. Every query
//! filters `tenant_id = $1` even though RLS is FORCE-enabled — the explicit predicate is the first
//! line of defence, the policy the second.
//!
//! `capability_agent` is configuration, never a loop (CONTRACT §17): nothing here calls a model.

use chrono::{DateTime, Utc};
use conveyor_domain::capability::assessment::without_readings;
use conveyor_domain::capability::{CapabilityStatus, RelationKind};
use conveyor_domain::{IdError, TenantId};
use rust_decimal::Decimal;
use serde_json::Value;
use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

use crate::catalogue::ImportCounts;
use crate::parent::{Parent, ParentError, ensure_parent_tx};

/// Why a capability operation failed.
#[derive(Debug, thiserror::Error)]
pub enum CapabilityStoreError {
    /// No such row in this tenant.
    #[error("the capability does not exist in this tenant")]
    NotFound,
    /// A capability with this code already exists (`capability_tenant_code_key`).
    #[error("a capability with that code already exists")]
    DuplicateCode,
    /// An agent with this key already exists (`capability_agent_tenant_key_key`).
    #[error("a capability agent with that key already exists")]
    DuplicateKey,
    /// The row moved on since the caller read it.
    #[error("the capability agent is at version {current}, not the version the caller supplied")]
    VersionMismatch {
        /// The row's current version.
        current: i64,
    },
    /// A publish was asked of a row that is not a draft.
    #[error("the capability is {0}, not a draft")]
    NotDraft(String),
    /// A create or an edit named `active`; only a publication sets it.
    #[error("a capability becomes active through its publication")]
    PublicationRequired,
    /// A draft was to be retired, or a create named `retired`; a publication comes first.
    #[error("a capability is retired only after it was published")]
    NotPublished,
    /// An edit would change an approved field of an active or retired capability in place.
    #[error("{0} of a published capability changes through a draft and a new publication")]
    ApprovedField(&'static str),
    /// An edit would change the action patterns while runs on the capability are unfinished.
    #[error("{0} unfinished run(s) name the capability; its action patterns change after them")]
    UnfinishedRuns(i64),
    /// A referenced capability does not exist in this tenant.
    #[error(transparent)]
    Parent(#[from] ParentError),
    /// A referenced portfolio does not exist in this tenant.
    #[error(transparent)]
    Portfolio(#[from] crate::portfolio::PortfolioStoreError),
    /// The parent capability belongs to another portfolio.
    #[error("capability {parent} is not in portfolio {portfolio}")]
    ParentOutsidePortfolio {
        /// The named parent.
        parent: Uuid,
        /// The portfolio the child is being written into.
        portfolio: Uuid,
    },
    /// The parent edge would close a cycle.
    #[error("capability {parent} is a descendant of {child}")]
    ParentCycle {
        /// The named parent.
        parent: Uuid,
        /// The capability being edited.
        child: Uuid,
    },
    /// The named capability domain does not exist in this tenant.
    #[error("capability domain {0} does not exist in this tenant")]
    DomainNotFound(Uuid),
    /// An autonomy ceiling the vocabulary does not accept.
    #[error("{0:?} is not an autonomy ceiling")]
    UnknownCeiling(String),
    /// A stored version was not a valid [`conveyor_domain::Version`] (impossible under the schema).
    #[error(transparent)]
    Id(#[from] IdError),
    /// A status the column does not accept (capability or agent — one vocabulary).
    #[error("{0:?} is not a capability status")]
    UnknownStatus(String),
    /// A required text field is blank; the column's CHECK would otherwise surface as a 500.
    #[error("{0} must not be blank")]
    Blank(&'static str),
    /// A knowledge pack version must be a positive integer.
    #[error("pack_version must be positive, got {0}")]
    BadPackVersion(i32),
    /// A seed row names a relation kind the column does not accept.
    #[error("the seed relation {0:?} -> {1:?} has an unknown kind {2:?}")]
    UnknownRelation(String, String, String),
    /// A seed relation names a capability that is not in the document.
    #[error("the seed relation names unknown capability {0:?}")]
    UnknownCapability(String),
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

const CAPABILITY_COLUMNS: &str = "id, portfolio_id, parent_id, domain_id, code, label, \
     description, status, meta, version, created_at, updated_at, action_patterns";

const AGENT_COLUMNS: &str = "id, capability_id, key, status, model_ref, prompt_ref, params, \
     allowed_actions, max_iterations, timeout_secs, version, created_at, updated_at";

/// A capability row as stored.
#[derive(Clone, Debug)]
pub struct CapabilityRecord {
    /// The row id.
    pub id: Uuid,
    /// The portfolio the capability belongs to (migration 0174; `default` when unspecified).
    pub portfolio_id: Uuid,
    /// The parent capability, when the capability is decomposed.
    pub parent_id: Option<Uuid>,
    /// The capability domain (seeded in 0175); `None` until the domain is assigned.
    pub domain_id: Option<Uuid>,
    /// The tenant-wide unique code (`analysis`, `architecture`, …).
    pub code: String,
    /// The display label.
    pub label: String,
    /// The description (`''` when absent).
    pub description: String,
    /// `draft | active | retired`.
    pub status: String,
    /// Free-form metadata.
    pub meta: Value,
    /// The action patterns this capability covers (`repo.read`, `repo.*`; 0175).
    pub action_patterns: Vec<String>,
    /// The optimistic-concurrency version.
    pub version: i64,
    /// Creation time.
    pub created_at: DateTime<Utc>,
    /// Last change time.
    pub updated_at: DateTime<Utc>,
}

#[derive(FromRow)]
struct CapabilityRow {
    id: Uuid,
    portfolio_id: Uuid,
    parent_id: Option<Uuid>,
    domain_id: Option<Uuid>,
    code: String,
    label: String,
    description: String,
    status: String,
    meta: Value,
    action_patterns: Vec<String>,
    version: i64,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<CapabilityRow> for CapabilityRecord {
    fn from(row: CapabilityRow) -> Self {
        Self {
            id: row.id,
            portfolio_id: row.portfolio_id,
            parent_id: row.parent_id,
            domain_id: row.domain_id,
            code: row.code,
            label: row.label,
            description: row.description,
            status: row.status,
            meta: row.meta,
            action_patterns: row.action_patterns,
            version: row.version,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

/// A configured executor for one capability.
#[derive(Clone, Debug)]
pub struct AgentRecord {
    /// The row id.
    pub id: Uuid,
    /// The capability it executes.
    pub capability_id: Uuid,
    /// Tenant-wide unique key.
    pub key: String,
    /// `draft | active | retired`.
    pub status: String,
    /// The model registry reference.
    pub model_ref: String,
    /// The built-in prompt, `<name>@<version>`.
    pub prompt_ref: Option<String>,
    /// Free-form parameters carried into the step input.
    pub params: Value,
    /// The actions the executor may invoke.
    pub allowed_actions: Vec<String>,
    /// The loop's iteration ceiling (`1..=32`).
    pub max_iterations: i32,
    /// The loop's wall-clock ceiling (`1..=1200`; widened by `0114`).
    pub timeout_secs: i32,
    /// The optimistic-concurrency version.
    pub version: i64,
    /// Creation time.
    pub created_at: DateTime<Utc>,
    /// Last change time.
    pub updated_at: DateTime<Utc>,
}

#[derive(FromRow)]
struct AgentRow {
    id: Uuid,
    capability_id: Uuid,
    key: String,
    status: String,
    model_ref: String,
    prompt_ref: Option<String>,
    params: Value,
    allowed_actions: Vec<String>,
    max_iterations: i32,
    timeout_secs: i32,
    version: i64,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<AgentRow> for AgentRecord {
    fn from(row: AgentRow) -> Self {
        Self {
            id: row.id,
            capability_id: row.capability_id,
            key: row.key,
            status: row.status,
            model_ref: row.model_ref,
            prompt_ref: row.prompt_ref,
            params: row.params,
            allowed_actions: row.allowed_actions,
            max_iterations: row.max_iterations,
            timeout_secs: row.timeout_secs,
            version: row.version,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

/// One capability → pack binding.
#[derive(Clone, Debug)]
pub struct KnowledgeRecord {
    /// The row id.
    pub id: Uuid,
    /// The capability it binds.
    pub capability_id: Uuid,
    /// The strata pack key.
    pub pack_key: String,
    /// The pinned pack version.
    pub pack_version: i32,
    /// The minimum score a hit must reach (when set).
    pub min_score: Option<Decimal>,
    /// Whether the pack is required (an unreachable required pack fails the run).
    pub required: bool,
}

#[derive(FromRow)]
struct KnowledgeRow {
    id: Uuid,
    capability_id: Uuid,
    pack_key: String,
    pack_version: i32,
    min_score: Option<Decimal>,
    required: bool,
}

impl From<KnowledgeRow> for KnowledgeRecord {
    fn from(row: KnowledgeRow) -> Self {
        Self {
            id: row.id,
            capability_id: row.capability_id,
            pack_key: row.pack_key,
            pack_version: row.pack_version,
            min_score: row.min_score,
            required: row.required,
        }
    }
}

/// One capability → capability edge.
#[derive(Clone, Debug, FromRow)]
pub struct RelationRecord {
    /// The capability that has the edge.
    pub from_capability_id: Uuid,
    /// The capability it points at.
    pub to_capability_id: Uuid,
    /// `requires | enables | concern`.
    pub kind: String,
}

/// One row of `seed/capability.json`, before it has an id.
#[derive(Clone, Debug)]
pub struct CapabilityImport {
    /// The unique code.
    pub code: String,
    /// The display label.
    pub label: String,
    /// The description.
    pub description: String,
    /// `draft | active | retired`.
    pub status: String,
    /// Free-form metadata.
    pub meta: Value,
}

/// One relation of `seed/capability.json`, by code.
#[derive(Clone, Debug)]
pub struct RelationImport {
    /// The requiring/enabling capability's code.
    pub from_code: String,
    /// The target capability's code.
    pub to_code: String,
    /// `requires | enables | concern`.
    pub kind: String,
}

/// What an idempotent seed import did with one row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImportOutcome {
    /// The row did not exist.
    Created,
    /// The row existed with at least one changed field.
    Updated,
    /// The row existed and was already identical.
    Skipped,
}

/// Read one capability by id.
pub async fn get_capability_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<CapabilityRecord>, CapabilityStoreError> {
    let sql =
        format!("SELECT {CAPABILITY_COLUMNS} FROM capability WHERE tenant_id = $1 AND id = $2");
    let row: Option<CapabilityRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row.map(Into::into))
}

/// Read one capability by its tenant-unique code.
pub async fn get_capability_by_code_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    code: &str,
) -> Result<Option<CapabilityRecord>, CapabilityStoreError> {
    let sql =
        format!("SELECT {CAPABILITY_COLUMNS} FROM capability WHERE tenant_id = $1 AND code = $2");
    let row: Option<CapabilityRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(code)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row.map(Into::into))
}

/// List capabilities, keyset-ordered by code. The caller asks for `limit + 1` rows to know whether
/// a next page exists; the store never clamps, because a hidden clamp is a silent truncation.
pub async fn list_capabilities_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    status: Option<&str>,
    after_code: Option<&str>,
    limit: i64,
) -> Result<Vec<CapabilityRecord>, CapabilityStoreError> {
    let sql = format!(
        "SELECT {CAPABILITY_COLUMNS} FROM capability
          WHERE tenant_id = $1
            AND ($2::text IS NULL OR status = $2)
            AND ($3::text IS NULL OR code > $3)
          ORDER BY code
          LIMIT $4"
    );
    let rows: Vec<CapabilityRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(status)
        .bind(after_code)
        .bind(limit)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

/// A capability to create. The code is unique per tenant, so a second create is a typed conflict
/// rather than an upsert: a caller that meant to update must say so with an If-Match.
#[derive(Clone, Debug, Default)]
pub struct NewCapability {
    /// The portfolio; the tenant's `default` portfolio when absent.
    pub portfolio_id: Option<Uuid>,
    /// The parent capability, when the capability is decomposed.
    pub parent_id: Option<Uuid>,
    /// The capability domain, when the caller assigns one (0175 seeds the vocabulary).
    pub domain_id: Option<Uuid>,
    /// The tenant-unique code.
    pub code: String,
    /// The display label.
    pub label: String,
    /// The description.
    pub description: String,
    /// `draft | active | retired`.
    pub status: String,
    /// Free-form metadata.
    pub meta: Value,
    /// The action patterns this capability covers (empty means it covers nothing by pattern).
    pub action_patterns: Vec<String>,
}

/// Refuse a parent in another portfolio, or an edge that would close a cycle.
async fn ensure_capability_parent_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    portfolio_id: Uuid,
    child: Option<Uuid>,
    parent: Uuid,
) -> Result<(), CapabilityStoreError> {
    let parent_portfolio: Option<Uuid> =
        sqlx::query_scalar("SELECT portfolio_id FROM capability WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(parent)
            .fetch_optional(&mut *conn)
            .await?;
    let Some(parent_portfolio) = parent_portfolio else {
        return Err(CapabilityStoreError::Parent(ParentError::NotFound {
            parent: Parent::Capability,
        }));
    };
    if parent_portfolio != portfolio_id {
        return Err(CapabilityStoreError::ParentOutsidePortfolio {
            parent,
            portfolio: portfolio_id,
        });
    }
    if let Some(child) = child {
        // Walking up from the new parent, meeting the child means the edge closes a cycle.
        let closes: bool = sqlx::query_scalar(
            "WITH RECURSIVE ancestors (id, parent_id) AS (
                 SELECT id, parent_id FROM capability WHERE tenant_id = $1 AND id = $2
                 UNION ALL
                 SELECT c.id, c.parent_id
                   FROM capability c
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
            return Err(CapabilityStoreError::ParentCycle { parent, child });
        }
    }
    Ok(())
}

/// Create one capability, as a draft: [`publish_capability_tx`] makes it `active`, and only a
/// published capability is retired.
pub async fn create_capability_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    capability: &NewCapability,
) -> Result<CapabilityRecord, CapabilityStoreError> {
    let status = CapabilityStatus::parse(&capability.status)
        .ok_or_else(|| CapabilityStoreError::UnknownStatus(capability.status.clone()))?;
    match status {
        CapabilityStatus::Draft => {
            insert_capability_tx(conn, tenant, capability, CapabilityStatus::Draft).await
        }
        CapabilityStatus::Active => Err(CapabilityStoreError::PublicationRequired),
        CapabilityStatus::Retired => Err(CapabilityStoreError::NotPublished),
    }
}

/// Install one capability that ships with the product, `active` from the start. Crate-private:
/// tenant provisioning is its one caller, and no action or tenant input reaches it.
pub(crate) async fn install_capability_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    capability: &NewCapability,
) -> Result<CapabilityRecord, CapabilityStoreError> {
    insert_capability_tx(conn, tenant, capability, CapabilityStatus::Active).await
}

/// The one insert both routes share; the caller has decided `status`.
async fn insert_capability_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    capability: &NewCapability,
    status: CapabilityStatus,
) -> Result<CapabilityRecord, CapabilityStoreError> {
    if capability.code.trim().is_empty() {
        return Err(CapabilityStoreError::Blank("code"));
    }
    if capability.label.trim().is_empty() {
        return Err(CapabilityStoreError::Blank("label"));
    }
    let portfolio_id = match capability.portfolio_id {
        Some(id) => {
            crate::portfolio::ensure_portfolio_tx(&mut *conn, tenant, id)
                .await
                .map_err(CapabilityStoreError::Portfolio)?;
            id
        }
        None => crate::portfolio::ensure_default_portfolio_tx(&mut *conn, tenant)
            .await
            .map_err(CapabilityStoreError::Portfolio)?,
    };
    if let Some(parent) = capability.parent_id {
        ensure_capability_parent_tx(&mut *conn, tenant, portfolio_id, None, parent).await?;
    }
    // 0175 made `domain_id` NOT NULL: a caller that names none gets the tenant's
    // `organisation_governance` default domain (or its first domain), and a named domain is
    // resolved inside the tenant (the FK cannot see RLS).
    let domain_id = match capability.domain_id {
        Some(id) => {
            let present: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM capability_domain WHERE tenant_id = $1 AND id = $2)",
            )
            .bind(tenant.as_uuid())
            .bind(id)
            .fetch_one(&mut *conn)
            .await?;
            if !present {
                return Err(CapabilityStoreError::DomainNotFound(id));
            }
            id
        }
        None => {
            crate::capability_domain::ensure_capability_domains_tx(&mut *conn, tenant).await?;
            crate::capability_domain::default_domain_id_tx(&mut *conn, tenant)
                .await?
                .ok_or(CapabilityStoreError::NotFound)?
        }
    };
    let sql = format!(
        "INSERT INTO capability
             (tenant_id, portfolio_id, parent_id, domain_id, code, label, description, status, meta,
              action_patterns)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
         RETURNING {CAPABILITY_COLUMNS}"
    );
    let row: CapabilityRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(portfolio_id)
        .bind(capability.parent_id)
        .bind(domain_id)
        .bind(&capability.code)
        .bind(&capability.label)
        .bind(&capability.description)
        .bind(status.as_str())
        .bind(&capability.meta)
        .bind(&capability.action_patterns)
        .fetch_one(&mut *conn)
        .await
        .map_err(map_unique)?;
    Ok(row.into())
}

/// The editable fields of a capability. `None` leaves the column unchanged; `code` and
/// `portfolio_id` are identity, not editable fields.
#[derive(Clone, Debug, Default)]
pub struct CapabilityPatch {
    /// The new display label.
    pub label: Option<String>,
    /// The new description.
    pub description: Option<String>,
    /// The new parent.
    pub parent_id: Option<Uuid>,
    /// The new domain (0175's vocabulary).
    pub domain_id: Option<Uuid>,
    /// The new status.
    pub status: Option<String>,
    /// The new metadata.
    pub meta: Option<Value>,
    /// The new action patterns; `None` leaves the column unchanged.
    pub action_patterns: Option<Vec<String>>,
}

/// The first field `patch` would change that the publication approved: what the capability is
/// called, what it says and which actions it covers. A repeated value is no change, and neither is
/// a new KPI reading.
///
/// `parent_id` and `domain_id` are the only fields that stay editable outside a draft. They
/// file the capability in the catalogue; neither is read when an action is resolved. The patch is
/// taken apart field by field, so a new one does not compile until it is placed here.
fn approved_field_changed(
    current: &CapabilityRecord,
    patch: &CapabilityPatch,
) -> Option<&'static str> {
    let CapabilityPatch {
        label,
        description,
        parent_id: _,
        domain_id: _,
        status: _,
        meta,
        action_patterns,
    } = patch;
    if label.as_ref().is_some_and(|new| *new != current.label) {
        Some("label")
    } else if description
        .as_ref()
        .is_some_and(|new| *new != current.description)
    {
        Some("description")
    } else if meta
        .as_ref()
        .is_some_and(|new| without_readings(new) != without_readings(&current.meta))
    {
        Some("meta")
    } else if action_patterns
        .as_ref()
        .is_some_and(|new| *new != current.action_patterns)
    {
        Some("action_patterns")
    } else {
        None
    }
}

/// Refuse new action patterns while a run that names the capability is unfinished: a run keeps the
/// coverage it started with. A run names a capability in its own column, or through its agent, its
/// job binding, its process, or a step of that process.
///
/// The row lock is the other half of [`crate::run::ensure_capabilities_active_tx`]: a run that is
/// starting commits first and is counted, or waits and sees the edited row.
async fn ensure_patterns_free_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<(), CapabilityStoreError> {
    sqlx::query("SELECT 1 FROM capability WHERE tenant_id = $1 AND id = $2 FOR UPDATE")
        .bind(tenant.as_uuid())
        .bind(id)
        .execute(&mut *conn)
        .await?;
    let unfinished: i64 = sqlx::query_scalar(
        "WITH agent AS (
             SELECT id FROM capability_agent WHERE tenant_id = $1 AND capability_id = $2
         )
         SELECT count(*)
           FROM run r
          WHERE r.tenant_id = $1
            AND r.status IN ('queued', 'running', 'waiting_approval')
            AND (r.capability_id = $2
                 OR r.capability_agent_id IN (SELECT id FROM agent)
                 OR EXISTS (SELECT 1 FROM job_binding b
                             WHERE b.tenant_id = $1 AND b.id = r.job_binding_id
                               AND (b.capability_id = $2
                                    OR b.capability_agent_id IN (SELECT id FROM agent)))
                 OR EXISTS (SELECT 1 FROM process p
                             WHERE p.tenant_id = $1 AND p.id = r.process_id
                               AND p.capability_id = $2)
                 OR EXISTS (SELECT 1 FROM process_step s
                             WHERE s.tenant_id = $1 AND s.process_id = r.process_id
                               AND (s.capability_id = $2
                                    OR s.process_agent_id IN (SELECT id FROM agent))))",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .fetch_one(&mut *conn)
    .await?;
    if unfinished > 0 {
        return Err(CapabilityStoreError::UnfinishedRuns(unfinished));
    }
    Ok(())
}

/// Apply an edit guarded by `expected_version`, or write nothing. An edit may name the status a
/// row already has; it never makes a row `active` ([`publish_capability_tx`] does) and never
/// retires a draft.
///
/// A row that is active or retired after the edit keeps its approved fields: the edit names
/// `draft` to change one, and the row is published again with a new approval. The action patterns
/// of any row stay as they are while a run that names it is unfinished.
///
/// `updated_at` is the time of the statement, not of the transaction's start: the publication
/// compares it with the time its approval was requested.
pub async fn update_capability_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: i64,
    patch: &CapabilityPatch,
) -> Result<CapabilityRecord, CapabilityStoreError> {
    let current = get_capability_tx(&mut *conn, tenant, id)
        .await?
        .ok_or(CapabilityStoreError::NotFound)?;
    if current.version != expected_version {
        return Err(CapabilityStoreError::VersionMismatch {
            current: current.version,
        });
    }
    let status = match patch.status.as_deref() {
        Some(status) => Some(
            CapabilityStatus::parse(status)
                .ok_or_else(|| CapabilityStoreError::UnknownStatus(status.to_owned()))?,
        ),
        None => None,
    };
    if status == Some(CapabilityStatus::Active)
        && current.status != CapabilityStatus::Active.as_str()
    {
        return Err(CapabilityStoreError::PublicationRequired);
    }
    let is_draft = current.status == CapabilityStatus::Draft.as_str();
    if is_draft && status == Some(CapabilityStatus::Retired) {
        return Err(CapabilityStoreError::NotPublished);
    }
    let draft_after = status.map_or(is_draft, |status| status == CapabilityStatus::Draft);
    if !draft_after && let Some(field) = approved_field_changed(&current, patch) {
        return Err(CapabilityStoreError::ApprovedField(field));
    }
    if patch
        .action_patterns
        .as_ref()
        .is_some_and(|new| *new != current.action_patterns)
    {
        ensure_patterns_free_tx(&mut *conn, tenant, id).await?;
    }
    if let Some(label) = patch.label.as_deref()
        && label.trim().is_empty()
    {
        return Err(CapabilityStoreError::Blank("label"));
    }
    if let Some(parent) = patch.parent_id {
        ensure_capability_parent_tx(&mut *conn, tenant, current.portfolio_id, Some(id), parent)
            .await?;
    }
    if let Some(domain) = patch.domain_id {
        let present: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM capability_domain WHERE tenant_id = $1 AND id = $2)",
        )
        .bind(tenant.as_uuid())
        .bind(domain)
        .fetch_one(&mut *conn)
        .await?;
        if !present {
            return Err(CapabilityStoreError::DomainNotFound(domain));
        }
    }
    let sql = format!(
        "UPDATE capability
            SET label = COALESCE($3, label),
                description = COALESCE($4, description),
                parent_id = COALESCE($5::uuid, parent_id),
                domain_id = COALESCE($6::uuid, domain_id),
                status = COALESCE($7, status),
                meta = COALESCE($8, meta),
                action_patterns = COALESCE($9::text[], action_patterns),
                version = version + 1,
                updated_at = clock_timestamp()
          WHERE tenant_id = $1 AND id = $2 AND version = $10
         RETURNING {CAPABILITY_COLUMNS}"
    );
    let row: Option<CapabilityRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(patch.label.as_deref())
        .bind(patch.description.as_deref())
        .bind(patch.parent_id)
        .bind(patch.domain_id)
        .bind(status.map(|status| status.as_str()))
        .bind(patch.meta.as_ref())
        .bind(patch.action_patterns.as_deref())
        .bind(expected_version)
        .fetch_optional(&mut *conn)
        .await?;
    match row {
        Some(row) => Ok(row.into()),
        None => {
            let latest = get_capability_tx(&mut *conn, tenant, id)
                .await?
                .ok_or(CapabilityStoreError::NotFound)?;
            Err(CapabilityStoreError::VersionMismatch {
                current: latest.version,
            })
        }
    }
}

/// Retire one published capability under the caller's `If-Match` version: `active → retired`. A
/// draft is refused, also one that was published before. A retired capability keeps its row (and
/// its run history) but cannot be named by a new run; retiring it again returns it unchanged.
pub async fn retire_capability_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: i64,
) -> Result<CapabilityRecord, CapabilityStoreError> {
    let current = get_capability_tx(&mut *conn, tenant, id)
        .await?
        .ok_or(CapabilityStoreError::NotFound)?;
    if current.status == "retired" {
        return Ok(current);
    }
    if current.version != expected_version {
        return Err(CapabilityStoreError::VersionMismatch {
            current: current.version,
        });
    }
    if current.status != "active" {
        return Err(CapabilityStoreError::NotPublished);
    }
    let sql = format!(
        "UPDATE capability
            SET status = 'retired', version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $3 AND status = 'active'
          RETURNING {CAPABILITY_COLUMNS}"
    );
    let row: Option<CapabilityRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(expected_version)
        .fetch_optional(&mut *conn)
        .await?;
    match row {
        Some(row) => Ok(row.into()),
        None => {
            let latest = get_capability_tx(&mut *conn, tenant, id)
                .await?
                .ok_or(CapabilityStoreError::NotFound)?;
            if latest.status == "retired" {
                Ok(latest)
            } else {
                Err(CapabilityStoreError::VersionMismatch {
                    current: latest.version,
                })
            }
        }
    }
}

/// Publish one capability draft: `draft → active` under the caller's `If-Match` version (#2331,
/// §10.4's `capabilities.publish`).
///
/// Publication is the §5.6 release: only a draft publishes, a stale version writes nothing, and
/// an active row is returned unchanged so a repeated publish is the same state rather than a
/// second write. The action layer owns the human gate and the derived-source review; this
/// function owns the one status transition.
pub async fn publish_capability_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: i64,
) -> Result<CapabilityRecord, CapabilityStoreError> {
    let current = get_capability_tx(&mut *conn, tenant, id)
        .await?
        .ok_or(CapabilityStoreError::NotFound)?;
    if current.status == "active" {
        return Ok(current);
    }
    if current.status != "draft" {
        return Err(CapabilityStoreError::NotDraft(current.status));
    }
    let sql = format!(
        "UPDATE capability
            SET status = 'active', version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $3 AND status = 'draft'
          RETURNING {CAPABILITY_COLUMNS}"
    );
    let row: Option<CapabilityRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(expected_version)
        .fetch_optional(&mut *conn)
        .await?;
    match row {
        Some(row) => Ok(row.into()),
        None => {
            let latest = get_capability_tx(&mut *conn, tenant, id)
                .await?
                .ok_or(CapabilityStoreError::NotFound)?;
            if latest.status == "active" {
                Ok(latest)
            } else if latest.status != "draft" {
                Err(CapabilityStoreError::NotDraft(latest.status))
            } else {
                Err(CapabilityStoreError::VersionMismatch {
                    current: latest.version,
                })
            }
        }
    }
}

/// Import one capability from the seed document, once per `(tenant_id, code)`.
///
/// The first import installs the row as the document has it. After that the row is the tenant's:
/// a later import keeps its label, description and metadata, and never makes a draft or retired
/// row `active` again. It only follows a document that takes a capability out of use, and that
/// bumps `version`.
pub async fn import_capability_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    row: &CapabilityImport,
) -> Result<ImportOutcome, CapabilityStoreError> {
    let status = CapabilityStatus::parse(&row.status)
        .ok_or_else(|| CapabilityStoreError::UnknownStatus(row.status.clone()))?;
    if row.code.trim().is_empty() {
        return Err(CapabilityStoreError::Blank("code"));
    }
    if row.label.trim().is_empty() {
        return Err(CapabilityStoreError::Blank("label"));
    }
    let portfolio_id = crate::portfolio::ensure_default_portfolio_tx(&mut *conn, tenant)
        .await
        .map_err(CapabilityStoreError::Portfolio)?;
    // 0175 made `domain_id` NOT NULL; a seeded capability lands in the tenant's default
    // `organisation_governance` domain (or its first domain) like every other unclassified row.
    crate::capability_domain::ensure_capability_domains_tx(&mut *conn, tenant).await?;
    let domain_id = crate::capability_domain::default_domain_id_tx(&mut *conn, tenant)
        .await?
        .ok_or(CapabilityStoreError::NotFound)?;
    let inserted: Option<Uuid> = sqlx::query_scalar(
        "INSERT INTO capability
             (tenant_id, portfolio_id, domain_id, code, label, description, status, meta)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
         ON CONFLICT (tenant_id, code) DO NOTHING
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(portfolio_id)
    .bind(domain_id)
    .bind(&row.code)
    .bind(&row.label)
    .bind(&row.description)
    .bind(status.as_str())
    .bind(&row.meta)
    .fetch_optional(&mut *conn)
    .await?;
    if inserted.is_some() {
        return Ok(ImportOutcome::Created);
    }

    let current = get_capability_by_code_tx(conn, tenant, &row.code)
        .await?
        .ok_or_else(|| CapabilityStoreError::UnknownCapability(row.code.clone()))?;
    if status == CapabilityStatus::Active || current.status == status.as_str() {
        return Ok(ImportOutcome::Skipped);
    }
    sqlx::query(
        "UPDATE capability
            SET status = $3, version = version + 1, updated_at = clock_timestamp()
          WHERE tenant_id = $1 AND code = $2",
    )
    .bind(tenant.as_uuid())
    .bind(&row.code)
    .bind(status.as_str())
    .execute(&mut *conn)
    .await?;
    Ok(ImportOutcome::Updated)
}

/// Import every capability of the seed document, summing the outcomes.
pub async fn import_capabilities_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    rows: &[CapabilityImport],
) -> Result<ImportCounts, CapabilityStoreError> {
    let mut counts = ImportCounts {
        created: 0,
        updated: 0,
        skipped: 0,
    };
    for row in rows {
        match import_capability_tx(conn, tenant, row).await? {
            ImportOutcome::Created => counts.created += 1,
            ImportOutcome::Updated => counts.updated += 1,
            ImportOutcome::Skipped => counts.skipped += 1,
        }
    }
    Ok(counts)
}

/// Import the seed document's relation edges, resolving both codes inside the tenant. An edge whose
/// endpoint is not in the document is refused: a silent skip would hide a typo'd code.
pub async fn import_relations_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    rows: &[RelationImport],
) -> Result<ImportCounts, CapabilityStoreError> {
    let mut counts = ImportCounts {
        created: 0,
        updated: 0,
        skipped: 0,
    };
    for row in rows {
        let from = get_capability_by_code_tx(conn, tenant, &row.from_code)
            .await?
            .ok_or_else(|| CapabilityStoreError::UnknownCapability(row.from_code.clone()))?;
        let to = get_capability_by_code_tx(conn, tenant, &row.to_code)
            .await?
            .ok_or_else(|| CapabilityStoreError::UnknownCapability(row.to_code.clone()))?;
        let kind = RelationKind::parse(&row.kind).ok_or_else(|| {
            CapabilityStoreError::UnknownRelation(
                row.from_code.clone(),
                row.to_code.clone(),
                row.kind.clone(),
            )
        })?;
        let inserted: Option<Uuid> = sqlx::query_scalar(
            "INSERT INTO capability_relation
                 (tenant_id, from_capability_id, to_capability_id, kind)
             VALUES ($1, $2, $3, $4)
             ON CONFLICT (from_capability_id, to_capability_id, kind) DO NOTHING
             RETURNING from_capability_id",
        )
        .bind(tenant.as_uuid())
        .bind(from.id)
        .bind(to.id)
        .bind(kind.as_str())
        .fetch_optional(&mut *conn)
        .await?;
        if inserted.is_some() {
            counts.created += 1;
        } else {
            counts.skipped += 1;
        }
    }
    Ok(counts)
}

/// The executor spec to create. The action layer validates it with
/// [`conveyor_domain::capability::validate_agent_config`] first.
#[derive(Clone, Debug)]
pub struct NewAgent {
    /// The capability it executes.
    pub capability_id: Uuid,
    /// The tenant-unique key.
    pub key: String,
    /// `draft | active | retired`.
    pub status: String,
    /// The model registry reference.
    pub model_ref: String,
    /// The built-in prompt reference.
    pub prompt_ref: Option<String>,
    /// Free-form parameters.
    pub params: Value,
    /// The actions the executor may invoke.
    pub allowed_actions: Vec<String>,
    /// The iteration ceiling.
    pub max_iterations: i32,
    /// The wall-clock ceiling.
    pub timeout_secs: i32,
}

/// The mutable fields of an existing executor spec. `capability_id` is not among them: moving an
/// agent between capabilities would change what every recorded run resolved.
#[derive(Clone, Debug)]
pub struct AgentPatch {
    /// `draft | active | retired`.
    pub status: String,
    /// The model registry reference.
    pub model_ref: String,
    /// The built-in prompt reference.
    pub prompt_ref: Option<String>,
    /// Free-form parameters.
    pub params: Value,
    /// The actions the executor may invoke.
    pub allowed_actions: Vec<String>,
    /// The iteration ceiling.
    pub max_iterations: i32,
    /// The wall-clock ceiling.
    pub timeout_secs: i32,
}

/// Create one executor spec. The capability is resolved inside the tenant first, so a foreign id is
/// a `ParentError`, never an FK violation.
pub async fn create_agent_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    agent: &NewAgent,
) -> Result<AgentRecord, CapabilityStoreError> {
    ensure_parent_tx(conn, tenant, Parent::Capability, agent.capability_id).await?;
    CapabilityStatus::parse(&agent.status)
        .ok_or_else(|| CapabilityStoreError::UnknownStatus(agent.status.clone()))?;
    if agent.key.trim().is_empty() {
        return Err(CapabilityStoreError::Blank("key"));
    }
    if agent.model_ref.trim().is_empty() {
        return Err(CapabilityStoreError::Blank("model_ref"));
    }
    // 0035 makes `process_key` mandatory for a `process_agent`, and every executor created through
    // this path is one: its key IS the process key (`process_key = key`, the same convention the
    // migration's backfill used). A tool agent is created by the catalogue seed, not here.
    let sql = format!(
        "INSERT INTO capability_agent
             (tenant_id, capability_id, key, status, model_ref, prompt_ref, params,
              allowed_actions, max_iterations, timeout_secs, role, process_key)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, 'process_agent', $3)
         RETURNING {AGENT_COLUMNS}"
    );
    let row: AgentRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(agent.capability_id)
        .bind(&agent.key)
        .bind(&agent.status)
        .bind(&agent.model_ref)
        .bind(&agent.prompt_ref)
        .bind(&agent.params)
        .bind(&agent.allowed_actions)
        .bind(agent.max_iterations)
        .bind(agent.timeout_secs)
        .fetch_one(&mut *conn)
        .await
        .map_err(map_unique)?;
    // CONTRACT §17: the agent is a first-class principal, not a borrowed human. Mint it in the
    // same transaction as the row, so no agent exists without the principal its runs act as.
    crate::identity::ensure_agent_principal_tx(conn, tenant, &agent.key).await?;
    Ok(row.into())
}

/// Read one executor spec.
pub async fn get_agent_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<AgentRecord>, CapabilityStoreError> {
    let sql =
        format!("SELECT {AGENT_COLUMNS} FROM capability_agent WHERE tenant_id = $1 AND id = $2");
    let row: Option<AgentRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row.map(Into::into))
}

/// List the executor specs, optionally for one capability.
pub async fn list_agents_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    capability_id: Option<Uuid>,
    limit: i64,
) -> Result<Vec<AgentRecord>, CapabilityStoreError> {
    list_agents_after_tx(conn, tenant, capability_id, None, limit).await
}

/// List executor specs in key order, after a keyset cursor. The caller asks for `limit + 1` rows to
/// know whether a next page exists; the store never clamps, because a hidden clamp is a silent
/// truncation.
pub async fn list_agents_after_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    capability_id: Option<Uuid>,
    after_key: Option<&str>,
    limit: i64,
) -> Result<Vec<AgentRecord>, CapabilityStoreError> {
    let sql = format!(
        "SELECT {AGENT_COLUMNS} FROM capability_agent
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR capability_id = $2)
            AND ($3::text IS NULL OR key > $3)
          ORDER BY key
          LIMIT $4"
    );
    let rows: Vec<AgentRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(capability_id)
        .bind(after_key)
        .bind(limit)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

/// One agent and its measured use in a window (`capability_agents.usage`, #1606 P8).
///
/// Counts are ledger facts, never counters a process keeps: the run outcomes come from `run`
/// rows that name the agent, the grant counts from the two binding tables. An agent with no run
/// and no grant is a row of zeros, not an absent row — absence is exactly the state the report
/// exists to make visible.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct AgentUsageRow {
    /// The agent row id.
    pub agent_id: Uuid,
    /// Tenant-wide unique key.
    pub key: String,
    /// `draft | active | retired`.
    pub status: String,
    /// Runs that reached `succeeded` in the window.
    pub succeeded: i64,
    /// Runs that reached `failed` in the window.
    pub failed: i64,
    /// Runs that reached `cancelled` in the window.
    pub cancelled: i64,
    /// Runs still live (`queued | running | waiting_approval`) in the window.
    pub running: i64,
    /// The newest run in the window, when there is one.
    pub last_run_at: Option<DateTime<Utc>>,
    /// The newest run's status in the window, when there is one.
    pub last_run_status: Option<String>,
    /// Enabled `tool_binding` grants naming this agent.
    pub bound_tools: i64,
    /// `job_binding` rows naming this agent as their executor.
    pub bound_job_bindings: i64,
    /// The agent's `app_user` subject, when the principal exists (P6's mint or the 0138 backfill).
    pub principal_subject: Option<String>,
}

/// Every agent in the tenant with its run outcomes since `since` and its durable grants.
///
/// `app_user` carries no `tenant_id` (`0001_platform.sql:41-44`): the subject itself is the
/// tenant-scoped identity (`agent:<tenant>:<key>`, `identity::agent_subject`), so the join is on
/// the subject and on `kind = 'agent'` — a human or service row squatting the reserved prefix is
/// not the agent's principal. Runs are windowed; the grant counts are not — a grant is a standing
/// fact, and a zero-use binding is the thing a retirement review needs to see.
pub async fn agent_usage_since(
    conn: &mut PgConnection,
    tenant: TenantId,
    since: DateTime<Utc>,
) -> Result<Vec<AgentUsageRow>, CapabilityStoreError> {
    let rows: Vec<AgentUsageRow> = sqlx::query_as(
        "SELECT a.id AS agent_id, a.key, a.status,
                count(r.id) FILTER (WHERE r.status = 'succeeded')::bigint AS succeeded,
                count(r.id) FILTER (WHERE r.status = 'failed')::bigint AS failed,
                count(r.id) FILTER (WHERE r.status = 'cancelled')::bigint AS cancelled,
                count(r.id) FILTER (
                    WHERE r.status IN ('queued', 'running', 'waiting_approval')
                )::bigint AS running,
                max(r.created_at) AS last_run_at,
                (array_agg(r.status ORDER BY r.created_at DESC, r.id DESC)
                   FILTER (WHERE r.id IS NOT NULL))[1] AS last_run_status,
                (SELECT count(*) FROM tool_binding b
                  WHERE b.tenant_id = a.tenant_id
                    AND b.capability_agent_id = a.id
                    AND b.enabled)::bigint AS bound_tools,
                (SELECT count(*) FROM job_binding j
                  WHERE j.tenant_id = a.tenant_id
                    AND j.capability_agent_id = a.id)::bigint AS bound_job_bindings,
                u.oidc_subject AS principal_subject
           FROM capability_agent a
           LEFT JOIN run r
                  ON r.tenant_id = a.tenant_id
                 AND r.capability_agent_id = a.id
                 AND r.created_at >= $2
           LEFT JOIN app_user u
                  ON u.oidc_subject = 'agent:' || a.tenant_id::text || ':' || a.key
                 AND u.kind = 'agent'
          WHERE a.tenant_id = $1
          GROUP BY a.id, a.key, a.status, u.oidc_subject
          ORDER BY a.key",
    )
    .bind(tenant.as_uuid())
    .bind(since)
    .fetch_all(conn)
    .await?;
    Ok(rows)
}

/// Update an executor spec with an `If-Match` version. A stale version is a typed conflict; a
/// missing row is [`CapabilityStoreError::NotFound`].
pub async fn update_agent_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: i64,
    patch: &AgentPatch,
) -> Result<AgentRecord, CapabilityStoreError> {
    CapabilityStatus::parse(&patch.status)
        .ok_or_else(|| CapabilityStoreError::UnknownStatus(patch.status.clone()))?;
    if patch.model_ref.trim().is_empty() {
        return Err(CapabilityStoreError::Blank("model_ref"));
    }
    let sql = format!(
        "UPDATE capability_agent
            SET status = $3, model_ref = $4, prompt_ref = $5, params = $6,
                allowed_actions = $7, max_iterations = $8, timeout_secs = $9,
                version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $10
          RETURNING {AGENT_COLUMNS}"
    );
    let row: Option<AgentRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(&patch.status)
        .bind(&patch.model_ref)
        .bind(&patch.prompt_ref)
        .bind(&patch.params)
        .bind(&patch.allowed_actions)
        .bind(patch.max_iterations)
        .bind(patch.timeout_secs)
        .bind(expected_version)
        .fetch_optional(&mut *conn)
        .await
        .map_err(map_unique)?;
    if let Some(row) = row {
        return Ok(row.into());
    }
    let current: Option<i64> =
        sqlx::query_scalar("SELECT version FROM capability_agent WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(id)
            .fetch_optional(&mut *conn)
            .await?;
    match current {
        None => Err(CapabilityStoreError::NotFound),
        Some(current) => Err(CapabilityStoreError::VersionMismatch { current }),
    }
}

/// Bind a knowledge pack to a capability. The binding is an upsert on the pinned version; the
/// capability is resolved inside the tenant first.
#[allow(clippy::too_many_arguments)]
pub async fn bind_knowledge_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    capability_id: Uuid,
    pack_key: &str,
    pack_version: i32,
    min_score: Option<Decimal>,
    required: bool,
) -> Result<KnowledgeRecord, CapabilityStoreError> {
    ensure_parent_tx(conn, tenant, Parent::Capability, capability_id).await?;
    if pack_key.trim().is_empty() {
        return Err(CapabilityStoreError::Blank("pack_key"));
    }
    if pack_version <= 0 {
        return Err(CapabilityStoreError::BadPackVersion(pack_version));
    }
    let row: KnowledgeRow = sqlx::query_as(
        "INSERT INTO capability_knowledge
             (tenant_id, capability_id, pack_key, pack_version, min_score, required)
         VALUES ($1, $2, $3, $4, $5, $6)
         ON CONFLICT (tenant_id, capability_id, pack_key, pack_version)
         DO UPDATE SET min_score = EXCLUDED.min_score, required = EXCLUDED.required,
                       updated_at = now()
         RETURNING id, capability_id, pack_key, pack_version, min_score, required",
    )
    .bind(tenant.as_uuid())
    .bind(capability_id)
    .bind(pack_key)
    .bind(pack_version)
    .bind(min_score)
    .bind(required)
    .fetch_one(&mut *conn)
    .await?;
    Ok(row.into())
}

/// The packs a capability is bound to, in pack-key order. This is the query a run resolves through;
/// `knowledge.query` (S15 step 7) must not invent a second one.
pub async fn packs_for_capability_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    capability_id: Uuid,
) -> Result<Vec<KnowledgeRecord>, CapabilityStoreError> {
    let rows: Vec<KnowledgeRow> = sqlx::query_as(
        "SELECT id, capability_id, pack_key, pack_version, min_score, required
           FROM capability_knowledge
          WHERE tenant_id = $1 AND capability_id = $2
          ORDER BY pack_key, pack_version",
    )
    .bind(tenant.as_uuid())
    .bind(capability_id)
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

/// Insert or keep one relation edge. Both endpoints are resolved inside the tenant.
pub async fn upsert_relation_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    from: Uuid,
    to: Uuid,
    kind: RelationKind,
) -> Result<RelationRecord, CapabilityStoreError> {
    ensure_parent_tx(conn, tenant, Parent::Capability, from).await?;
    ensure_parent_tx(conn, tenant, Parent::Capability, to).await?;
    let row: RelationRecord = sqlx::query_as(
        "INSERT INTO capability_relation
             (tenant_id, from_capability_id, to_capability_id, kind)
         VALUES ($1, $2, $3, $4)
         ON CONFLICT (from_capability_id, to_capability_id, kind)
         DO UPDATE SET kind = EXCLUDED.kind
         RETURNING from_capability_id, to_capability_id, kind",
    )
    .bind(tenant.as_uuid())
    .bind(from)
    .bind(to)
    .bind(kind.as_str())
    .fetch_one(&mut *conn)
    .await?;
    Ok(row)
}

/// The edges leaving one capability.
pub async fn relations_from_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    from: Uuid,
) -> Result<Vec<RelationRecord>, CapabilityStoreError> {
    let rows: Vec<RelationRecord> = sqlx::query_as(
        "SELECT from_capability_id, to_capability_id, kind
           FROM capability_relation
          WHERE tenant_id = $1 AND from_capability_id = $2
          ORDER BY kind, to_capability_id",
    )
    .bind(tenant.as_uuid())
    .bind(from)
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows)
}

/// The capability a card type resolves to (the default path when a process names none). `None`
/// when the card type is unbound — the readiness step treats that as a block, not an error.
pub async fn capability_for_card_type_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_type_id: Uuid,
) -> Result<Option<CapabilityRecord>, CapabilityStoreError> {
    let row: Option<CapabilityRow> = sqlx::query_as(
        "SELECT c.id, c.portfolio_id, c.parent_id, c.domain_id, c.code, c.label, c.description,
                c.status, c.meta, c.version, c.created_at, c.updated_at, c.action_patterns
           FROM card_type ct
           JOIN capability c
             ON c.id = ct.capability_id AND c.tenant_id = ct.tenant_id
          WHERE ct.tenant_id = $1 AND ct.id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(card_type_id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(row.map(Into::into))
}

/// The length of a pattern's literal prefix, used to rank one matching pattern over another.
/// `repo.read` and `repo.*` have prefixes of 9 and 4; `*` matches with a prefix of 0.
fn pattern_literal_len(pattern: &str) -> usize {
    if pattern == "*" {
        0
    } else if let Some(prefix) = pattern.strip_suffix(".*") {
        prefix.len()
    } else {
        pattern.len()
    }
}

/// Whether `pattern` covers `action` (#2377 P3a).
///
/// Three forms are supported: an exact action (no `*`), `prefix.*` (which covers `prefix.` followed
/// by a non-empty remainder), and `*` (which covers everything). A pattern carrying any other `*`
/// covers nothing.
pub fn pattern_matches(pattern: &str, action: &str) -> bool {
    if pattern == "*" {
        return true;
    }
    if let Some(prefix) = pattern.strip_suffix(".*") {
        return action.len() > prefix.len() + 1
            && action.starts_with(prefix)
            && action.as_bytes().get(prefix.len()) == Some(&b'.');
    }
    if pattern.contains('*') {
        return false;
    }
    pattern == action
}

/// The matching pattern that covers `action` with the longest literal prefix. An exact match beats
/// a wildcard at equal prefix length; ties keep the first pattern in the given order.
pub fn best_pattern<'a>(patterns: &'a [String], action: &str) -> Option<&'a str> {
    let mut best: Option<(&'a str, usize, bool)> = None;
    for pattern in patterns {
        if !pattern_matches(pattern, action) {
            continue;
        }
        let literal_len = pattern_literal_len(pattern);
        let exact = !pattern.contains('*');
        let replace = match best {
            None => true,
            Some((_, best_len, best_exact)) => {
                literal_len > best_len || (literal_len == best_len && exact && !best_exact)
            }
        };
        if replace {
            best = Some((pattern.as_str(), literal_len, exact));
        }
    }
    best.map(|(pattern, _, _)| pattern)
}

/// Resolve an action to the active capability that covers it: `(capability id, code, matched
/// pattern)`. Capabilities are scanned in code order, so an equal-length match keeps the lower
/// code.
pub async fn resolve_action_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    action: &str,
) -> Result<Option<(Uuid, String, String)>, CapabilityStoreError> {
    let rows: Vec<(Uuid, String, Vec<String>)> = sqlx::query_as(
        "SELECT id, code, action_patterns
           FROM capability
          WHERE tenant_id = $1 AND status = 'active'
          ORDER BY code",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await?;
    let mut best: Option<(Uuid, String, String, usize)> = None;
    for (id, code, patterns) in rows {
        let Some(pattern) = best_pattern(&patterns, action) else {
            continue;
        };
        let literal_len = pattern_literal_len(pattern);
        let replace = match &best {
            None => true,
            Some((_, _, _, best_len)) => literal_len > *best_len,
        };
        if replace {
            best = Some((id, code, pattern.to_owned(), literal_len));
        }
    }
    Ok(best.map(|(id, code, pattern, _)| (id, code, pattern)))
}

/// The action patterns one capability covers. A missing capability is [`CapabilityStoreError::NotFound`].
pub async fn capability_patterns_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    capability_id: Uuid,
) -> Result<Vec<String>, CapabilityStoreError> {
    let patterns: Option<Vec<String>> = sqlx::query_scalar(
        "SELECT action_patterns FROM capability WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(capability_id)
    .fetch_optional(&mut *conn)
    .await?;
    patterns.ok_or(CapabilityStoreError::NotFound)
}

/// Refuse a set of actions that the capability's patterns do not cover. Returns the offending
/// actions so the caller can name them; an empty result is the pass.
pub fn allowed_within_patterns(allowed: &[String], patterns: &[String]) -> Result<(), Vec<String>> {
    let offending: Vec<String> = allowed
        .iter()
        .filter(|action| best_pattern(patterns, action.as_str()).is_none())
        .cloned()
        .collect();
    if offending.is_empty() {
        Ok(())
    } else {
        Err(offending)
    }
}

/// Map a duplicate key to the typed conflict; anything else is a database error.
fn map_unique(error: sqlx::Error) -> CapabilityStoreError {
    if let sqlx::Error::Database(database) = &error
        && database.code().as_deref() == Some("23505")
    {
        let constraint = database.constraint().unwrap_or("");
        return if constraint == "capability_agent_tenant_key_key" {
            CapabilityStoreError::DuplicateKey
        } else if constraint == "capability_tenant_code_key" {
            CapabilityStoreError::DuplicateCode
        } else {
            CapabilityStoreError::Database(error)
        };
    }
    CapabilityStoreError::Database(error)
}
