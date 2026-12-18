#![forbid(unsafe_code)]
//! The per-capability autonomy ceiling, with an optional programme override (#2377 P4a).
//!
//! One capability has one ceiling — `off` < `assist` < `approval` < `automatic` — and a programme
//! may override it. The two scopes are separate rows in `capability_autonomy`
//! (`migrations/0183_capability_autonomy.sql`): `programme_id IS NULL` is the tenant-wide default
//! and a named `programme_id` is that programme's override. [`get_ceiling_tx`] resolves the
//! programme row first and falls back to the tenant row; [`set_ceiling_tx`] upserts one scope;
//! [`delete_ceiling_tx`] removes one.
//!
//! Every function is `_tx`: the caller has opened the tenant-scoped transaction, so the ceiling
//! write shares the handler's transaction. Every statement binds `tenant_id` explicitly; the
//! table's FORCE RLS is the backstop, not the only filter.
//!
//! S4.2 / D91 adds one scope-level dial per programme and project (`programme.autonomy_ceiling`,
//! `project.autonomy_ceiling`, migration `0219_autonomy_ceiling.sql`). [`effective_ceiling_tx`]
//! combines them with the capability ceiling above: the effective level is the STRICTEST of the
//! set ceilings (narrow only — a scope ceiling can lower, never raise), and `None` when nothing
//! is set anywhere, so an unset dial leaves every existing caller on its prior behaviour.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

use crate::capability::CapabilityStoreError;

/// The ceilings the `ceiling` column accepts, in ascending reach.
const CEILINGS: [&str; 4] = ["off", "assist", "approval", "automatic"];

/// The autonomy ladder: `off < assist < approval < automatic`.
///
/// The declaration order IS the ladder, so `Ord`/`min` narrows and never widens (D45, D91).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum AutonomyCeiling {
    /// No write effect (reads stay open).
    Off,
    /// Write effects go through an approved proposal.
    Assist,
    /// Write effects need an approved approval at the tenant policy's quorum floor.
    Approval,
    /// Proceed within the existing grants.
    Automatic,
}

impl AutonomyCeiling {
    /// The four levels in ascending reach.
    pub const ALL: [AutonomyCeiling; 4] = [
        AutonomyCeiling::Off,
        AutonomyCeiling::Assist,
        AutonomyCeiling::Approval,
        AutonomyCeiling::Automatic,
    ];

    /// The database/wire spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Assist => "assist",
            Self::Approval => "approval",
            Self::Automatic => "automatic",
        }
    }

    /// Parse the stored spelling. `None` for anything outside the four-value vocabulary.
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "off" => Some(Self::Off),
            "assist" => Some(Self::Assist),
            "approval" => Some(Self::Approval),
            "automatic" => Some(Self::Automatic),
            _ => None,
        }
    }
}

/// Parse a stored ceiling, refusing an unknown value rather than treating it as unlimited.
fn parse_ceiling(raw: &str) -> Result<AutonomyCeiling, CapabilityStoreError> {
    AutonomyCeiling::parse(raw).ok_or_else(|| CapabilityStoreError::UnknownCeiling(raw.to_owned()))
}

/// The strictest of two optional ceilings: a set scope ceiling narrows, never raises.
fn narrow(
    current: Option<AutonomyCeiling>,
    candidate: Option<AutonomyCeiling>,
) -> Option<AutonomyCeiling> {
    match (current, candidate) {
        (Some(left), Some(right)) => Some(left.min(right)),
        (Some(left), None) => Some(left),
        (None, right) => right,
    }
}

