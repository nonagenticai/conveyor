//! Programme and project rows.
//!
//! Both are `_tx` functions: the caller opens a transaction with
//! [`crate::begin_scoped`] and passes the connection, so a write and its outbox event commit
//! together (CONTRACT §7). Every statement binds `tenant_id` explicitly as well as relying on
//! RLS, and every parent id (`programme_id`, `owner_user_id`) is resolved in the caller's
//! scope first — a single-column FK does not enforce tenancy (CONTRACT §2).

use conveyor_domain::{Programme, Project, TenantId, Version};
use rust_decimal::Decimal;
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::parent::{Parent, ParentError, ensure_optional_parent_tx};
use crate::version_of;

/// A programme to create.
#[derive(Clone, Debug, Default)]
pub struct NewProgramme {
    /// Display name; unique per tenant.
    pub name: String,
    /// Free-text status, `active` when omitted.
    pub status: Option<String>,
    /// The accountable user.
    pub owner_user_id: Option<Uuid>,
    /// The first-class portfolio to place the programme in; the tenant's default when absent.
    pub portfolio_id: Option<Uuid>,
}

impl NewProgramme {
    /// A programme with the default status.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            status: None,
            owner_user_id: None,
            portfolio_id: None,
        }
    }
}

/// A project to create.
#[derive(Clone, Debug, Default)]
pub struct NewProject {
    /// The short key; unique per tenant.
    pub key: String,
    /// Display name.
    pub name: String,
    /// Free text, empty by default.
    pub description: String,
    /// `draft | active | paused | closed | archived`; `active` when omitted.
    pub status: Option<String>,
    /// The programme this project rolls up to.
    pub programme_id: Option<Uuid>,
    /// The portfolio to place the project in. A project under a programme always takes that
    /// programme's portfolio; a solo project takes this value or the tenant's default.
    pub portfolio_id: Option<Uuid>,
    /// The programme tranche (the ART) the project belongs to. A tranche always belongs to a
    /// programme, so naming one without a programme is refused.
    pub tranche_id: Option<Uuid>,
    /// The project-type code (`catalogue_entry(kind='project_type').code`).
    pub project_type_code: Option<String>,
    /// The current delivery phase.
    pub phase_code: Option<String>,
    /// The accountable user.
    pub owner_user_id: Option<Uuid>,
    /// The source repository.
    pub repo_url: Option<String>,
    /// Kind-specific fields.
    pub meta: Value,
}

impl NewProject {
    /// A project with the default status and empty payloads.
    pub fn new(key: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            name: name.into(),
            description: String::new(),
            status: None,
            programme_id: None,
            portfolio_id: None,
            tranche_id: None,
            project_type_code: None,
            phase_code: None,
            owner_user_id: None,
            repo_url: None,
            meta: Value::Object(serde_json::Map::new()),
        }
    }
}

/// What `projects.update` may change. An absent field is unchanged.
#[derive(Clone, Debug, Default)]
pub struct ProjectPatch {
    /// The display name.
    pub name: Option<String>,
    /// The description.
    pub description: Option<String>,
    /// The status, validated by the action before this call.
    pub status: Option<String>,
    /// The project type, resolved to an active catalogue row by the action before this call.
    pub project_type_code: Option<String>,
    /// The source repository.
    pub repo_url: Option<String>,
    /// The programme stage (`definition` / `capability` / `delivery`), when supplied.
    pub programme_stage: Option<String>,
    /// The programme to place the project under (#2191). A programme-owned placement: the
    /// action that sets it requires `portfolio:write`, and `portfolio_id` moves with it.
    pub programme_id: Option<Uuid>,
    /// The portfolio that follows the programme on a placement.
    pub portfolio_id: Option<Uuid>,
    /// Metadata merged into the row; keys absent from the patch are preserved.
    pub meta: Option<Value>,
}

