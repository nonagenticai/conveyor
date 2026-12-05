#![forbid(unsafe_code)]
//! `programmes.*` — S03's `programme` table (S08 Part A §5.2).
//!
//! Programmes are the one portfolio family with no table of their own: the rows already exist
//! for `projects.create` to roll up to, and this surface is their read and write path. There is
//! **no delete** — a programme with projects is not removed (S08 §5.2 lists four actions).
//!
//! `programme.name` is unique per tenant (`programme_tenant_name_key`), so a duplicate create
//! is the store's `409`, never a second row.

use conveyor_store as store;
use conveyor_store::portfolio::{
    NewProgrammeRow, NewProgrammeStreamRow, PortfolioPage, ProgrammeBaselineRecord, ProgrammePatch,
    ProgrammeRecord, ProgrammeStreamRecord, StreamMatrix, approve_programme_baseline_tx,
    assign_project_stream_tx, assign_project_tranche_tx, create_stream_tx,
    get_programme_baseline_tx, get_programme_tx, list_programme_baselines_tx, list_programmes_tx,
    list_streams_tx, retire_stream_tx, stream_matrix_tx, take_programme_baseline_tx,
    update_programme_tx,
};
use serde_json::Value;
use sqlx::PgConnection;

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

use super::{
    IdIn, MatrixCellOut, MatrixProjectOut, MatrixStreamOut, MembershipOut, Page,
    ProgrammeBaselineApproveIn, ProgrammeBaselineListIn, ProgrammeBaselineOut,
    ProgrammeBaselineTakeIn, ProgrammeCreateIn, ProgrammeListIn, ProgrammeOut, ProgrammeRefreshIn,
    ProgrammeRefreshOut, ProgrammeUpdateIn, StreamAssignIn, StreamCreateIn, StreamListIn,
    StreamMatrixIn, StreamMatrixOut, StreamOut, StreamRetireIn, TrancheAssignIn,
    UnassignedProjectOut, emit_portfolio_event, etag_of, invalid, portfolio_error,
    require_precondition_with, trimmed, version_i64,
};

