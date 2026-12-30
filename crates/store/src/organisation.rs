//! The organisation spine's store: industries, the job catalogue, immutable releases, bindings,
//! the run's release pin, and the `organisation` section of the public snapshot
//! (SPEC_V2 §4, §10.3; T0, issue #34).
//!
//! The rules this module enforces (not merely stores):
//!
//! - a job's departments must belong to the job's industry, ordered contiguously from 1, with
//!   exactly one primary (§4.1, P1.3);
//! - a release is **compiled**, never authored: the snapshot is the job's catalogue definition
//!   plus its placement, hashed by [`conveyor_domain::organisation::release_hash`] — the same
//!   canonical form twice produces the same hash, and publishing the same content again returns
//!   the existing row (P2.1);
//! - the compile walks the knowledge layers **base → industry → department archetype → each
//!   department in declared order → job** (§4.1). `required` can only be tightened downward; a
//!   required kind with no resolvable value is [`OrganisationStoreError::ReleaseNotReady`], and
//!   sibling departments that set one kind to different values are
//!   [`OrganisationStoreError::DepartmentConflict`] unless a job-layer value resolves them. The
//!   snapshot records every effective value with the layer it came from; the job layer is the
//!   catalogue `definition`, so the anatomy is never duplicated;
//! - a binding pins one release and must satisfy its executor's contract (§4.4). The executor
//!   `Registry` is passed in, never looked up globally, so a test can register a third kind and
//!   prove it resolves without touching the run path (P6.2);
//! - a run resolves its binding here; a retired/draft binding or a requested release that is not
//!   the binding's pin is [`OrganisationStoreError::StaleRelease`], which the run store turns
//!   into `409 job_binding_stale` before the INSERT (P2.2).
//! - **P2 (#3356): retirement is refused in use and terminal in history.** Retiring a release or
//!   binding still referenced by a live binding/route/tool grant is `InUse` (the referrer is
//!   named), a second retirement is `Terminal`, and retirement tears down scoped secrets in the
//!   same transaction while keeping the row (`status = retired`, `meta.retirement`).
//! - **P4 (#3356): withdrawal is a separate terminal state on the `job_release` model.** conveyor
//!   has no distinct "cut" release model; the immutable compiled release with pins and bindings
//!   is `job_release`. Cutting/compiling (`job_release_publish_tx`), binding
//!   (`job_binding_create_tx`) and resolving a run pin (`resolve_binding_pin_tx`) share the one
//!   deterministic detector [`release_pin_conflicts`] with the read-only preview
//!   (`job_releases_preview_conflicts_tx`). A `published → withdrawn` transition
//!   (`job_release_withdraw_tx`) leaves `job_releases.list_tx` and the organisation snapshot;
//!   applying a withdrawn release is the named `ReleaseWithdrawn` (`409 release_withdrawn`).
//!   Ladder pin-conflict vocabulary (`BaseMismatch`, `PinsIncomplete`) belongs to the decision
//!   ladder and is not reused here: this detector works on the release snapshot's own pins.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use conveyor_domain::executor::{BindingConfig, BindingError, ExecutorKind, Registry};
use conveyor_domain::organisation::{
    AnatomyError, AnatomyFieldError, BindingStatus, parse_release_anatomy, release_hash,
};
use serde_json::{Value, json};
use sqlx::PgConnection;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use uuid::Uuid;

/// Why an organisation write or read failed.
#[derive(Debug, thiserror::Error)]
pub enum OrganisationStoreError {
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    /// No such row in this tenant.
    #[error("the {0} does not exist in this tenant")]
    NotFound(&'static str),
    /// A placement names a department of another industry (or another tenant).
    #[error("every department of a job must belong to the job's industry")]
    DepartmentNotInIndustry,
    /// The ordered placement is not 1..=n, or does not name exactly one primary.
    #[error("the job's departments must be ordered 1..=n with exactly one primary")]
    InvalidPlacement,
    /// A kind the layers require has no resolvable value (SPEC_V2 §4.1: `409 release_not_ready`).
    #[error(
        "release_not_ready: the required kind {kind:?} has no resolvable value for department \
         {department:?}"
    )]
    ReleaseNotReady {
        /// The unresolved kind.
        kind: String,
        /// The department the requirement is attributed to.
        department: String,
    },
    /// Two sibling departments set one kind to different values and no job-layer value resolves
    /// them (SPEC_V2 §4.1: `422 department_conflict`).
    #[error(
        "department_conflict: department {left_department:?} sets {kind:?} to {left_value} while \
         department {right_department:?} sets it to {right_value}"
    )]
    DepartmentConflict {
        /// The contested kind.
        kind: String,
        /// The first department, in declared order.
        left_department: String,
        /// Its value (boxed: two inline JSON values push the error past clippy's
        /// `result_large_err` threshold, which every seed function returning it pays for).
        left_value: Box<Value>,
        /// The second department, in declared order.
        right_department: String,
        /// Its value, boxed for the same reason.
        right_value: Box<Value>,
    },
    /// The release does not belong to the job the binding names.
    #[error("the release does not belong to that job")]
    ReleaseJobMismatch,
    /// A mutable row moved underneath the caller.
    #[error("the {0} moved; the caller's version is stale")]
    VersionMismatch(&'static str),
    /// Publishing or binding named a job that is not `active` (SPEC_V2 §4.1:
    /// `409 job_not_live`). Only a curated, live job compiles and pins.
    #[error("job_not_live: the job is {status:?}, not active")]
    JobNotLive {
        /// The stored status the write found.
        status: String,
    },
    /// Activation named a job that is not `draft` (SPEC_V2 §4.3: `409 job_not_draft`).
    /// Activation is the only edge into `active`; retirement is terminal.
    #[error("job_not_draft: the job is {status:?}, not draft")]
    JobNotDraft {
        /// The stored status the write found.
        status: String,
    },
    /// The binding's executor contract refused it.
    #[error(transparent)]
    Executor(#[from] BindingError),
    /// A stored status the domain does not know.
    #[error("the database holds status {0:?}, which the domain does not know")]
    UnknownStatus(String),
    /// The run named a retired (or draft) binding, or a release that is not its pin.
    #[error(
        "job_binding_stale: the binding pins release {binding_hash:?} but the run requested \
         {requested_hash:?}"
    )]
    StaleRelease {
        /// The release hash the binding pins.
        binding_hash: String,
        /// The hash the caller named (the binding's own when the caller named none).
        requested_hash: String,
    },
    /// The release's `anatomy` is unusable: a malformed grant, an unknown effect, a duplicate
    /// operation or an unknown/out-of-range limit (S21 step 4, ADR 0010).
    #[error("the release anatomy is invalid")]
    ReleaseAnatomyInvalid(Vec<AnatomyFieldError>),
    /// The binding's executor kind disagrees with the kind the release declares.
    #[error("the binding names {binding:?} but the release declares {release:?}")]
    BindingKindMismatch {
        /// The kind the binding names.
        binding: String,
        /// The kind the release's anatomy declares.
        release: String,
    },
    /// A required knowledge kind has no value anywhere on the job's layer path (SPEC_V2 §4.1).
    #[error("release_not_ready: required kind {kind:?} has no value for department {department:?}")]
    LayerReleaseNotReady {
        /// The unresolved kind.
        kind: String,
        /// The department whose path is short (the job key when the job has no placement).
        department: String,
    },
    /// Two departments in one job's placement set a kind to different values.
    #[error("department_conflict: {departments:?} disagree on kind {kind:?}")]
    LayerDepartmentConflict {
        /// The kind they disagree on.
        kind: String,
        /// The departments, in placement order.
        departments: Vec<String>,
    },
    /// A knowledge-layer level the release compiler does not resolve.
    #[error(
        "the knowledge-layer level {0:?} is not one of base, industry, department_archetype, department, job"
    )]
    UnknownLayerLevel(String),
    /// Another live row still references this target; retirement is refused and the referrer
    /// is named (`409 in_use`).
    #[error("in_use: the {target} {id} is still referenced by {referrer}")]
    InUse {
        /// The target noun.
        target: &'static str,
        /// The target id.
        id: Uuid,
        /// The referrer, e.g. `binding <uuid>` or `route <uuid>`.
        referrer: String,
    },
    /// The target already left the live lifecycle; retirement/withdrawal is terminal
    /// (`409 invalid_state`).
    #[error("invalid_state: the {target} {id} is {status}; retirement is terminal")]
    Terminal {
        /// The target noun.
        target: &'static str,
        /// The target id.
        id: Uuid,
        /// The stored terminal status.
        status: String,
    },
    /// A withdrawn release cannot be applied (bound, pinned or started) (`409
    /// release_withdrawn`).
    #[error("release_withdrawn: release {id} is withdrawn; it cannot be applied")]
    ReleaseWithdrawn {
        /// The withdrawn release id.
        id: Uuid,
    },
    /// The release's pin set conflicts (the one deterministic detector shared by publish,
    /// bind/run-apply and the read-only preview) (`409 release_pin_conflict`).
    #[error("release_pin_conflict: the release's pins conflict")]
    PinConflict {
        /// The release the pins belong to, when it is already stored.
        release_id: Option<Uuid>,
        /// The deterministic conflicts, in canonical order.
        conflicts: Vec<PinConflict>,
    },
}

/// One pin conflict found by [`release_pin_conflicts`].
///
/// The detector is pure and deterministic: the same release snapshot always yields the same
/// list in the same order, so the publish/cut path, the bind/apply path and the read-only
/// `job_releases.preview_conflicts` action all report the identical conflicts.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PinConflict {
    /// A stable slug: `pin_mismatch`, `required_pin_missing`, `invalid_pins`, `anatomy_invalid`.
    pub kind: String,
    /// The pin kind/field the conflict names.
    pub pin: String,
    /// What conflicts.
    pub detail: String,
}

