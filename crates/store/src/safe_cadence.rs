//! The SAFe PI commitment half (#1595 P4; SPEC_V2 §8.2 D79, proposed).
//!
//! A **PI objective** is a per-team commitment with planned and actual business value; a
//! **PI risk** carries its ROAM disposition; a **confidence vote** is one per team per PI.
//! Every row hangs off a `programme_cadence` of kind `pi`, and every team it names must be a
//! member of that PI's tranche (the ART).
//!
//! Every query is a `_tx` function on the caller's scoped connection, and every id is resolved
//! **in the caller's tenant before the write** (CONTRACT §2). The module writes no event: the
//! action layer appends the one `portfolio.changed` row per mutation in the same transaction.
//! The migration's `pi_commitment_team_in_tranche` trigger is the raw-writer backstop; the
//! store pre-checks so the caller gets a field-named `422` instead of a `23514`.

use chrono::{DateTime, NaiveDate, Utc};
use conveyor_domain::{TenantId, Version};
use serde_json::Value;
use sqlx::{AssertSqlSafe, PgConnection};
use uuid::Uuid;

use crate::version_of;

/// Why a PI-commitment read/write failed.
#[derive(Debug, thiserror::Error)]
pub enum SafeCadenceStoreError {
    /// No such row in this tenant.
    #[error("the {0} does not exist in this tenant")]
    NotFound(&'static str),
    /// The row moved; the caller's `If-Match` precondition is stale.
    #[error("the row is at version {current}, not the expected version")]
    VersionMismatch {
        /// The version the row holds now.
        current: Version,
    },
    /// The cadence is not a PI, so it carries no commitment half.
    #[error("cadence {cadence} is {kind:?}, not a PI")]
    CadenceNotPi {
        /// The cadence the caller named.
        cadence: Uuid,
        /// Its kind.
        kind: String,
    },
    /// The PI has no tranche, so there is no ART whose teams can be checked.
    #[error("PI cadence {cadence} has no tranche")]
    CadenceHasNoTranche {
        /// The cadence the caller named.
        cadence: Uuid,
    },
    /// The tranche is not a tranche of the cadence's programme.
    #[error("tranche {tranche} is not a tranche of programme {programme}")]
    TrancheOutsideProgramme {
        /// The tranche the caller named.
        tranche: Uuid,
        /// The cadence's programme.
        programme: Uuid,
    },
    /// The team is not a member of the PI's tranche.
    #[error("team {team} is not a member of tranche {tranche}")]
    TeamNotInTranche {
        /// The team the caller named.
        team: Uuid,
        /// The PI's tranche (the ART).
        tranche: Uuid,
    },
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

/// The cadence a commitment belongs to, resolved as a PI with its ART.
#[derive(Clone, Copy, Debug)]
pub struct PiCadence {
    /// The cadence id.
    pub id: Uuid,
    /// The programme that owns the cadence.
    pub programme_id: Uuid,
    /// The tranche (the ART) the PI is timeboxed inside.
    pub tranche_id: Uuid,
}

/// Resolve a cadence as a PI that carries a tranche, or refuse with the field to fix.
pub async fn ensure_pi_cadence_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    cadence_id: Uuid,
) -> Result<PiCadence, SafeCadenceStoreError> {
    let row: Option<(Uuid, String, Option<Uuid>, Uuid)> = sqlx::query_as(
        "SELECT id, kind, tranche_id, programme_id FROM programme_cadence
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(cadence_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((id, kind, tranche_id, programme_id)) = row else {
        return Err(SafeCadenceStoreError::NotFound("PI cadence"));
    };
    if kind != "pi" {
        return Err(SafeCadenceStoreError::CadenceNotPi { cadence: id, kind });
    }
    let Some(tranche_id) = tranche_id else {
        return Err(SafeCadenceStoreError::CadenceHasNoTranche { cadence: id });
    };
    Ok(PiCadence {
        id,
        programme_id,
        tranche_id,
    })
}

/// Resolve a tranche as one of the programme's ART rows.
pub async fn ensure_tranche_in_programme_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    programme_id: Uuid,
    tranche_id: Uuid,
) -> Result<(), SafeCadenceStoreError> {
    let present: bool = sqlx::query_scalar(
        "SELECT EXISTS (
            SELECT 1 FROM programme_tranche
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
        Err(SafeCadenceStoreError::TrancheOutsideProgramme {
            tranche: tranche_id,
            programme: programme_id,
        })
    }
}

/// Require the team to have joined the PI's tranche.
pub async fn ensure_team_in_tranche_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    tranche_id: Uuid,
    team_id: Uuid,
) -> Result<(), SafeCadenceStoreError> {
    let present: bool = sqlx::query_scalar(
        "SELECT EXISTS (
            SELECT 1 FROM tranche_team
             WHERE tenant_id = $1 AND tranche_id = $2 AND team_id = $3)",
    )
    .bind(tenant.as_uuid())
    .bind(tranche_id)
    .bind(team_id)
    .fetch_one(&mut *conn)
    .await?;
    if present {
        Ok(())
    } else {
        Err(SafeCadenceStoreError::TeamNotInTranche {
            team: team_id,
            tranche: tranche_id,
        })
    }
}