/// One programme as every action of this family returns it.
fn programme_out(record: &ProgrammeRecord) -> ProgrammeOut {
    ProgrammeOut {
        id: record.id.to_string(),
        portfolio_id: record.portfolio_id.to_string(),
        name: record.name.clone(),
        status: record.status.clone(),
        owner_user_id: record.owner_user_id.map(|id| id.to_string()),
        shared_config: record.shared_config.clone(),
        version: version_i64(record.version),
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

/// A shared configuration from the wire: `{}` when absent, a 422 when it violates the
/// column's shape.
fn shared_config_value(value: Option<Value>) -> Result<Value, ActionError> {
    let value = value.unwrap_or_else(|| serde_json::json!({}));
    validate_shared_config(&value)?;
    Ok(value)
}

/// The shape migration 0070's `programme_shared_config_shape` enforces: an object, a `values`
/// object when the member is present, and a `locked` array when it is. Refused here as a `422`
/// naming `shared_config`, so a malformed document is a caller error rather than the store's
/// constraint violation surfacing as a `500`. Create and update share this one check.
fn validate_shared_config(value: &Value) -> Result<(), ActionError> {
    let Some(object) = value.as_object() else {
        return Err(invalid(
            "shared_config",
            "shared_config_invalid",
            "must be a JSON object",
        ));
    };
    if object
        .get("values")
        .is_some_and(|values| !values.is_object())
    {
        return Err(invalid(
            "shared_config",
            "shared_config_invalid",
            "`values` must be a JSON object",
        ));
    }
    if object
        .get("locked")
        .is_some_and(|locked| !locked.is_array())
    {
        return Err(invalid(
            "shared_config",
            "shared_config_invalid",
            "`locked` must be an array",
        ));
    }
    Ok(())
}

/// The update form: `None` leaves the column alone, `Some` is validated.
fn shared_config_patch(value: Option<Value>) -> Result<Option<Value>, ActionError> {
    match value {
        Some(value) => Ok(Some(shared_config_value(Some(value))?)),
        None => Ok(None),
    }
}

/// The representation a `412` hands back.
fn programme_json(record: &ProgrammeRecord) -> Value {
    serde_json::to_value(programme_out(record)).unwrap_or(Value::Null)
}

/// Read one programme or `404`.
async fn read_programme(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    id: uuid::Uuid,
) -> Result<ProgrammeRecord, ActionError> {
    get_programme_tx(&mut *conn, ctx.tenant, id)
        .await
        .map_err(|error| portfolio_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("such programme"))
}

/// Create a programme.
#[crate::action(
    name = "programmes.create",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn programmes_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProgrammeCreateIn,
) -> Result<HandlerOutput<ProgrammeOut>, ActionError> {
    let action = ctx.action;
    let name = input.name.trim();
    if name.is_empty() {
        return Err(invalid("name", "required", "must not be empty"));
    }
    let shared_config = shared_config_value(input.shared_config)?;
    let record = store::portfolio::create_programme_tx(
        &mut *tx,
        ctx.tenant,
        &NewProgrammeRow {
            name: name.to_owned(),
            status: trimmed(input.status),
            owner_user_id: input.owner_user_id,
            portfolio_id: input.portfolio_id,
            shared_config,
        },
    )
    .await
    .map_err(|error| portfolio_error(error, action))?;
    emit_portfolio_event(
        &mut *tx,
        &ctx,
        "programme",
        "programme",
        record.id,
        "created",
    )
    .await?;

    Ok(HandlerOutput::created(programme_out(&record))
        .with_etag(etag_of(version_i64(record.version))))
}

/// Read one programme.
#[crate::action(
    name = "programmes.get",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn programmes_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IdIn,
) -> Result<HandlerOutput<ProgrammeOut>, ActionError> {
    let record = read_programme(&mut *tx, &ctx, input.id).await?;
    Ok(HandlerOutput::ok(programme_out(&record)).with_etag(etag_of(version_i64(record.version))))
}

/// Edit a programme; `If-Match` is required and a stale version writes nothing.
#[crate::action(
    name = "programmes.update",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn programmes_update(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProgrammeUpdateIn,
) -> Result<HandlerOutput<ProgrammeOut>, ActionError> {
    let action = ctx.action;
    let before = read_programme(&mut *tx, &ctx, input.id).await?;
    let expected = require_precondition_with(&ctx, action, programme_json(&before))?;

    let name = match input.name {
        Some(name) => {
            let name = name.trim();
            if name.is_empty() {
                return Err(invalid("name", "required", "must not be empty"));
            }
            Some(name.to_owned())
        }
        None => None,
    };
    let patch = ProgrammePatch {
        name,
        status: trimmed(input.status),
        owner_user_id: input.owner_user_id,
        portfolio_id: input.portfolio_id,
        shared_config: shared_config_patch(input.shared_config)?,
    };

    let after = match update_programme_tx(&mut *tx, ctx.tenant, input.id, expected, &patch).await {
        Ok(record) => record,
        Err(store::portfolio::PortfolioStoreError::VersionMismatch { current }) => {
            // The row moved between our read and the store's lock. Nothing was written; re-read
            // so the `412` still carries the current representation (CONTRACT §3).
            return match get_programme_tx(&mut *tx, ctx.tenant, input.id)
                .await
                .map_err(|error| portfolio_error(error, action))?
            {
                Some(latest) => Err(ActionError::precondition_with(
                    programme_json(&latest),
                    format!(
                        "{action}: the programme is at version {}, not the version the caller \
                         supplied",
                        current.get()
                    ),
                )),
                None => Err(ActionError::resource_not_found("such programme")),
            };
        }
        Err(error) => return Err(portfolio_error(error, action)),
    };
    emit_portfolio_event(
        &mut *tx,
        &ctx,
        "programme",
        "programme",
        after.id,
        "updated",
    )
    .await?;

    Ok(HandlerOutput::ok(programme_out(&after)).with_etag(etag_of(version_i64(after.version))))
}

