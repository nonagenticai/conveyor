#![forbid(unsafe_code)]
//! AS-33 — sales lead-to-order over the existing `crm_lead` procedure (conveyor#2719).
//!
//! `sales.advance` moves a qualified lead card along a published sales procedure (default
//! `crm_lead.READY`), records the procedure step and its evidence, and fails closed naming the
//! missing procedure when none is published. `sales.approve` opens the approval that closes a
//! sale, refusing the bound job that carried the card so an executor cannot approve its own
//! sale; identity comes from the authenticated principal, never from a caller-supplied
//! `job_binding_id`, and a non-user caller that cannot be proven to be a different job fails
//! closed.

use conveyor_store as store;
use conveyor_store::process::{ProcessRecord, ProcessStepRecord};
use conveyor_store::sales::NewSalesTransition;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::control::{approval_error, card_error, invalid, store_error};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

/// The default published sales procedure key.
const DEFAULT_SALES_PROCEDURE: &str = "crm_lead.READY";

/// `sales.advance` — advance a qualified lead card along the next (or named) procedure step.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SalesAdvanceIn {
    /// The lead card.
    pub card_id: Uuid,
    /// The published procedure key; `crm_lead.READY` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub procedure_key: Option<String>,
    /// The step position to advance to; absent advances to the next step.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step_position: Option<i32>,
    /// The evidence recorded with the transition.
    #[serde(default)]
    pub evidence: Value,
}

/// A recorded sales advance.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SalesAdvanceOut {
    /// The lead card.
    pub card_id: String,
    /// The published process version.
    pub process_id: String,
    /// The procedure key.
    pub process_key: String,
    /// The step position reached.
    pub step_position: i32,
    /// The step's action, when it has one.
    pub step_action: Option<String>,
    /// The step's gate, when it parks on one.
    pub step_gate: Option<String>,
    /// The recorded transition row.
    pub transition_id: String,
    /// The lane the card moved from.
    pub from_list_id: String,
    /// The lane the card moved to.
    pub to_list_id: String,
    /// The state before the advance.
    pub from_state: String,
    /// The step's state.
    pub state: String,
    /// Evidence recorded with the transition.
    pub evidence: Value,
    /// The lead's accountable seat.
    pub accountable_seat: String,
    /// The lead row version after the advance.
    pub card_version: i64,
}

/// `sales.approve` — request the approval that closes a sale.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SalesApproveIn {
    /// The lead card.
    pub card_id: Uuid,
    /// The evidence the approval is requested on.
    #[serde(default)]
    pub evidence: Value,
    /// Advisory attribution emitted by a caller that believes it is a bound job. It is never
    /// trusted to establish a different job: the self-approval guard derives identity from the
    /// authenticated principal and the card's bound binding.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub job_binding_id: Option<Uuid>,
}

/// The approval that closes a sale.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SalesApproveOut {
    /// The opened approval row.
    pub approval_id: String,
    /// The lead card.
    pub card_id: String,
    /// `pending` on a fresh gate.
    pub status: String,
    /// The gate name.
    pub gate: String,
    /// The gate kind.
    pub kind: String,
    /// Evidence carried on the gate.
    pub evidence: Value,
}

fn process_error(error: store::process::ProcessStoreError, action: &str) -> ActionError {
    use store::process::ProcessStoreError as E;
    match error {
        E::Database(error) => store_error(error, action),
        E::NotFound | E::NoPublished => ActionError::resource_not_found("such process"),
        E::NotPublished => ActionError::new(409, "process.not_published", error.to_string()),
        other => {
            tracing::error!(%other, action, "sales procedure read");
            ActionError::internal()
        }
    }
}

