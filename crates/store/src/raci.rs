//! T20 U3: the RACI assignment surface (SPEC_V2 §4.7 D72;
//! `docs/plans/T20-org-charts-and-chain-of-command.md` §4, §8 U3; issue #1141).
//!
//! A RACI row names a **position**, never a user, on one subject of §4.7. This module owns the
//! rules the rows alone cannot express:
//!
//! - **exactly one `A` per subject** — the migration's partial unique index is the constraint; a
//!   second accountable is [`RaciStoreError::AccountableExists`], and the unique-index race maps
//!   to the same refusal;
//! - **at least one `R`** — an `R` is refused while its subject has no `A`
//!   ([`RaciStoreError::ResponsibleRequired`]). The plan's "R alone" is this state: the
//!   accountable is declared first, and the matrix reports whether the pair is complete.
//!   Revokes are free, so a subject can always be unstaffed; completeness is the matrix's read;
//! - **separation is between seats** ([`RaciStoreError::DualControl`]) — no seat may carry both
//!   letters, in any tenant; two different seats may share a holder only when the tenant has
//!   exactly one active human member (T20 U7, #1194). A vacant seat (NULL holder) never
//!   collides. For a project or work-package subject the project's
//!   `development_project.implementer_id` is the implicit `R` (D72: the implementer rule becomes
//!   the project-scoped instance), so the implementer cannot be assigned the accountable seat
//!   either — except in a one-human tenant, where the sole member may wear both seats.
//!
//! Every assignment takes a per-subject advisory lock first: the empty and the full matrix are
//! both legal, so two concurrent assignments must not each observe the other's absence. A revoke
//! is free and takes none. The matrix is a projection of these rows and of `position` — never a
//! second store.

use std::collections::BTreeSet;

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::positions::{PositionStoreError, position_get_tx};