// ── PI objectives ───────────────────────────────────────────────────────────────────────

/// A PI objective as the `pi_objectives.*` actions return it.
#[derive(Clone, Debug, PartialEq)]
pub struct PiObjectiveRecord {
    /// The row id.
    pub id: Uuid,
    /// The PI cadence it commits inside.
    pub cadence_id: Uuid,
    /// The committing team.
    pub team_id: Uuid,
    /// The key, unique per team per PI.
    pub key: String,
    /// The objective in outcome form.
    pub name: String,
    /// Planned business value.
    pub planned_value: i32,
    /// Actual business value, recorded at the close.
    pub actual_value: Option<i32>,
    /// `planned | committed | stretch | done | cancelled`.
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

/// A PI objective to create.
#[derive(Clone, Debug)]
pub struct NewPiObjectiveRow {
    /// The PI cadence.
    pub cadence_id: Uuid,
    /// The committing team.
    pub team_id: Uuid,
    /// The key, unique per team per PI.
    pub key: String,
    /// The objective in outcome form.
    pub name: String,
    /// Planned business value.
    pub planned_value: i32,
    /// Actual business value, when already known.
    pub actual_value: Option<i32>,
    /// The initial status; `planned` when absent.
    pub status: Option<String>,
    /// Free metadata; `{}` when absent.
    pub meta: Value,
}

/// The editable fields of a PI objective. `None` leaves the column unchanged; `key`,
/// `cadence_id` and `team_id` are identity.
#[derive(Clone, Debug, Default)]
pub struct PiObjectivePatch {
    /// The new name.
    pub name: Option<String>,
    /// The new planned value.
    pub planned_value: Option<i32>,
    /// The new actual value.
    pub actual_value: Option<i32>,
    /// The new status.
    pub status: Option<String>,
    /// The new metadata.
    pub meta: Option<Value>,
}

#[derive(Debug, sqlx::FromRow)]
struct PiObjectiveRow {
    id: Uuid,
    cadence_id: Uuid,
    team_id: Uuid,
    key: String,
    name: String,
    planned_value: i32,
    actual_value: Option<i32>,
    status: String,
    meta: Value,
    version: i64,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<PiObjectiveRow> for PiObjectiveRecord {
    fn from(row: PiObjectiveRow) -> Self {
        Self {
            id: row.id,
            cadence_id: row.cadence_id,
            team_id: row.team_id,
            key: row.key,
            name: row.name,
            planned_value: row.planned_value,
            actual_value: row.actual_value,
            status: row.status,
            meta: row.meta,
            version: version_of(row.version),
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

const PI_OBJECTIVE_COLUMNS: &str = "id, cadence_id, team_id, key, name, planned_value, \
     actual_value, status, meta, version, created_at, updated_at";

/// Insert a PI objective inside the caller's transaction.
pub async fn create_pi_objective_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewPiObjectiveRow,
) -> Result<PiObjectiveRecord, SafeCadenceStoreError> {
    let pi = ensure_pi_cadence_tx(conn, tenant, input.cadence_id).await?;
    ensure_team_in_tranche_tx(conn, tenant, pi.tranche_id, input.team_id).await?;
    let sql = format!(
        "INSERT INTO pi_objective
            (tenant_id, cadence_id, team_id, key, name, planned_value, actual_value, status, meta)
         VALUES ($1, $2, $3, $4, $5, $6, $7, coalesce($8, 'planned'), $9)
         RETURNING {PI_OBJECTIVE_COLUMNS}"
    );
    let row: PiObjectiveRow = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.cadence_id)
        .bind(input.team_id)
        .bind(&input.key)
        .bind(&input.name)
        .bind(input.planned_value)
        .bind(input.actual_value)
        .bind(&input.status)
        .bind(&input.meta)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row.into())
}

/// Read one PI objective inside the caller's tenant; another tenant's id is `None`.
pub async fn get_pi_objective_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<PiObjectiveRecord>, SafeCadenceStoreError> {
    let sql =
        format!("SELECT {PI_OBJECTIVE_COLUMNS} FROM pi_objective WHERE tenant_id = $1 AND id = $2");
    let row: Option<PiObjectiveRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row.map(Into::into))
}

/// Every objective of one PI, optionally narrowed to one team.
pub async fn list_pi_objectives_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    cadence_id: Uuid,
    team_id: Option<Uuid>,
) -> Result<Vec<PiObjectiveRecord>, SafeCadenceStoreError> {
    let sql = format!(
        "SELECT {PI_OBJECTIVE_COLUMNS} FROM pi_objective
          WHERE tenant_id = $1 AND cadence_id = $2
            AND ($3::uuid IS NULL OR team_id = $3)
          ORDER BY team_id, key, id"
    );
    let rows: Vec<PiObjectiveRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(cadence_id)
        .bind(team_id)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

/// Apply an edit guarded by `expected_version`, or write nothing.
pub async fn update_pi_objective_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: Version,
    patch: &PiObjectivePatch,
) -> Result<PiObjectiveRecord, SafeCadenceStoreError> {
    let sql = format!(
        "SELECT {PI_OBJECTIVE_COLUMNS} FROM pi_objective
          WHERE tenant_id = $1 AND id = $2 FOR UPDATE"
    );
    let row: Option<PiObjectiveRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    let current: PiObjectiveRecord = row
        .ok_or(SafeCadenceStoreError::NotFound("PI objective"))?
        .into();
    if current.version != expected_version {
        return Err(SafeCadenceStoreError::VersionMismatch {
            current: current.version,
        });
    }
    let sql = format!(
        "UPDATE pi_objective SET
            name = COALESCE($3, name),
            planned_value = COALESCE($4, planned_value),
            actual_value = COALESCE($5, actual_value),
            status = COALESCE($6, status),
            meta = COALESCE($7, meta),
            version = version + 1,
            updated_at = now()
          WHERE tenant_id = $1 AND id = $2
         RETURNING {PI_OBJECTIVE_COLUMNS}"
    );
    let row: Option<PiObjectiveRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(patch.name.as_deref())
        .bind(patch.planned_value)
        .bind(patch.actual_value)
        .bind(patch.status.as_deref())
        .bind(patch.meta.as_ref())
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row
        .ok_or(SafeCadenceStoreError::NotFound("PI objective"))?
        .into())
}