/// The deterministic pin-conflict detector shared by every release apply/cut path and the
/// read-only `job_releases.preview_conflicts` action.
///
/// conveyor has no separate release "cut" model: cutting and applying a release is compiling it
/// (`job_release_publish_tx`), binding it (`job_binding_create_tx`) and resolving its pin for a
/// run (`resolve_binding_pin_tx`). Each of those paths calls THIS function on the release
/// snapshot. The preview action calls it inside `SET TRANSACTION READ ONLY` and reports the
/// same list.
///
/// What counts as a conflict:
/// * two `layer_values` entries for the same pin kind carry different values (`pin_mismatch`);
/// * a pinned kind marked `required` has a null/absent value (`required_pin_missing`);
/// * `layer_values` is malformed (`invalid_pins`);
/// * the anatomy fails `parse_release_anatomy` (`anatomy_invalid`, one entry per field error).
///
/// The output is sorted by `(pin, kind, detail)` and de-duplicated, so it is reproducible byte
/// for byte.
pub fn release_pin_conflicts(snapshot: &Value) -> Vec<PinConflict> {
    let mut conflicts: Vec<PinConflict> = Vec::new();
    match snapshot.get("layer_values") {
        Some(Value::Array(entries)) => {
            let mut values_by_kind: BTreeMap<String, Vec<Value>> = BTreeMap::new();
            for entry in entries {
                let Some(object) = entry.as_object() else {
                    conflicts.push(PinConflict {
                        kind: "invalid_pins".to_owned(),
                        pin: "layer_values".to_owned(),
                        detail: "a layer_values entry is not an object".to_owned(),
                    });
                    continue;
                };
                let Some(kind) = object
                    .get("kind")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|kind| !kind.is_empty())
                else {
                    conflicts.push(PinConflict {
                        kind: "invalid_pins".to_owned(),
                        pin: "layer_values.kind".to_owned(),
                        detail: "a layer_values entry names no pin kind".to_owned(),
                    });
                    continue;
                };
                let value = object.get("value").cloned().unwrap_or(Value::Null);
                let required = object
                    .get("required")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                if required && value.is_null() {
                    conflicts.push(PinConflict {
                        kind: "required_pin_missing".to_owned(),
                        pin: kind.to_owned(),
                        detail: format!("required pin {kind:?} has no value"),
                    });
                }
                values_by_kind
                    .entry(kind.to_owned())
                    .or_default()
                    .push(value);
            }
            for (kind, values) in values_by_kind {
                let mut distinct: Vec<Value> = Vec::new();
                for value in values {
                    if !distinct.iter().any(|seen| seen == &value) {
                        distinct.push(value);
                    }
                }
                if distinct.len() > 1 {
                    conflicts.push(PinConflict {
                        kind: "pin_mismatch".to_owned(),
                        pin: kind.clone(),
                        detail: format!(
                            "pin {kind:?} has conflicting values {} and {}",
                            distinct[0], distinct[1]
                        ),
                    });
                }
            }
        }
        Some(Value::Null) | None => {}
        Some(_) => conflicts.push(PinConflict {
            kind: "invalid_pins".to_owned(),
            pin: "layer_values".to_owned(),
            detail: "layer_values must be an array".to_owned(),
        }),
    }
    match parse_release_anatomy(snapshot) {
        Ok(_) => {}
        // A snapshot with no anatomy member at all (the raw fixtures' `{}` snapshots) has no
        // pin set to compare; the bind path's own `anatomy_of` still refuses a malformed one.
        Err(AnatomyError::Missing) => {
            if snapshot
                .get("anatomy")
                .is_some_and(|value| !value.is_null())
            {
                conflicts.push(PinConflict {
                    kind: "anatomy_invalid".to_owned(),
                    pin: "anatomy".to_owned(),
                    detail: "the release snapshot's anatomy is not an object".to_owned(),
                });
            }
        }
        Err(AnatomyError::Fields(fields)) => {
            for field in fields {
                conflicts.push(PinConflict {
                    kind: "anatomy_invalid".to_owned(),
                    pin: field.field,
                    detail: format!("{}: {}", field.code, field.detail),
                });
            }
        }
    }
    conflicts.sort_by(|left, right| {
        left.pin
            .cmp(&right.pin)
            .then_with(|| left.kind.cmp(&right.kind))
            .then_with(|| left.detail.cmp(&right.detail))
    });
    conflicts.dedup();
    conflicts
}

/// The outcome of `job_releases.preview_conflicts`: the conflicts the apply/cut path would
/// report, measured inside a read-only transaction.
#[derive(Clone, Debug)]
pub struct ReleaseConflictPreview {
    /// The release id.
    pub release_id: Uuid,
    /// The release row's bookkeeping version.
    pub version: i64,
    /// The release's stored status (`published | retired | withdrawn`).
    pub status: String,
    /// The deterministic conflicts, identical to what the apply/cut path would report.
    pub conflicts: Vec<PinConflict>,
    /// Whether the transaction was read-only (`current_setting('transaction_read_only')`).
    pub read_only: bool,
}

/// Parse an anatomy, turning a missing one into a field-level refusal.
fn anatomy_of(
    snapshot: &Value,
) -> Result<conveyor_domain::organisation::ReleaseAnatomy, OrganisationStoreError> {
    parse_release_anatomy(snapshot).map_err(|error| match error {
        AnatomyError::Missing => {
            OrganisationStoreError::ReleaseAnatomyInvalid(vec![AnatomyFieldError {
                field: "anatomy".to_owned(),
                code: "missing".to_owned(),
                detail: "the release snapshot carries no anatomy object".to_owned(),
            }])
        }
        AnatomyError::Fields(fields) => OrganisationStoreError::ReleaseAnatomyInvalid(fields),
    })
}

/// One industry.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct IndustryRow {
    /// Row id.
    pub id: Uuid,
    /// Stable slug (`software`).
    pub key: String,
    /// Display name.
    pub name: String,
    /// `active | retired`.
    pub status: String,
    /// Free metadata.
    pub meta: Value,
    /// Optimistic-concurrency version.
    pub version: i64,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

/// One catalogue position.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct JobRow {
    /// Row id.
    pub id: Uuid,
    /// Stable job key (`backend_engineer`).
    pub job_key: String,
    /// The industry the job belongs to.
    pub industry_id: Uuid,
    /// The job family (`engineering`).
    pub family: String,
    /// Display title.
    pub title: String,
    /// `draft | active | retired`.
    pub status: String,
    /// The editable draft anatomy (§4.2).
    pub definition: Value,
    /// Free metadata.
    pub meta: Value,
    /// Optimistic-concurrency version.
    pub version: i64,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

/// One ordered placement of a job in a department.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct PlacementRow {
    /// The job.
    pub job_id: Uuid,
    /// The department.
    pub department_id: Uuid,
    /// The department's display name.
    pub department_name: String,
    /// The department's archetype layer, when it declares one (§4.1).
    pub archetype: Option<String>,
    /// 1-based order inside the job.
    pub ordinal: i32,
    /// The job's primary department.
    pub is_primary: bool,
}

/// One immutable compiled release.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ReleaseRow {
    /// Row id.
    pub id: Uuid,
    /// The job it compiles.
    pub job_id: Uuid,
    /// SHA-256 of the canonical snapshot.
    pub release_hash: String,
    /// The frozen snapshot.
    pub release_snapshot: Value,
    /// `published | retired | withdrawn`.
    pub status: String,
    /// Bookkeeping version (the snapshot itself never changes).
    pub version: i64,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// Why the release was withdrawn, when it was (`0246_release_withdraw.sql`).
    pub withdrawn_reason: Option<String>,
    /// When the release was withdrawn, when it was.
    pub withdrawn_at: Option<DateTime<Utc>>,
}

/// One binding: a job × release pin × executor.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct BindingRow {
    /// Row id.
    pub id: Uuid,
    /// The job.
    pub job_id: Uuid,
    /// The pinned release row.
    pub release_id: Uuid,
    /// The pinned release hash.
    pub release_hash: String,
    /// The frozen release snapshot copied onto the binding.
    pub release_snapshot: Value,
    /// The capability, when the binding narrows one.
    pub capability_id: Option<Uuid>,
    /// The executable process (`procedure` executor).
    pub process_id: Option<Uuid>,
    /// The agent configuration (`internal_agent` executor).
    pub capability_agent_id: Option<Uuid>,
    /// The executor kind slug.
    pub executor_kind: String,
    /// `draft | active | retired`.
    pub status: String,
    /// `department_scope`, authority, limits override.
    pub meta: Value,
    /// Optimistic-concurrency version.
    pub version: i64,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

const INDUSTRY_COLUMNS: &str = "id, key, name, status, meta, version, created_at, updated_at";
const JOB_COLUMNS: &str = "id, job_key, industry_id, family, title, status, definition, meta, \
                           version, created_at, updated_at";
const RELEASE_COLUMNS: &str = "id, job_id, release_hash, release_snapshot, status, version, \
                                created_at, withdrawn_reason, withdrawn_at";
const BINDING_COLUMNS: &str = "id, job_id, release_id, release_hash, release_snapshot, \
                               capability_id, process_id, capability_agent_id, executor_kind, \
                               status, meta, version, created_at, updated_at";
const PLACEMENT_COLUMNS: &str = "jd.job_id, jd.department_id, d.name AS department_name, d.archetype, jd.ordinal, \
     jd.is_primary";

/// One industry to create.
#[derive(Clone, Debug)]
pub struct NewIndustry {
    /// Stable slug.
    pub key: String,
    /// Display name.
    pub name: String,
    /// Free metadata.
    pub meta: Value,
}

/// One job to create.
#[derive(Clone, Debug)]
pub struct NewJob {
    /// Stable job key.
    pub job_key: String,
    /// The industry (must resolve in this tenant).
    pub industry_id: Uuid,
    /// The job family.
    pub family: String,
    /// Display title.
    pub title: String,
    /// `draft | active`.
    pub status: String,
    /// The draft anatomy.
    pub definition: Value,
    /// Free metadata.
    pub meta: Value,
    /// The ordered placement, 1..=n, exactly one primary.
    pub departments: Vec<PlacementIn>,
}

/// One row of the ordered placement a create/update carries.
#[derive(Clone, Copy, Debug)]
pub struct PlacementIn {
    /// The department (must belong to the job's industry).
    pub department_id: Uuid,
    /// 1-based order.
    pub ordinal: i32,
    /// Whether this is the job's primary department.
    pub is_primary: bool,
}