/// One page of programmes, newest `updated_at` first.
#[crate::action(
    name = "programmes.list",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn programmes_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProgrammeListIn,
) -> Result<Page<ProgrammeOut>, ActionError> {
    let page = PortfolioPage {
        cursor: input.page.cursor,
        limit: store::actions::clamp_limit(input.page.limit),
    };
    let (rows, next_cursor) = list_programmes_tx(&mut *tx, ctx.tenant, &page)
        .await
        .map_err(|error| portfolio_error(error, ctx.action))?;
    Ok(Page {
        items: rows.iter().map(programme_out).collect(),
        next_cursor,
    })
}

/// One programme baseline as every `programmes.baseline*` action returns it.
fn baseline_out(record: &ProgrammeBaselineRecord) -> ProgrammeBaselineOut {
    ProgrammeBaselineOut {
        id: record.id.to_string(),
        programme_id: record.programme_id.to_string(),
        kind: record.kind.clone(),
        snapshot: record.snapshot.clone(),
        taken_at: record.taken_at,
        taken_by: record.taken_by.to_string(),
        approved_by: record.approved_by.map(|id| id.to_string()),
        version: version_i64(record.version),
        created_at: record.created_at,
    }
}

/// Freeze the programme's management, governance or boundary baseline.
#[crate::action(
    name = "programmes.baseline",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn programmes_baseline(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProgrammeBaselineTakeIn,
) -> Result<HandlerOutput<ProgrammeBaselineOut>, ActionError> {
    let action = ctx.action;
    let record = take_programme_baseline_tx(
        &mut *tx,
        ctx.tenant,
        input.programme_id,
        input.kind.trim(),
        ctx.actor_id,
    )
    .await
    .map_err(|error| portfolio_error(error, action))?;
    emit_portfolio_event(
        &mut *tx,
        &ctx,
        "programme_baseline",
        "programme",
        record.id,
        "created",
    )
    .await?;

    Ok(HandlerOutput::created(baseline_out(&record))
        .with_etag(etag_of(version_i64(record.version))))
}

/// Approve a baseline; the approver must be distinct from the taker.
#[crate::action(
    name = "programmes.baseline_approve",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn programmes_baseline_approve(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProgrammeBaselineApproveIn,
) -> Result<HandlerOutput<ProgrammeBaselineOut>, ActionError> {
    let action = ctx.action;
    let current = get_programme_baseline_tx(&mut *tx, ctx.tenant, input.baseline_id)
        .await
        .map_err(|error| portfolio_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such programme baseline"))?;
    if current.taken_by == ctx.actor_id {
        return Err(ActionError::new(
            409,
            "self_approval",
            "the baseline's taker cannot approve it: a distinct approver is required",
        ));
    }
    if current.approved_by.is_some() {
        return Err(ActionError::new(
            409,
            "already_approved",
            "the baseline already carries an approver",
        ));
    }
    let record =
        approve_programme_baseline_tx(&mut *tx, ctx.tenant, input.baseline_id, ctx.actor_id)
            .await
            .map_err(|error| portfolio_error(error, action))?;
    emit_portfolio_event(
        &mut *tx,
        &ctx,
        "programme_baseline",
        "programme",
        record.id,
        "updated",
    )
    .await?;

    Ok(HandlerOutput::ok(baseline_out(&record)).with_etag(etag_of(version_i64(record.version))))
}

/// One programme's baselines, newest first.
#[crate::action(
    name = "programmes.baselines_list",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn programmes_baselines_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProgrammeBaselineListIn,
) -> Result<Page<ProgrammeBaselineOut>, ActionError> {
    let records = list_programme_baselines_tx(&mut *tx, ctx.tenant, input.programme_id)
        .await
        .map_err(|error| portfolio_error(error, ctx.action))?;
    Ok(Page {
        items: records.iter().map(baseline_out).collect(),
        next_cursor: None,
    })
}

