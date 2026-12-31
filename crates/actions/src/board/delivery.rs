#![forbid(unsafe_code)]
//! The `wip.pull` → delivery handoff (conveyor#2701).
//!
//! `wip.pull` moves intake cards into Active and then hands each moved non-start card to the
//! existing delivery run-admission path (`create_bound_run_tx`, the one `runs.create` and
//! `cards.assign` share). The card either gets a queued delivery run with its `run.execute` job
//! — recorded on the card as `meta.delivery = {state: "started", run_id}` — or the admission
//! refusal leaves it in Active with `meta.delivery = {state: "pending", reason, detail}`, so no
//! card is left silently parked with neither a run nor a named reason.
//!
//! The project's actual start card — resolved from the project's `meta.start_card_id` and
//! `store::project::project_start_card_tx` — is handed to the project-start seam by `wip.pull`
//! itself; it is not delivery work and is skipped here. Another card that merely shares the
//! start card's type is not skipped: it goes through delivery admission like any other card.

use conveyor_domain::{ListKind, TenantId};
use conveyor_store as store;
use conveyor_store::card::CardRecord;
use conveyor_store::process::ProcessRecord;
use serde_json::{Value, json};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::control::run_create::{BoundRun, card_plan_tx, create_bound_run_tx};
use crate::control::run_error;
use crate::invoke::{ActionError, HandlerCtx};
use crate::process::runs::process_runs_start;
use crate::process::views::ProcessRunStartIn;

use super::projects::{START_CARD_TYPE_CODE, START_META_CARD_ID};
use super::store_error;

/// The card `meta` key carrying the delivery handoff state.
const META_DELIVERY: &str = "delivery";
/// The handoff produced a queued delivery run.
const DELIVERY_STATE_STARTED: &str = "started";
/// Run admission refused; the named reason and detail are recorded on the card.
const DELIVERY_STATE_PENDING: &str = "pending";

/// The card-type prefix of the seeded development process families (`seed/processes/types/
/// development_*.yaml`): the card types whose moves this seam hands to a seeded process.
const DEVELOPMENT_CARD_TYPE_PREFIX: &str = "development_";
/// The list stage a move into the Active lane drives (`process_seed::LIST_STAGES`).
const ACTIVE_LANE_STAGE: &str = "doing";
/// The upper-case stage token the seeded process keys carry (`<card_type_code>.<STAGE>`).
const ACTIVE_LANE_STAGE_KEY: &str = "DOING";

/// The published seeded development process a card's type selects for the lane it just entered.
///
/// The selection rule is deterministic and comes from the seeded catalogue
/// (`seed/processes/README.md` § "A type file"): a card whose type code starts with
/// `development_` names the seeded development process family of the same code, and the process
/// for a list stage is keyed `<card_type_code>.<STAGE>` with `list_kind = <stage>` and
/// `card_type_id` = the card's type. Only a lane of kind `active` is wired (the `doing` stage).
/// A card whose type names no such published process selects `None`, so its move stays exactly
/// as it was before this seam existed.
pub(crate) async fn development_process_for_lane_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    record: &CardRecord,
    lane_kind: ListKind,
) -> Result<Option<ProcessRecord>, ActionError> {
    if lane_kind != ListKind::Active
        || !record
            .card_type_code
            .starts_with(DEVELOPMENT_CARD_TYPE_PREFIX)
    {
        return Ok(None);
    }
    let key = format!("{}.{}", record.card_type_code, ACTIVE_LANE_STAGE_KEY);
    let published = store::process::published_by_key_tx(&mut *tx, tenant, &key)
        .await
        .map_err(|error| {
            tracing::error!(%error, %key, "read the card's seeded development process");
            ActionError::internal()
        })?;
    let Some(process) = published else {
        return Ok(None);
    };
    // The published row must be the seeded process of this card type and this stage: a tenant
    // key that follows the naming convention but binds another card type or list stage is not
    // the seeded development process and starts nothing.
    if process.card_type_id != Some(record.card.card_type_id)
        || process.list_kind.as_deref() != Some(ACTIVE_LANE_STAGE)
    {
        return Ok(None);
    }
    Ok(Some(process))
}