/// Why a RACI read or write failed.
#[derive(Debug, thiserror::Error)]
pub enum RaciStoreError {
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    /// No such row in this tenant.
    #[error("the {0} does not exist in this tenant")]
    NotFound(&'static str),
    /// The caller named a kind or letter outside §4.7's surface.
    #[error("raci_invalid: {0}")]
    Invalid(&'static str),
    /// The subject already has its accountable (SPEC_V2 §4.7 D72: `409 accountable_exists`).
    #[error("accountable_exists: the subject already has an accountable")]
    AccountableExists,
    /// A responsible seat needs an accountable on its subject (`422 responsible_required`).
    #[error("responsible_required: a responsible seat needs an accountable on its subject")]
    ResponsibleRequired,
    /// One holder cannot be both accountable and responsible (`422 dual_control_same_holder`).
    #[error("dual_control_same_holder: one holder cannot be both accountable and responsible")]
    DualControl,
    /// The row moved underneath the caller.
    #[error("the assignment moved; the caller's version is stale")]
    VersionMismatch,
}

impl From<PositionStoreError> for RaciStoreError {
    fn from(error: PositionStoreError) -> Self {
        match error {
            PositionStoreError::Database(error) => RaciStoreError::Database(error),
            PositionStoreError::NotFound(what) => RaciStoreError::NotFound(what),
            other => {
                // A position refusal reached through this module is a caller error, not a RACI
                // rule; keep it typed so the action layer can still name it.
                tracing::warn!(?other, "unexpected position refusal in a RACI write");
                RaciStoreError::Invalid("the position refused the read")
            }
        }
    }
}

/// One RACI row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct RaciRow {
    /// Row id.
    pub id: Uuid,
    /// `capability | department | programme | project | work_package`.
    pub subject_kind: String,
    /// The subject row.
    pub subject_id: Uuid,
    /// `R | A | C | I`.
    pub letter: String,
    /// The seat that carries the letter.
    pub position_id: Uuid,
    /// Free metadata.
    pub meta: Value,
    /// Optimistic-concurrency version.
    pub version: i64,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

const RACI_COLUMNS: &str = "id, subject_kind, subject_id, letter, position_id, meta, version, \
                            created_at, updated_at";

/// The surface §4.7 names.
pub const SUBJECT_KINDS: [&str; 5] = [
    "capability",
    "department",
    "programme",
    "project",
    "work_package",
];

/// The four letters D72 assigns.
pub const LETTERS: [&str; 4] = ["R", "A", "C", "I"];

/// One assignment to record.
#[derive(Clone, Debug)]
pub struct NewRaci {
    /// `capability | department | programme | project | work_package`.
    pub subject_kind: String,
    /// The subject row.
    pub subject_id: Uuid,
    /// `R | A | C | I`.
    pub letter: String,
    /// The seat that carries the letter.
    pub position_id: Uuid,
    /// Free metadata.
    pub meta: Value,
}

/// One position column of the matrix.
#[derive(Clone, Debug)]
pub struct MatrixPosition {
    /// The seat.
    pub position_id: Uuid,
    /// The seat's title.
    pub title: String,
    /// The seat's holder; `None` = vacant.
    pub holder_user_id: Option<Uuid>,
}

/// One cell: the letters one position carries on one subject.
#[derive(Clone, Debug)]
pub struct MatrixCell {
    /// The seat.
    pub position_id: Uuid,
    /// The letter it carries.
    pub letter: String,
}

/// One matrix row: a subject and its letters.
#[derive(Clone, Debug)]
pub struct MatrixRow {
    /// The subject kind.
    pub subject_kind: String,
    /// The subject row.
    pub subject_id: Uuid,
    /// The letters on the subject.
    pub cells: Vec<MatrixCell>,
    /// Exactly one `A`, at least one `R`, and no holder carrying both.
    pub complete: bool,
}

/// The matrix read.
#[derive(Clone, Debug)]
pub struct RaciMatrix {
    /// True when the tenant has exactly one active human member: the sole-holder mode, in which
    /// two different seats may share a holder as the subject's `A` and `R` (T20 U7, #1194).
    pub sole_holder: bool,
    /// The position columns (the union of seats carrying letters).
    pub positions: Vec<MatrixPosition>,
    /// The subject rows.
    pub rows: Vec<MatrixRow>,
}

fn validate_kind(kind: &str) -> Result<(), RaciStoreError> {
    if SUBJECT_KINDS.contains(&kind) {
        Ok(())
    } else {
        Err(RaciStoreError::Invalid(
            "subject_kind must be one of capability, department, programme, project, work_package",
        ))
    }
}

fn validate_letter(letter: &str) -> Result<(), RaciStoreError> {
    if LETTERS.contains(&letter) {
        Ok(())
    } else {
        Err(RaciStoreError::Invalid("letter must be one of R, A, C, I"))
    }
}

/// The `meta` member that records the sole-holder exception (RQ-06, D77): the name the approval
/// decision uses in `via`. Only [`raci_assign_tx`] writes it; a caller's own value is dropped.
pub const SOLE_HOLDER_WAIVER: &str = "sole_holder_waiver";

/// The metadata an assignment stores: the caller's, with the exception recorded when it applied.
fn assignment_meta(meta: &Value, waived: bool) -> Value {
    let mut meta = meta.clone();
    if let Value::Object(fields) = &mut meta {
        fields.remove(SOLE_HOLDER_WAIVER);
    }
    if !waived {
        return meta;
    }
    let mut fields = match meta {
        Value::Object(fields) => fields,
        Value::Null => serde_json::Map::new(),
        other => serde_json::Map::from_iter([("value".to_owned(), other)]),
    };
    fields.insert(SOLE_HOLDER_WAIVER.to_owned(), Value::Bool(true));
    Value::Object(fields)
}

/// Assign one letter to one seat on one subject. When only the sole-holder rule permits the
/// assignment, the stored row says so ([`SOLE_HOLDER_WAIVER`]). A replay of the same cell returns the existing
/// row; `meta` is set by the first assignment and a replay does not rewrite it.
pub async fn raci_assign_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewRaci,
) -> Result<RaciRow, RaciStoreError> {
    validate_kind(&input.subject_kind)?;
    validate_letter(&input.letter)?;
    ensure_subject_tx(conn, tenant, &input.subject_kind, input.subject_id).await?;
    let position = position_get_tx(conn, tenant, input.position_id).await?;
    // Serialize the grid's transitions per subject: the empty and the full matrix are both legal,
    // so two concurrent assignments must not each observe the other's absence.
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1), hashtext($2))")
        .bind(tenant.as_uuid().to_string())
        .bind(format!("raci:{}:{}", input.subject_kind, input.subject_id))
        .execute(&mut *conn)
        .await?;

    // The sole-holder rule (T20 U7, #1194): the separation of duties is between seats. Only a
    // tenant with exactly one active human member may share a holder across two seats.
    let sole_holder = active_human_member_count_tx(conn, tenant).await? == 1;
    let mut waived = false;

    if input.letter == "A" {
        if let Some(existing) =
            accountable_tx(conn, tenant, &input.subject_kind, input.subject_id).await?
        {
            // The same seat re-assigning its own letter is the same cell (a replay); any other
            // seat is the second accountable.
            if existing.position_id != input.position_id {
                return Err(RaciStoreError::AccountableExists);
            }
        }
        // One seat is never both letters, in any tenant.
        if cell_tx(
            conn,
            tenant,
            &input.subject_kind,
            input.subject_id,
            input.position_id,
            "R",
        )
        .await?
        .is_some()
        {
            return Err(RaciStoreError::DualControl);
        }
        if let Some(holder) = position.holder_user_id {
            // Two different seats may share a holder only in a one-human tenant. The implementer
            // pin is the project-scoped `R`; the sole member is its exception too.
            let conflict = holder_carries_tx(
                conn,
                tenant,
                &input.subject_kind,
                input.subject_id,
                "R",
                holder,
            )
            .await?
                || subject_implementer_tx(conn, tenant, &input.subject_kind, input.subject_id)
                    .await?
                    == Some(holder);
            if conflict && !sole_holder {
                return Err(RaciStoreError::DualControl);
            }
            waived = conflict;
        }
    } else if input.letter == "R" {
        let accountable = accountable_tx(conn, tenant, &input.subject_kind, input.subject_id)
            .await?
            .ok_or(RaciStoreError::ResponsibleRequired)?;
        // One seat is never both letters, in any tenant.
        if accountable.position_id == input.position_id {
            return Err(RaciStoreError::DualControl);
        }
        let accountable_seat = position_get_tx(conn, tenant, accountable.position_id).await?;
        let conflict = position.holder_user_id.is_some()
            && position.holder_user_id == accountable_seat.holder_user_id;
        if conflict && !sole_holder {
            return Err(RaciStoreError::DualControl);
        }
        waived = conflict;
    }

    let sql = format!(
        "INSERT INTO raci_assignment
            (tenant_id, subject_kind, subject_id, letter, position_id, meta)
         VALUES ($1, $2, $3, $4, $5, $6)
         ON CONFLICT DO NOTHING
         RETURNING {RACI_COLUMNS}"
    );
    let inserted: Option<RaciRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(&input.subject_kind)
        .bind(input.subject_id)
        .bind(&input.letter)
        .bind(input.position_id)
        .bind(assignment_meta(&input.meta, waived))
        .fetch_optional(&mut *conn)
        .await?;
    if let Some(row) = inserted {
        return Ok(row);
    }
    // The insert conflicted. The same cell is a replay (return the row); anything else is the
    // accountable index refusing a second A under a race.
    if let Some(existing) = cell_tx(
        conn,
        tenant,
        &input.subject_kind,
        input.subject_id,
        input.position_id,
        &input.letter,
    )
    .await?
    {
        return Ok(existing);
    }
    Err(RaciStoreError::AccountableExists)
}