fn step_state(step: &ProcessStepRecord, process: &ProcessRecord) -> String {
    if let Some(gate) = step.gate_kind.as_deref() {
        return format!("gate:{gate}");
    }
    if step.action.as_deref() == Some("cards.move") {
        if let Some(list_id) = step.input_template.get("list_id").and_then(Value::as_str)
            && let Some(kind) = list_id
                .strip_prefix("{{board.lists.")
                .and_then(|rest| rest.strip_suffix("}}"))
        {
            return kind.to_owned();
        }
        return "moved".to_owned();
    }
    process
        .list_kind
        .clone()
        .unwrap_or_else(|| format!("step_{}", step.position))
}

async fn target_lane_tx(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    board_id: Uuid,
    step: &ProcessStepRecord,
) -> Result<Option<Uuid>, ActionError> {
    let wanted = if step.gate_kind.is_some() {
        Some("kind:waiting".to_owned())
    } else if step.action.as_deref() == Some("cards.move") {
        step.input_template
            .get("list_id")
            .and_then(Value::as_str)
            .map(|raw| {
                if let Some(kind) = raw
                    .strip_prefix("{{board.lists.")
                    .and_then(|rest| rest.strip_suffix("}}"))
                {
                    format!("kind:{kind}")
                } else {
                    format!("id:{raw}")
                }
            })
    } else {
        None
    };
    let Some(wanted) = wanted else {
        return Ok(None);
    };
    let lanes = store::list::list_records_tx(&mut *conn, ctx.tenant, board_id)
        .await
        .map_err(|error| match error {
            store::ListStoreError::Database(error) => store_error(error, ctx.action),
            store::ListStoreError::Parent(parent) => {
                crate::control::parent_error(parent, ctx.action)
            }
            other => {
                tracing::error!(%other, action = ctx.action, "sales lane read");
                ActionError::internal()
            }
        })?;
    if let Some(kind) = wanted.strip_prefix("kind:") {
        Ok(lanes
            .into_iter()
            .find(|lane| lane.list.kind.as_str() == kind)
            .map(|lane| lane.list.id))
    } else if let Some(raw_id) = wanted.strip_prefix("id:") {
        Ok(Uuid::parse_str(raw_id)
            .ok()
            .and_then(|id| lanes.into_iter().find(|lane| lane.list.id == id))
            .map(|lane| lane.list.id))
    } else {
        Ok(None)
    }
}