/// Start the seeded development process a card's type selects when the card moves into Active.
///
/// The run starts through [`process_runs_start`] — the one process start seam, with the same
/// project-start, work-package-ready, WBS-project, coach, andon, card-type and capability
/// readiness checks every caller takes — in the move's own transaction. A card whose type names
/// no published development process for the lane, and a card that already holds a live root run
/// (`uq_run_live`: one live root run per card), start nothing and the move proceeds unchanged.
/// Returns the started run id when a run started.
pub(crate) async fn start_development_process_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    record: &CardRecord,
    lane_kind: ListKind,
    action: &str,
) -> Result<Option<Uuid>, ActionError> {
    let Some(process) =
        development_process_for_lane_tx(&mut *tx, ctx.tenant, record, lane_kind).await?
    else {
        return Ok(None);
    };
    if store::run::live_run_for_card_tx(&mut *tx, ctx.tenant, record.card.id)
        .await
        .map_err(|error| run_error(error, action))?
        .is_some()
    {
        return Ok(None);
    }
    let started = process_runs_start(
        &mut *tx,
        ctx.clone(),
        ProcessRunStartIn {
            card_id: record.card.id,
            process_id: None,
            process_key: Some(process.key.clone()),
            inputs: json!({}),
            job_binding_id: None,
            release_hash: None,
            parent_run_id: None,
            step_id: None,
            workflow_step_id: None,
        },
    )
    .await?;
    let run_id = Uuid::parse_str(&started.value.id).map_err(|error| {
        tracing::error!(%error, "the started development run carries no uuid");
        ActionError::internal()
    })?;
    Ok(Some(run_id))
}

/// What moving this card into a lane of `lane_kind` would start, or `None` when nothing starts.
///
/// The coach reads this before an agent may answer an ask (#4593). The process comes from the
/// selection the move itself makes, so a lane wired there later is seen here too. An entry that
/// makes the board pull starts work on whatever intake holds at that moment, which nobody can
/// know beforehand.
pub(crate) async fn started_by_move_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    record: &CardRecord,
    lane_kind: ListKind,
) -> Result<Option<String>, ActionError> {
    if super::pull::lane_entry_pulls(lane_kind) {
        return Ok(Some(format!(
            "`cards.move` into the {lane_kind} lane also starts work on whatever cards wait in \
             intake by then"
        )));
    }
    let process = development_process_for_lane_tx(tx, tenant, record, lane_kind).await?;
    Ok(process.map(|process| format!("`cards.move` starts the process `{}`", process.key)))
}

/// What handing one moved card to delivery did.
#[derive(Clone, Debug)]
pub enum DeliveryOutcome {
    /// The card has a live (queued or running) delivery run; `run_id` names it.
    Started { run_id: Uuid },
    /// Run admission refused; the card stays in Active with the named pending reason.
    Pending { reason: String, detail: String },
    /// The card is the project's start card: the project-start seam owns it, not delivery.
    StartCard,
}