/// Remove one assignment. Revokes are free: a subject may be unstaffed, and the matrix reports
/// the resulting completeness.
pub async fn raci_revoke_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: i64,
) -> Result<(), RaciStoreError> {
    let sql = format!(
        "SELECT {RACI_COLUMNS} FROM raci_assignment WHERE tenant_id = $1 AND id = $2 FOR UPDATE"
    );
    let row: Option<RaciRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    let row = row.ok_or(RaciStoreError::NotFound("assignment"))?;
    if row.version != expected_version {
        return Err(RaciStoreError::VersionMismatch);
    }
    sqlx::query("DELETE FROM raci_assignment WHERE tenant_id = $1 AND id = $2")
        .bind(tenant.as_uuid())
        .bind(id)
        .execute(&mut *conn)
        .await?;
    Ok(())
}

/// Every assignment of the tenant, filtered.
pub async fn raci_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    subject_kind: Option<&str>,
    subject_id: Option<Uuid>,
    position_id: Option<Uuid>,
) -> Result<Vec<RaciRow>, RaciStoreError> {
    if subject_id.is_some() && subject_kind.is_none() {
        return Err(RaciStoreError::Invalid("subject_id requires subject_kind"));
    }
    if let Some(kind) = subject_kind {
        validate_kind(kind)?;
    }
    let sql = format!(
        "SELECT {RACI_COLUMNS} FROM raci_assignment
          WHERE tenant_id = $1
            AND ($2::text IS NULL OR subject_kind = $2)
            AND ($3::uuid IS NULL OR subject_id = $3)
            AND ($4::uuid IS NULL OR position_id = $4)
          ORDER BY created_at, id"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(subject_kind.map(str::to_owned))
        .bind(subject_id)
        .bind(position_id)
        .fetch_all(&mut *conn)
        .await?)
}