/// Re-apply the image's embedded buildout programme to the caller's tenant.
///
/// The programme's truth is generated in the repository (`seed/programme.json` by
/// `scripts/build-programme-seed.py`) and compiled into the image, but the tenant's rows only
/// change when the seed is applied. `migrate --seed` is the operator's CLI path; this action is
/// the console's, so the live programme can be refreshed without a pod step. It is idempotent:
/// a second call creates nothing and reports every row skipped. The seed owns the `meta` keys it
/// names and preserves the others a later job wrote.
#[crate::action(
    name = "programmes.refresh",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = true,
    timeout_ms = 60000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn programmes_refresh(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    _input: ProgrammeRefreshIn,
) -> Result<ProgrammeRefreshOut, ActionError> {
    let counts = store::seed_programme::seed_programme_tx(&mut *tx, ctx.tenant)
        .await
        .map_err(|error| {
            tracing::error!(%error, "apply the embedded programme seed");
            ActionError::internal()
        })?;
    Ok(ProgrammeRefreshOut {
        created: counts.created,
        updated: counts.updated,
        skipped: counts.skipped,
        boards_created: counts.boards_created,
    })
}

// ── programme streams, membership and the stream × tranche matrix (T10; issue #1592) ────

fn stream_out(record: &ProgrammeStreamRecord) -> StreamOut {
    StreamOut {
        id: record.id.to_string(),
        programme_id: record.programme_id.to_string(),
        code: record.code.clone(),
        title: record.title.clone(),
        owner_job_id: record.owner_job_id.to_string(),
        status: record.status.clone(),
        version: version_i64(record.version),
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

fn membership_out(
    kind: &str,
    id: uuid::Uuid,
    project_id: uuid::Uuid,
    target_id: uuid::Uuid,
    joined_on: chrono::NaiveDate,
    left_on: Option<chrono::NaiveDate>,
) -> MembershipOut {
    MembershipOut {
        id: id.to_string(),
        kind: kind.to_owned(),
        project_id: project_id.to_string(),
        target_id: target_id.to_string(),
        joined_on,
        left_on,
    }
}

fn matrix_out(matrix: &StreamMatrix) -> StreamMatrixOut {
    StreamMatrixOut {
        programme_id: matrix.programme_id.to_string(),
        tranches: matrix.tranches.clone(),
        streams: matrix
            .streams
            .iter()
            .map(|stream| MatrixStreamOut {
                id: stream.id.to_string(),
                code: stream.code.clone(),
                title: stream.title.clone(),
                status: stream.status.clone(),
                cells: stream
                    .cells
                    .iter()
                    .map(|cell| MatrixCellOut {
                        tranche: cell.tranche,
                        projects: cell
                            .projects
                            .iter()
                            .map(|project| MatrixProjectOut {
                                id: project.id.to_string(),
                                key: project.key.clone(),
                                name: project.name.clone(),
                            })
                            .collect(),
                    })
                    .collect(),
            })
            .collect(),
        unassigned: matrix
            .unassigned
            .iter()
            .map(|project| UnassignedProjectOut {
                id: project.id.to_string(),
                key: project.key.clone(),
                name: project.name.clone(),
                missing: project.missing.iter().map(|m| (*m).to_owned()).collect(),
            })
            .collect(),
    }
}

/// Create one programme stream.
#[crate::action(
    name = "programmes.stream_create",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn programmes_stream_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: StreamCreateIn,
) -> Result<HandlerOutput<StreamOut>, ActionError> {
    let code = input.code.trim();
    if code.is_empty() {
        return Err(invalid("code", "required", "must not be empty"));
    }
    let title = input.title.trim();
    if title.is_empty() {
        return Err(invalid("title", "required", "must not be empty"));
    }
    let record = create_stream_tx(
        &mut *tx,
        ctx.tenant,
        &NewProgrammeStreamRow {
            programme_id: input.programme_id,
            code: code.to_owned(),
            title: title.to_owned(),
            owner_job_id: input.owner_job_id,
        },
    )
    .await
    .map_err(|error| portfolio_error(error, ctx.action))?;
    emit_portfolio_event(
        &mut *tx,
        &ctx,
        "programme_stream",
        "programme_stream",
        record.id,
        "created",
    )
    .await?;
    Ok(HandlerOutput::created(stream_out(&record)).with_etag(etag_of(version_i64(record.version))))
}

/// List one programme's streams.
#[crate::action(
    name = "programmes.stream_list",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn programmes_stream_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: StreamListIn,
) -> Result<Page<StreamOut>, ActionError> {
    let records = list_streams_tx(&mut *tx, ctx.tenant, input.programme_id)
        .await
        .map_err(|error| portfolio_error(error, ctx.action))?;
    Ok(Page {
        items: records.iter().map(stream_out).collect(),
        next_cursor: None,
    })
}