/// Why a programme/project write failed.
#[derive(Debug, thiserror::Error)]
pub enum ProjectStoreError {
    /// A referenced parent does not exist in this tenant.
    #[error(transparent)]
    Parent(#[from] ParentError),
    /// Every suffix of the derived key is taken.
    #[error(
        "the derived project key {base:?} collides with every suffix tried \
         (at most {MAX_KEY_ATTEMPTS}); supply an explicit `key`"
    )]
    KeyExhausted {
        /// The base slug the caller's title produced.
        base: String,
    },
    /// No such project in this tenant.
    #[error("the project does not exist in this tenant")]
    NotFound,
    /// The row moved; the caller's `If-Match` is stale.
    #[error("the project is at version {current}, not the expected version")]
    VersionMismatch {
        /// The version the row holds now.
        current: Version,
    },
    /// An explicit portfolio disagrees with the programme the project is placed under.
    #[error("portfolio {explicit} is not the programme's portfolio {programme}")]
    PortfolioMismatch {
        /// The portfolio the caller named.
        explicit: Uuid,
        /// The programme's portfolio, which wins.
        programme: Uuid,
    },
    /// A project named a tranche without naming the programme that owns it.
    #[error("a tranche belongs to a programme; the project names none")]
    TrancheWithoutProgramme,
    /// The named tranche is not a tranche of the project's programme.
    #[error("tranche {tranche} is not a tranche of the project's programme")]
    TrancheNotInProgramme {
        /// The tranche the caller named.
        tranche: Uuid,
    },
    /// The portfolio family refused the placement.
    #[error(transparent)]
    Portfolio(#[from] crate::portfolio::PortfolioStoreError),
    /// Assigning this parent would form a cycle among projects.
    #[error("the parent assignment would form a cycle among projects")]
    ParentCycle,
    /// A child reorder names a set that is not exactly the parent's children.
    #[error("the child_ids list does not match the parent's children: {0}")]
    ChildSetMismatch(String),
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

#[derive(Debug, sqlx::FromRow)]
struct ProgrammeRow {
    id: Uuid,
    portfolio_id: Uuid,
    name: String,
    status: String,
    owner_user_id: Option<Uuid>,
    version: i64,
}

impl From<ProgrammeRow> for Programme {
    fn from(row: ProgrammeRow) -> Self {
        Self {
            id: row.id,
            portfolio_id: row.portfolio_id,
            name: row.name,
            status: row.status,
            owner_user_id: row.owner_user_id,
            version: version_of(row.version),
        }
    }
}

#[derive(Debug, sqlx::FromRow)]
struct ProjectRow {
    id: Uuid,
    key: String,
    name: String,
    description: String,
    status: String,
    programme_id: Option<Uuid>,
    portfolio_id: Uuid,
    project_type_code: Option<String>,
    phase_code: Option<String>,
    owner_user_id: Option<Uuid>,
    repo_url: Option<String>,
    meta: Value,
    version: i64,
    parent_project_id: Option<Uuid>,
}

impl From<ProjectRow> for Project {
    fn from(row: ProjectRow) -> Self {
        Self {
            id: row.id,
            key: row.key,
            name: row.name,
            description: row.description,
            status: row.status,
            programme_id: row.programme_id,
            portfolio_id: row.portfolio_id,
            project_type_code: row.project_type_code,
            phase_code: row.phase_code,
            owner_user_id: row.owner_user_id,
            repo_url: row.repo_url,
            meta: row.meta,
            parent_project_id: row.parent_project_id,
            version: version_of(row.version),
        }
    }
}

/// Insert a programme inside the caller's scoped transaction.
pub async fn insert_programme_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewProgramme,
) -> Result<Programme, ProjectStoreError> {
    ensure_optional_parent_tx(conn, tenant, Parent::AppUser, input.owner_user_id).await?;
    let portfolio_id = match input.portfolio_id {
        Some(id) => {
            crate::portfolio::ensure_portfolio_tx(conn, tenant, id).await?;
            id
        }
        None => crate::portfolio::ensure_default_portfolio_tx(conn, tenant).await?,
    };
    let row: ProgrammeRow = sqlx::query_as(
        "INSERT INTO programme (tenant_id, portfolio_id, name, status, owner_user_id)
         VALUES ($1, $2, $3, coalesce($4, 'active'), $5)
         RETURNING id, portfolio_id, name, status, owner_user_id, version",
    )
    .bind(tenant.as_uuid())
    .bind(portfolio_id)
    .bind(&input.name)
    .bind(&input.status)
    .bind(input.owner_user_id)
    .fetch_one(&mut *conn)
    .await?;
    Ok(row.into())
}

/// The portfolio a project belongs to.
///
/// A project under a programme follows that programme's portfolio; an explicit id that disagrees
/// is refused rather than silently overridden. A solo project takes the explicit portfolio, or
/// the tenant's default.
pub async fn resolve_project_portfolio_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    programme_id: Option<Uuid>,
    explicit: Option<Uuid>,
) -> Result<Uuid, ProjectStoreError> {
    if let Some(programme_id) = programme_id {
        let programme_portfolio: Option<Uuid> = sqlx::query_scalar(
            "SELECT portfolio_id FROM programme WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(programme_id)
        .fetch_optional(&mut *conn)
        .await?;
        let programme_portfolio =
            programme_portfolio.ok_or(ProjectStoreError::Parent(ParentError::NotFound {
                parent: Parent::Programme,
            }))?;
        if let Some(explicit) = explicit
            && explicit != programme_portfolio
        {
            return Err(ProjectStoreError::PortfolioMismatch {
                explicit,
                programme: programme_portfolio,
            });
        }
        return Ok(programme_portfolio);
    }
    if let Some(explicit) = explicit {
        crate::portfolio::ensure_portfolio_tx(conn, tenant, explicit).await?;
        return Ok(explicit);
    }
    Ok(crate::portfolio::ensure_default_portfolio_tx(conn, tenant).await?)
}

/// Refuse a tranche that is not one of the project's programme's tranches.
async fn ensure_project_tranche_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    programme_id: Option<Uuid>,
    tranche_id: Uuid,
) -> Result<(), ProjectStoreError> {
    let programme_id = programme_id.ok_or(ProjectStoreError::TrancheWithoutProgramme)?;
    let present: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM programme_tranche
                         WHERE tenant_id = $1 AND programme_id = $2 AND id = $3)",
    )
    .bind(tenant.as_uuid())
    .bind(programme_id)
    .bind(tranche_id)
    .fetch_one(&mut *conn)
    .await?;
    if present {
        Ok(())
    } else {
        Err(ProjectStoreError::TrancheNotInProgramme {
            tranche: tranche_id,
        })
    }
}