/// The mutable half of a job update.
#[derive(Clone, Debug, Default)]
pub struct JobPatch {
    /// New title.
    pub title: Option<String>,
    /// New family.
    pub family: Option<String>,
    /// New draft anatomy.
    pub definition: Option<Value>,
    /// New metadata.
    pub meta: Option<Value>,
    /// A full replacement placement; `None` keeps the current rows.
    pub departments: Option<Vec<PlacementIn>>,
}

/// One binding to create.
#[derive(Clone, Debug)]
pub struct NewBinding {
    /// The job.
    pub job_id: Uuid,
    /// The release to pin (must belong to the job).
    pub release_id: Uuid,
    /// The executor kind.
    pub executor_kind: ExecutorKind,
    /// The executable process, for a `procedure` binding.
    pub process_id: Option<Uuid>,
    /// The agent configuration, for an `internal_agent` binding.
    pub capability_agent_id: Option<Uuid>,
    /// An optional capability the binding narrows.
    pub capability_id: Option<Uuid>,
    /// `department_scope`, authority, limits override.
    pub meta: Value,
    /// The status to write (`active` for a usable pin).
    pub status: BindingStatus,
}

// ── industries ────────────────────────────────────────────────────────────────────────────

/// Insert one industry.
pub async fn industry_create_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewIndustry,
) -> Result<IndustryRow, OrganisationStoreError> {
    let sql = format!(
        "INSERT INTO industry (tenant_id, key, name, meta)
         VALUES ($1, $2, $3, $4)
         RETURNING {INDUSTRY_COLUMNS}"
    );
    let row = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(&input.key)
        .bind(&input.name)
        .bind(&input.meta)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row)
}

/// Read one industry.
pub async fn industry_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<IndustryRow, OrganisationStoreError> {
    let sql = format!("SELECT {INDUSTRY_COLUMNS} FROM industry WHERE tenant_id = $1 AND id = $2");
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(OrganisationStoreError::NotFound("industry"))
}

/// Every industry of the tenant, by key.
pub async fn industries_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<IndustryRow>, sqlx::Error> {
    let sql =
        format!("SELECT {INDUSTRY_COLUMNS} FROM industry WHERE tenant_id = $1 ORDER BY key, id");
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .fetch_all(&mut *conn)
        .await
}

// ── job catalogue ─────────────────────────────────────────────────────────────────────────

/// Insert one job and its ordered placement.
pub async fn job_create_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewJob,
) -> Result<JobRow, OrganisationStoreError> {
    // The industry must resolve in THIS tenant: the FK bypasses RLS.
    let industry: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM industry WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(input.industry_id)
            .fetch_optional(&mut *conn)
            .await?;
    if industry.is_none() {
        return Err(OrganisationStoreError::NotFound("industry"));
    }
    ensure_placement_tx(conn, tenant, input.industry_id, &input.departments).await?;

    let sql = format!(
        "INSERT INTO job_catalogue
                (tenant_id, job_key, industry_id, family, title, status, definition, meta)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
         RETURNING {JOB_COLUMNS}"
    );
    let row: JobRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(&input.job_key)
        .bind(input.industry_id)
        .bind(&input.family)
        .bind(&input.title)
        .bind(&input.status)
        .bind(&input.definition)
        .bind(&input.meta)
        .fetch_one(&mut *conn)
        .await?;
    replace_placement_tx(conn, tenant, row.id, &input.departments).await?;
    Ok(row)
}

/// Update a job's mutable half, with an optimistic-concurrency precondition.
pub async fn job_update_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: i64,
    patch: &JobPatch,
) -> Result<JobRow, OrganisationStoreError> {
    let current = job_get_tx(conn, tenant, id).await?;
    if current.version != expected_version {
        return Err(OrganisationStoreError::VersionMismatch("job"));
    }
    if let Some(departments) = &patch.departments {
        ensure_placement_tx(conn, tenant, current.industry_id, departments).await?;
        replace_placement_tx(conn, tenant, id, departments).await?;
    }
    let sql = format!(
        "UPDATE job_catalogue
            SET title = COALESCE($3, title),
                family = COALESCE($4, family),
                definition = COALESCE($5, definition),
                meta = COALESCE($6, meta),
                version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $7
          RETURNING {JOB_COLUMNS}"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(patch.title.as_deref())
        .bind(patch.family.as_deref())
        .bind(patch.definition.as_ref())
        .bind(patch.meta.as_ref())
        .bind(expected_version)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(OrganisationStoreError::VersionMismatch("job"))
}

/// Activate a job an approved gate names (v1-w1a-4, SPEC_V2 §4.1/§4.3).
///
/// Only a `draft` row flips, and the version moves with it so an `If-Match` taken before the
/// decision is stale rather than silently satisfied. An already-`active` job is returned
/// unchanged — a replayed decision is not a second activation. Any other status (a retired
/// job) is refused [`OrganisationStoreError::JobNotDraft`]: activation never resurrects it.
pub async fn job_activate_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<JobRow, OrganisationStoreError> {
    let sql = format!(
        "UPDATE job_catalogue
            SET status = 'active', version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND status = 'draft'
          RETURNING {JOB_COLUMNS}"
    );
    let row: Option<JobRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    match row {
        Some(row) => Ok(row),
        None => {
            let current = job_get_tx(conn, tenant, id).await?;
            if current.status == "active" {
                Ok(current)
            } else {
                Err(OrganisationStoreError::JobNotDraft {
                    status: current.status,
                })
            }
        }
    }
}

/// Retire a job (it stays readable; new releases refuse it).
pub async fn job_retire_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: i64,
) -> Result<JobRow, OrganisationStoreError> {
    let sql = format!(
        "UPDATE job_catalogue
            SET status = 'retired', version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $3
          RETURNING {JOB_COLUMNS}"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(expected_version)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(OrganisationStoreError::VersionMismatch("job"))
}

/// Read one job.
pub async fn job_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<JobRow, OrganisationStoreError> {
    let sql = format!("SELECT {JOB_COLUMNS} FROM job_catalogue WHERE tenant_id = $1 AND id = $2");
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(OrganisationStoreError::NotFound("job"))
}

/// Whether the tenant's job catalogue carries a job with this `job_key`.
///
/// Used by the role resolver to distinguish an unknown role name from a known role that has
/// no active binding.
pub async fn job_key_exists_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    job_key: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1 FROM job_catalogue WHERE tenant_id = $1 AND job_key = $2
         )",
    )
    .bind(tenant.as_uuid())
    .bind(job_key)
    .fetch_one(&mut *conn)
    .await
}

/// The filters and keyset one catalogue page names (v1-p46-1, SPEC_V2 §4.6).
#[derive(Clone, Copy, Debug, Default)]
pub struct JobListQuery<'a> {
    /// Case-insensitive substring of the job key (the position's code).
    pub code: Option<&'a str>,
    /// Case-insensitive substring of a capability the job declares in its draft anatomy or has
    /// bound to a release.
    pub capability: Option<&'a str>,
    /// Case-insensitive substring of the name of a department the job is placed in.
    pub department: Option<&'a str>,
    /// Keyset position: only rows strictly after this `(job_key, id)`.
    pub after: Option<(&'a str, Uuid)>,
    /// Maximum rows to return.
    pub limit: i64,
}

/// One page of the tenant's jobs, filtered, by `(job_key, id)`.
pub async fn jobs_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    query: &JobListQuery<'_>,
) -> Result<Vec<JobRow>, sqlx::Error> {
    let sql = format!(
        "SELECT {JOB_COLUMNS}
           FROM job_catalogue j
          WHERE j.tenant_id = $1
            AND ($2::text IS NULL OR j.job_key ILIKE '%' || $2 || '%')
            AND ($3::text IS NULL
                 OR EXISTS (
                        SELECT 1
                          FROM job_binding b
                          JOIN capability c
                            ON c.tenant_id = b.tenant_id AND c.id = b.capability_id
                         WHERE b.tenant_id = j.tenant_id AND b.job_id = j.id
                           AND (c.code ILIKE '%' || $3 || '%'
                                OR c.label ILIKE '%' || $3 || '%')
                    )
                 OR (j.definition -> 'capabilities')::text ILIKE '%' || $3 || '%')
            AND ($4::text IS NULL
                 OR EXISTS (
                        SELECT 1
                          FROM job_department jd
                          JOIN department d
                            ON d.tenant_id = jd.tenant_id AND d.id = jd.department_id
                         WHERE jd.tenant_id = j.tenant_id AND jd.job_id = j.id
                           AND d.name ILIKE '%' || $4 || '%'
                    ))
            AND ($5::text IS NULL OR (j.job_key, j.id) > ($5::text, $6::uuid))
          ORDER BY j.job_key, j.id
          LIMIT $7"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(query.code)
        .bind(query.capability)
        .bind(query.department)
        .bind(query.after.map(|(job_key, _)| job_key))
        .bind(query.after.map(|(_, id)| id))
        .bind(query.limit)
        .fetch_all(&mut *conn)
        .await
}

/// The ordered placement of one job.
pub async fn job_placements_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    job_id: Uuid,
) -> Result<Vec<PlacementRow>, sqlx::Error> {
    let sql = format!(
        "SELECT {PLACEMENT_COLUMNS}
           FROM job_department jd
           JOIN department d ON d.id = jd.department_id AND d.tenant_id = jd.tenant_id
          WHERE jd.tenant_id = $1 AND jd.job_id = $2
          ORDER BY jd.ordinal"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(job_id)
        .fetch_all(&mut *conn)
        .await
}

/// The rules a placement must satisfy: 1..=n, exactly one primary, and the primary is FIRST
/// (SPEC_V2 §4.1: an industry's departments are ordered, primary first).
fn placement_is_contiguous(departments: &[PlacementIn]) -> bool {
    if departments.is_empty() {
        return false;
    }
    let mut ordinals: Vec<i32> = departments.iter().map(|row| row.ordinal).collect();
    ordinals.sort_unstable();
    let numbered = ordinals
        .iter()
        .enumerate()
        .all(|(index, ordinal)| *ordinal == i32::try_from(index).unwrap_or(i32::MAX) + 1);
    let primaries: Vec<&PlacementIn> = departments.iter().filter(|row| row.is_primary).collect();
    numbered && primaries.len() == 1 && primaries[0].ordinal == 1
}

async fn ensure_placement_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    industry_id: Uuid,
    departments: &[PlacementIn],
) -> Result<(), OrganisationStoreError> {
    if !placement_is_contiguous(departments) {
        return Err(OrganisationStoreError::InvalidPlacement);
    }
    for placement in departments {
        let present: bool = sqlx::query_scalar(
            "SELECT EXISTS (
                 SELECT 1 FROM department
                  WHERE tenant_id = $1 AND id = $2 AND industry_id = $3
             )",
        )
        .bind(tenant.as_uuid())
        .bind(placement.department_id)
        .bind(industry_id)
        .fetch_one(&mut *conn)
        .await?;
        if !present {
            return Err(OrganisationStoreError::DepartmentNotInIndustry);
        }
    }
    Ok(())
}