// ── PI risks ───────────────────────────────────────────────────────────────────────────

/// A PI risk as the `pi_risks.*` actions return it.
#[derive(Clone, Debug, PartialEq)]
pub struct PiRiskRecord {
    /// The row id.
    pub id: Uuid,
    /// The PI cadence it belongs to.
    pub cadence_id: Uuid,
    /// The team that owns it, when one is named.
    pub team_id: Option<Uuid>,
    /// The key, unique per PI.
    pub key: String,
    /// What could go wrong.
    pub description: String,
    /// `resolved | owned | accepted | mitigated`.
    pub roam: String,
    /// The person who owns it, when one is named.
    pub owner_user_id: Option<Uuid>,
    /// The mitigation, when one is written.
    pub mitigation: String,
    /// Free metadata, read and written whole.
    pub meta: Value,
    /// The optimistic-concurrency version (`ETag`).
    pub version: Version,
    /// When the row was created.
    pub created_at: DateTime<Utc>,
    /// When the row last changed.
    pub updated_at: DateTime<Utc>,
}

/// A PI risk to create.
#[derive(Clone, Debug)]
pub struct NewPiRiskRow {
    /// The PI cadence.
    pub cadence_id: Uuid,
    /// The owning team, when named.
    pub team_id: Option<Uuid>,
    /// The key, unique per PI.
    pub key: String,
    /// What could go wrong.
    pub description: String,
    /// The ROAM disposition.
    pub roam: String,
    /// The person who owns it, when named.
    pub owner_user_id: Option<Uuid>,
    /// The mitigation.
    pub mitigation: String,
    /// Free metadata; `{}` when absent.
    pub meta: Value,
}