/// Insert a project inside the caller's scoped transaction.
pub async fn insert_project_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewProject,
) -> Result<Project, ProjectStoreError> {
    ensure_optional_parent_tx(conn, tenant, Parent::Programme, input.programme_id).await?;
    ensure_optional_parent_tx(conn, tenant, Parent::AppUser, input.owner_user_id).await?;
    if let Some(tranche_id) = input.tranche_id {
        ensure_project_tranche_tx(conn, tenant, input.programme_id, tranche_id).await?;
    }
    let portfolio_id =
        resolve_project_portfolio_tx(conn, tenant, input.programme_id, input.portfolio_id).await?;
    let row: ProjectRow = sqlx::query_as(
        "INSERT INTO project (tenant_id, key, name, description, status, programme_id,
                              portfolio_id, tranche_id, project_type_code, phase_code,
                              owner_user_id, repo_url, meta)
         VALUES ($1, $2, $3, $4, coalesce($5, 'active'), $6, $7, $8, $9, $10, $11, $12, $13)
         RETURNING id, key, name, description, status, programme_id, portfolio_id,
                   project_type_code, phase_code, owner_user_id, repo_url, meta, version, parent_project_id",
    )
    .bind(tenant.as_uuid())
    .bind(&input.key)
    .bind(&input.name)
    .bind(&input.description)
    .bind(&input.status)
    .bind(input.programme_id)
    .bind(portfolio_id)
    .bind(input.tranche_id)
    .bind(&input.project_type_code)
    .bind(&input.phase_code)
    .bind(input.owner_user_id)
    .bind(&input.repo_url)
    .bind(&input.meta)
    .fetch_one(&mut *conn)
    .await?;
    Ok(row.into())
}

/// Find or create a tenant-unique project by key, race-safe.
///
/// `ON CONFLICT DO NOTHING` makes two concurrent creators converge: one inserts, the other's
/// statement does nothing and both read the same row. It exists as its own helper because a failed
/// `INSERT` would abort the caller's transaction — a `match` around [`insert_project_tx`] cannot
/// recover by re-reading.
pub async fn ensure_project_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewProject,
) -> Result<Project, ProjectStoreError> {
    ensure_optional_parent_tx(conn, tenant, Parent::Programme, input.programme_id).await?;
    ensure_optional_parent_tx(conn, tenant, Parent::AppUser, input.owner_user_id).await?;
    if let Some(tranche_id) = input.tranche_id {
        ensure_project_tranche_tx(conn, tenant, input.programme_id, tranche_id).await?;
    }
    let portfolio_id =
        resolve_project_portfolio_tx(conn, tenant, input.programme_id, input.portfolio_id).await?;
    sqlx::query(
        "INSERT INTO project (tenant_id, key, name, description, status, programme_id,
                              portfolio_id, tranche_id, project_type_code, phase_code,
                              owner_user_id, repo_url, meta)
         VALUES ($1, $2, $3, $4, coalesce($5, 'active'), $6, $7, $8, $9, $10, $11, $12, $13)
         ON CONFLICT (tenant_id, key) DO NOTHING",
    )
    .bind(tenant.as_uuid())
    .bind(&input.key)
    .bind(&input.name)
    .bind(&input.description)
    .bind(&input.status)
    .bind(input.programme_id)
    .bind(portfolio_id)
    .bind(input.tranche_id)
    .bind(&input.project_type_code)
    .bind(&input.phase_code)
    .bind(input.owner_user_id)
    .bind(&input.repo_url)
    .bind(&input.meta)
    .execute(&mut *conn)
    .await?;
    get_project_by_key_tx(conn, tenant, &input.key)
        .await?
        .ok_or(ProjectStoreError::NotFound)
}