/// RACI assignments in a dashboard scope: one project with its work packages, a programme with
/// its projects and their work packages, or the whole tenant when both ids are absent. Subjects
/// with no project or programme column (capability, department) are omitted from a scoped view.
pub async fn raci_list_for_scope_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Option<Uuid>,
    programme_id: Option<Uuid>,
) -> Result<Vec<RaciRow>, RaciStoreError> {
    let sql = format!(
        "SELECT {RACI_COLUMNS} FROM raci_assignment r
          WHERE r.tenant_id = $1
            AND (
                ($2::uuid IS NULL AND $3::uuid IS NULL)
                OR ($2::uuid IS NOT NULL AND (
                    (r.subject_kind = 'project' AND r.subject_id = $2)
                    OR (r.subject_kind = 'work_package' AND r.subject_id IN (
                        SELECT w.id FROM wbs_node w
                         WHERE w.tenant_id = $1 AND w.project_id = $2
                           AND w.kind = 'work_package'))
                ))
                OR ($2::uuid IS NULL AND $3::uuid IS NOT NULL AND (
                    (r.subject_kind = 'programme' AND r.subject_id = $3)
                    OR (r.subject_kind = 'project' AND r.subject_id IN (
                        SELECT p.id FROM project p
                         WHERE p.tenant_id = $1 AND p.programme_id = $3))
                    OR (r.subject_kind = 'work_package' AND r.subject_id IN (
                        SELECT w.id FROM wbs_node w
                          JOIN project p
                            ON p.tenant_id = w.tenant_id AND p.id = w.project_id
                         WHERE w.tenant_id = $1 AND p.programme_id = $3
                           AND w.kind = 'work_package'))
                ))
            )
          ORDER BY r.created_at, r.id"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(project_id)
        .bind(programme_id)
        .fetch_all(&mut *conn)
        .await?)
}

/// The accountable row of one subject, if it has one. The benefit accountable-seat read
/// (`benefits.accountable_seat`, T20 U7) resolves the `A` through this.
pub async fn raci_accountable_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    subject_kind: &str,
    subject_id: Uuid,
) -> Result<Option<RaciRow>, RaciStoreError> {
    validate_kind(subject_kind)?;
    accountable_tx(conn, tenant, subject_kind, subject_id).await
}

/// The matrix for one subject — the subject plus its descendants that carry letters — or, with
/// no subject, every assigned subject of the tenant.
pub async fn raci_matrix_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    subject_kind: Option<&str>,
    subject_id: Option<Uuid>,
) -> Result<RaciMatrix, RaciStoreError> {
    if subject_id.is_some() && subject_kind.is_none() {
        return Err(RaciStoreError::Invalid("subject_id requires subject_kind"));
    }
    if let Some(kind) = subject_kind {
        validate_kind(kind)?;
    }
    let named = match (subject_kind, subject_id) {
        (Some(kind), Some(id)) => {
            ensure_subject_tx(conn, tenant, kind, id).await?;
            Some((kind.to_owned(), id))
        }
        _ => None,
    };

    let sole_holder = active_human_member_count_tx(conn, tenant).await? == 1;
    let rows = raci_list_tx(conn, tenant, None, None, None).await?;
    let carrying: BTreeSet<(String, Uuid)> = rows
        .iter()
        .map(|row| (row.subject_kind.clone(), row.subject_id))
        .collect();
    // The named matrix is the subject plus the descendants that carry letters — never a subject
    // outside it. The unscoped matrix is every assigned subject of the tenant.
    let subjects: BTreeSet<(String, Uuid)> = match &named {
        Some((kind, id)) => {
            let mut wanted = BTreeSet::from([(kind.clone(), *id)]);
            for descendant in descendants_tx(conn, tenant, kind, *id).await? {
                if carrying.contains(&descendant) {
                    wanted.insert(descendant);
                }
            }
            wanted
        }
        None => carrying,
    };

    // The columns are the seats on the rows this read returns, not every seat in the tenant.
    let visible: Vec<&RaciRow> = rows
        .iter()
        .filter(|row| subjects.contains(&(row.subject_kind.clone(), row.subject_id)))
        .collect();
    let position_ids: BTreeSet<Uuid> = visible.iter().map(|row| row.position_id).collect();
    let mut positions = Vec::new();
    for position_id in &position_ids {
        let seat = position_get_tx(conn, tenant, *position_id).await?;
        positions.push(MatrixPosition {
            position_id: seat.id,
            title: seat.title.clone(),
            holder_user_id: seat.holder_user_id,
        });
    }

    let mut matrix_rows = Vec::new();
    for subject in &subjects {
        let (kind, id) = subject;
        let cells: Vec<MatrixCell> = visible
            .iter()
            .filter(|row| row.subject_kind.as_str() == kind.as_str() && row.subject_id == *id)
            .map(|row| MatrixCell {
                position_id: row.position_id,
                letter: row.letter.clone(),
            })
            .collect();
        matrix_rows.push(MatrixRow {
            subject_kind: kind.clone(),
            subject_id: *id,
            complete: is_complete(&cells, &positions, sole_holder),
            cells,
        });
    }

    Ok(RaciMatrix {
        sole_holder,
        positions,
        rows: matrix_rows,
    })
}