/// Retire one stream.
#[crate::action(
    name = "programmes.stream_retire",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn programmes_stream_retire(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: StreamRetireIn,
) -> Result<HandlerOutput<StreamOut>, ActionError> {
    let record = retire_stream_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| portfolio_error(error, ctx.action))?;
    emit_portfolio_event(
        &mut *tx,
        &ctx,
        "programme_stream",
        "programme_stream",
        record.id,
        "retired",
    )
    .await?;
    Ok(HandlerOutput::ok(stream_out(&record)).with_etag(etag_of(version_i64(record.version))))
}

/// Assign a project to a stream of its own programme; a repeat is idempotent.
#[crate::action(
    name = "programmes.stream_assign",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn programmes_stream_assign(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: StreamAssignIn,
) -> Result<HandlerOutput<MembershipOut>, ActionError> {
    let (record, created) =
        assign_project_stream_tx(&mut *tx, ctx.tenant, input.project_id, input.stream_id)
            .await
            .map_err(|error| portfolio_error(error, ctx.action))?;
    if created {
        emit_portfolio_event(
            &mut *tx,
            &ctx,
            "project_stream_membership",
            "project_stream_membership",
            record.id,
            "created",
        )
        .await?;
    }
    let out = membership_out(
        "stream",
        record.id,
        record.project_id,
        record.stream_id,
        record.joined_on,
        record.left_on,
    );
    Ok(if created {
        HandlerOutput::created(out)
    } else {
        HandlerOutput::ok(out)
    })
}

/// Assign a project to a tranche of its own programme; a repeat is idempotent.
#[crate::action(
    name = "programmes.tranche_assign",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn programmes_tranche_assign(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: TrancheAssignIn,
) -> Result<HandlerOutput<MembershipOut>, ActionError> {
    let (record, created) =
        assign_project_tranche_tx(&mut *tx, ctx.tenant, input.project_id, input.tranche_id)
            .await
            .map_err(|error| portfolio_error(error, ctx.action))?;
    if created {
        emit_portfolio_event(
            &mut *tx,
            &ctx,
            "project_tranche_membership",
            "project_tranche_membership",
            record.id,
            "created",
        )
        .await?;
    }
    let out = membership_out(
        "tranche",
        record.id,
        record.project_id,
        record.tranche_id,
        record.joined_on,
        record.left_on,
    );
    Ok(if created {
        HandlerOutput::created(out)
    } else {
        HandlerOutput::ok(out)
    })
}

/// Read one programme's stream × tranche matrix, including the blanks and the unassigned.
#[crate::action(
    name = "programmes.stream_matrix",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn programmes_stream_matrix(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: StreamMatrixIn,
) -> Result<HandlerOutput<StreamMatrixOut>, ActionError> {
    let matrix = stream_matrix_tx(&mut *tx, ctx.tenant, input.programme_id)
        .await
        .map_err(|error| portfolio_error(error, ctx.action))?;
    Ok(HandlerOutput::ok(matrix_out(&matrix)))
}