/// Advance a qualified lead card along a published sales procedure step.
#[crate::action(
    name = "sales.advance",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn sales_advance(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: SalesAdvanceIn,
) -> Result<HandlerOutput<SalesAdvanceOut>, ActionError> {
    let key = input
        .procedure_key
        .as_deref()
        .map(str::trim)
        .filter(|key| !key.is_empty())
        .unwrap_or(DEFAULT_SALES_PROCEDURE);
    let process = store::process::published_by_key_tx(&mut *tx, ctx.tenant, key)
        .await
        .map_err(|error| process_error(error, ctx.action))?
        .ok_or_else(|| {
            ActionError::new(
                409,
                "sales_procedure_missing",
                format!(
                    "no published sales procedure {key:?} for this tenant; sales.advance fails \
                     closed before any transition"
                ),
            )
        })?;
    let record = store::card::get_card_record_tx(&mut *tx, ctx.tenant, input.card_id)
        .await
        .map_err(|error| store_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("card"))?;
    if record.card_type_code != store::campaign::LEAD_CARD_TYPE_CODE {
        return Err(invalid(
            "card_id",
            "invalid_value",
            "sales.advance drives a crm_lead card",
        ));
    }
    let lead = store::campaign::get_lead_by_card_tx(&mut *tx, ctx.tenant, input.card_id)
        .await
        .map_err(|error| store_error(error, ctx.action))?;
    let qualified =
        store::campaign::card_field_value_tx(&mut *tx, ctx.tenant, input.card_id, "qualified")
            .await
            .map_err(|error| store_error(error, ctx.action))?
            == Some(Value::Bool(true));
    let accountable = match lead.as_ref() {
        Some(lead) => {
            store::campaign::is_tenant_member_tx(&mut *tx, ctx.tenant, lead.accountable_seat)
                .await
                .map_err(|error| store_error(error, ctx.action))?
        }
        None => false,
    };
    let Some(lead) = lead else {
        return Err(ActionError::new(
            409,
            "sales_lead_unqualified",
            "the lead card fails its qualification fields: no typed lead and accountable seat",
        ));
    };
    if !qualified || !accountable {
        return Err(ActionError::new(
            409,
            "sales_lead_unqualified",
            "the lead card fails its qualification fields (qualified=true and an accountable seat \
             are required)",
        ));
    }
    let steps = store::process::list_steps_tx(&mut *tx, ctx.tenant, process.id)
        .await
        .map_err(|error| process_error(error, ctx.action))?;
    if steps.is_empty() {
        return Err(ActionError::new(
            409,
            "sales_procedure_missing",
            format!(
                "the published sales procedure {:?} has no steps",
                process.key
            ),
        ));
    }
    let last = store::sales::last_step_position_tx(&mut *tx, ctx.tenant, input.card_id, process.id)
        .await
        .map_err(|error| store_error(error, ctx.action))?;
    let step = match input.step_position {
        Some(position) => steps
            .iter()
            .find(|step| step.position == position)
            .cloned()
            .ok_or_else(|| {
                invalid(
                    "step_position",
                    "invalid_value",
                    format!(
                        "the published sales procedure {:?} has no step at position {position}",
                        process.key
                    ),
                )
            })?,
        None => steps
            .iter()
            .find(|step| last.is_none_or(|last| step.position > last))
            .cloned()
            .ok_or_else(|| {
                ActionError::new(
                    409,
                    "sales_procedure_complete",
                    format!(
                        "the lead has already reached the last step of sales procedure {:?}",
                        process.key
                    ),
                )
            })?,
    };
    let state = step_state(&step, &process);
    let target = target_lane_tx(&mut *tx, &ctx, record.card.board_id, &step).await?;
    let to_list_id = target.unwrap_or(record.card.list_id);
    let from_lane = store::list::get_list_record_tx(&mut *tx, ctx.tenant, record.card.list_id)
        .await
        .map_err(|error| match error {
            store::ListStoreError::Database(error) => store_error(error, ctx.action),
            store::ListStoreError::Parent(parent) => {
                crate::control::parent_error(parent, ctx.action)
            }
            other => {
                tracing::error!(%other, action = ctx.action, "sales current lane read");
                ActionError::internal()
            }
        })?;
    let from_state = from_lane
        .map(|lane| lane.list.kind.as_str().to_owned())
        .unwrap_or_else(|| "unknown".to_owned());
    let mut meta = record.meta.clone();
    if !meta.is_object() {
        meta = json!({});
    }
    if let Some(object) = meta.as_object_mut() {
        object.insert("sales_state".to_owned(), json!(state));
        object.insert("sales_procedure".to_owned(), json!(process.key));
        object.insert("sales_step_position".to_owned(), json!(step.position));
        object.insert("sales_step_id".to_owned(), json!(step.id.to_string()));
    }
    let mut version = record.card.version;
    if to_list_id != record.card.list_id {
        store::position::lock_board_tx(&mut *tx, ctx.tenant, record.card.board_id)
            .await
            .map_err(|error| store_error(error, ctx.action))?;
        let position = store::position::next_card_position_tx(
            &mut *tx,
            ctx.tenant,
            record.card.board_id,
            to_list_id,
        )
        .await
        .map_err(|error| store_error(error, ctx.action))?;
        let moved = store::card::move_card_tx(
            &mut *tx,
            ctx.tenant,
            input.card_id,
            to_list_id,
            position,
            record.card.version,
        )
        .await
        .map_err(|error| card_error(error, ctx.action))?
        .ok_or_else(|| {
            ActionError::new(412, "stale", "the lead card moved; re-read it and retry")
        })?;
        version = moved.version;
    }
    let updated =
        store::card::set_card_meta_tx(&mut *tx, ctx.tenant, input.card_id, &meta, version)
            .await
            .map_err(|error| store_error(error, ctx.action))?
            .ok_or_else(|| {
                ActionError::new(412, "stale", "the lead card moved; re-read it and retry")
            })?;
    let evidence = if input.evidence.is_null() {
        json!({})
    } else {
        input.evidence.clone()
    };
    let transition = store::sales::insert_transition_tx(
        &mut *tx,
        ctx.tenant,
        &NewSalesTransition {
            card_id: input.card_id,
            process_id: process.id,
            process_key: process.key.clone(),
            process_step_id: step.id,
            step_position: step.position,
            step_action: step.action.clone(),
            step_gate: step.gate_kind.clone(),
            from_list_id: record.card.list_id,
            to_list_id,
            from_state: from_state.clone(),
            to_state: state.clone(),
            evidence: evidence.clone(),
            accountable_seat: lead.accountable_seat,
            actor_id: ctx.actor_id,
        },
    )
    .await
    .map_err(|error| store_error(error, ctx.action))?;
    Ok(HandlerOutput::created(SalesAdvanceOut {
        card_id: input.card_id.to_string(),
        process_id: process.id.to_string(),
        process_key: process.key,
        step_position: step.position,
        step_action: step.action,
        step_gate: step.gate_kind,
        transition_id: transition.id.to_string(),
        from_list_id: record.card.list_id.to_string(),
        to_list_id: to_list_id.to_string(),
        from_state,
        state,
        evidence,
        accountable_seat: lead.accountable_seat.to_string(),
        card_version: i64::try_from(updated.card.version.get()).unwrap_or(i64::MAX),
    }))
}