/// Hand one moved card to the existing run-admission path and record the outcome on its
/// `meta.delivery`.
///
/// A refusal below `500` (for example `422 work_package_dor_unmet`) is a real answer about the
/// card: the card stays in Active with the named pending state rather than failing the pull. A
/// `5xx` or database failure is the job's problem and is surfaced.
pub(crate) async fn handoff_delivery(
    pool: &PgPool,
    app_key: &str,
    tenant: TenantId,
    card_id: Uuid,
) -> Result<DeliveryOutcome, ActionError> {
    let action = "wip.pull";
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(|error| {
        tracing::error!(%error, "wip.pull: open the delivery handoff transaction");
        ActionError::internal()
    })?;
    if !store::card::lock_card_tx(&mut tx, tenant, card_id)
        .await
        .map_err(|error| store_error(error, action))?
    {
        return Err(ActionError::resource_not_found("card"));
    }
    let record = store::card::get_card_record_tx(&mut tx, tenant, card_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("card"))?;
    if is_project_start_card_tx(&mut tx, tenant, &record).await {
        tx.commit().await.map_err(|error| {
            tracing::error!(%error, "wip.pull: close the start-card handoff transaction");
            ActionError::internal()
        })?;
        return Ok(DeliveryOutcome::StartCard);
    }
    let ctx = crate::executor::service_ctx(tenant, None, app_key, action);
    // A card that already holds a live root run is already handed to delivery; name that run
    // instead of asking admission to refuse a second one.
    if let Some(live) = store::run::live_run_for_card_tx(&mut tx, tenant, card_id)
        .await
        .map_err(|error| run_error(error, action))?
    {
        record_started_tx(&mut tx, tenant, &record, live.id, action).await?;
        crate::coach::answer::settle_pull_tx(
            &mut tx,
            tenant,
            card_id,
            &json!({ "state": "started", "run_id": live.id }),
        )
        .await?;
        tx.commit().await.map_err(|error| {
            tracing::error!(%error, "wip.pull: commit the live-run delivery handoff");
            ActionError::internal()
        })?;
        return Ok(DeliveryOutcome::Started { run_id: live.id });
    }
    match admit_run_tx(&mut tx, &ctx, &record, action).await {
        Ok(run_id) => {
            record_started_tx(&mut tx, tenant, &record, run_id, action).await?;
            crate::coach::answer::settle_pull_tx(
                &mut tx,
                tenant,
                card_id,
                &json!({ "state": "started", "run_id": run_id }),
            )
            .await?;
            tx.commit().await.map_err(|error| {
                tracing::error!(%error, "wip.pull: commit the started delivery handoff");
                ActionError::internal()
            })?;
            Ok(DeliveryOutcome::Started { run_id })
        }
        Err(error) if error.status >= 500 => {
            let _ = tx.rollback().await;
            Err(error)
        }
        Err(error) => {
            // Roll back the refused admission (a failed SQL statement would have aborted the
            // transaction) and record the refusal in a fresh one.
            let _ = tx.rollback().await;
            let reason = error.code.to_owned();
            let detail = error.detail.clone();
            tracing::warn!(
                %card_id,
                %reason,
                "wip.pull: delivery run admission refused; recording the card pending"
            );
            record_pending_delivery(pool, tenant, card_id, &reason, &detail, action).await
        }
    }
}

/// Whether `record` is its project's actual start card.
///
/// Resolves the project through the card's board, reads the recorded `meta.start_card_id` as
/// the preferred card, and asks `store::project::project_start_card_tx` for the project's start
/// card. When the lookup fails (a database error, or no start card resolves) it logs and falls
/// back to the card-type check, so the real start card can never be admitted by mistake while a
/// second card of the same type still goes through delivery admission.
pub(crate) async fn is_project_start_card_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    record: &CardRecord,
) -> bool {
    let type_fallback = record.card_type_code == START_CARD_TYPE_CODE;
    let board = match store::board::get_board_tx(&mut *tx, tenant, record.card.board_id).await {
        Ok(Some(board)) => board,
        Ok(None) => {
            tracing::warn!(
                card_id = %record.card.id,
                "wip.pull: the card's board is missing; falling back to the start-card type check"
            );
            return type_fallback;
        }
        Err(error) => {
            tracing::warn!(
                %error,
                card_id = %record.card.id,
                "wip.pull: read the card's board for the start-card check; falling back to the \
                 start-card type check"
            );
            return type_fallback;
        }
    };
    let project = match store::project::get_project_tx(&mut *tx, tenant, board.project_id).await {
        Ok(Some(project)) => project,
        Ok(None) => {
            tracing::warn!(
                project_id = %board.project_id,
                card_id = %record.card.id,
                "wip.pull: the card's project is missing; falling back to the start-card type \
                 check"
            );
            return type_fallback;
        }
        Err(error) => {
            tracing::warn!(
                %error,
                project_id = %board.project_id,
                card_id = %record.card.id,
                "wip.pull: read the card's project for the start-card check; falling back to \
                 the start-card type check"
            );
            return type_fallback;
        }
    };
    let preferred = project
        .meta
        .get(START_META_CARD_ID)
        .and_then(Value::as_str)
        .and_then(|raw| Uuid::parse_str(raw).ok());
    match store::project::project_start_card_tx(
        &mut *tx,
        tenant,
        board.project_id,
        START_CARD_TYPE_CODE,
        preferred,
    )
    .await
    {
        Ok(Some(start_card)) => start_card == record.card.id,
        Ok(None) => {
            tracing::warn!(
                project_id = %board.project_id,
                card_id = %record.card.id,
                "wip.pull: no live start card resolved; falling back to the start-card type \
                 check"
            );
            type_fallback
        }
        Err(error) => {
            tracing::warn!(
                %error,
                project_id = %board.project_id,
                card_id = %record.card.id,
                "wip.pull: read the project start card; falling back to the start-card type \
                 check"
            );
            type_fallback
        }
    }
}