/// The effective autonomy ceiling for one invocation scope (D91, S4.2).
///
/// Strictest (minimum on `off < assist < approval < automatic`) of:
///
/// * the `capability_autonomy` ceiling for `capability_id`, resolved exactly as before: the
///   programme scope's row first (the explicit `programme_id`, else the project's programme),
///   falling back to the tenant-wide default row, and only when a row exists;
/// * `programme.autonomy_ceiling` for every known programme (`programme_id`, and the project's
///   programme when `project_id` names one);
/// * `project.autonomy_ceiling` for `project_id`.
///
/// A scope ceiling can only LOWER the result — never raise it past the `capability_autonomy`
/// ceiling. Returns `Ok(None)` when NO ceiling is set anywhere: callers treat that as "unset",
/// which leaves today's behaviour unchanged. A scope the caller knows nothing about (an absent
/// programme or project row) contributes no ceiling.
pub async fn effective_ceiling_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    capability_id: Option<Uuid>,
    programme_id: Option<Uuid>,
    project_id: Option<Uuid>,
) -> Result<Option<AutonomyCeiling>, CapabilityStoreError> {
    let mut strictest: Option<AutonomyCeiling> = None;

    // The project's own ceiling, and the programme it belongs to (which may carry a programme
    // ceiling even when the caller named only the project).
    let mut project_programme: Option<Uuid> = None;
    if let Some(project_id) = project_id {
        let row: Option<(Option<Uuid>, Option<String>)> = sqlx::query_as(
            "SELECT programme_id, autonomy_ceiling FROM project \
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(project_id)
        .fetch_optional(&mut *conn)
        .await?;
        if let Some((programme, ceiling)) = row {
            project_programme = programme;
            if let Some(raw) = ceiling {
                strictest = narrow(strictest, Some(parse_ceiling(&raw)?));
            }
        }
    }

    // Every known programme's scope ceiling (the named programme and the project's programme).
    let mut programme_ids: Vec<Uuid> = Vec::new();
    if let Some(id) = programme_id {
        programme_ids.push(id);
    }
    if let Some(id) = project_programme
        && !programme_ids.contains(&id)
    {
        programme_ids.push(id);
    }
    for id in &programme_ids {
        let row: Option<(Option<String>,)> = sqlx::query_as(
            "SELECT autonomy_ceiling FROM programme WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
        if let Some((Some(raw),)) = row {
            strictest = narrow(strictest, Some(parse_ceiling(&raw)?));
        }
    }

    // The capability ceiling, programme row else tenant default, only when a row exists.
    if let Some(capability_id) = capability_id {
        let primary = programme_id.or(project_programme);
        let mut stored = get_ceiling_tx(&mut *conn, tenant, capability_id, primary).await?;
        if stored.is_none() && primary.is_some() {
            stored = get_ceiling_tx(&mut *conn, tenant, capability_id, None).await?;
        }
        if let Some(record) = stored {
            strictest = narrow(strictest, Some(parse_ceiling(&record.ceiling)?));
        }
    }

    Ok(strictest)
}

/// The columns [`AutonomyRecord`] reads, in its field order.
const COLUMNS: &str = "id, capability_id, programme_id, ceiling, version, created_at, updated_at";

/// One `capability_autonomy` row.
#[derive(Clone, Debug, FromRow)]
pub struct AutonomyRecord {
    /// Row id.
    pub id: Uuid,
    /// The capability the ceiling governs.
    pub capability_id: Uuid,
    /// The programme this row overrides, or `None` for the tenant-wide default.
    pub programme_id: Option<Uuid>,
    /// `off` | `assist` | `approval` | `automatic`.
    pub ceiling: String,
    /// The optimistic version; every write increments it.
    pub version: i64,
    /// When the row was written.
    pub created_at: DateTime<Utc>,
    /// When the row last changed.
    pub updated_at: DateTime<Utc>,
}

/// The ceiling in force for `(capability, programme)`: the programme's own row when one is named,
/// else the tenant-wide row (`programme_id IS NULL`).
pub async fn get_ceiling_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    capability_id: Uuid,
    programme_id: Option<Uuid>,
) -> Result<Option<AutonomyRecord>, CapabilityStoreError> {
    let sql = format!(
        "SELECT {COLUMNS} FROM capability_autonomy \
         WHERE tenant_id = $1 AND capability_id = $2 \
           AND programme_id IS NOT DISTINCT FROM $3"
    );
    let row: Option<AutonomyRecord> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(capability_id)
        .bind(programme_id)
        .fetch_optional(conn)
        .await?;
    Ok(row)
}

/// Upsert one scope's ceiling and increment its version.
///
/// When the scope already has a row and `expected_version` is `Some` and differs, nothing is
/// written and [`CapabilityStoreError::VersionMismatch`] is returned with the row's current
/// version. A first write inserts at version `1` regardless of `expected_version`; the guard
/// applies to an existing row only.
pub async fn set_ceiling_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    capability_id: Uuid,
    programme_id: Option<Uuid>,
    ceiling: &str,
    expected_version: Option<i64>,
) -> Result<AutonomyRecord, CapabilityStoreError> {
    if !CEILINGS.contains(&ceiling) {
        return Err(CapabilityStoreError::UnknownCeiling(ceiling.to_owned()));
    }
    // The FK cannot see RLS: resolve both parents inside this tenant before the write.
    let capability_present: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM capability WHERE tenant_id = $1 AND id = $2)",
    )
    .bind(tenant.as_uuid())
    .bind(capability_id)
    .fetch_one(&mut *conn)
    .await?;
    if !capability_present {
        return Err(CapabilityStoreError::NotFound);
    }
    if let Some(programme) = programme_id {
        let programme_present: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM programme WHERE tenant_id = $1 AND id = $2)",
        )
        .bind(tenant.as_uuid())
        .bind(programme)
        .fetch_one(&mut *conn)
        .await?;
        if !programme_present {
            return Err(CapabilityStoreError::NotFound);
        }
    }
    let sql = format!(
        "INSERT INTO capability_autonomy \
             (tenant_id, capability_id, programme_id, ceiling, version) \
         VALUES ($1, $2, $3, $4, 1) \
         ON CONFLICT (tenant_id, capability_id, programme_id) DO UPDATE \
            SET ceiling = excluded.ceiling, \
                version = capability_autonomy.version + 1, \
                updated_at = now() \
          WHERE $5::bigint IS NULL OR capability_autonomy.version = $5 \
         RETURNING {COLUMNS}"
    );
    let row: Option<AutonomyRecord> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(capability_id)
        .bind(programme_id)
        .bind(ceiling)
        .bind(expected_version)
        .fetch_optional(&mut *conn)
        .await?;
    match row {
        Some(row) => Ok(row),
        None => {
            // The only reason no row comes back is the guarded `WHERE` refusing the update.
            let current = get_ceiling_tx(&mut *conn, tenant, capability_id, programme_id)
                .await?
                .ok_or(CapabilityStoreError::NotFound)?;
            Err(CapabilityStoreError::VersionMismatch {
                current: current.version,
            })
        }
    }
}