/// Read one project inside the caller's scoped transaction.
pub async fn get_project_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<Project>, sqlx::Error> {
    let row: Option<ProjectRow> = sqlx::query_as(
        "SELECT id, key, name, description, status, programme_id, portfolio_id,
                project_type_code, phase_code, owner_user_id, repo_url, meta, version, parent_project_id
           FROM project WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(row.map(Into::into))
}

/// [`get_project_tx`] that also holds the row until the transaction ends, so what the caller
/// checks still stands when it writes.
///
/// The lock is the one the caller's own `UPDATE` takes: a concurrent status change waits for it
/// (or is waited for, and its result is what this read returns), while an insert that only
/// references the project does not.
pub async fn lock_project_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<Project>, sqlx::Error> {
    let row: Option<ProjectRow> = sqlx::query_as(
        "SELECT id, key, name, description, status, programme_id, portfolio_id,
                project_type_code, phase_code, owner_user_id, repo_url, meta, version, parent_project_id
           FROM project WHERE tenant_id = $1 AND id = $2
            FOR NO KEY UPDATE",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(row.map(Into::into))
}

/// Read one project by its tenant-unique key inside the caller's scoped transaction.
///
/// A caller that names a project by a key it computes (never by an id it was given) needs the
/// same tenant-scoped lookup [`get_project_tx`] gives an id; the unique index is the read.
pub async fn get_project_by_key_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    key: &str,
) -> Result<Option<Project>, sqlx::Error> {
    let row: Option<ProjectRow> = sqlx::query_as(
        "SELECT id, key, name, description, status, programme_id, portfolio_id,
                project_type_code, phase_code, owner_user_id, repo_url, meta, version, parent_project_id
           FROM project WHERE tenant_id = $1 AND key = $2",
    )
    .bind(tenant.as_uuid())
    .bind(key)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(row.map(Into::into))
}

/// Edit a project's own fields at the caller's version.
///
/// The version guard is in the UPDATE, not only in the read: two callers that read the same version
/// cannot both write, and the loser receives the version the row now holds.
pub async fn update_project_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected: Version,
    patch: &ProjectPatch,
) -> Result<Project, ProjectStoreError> {
    let current = get_project_tx(&mut *conn, tenant, id)
        .await?
        .ok_or(ProjectStoreError::NotFound)?;
    if current.version != expected {
        return Err(ProjectStoreError::VersionMismatch {
            current: current.version,
        });
    }
    let name = patch.name.clone().unwrap_or(current.name.clone());
    let description = patch
        .description
        .clone()
        .unwrap_or(current.description.clone());
    let status = patch.status.clone().unwrap_or(current.status.clone());
    let project_type_code = patch
        .project_type_code
        .clone()
        .or(current.project_type_code.clone());
    let repo_url = patch.repo_url.clone().or(current.repo_url.clone());
    let meta = patch.meta.clone().unwrap_or(current.meta.clone());
    let expected_raw = i64::try_from(expected.get()).unwrap_or(i64::MAX);
    let row: Option<ProjectRow> = sqlx::query_as(
        "UPDATE project
            SET name = $3, description = $4, status = $5, project_type_code = $9,
                repo_url = $6, meta = $7, programme_stage = COALESCE($10, programme_stage),
                programme_id = COALESCE($11, programme_id),
                portfolio_id = COALESCE($12, portfolio_id),
                version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $8
          RETURNING id, key, name, description, status, programme_id, portfolio_id,
                    project_type_code, phase_code, owner_user_id, repo_url, meta, version, parent_project_id",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .bind(name)
    .bind(description)
    .bind(status)
    .bind(repo_url)
    .bind(meta)
    .bind(expected_raw)
    .bind(project_type_code)
    .bind(patch.programme_stage.clone())
    .bind(patch.programme_id)
    .bind(patch.portfolio_id)
    .fetch_optional(&mut *conn)
    .await?;
    match row {
        Some(row) => Ok(row.into()),
        None => {
            // The row moved between the read and the write (or was removed).
            let current = get_project_tx(&mut *conn, tenant, id)
                .await?
                .ok_or(ProjectStoreError::NotFound)?;
            Err(ProjectStoreError::VersionMismatch {
                current: current.version,
            })
        }
    }
}

/// The project's start card: a live card of `card_type_code` on one of the project's boards.
///
/// `preferred` is the id the project's start meta recorded at creation. It is preferred only
/// when it still resolves to a live card of the type on this project's board; otherwise the
/// first such card by id answers. A project with no board or no start card returns `None`.
pub async fn project_start_card_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
    card_type_code: &str,
    preferred: Option<Uuid>,
) -> Result<Option<Uuid>, sqlx::Error> {
    if let Some(preferred) = preferred {
        let found: Option<Uuid> = sqlx::query_scalar(
            "SELECT c.id
               FROM card c
               JOIN board b ON b.tenant_id = c.tenant_id AND b.id = c.board_id
               JOIN card_type t ON t.tenant_id = c.tenant_id AND t.id = c.card_type_id
              WHERE c.tenant_id = $1 AND b.project_id = $2 AND c.id = $3
                AND t.code = $4 AND c.archived_at IS NULL",
        )
        .bind(tenant.as_uuid())
        .bind(project_id)
        .bind(preferred)
        .bind(card_type_code)
        .fetch_optional(&mut *conn)
        .await?;
        if found.is_some() {
            return Ok(found);
        }
    }
    let found: Option<Uuid> = sqlx::query_scalar(
        "SELECT c.id
           FROM card c
           JOIN board b ON b.tenant_id = c.tenant_id AND b.id = c.board_id
           JOIN card_type t ON t.tenant_id = c.tenant_id AND t.id = c.card_type_id
          WHERE c.tenant_id = $1 AND b.project_id = $2 AND t.code = $3
            AND c.archived_at IS NULL
          ORDER BY c.id
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .bind(card_type_code)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(found)
}

/// Whether `card_id` is this project's start card: a card of `card_type_code` on one of the
/// project's boards. Archived cards still count, so a task reading the project's start run can
/// still resolve after the card leaves the intake lane.
pub async fn is_project_start_card_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
    card_id: Uuid,
    card_type_code: &str,
) -> Result<bool, sqlx::Error> {
    let found: bool = sqlx::query_scalar(
        "SELECT EXISTS (
            SELECT 1
              FROM card c
              JOIN board b ON b.tenant_id = c.tenant_id AND b.id = c.board_id
              JOIN card_type t ON t.tenant_id = c.tenant_id AND t.id = c.card_type_id
             WHERE c.tenant_id = $1 AND b.project_id = $2 AND c.id = $3 AND t.code = $4
         )",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .bind(card_id)
    .bind(card_type_code)
    .fetch_one(&mut *conn)
    .await?;
    Ok(found)
}

/// Merge the engine-owned start fields into a project's `meta` without bumping its version.
///
/// The start state is a lifecycle fact written in the same transaction as the start card or
/// run, not a user edit, so `projects.create` still answers version 1 after recording it. When
/// `clear_reason` is true the pending reason fields are removed before `patch` is merged: a
/// start that succeeded has no pending reason.
pub async fn set_project_start_meta_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    patch: Value,
    clear_reason: bool,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE project
            SET meta = (
                    CASE WHEN $4 THEN
                        coalesce(meta, '{}'::jsonb) - 'start_reason' - 'start_detail'
                            - 'start_attempted_at'
                    ELSE
                        coalesce(meta, '{}'::jsonb)
                    END
                ) || $3::jsonb,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .bind(patch)
    .bind(clear_reason)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// Record that an unattended pass is about to try this project's start.
///
/// The next pass orders its candidates by this time, oldest first, so a project whose start keeps
/// failing moves behind the ones not tried yet. A project that has started since is left alone.
pub async fn mark_project_start_attempt_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE project
            SET meta = coalesce(meta, '{}'::jsonb) || jsonb_build_object(
                    'start_attempted_at',
                    to_char(clock_timestamp() AT TIME ZONE 'UTC',
                            'YYYY-MM-DD\"T\"HH24:MI:SS.US\"Z\"')),
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2
            AND meta->>'start_state' IS DISTINCT FROM 'started'",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// Assign (or clear) the project's tranche column — the tranche the start gate reads.