/// D72's grid, as the matrix reports it: exactly one `A`, at least one `R`, and the two letters
/// on different seats. In a multi-human tenant their holders must also differ; in a one-human
/// tenant they may share the sole holder across two seats (T20 U7, #1194).
fn is_complete(cells: &[MatrixCell], positions: &[MatrixPosition], sole_holder: bool) -> bool {
    let accountable: Vec<&MatrixCell> = cells.iter().filter(|cell| cell.letter == "A").collect();
    let responsible: Vec<&MatrixCell> = cells.iter().filter(|cell| cell.letter == "R").collect();
    if accountable.len() != 1 || responsible.is_empty() {
        return false;
    }
    let accountable_seat = accountable[0].position_id;
    // One seat as both letters is never complete, whatever the tenant's size.
    if responsible
        .iter()
        .any(|cell| cell.position_id == accountable_seat)
    {
        return false;
    }
    if sole_holder {
        return true;
    }
    let holder_of = |position_id: Uuid| {
        positions
            .iter()
            .find(|position| position.position_id == position_id)
            .and_then(|position| position.holder_user_id)
    };
    let Some(accountable_holder) = holder_of(accountable_seat) else {
        return true;
    };
    !responsible
        .iter()
        .filter_map(|cell| holder_of(cell.position_id))
        .any(|holder| holder == accountable_holder)
}

/// The subject rows a scoped matrix expands to, beyond the subject itself.
async fn descendants_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    kind: &str,
    id: Uuid,
) -> Result<Vec<(String, Uuid)>, RaciStoreError> {
    let mut descendants = Vec::new();
    match kind {
        "programme" => {
            let projects: Vec<Uuid> = sqlx::query_scalar(
                "SELECT id FROM project WHERE tenant_id = $1 AND programme_id = $2",
            )
            .bind(tenant.as_uuid())
            .bind(id)
            .fetch_all(&mut *conn)
            .await?;
            for project_id in projects {
                descendants.push(("project".to_owned(), project_id));
                let packages: Vec<Uuid> = sqlx::query_scalar(
                    "SELECT id FROM wbs_node
                      WHERE tenant_id = $1 AND project_id = $2 AND kind = 'work_package'",
                )
                .bind(tenant.as_uuid())
                .bind(project_id)
                .fetch_all(&mut *conn)
                .await?;
                for package_id in packages {
                    descendants.push(("work_package".to_owned(), package_id));
                }
            }
        }
        "project" => {
            let packages: Vec<Uuid> = sqlx::query_scalar(
                "SELECT id FROM wbs_node
                  WHERE tenant_id = $1 AND project_id = $2 AND kind = 'work_package'",
            )
            .bind(tenant.as_uuid())
            .bind(id)
            .fetch_all(&mut *conn)
            .await?;
            for package_id in packages {
                descendants.push(("work_package".to_owned(), package_id));
            }
        }
        _ => {}
    }
    Ok(descendants)
}

/// How many active human members the tenant has. The sole-holder rule's one predicate: exactly
/// one such member may wear two seats as a subject's `A` and `R` (T20 U7, #1194). Derived from
/// `membership ⋈ app_user(kind='human', status='active')` — never a second table.
async fn active_human_member_count_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT count(*)
           FROM membership m
           JOIN app_user u ON u.id = m.user_id
          WHERE m.tenant_id = $1 AND u.kind = 'human' AND u.status = 'active'",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&mut *conn)
    .await
}