/// The editable fields of a PI risk. `None` leaves the column unchanged; `key` and
/// `cadence_id` are identity.
#[derive(Clone, Debug, Default)]
pub struct PiRiskPatch {
    /// The new owning team.
    pub team_id: Option<Uuid>,
    /// The new description.
    pub description: Option<String>,
    /// The new ROAM disposition.
    pub roam: Option<String>,
    /// The new owner.
    pub owner_user_id: Option<Uuid>,
    /// The new mitigation.
    pub mitigation: Option<String>,
    /// The new metadata.
    pub meta: Option<Value>,
}

#[derive(Debug, sqlx::FromRow)]
struct PiRiskRow {
    id: Uuid,
    cadence_id: Uuid,
    team_id: Option<Uuid>,
    key: String,
    description: String,
    roam: String,
    owner_user_id: Option<Uuid>,
    mitigation: String,
    meta: Value,
    version: i64,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<PiRiskRow> for PiRiskRecord {
    fn from(row: PiRiskRow) -> Self {
        Self {
            id: row.id,
            cadence_id: row.cadence_id,
            team_id: row.team_id,
            key: row.key,
            description: row.description,
            roam: row.roam,
            owner_user_id: row.owner_user_id,
            mitigation: row.mitigation,
            meta: row.meta,
            version: version_of(row.version),
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

const PI_RISK_COLUMNS: &str = "id, cadence_id, team_id, key, description, roam, \
     owner_user_id, mitigation, meta, version, created_at, updated_at";

/// Insert a PI risk inside the caller's transaction.
pub async fn create_pi_risk_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewPiRiskRow,
) -> Result<PiRiskRecord, SafeCadenceStoreError> {
    let pi = ensure_pi_cadence_tx(conn, tenant, input.cadence_id).await?;
    if let Some(team_id) = input.team_id {
        ensure_team_in_tranche_tx(conn, tenant, pi.tranche_id, team_id).await?;
    }
    let sql = format!(
        "INSERT INTO pi_risk
            (tenant_id, cadence_id, team_id, key, description, roam, owner_user_id,
             mitigation, meta)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
         RETURNING {PI_RISK_COLUMNS}"
    );
    let row: PiRiskRow = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.cadence_id)
        .bind(input.team_id)
        .bind(&input.key)
        .bind(&input.description)
        .bind(&input.roam)
        .bind(input.owner_user_id)
        .bind(&input.mitigation)
        .bind(&input.meta)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row.into())
}

/// Read one PI risk inside the caller's tenant.
pub async fn get_pi_risk_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<PiRiskRecord>, SafeCadenceStoreError> {
    let sql = format!("SELECT {PI_RISK_COLUMNS} FROM pi_risk WHERE tenant_id = $1 AND id = $2");
    let row: Option<PiRiskRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row.map(Into::into))
}

