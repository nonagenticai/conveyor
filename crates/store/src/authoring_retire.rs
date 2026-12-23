#![forbid(unsafe_code)]
//! P2 (#3356, MECH.2.1/MECH.2.2) — retirement with in-use checks, a terminal archived state
//! and one-transaction secret teardown.
//!
//! This module is the store half of `authoring.retire`, `authoring.asset_get` and the toolkit
//! retirement path (`tools.retire` in `crates/actions/src/toolkits/usage.rs`).
//!
//! # Retirement semantics
//!
//! * **In use is refused, naming the referrer.** Retiring a row another live row still
//!   references returns [`AuthoringRetireError::InUse`] naming the referrer (`binding <id>`,
//!   `release <id>`, `asset <id>`); nothing is updated or deleted.
//! * **Terminal.** A second retirement (or an update of an archived asset) is
//!   [`AuthoringRetireError::Terminal`]; the migration 0244 trigger enforces the same on the
//!   row itself. A retired toolkit reads as `retired`; an archived authoring asset reads as
//!   `404` through [`asset_get_visible_tx`].
//! * **History is kept.** The row stays; status moves to `archived`/`retired` and
//!   `meta.retirement` records the reason, actor, time and the number of secrets deleted.
//! * **Secrets are torn down in the same transaction.** The caller's transaction deletes the
//!   secret rows and the retirement/metadata write commits or rolls back together; the invoke
//!   engine's `audit_event` bookkeeping commits in that same transaction.
//!
//! # Secret linkage (the concrete relation)
//!
//! An authoring asset owns secrets through TWO documented relations, both keyed by the
//! asset's id:
//!
//! 1. the `authoring_asset_secret (tenant_id, asset_id, secret_id)` link table created by
//!    migration 0244 — [`store_asset_secret_tx`] inserts the sealed secret (scope
//!    `authoring_asset:<id>`) and its link row atomically;
//! 2. the `secret.scope` convention `authoring_asset:<asset_id>`.
//!
//! Retirement selects the union of both and deletes those `secret` rows; the `secret_id` FK
//! cascades the link rows, and any leftover link row for the asset is removed in the same
//! transaction. Toolkit secrets follow the same scope convention (`toolkit:<id>`), and job
//! release / binding secrets (`job_release:<id>`, `job_binding:<id>`) are deleted by the
//! organisation store's retirement functions with the same one-transaction rule.
//!
//! # Toolkit in-use references
//!
//! A toolkit is in use when an enabled durable `tool_binding` names it (`job_binding_id` or
//! `capability_agent_id`; a run-scoped grant is a one-off and is disabled by retirement as
//! before) or a `published` `job_release` carries an anatomy grant whose `op` is
//! `<toolkit_key>.<operation>`.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use serde_json::Value;
use sqlx::{AssertSqlSafe, PgConnection};
use uuid::Uuid;

/// The `secret.scope` prefix an authoring asset's secrets carry.
pub const ASSET_SECRET_SCOPE_PREFIX: &str = "authoring_asset:";
/// The `secret.scope` prefix a toolkit's secrets carry.
pub const TOOLKIT_SECRET_SCOPE_PREFIX: &str = "toolkit:";