async fn replace_placement_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    job_id: Uuid,
    departments: &[PlacementIn],
) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM job_department WHERE tenant_id = $1 AND job_id = $2")
        .bind(tenant.as_uuid())
        .bind(job_id)
        .execute(&mut *conn)
        .await?;
    for placement in departments {
        sqlx::query(
            "INSERT INTO job_department (tenant_id, job_id, department_id, ordinal, is_primary)
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(tenant.as_uuid())
        .bind(job_id)
        .bind(placement.department_id)
        .bind(placement.ordinal)
        .bind(placement.is_primary)
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}

// ── releases ──────────────────────────────────────────────────────────────────────────────

/// One layer of the compile chain (SPEC_V2 §4.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Layer {
    /// The tenant's platform defaults.
    Base,
    /// The job's industry.
    Industry,
    /// A department archetype a placed department inherits.
    DepartmentArchetype,
    /// One placed department.
    Department,
    /// The job itself (the catalogue `definition`, plus any explicit job-layer row).
    Job,
}

/// One kind declaration in the compile chain, with the source the snapshot records.
#[derive(Clone, Debug)]
struct LayerDeclaration {
    layer: Layer,
    kind: String,
    value: Option<Value>,
    required: bool,
    source: Value,
    department_name: Option<String>,
}

/// One effective value the release snapshot records.
#[derive(Clone, Debug)]
struct ResolvedLayerValue {
    value: Value,
    required: bool,
    source: Value,
}

/// One layer's declaration row, as the compile reads it.
#[derive(Debug, sqlx::FromRow)]
struct LayerSettingRow {
    kind: String,
    value: Option<Value>,
    required: bool,
}

/// Read one layer's rows for the scope named by the non-null filters.
async fn layer_settings_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    layer: &str,
    industry_id: Option<Uuid>,
    department_id: Option<Uuid>,
    job_id: Option<Uuid>,
    archetype: Option<&str>,
) -> Result<Vec<LayerSettingRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT kind, value, required
           FROM organisation_layer_setting
          WHERE tenant_id = $1 AND layer = $2
            AND ($3::uuid IS NULL OR industry_id = $3)
            AND ($4::uuid IS NULL OR department_id = $4)
            AND ($5::uuid IS NULL OR job_id = $5)
            AND ($6::text IS NULL OR archetype = $6)
          ORDER BY kind",
    )
    .bind(tenant.as_uuid())
    .bind(layer)
    .bind(industry_id)
    .bind(department_id)
    .bind(job_id)
    .bind(archetype)
    .fetch_all(&mut *conn)
    .await
}

/// Resolve one effective value per kind, or refuse.
///
/// A later layer overrides an earlier one. Sibling departments are peers rather than an order,
/// so two different values among them are a [`OrganisationStoreError::DepartmentConflict`] unless
/// a job-layer value resolves the kind (§4.1). `required` is the OR of every declaration in the
/// chain: a child layer can add a requirement and can never remove its parent's.
fn resolve_layer_values(
    chain: &[LayerDeclaration],
    primary_department: &str,
) -> Result<BTreeMap<String, ResolvedLayerValue>, OrganisationStoreError> {
    let kinds: BTreeSet<&str> = chain
        .iter()
        .map(|declaration| declaration.kind.as_str())
        .collect();
    let mut resolved = BTreeMap::new();
    for kind in kinds {
        let declarations: Vec<&LayerDeclaration> = chain
            .iter()
            .filter(|declaration| declaration.kind == kind)
            .collect();
        let required = declarations.iter().any(|declaration| declaration.required);
        let job_value = declarations
            .iter()
            .rev()
            .find(|declaration| declaration.layer == Layer::Job && declaration.value.is_some());

        // Sibling departments at different values: only a job-layer value resolves the kind.
        let mut sibling_values: Vec<(&str, &Value)> = Vec::new();
        for declaration in &declarations {
            if declaration.layer != Layer::Department {
                continue;
            }
            let Some(value) = declaration.value.as_ref() else {
                continue;
            };
            if sibling_values
                .iter()
                .any(|(_, existing)| *existing == value)
            {
                continue;
            }
            sibling_values.push((
                declaration
                    .department_name
                    .as_deref()
                    .unwrap_or(primary_department),
                value,
            ));
        }
        if sibling_values.len() > 1 && job_value.is_none() {
            let (left_department, left_value) = sibling_values[0];
            let (right_department, right_value) = sibling_values[1];
            return Err(OrganisationStoreError::DepartmentConflict {
                kind: kind.to_owned(),
                left_department: left_department.to_owned(),
                left_value: Box::new(left_value.clone()),
                right_department: right_department.to_owned(),
                right_value: Box::new(right_value.clone()),
            });
        }

        let Some(effective) = declarations
            .iter()
            .rev()
            .find(|declaration| declaration.value.is_some())
        else {
            if required {
                // Name the department the requirement is attributed to: the declaring one when
                // the layer is a department or archetype, else the job's primary department.
                let department = declarations
                    .iter()
                    .find(|declaration| declaration.required)
                    .and_then(|declaration| declaration.department_name.clone())
                    .unwrap_or_else(|| primary_department.to_owned());
                return Err(OrganisationStoreError::ReleaseNotReady {
                    kind: kind.to_owned(),
                    department,
                });
            }
            continue;
        };
        resolved.insert(
            kind.to_owned(),
            ResolvedLayerValue {
                value: effective.value.clone().unwrap_or(Value::Null),
                required,
                source: effective.source.clone(),
            },
        );
    }
    Ok(resolved)
}

/// Compile the job's release snapshot: the catalogue definition, its placement, and every
/// effective layer value with its source.
///
/// The compile walks **base → industry → department archetype → each department in declared
/// order → job** (§4.1). Deterministic by construction — no timestamp, no id, the placement is
/// ordered and the resolved values are keyed by kind — so the same job and pins hash identically
/// on every compile (P2.1). The `anatomy` key carries the design's job anatomy verbatim (§4.2),
/// which is what P4.2 asserts.
pub async fn compile_release_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    job_id: Uuid,
) -> Result<Value, OrganisationStoreError> {
    let job = job_get_tx(conn, tenant, job_id).await?;
    let industry = industry_get_tx(conn, tenant, job.industry_id).await?;
    let placements = job_placements_tx(conn, tenant, job_id).await?;

    let mut chain: Vec<LayerDeclaration> = Vec::new();

    // base
    let source = json!({"layer": "base"});
    for row in layer_settings_tx(conn, tenant, "base", None, None, None, None).await? {
        chain.push(LayerDeclaration {
            layer: Layer::Base,
            kind: row.kind,
            value: row.value.filter(|value| !value.is_null()),
            required: row.required,
            source: source.clone(),
            department_name: None,
        });
    }

    // industry
    let source = json!({"layer": "industry", "industry": industry.key.clone()});
    for row in layer_settings_tx(
        conn,
        tenant,
        "industry",
        Some(job.industry_id),
        None,
        None,
        None,
    )
    .await?
    {
        chain.push(LayerDeclaration {
            layer: Layer::Industry,
            kind: row.kind,
            value: row.value.filter(|value| !value.is_null()),
            required: row.required,
            source: source.clone(),
            department_name: None,
        });
    }

    // department archetypes, in declared order, each archetype once
    let mut seen_archetypes: Vec<&str> = Vec::new();
    for placement in &placements {
        let Some(archetype) = placement.archetype.as_deref() else {
            continue;
        };
        if seen_archetypes.contains(&archetype) {
            continue;
        }
        seen_archetypes.push(archetype);
        let source = json!({
            "layer": "department_archetype",
            "industry": industry.key.clone(),
            "archetype": archetype,
        });
        let rows = layer_settings_tx(
            conn,
            tenant,
            "department_archetype",
            Some(job.industry_id),
            None,
            None,
            Some(archetype),
        )
        .await?;
        for row in rows {
            chain.push(LayerDeclaration {
                layer: Layer::DepartmentArchetype,
                kind: row.kind,
                value: row.value.filter(|value| !value.is_null()),
                required: row.required,
                source: source.clone(),
                // The first placed department of this archetype: what `release_not_ready`
                // names when the archetype layer requires a kind nobody resolves.
                department_name: Some(placement.department_name.clone()),
            });
        }
    }

    // each department in declared order
    for placement in &placements {
        let source = json!({
            "layer": "department",
            "department": placement.department_name.clone(),
            "ordinal": placement.ordinal,
        });
        let rows = layer_settings_tx(
            conn,
            tenant,
            "department",
            None,
            Some(placement.department_id),
            None,
            None,
        )
        .await?;
        for row in rows {
            chain.push(LayerDeclaration {
                layer: Layer::Department,
                kind: row.kind,
                value: row.value.filter(|value| !value.is_null()),
                required: row.required,
                source: source.clone(),
                department_name: Some(placement.department_name.clone()),
            });
        }
    }

    // job: the catalogue definition is the authored layer; an explicit job row overrides it
    let source = json!({"layer": "job", "job": job.job_key.clone()});
    if let Some(definition) = job.definition.as_object() {
        for (kind, value) in definition {
            if value.is_null() {
                continue;
            }
            chain.push(LayerDeclaration {
                layer: Layer::Job,
                kind: kind.clone(),
                value: Some(value.clone()),
                required: false,
                source: source.clone(),
                department_name: None,
            });
        }
    }
    for row in layer_settings_tx(conn, tenant, "job", None, None, Some(job_id), None).await? {
        chain.push(LayerDeclaration {
            layer: Layer::Job,
            kind: row.kind,
            value: row.value.filter(|value| !value.is_null()),
            required: row.required,
            source: source.clone(),
            department_name: None,
        });
    }

    let primary_department = placements
        .iter()
        .find(|placement| placement.is_primary)
        .or_else(|| placements.first())
        .map(|placement| placement.department_name.clone())
        .unwrap_or_default();
    let resolved = resolve_layer_values(&chain, &primary_department)?;

    let departments: Vec<Value> = placements
        .iter()
        .map(|row| {
            json!({
                "name": row.department_name,
                "ordinal": row.ordinal,
                "is_primary": row.is_primary,
            })
        })
        .collect();
    let layer_values: Vec<Value> = resolved
        .iter()
        .map(|(kind, value)| {
            json!({
                "kind": kind,
                "value": value.value.clone(),
                "required": value.required,
                "source": value.source.clone(),
            })
        })
        .collect();
    // SPEC_V2 §4.1: the release carries the resolved knowledge layers and their sources. The
    // resolution refuses an unresolved required kind and a sibling-department disagreement, so a
    // published release never encodes a configuration the spec forbids.
    let layers = resolve_layers_tx(conn, tenant, job_id).await?;
    Ok(json!({
        "job_key": job.job_key,
        "title": job.title,
        "family": job.family,
        "industry": {"key": industry.key, "name": industry.name},
        "departments": departments,
        "anatomy": job.definition,
        "layer_values": layer_values,
        "layers": layers,
    }))
}