/// Every risk of one PI, optionally narrowed to one team.
pub async fn list_pi_risks_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    cadence_id: Uuid,
    team_id: Option<Uuid>,
) -> Result<Vec<PiRiskRecord>, SafeCadenceStoreError> {
    let sql = format!(
        "SELECT {PI_RISK_COLUMNS} FROM pi_risk
          WHERE tenant_id = $1 AND cadence_id = $2
            AND ($3::uuid IS NULL OR team_id = $3)
          ORDER BY key, id"
    );
    let rows: Vec<PiRiskRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(cadence_id)
        .bind(team_id)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

/// Apply an edit guarded by `expected_version`, or write nothing.
pub async fn update_pi_risk_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: Version,
    patch: &PiRiskPatch,
) -> Result<PiRiskRecord, SafeCadenceStoreError> {
    let sql = format!(
        "SELECT {PI_RISK_COLUMNS} FROM pi_risk WHERE tenant_id = $1 AND id = $2 FOR UPDATE"
    );
    let row: Option<PiRiskRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    let current: PiRiskRecord = row
        .ok_or(SafeCadenceStoreError::NotFound("PI risk"))?
        .into();
    if current.version != expected_version {
        return Err(SafeCadenceStoreError::VersionMismatch {
            current: current.version,
        });
    }
    if let Some(team_id) = patch.team_id {
        let pi = ensure_pi_cadence_tx(conn, tenant, current.cadence_id).await?;
        ensure_team_in_tranche_tx(conn, tenant, pi.tranche_id, team_id).await?;
    }
    let sql = format!(
        "UPDATE pi_risk SET
            team_id = COALESCE($3::uuid, team_id),
            description = COALESCE($4, description),
            roam = COALESCE($5, roam),
            owner_user_id = COALESCE($6::uuid, owner_user_id),
            mitigation = COALESCE($7, mitigation),
            meta = COALESCE($8, meta),
            version = version + 1,
            updated_at = now()
          WHERE tenant_id = $1 AND id = $2
         RETURNING {PI_RISK_COLUMNS}"
    );
    let row: Option<PiRiskRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(patch.team_id)
        .bind(patch.description.as_deref())
        .bind(patch.roam.as_deref())
        .bind(patch.owner_user_id)
        .bind(patch.mitigation.as_deref())
        .bind(patch.meta.as_ref())
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row
        .ok_or(SafeCadenceStoreError::NotFound("PI risk"))?
        .into())
}

// ── PI confidence votes ────────────────────────────────────────────────────────────────

/// A confidence vote as the `pi_confidence_votes.*` actions return it.
#[derive(Clone, Debug, PartialEq)]
pub struct PiConfidenceVoteRecord {
    /// The row id.
    pub id: Uuid,
    /// The PI cadence it votes on.
    pub cadence_id: Uuid,
    /// The voting team.
    pub team_id: Uuid,
    /// 1–5.
    pub vote: i16,
    /// Free metadata, read and written whole.
    pub meta: Value,
    /// The optimistic-concurrency version (`ETag`).
    pub version: Version,
    /// When the row was created.
    pub created_at: DateTime<Utc>,
    /// When the row last changed.
    pub updated_at: DateTime<Utc>,
}

/// A confidence vote to cast (or re-cast).
#[derive(Clone, Debug)]
pub struct NewPiConfidenceVote {
    /// The PI cadence.
    pub cadence_id: Uuid,
    /// The voting team.
    pub team_id: Uuid,
    /// 1–5.
    pub vote: i16,
    /// Free metadata; `{}` when absent.
    pub meta: Value,
}