/// The accountable row of one subject, if it has one.
async fn accountable_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    kind: &str,
    subject_id: Uuid,
) -> Result<Option<RaciRow>, RaciStoreError> {
    let sql = format!(
        "SELECT {RACI_COLUMNS} FROM raci_assignment
          WHERE tenant_id = $1 AND subject_kind = $2 AND subject_id = $3 AND letter = 'A'"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(kind)
        .bind(subject_id)
        .fetch_optional(&mut *conn)
        .await?)
}

/// One exact cell, if it exists.
async fn cell_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    kind: &str,
    subject_id: Uuid,
    position_id: Uuid,
    letter: &str,
) -> Result<Option<RaciRow>, RaciStoreError> {
    let sql = format!(
        "SELECT {RACI_COLUMNS} FROM raci_assignment
          WHERE tenant_id = $1 AND subject_kind = $2 AND subject_id = $3
            AND position_id = $4 AND letter = $5"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(kind)
        .bind(subject_id)
        .bind(position_id)
        .bind(letter)
        .fetch_optional(&mut *conn)
        .await?)
}

/// Does some seat carrying `letter` on the subject have `holder` as its holder?
async fn holder_carries_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    kind: &str,
    subject_id: Uuid,
    letter: &str,
    holder: Uuid,
) -> Result<bool, RaciStoreError> {
    let found: Option<i32> = sqlx::query_scalar(
        "SELECT 1 FROM raci_assignment r
           JOIN position p ON p.tenant_id = r.tenant_id AND p.id = r.position_id
          WHERE r.tenant_id = $1 AND r.subject_kind = $2 AND r.subject_id = $3
            AND r.letter = $4
            AND p.holder_user_id IS NOT NULL AND p.holder_user_id = $5
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(kind)
    .bind(subject_id)
    .bind(letter)
    .bind(holder)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(found.is_some())
}

/// The project-level implementer for a project/work-package subject, when one is chartered.
async fn subject_implementer_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    kind: &str,
    subject_id: Uuid,
) -> Result<Option<Uuid>, RaciStoreError> {
    let implementer: Option<Uuid> = match kind {
        "project" => {
            sqlx::query_scalar(
                "SELECT implementer_id FROM development_project
                  WHERE tenant_id = $1 AND project_id = $2",
            )
            .bind(tenant.as_uuid())
            .bind(subject_id)
            .fetch_optional(&mut *conn)
            .await?
        }
        "work_package" => {
            sqlx::query_scalar(
                "SELECT d.implementer_id FROM wbs_node w
                   JOIN development_project d
                     ON d.tenant_id = w.tenant_id AND d.project_id = w.project_id
                  WHERE w.tenant_id = $1 AND w.id = $2 AND w.kind = 'work_package'",
            )
            .bind(tenant.as_uuid())
            .bind(subject_id)
            .fetch_optional(&mut *conn)
            .await?
        }
        _ => None,
    };
    Ok(implementer)
}

/// A subject must resolve in this tenant; a work-package subject must be a `wbs_node` of that
/// kind (the FK cannot express the polymorphic pair).
async fn ensure_subject_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    kind: &str,
    subject_id: Uuid,
) -> Result<(), RaciStoreError> {
    let sql = match kind {
        "capability" => "SELECT 1 FROM capability WHERE tenant_id = $1 AND id = $2",
        "department" => "SELECT 1 FROM department WHERE tenant_id = $1 AND id = $2",
        "programme" => "SELECT 1 FROM programme WHERE tenant_id = $1 AND id = $2",
        "project" => "SELECT 1 FROM project WHERE tenant_id = $1 AND id = $2",
        "work_package" => {
            "SELECT 1 FROM wbs_node WHERE tenant_id = $1 AND id = $2 AND kind = 'work_package'"
        }
        _ => return Err(RaciStoreError::Invalid("unknown subject_kind")),
    };
    let found: Option<i32> = sqlx::query_scalar(sql)
        .bind(tenant.as_uuid())
        .bind(subject_id)
        .fetch_optional(&mut *conn)
        .await?;
    found
        .map(|_| ())
        .ok_or(RaciStoreError::NotFound(match kind {
            "capability" => "capability",
            "department" => "department",
            "programme" => "programme",
            "project" => "project",
            _ => "work package",
        }))
}