///
/// The caller owns the version guard and the validation that the tranche belongs to the
/// project's programme; this writes the column in the caller's transaction without bumping the
/// row's version, so a `projects.programme_meta` call still answers the one version its
/// `projects.update` did.
pub async fn set_project_tranche_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    tranche_id: Option<Uuid>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE project
            SET tranche_id = $3, updated_at = now()
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .bind(tranche_id)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

// ── the S05 reads, the derived key and the close transition ─────────────────────────────

/// One keyset page of projects, ordered by `(key, id)`.
///
/// `key` is the natural order: it is unique per tenant and stable, so a cursor never
/// invalidates (an `updated_at` sort would let an edit move a row across a page boundary).
pub async fn list_projects_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    after: Option<(&str, Uuid)>,
    limit: i64,
) -> Result<Vec<Project>, sqlx::Error> {
    let limit = limit.max(1);
    let rows: Vec<ProjectRow> = match after {
        None => {
            sqlx::query_as(
                "SELECT id, key, name, description, status, programme_id, portfolio_id,
                        project_type_code, phase_code, owner_user_id, repo_url, meta, version, parent_project_id
                   FROM project
                  WHERE tenant_id = $1 AND NOT hidden
                  ORDER BY key, id
                  LIMIT $2",
            )
            .bind(tenant.as_uuid())
            .bind(limit)
            .fetch_all(&mut *conn)
            .await?
        }
        Some((key, id)) => {
            sqlx::query_as(
                "SELECT id, key, name, description, status, programme_id, portfolio_id,
                        project_type_code, phase_code, owner_user_id, repo_url, meta, version, parent_project_id
                   FROM project
                  WHERE tenant_id = $1 AND NOT hidden AND (key, id) > ($2, $3)
                  ORDER BY key, id
                  LIMIT $4",
            )
            .bind(tenant.as_uuid())
            .bind(key)
            .bind(id)
            .bind(limit)
            .fetch_all(&mut *conn)
            .await?
        }
    };
    Ok(rows.into_iter().map(Into::into).collect())
}

/// The uppercase key derived from a title: ASCII letters and digits, `-` between runs,
/// at most 32 characters. An empty title still derives a usable key.
pub fn derive_key(title: &str) -> String {
    let mut key = String::with_capacity(title.len());
    let mut last_dash = true;
    for ch in title.chars() {
        if ch.is_ascii_alphanumeric() {
            key.push(ch.to_ascii_uppercase());
            last_dash = false;
        } else if !last_dash {
            key.push('-');
            last_dash = true;
        }
    }
    while key.ends_with('-') {
        key.pop();
    }
    key.truncate(32);
    while key.ends_with('-') {
        key.pop();
    }
    if key.is_empty() {
        "PROJECT".to_owned()
    } else {
        key
    }
}

/// Whether `key` has the shape [`derive_project_key_tx`] writes: uppercase letters, digits and
/// dashes, at most the 32 characters [`derive_key`] keeps plus a `-100` collision suffix.
///
/// A caller that looks a project up by a key it was given uses this to refuse anything else
/// before the key reaches the database (a NUL is not a Postgres text value).
pub fn is_derived_key_shape(key: &str) -> bool {
    !key.is_empty()
        && key.len() <= 36
        && key
            .bytes()
            .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit() || byte == b'-')
}

/// How many collision suffixes a derived key may try before the caller is refused.
pub const MAX_KEY_ATTEMPTS: u32 = 100;

/// `true` when the key is already taken in this tenant.
pub async fn project_key_taken_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    key: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM project WHERE tenant_id = $1 AND key = $2)")
        .bind(tenant.as_uuid())
        .bind(key)
        .fetch_one(&mut *conn)
        .await
}

/// A free key for `title`: the derived slug, then `-2`, `-3`, … until one is free.
pub async fn derive_project_key_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    title: &str,
) -> Result<String, ProjectStoreError> {
    let base = derive_key(title);
    for attempt in 1..=MAX_KEY_ATTEMPTS {
        let candidate = if attempt == 1 {
            base.clone()
        } else {
            format!("{base}-{attempt}")
        };
        if !project_key_taken_tx(&mut *conn, tenant, &candidate).await? {
            return Ok(candidate);
        }
    }
    Err(ProjectStoreError::KeyExhausted { base })
}