/// Request the approval that closes a sale; the bound job carrying the card cannot approve it
/// (the guard resolves the caller from the authenticated principal and the card's bound binding).
#[crate::action(
    name = "sales.approve",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn sales_approve(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: SalesApproveIn,
) -> Result<HandlerOutput<SalesApproveOut>, ActionError> {
    let record = store::card::get_card_record_tx(&mut *tx, ctx.tenant, input.card_id)
        .await
        .map_err(|error| store_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("card"))?;
    if record.card_type_code != store::campaign::LEAD_CARD_TYPE_CODE {
        return Err(invalid(
            "card_id",
            "invalid_value",
            "sales.approve acts on a crm_lead card",
        ));
    }
    if crate::sales_pipeline::caller_is_bound_job(
        &mut *tx,
        &ctx,
        record.job_binding_id,
        input.job_binding_id,
    )
    .await?
    {
        return Err(ActionError::new(
            409,
            "sales_self_approval",
            "the job bound to the sales card cannot approve its own sale; no approval row is \
             written",
        ));
    }
    let board = store::board::get_board_tx(&mut *tx, ctx.tenant, record.card.board_id)
        .await
        .map_err(|error| store_error(error, ctx.action))?
        .ok_or_else(|| ActionError::resource_not_found("board"))?;
    let evidence = if input.evidence.is_null() {
        json!({})
    } else {
        input.evidence.clone()
    };
    let approval = store::approval::insert_approval_tx(
        &mut *tx,
        ctx.tenant,
        &store::approval::NewApproval {
            run_id: None,
            card_id: Some(input.card_id),
            project_id: Some(board.project_id),
            eval_id: None,
            gate: "sales.approve".to_owned(),
            kind: "gate".to_owned(),
            required_decisions: 1,
            requested_by: Some(ctx.actor_id),
            expires_at: None,
            callback_url: None,
            correlation_id: None,
            meta: json!({
                "target": format!("card/{}", input.card_id),
                "description": "Close the sale on this lead card",
                "evidence": evidence,
                "job_binding_id": input.job_binding_id.map(|id| id.to_string()),
            }),
        },
    )
    .await
    .map_err(|error| approval_error(error, ctx.action))?;
    Ok(HandlerOutput::created(SalesApproveOut {
        approval_id: approval.id.to_string(),
        card_id: input.card_id.to_string(),
        status: approval.status.as_str().to_owned(),
        gate: approval.gate,
        kind: approval.kind,
        evidence,
    }))
}
