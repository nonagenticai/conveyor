//! Project deliverables: the project-attached deliverable record and its lifecycle.
//!
//! A deliverable belongs to one project in one tenant, carries a unique name per project and
//! is capped at [`MAX_PER_PROJECT`] rows. The four `_tx` functions take the caller's scoped
//! transaction so a project lock, the cap/name checks and the write commit or roll back
//! together (CONTRACT §1, §7).

use chrono::{DateTime, Utc};
use conveyor_domain::{TenantId, Version};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::parent::{Parent, ParentError};

/// The most deliverables one project may hold.
pub const MAX_PER_PROJECT: i64 = 20;

/// A project deliverable row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct DeliverableRecord {
    /// The row id.
    pub id: Uuid,
    /// The owning project.
    pub project_id: Uuid,
    /// The display name, unique per project.
    pub name: String,
    /// The deliverable kind (the blueprint/project-type vocabulary; `audio_only` is one).
    pub kind: String,
    /// `planned | started | completed | cancelled`.
    pub status: String,
    /// Free text.
    pub description: String,
    /// Kind-specific fields.
    pub meta: Value,
    /// The optimistic-concurrency version.
    pub version: i64,
    /// When the row was created.
    pub created_at: DateTime<Utc>,
    /// When the row last changed.
    pub updated_at: DateTime<Utc>,
}

/// A deliverable to create.
#[derive(Clone, Debug)]
pub struct NewDeliverable {
    /// The owning project.
    pub project_id: Uuid,
    /// The display name.
    pub name: String,
    /// The deliverable kind.
    pub kind: String,
    /// Free text.
    pub description: String,
    /// Kind-specific fields.
    pub meta: Value,
}

/// The editable fields of a deliverable.
#[derive(Clone, Debug, Default)]
pub struct DeliverablePatch {
    /// A new name.
    pub name: Option<String>,
    /// A new kind.
    pub kind: Option<String>,
    /// A new description.
    pub description: Option<String>,
    /// Replacement metadata.
    pub meta: Option<Value>,
}

/// Why a deliverable write failed.
#[derive(Debug, thiserror::Error)]
pub enum DeliverableStoreError {
    /// The owning project does not exist in this tenant.
    #[error(transparent)]
    Parent(#[from] ParentError),
    /// No such deliverable in this tenant.
    #[error("the deliverable does not exist in this tenant")]
    NotFound,
    /// Another deliverable of the same project already carries this name.
    #[error("this project already has a deliverable with this name")]
    NameConflict,
    /// The project already holds the maximum number of deliverables.
    #[error("a project holds at most {limit} deliverables")]
    CapReached {
        /// The cap.
        limit: i64,
    },
    /// The row moved; the caller's version is stale.
    #[error("the deliverable is at version {current}, not the expected version")]
    VersionMismatch {
        /// The version the row holds now.
        current: Version,
    },
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

const COLUMNS: &str = "id, project_id, name, kind, status, description, meta, version, \
                       created_at, updated_at";

fn map_database(error: sqlx::Error) -> DeliverableStoreError {
    if let Some(database) = error.as_database_error()
        && database.is_unique_violation()
    {
        return DeliverableStoreError::NameConflict;
    }
    DeliverableStoreError::Database(error)
}

/// Insert one deliverable, enforcing the unique name and the per-project cap.
pub async fn insert_deliverable_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewDeliverable,
) -> Result<DeliverableRecord, DeliverableStoreError> {
    // Lock the owning project so concurrent creates serialise on the cap and name checks.
    let locked: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM project WHERE tenant_id = $1 AND id = $2 FOR UPDATE")
            .bind(tenant.as_uuid())
            .bind(input.project_id)
            .fetch_optional(&mut *conn)
            .await?;
    if locked.is_none() {
        return Err(DeliverableStoreError::Parent(ParentError::NotFound {
            parent: Parent::Project,
        }));
    }
    // Name uniqueness is checked before the cap so a duplicate name at exactly 20 reports the
    // name conflict (the scenario's order), not the cap.
    let conflict: bool = sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1 FROM project_deliverable
              WHERE tenant_id = $1 AND project_id = $2
                AND lower(btrim(name)) = lower(btrim($3))
         )",
    )
    .bind(tenant.as_uuid())
    .bind(input.project_id)
    .bind(&input.name)
    .fetch_one(&mut *conn)
    .await?;
    if conflict {
        return Err(DeliverableStoreError::NameConflict);
    }
    let count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM project_deliverable WHERE tenant_id = $1 AND project_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(input.project_id)
    .fetch_one(&mut *conn)
    .await?;
    if count >= MAX_PER_PROJECT {
        return Err(DeliverableStoreError::CapReached {
            limit: MAX_PER_PROJECT,
        });
    }
    let sql = format!(
        "INSERT INTO project_deliverable
             (tenant_id, project_id, name, kind, status, description, meta)
         VALUES ($1, $2, $3, $4, 'planned', $5, $6)
         RETURNING {COLUMNS}"
    );
    let row: DeliverableRecord = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.project_id)
        .bind(&input.name)
        .bind(&input.kind)
        .bind(&input.description)
        .bind(&input.meta)
        .fetch_one(&mut *conn)
        .await
        .map_err(map_database)?;
    Ok(row)
}