/// Close a project. The transition is status-guarded, not version-guarded (CONTRACT §3):
/// `None` means the project is absent or already closed/archived.
///
/// The reason, when supplied, is recorded under `meta.close_reason` — `meta` is the one
/// jsonb column for kind-specific fields, and a close reason is one of them.
pub async fn close_project_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    reason: Option<&str>,
) -> Result<Option<Project>, sqlx::Error> {
    let row: Option<ProjectRow> = sqlx::query_as(
        "UPDATE project
            SET status = 'closed',
                meta = CASE
                    WHEN $3::text IS NULL THEN meta
                    ELSE meta || jsonb_build_object('close_reason', $3::text)
                END,
                version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND status NOT IN ('closed', 'archived')
          RETURNING id, key, name, description, status, programme_id, portfolio_id,
                    project_type_code, phase_code, owner_user_id, repo_url, meta, version, parent_project_id",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .bind(reason)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(row.map(Into::into))
}

/// A status-guarded transition that is not `close` (CONTRACT §3): `None` means the project is
/// absent or not in one of `from`.
pub async fn transition_project_status_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    from: &[&str],
    to: &str,
) -> Result<Option<Project>, sqlx::Error> {
    let from: Vec<String> = from.iter().map(|state| (*state).to_owned()).collect();
    let row: Option<ProjectRow> = sqlx::query_as(
        "UPDATE project
            SET status = $3, version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND status = ANY($4)
          RETURNING id, key, name, description, status, programme_id, portfolio_id,
                    project_type_code, phase_code, owner_user_id, repo_url, meta, version, parent_project_id",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .bind(to)
    .bind(from)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(row.map(Into::into))
}

/// Whether a project has never started — the record's "unstarted" predicate.
///
/// A project is unstarted when none of the start seam's evidence exists: the start seam has not
/// recorded a start (`meta.start_state` is not `started`), no run belongs to the project, no
/// card sits on its boards other than the start card the create path made (`meta.start_card_id`),
/// and it carries no WBS node. Any of those means work has been recorded against the row, and
/// the row is started.
///
/// `false` also answers an absent project: the caller reads the row first and answers 404.
pub async fn project_is_unstarted_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<bool, sqlx::Error> {
    let unstarted: Option<bool> = sqlx::query_scalar(
        "SELECT coalesce(meta->>'start_state', '') <> 'started'
            AND NOT EXISTS (
                SELECT 1 FROM run r
                 WHERE r.tenant_id = project.tenant_id AND r.project_id = project.id)
            AND NOT EXISTS (
                SELECT 1 FROM card c
                  JOIN board b ON b.tenant_id = c.tenant_id AND b.id = c.board_id
                 WHERE c.tenant_id = project.tenant_id AND b.project_id = project.id
                   AND c.id::text IS DISTINCT FROM project.meta->>'start_card_id')
            AND NOT EXISTS (
                SELECT 1 FROM wbs_node w
                 WHERE w.tenant_id = project.tenant_id AND w.project_id = project.id)
           FROM project
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(unstarted.unwrap_or(false))
}

/// Archive a project: a `closed` project archives unchanged, and an `active`, non-programme
/// project archives only when it is unstarted ([`project_is_unstarted_tx`]).
///
/// The status guard and the unstarted predicate are one statement, so a start recorded between
/// a caller's read and this write cannot be archived behind its back. `None` means the project is
/// absent or meets neither condition.
pub async fn archive_project_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<Project>, sqlx::Error> {
    let row: Option<ProjectRow> = sqlx::query_as(
        "UPDATE project
            SET status = 'archived', version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2
            AND (status = 'closed'
                 OR (status = 'active'
                     AND programme_id IS NULL
                     AND coalesce(meta->>'start_state', '') <> 'started'
                     AND NOT EXISTS (
                         SELECT 1 FROM run r
                          WHERE r.tenant_id = project.tenant_id AND r.project_id = project.id)
                     AND NOT EXISTS (
                         SELECT 1 FROM card c
                           JOIN board b ON b.tenant_id = c.tenant_id AND b.id = c.board_id
                          WHERE c.tenant_id = project.tenant_id AND b.project_id = project.id
                            AND c.id::text IS DISTINCT FROM project.meta->>'start_card_id')
                     AND NOT EXISTS (
                         SELECT 1 FROM wbs_node w
                          WHERE w.tenant_id = project.tenant_id AND w.project_id = project.id)))
          RETURNING id, key, name, description, status, programme_id, portfolio_id,
                    project_type_code, phase_code, owner_user_id, repo_url, meta, version, parent_project_id",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(row.map(Into::into))
}

/// Reopen a closed project — the retrospective rework's one backward transition.
///
/// Status-guarded exactly like [`close_project_tx`]: `None` means the project is absent or not
/// `closed`. The reason, the decision reference, the measured cost and the scope are recorded
/// under `meta.reopen_reason`, `meta.reopen_decision_ref`, `meta.reopen_cost` and
/// `meta.reopen_scope`; the action that calls this refuses a project whose `meta.viability` is
/// not `rework`, so the transition cannot be used to un-close a project that merely changed its
/// mind.
pub async fn reopen_project_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    reason: &str,
    decision_ref: &str,
    cost: &str,
    scope: &str,
) -> Result<Option<Project>, sqlx::Error> {
    let row: Option<ProjectRow> = sqlx::query_as(
        "UPDATE project
            SET status = 'active',
                meta = meta || jsonb_build_object(
                    'reopen_reason', $3::text,
                    'reopen_decision_ref', $4::text,
                    'reopen_cost', $5::text,
                    'reopen_scope', $6::text,
                    'reopened_at', now()
                ),
                version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND status = 'closed'
          RETURNING id, key, name, description, status, programme_id, portfolio_id,
                    project_type_code, phase_code, owner_user_id, repo_url, meta, version, parent_project_id",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .bind(reason)
    .bind(decision_ref)
    .bind(cost)
    .bind(scope)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(row.map(Into::into))
}

/// List a project's visible child projects in their persisted order.
pub async fn list_children_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    parent_id: Uuid,
) -> Result<Vec<Project>, sqlx::Error> {
    let rows: Vec<ProjectRow> = sqlx::query_as(
        "SELECT id, key, name, description, status, programme_id, portfolio_id,
                project_type_code, phase_code, owner_user_id, repo_url, meta, version,
                parent_project_id
           FROM project
          WHERE tenant_id = $1 AND parent_project_id = $2 AND NOT hidden
          ORDER BY child_position, created_at, id",
    )
    .bind(tenant.as_uuid())
    .bind(parent_id)
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

/// Set or clear one project's parent, refusing a cycle and assigning the next child position.
pub async fn set_project_parent_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
    parent_id: Option<Uuid>,
) -> Result<Project, ProjectStoreError> {
    get_project_tx(&mut *conn, tenant, project_id)
        .await?
        .ok_or(ProjectStoreError::NotFound)?;
    let position = match parent_id {
        Some(parent_id) => {
            if parent_id == project_id {
                return Err(ProjectStoreError::ParentCycle);
            }
            let parent_exists: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM project WHERE tenant_id = $1 AND id = $2)",
            )
            .bind(tenant.as_uuid())
            .bind(parent_id)
            .fetch_one(&mut *conn)
            .await?;
            if !parent_exists {
                return Err(ProjectStoreError::Parent(ParentError::NotFound {
                    parent: Parent::Project,
                }));
            }
            let in_cycle: bool = sqlx::query_scalar(
                "WITH RECURSIVE ancestors AS (
                     SELECT id, parent_project_id FROM project
                      WHERE tenant_id = $1 AND id = $2
                     UNION
                     SELECT p.id, p.parent_project_id FROM project p
                       JOIN ancestors a ON p.id = a.parent_project_id
                      WHERE p.tenant_id = $1
                 )
                 SELECT EXISTS (SELECT 1 FROM ancestors WHERE id = $3)",
            )
            .bind(tenant.as_uuid())
            .bind(parent_id)
            .bind(project_id)
            .fetch_one(&mut *conn)
            .await?;
            if in_cycle {
                return Err(ProjectStoreError::ParentCycle);
            }
            // Serialise sibling-position assignment on the parent row.
            let _: Option<Uuid> = sqlx::query_scalar(
                "SELECT id FROM project WHERE tenant_id = $1 AND id = $2 FOR UPDATE",
            )
            .bind(tenant.as_uuid())
            .bind(parent_id)
            .fetch_optional(&mut *conn)
            .await?;
            sqlx::query_scalar(
                "SELECT coalesce(max(child_position), -1) + 1 FROM project
                  WHERE tenant_id = $1 AND parent_project_id = $2",
            )
            .bind(tenant.as_uuid())
            .bind(parent_id)
            .fetch_one(&mut *conn)
            .await?
        }
        None => 0i64,
    };
    let row: Option<ProjectRow> = sqlx::query_as(
        "UPDATE project
            SET parent_project_id = $3, child_position = $4,
                version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2
          RETURNING id, key, name, description, status, programme_id, portfolio_id,
                    project_type_code, phase_code, owner_user_id, repo_url, meta, version,
                    parent_project_id",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .bind(parent_id)
    .bind(position)
    .fetch_optional(&mut *conn)
    .await?;
    row.map(Into::into).ok_or(ProjectStoreError::NotFound)
}

