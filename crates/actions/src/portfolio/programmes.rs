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
    MatrixProject, MatrixTranche, NewProgrammeRow, NewStreamRow, PortfolioPage,
    ProgrammeBaselineRecord, ProgrammePatch, ProgrammeRecord, StreamMatrix, StreamMembershipRecord,
    StreamRecord, TrancheMembershipRecord, approve_programme_baseline_tx, assign_project_stream_tx,
    assign_project_tranche_tx, create_stream_tx, get_programme_baseline_tx, get_programme_tx,
    get_stream_tx, list_programme_baselines_tx, list_programmes_tx, list_streams_tx,
    retire_stream_tx, stream_matrix_tx, take_programme_baseline_tx, unassign_project_stream_tx,
    unassign_project_tranche_tx, update_programme_tx,
};
use serde_json::Value;
use sqlx::PgConnection;

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

use super::{
    IdIn, Page, ProgrammeBaselineApproveIn, ProgrammeBaselineListIn, ProgrammeBaselineOut,
    ProgrammeBaselineTakeIn, ProgrammeConfigIn, ProgrammeConfigOut, ProgrammeConfigSetIn,
    ProgrammeCreateIn, ProgrammeListIn, ProgrammeMatrixCellOut, ProgrammeMatrixProjectOut,
    ProgrammeMatrixTrancheOut, ProgrammeOut, ProgrammeProjectAssignIn,
    ProgrammeProjectAssignmentOut, ProgrammeProjectUnassignIn, ProgrammeRefreshIn,
    ProgrammeRefreshOut, ProgrammeStreamCreateIn, ProgrammeStreamListIn, ProgrammeStreamMatrixIn,
    ProgrammeStreamMatrixOut, ProgrammeStreamMembershipOut, ProgrammeStreamOut,
    ProgrammeTrancheMembershipOut, ProgrammeUpdateIn, emit_portfolio_event, etag_of, invalid,
    portfolio_error, require_precondition_with, trimmed, version_i64,
};