/// The scope whose own `autonomy_ceiling` column [`set_scope_ceiling_tx`] writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AutonomyScope {
    /// `programme.autonomy_ceiling`.
    Programme,
    /// `project.autonomy_ceiling`.
    Project,
}

impl AutonomyScope {
    /// Parse the wire spelling (`programme` | `project`).
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "programme" => Some(Self::Programme),
            "project" => Some(Self::Project),
            _ => None,
        }
    }

    /// The wire/database spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Programme => "programme",
            Self::Project => "project",
        }
    }
}

/// One scope ceiling row after a write (`programme` or `project`).
#[derive(Clone, Debug, FromRow)]
pub struct ScopeCeilingRecord {
    /// `programme` | `project`.
    pub scope_kind: String,
    /// The programme or project the ceiling was written on.
    pub scope_id: Uuid,
    /// `off` | `assist` | `approval` | `automatic`.
    pub ceiling: String,
    /// The scope row's version after the write.
    pub version: i64,
}

/// Set one programme's or project's scope-level `autonomy_ceiling` (S4.2 / D91).
///
/// Validates the vocabulary before writing; the row must exist in this tenant (the `UPDATE` is
/// tenant-scoped and the table's FORCE RLS is the backstop), else [`CapabilityStoreError::NotFound`].
/// `expected_version` is the row's `version` column the caller read: when `Some` and it differs,
/// nothing is written and [`CapabilityStoreError::VersionMismatch`] carries the current version;
/// `None` writes unconditionally, like the promote path. A write bumps `version` and `updated_at`.
pub async fn set_scope_ceiling_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    scope_kind: AutonomyScope,
    scope_id: Uuid,
    ceiling: &str,
    expected_version: Option<i64>,
) -> Result<ScopeCeilingRecord, CapabilityStoreError> {
    if !CEILINGS.contains(&ceiling) {
        return Err(CapabilityStoreError::UnknownCeiling(ceiling.to_owned()));
    }
    let sql: &'static str = match scope_kind {
        AutonomyScope::Programme => {
            "UPDATE programme \
                SET autonomy_ceiling = $3, version = version + 1, updated_at = now() \
              WHERE tenant_id = $1 AND id = $2 \
                AND ($4::bigint IS NULL OR version = $4) \
             RETURNING 'programme'::text AS scope_kind, id AS scope_id, \
                       autonomy_ceiling AS ceiling, version"
        }
        AutonomyScope::Project => {
            "UPDATE project \
                SET autonomy_ceiling = $3, version = version + 1, updated_at = now() \
              WHERE tenant_id = $1 AND id = $2 \
                AND ($4::bigint IS NULL OR version = $4) \
             RETURNING 'project'::text AS scope_kind, id AS scope_id, \
                       autonomy_ceiling AS ceiling, version"
        }
    };
    let row: Option<ScopeCeilingRecord> = sqlx::query_as(sql)
        .bind(tenant.as_uuid())
        .bind(scope_id)
        .bind(ceiling)
        .bind(expected_version)
        .fetch_optional(&mut *conn)
        .await?;
    match row {
        Some(row) => Ok(row),
        None => {
            // Either no such row in this tenant or the `expected_version` guard refused the
            // write; tell the caller which.
            let current: Option<i64> = if scope_kind == AutonomyScope::Programme {
                sqlx::query_scalar("SELECT version FROM programme WHERE tenant_id = $1 AND id = $2")
                    .bind(tenant.as_uuid())
                    .bind(scope_id)
                    .fetch_optional(&mut *conn)
                    .await?
            } else {
                sqlx::query_scalar("SELECT version FROM project WHERE tenant_id = $1 AND id = $2")
                    .bind(tenant.as_uuid())
                    .bind(scope_id)
                    .fetch_optional(&mut *conn)
                    .await?
            };
            match (current, expected_version) {
                (Some(version), Some(_)) => {
                    Err(CapabilityStoreError::VersionMismatch { current: version })
                }
                _ => Err(CapabilityStoreError::NotFound),
            }
        }
    }
}

/// Remove one scope's ceiling. `true` when a row was deleted, `false` when the scope had none.
pub async fn delete_ceiling_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    capability_id: Uuid,
    programme_id: Option<Uuid>,
) -> Result<bool, CapabilityStoreError> {
    let result = sqlx::query(
        "DELETE FROM capability_autonomy \
         WHERE tenant_id = $1 AND capability_id = $2 \
           AND programme_id IS NOT DISTINCT FROM $3",
    )
    .bind(tenant.as_uuid())
    .bind(capability_id)
    .bind(programme_id)
    .execute(conn)
    .await?;
    Ok(result.rows_affected() > 0)
}