/// Reorder a parent's children to exactly the supplied order.
pub async fn reorder_children_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    parent_id: Uuid,
    child_ids: &[Uuid],
) -> Result<Vec<Project>, ProjectStoreError> {
    let parent_exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM project WHERE tenant_id = $1 AND id = $2)",
    )
    .bind(tenant.as_uuid())
    .bind(parent_id)
    .fetch_one(&mut *conn)
    .await?;
    if !parent_exists {
        return Err(ProjectStoreError::NotFound);
    }
    let current: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM project
          WHERE tenant_id = $1 AND parent_project_id = $2 AND NOT hidden
          ORDER BY child_position, created_at, id",
    )
    .bind(tenant.as_uuid())
    .bind(parent_id)
    .fetch_all(&mut *conn)
    .await?;
    let current_set: std::collections::HashSet<Uuid> = current.into_iter().collect();
    let mut seen = std::collections::HashSet::new();
    for id in child_ids {
        if !seen.insert(*id) {
            return Err(ProjectStoreError::ChildSetMismatch(
                "the child_ids list repeats an id".to_owned(),
            ));
        }
        if !current_set.contains(id) {
            return Err(ProjectStoreError::ChildSetMismatch(format!(
                "{id} is not a child of this project"
            )));
        }
    }
    if seen.len() != current_set.len() {
        return Err(ProjectStoreError::ChildSetMismatch(format!(
            "the parent has {} children; the request names {}",
            current_set.len(),
            seen.len()
        )));
    }
    for (index, child_id) in child_ids.iter().enumerate() {
        sqlx::query(
            "UPDATE project
                SET child_position = $4, version = version + 1, updated_at = now()
              WHERE tenant_id = $1 AND id = $2 AND parent_project_id = $3",
        )
        .bind(tenant.as_uuid())
        .bind(*child_id)
        .bind(parent_id)
        .bind(index as i64)
        .execute(&mut *conn)
        .await?;
    }
    list_children_tx(&mut *conn, tenant, parent_id)
        .await
        .map_err(ProjectStoreError::Database)
}

#[derive(Debug, sqlx::FromRow)]
struct CloneWbsRow {
    id: Uuid,
    parent_id: Option<Uuid>,
    position: f64,
    kind: String,
    title: String,
    body: String,
    status: String,
    acceptance: Value,
    business_value: i32,
    time_criticality: i32,
    risk_reduction: i32,
    job_size: i32,
    meta: Value,
    source_card_type_id: Option<Uuid>,
}