/// Publish the job's current definition as an immutable release.
///
/// Idempotent by content: publishing unchanged content returns the existing row rather than
/// minting a duplicate (the unique key is `(tenant, job, hash)`).
pub async fn job_release_publish_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    job_id: Uuid,
) -> Result<ReleaseRow, OrganisationStoreError> {
    let job = job_get_tx(conn, tenant, job_id).await?;
    // SPEC_V2 §4.1: only a live, curated job compiles into an immutable release; a draft is
    // still being curated and a retired job is gone (`409 job_not_live`).
    if job.status != "active" {
        return Err(OrganisationStoreError::JobNotLive { status: job.status });
    }
    let snapshot = compile_release_tx(conn, tenant, job_id).await?;
    // The execution anatomy is proved before the hash: a malformed grant or limit must never
    // become a released pin (S21 step 4, ADR 0010).
    anatomy_of(&snapshot)?;
    let conflicts = release_pin_conflicts(&snapshot);
    if !conflicts.is_empty() {
        return Err(OrganisationStoreError::PinConflict {
            release_id: None,
            conflicts,
        });
    }
    let hash = release_hash(&snapshot);
    let sql = format!(
        "INSERT INTO job_release (tenant_id, job_id, release_hash, release_snapshot)
         VALUES ($1, $2, $3, $4)
         ON CONFLICT (tenant_id, job_id, release_hash) DO NOTHING
         RETURNING {RELEASE_COLUMNS}"
    );
    let inserted: Option<ReleaseRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(job_id)
        .bind(&hash)
        .bind(&snapshot)
        .fetch_optional(&mut *conn)
        .await?;
    if let Some(row) = inserted {
        return Ok(row);
    }
    let sql = format!(
        "SELECT {RELEASE_COLUMNS} FROM job_release
          WHERE tenant_id = $1 AND job_id = $2 AND release_hash = $3"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(job_id)
        .bind(&hash)
        .fetch_one(&mut *conn)
        .await
        .map_err(OrganisationStoreError::Database)
}

/// Retire a release. The frozen snapshot never changes (grants withhold UPDATE on it).
///
/// P2 (#3356): retirement refuses a release still referenced by a live (non-retired) binding
/// with `409 in_use` naming `binding <id>`; a second retirement is `409 invalid_state`
/// (`Terminal`). Any secrets scoped `job_release:<id>` are deleted in the same transaction.
pub async fn job_release_retire_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<ReleaseRow, OrganisationStoreError> {
    let lock_sql = format!(
        "SELECT {RELEASE_COLUMNS} FROM job_release
          WHERE tenant_id = $1 AND id = $2 FOR UPDATE"
    );
    let current: Option<ReleaseRow> = sqlx::query_as(sqlx::AssertSqlSafe(lock_sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    let current = current.ok_or(OrganisationStoreError::NotFound("release"))?;
    if current.status == "retired" || current.status == "withdrawn" {
        return Err(OrganisationStoreError::Terminal {
            target: "release",
            id,
            status: current.status,
        });
    }
    let referrer: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM job_binding
          WHERE tenant_id = $1 AND release_id = $2 AND status <> 'retired'
          ORDER BY created_at, id
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?;
    if let Some(binding_id) = referrer {
        return Err(OrganisationStoreError::InUse {
            target: "release",
            id,
            referrer: format!("binding {binding_id}"),
        });
    }
    let scope = format!("job_release:{id}");
    sqlx::query("DELETE FROM secret WHERE tenant_id = $1 AND scope = $2")
        .bind(tenant.as_uuid())
        .bind(&scope)
        .execute(&mut *conn)
        .await?;
    let sql = format!(
        "UPDATE job_release
            SET status = 'retired', version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2
          RETURNING {RELEASE_COLUMNS}"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(OrganisationStoreError::NotFound("release"))
}

/// Withdraw a published release (`MECH.4.1`).
///
/// The guard is the caller's version (optimistic concurrency), the row is locked, and the
/// transaction-local GUC `conveyor.withdrawn_reason` is stamped into `withdrawn_reason`/
/// `withdrawn_at` by the migration 0246 trigger (the runtime role holds UPDATE on the three
/// bookkeeping columns only). A retired or already-withdrawn release is `Terminal`; a stale
/// version is `VersionMismatch`. Secrets scoped `job_release:<id>` are torn down in the same
/// transaction.
pub async fn job_release_withdraw_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: i64,
    reason: Option<&str>,
) -> Result<ReleaseRow, OrganisationStoreError> {
    let lock_sql = format!(
        "SELECT {RELEASE_COLUMNS} FROM job_release
          WHERE tenant_id = $1 AND id = $2 FOR UPDATE"
    );
    let current: Option<ReleaseRow> = sqlx::query_as(sqlx::AssertSqlSafe(lock_sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    let current = current.ok_or(OrganisationStoreError::NotFound("release"))?;
    if current.status != "published" {
        return Err(OrganisationStoreError::Terminal {
            target: "release",
            id,
            status: current.status,
        });
    }
    if current.version != expected_version {
        return Err(OrganisationStoreError::VersionMismatch("release"));
    }
    sqlx::query("SELECT set_config('conveyor.withdrawn_reason', $1, true)")
        .bind(reason.unwrap_or(""))
        .execute(&mut *conn)
        .await?;
    let scope = format!("job_release:{id}");
    sqlx::query("DELETE FROM secret WHERE tenant_id = $1 AND scope = $2")
        .bind(tenant.as_uuid())
        .bind(&scope)
        .execute(&mut *conn)
        .await?;
    let sql = format!(
        "UPDATE job_release
            SET status = 'withdrawn', version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND status = 'published' AND version = $3
          RETURNING {RELEASE_COLUMNS}"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(expected_version)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(OrganisationStoreError::VersionMismatch("release"))
}

/// One release.
pub async fn job_release_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<ReleaseRow, OrganisationStoreError> {
    let sql = format!("SELECT {RELEASE_COLUMNS} FROM job_release WHERE tenant_id = $1 AND id = $2");
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(OrganisationStoreError::NotFound("release"))
}

/// The deterministic conflicts a release would hit when applied (read-only preview).
///
/// The caller runs this in a read-only transaction (`begin_scoped_read_only`); the function
/// writes nothing and reports whether the transaction was read-only as PostgreSQL measured it.
pub async fn job_releases_preview_conflicts_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    release_id: Uuid,
) -> Result<ReleaseConflictPreview, OrganisationStoreError> {
    let sql = format!("SELECT {RELEASE_COLUMNS} FROM job_release WHERE tenant_id = $1 AND id = $2");
    let release: Option<ReleaseRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(release_id)
        .fetch_optional(&mut *conn)
        .await?;
    let release = release.ok_or(OrganisationStoreError::NotFound("release"))?;
    let conflicts = release_pin_conflicts(&release.release_snapshot);
    let read_only: String = sqlx::query_scalar("SELECT current_setting('transaction_read_only')")
        .fetch_one(&mut *conn)
        .await?;
    Ok(ReleaseConflictPreview {
        release_id: release.id,
        version: release.version,
        status: release.status,
        conflicts,
        read_only: read_only == "on",
    })
}

/// A job's releases, newest first. Withdrawn releases leave the active list (P4).
pub async fn job_releases_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    job_id: Uuid,
) -> Result<Vec<ReleaseRow>, sqlx::Error> {
    let sql = format!(
        "SELECT {RELEASE_COLUMNS} FROM job_release
          WHERE tenant_id = $1 AND job_id = $2 AND status <> 'withdrawn'
          ORDER BY created_at DESC, id"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(job_id)
        .fetch_all(&mut *conn)
        .await
}

// ── bindings ──────────────────────────────────────────────────────────────────────────────

/// Create a binding: pin the release and satisfy the executor contract.
pub async fn job_binding_create_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewBinding,
    registry: &Registry,
) -> Result<BindingRow, OrganisationStoreError> {
    // SPEC_V2 §4.1: a binding may pin only a live job's release (`409 job_not_live`).
    let job = job_get_tx(conn, tenant, input.job_id).await?;
    if job.status != "active" {
        return Err(OrganisationStoreError::JobNotLive { status: job.status });
    }
    let release = job_release_get_tx(conn, tenant, input.release_id).await?;
    if release.job_id != input.job_id {
        return Err(OrganisationStoreError::ReleaseJobMismatch);
    }
    // P4: applying a withdrawn release is refused with the named `409 release_withdrawn`.
    if release.status == "withdrawn" {
        return Err(OrganisationStoreError::ReleaseWithdrawn { id: release.id });
    }
    // The one deterministic pin-conflict detector runs on every apply/cut path; the read-only
    // preview reports the identical list.
    let conflicts = release_pin_conflicts(&release.release_snapshot);
    if !conflicts.is_empty() {
        return Err(OrganisationStoreError::PinConflict {
            release_id: Some(release.id),
            conflicts,
        });
    }
    // When the release declares its executor, the binding must agree: a procedure release cannot
    // be pinned as an internal_agent (or the reverse), whatever the binding's own fields say.
    if let Some(declared) = anatomy_of(&release.release_snapshot)?.executor_kind
        && declared != input.executor_kind
    {
        return Err(OrganisationStoreError::BindingKindMismatch {
            binding: input.executor_kind.as_str().to_owned(),
            release: declared.as_str().to_owned(),
        });
    }
    registry.validate(&BindingConfig {
        executor_kind: input.executor_kind.clone(),
        process_id: input.process_id,
        capability_agent_id: input.capability_agent_id,
    })?;
    ensure_executor_refs_tx(conn, tenant, input).await?;

    let sql = format!(
        "INSERT INTO job_binding
                (tenant_id, job_id, release_id, release_hash, release_snapshot,
                 capability_id, process_id, capability_agent_id, executor_kind, status, meta)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
         RETURNING {BINDING_COLUMNS}"
    );
    let row = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.job_id)
        .bind(release.id)
        .bind(&release.release_hash)
        .bind(&release.release_snapshot)
        .bind(input.capability_id)
        .bind(input.process_id)
        .bind(input.capability_agent_id)
        .bind(input.executor_kind.as_str())
        .bind(input.status.as_str())
        .bind(&input.meta)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row)
}

/// The FK checks the constraints cannot make tenant-safe on their own.
async fn ensure_executor_refs_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewBinding,
) -> Result<(), OrganisationStoreError> {
    for (id, table, label) in [
        (input.process_id, "process", "process"),
        (
            input.capability_agent_id,
            "capability_agent",
            "capability agent",
        ),
        (input.capability_id, "capability", "capability"),
    ] {
        let Some(id) = id else { continue };
        let sql = format!("SELECT EXISTS (SELECT 1 FROM {table} WHERE tenant_id = $1 AND id = $2)");
        let present: bool = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
            .bind(tenant.as_uuid())
            .bind(id)
            .fetch_one(&mut *conn)
            .await?;
        if !present {
            return Err(OrganisationStoreError::NotFound(label));
        }
    }
    Ok(())
}

/// Retire a binding.
///
/// P2 (#3356): a binding referenced by a live seat (`position.binding_id`, named `route <id>`)
/// or an enabled job-scoped `tool_binding` (`binding <id>`) is refused `409 in_use` with the
/// referrer named; a second retirement is `409 invalid_state` (`Terminal`). Retirement records
/// `meta.retirement` and tears down secrets scoped `job_binding:<id>` in the same transaction.
/// Existing runs keep their pinned binding history; new runs are refused `409 job_binding_stale`.
pub async fn job_binding_retire_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: i64,
) -> Result<BindingRow, OrganisationStoreError> {
    let lock_sql = format!(
        "SELECT {BINDING_COLUMNS} FROM job_binding
          WHERE tenant_id = $1 AND id = $2 FOR UPDATE"
    );
    let current: Option<BindingRow> = sqlx::query_as(sqlx::AssertSqlSafe(lock_sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    let current = current.ok_or(OrganisationStoreError::NotFound("binding"))?;
    if current.status == "retired" {
        return Err(OrganisationStoreError::Terminal {
            target: "binding",
            id,
            status: current.status,
        });
    }
    if current.version != expected_version {
        return Err(OrganisationStoreError::VersionMismatch("binding"));
    }
    let route: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM position
          WHERE tenant_id = $1 AND binding_id = $2 AND status <> 'closed'
          ORDER BY created_at, id
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?;
    if let Some(position_id) = route {
        return Err(OrganisationStoreError::InUse {
            target: "binding",
            id,
            referrer: format!("route {position_id}"),
        });
    }
    let tool_binding: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM tool_binding
          WHERE tenant_id = $1 AND job_binding_id = $2 AND enabled
          ORDER BY created_at, id
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?;
    if let Some(tool_binding_id) = tool_binding {
        return Err(OrganisationStoreError::InUse {
            target: "binding",
            id,
            referrer: format!("binding {tool_binding_id}"),
        });
    }
    let scope = format!("job_binding:{id}");
    sqlx::query("DELETE FROM secret WHERE tenant_id = $1 AND scope = $2")
        .bind(tenant.as_uuid())
        .bind(&scope)
        .execute(&mut *conn)
        .await?;
    let sql = format!(
        "UPDATE job_binding
            SET status = 'retired',
                meta = meta || jsonb_build_object('retirement', jsonb_build_object(
                    'retired_at', now())),
                version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $3
          RETURNING {BINDING_COLUMNS}"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(expected_version)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(OrganisationStoreError::VersionMismatch("binding"))
}

/// Activate a binding an approved gate names (v1-p44-2, SPEC_V2 §4.4).
///
/// Only a `draft` row flips, and the version moves with it so an `If-Match` taken before the
/// decision is stale rather than silently satisfied. An already-`active` binding is returned
/// unchanged — a replayed decision is not a second activation — and a `retired` row is **never**
/// resurrected: retirement is terminal, so a decision that lands late is a no-op instead of
/// undoing it. A row that does not exist in the tenant is `NotFound`.
pub async fn job_binding_activate_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<BindingRow, OrganisationStoreError> {
    let sql = format!(
        "UPDATE job_binding
            SET status = 'active', version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND status = 'draft'
          RETURNING {BINDING_COLUMNS}"
    );
    let row: Option<BindingRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    match row {
        Some(row) => Ok(row),
        None => job_binding_get_tx(conn, tenant, id).await,
    }
}

/// One binding.
pub async fn job_binding_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<BindingRow, OrganisationStoreError> {
    let sql = format!("SELECT {BINDING_COLUMNS} FROM job_binding WHERE tenant_id = $1 AND id = $2");
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(OrganisationStoreError::NotFound("binding"))
}

/// The executor agents a binding would leave unjustified under ADR 0028.
///
/// The ADR's trigger: the first active binding for a role authors the role's prompt section, and
/// a bound, authority-bearing agent left on the generic prompt is an unexplained authority. This
/// resolves the agents a run under the binding would execute — the direct agent, or the process's
/// agent steps — and returns the keys of those whose `params->>'role'` is blank. Empty when the
/// role holds no `job_authority` row (nothing to justify) or names no agent.
pub async fn role_prompt_gaps_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    binding: &BindingRow,
) -> Result<Vec<String>, sqlx::Error> {
    let family: Option<String> =
        sqlx::query_scalar("SELECT family FROM job_catalogue WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(binding.job_id)
            .fetch_optional(&mut *conn)
            .await?;
    let meta_role = binding
        .meta
        .get("meta_role")
        .and_then(Value::as_str)
        .filter(|role| !role.is_empty())
        .map(str::to_owned)
        .or_else(|| family.filter(|family| !family.is_empty()))
        .unwrap_or_default();
    if meta_role.is_empty() {
        return Ok(Vec::new());
    }
    let authorities: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM job_authority WHERE tenant_id = $1 AND meta_role = $2",
    )
    .bind(tenant.as_uuid())
    .bind(&meta_role)
    .fetch_one(&mut *conn)
    .await?;
    if authorities == 0 {
        return Ok(Vec::new());
    }
    let agent_ids: Vec<Uuid> = match binding.capability_agent_id {
        Some(agent) => vec![agent],
        None => match binding.process_id {
            Some(process_id) => {
                crate::process::process_agent_ids_tx(conn, tenant, process_id).await?
            }
            None => Vec::new(),
        },
    };
    if agent_ids.is_empty() {
        return Ok(Vec::new());
    }
    sqlx::query_scalar(
        "SELECT key FROM capability_agent
          WHERE tenant_id = $1 AND id = ANY($2)
            AND btrim(coalesce(params->>'role', '')) = ''
          ORDER BY key",
    )
    .bind(tenant.as_uuid())
    .bind(&agent_ids)
    .fetch_all(&mut *conn)
    .await
}

/// A job's bindings, newest first.
pub async fn job_bindings_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    job_id: Uuid,
) -> Result<Vec<BindingRow>, sqlx::Error> {
    let sql = format!(
        "SELECT {BINDING_COLUMNS} FROM job_binding
          WHERE tenant_id = $1 AND job_id = $2
          ORDER BY created_at DESC, id"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(job_id)
        .fetch_all(&mut *conn)
        .await
}

/// The tenant's active bindings as `(binding_id, capability_code)` routes (SPEC_V2 §7.3
/// job/capability routing). Ordered newest first, bounded to the 100 most recent bindings.
pub async fn active_bindings_routes_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<(Uuid, String)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT b.id, COALESCE(c.code, '')
           FROM job_binding b
           LEFT JOIN capability c ON c.tenant_id = b.tenant_id AND c.id = b.capability_id
          WHERE b.tenant_id = $1 AND b.status = 'active'
          ORDER BY b.created_at DESC, b.id DESC
          LIMIT 100",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await
}

/// The pin a run gets from a binding (P2.2).
///
/// Refuses a binding that is not `active` and a `requested_hash` that is not the binding's pin,
/// naming both hashes. The caller (the run store) turns this into
/// `RunStoreError::JobBindingStale` **before** the run INSERT.
pub async fn resolve_binding_pin_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    binding_id: Uuid,
    requested_hash: Option<&str>,
) -> Result<(Uuid, String, String), OrganisationStoreError> {
    let row: Option<(String, String, String, Value, Uuid, String)> = sqlx::query_as(
        "SELECT b.status, b.release_hash, b.executor_kind, b.release_snapshot, r.id, r.status
           FROM job_binding b
           JOIN job_release r ON r.id = b.release_id AND r.tenant_id = b.tenant_id
          WHERE b.tenant_id = $1 AND b.id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(binding_id)
    .fetch_optional(&mut *conn)
    .await?;
    let (status, binding_hash, executor_kind, release_snapshot, release_id, release_status) =
        row.ok_or(OrganisationStoreError::NotFound("binding"))?;
    // P4: applying a withdrawn release — even through an active binding — is the named
    // `409 release_withdrawn` and writes nothing.
    if release_status == "withdrawn" {
        return Err(OrganisationStoreError::ReleaseWithdrawn { id: release_id });
    }
    let conflicts = release_pin_conflicts(&release_snapshot);
    if !conflicts.is_empty() {
        return Err(OrganisationStoreError::PinConflict {
            release_id: Some(release_id),
            conflicts,
        });
    }
    let status: BindingStatus = status
        .parse()
        .map_err(OrganisationStoreError::UnknownStatus)?;
    let requested = requested_hash.unwrap_or(&binding_hash).to_owned();
    if !status.is_usable_for_new_runs() || requested != binding_hash {
        return Err(OrganisationStoreError::StaleRelease {
            binding_hash,
            requested_hash: requested,
        });
    }
    Ok((binding_id, binding_hash, executor_kind))
}

// ── the public snapshot section ───────────────────────────────────────────────────────────

#[derive(Debug, sqlx::FromRow)]
struct DepartmentSectionRow {
    id: Uuid,
    name: String,
    industry_id: Option<Uuid>,
    ordinal: Option<i32>,
    is_primary: bool,
}

/// The `organisation` section of `design-snapshot/v1` (P5.1).
///
/// Structural rows only: no secret values, no emails. A seat says whether it is vacant, never who
/// holds it. The job rows carry the keys the design
/// site already reads — the latest release's `anatomy` flattened
/// onto the row — so the site flips from fixtures to live without a rewrite.
pub async fn organisation_json_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Value, sqlx::Error> {
    let industries: Vec<IndustryRow> = industries_list_tx(&mut *conn, tenant).await?;
    let departments: Vec<DepartmentSectionRow> = sqlx::query_as(
        "SELECT id, name, industry_id, ordinal, is_primary
           FROM department
          WHERE tenant_id = $1
          ORDER BY industry_id NULLS LAST, ordinal NULLS LAST, name, id",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await?;
    let jobs: Vec<JobRow> = jobs_list_tx(
        &mut *conn,
        tenant,
        &JobListQuery {
            limit: i64::MAX,
            ..JobListQuery::default()
        },
    )
    .await?;
    let releases: Vec<ReleaseRow> = {
        let sql = format!(
            "SELECT {RELEASE_COLUMNS} FROM job_release
              WHERE tenant_id = $1 AND status <> 'withdrawn'
              ORDER BY job_id, created_at DESC, id"
        );
        sqlx::query_as(sqlx::AssertSqlSafe(sql))
            .bind(tenant.as_uuid())
            .fetch_all(&mut *conn)
            .await?
    };
    let bindings: Vec<BindingRow> = {
        let sql = format!(
            "SELECT {BINDING_COLUMNS} FROM job_binding
              WHERE tenant_id = $1
              ORDER BY job_id, created_at DESC, id"
        );
        sqlx::query_as(sqlx::AssertSqlSafe(sql))
            .bind(tenant.as_uuid())
            .fetch_all(&mut *conn)
            .await?
    };

    let mut job_rows = Vec::with_capacity(jobs.len());
    for job in &jobs {
        let placements = job_placements_tx(&mut *conn, tenant, job.id).await?;
        let latest_release = releases.iter().find(|row| row.job_id == job.id);
        let active_binding = bindings
            .iter()
            .find(|row| row.job_id == job.id && row.status == "active");
        let mut row = json!({
            "id": job.id,
            "key": job.job_key,
            "name": job.title,
            "family": job.family,
            "status": job.status,
            "industry_id": job.industry_id,
            "department_ids": placements.iter().map(|p| p.department_id).collect::<Vec<_>>(),
            "department_names": placements.iter().map(|p| p.department_name.clone()).collect::<Vec<_>>(),
            "release_hash": latest_release.map(|release| release.release_hash.clone()),
        });
        if let (Some(release), Some(object)) = (latest_release, row.as_object_mut())
            && let Some(anatomy) = release
                .release_snapshot
                .get("anatomy")
                .and_then(Value::as_object)
        {
            for (key, value) in anatomy {
                object.insert(key.clone(), value.clone());
            }
        }
        // The live binding is the authority on the executor kind; without one the release's
        // declared intent (anatomy.executor_kind) is what the page shows.
        if let (Some(binding), Some(object)) = (active_binding, row.as_object_mut()) {
            object.insert(
                "executor_kind".to_owned(),
                Value::String(binding.executor_kind.clone()),
            );
        }
        job_rows.push(row);
    }

    let job_keys: std::collections::BTreeMap<Uuid, &str> = jobs
        .iter()
        .map(|job| (job.id, job.job_key.as_str()))
        .collect();

    // T20 (§4.7): the seats with their one reporting line, and the RACI letters they carry.
    // `scripts/verify-project.py` judges T20's roles and decisions on these rows.
    let positions: Value = sqlx::query_scalar(
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.chain, t.title, t.id), '[]'::jsonb) FROM (
             SELECT p.id, p.chain, p.scope_kind,
                    COALESCE(p.department_id, p.portfolio_id, p.value_stream_id, p.programme_id,
                             p.tranche_id, p.project_id, p.team_id, p.work_package_id,
                             p.capability_id) AS scope_id,
                    p.job_id, p.parent_position_id, p.title, p.status,
                    p.holder_user_id IS NULL AS vacant
               FROM position p WHERE p.tenant_id = $1
         ) t",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&mut *conn)
    .await?;
    let raci_assignments: Value = sqlx::query_scalar(
        "SELECT COALESCE(jsonb_agg(to_jsonb(t)
                                   ORDER BY t.subject_kind, t.subject_id, t.letter, t.id),
                         '[]'::jsonb) FROM (
             SELECT id, subject_kind, subject_id, letter, position_id
               FROM raci_assignment WHERE tenant_id = $1
         ) t",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&mut *conn)
    .await?;

    Ok(json!({
        "positions": positions,
        "raci_assignments": raci_assignments,
        "industries": industries.iter().map(|row| json!({
            "id": row.id, "key": row.key, "name": row.name, "status": row.status,
        })).collect::<Vec<_>>(),
        "departments": departments.iter().map(|row| json!({
            "id": row.id,
            "name": row.name,
            "industry_id": row.industry_id,
            "ordinal": row.ordinal,
            "is_primary": row.is_primary,
        })).collect::<Vec<_>>(),
        "jobs": job_rows,
        "releases": releases.iter().map(|row| json!({
            "id": row.id,
            "job_id": row.job_id,
            "job_key": job_keys.get(&row.job_id),
            "release_hash": row.release_hash,
            "status": row.status,
            "version": row.version,
            "created_at": row.created_at,
        })).collect::<Vec<_>>(),
        "bindings": bindings.iter().map(|row| json!({
            "id": row.id,
            "job_id": row.job_id,
            "job_key": job_keys.get(&row.job_id),
            "release_hash": row.release_hash,
            "executor_kind": row.executor_kind,
            "status": row.status,
            "version": row.version,
            "process_id": row.process_id,
            "capability_agent_id": row.capability_agent_id,
            "capability_id": row.capability_id,
        })).collect::<Vec<_>>(),
    }))
}