#[derive(Debug, sqlx::FromRow)]
struct PiConfidenceVoteRow {
    id: Uuid,
    cadence_id: Uuid,
    team_id: Uuid,
    vote: i16,
    meta: Value,
    version: i64,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<PiConfidenceVoteRow> for PiConfidenceVoteRecord {
    fn from(row: PiConfidenceVoteRow) -> Self {
        Self {
            id: row.id,
            cadence_id: row.cadence_id,
            team_id: row.team_id,
            vote: row.vote,
            meta: row.meta,
            version: version_of(row.version),
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

const PI_CONFIDENCE_VOTE_COLUMNS: &str = "id, cadence_id, team_id, vote, meta, version, \
     created_at, updated_at";

/// Cast (or re-cast) one team's confidence vote for one PI.
pub async fn cast_pi_confidence_vote_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewPiConfidenceVote,
) -> Result<PiConfidenceVoteRecord, SafeCadenceStoreError> {
    let pi = ensure_pi_cadence_tx(conn, tenant, input.cadence_id).await?;
    ensure_team_in_tranche_tx(conn, tenant, pi.tranche_id, input.team_id).await?;
    let sql = format!(
        "INSERT INTO pi_confidence_vote (tenant_id, cadence_id, team_id, vote, meta)
         VALUES ($1, $2, $3, $4, $5)
         ON CONFLICT (tenant_id, cadence_id, team_id) DO UPDATE
            SET vote = excluded.vote,
                meta = excluded.meta,
                version = pi_confidence_vote.version + 1,
                updated_at = now()
         RETURNING {PI_CONFIDENCE_VOTE_COLUMNS}"
    );
    let row: PiConfidenceVoteRow = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.cadence_id)
        .bind(input.team_id)
        .bind(input.vote)
        .bind(&input.meta)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row.into())
}

/// Every vote of one PI, optionally narrowed to one team.
pub async fn list_pi_confidence_votes_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    cadence_id: Uuid,
    team_id: Option<Uuid>,
) -> Result<Vec<PiConfidenceVoteRecord>, SafeCadenceStoreError> {
    let sql = format!(
        "SELECT {PI_CONFIDENCE_VOTE_COLUMNS} FROM pi_confidence_vote
          WHERE tenant_id = $1 AND cadence_id = $2
            AND ($3::uuid IS NULL OR team_id = $3)
          ORDER BY team_id, id"
    );
    let rows: Vec<PiConfidenceVoteRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(cadence_id)
        .bind(team_id)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

// ── PI backlog read ─────────────────────────────────────────────────────────────────────

/// One row of a PI's planning backlog: the node's identity, its project and its four typed
/// WSJF inputs. The score is not carried — it is computed in the read's ordering (D-T1-4).
#[derive(Clone, Debug, PartialEq, Eq, sqlx::FromRow)]
pub struct PiBacklogRow {
    /// The `wbs_node` id.
    pub id: Uuid,
    /// The one project the row belongs to.
    pub project_id: Uuid,
    /// The node title.
    pub title: String,
    /// WSJF business value.
    pub business_value: i32,
    /// WSJF time criticality.
    pub time_criticality: i32,
    /// WSJF risk reduction / opportunity enablement.
    pub risk_reduction: i32,
    /// WSJF job size.
    pub job_size: i32,
}

/// Read the planning backlog of **one** project for a `kind='pi'` cadence.
///
/// The PI backlog is one project's WBS (v1-p82-5): the named project's open, un-carded
/// `deliverable` rows, highest WSJF first. A sibling project's rows — even one in the same
/// programme — are never returned, so PI planning reads the planned project and only it. The
/// score is computed in the ordering and never stored (D-T1-4); `job_size` is positive by the
/// table's CHECK, so the division cannot be undefined.
pub async fn read_pi_backlog_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    cadence_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<PiBacklogRow>, SafeCadenceStoreError> {
    let kind: Option<String> =
        sqlx::query_scalar("SELECT kind FROM programme_cadence WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(cadence_id)
            .fetch_optional(&mut *conn)
            .await?;
    let Some(kind) = kind else {
        return Err(SafeCadenceStoreError::NotFound("PI cadence"));
    };
    if kind != "pi" {
        return Err(SafeCadenceStoreError::CadenceNotPi {
            cadence: cadence_id,
            kind,
        });
    }
    let rows: Vec<PiBacklogRow> = sqlx::query_as(
        "SELECT id, project_id, title, business_value, time_criticality, risk_reduction, job_size
           FROM wbs_node
          WHERE tenant_id = $1 AND project_id = $2 AND kind = 'deliverable'
            AND status = 'open' AND card_id IS NULL
          ORDER BY ((business_value + time_criticality + risk_reduction)::numeric / job_size) DESC,
                   position, id",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows)
}

/// The `(starts_on, ends_on)` window a cadence carries, when both are set.
///
/// The migration's CHECK enforces it inside the database; the action uses this to refuse a
/// caller-clearly-named field before the statement.
pub fn window_is_ordered(starts_on: Option<NaiveDate>, ends_on: Option<NaiveDate>) -> bool {
    match (starts_on, ends_on) {
        (Some(start), Some(end)) => end >= start,
        _ => true,
    }
}