/// Read one deliverable inside the caller's scoped transaction.
pub async fn get_deliverable_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<DeliverableRecord>, sqlx::Error> {
    let sql = format!("SELECT {COLUMNS} FROM project_deliverable WHERE tenant_id = $1 AND id = $2");
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?)
}

/// Edit a deliverable at the caller's version.
pub async fn update_deliverable_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected: Version,
    patch: &DeliverablePatch,
) -> Result<DeliverableRecord, DeliverableStoreError> {
    let current = get_deliverable_tx(&mut *conn, tenant, id)
        .await?
        .ok_or(DeliverableStoreError::NotFound)?;
    let current_version = crate::version_of(current.version);
    if current_version != expected {
        return Err(DeliverableStoreError::VersionMismatch {
            current: current_version,
        });
    }
    let name = patch.name.clone().unwrap_or(current.name.clone());
    let kind = patch.kind.clone().unwrap_or(current.kind.clone());
    let description = patch
        .description
        .clone()
        .unwrap_or(current.description.clone());
    let meta = patch.meta.clone().unwrap_or(current.meta.clone());
    let expected_raw = i64::try_from(expected.get()).unwrap_or(i64::MAX);
    let sql = format!(
        "UPDATE project_deliverable
            SET name = $4, kind = $5, description = $6, meta = $7,
                version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $3
          RETURNING {COLUMNS}"
    );
    let row: Option<DeliverableRecord> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(expected_raw)
        .bind(name)
        .bind(kind)
        .bind(description)
        .bind(meta)
        .fetch_optional(&mut *conn)
        .await
        .map_err(map_database)?;
    match row {
        Some(row) => Ok(row),
        None => {
            let fresh = get_deliverable_tx(&mut *conn, tenant, id)
                .await?
                .ok_or(DeliverableStoreError::NotFound)?;
            Err(DeliverableStoreError::VersionMismatch {
                current: crate::version_of(fresh.version),
            })
        }
    }
}

/// Delete a deliverable at the caller's version.
pub async fn delete_deliverable_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected: Version,
) -> Result<(), DeliverableStoreError> {
    let current = get_deliverable_tx(&mut *conn, tenant, id)
        .await?
        .ok_or(DeliverableStoreError::NotFound)?;
    let current_version = crate::version_of(current.version);
    if current_version != expected {
        return Err(DeliverableStoreError::VersionMismatch {
            current: current_version,
        });
    }
    let expected_raw = i64::try_from(expected.get()).unwrap_or(i64::MAX);
    let deleted = sqlx::query(
        "DELETE FROM project_deliverable
          WHERE tenant_id = $1 AND id = $2 AND version = $3",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .bind(expected_raw)
    .execute(&mut *conn)
    .await?
    .rows_affected();
    if deleted == 0 {
        let fresh = get_deliverable_tx(&mut *conn, tenant, id)
            .await?
            .ok_or(DeliverableStoreError::NotFound)?;
        return Err(DeliverableStoreError::VersionMismatch {
            current: crate::version_of(fresh.version),
        });
    }
    Ok(())
}

/// Start a deliverable, moving its status to `started`.
pub async fn start_deliverable_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<DeliverableRecord, DeliverableStoreError> {
    let current = get_deliverable_tx(&mut *conn, tenant, id)
        .await?
        .ok_or(DeliverableStoreError::NotFound)?;
    if current.status == "started" {
        return Ok(current);
    }
    let sql = format!(
        "UPDATE project_deliverable
            SET status = 'started', version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2
          RETURNING {COLUMNS}"
    );
    let row: DeliverableRecord = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row)
}