/// Run the shared delivery admission for one card: the card's whole scenario plan and a bound
/// root run through `create_bound_run_tx`.
///
/// A card the coach holds is not delivered until that is lifted, as at `process_runs.start`
/// (#4593); the refusal is recorded as the card's pending reason.
async fn admit_run_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    record: &CardRecord,
    action: &str,
) -> Result<Uuid, ActionError> {
    let (plan, _pinned) = card_plan_tx(&mut *tx, ctx.tenant, record.card.id, action).await?;
    let (run_record, _out) = create_bound_run_tx(
        tx,
        ctx,
        &record.card,
        BoundRun {
            job_binding_id: record.job_binding_id,
            correlation_id: None,
            release_hash: None,
            inputs: json!({}),
            scenario_keys: Some(plan),
        },
        action,
    )
    .await?;
    Ok(run_record.run.id)
}

/// Record the admission refusal on the card in a fresh transaction.
async fn record_pending_delivery(
    pool: &PgPool,
    tenant: TenantId,
    card_id: Uuid,
    reason: &str,
    detail: &str,
    action: &str,
) -> Result<DeliveryOutcome, ActionError> {
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(|error| {
        tracing::error!(%error, "wip.pull: open the pending delivery transaction");
        ActionError::internal()
    })?;
    if !store::card::lock_card_tx(&mut tx, tenant, card_id)
        .await
        .map_err(|error| store_error(error, action))?
    {
        return Err(ActionError::resource_not_found("card"));
    }
    let record = store::card::get_card_record_tx(&mut tx, tenant, card_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("card"))?;
    // A concurrent admission may have created the card's delivery run while this refusal was
    // being decided: then the card is delivered, not pending.
    if let Some(live) = store::run::live_run_for_card_tx(&mut tx, tenant, card_id)
        .await
        .map_err(|error| run_error(error, action))?
    {
        record_started_tx(&mut tx, tenant, &record, live.id, action).await?;
        crate::coach::answer::settle_pull_tx(
            &mut tx,
            tenant,
            card_id,
            &json!({ "state": "started", "run_id": live.id }),
        )
        .await?;
        tx.commit().await.map_err(|error| {
            tracing::error!(%error, "wip.pull: commit the concurrent delivery run");
            ActionError::internal()
        })?;
        return Ok(DeliveryOutcome::Started { run_id: live.id });
    }
    record_delivery_meta_tx(
        &mut tx,
        tenant,
        &record,
        json!({
            "state": DELIVERY_STATE_PENDING,
            "reason": reason,
            "detail": detail,
        }),
        action,
    )
    .await?;
    crate::coach::answer::settle_pull_tx(
        &mut tx,
        tenant,
        card_id,
        &json!({ "state": DELIVERY_STATE_PENDING, "reason": reason, "detail": detail }),
    )
    .await?;
    tx.commit().await.map_err(|error| {
        tracing::error!(%error, "wip.pull: commit the pending delivery handoff");
        ActionError::internal()
    })?;
    Ok(DeliveryOutcome::Pending {
        reason: reason.to_owned(),
        detail: detail.to_owned(),
    })
}

/// Record `meta.delivery = {state: "started", run_id}` on the card.
async fn record_started_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    record: &CardRecord,
    run_id: Uuid,
    action: &str,
) -> Result<(), ActionError> {
    record_delivery_meta_tx(
        tx,
        tenant,
        record,
        json!({
            "state": DELIVERY_STATE_STARTED,
            "run_id": run_id.to_string(),
        }),
        action,
    )
    .await
}

/// Merge one `meta.delivery` document into the card's meta and write it under the version read
/// under the card lock.
async fn record_delivery_meta_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    record: &CardRecord,
    delivery: Value,
    action: &str,
) -> Result<(), ActionError> {
    let mut meta = match &record.meta {
        Value::Object(map) => map.clone(),
        _ => serde_json::Map::new(),
    };
    meta.insert(META_DELIVERY.to_owned(), delivery);
    let meta = Value::Object(meta);
    let saved =
        store::card::set_card_meta_tx(&mut *tx, tenant, record.card.id, &meta, record.card.version)
            .await
            .map_err(|error| store_error(error, action))?;
    if saved.is_none() {
        tracing::error!(
            card_id = %record.card.id,
            "wip.pull: the card moved while its delivery state was being recorded"
        );
        return Err(ActionError::internal());
    }
    Ok(())
}