/// One programme as every action of this family returns it.
fn programme_out(record: &ProgrammeRecord) -> ProgrammeOut {
    ProgrammeOut {
        id: record.id.to_string(),
        portfolio_id: record.portfolio_id.to_string(),
        value_stream_id: record.value_stream_id.to_string(),
        name: record.name.clone(),
        status: record.status.clone(),
        owner_user_id: record.owner_user_id.map(|id| id.to_string()),
        shared_config: record.shared_config.clone(),
        version: version_i64(record.version),
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

/// One stream as the `programmes.stream_*` actions return it.
fn stream_out(record: &StreamRecord) -> ProgrammeStreamOut {
    ProgrammeStreamOut {
        id: record.id.to_string(),
        programme_id: record.programme_id.to_string(),
        code: record.code.clone(),
        title: record.title.clone(),
        owner_job_id: record.owner_job_id.map(|id| id.to_string()),
        retired_at: record.retired_at,
        version: version_i64(record.version),
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

/// One active stream membership as the assignment answer returns it.
fn stream_membership_out(record: &StreamMembershipRecord) -> ProgrammeStreamMembershipOut {
    ProgrammeStreamMembershipOut {
        id: record.id.to_string(),
        project_id: record.project_id.to_string(),
        stream_id: record.stream_id.to_string(),
        effective_from: record.effective_from,
        effective_to: record.effective_to,
    }
}

/// One active tranche membership as the assignment answer returns it.
fn tranche_membership_out(record: &TrancheMembershipRecord) -> ProgrammeTrancheMembershipOut {
    ProgrammeTrancheMembershipOut {
        id: record.id.to_string(),
        project_id: record.project_id.to_string(),
        tranche_id: record.tranche_id.to_string(),
        effective_from: record.effective_from,
        effective_to: record.effective_to,
    }
}

/// One matrix tranche column.
fn matrix_tranche_out(record: &MatrixTranche) -> ProgrammeMatrixTrancheOut {
    ProgrammeMatrixTrancheOut {
        id: record.id.to_string(),
        number: record.number,
        state: record.state.clone(),
    }
}

/// One project of a matrix cell or the unassigned list.
fn matrix_project_out(record: &MatrixProject) -> ProgrammeMatrixProjectOut {
    ProgrammeMatrixProjectOut {
        id: record.id.to_string(),
        key: record.key.clone(),
        name: record.name.clone(),
    }
}

/// The matrix as the action returns it.
fn stream_matrix_out(matrix: &StreamMatrix) -> ProgrammeStreamMatrixOut {
    ProgrammeStreamMatrixOut {
        programme_id: matrix.programme_id.to_string(),
        streams: matrix.streams.iter().map(stream_out).collect(),
        tranches: matrix.tranches.iter().map(matrix_tranche_out).collect(),
        cells: matrix
            .cells
            .iter()
            .map(|cell| ProgrammeMatrixCellOut {
                stream_id: cell.stream_id.to_string(),
                tranche_id: cell.tranche_id.to_string(),
                projects: cell.projects.iter().map(matrix_project_out).collect(),
            })
            .collect(),
        unassigned: matrix.unassigned.iter().map(matrix_project_out).collect(),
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
            value_stream_id: input.value_stream_id,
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
        value_stream_id: input.value_stream_id,
        shared_config: shared_config_patch(input.shared_config)?,
    };
    // Closing a programme is a person's act, like closing a project or a tranche. A programme has
    // no closure gate of its own, so there is no approval an agent could carry out here.
    if patch
        .status
        .as_deref()
        .is_some_and(|status| conveyor_store::portfolio::programme_status(status) == "closed")
    {
        let decider = crate::control::approvals::decider_kind_tx(&mut *tx, &ctx).await?;
        crate::control::approvals::require_person(&ctx, decider, "a programme is closed")?;
    }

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

// ── the §10.4 named programme-config verbs (#2318) ──────────────────────────────────────────
//
// §10.4's programme/plan row names `programme_config.get|set`. The configuration is
// `programme.shared_config`; these two actions read and write exactly that column through the
// family's one read (`get_programme_tx`), one writer (`update_programme_tx`) and one validator
// (`shared_config_value`) — never a second store or a second shape. Owner decision on #1416
// (2026-12-03): add the two actions over `programmes.shared_config`; the spec stays as written.

/// The shared configuration as `programme_config.*` returns it.
fn programme_config_out(record: &ProgrammeRecord) -> ProgrammeConfigOut {
    ProgrammeConfigOut {
        programme_id: record.id.to_string(),
        shared_config: record.shared_config.clone(),
        version: version_i64(record.version),
    }
}

/// Read one programme's shared configuration; another tenant's programme is `404`.
#[crate::action(
    name = "programme_config.get",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn programme_config_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProgrammeConfigIn,
) -> Result<HandlerOutput<ProgrammeConfigOut>, ActionError> {
    let record = read_programme(&mut *tx, &ctx, input.id).await?;
    Ok(HandlerOutput::ok(programme_config_out(&record))
        .with_etag(etag_of(version_i64(record.version))))
}

/// Replace one programme's shared configuration; `If-Match` is required and a stale version
/// writes nothing. The document is validated by the same `shared_config_value` the family's
/// `update` uses, so a malformed document is the same `422 shared_config_invalid`.
#[crate::action(
    name = "programme_config.set",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn programme_config_set(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProgrammeConfigSetIn,
) -> Result<HandlerOutput<ProgrammeConfigOut>, ActionError> {
    let action = ctx.action;
    let before = read_programme(&mut *tx, &ctx, input.id).await?;
    let expected = require_precondition_with(&ctx, action, programme_json(&before))?;
    let patch = ProgrammePatch {
        name: None,
        status: None,
        owner_user_id: None,
        portfolio_id: None,
        value_stream_id: None,
        shared_config: Some(shared_config_value(Some(input.shared_config))?),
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

    Ok(HandlerOutput::ok(programme_config_out(&after))
        .with_etag(etag_of(version_i64(after.version))))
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

// ── programme streams and the stream × tranche matrix (#1592) ────────────────────────────

/// Create one stream of a programme.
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
    input: ProgrammeStreamCreateIn,
) -> Result<HandlerOutput<ProgrammeStreamOut>, ActionError> {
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
        &NewStreamRow {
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

/// List a programme's streams.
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
    input: ProgrammeStreamListIn,
) -> Result<Page<ProgrammeStreamOut>, ActionError> {
    let records = list_streams_tx(
        &mut *tx,
        ctx.tenant,
        input.programme_id,
        input.include_retired,
    )
    .await
    .map_err(|error| portfolio_error(error, ctx.action))?;
    Ok(Page {
        items: records.iter().map(stream_out).collect(),
        next_cursor: None,
    })
}

/// Retire a stream: the row stays readable and `retired_at` is the visible fact.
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
    input: IdIn,
) -> Result<HandlerOutput<ProgrammeStreamOut>, ActionError> {
    let action = ctx.action;
    let current = get_stream_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| portfolio_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such programme stream"))?;
    let expected = require_precondition_with(
        &ctx,
        action,
        serde_json::to_value(stream_out(&current)).unwrap_or(serde_json::Value::Null),
    )?;
    let record = retire_stream_tx(&mut *tx, ctx.tenant, input.id, expected)
        .await
        .map_err(|error| portfolio_error(error, action))?;
    emit_portfolio_event(
        &mut *tx,
        &ctx,
        "programme_stream",
        "programme_stream",
        record.id,
        "updated",
    )
    .await?;
    Ok(HandlerOutput::ok(stream_out(&record)).with_etag(etag_of(version_i64(record.version))))
}

/// Assign a project to one stream and one tranche of its programme.
#[crate::action(
    name = "programmes.project_assign",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn programmes_project_assign(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProgrammeProjectAssignIn,
) -> Result<HandlerOutput<ProgrammeProjectAssignmentOut>, ActionError> {
    let stream = assign_project_stream_tx(
        &mut *tx,
        ctx.tenant,
        input.project_id,
        input.stream_id,
        input.effective_from,
    )
    .await
    .map_err(|error| portfolio_error(error, ctx.action))?;
    let tranche = assign_project_tranche_tx(
        &mut *tx,
        ctx.tenant,
        input.project_id,
        input.tranche_id,
        input.effective_from,
    )
    .await
    .map_err(|error| portfolio_error(error, ctx.action))?;
    emit_portfolio_event(
        &mut *tx,
        &ctx,
        "project_stream_membership",
        "project",
        input.project_id,
        "updated",
    )
    .await?;
    emit_portfolio_event(
        &mut *tx,
        &ctx,
        "project_tranche_membership",
        "project",
        input.project_id,
        "updated",
    )
    .await?;
    Ok(HandlerOutput::created(ProgrammeProjectAssignmentOut {
        project_id: input.project_id.to_string(),
        stream: stream_membership_out(&stream),
        tranche: tranche_membership_out(&tranche),
    }))
}

/// Close a project's active stream and tranche memberships.
#[crate::action(
    name = "programmes.project_unassign",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn programmes_project_unassign(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProgrammeProjectUnassignIn,
) -> Result<HandlerOutput<()>, ActionError> {
    unassign_project_stream_tx(&mut *tx, ctx.tenant, input.project_id)
        .await
        .map_err(|error| portfolio_error(error, ctx.action))?;
    unassign_project_tranche_tx(&mut *tx, ctx.tenant, input.project_id)
        .await
        .map_err(|error| portfolio_error(error, ctx.action))?;
    emit_portfolio_event(
        &mut *tx,
        &ctx,
        "project_stream_membership",
        "project",
        input.project_id,
        "deleted",
    )
    .await?;
    emit_portfolio_event(
        &mut *tx,
        &ctx,
        "project_tranche_membership",
        "project",
        input.project_id,
        "deleted",
    )
    .await?;
    Ok(HandlerOutput::no_content(()))
}

/// Read the stream × tranche matrix, including the projects with no complete membership.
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
    input: ProgrammeStreamMatrixIn,
) -> Result<HandlerOutput<ProgrammeStreamMatrixOut>, ActionError> {
    let matrix = stream_matrix_tx(&mut *tx, ctx.tenant, input.programme_id)
        .await
        .map_err(|error| portfolio_error(error, ctx.action))?;
    Ok(HandlerOutput::ok(stream_matrix_out(&matrix)))
}