// ── knowledge layers (SPEC_V2 §4.1) ──────────────────────────────────────────────────────

/// The levels a knowledge-layer row may sit at, in resolve order.
pub const LAYER_LEVELS: [&str; 5] = [
    "base",
    "industry",
    "department_archetype",
    "department",
    "job",
];

const LAYER_COLUMNS: &str = "id, level, industry_id, department_id, job_id, kind, value, required, version, created_at, \
     updated_at";

/// One authored knowledge-layer row (migration `0072`).
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct LayerRow {
    /// Row id.
    pub id: Uuid,
    /// `base | industry | department_archetype | department | job`.
    pub level: String,
    /// The industry an `industry` row scopes to.
    pub industry_id: Option<Uuid>,
    /// The department an archetype or department row scopes to.
    pub department_id: Option<Uuid>,
    /// The job a `job` row scopes to.
    pub job_id: Option<Uuid>,
    /// The knowledge kind.
    pub kind: String,
    /// The value this layer sets, when it sets one.
    pub value: Option<Value>,
    /// Whether the layer requires the kind.
    pub required: bool,
    /// The row's bookkeeping version.
    pub version: i64,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

/// What `organisation_layers.set` writes: one row's value and/or requirement.
#[derive(Clone, Debug)]
pub struct LayerSet {
    /// The level.
    pub level: String,
    /// The industry scope, for `industry`.
    pub industry_id: Option<Uuid>,
    /// The department scope, for `department_archetype` and `department`.
    pub department_id: Option<Uuid>,
    /// The job scope, for `job`.
    pub job_id: Option<Uuid>,
    /// The knowledge kind.
    pub kind: String,
    /// The value, when the layer sets one.
    pub value: Option<Value>,
    /// Whether the layer requires the kind.
    pub required: bool,
}

/// Author one layer: insert, or bump the version of the live row for the same scope and kind.
pub async fn set_layer_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    layer: &LayerSet,
) -> Result<LayerRow, OrganisationStoreError> {
    match layer.level.as_str() {
        "base" => {}
        "industry" => {
            industry_get_tx(conn, tenant, layer.industry_id.unwrap_or_default()).await?;
        }
        "department_archetype" | "department" => {
            let present: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM department WHERE tenant_id = $1 AND id = $2)",
            )
            .bind(tenant.as_uuid())
            .bind(layer.department_id.unwrap_or_default())
            .fetch_one(&mut *conn)
            .await?;
            if !present {
                return Err(OrganisationStoreError::NotFound("department"));
            }
        }
        "job" => {
            job_get_tx(conn, tenant, layer.job_id.unwrap_or_default()).await?;
        }
        other => return Err(OrganisationStoreError::UnknownLayerLevel(other.to_owned())),
    }
    let sql = format!(
        "INSERT INTO organisation_layer
             (tenant_id, level, industry_id, department_id, job_id, kind, value, required)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
         ON CONFLICT (tenant_id, level, industry_id, department_id, job_id, kind) DO UPDATE
            SET value = EXCLUDED.value,
                required = EXCLUDED.required,
                version = organisation_layer.version + 1,
                updated_at = now()
         RETURNING {LAYER_COLUMNS}"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(&layer.level)
        .bind(layer.industry_id)
        .bind(layer.department_id)
        .bind(layer.job_id)
        .bind(&layer.kind)
        .bind(&layer.value)
        .bind(layer.required)
        .fetch_one(&mut *conn)
        .await
        .map_err(OrganisationStoreError::Database)
}