/// Copy a project's WBS phases and work packages into a freshly created project.
///
/// A `work_package` node owes a card (`wbs_node_work_package_card_required`); the clone gives
/// each copied work package a fresh card on the cloned project's board intake lane, carrying the
/// source card's type (or `fallback_card_type_id` when a historical source row predates the
/// invariant), and links the new WBS node to it. The source project's cards and nodes stay
/// untouched.
pub async fn copy_project_wbs_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    source_id: Uuid,
    target_id: Uuid,
    target_list_id: Uuid,
    fallback_card_type_id: Uuid,
    created_by: Option<Uuid>,
) -> Result<(), ProjectStoreError> {
    let nodes: Vec<CloneWbsRow> = sqlx::query_as(
        "SELECT w.id, w.parent_id, w.position::float8 AS position, w.kind, w.title, w.body,
                w.status, w.acceptance, w.business_value, w.time_criticality, w.risk_reduction,
                w.job_size, w.meta, c.card_type_id AS source_card_type_id
           FROM wbs_node w
           LEFT JOIN card c ON c.tenant_id = w.tenant_id AND c.id = w.card_id
          WHERE w.tenant_id = $1 AND w.project_id = $2 AND w.kind <> 'deliverable'
          ORDER BY w.position, w.created_at, w.id",
    )
    .bind(tenant.as_uuid())
    .bind(source_id)
    .fetch_all(&mut *conn)
    .await?;
    let mut mapping = std::collections::HashMap::new();
    for node in &nodes {
        let card_id: Option<Uuid> = if node.kind == "work_package" {
            let card_type_id = node.source_card_type_id.unwrap_or(fallback_card_type_id);
            let position: Decimal = sqlx::query_scalar(
                "SELECT coalesce(max(position), 0) + 1024
                   FROM card
                  WHERE tenant_id = $1 AND list_id = $2",
            )
            .bind(tenant.as_uuid())
            .bind(target_list_id)
            .fetch_one(&mut *conn)
            .await?;
            let new_card: Uuid = sqlx::query_scalar(
                "INSERT INTO card (tenant_id, board_id, list_id, card_type_id, name,
                                   description, position, created_by, meta)
                 SELECT $1, l.board_id, l.id, $3, $4, $5, $6, $7, '{}'::jsonb
                   FROM list l
                  WHERE l.tenant_id = $1 AND l.id = $2
                 RETURNING id",
            )
            .bind(tenant.as_uuid())
            .bind(target_list_id)
            .bind(card_type_id)
            .bind(&node.title)
            .bind(&node.body)
            .bind(position)
            .bind(created_by)
            .fetch_one(&mut *conn)
            .await?;
            Some(new_card)
        } else {
            None
        };
        let new_id: Uuid = sqlx::query_scalar(
            "INSERT INTO wbs_node (tenant_id, project_id, parent_id, position, kind, title, body,
                                   status, acceptance, evidence, card_id, business_value,
                                   time_criticality, risk_reduction, job_size, meta)
             VALUES ($1, $2, NULL, $3::float8::numeric, $4, $5, $6, $7, $8, '[]'::jsonb, $9,
                     $10, $11, $12, $13, $14)
             RETURNING id",
        )
        .bind(tenant.as_uuid())
        .bind(target_id)
        .bind(node.position)
        .bind(&node.kind)
        .bind(&node.title)
        .bind(&node.body)
        .bind(&node.status)
        .bind(&node.acceptance)
        .bind(card_id)
        .bind(node.business_value)
        .bind(node.time_criticality)
        .bind(node.risk_reduction)
        .bind(node.job_size)
        .bind(&node.meta)
        .fetch_one(&mut *conn)
        .await?;
        mapping.insert(node.id, new_id);
    }
    for node in &nodes {
        if let Some(parent) = node.parent_id
            && let Some(new_parent) = mapping.get(&parent)
        {
            sqlx::query("UPDATE wbs_node SET parent_id = $3 WHERE tenant_id = $1 AND id = $2")
                .bind(tenant.as_uuid())
                .bind(mapping[&node.id])
                .bind(*new_parent)
                .execute(&mut *conn)
                .await?;
        }
    }
    Ok(())
}

/// Clone a project's draft row: copy its configuration metadata and nothing else.
///
/// The source's start, closure and verdict keys stay behind
/// ([`conveyor_domain::project_meta::not_copied`]): the copy starts its own lifecycle.
///
/// The caller copies the WBS after creating the cloned project's board (a work-package node
/// needs a card on that board), so no node is written here.
pub async fn clone_project_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    source_id: Uuid,
    key: &str,
    name: &str,
    owner_user_id: Option<Uuid>,
) -> Result<Project, ProjectStoreError> {
    let row: Option<ProjectRow> = sqlx::query_as(
        "INSERT INTO project (tenant_id, key, name, description, status, programme_id,
                              portfolio_id, tranche_id, project_type_code, phase_code,
                              owner_user_id, repo_url, meta, programme_stage,
                              parent_project_id, child_position)
         SELECT $1, $2, $3, description, 'draft', programme_id, portfolio_id, tranche_id,
                project_type_code, phase_code, $4, repo_url,
                coalesce(meta, '{}'::jsonb) - $6::text[],
                programme_stage, NULL, 0
           FROM project
          WHERE tenant_id = $1 AND id = $5
         RETURNING id, key, name, description, status, programme_id, portfolio_id,
                   project_type_code, phase_code, owner_user_id, repo_url, meta, version,
                   parent_project_id",
    )
    .bind(tenant.as_uuid())
    .bind(key)
    .bind(name)
    .bind(owner_user_id)
    .bind(source_id)
    .bind(conveyor_domain::project_meta::not_copied())
    .fetch_optional(&mut *conn)
    .await?;
    let row = row.ok_or(ProjectStoreError::NotFound)?;
    Ok(row.into())
}

/// A project-page cursor: `base64url("<key>|<uuid>")`, unpadded (CONTRACT §5).
///
/// The pair is the sort key of the last row of the previous page: `key` is unique per
/// tenant and stable, so the cursor never invalidates.
pub fn encode_cursor(key: &str, id: Uuid) -> String {
    use base64::Engine;
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(format!("{key}|{id}"))
}

/// Decode a cursor produced by [`encode_cursor`]; anything else is `None`.
pub fn decode_cursor(raw: &str) -> Option<(String, Uuid)> {
    use base64::Engine;
    let bytes = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(raw)
        .ok()?;
    let text = String::from_utf8(bytes).ok()?;
    let (key, id) = text.rsplit_once('|')?;
    Some((key.to_owned(), Uuid::parse_str(id).ok()?))
}