/// Why a retirement store operation was refused.
#[derive(Debug, thiserror::Error)]
pub enum AuthoringRetireError {
    /// No such row in this tenant.
    #[error("the {0} does not exist in this tenant")]
    NotFound(&'static str),
    /// Another row still references the target; the referrer is named.
    #[error("in_use: the {target} {id} is still referenced by {referrer}")]
    InUse {
        /// The target noun.
        target: &'static str,
        /// The target id.
        id: Uuid,
        /// The reference, e.g. `binding <uuid>` or `release <uuid>`.
        referrer: String,
    },
    /// The row is already retired/archived; retirement is terminal.
    #[error("invalid_state: the {target} {id} is {status}; retirement is terminal")]
    Terminal {
        /// The target noun.
        target: &'static str,
        /// The target id.
        id: Uuid,
        /// The stored terminal status.
        status: String,
    },
    /// The secret envelope failed (missing KEK, etc.).
    #[error(transparent)]
    Secret(#[from] crate::secret::SecretError),
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

/// The `scope` value that links a secret to an authoring asset by convention.
pub fn asset_secret_scope(asset_id: Uuid) -> String {
    format!("{ASSET_SECRET_SCOPE_PREFIX}{asset_id}")
}

/// The `scope` value that links a secret to a toolkit by convention.
pub fn toolkit_secret_scope(toolkit_id: Uuid) -> String {
    format!("{TOOLKIT_SECRET_SCOPE_PREFIX}{toolkit_id}")
}

const ASSET_COLUMNS: &str = "id, intake_id, kind, key, payload, depends_on, status, \
    review_approval_id, published_at, version, created_by, created_at, updated_at, meta, \
    archived_at";

/// One `authoring_asset` row as retirement and the visible get read it.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct AssetRow {
    /// The row id.
    pub id: Uuid,
    /// The intake the asset was drafted from.
    pub intake_id: Option<Uuid>,
    /// One of the §5.7 asset kinds.
    pub kind: String,
    /// The tenant's own identifier for the asset.
    pub key: String,
    /// The asset's content document.
    pub payload: Value,
    /// The asset ids this asset cites.
    #[sqlx(json)]
    pub depends_on: Vec<Uuid>,
    /// `draft | reviewed | rejected | published | archived`.
    pub status: String,
    /// The approval row that decided the review.
    pub review_approval_id: Option<Uuid>,
    /// When the row was published.
    pub published_at: Option<DateTime<Utc>>,
    /// The change counter.
    pub version: i64,
    /// Who drafted it.
    pub created_by: Uuid,
    /// Insert time.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
    /// Free metadata; retirement facts live under `retirement`.
    pub meta: Value,
    /// When the row was archived.
    pub archived_at: Option<DateTime<Utc>>,
}

/// The outcome of archiving one authoring asset.
pub struct RetiredAsset {
    /// The archived row.
    pub asset: AssetRow,
    /// How many secret rows were deleted in the retirement transaction.
    pub secrets_deleted: i64,
}

/// Seal a source secret and link it to an authoring asset in the caller's transaction.
///
/// This is the fixture- and caller-facing way to store source secrets: the secret carries
/// `scope = authoring_asset:<id>` and one `authoring_asset_secret` link row is written.
pub async fn store_asset_secret_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    asset_id: Uuid,
    name: &str,
    value: &[u8],
) -> Result<Uuid, AuthoringRetireError> {
    let present: Option<i32> = sqlx::query_scalar(
        "SELECT 1 FROM authoring_asset WHERE tenant_id = $1 AND id = $2 LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(asset_id)
    .fetch_optional(&mut *conn)
    .await?;
    if present.is_none() {
        return Err(AuthoringRetireError::NotFound("authoring asset"));
    }
    let scope = asset_secret_scope(asset_id);
    let secret = crate::secret::create_secret_tx(&mut *conn, tenant, name, value, &scope).await?;
    sqlx::query(
        "INSERT INTO authoring_asset_secret (tenant_id, asset_id, secret_id)
         VALUES ($1, $2, $3)
         ON CONFLICT (asset_id, secret_id) DO NOTHING",
    )
    .bind(tenant.as_uuid())
    .bind(asset_id)
    .bind(secret.id)
    .execute(&mut *conn)
    .await?;
    Ok(secret.id)
}

/// Read one authoring asset that is visible on get: an archived row reads as `None` (404).
pub async fn asset_get_visible_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<AssetRow>, AuthoringRetireError> {
    let sql = format!(
        "SELECT {ASSET_COLUMNS} FROM authoring_asset
          WHERE tenant_id = $1 AND id = $2 AND status <> 'archived'"
    );
    let row: Option<AssetRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}

/// The first live authoring asset that depends on `asset_id`, if any.
async fn asset_referrer_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    asset_id: Uuid,
) -> Result<Option<Uuid>, AuthoringRetireError> {
    let referrer: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM authoring_asset
          WHERE tenant_id = $1 AND id <> $2
            AND status NOT IN ('archived', 'rejected')
            AND depends_on ? $2::text
          ORDER BY created_at, id
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(asset_id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(referrer)
}

/// Archive one unreferenced authoring asset and tear down its owned secrets in this
/// transaction.
///
/// Refuses:
/// * `NotFound` when the id names no row in the tenant;
/// * `Terminal` when the row is already `archived`;
/// * `InUse` naming `asset <id>` when another live authoring asset depends on it.
///
/// The secret delete (linked rows plus `scope = authoring_asset:<id>`), the link cleanup and
/// the `archived` update are all in the caller's transaction.
pub async fn retire_asset_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    reason: Option<&str>,
    actor: Uuid,
) -> Result<RetiredAsset, AuthoringRetireError> {
    let lock_sql = format!(
        "SELECT {ASSET_COLUMNS} FROM authoring_asset
          WHERE tenant_id = $1 AND id = $2 FOR UPDATE"
    );
    let current: Option<AssetRow> = sqlx::query_as(AssertSqlSafe(lock_sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    let current = current.ok_or(AuthoringRetireError::NotFound("authoring asset"))?;
    if current.status == "archived" {
        return Err(AuthoringRetireError::Terminal {
            target: "authoring asset",
            id,
            status: current.status,
        });
    }
    if let Some(referrer) = asset_referrer_tx(&mut *conn, tenant, id).await? {
        return Err(AuthoringRetireError::InUse {
            target: "authoring asset",
            id,
            referrer: format!("asset {referrer}"),
        });
    }

    // One transaction tears down every stored source secret the asset owns: the link table
    // and the documented scope convention. The secret FK cascades the link rows.
    let scope = asset_secret_scope(id);
    let deleted: Vec<Uuid> = sqlx::query_scalar(
        "DELETE FROM secret
          WHERE tenant_id = $1
            AND (scope = $2
                 OR id IN (SELECT secret_id FROM authoring_asset_secret
                            WHERE tenant_id = $1 AND asset_id = $3))
          RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(&scope)
    .bind(id)
    .fetch_all(&mut *conn)
    .await?;
    sqlx::query("DELETE FROM authoring_asset_secret WHERE tenant_id = $1 AND asset_id = $2")
        .bind(tenant.as_uuid())
        .bind(id)
        .execute(&mut *conn)
        .await?;
    let secrets_deleted = i64::try_from(deleted.len()).unwrap_or(i64::MAX);

    let update_sql = format!(
        "UPDATE authoring_asset
            SET status = 'archived',
                archived_at = now(),
                meta = meta || jsonb_build_object('retirement', jsonb_build_object(
                    'reason', $3::text,
                    'retired_by', $4::text,
                    'retired_at', now(),
                    'secrets_deleted', $5::bigint)),
                version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND status <> 'archived'
          RETURNING {ASSET_COLUMNS}"
    );
    let asset: AssetRow = sqlx::query_as(AssertSqlSafe(update_sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(reason)
        .bind(actor.to_string())
        .bind(secrets_deleted)
        .fetch_one(&mut *conn)
        .await?;
    Ok(RetiredAsset {
        asset,
        secrets_deleted,
    })
}

// ── toolkit retirement ────────────────────────────────────────────────────────────────────

/// The first live referrer of a toolkit, if any.
///
/// * an enabled durable `tool_binding` (`job_binding_id` or `capability_agent_id` set) names
///   the toolkit → `binding <tool_binding.id>`;
/// * a `published` `job_release` carries an anatomy grant `<toolkit_key>.<op>` →
///   `release <job_release.id>`.
///
/// Run-scoped `tool_binding` rows are deliberately not referrers: they are one-off grants and
/// retirement disables them as before.
pub async fn toolkit_referrer_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    toolkit_id: Uuid,
    toolkit_key: &str,
) -> Result<Option<String>, AuthoringRetireError> {
    let binding: Option<Uuid> = sqlx::query_scalar(
        "SELECT b.id FROM tool_binding b
          WHERE b.tenant_id = $1 AND b.toolkit_id = $2 AND b.enabled
            AND (b.job_binding_id IS NOT NULL OR b.capability_agent_id IS NOT NULL)
          ORDER BY b.created_at, b.id
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(toolkit_id)
    .fetch_optional(&mut *conn)
    .await?;
    if let Some(binding_id) = binding {
        return Ok(Some(format!("binding {binding_id}")));
    }
    let pattern = format!("{toolkit_key}.%");
    let release: Option<Uuid> = sqlx::query_scalar(
        "SELECT r.id FROM job_release r
          WHERE r.tenant_id = $1 AND r.status = 'published'
            AND EXISTS (
                SELECT 1
                  FROM jsonb_array_elements(
                           COALESCE(r.release_snapshot->'anatomy'->'grants', '[]'::jsonb)
                       ) AS g
                 WHERE (g->>'op') LIKE $2
            )
          ORDER BY r.created_at, r.id
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(&pattern)
    .fetch_optional(&mut *conn)
    .await?;
    if let Some(release_id) = release {
        return Ok(Some(format!("release {release_id}")));
    }
    Ok(None)
}

/// The outcome of retiring one toolkit version.
pub struct RetiredToolkit {
    /// The toolkit key.
    pub key: String,
    /// The semantic toolkit version.
    pub toolkit_version: i64,
    /// Always `retired` on success.
    pub status: String,
    /// How many remaining (run-scoped) bindings this retirement disabled.
    pub bindings_disabled: u64,
    /// How many toolkit-scoped secrets were removed in the same transaction.
    pub secrets_deleted: i64,
}

/// Retire one toolkit version: refuse a live referrer, tear down scoped secrets, disable its
/// remaining run-scoped bindings and record `meta.retirement` — all in this transaction.
pub async fn retire_toolkit_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    toolkit_id: Uuid,
    retired_by: Uuid,
    decision_ref: Uuid,
) -> Result<RetiredToolkit, AuthoringRetireError> {
    let row: Option<(String, i64, String)> = sqlx::query_as(
        "SELECT key, toolkit_version, status FROM toolkit
          WHERE tenant_id = $1 AND id = $2 FOR UPDATE",
    )
    .bind(tenant.as_uuid())
    .bind(toolkit_id)
    .fetch_optional(&mut *conn)
    .await?;
    let (key, toolkit_version, status) = row.ok_or(AuthoringRetireError::NotFound("toolkit"))?;
    if status == "retired" || status != "draft" && status != "published" {
        return Err(AuthoringRetireError::Terminal {
            target: "toolkit",
            id: toolkit_id,
            status,
        });
    }
    if let Some(referrer) = toolkit_referrer_tx(&mut *conn, tenant, toolkit_id, &key).await? {
        return Err(AuthoringRetireError::InUse {
            target: "toolkit",
            id: toolkit_id,
            referrer,
        });
    }

    let scope = toolkit_secret_scope(toolkit_id);
    let deleted: Vec<Uuid> =
        sqlx::query_scalar("DELETE FROM secret WHERE tenant_id = $1 AND scope = $2 RETURNING id")
            .bind(tenant.as_uuid())
            .bind(&scope)
            .fetch_all(&mut *conn)
            .await?;
    let secrets_deleted = i64::try_from(deleted.len()).unwrap_or(i64::MAX);

    let bindings_disabled = sqlx::query(
        "UPDATE tool_binding
            SET enabled = false,
                meta = meta || jsonb_build_object('retired_by', $3::text),
                version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND toolkit_id = $2 AND enabled",
    )
    .bind(tenant.as_uuid())
    .bind(toolkit_id)
    .bind(retired_by.to_string())
    .execute(&mut *conn)
    .await?
    .rows_affected();

    sqlx::query(
        "UPDATE toolkit
            SET status = 'retired',
                meta = meta || jsonb_build_object('retirement', jsonb_build_object(
                    'retired_at', now(),
                    'retired_by', $3::text,
                    'decision_ref', $4::text,
                    'secrets_deleted', $5::bigint)),
                version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(toolkit_id)
    .bind(retired_by.to_string())
    .bind(decision_ref.to_string())
    .bind(secrets_deleted)
    .execute(&mut *conn)
    .await?;

    Ok(RetiredToolkit {
        key,
        toolkit_version,
        status: "retired".to_owned(),
        bindings_disabled,
        secrets_deleted,
    })
}