/// The tenant's layer rows, narrowed by any of level and the three scopes.
pub async fn layers_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    level: Option<&str>,
    industry_id: Option<Uuid>,
    department_id: Option<Uuid>,
    job_id: Option<Uuid>,
) -> Result<Vec<LayerRow>, sqlx::Error> {
    let sql = format!(
        "SELECT {LAYER_COLUMNS} FROM organisation_layer
          WHERE tenant_id = $1
            AND ($2::text IS NULL OR level = $2)
            AND ($3::uuid IS NULL OR industry_id = $3)
            AND ($4::uuid IS NULL OR department_id = $4)
            AND ($5::uuid IS NULL OR job_id = $5)
          ORDER BY level, kind, id"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(level)
        .bind(industry_id)
        .bind(department_id)
        .bind(job_id)
        .fetch_all(&mut *conn)
        .await
}

/// One kind's state while the layers are merged.
#[derive(Default)]
struct LayerMerge {
    value: Option<Value>,
    required: bool,
    level: Option<String>,
    source: Option<String>,
}

fn merge_layer(merged: &mut BTreeMap<String, LayerMerge>, row: &LayerRow, source: &str) {
    let entry = merged.entry(row.kind.clone()).or_default();
    entry.required |= row.required;
    if let Some(value) = &row.value {
        entry.value = Some(value.clone());
        entry.level = Some(row.level.clone());
        entry.source = Some(source.to_owned());
    }
}

/// Resolve the job's knowledge layers in SPEC_V2 §4.1's order — base → industry → department
/// archetype → each department in declared order → job — and refuse what §4.1 forbids: a required
/// kind with no value (`409 release_not_ready`) or siblings that disagree (`422
/// department_conflict`) unless a job-layer row sets the kind.
pub async fn resolve_layers_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    job_id: Uuid,
) -> Result<BTreeMap<String, Value>, OrganisationStoreError> {
    let job = job_get_tx(conn, tenant, job_id).await?;
    let industry = industry_get_tx(conn, tenant, job.industry_id).await?;
    let placements = job_placements_tx(conn, tenant, job_id).await?;
    let department_ids: Vec<Uuid> = placements.iter().map(|row| row.department_id).collect();

    // A department's archetype is its parent, one level up; a top-level department has none.
    let parents: Vec<(Uuid, Option<Uuid>)> = if department_ids.is_empty() {
        Vec::new()
    } else {
        sqlx::query_as("SELECT id, parent_id FROM department WHERE tenant_id = $1 AND id = ANY($2)")
            .bind(tenant.as_uuid())
            .bind(&department_ids)
            .fetch_all(&mut *conn)
            .await?
    };
    let archetype_of: HashMap<Uuid, Uuid> = parents
        .iter()
        .filter_map(|(id, parent)| parent.map(|parent| (*id, parent)))
        .collect();
    let mut archetype_ids: Vec<Uuid> = archetype_of.values().copied().collect();
    archetype_ids.sort_unstable();
    archetype_ids.dedup();
    let archetype_names: HashMap<Uuid, String> = if archetype_ids.is_empty() {
        HashMap::new()
    } else {
        sqlx::query_as::<_, (Uuid, String)>(
            "SELECT id, name FROM department WHERE tenant_id = $1 AND id = ANY($2)",
        )
        .bind(tenant.as_uuid())
        .bind(&archetype_ids)
        .fetch_all(&mut *conn)
        .await?
        .into_iter()
        .collect()
    };

    let base: Vec<LayerRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {LAYER_COLUMNS} FROM organisation_layer
          WHERE tenant_id = $1 AND level = 'base' ORDER BY kind, id"
    )))
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await?;
    let industry_rows: Vec<LayerRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {LAYER_COLUMNS} FROM organisation_layer
          WHERE tenant_id = $1 AND level = 'industry' AND industry_id = $2 ORDER BY kind, id"
    )))
    .bind(tenant.as_uuid())
    .bind(industry.id)
    .fetch_all(&mut *conn)
    .await?;
    let archetype_rows: Vec<LayerRow> = if archetype_ids.is_empty() {
        Vec::new()
    } else {
        sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "SELECT {LAYER_COLUMNS} FROM organisation_layer
              WHERE tenant_id = $1 AND level = 'department_archetype'
                AND department_id = ANY($2) ORDER BY kind, id"
        )))
        .bind(tenant.as_uuid())
        .bind(&archetype_ids)
        .fetch_all(&mut *conn)
        .await?
    };
    let department_rows: Vec<LayerRow> = if department_ids.is_empty() {
        Vec::new()
    } else {
        sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "SELECT {LAYER_COLUMNS} FROM organisation_layer
              WHERE tenant_id = $1 AND level = 'department'
                AND department_id = ANY($2) ORDER BY kind, id"
        )))
        .bind(tenant.as_uuid())
        .bind(&department_ids)
        .fetch_all(&mut *conn)
        .await?
    };
    let job_rows: Vec<LayerRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {LAYER_COLUMNS} FROM organisation_layer
          WHERE tenant_id = $1 AND level = 'job' AND job_id = $2 ORDER BY kind, id"
    )))
    .bind(tenant.as_uuid())
    .bind(job_id)
    .fetch_all(&mut *conn)
    .await?;

    let mut merged: BTreeMap<String, LayerMerge> = BTreeMap::new();
    let mut department_values: HashMap<String, Vec<(String, Value)>> = HashMap::new();
    let mut job_value_kinds: BTreeSet<String> = BTreeSet::new();
    for row in &base {
        merge_layer(&mut merged, row, "base");
    }
    for row in &industry_rows {
        merge_layer(&mut merged, row, &industry.key);
    }
    for placement in &placements {
        if let Some(archetype) = archetype_of.get(&placement.department_id) {
            let source = archetype_names
                .get(archetype)
                .map(String::as_str)
                .unwrap_or("archetype");
            for row in archetype_rows
                .iter()
                .filter(|row| row.department_id == Some(*archetype))
            {
                merge_layer(&mut merged, row, source);
            }
        }
        for row in department_rows
            .iter()
            .filter(|row| row.department_id == Some(placement.department_id))
        {
            merge_layer(&mut merged, row, &placement.department_name);
            if let Some(value) = &row.value {
                department_values
                    .entry(row.kind.clone())
                    .or_default()
                    .push((placement.department_name.clone(), value.clone()));
            }
        }
    }
    for row in &job_rows {
        merge_layer(&mut merged, row, &job.job_key);
        if row.value.is_some() {
            job_value_kinds.insert(row.kind.clone());
        }
    }

    for (kind, values) in &department_values {
        let first = &values[0].1;
        if values.iter().any(|(_, value)| value != first) && !job_value_kinds.contains(kind) {
            return Err(OrganisationStoreError::LayerDepartmentConflict {
                kind: kind.clone(),
                departments: values.iter().map(|(name, _)| name.clone()).collect(),
            });
        }
    }

    let department_label = placements
        .iter()
        .find(|row| row.is_primary)
        .map(|row| row.department_name.clone())
        .unwrap_or_else(|| job.job_key.clone());
    for (kind, state) in &merged {
        if state.required && state.value.is_none() {
            return Err(OrganisationStoreError::LayerReleaseNotReady {
                kind: kind.clone(),
                department: department_label.clone(),
            });
        }
    }

    let mut layers: BTreeMap<String, Value> = BTreeMap::new();
    for (kind, state) in merged {
        if let Some(value) = state.value {
            layers.insert(
                kind,
                json!({
                    "value": value,
                    "required": state.required,
                    "level": state.level,
                    "source": state.source,
                }),
            );
        }
    }
    Ok(layers)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn placement(ordinal: i32, primary: bool) -> PlacementIn {
        PlacementIn {
            department_id: Uuid::nil(),
            ordinal,
            is_primary: primary,
        }
    }

    #[test]
    fn a_contiguous_placement_needs_one_primary() {
        assert!(placement_is_contiguous(&[
            placement(1, true),
            placement(2, false)
        ]));
        assert!(!placement_is_contiguous(&[placement(1, false)]));
        assert!(!placement_is_contiguous(&[
            placement(1, true),
            placement(3, false)
        ]));
        assert!(!placement_is_contiguous(&[
            placement(2, true),
            placement(1, false)
        ]));
        assert!(!placement_is_contiguous(&[]));
    }

    #[test]
    fn the_compiled_snapshot_is_deterministic() {
        // The compile path is DB-backed; the pure property is that the canonical hash of the
        // same JSON is stable and includes the anatomy verbatim.
        let snapshot = json!({
            "job_key": "backend_engineer",
            "title": "Backend engineer",
            "family": "engineering",
            "industry": {"key": "software", "name": "Software"},
            "departments": [{"name": "delivery", "ordinal": 1, "is_primary": true}],
            "anatomy": {"charter": "Build the service", "limits": {"max_iterations": 3}},
        });
        assert_eq!(release_hash(&snapshot), release_hash(&snapshot.clone()));
        assert_eq!(
            snapshot.get("anatomy").and_then(|a| a.get("charter")),
            Some(&json!("Build the service"))
        );
    }
}
