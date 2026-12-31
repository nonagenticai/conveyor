//! What the answer to one of the coach's questions does (#4593).
//!
//! A question records the one piece of work it is about and what the card, its job and its process
//! looked like. A yes starts exactly that work, in the decision's own transaction, so a decision
//! that starts nothing is never stored as one that did and a second answer finds the question
//! closed. When something it was about has changed, the yes no longer applies: nothing starts and a
//! person is asked again. A no holds the card until a person starts it or answers a later question
//! with yes ([`store::coach::dispatch_refusal_tx`]).

use conveyor_domain::inference::CallerKind;
use conveyor_domain::{ListKind, TenantId};
use conveyor_store as store;
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use super::{ASK_OWNER_GATE, WIP_PULL_KIND, start_process_tx, store_failure};
use crate::control::run_create::{BoundRun, create_bound_run_tx};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::sha256_hex;

/// The action a start carries when the engine carries out a yes. No caller can name it: an action's
/// name comes from the registry, and this one is not in it.
pub(crate) const ACTION: &str = "coach.answer";

/// Start the failed process again.
const RERUN: &str = "rerun";
/// Start the failed delivery run again.
const DELIVER: &str = "deliver";
/// Pull the card out of intake.
const PULL: &str = "pull";
/// Nothing to start: the card only becomes free for its next run.
const RELEASE: &str = "release";

/// Whether a model makes this call in somebody's name.
///
/// A model's tool call in a person's conversation carries that person's identity and the turn it
/// was made in. So does the proposal such a call becomes, whoever confirms it.
pub(crate) fn is_by_model(ctx: &HandlerCtx) -> bool {
    ctx.usage.as_ref().is_some_and(|usage| {
        usage.conversation_turn_id.is_some()
            || matches!(
                usage.caller_kind,
                CallerKind::Copilot | CallerKind::AgentRun
            )
    })
}

/// The actions by which a person starts a card's work. A start that follows from any other action
/// (a project that resumes, a postmortem, a definition handed over) leaves the card held.
const STARTS: [&str; 9] = [
    "blog.start",
    "cards.assign",
    "cards.move",
    "process_runs.start",
    "produce.run",
    "projects.execute",
    "runs.create",
    "runs.regenerate",
    "workflow_runs.start",
];

/// Whether a person starts the card's work with this call, in their own session.
pub(crate) fn is_persons_start(ctx: &HandlerCtx) -> bool {
    ctx.actor_kind == "user"
        && ctx.channel.is_none()
        && !is_by_model(ctx)
        && STARTS.contains(&ctx.action)
}

/// The one piece of work a question is about, and the facts a yes to it rests on.
pub(super) async fn asked_for_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    interruption: &store::coach::CoachInterruption,
    card: &store::card::CardRecord,
) -> Result<Value, ActionError> {
    let lane = store::list::get_list_tx(&mut *conn, tenant, card.card.list_id)
        .await
        .map_err(|error| store_failure("coach: read the card's lane", error))?
        .ok_or_else(|| ActionError::resource_not_found("list"))?;
    // A project's start card runs its process where it lies; the board's pull starts nothing on it.
    let pulled = lane.kind == ListKind::Intake
        && !crate::board::delivery::is_project_start_card_tx(&mut *conn, tenant, card).await;
    let mut process_key = None;
    let work = match interruption.failed_run_id {
        _ if pulled => PULL,
        None => RELEASE,
        Some(run_id) => {
            process_key = store::run::process_key_of_run_tx(&mut *conn, tenant, run_id)
                .await
                .map_err(|error| store_failure("coach: read the failed run's process", error))?;
            match &process_key {
                Some(key) => {
                    let published = store::process::published_by_key_tx(&mut *conn, tenant, key)
                        .await
                        .map_err(|error| store_failure("coach: read the process", error))?;
                    if published.is_some() { RERUN } else { RELEASE }
                }
                None if store::coach::is_delivery_run_tx(&mut *conn, tenant, run_id)
                    .await
                    .map_err(|error| store_failure("coach: read the failed run", error))? =>
                {
                    DELIVER
                }
                None => RELEASE,
            }
        }
    };
    let mut work = work;
    let mut basis = basis_tx(
        &mut *conn,
        tenant,
        card,
        work,
        process_key.as_deref(),
        interruption.failed_run_id,
    )
    .await?;
    // A run whose job, release or scenarios are no longer there cannot be repeated as it was.
    if basis["job of the failed run"]["repeatable"] == json!(false) {
        work = RELEASE;
        basis = basis_tx(conn, tenant, card, work, None, None).await?;
    }
    Ok(json!({
        "work": work,
        "process_key": process_key,
        "failed_run_id": interruption.failed_run_id,
        "basis": basis,
    }))
}

/// The facts a yes rests on. Each member is named as a person would name it, because a question
/// that is asked again says which of them changed.
async fn basis_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card: &store::card::CardRecord,
    work: &str,
    process_key: Option<&str>,
    failed_run: Option<Uuid>,
) -> Result<Value, ActionError> {
    let specification = store::work_package_spec::get_tx(&mut *conn, tenant, card.card.id)
        .await
        .map_err(|error| store_failure("coach: read the card's specification", error))?
        .map(|spec| spec.version);
    let blocked = store::coach::is_blocked_tx(&mut *conn, tenant, card.card.id)
        .await
        .map_err(|error| store_failure("coach: read the card's block", error))?;
    let latest_run = store::coach::latest_root_run_tx(&mut *conn, tenant, card.card.id)
        .await
        .map_err(|error| store_failure("coach: read the card's latest run", error))?;
    let process = match (work, process_key) {
        (RERUN, Some(key)) => store::process::published_by_key_tx(&mut *conn, tenant, key)
            .await
            .map_err(|error| store_failure("coach: read the process", error))?,
        (PULL, _) => {
            crate::board::delivery::development_process_for_lane_tx(
                &mut *conn,
                tenant,
                card,
                ListKind::Active,
            )
            .await?
        }
        _ => None,
    };
    let failed_run = match failed_run {
        Some(run_id) if work == RERUN || work == DELIVER => {
            let run = run_record_tx(&mut *conn, tenant, run_id).await?;
            let version = process.as_ref().map(|process| process.id);
            Some(repeat_basis_tx(&mut *conn, tenant, card, &run, version, specification).await?)
        }
        _ => None,
    };
    let process = match process {
        Some(process) => Some(process_basis_tx(&mut *conn, tenant, card, &process).await?),
        None => None,
    };
    let job = match card.job_binding_id {
        Some(id) => Some(job_basis_tx(&mut *conn, tenant, id).await?),
        None => None,
    };
    Ok(json!({
        "name": card.name,
        "description": sha256_hex(card.description.as_bytes()),
        "type": card.card.card_type_id,
        "lane": card.card.list_id,
        "archived": card.card.archived_at.is_some(),
        "specification": specification,
        "latest run": latest_run,
        "process": process,
        "job": job,
        "job of the failed run": failed_run,
        "coach's block": blocked,
    }))
}

/// What a job binding pins, and what its agent may call.
async fn job_basis_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Value, ActionError> {
    let binding = store::organisation::job_binding_get_tx(&mut *conn, tenant, id)
        .await
        .map_err(|error| store_failure("coach: read a job binding", error))?;
    let agent = agent_basis_tx(&mut *conn, tenant, binding.capability_agent_id).await?;
    Ok(json!({
        "id": id,
        "status": binding.status,
        "release": binding.release_hash,
        "process": binding.process_id,
        "agent": agent,
    }))
}

/// The job a repeat of a run executes under: the run's own, with the release it pinned. A
/// delivery that had none takes the card's.
fn job_of(run: &store::run::RunRecord, card: &store::card::CardRecord) -> Option<Uuid> {
    run.job_binding_id.or(card.job_binding_id)
}

/// Whether a run can be repeated as it was, and the job a repeat would execute under.
async fn repeat_basis_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card: &store::card::CardRecord,
    run: &store::run::RunRecord,
    process: Option<Uuid>,
    specification: Option<i64>,
) -> Result<Value, ActionError> {
    use store::organisation::OrganisationStoreError as Refused;
    let same_plan = run
        .work_package_spec_version
        .is_none_or(|version| specification == Some(version));
    let job = if process.is_some() {
        run.job_binding_id
    } else {
        job_of(run, card)
    };
    let Some(id) = job else {
        return Ok(json!({ "repeatable": same_plan }));
    };
    let basis = job_basis_tx(&mut *conn, tenant, id).await?;
    let pinned = match store::organisation::resolve_binding_pin_tx(
        &mut *conn,
        tenant,
        id,
        run.release_hash.as_deref(),
    )
    .await
    {
        Ok(_) => true,
        Err(error @ (Refused::Database(_) | Refused::UnknownStatus(_))) => {
            return Err(store_failure("coach: read the failed run's job", error));
        }
        Err(_) => false,
    };
    let same_process = process.is_none_or(|process| basis["process"] == json!(process));
    let same_job = card.job_binding_id.is_none_or(|assigned| assigned == id);
    Ok(json!({
        "repeatable": same_plan && pinned && same_process && same_job,
        "job": basis,
    }))
}

/// What a process would do: its version, what the agents of its steps may call, and the same for
/// every process or workflow it calls. A call names its target by key and starts the version that
/// is published by then.
async fn process_basis_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card: &store::card::CardRecord,
    process: &store::process::ProcessRecord,
) -> Result<Value, ActionError> {
    let (agents, mut calls) = steps_basis_tx(&mut *conn, tenant, card, process).await?;
    let mut called = serde_json::Map::new();
    while let Some(key) = calls.pop() {
        if called.contains_key(&key) {
            continue;
        }
        let child = store::process::published_by_key_tx(&mut *conn, tenant, &key)
            .await
            .map_err(|error| store_failure("coach: read a called process", error))?;
        let basis = if let Some(child) = child {
            let (agents, further) = steps_basis_tx(&mut *conn, tenant, card, &child).await?;
            calls.extend(further);
            json!({ "id": child.id, "agents": agents })
        } else {
            match store::workflow::workflow::get_published_by_key_tx(&mut *conn, tenant, &key).await
            {
                Ok(workflow) => {
                    calls.extend(
                        workflow.definition["nodes"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(|node| node["procedure_key"].as_str())
                            .map(str::to_owned),
                    );
                    json!({ "id": workflow.id })
                }
                Err(store::workflow::WorkflowStoreError::NotFound) => Value::Null,
                Err(error) => return Err(store_failure("coach: read a called workflow", error)),
            }
        };
        called.insert(key, basis);
    }
    Ok(json!({ "id": process.id, "agents": agents, "calls": called }))
}

/// The agents of a published version's steps, and the keys its steps call. The steps themselves do
/// not change, so the version's id stands for them.
async fn steps_basis_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card: &store::card::CardRecord,
    process: &store::process::ProcessRecord,
) -> Result<(Vec<Value>, Vec<String>), ActionError> {
    let executor = match crate::process::runs::resolve_start_context(
        &mut *conn,
        tenant,
        card.card.card_type_id,
        process,
    )
    .await
    {
        Ok(context) => context.capability_agent_id(),
        Err(error) if error.status >= 500 => return Err(error),
        // A capability that is not ready names no agent now; the start itself refuses it.
        Err(_) => None,
    };
    let steps = store::process::list_steps_tx(&mut *conn, tenant, process.id)
        .await
        .map_err(|error| store_failure("coach: read the process's steps", error))?;
    let mut agents = Vec::new();
    let mut calls = Vec::new();
    for step in steps {
        if step.kind == "agent" {
            let agent = step.process_agent_id.or(executor);
            agents.push(agent_basis_tx(&mut *conn, tenant, agent).await?);
        }
        calls.extend(step.child_process_key);
    }
    Ok((agents, calls))
}

/// What an agent is and may call; `null` for no agent.
async fn agent_basis_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    agent_id: Option<Uuid>,
) -> Result<Value, ActionError> {
    let Some(agent_id) = agent_id else {
        return Ok(Value::Null);
    };
    let agent = store::capability::get_agent_tx(&mut *conn, tenant, agent_id)
        .await
        .map_err(|error| store_failure("coach: read the step's agent", error))?;
    Ok(agent.map_or(Value::Null, |agent| {
        let mut actions = agent.allowed_actions;
        actions.sort();
        json!({
            "id": agent.id,
            "status": agent.status,
            "model": agent.model_ref,
            "prompt": agent.prompt_ref,
            "actions": actions,
        })
    }))
}

/// The question a person reads: what happened, why the coach asks, and what each answer does.
pub(super) fn question(
    interruption: &store::coach::CoachInterruption,
    card_name: &str,
    why: &str,
    asked_for: &Value,
) -> String {
    let yes = match asked_for["work"].as_str() {
        Some(RERUN) => format!(
            "Yes starts the process `{}` on this card again, once.",
            asked_for["process_key"].as_str().unwrap_or_default()
        ),
        Some(DELIVER) => "Yes starts the delivery of this card again, once.".to_owned(),
        Some(PULL) => {
            "Yes pulls this card out of intake and starts its work, once there is room.".to_owned()
        }
        _ => "Yes starts nothing itself; it frees the card for its next run.".to_owned(),
    };
    format!(
        "The card \"{card_name}\" was interrupted ({}). The coach reads it as {}: {} It asks \
         because {why}. What should happen with this card? {yes} No holds the card until a person \
         starts it. It starts no new run until this is answered.",
        interruption.signature,
        interruption.triage_class.as_deref().unwrap_or("untriaged"),
        interruption
            .narrative
            .as_deref()
            .unwrap_or("no diagnosis was recorded."),
    )
}

/// The members of a question's basis that are no longer what they were.
async fn changed_since_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card: &store::card::CardRecord,
    asked_for: &Value,
) -> Result<Vec<String>, ActionError> {
    let now = basis_tx(
        conn,
        tenant,
        card,
        asked_for["work"].as_str().unwrap_or(RELEASE),
        asked_for["process_key"].as_str(),
        failed_run_id(asked_for),
    )
    .await?;
    Ok(now
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(member, value)| asked_for["basis"].get(member.as_str()) != Some(*value))
        .map(|(member, _)| member.clone())
        .collect())
}

/// Do what a yes to a question means, in the decision's transaction.
///
/// A question without a recorded piece of work (one opened before it was recorded) only stops
/// holding the card. A refusal to start is returned, so the decision is not stored and the
/// question stays open with the reason in the answer.
pub(crate) async fn apply_yes_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    record: &store::approval::ApprovalRecord,
) -> Result<(), ActionError> {
    let asked_for = &record.meta["asked_for"];
    let Some(card_id) = record
        .approval
        .card_id
        .filter(|_| store::coach::is_ask_gate(&record.approval.gate) && asked_for.is_object())
    else {
        return Ok(());
    };
    let Some(card) = locked_card_tx(&mut *tx, ctx.tenant, card_id).await? else {
        return Ok(());
    };
    let work = asked_for["work"].as_str().unwrap_or(RELEASE);
    if work != RELEASE
        && let Some(live) = store::run::live_run_for_card_tx(&mut *tx, ctx.tenant, card_id)
            .await
            .map_err(|error| store_failure("coach: read the card's live run", error))?
    {
        return Err(ActionError::new(
            409,
            "coach.card_busy",
            format!(
                "run {} on this card has not ended; answer the question when it has",
                live.id
            ),
        ));
    }
    let changed = changed_since_tx(&mut *tx, ctx.tenant, &card, asked_for).await?;
    if !changed.is_empty() {
        return ask_again_tx(tx, ctx.tenant, record, &card, changed).await;
    }
    ensure_yes_counts_tx(&mut *tx, ctx, record, card_id).await?;
    // The engine does the work, not whoever answered.
    let engine = crate::executor::service_ctx(ctx.tenant, None, &ctx.app_key, ACTION);
    let mut outcome = match work {
        RERUN => {
            let process_id = asked_for["basis"]["process"]["id"]
                .as_str()
                .and_then(|raw| Uuid::parse_str(raw).ok())
                .ok_or_else(ActionError::internal)?;
            let (failed, inputs) = failed_run_tx(&mut *tx, ctx.tenant, asked_for).await?;
            let job = failed.job_binding_id.zip(failed.release_hash);
            let run = start_process_tx(tx, &engine, card_id, process_id, inputs, job).await?;
            json!({ "state": "started", "run_id": run })
        }
        DELIVER => {
            let (failed, inputs) = failed_run_tx(&mut *tx, ctx.tenant, asked_for).await?;
            let (run, _out) = create_bound_run_tx(
                &mut *tx,
                &engine,
                &card.card,
                BoundRun {
                    job_binding_id: job_of(&failed, &card),
                    correlation_id: None,
                    release_hash: failed.release_hash,
                    inputs,
                    scenario_keys: Some(failed.scenario_keys),
                },
                engine.action,
            )
            .await?;
            json!({ "state": "started", "run_id": run.run.id })
        }
        PULL => {
            store::jobs::enqueue_tx(
                &mut *tx,
                ctx.tenant,
                WIP_PULL_KIND,
                &format!(
                    "{WIP_PULL_KIND}:{}:{}",
                    card.card.board_id, record.approval.id
                ),
                json!({ "board_id": card.card.board_id, "card_id": card_id }),
                None,
                3,
            )
            .await
            .map_err(|error| store_failure("coach: queue the card's pull", error))?;
            json!({ "state": "queued" })
        }
        _ => json!({ "state": "released" }),
    };
    // Questions that joined this one were about other failures; the yes started none of them.
    let joined: Vec<&Value> = record.meta["joined"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|joined| &joined["interruption_id"])
        .collect();
    if !joined.is_empty() {
        outcome["not_started"] = json!(joined);
    }
    record_outcome_tx(tx, ctx.tenant, record.approval.id, &outcome).await
}

/// Refuse a yes that another answer or question about the card outweighs.
///
/// A yes to the owner's question is a person's, so it lifts an earlier no and the block it was
/// asked under ([`basis_tx`] refuses it when the block came later), and it may pass a question
/// an agent could answer. A yes to [`super::ASK_GATE`] does neither.
async fn ensure_yes_counts_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    record: &store::approval::ApprovalRecord,
    card_id: Uuid,
) -> Result<(), ActionError> {
    if record.approval.gate == ASK_OWNER_GATE {
        let by = json!({ "by": ctx.actor_id, "approval_id": record.approval.id });
        store::coach::release_refused_asks_tx(
            &mut *tx,
            ctx.tenant,
            card_id,
            Some(record.created_at),
            &by,
        )
        .await
        .map_err(|error| store_failure("coach: lift the earlier no", error))?;
        store::coach::lift_block_tx(&mut *tx, ctx.tenant, card_id, &by)
            .await
            .map_err(|error| store_failure("coach: lift the block", error))?;
    }
    match crate::process::runs::ensure_coach_admits_tx(tx, ctx.tenant, card_id, ACTION).await {
        Err(error)
            if error.code == "coach_ask_pending" && record.approval.gate == ASK_OWNER_GATE =>
        {
            Ok(())
        }
        admitted => admitted,
    }
}

/// Ask a person again: the yes was about a card or a process that has changed since.
async fn ask_again_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    record: &store::approval::ApprovalRecord,
    card: &store::card::CardRecord,
    changed: Vec<String>,
) -> Result<(), ActionError> {
    let interruption = record.meta["interruption_id"]
        .as_str()
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .ok_or_else(ActionError::internal)?;
    let interruption = store::coach::get_interruption_tx(&mut *tx, tenant, interruption)
        .await
        .map_err(|error| store_failure("coach: read the interruption", error))?
        .ok_or_else(|| ActionError::resource_not_found("coach interruption"))?;
    let asked_for = asked_for_tx(&mut *tx, tenant, &interruption, card).await?;
    let why = format!(
        "this changed after the earlier question was asked: {}",
        changed.join(", ")
    );
    let mut meta = record.meta.clone();
    if let Some(members) = meta.as_object_mut() {
        members.remove("outcome");
    }
    meta["description"] = json!(question(&interruption, &card.name, &why, &asked_for));
    meta["asked_for"] = asked_for;
    meta["owner_only"] = json!(why);
    meta["why"] = json!(why);
    meta["asked_again_after"] = json!(record.approval.id);
    let open = store::coach::pending_ask_for_update_tx(&mut *tx, tenant, card.card.id)
        .await
        .map_err(|error| store_failure("coach: read the card's open ask", error))?;
    let again = match open {
        Some((open, gate)) if gate == ASK_OWNER_GATE => {
            store::coach::append_ask_meta_tx(&mut *tx, tenant, open, "joined", &meta)
                .await
                .map_err(|error| store_failure("coach: join the open ask", error))?;
            open
        }
        _ => {
            let mut approval = store::approval::NewApproval::new(ASK_OWNER_GATE, "human_approval");
            approval.card_id = record.approval.card_id;
            approval.project_id = record.approval.project_id;
            approval.requested_by = record.requested_by;
            approval.meta = meta;
            store::approval::insert_approval_tx(&mut *tx, tenant, &approval)
                .await
                .map_err(|error| store_failure("coach: ask again", error))?
                .id
        }
    };
    store::coach::move_ask_tx(&mut *tx, tenant, record.approval.id, again)
        .await
        .map_err(|error| store_failure("coach: point the interruptions at the ask", error))?;
    record_outcome_tx(
        tx,
        tenant,
        record.approval.id,
        &json!({ "state": "lapsed", "changed": changed, "asked_again": again }),
    )
    .await
}

/// Whether the pull may take this card out of intake.
///
/// The hold comes first. A card that waits for its pull after a yes is compared with what the
/// question was about once more, because it may have waited for room.
pub(crate) async fn admits_pull_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    card: &store::card::CardRecord,
    action: &str,
) -> Result<(), ActionError> {
    crate::process::runs::ensure_coach_admits_tx(&mut *tx, tenant, card.card.id, action).await?;
    let Some(record) = queued_ask_tx(&mut *tx, tenant, card.card.id).await? else {
        return Ok(());
    };
    let changed = changed_since_tx(&mut *tx, tenant, card, &record.meta["asked_for"]).await?;
    if changed.is_empty() {
        return Ok(());
    }
    // Another pull may have taken the card since; its yes is then used up, not out of date.
    let taken = locked_card_tx(&mut *tx, tenant, card.card.id)
        .await?
        .is_none_or(|now| now.card.list_id != card.card.list_id);
    let queued = queued_ask_tx(&mut *tx, tenant, card.card.id).await?;
    let (false, Some(record)) = (taken, queued) else {
        return Err(ActionError::new(
            409,
            "coach.card_busy",
            "another pull has taken this card",
        ));
    };
    let detail = format!(
        "the card changed after the yes ({}); a person is asked again",
        changed.join(", ")
    );
    ask_again_tx(&mut *tx, tenant, &record, card, changed.clone()).await?;
    // The new question is about the card, so it replaces every other yes that waits for a pull.
    let lapsed = json!({ "state": "lapsed", "changed": changed });
    settle_pull_tx(tx, tenant, card.card.id, &lapsed).await?;
    Err(ActionError::new(409, "coach_ask_pending", detail))
}

/// Record that the pull a yes queued has handed the card on, so the yes is used up.
pub(crate) async fn settle_pull_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    outcome: &Value,
) -> Result<(), ActionError> {
    store::coach::settle_queued_asks_tx(tx, tenant, card_id, outcome)
        .await
        .map_err(|error| store_failure("coach: record the pull", error))
}

/// The answered question whose pull has not happened yet, when the card has one.
async fn queued_ask_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
) -> Result<Option<store::approval::ApprovalRecord>, ActionError> {
    let Some(id) = store::coach::queued_ask_tx(&mut *conn, tenant, card_id)
        .await
        .map_err(|error| store_failure("coach: read the card's queued answer", error))?
    else {
        return Ok(None);
    };
    store::approval::get_approval_tx(conn, tenant, id)
        .await
        .map_err(|error| store_failure("coach: read the answered question", error))
}

fn failed_run_id(asked_for: &Value) -> Option<Uuid> {
    asked_for["failed_run_id"]
        .as_str()
        .and_then(|raw| Uuid::parse_str(raw).ok())
}

/// The run whose failure the question is about, and its inputs.
async fn failed_run_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    asked_for: &Value,
) -> Result<(store::run::RunRecord, Value), ActionError> {
    let run_id = failed_run_id(asked_for).ok_or_else(ActionError::internal)?;
    let detail = store::run::get_run_detail_tx(&mut *conn, tenant, run_id)
        .await
        .map_err(|error| store_failure("coach: read the failed run", error))?
        .ok_or_else(|| ActionError::resource_not_found("run"))?;
    Ok((run_record_tx(conn, tenant, run_id).await?, detail.inputs))
}

async fn run_record_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<store::run::RunRecord, ActionError> {
    store::run::get_run_record_tx(conn, tenant, run_id)
        .await
        .map_err(|error| store_failure("coach: read the failed run", error))?
        .ok_or_else(|| ActionError::resource_not_found("run"))
}

/// The card, locked, so two answers about it are applied one after the other.
async fn locked_card_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
) -> Result<Option<store::card::CardRecord>, ActionError> {
    store::card::lock_card_tx(&mut *conn, tenant, card_id)
        .await
        .map_err(|error| store_failure("coach: lock the card", error))?;
    store::card::get_card_record_tx(conn, tenant, card_id)
        .await
        .map_err(|error| store_failure("coach: read the card", error))
}

async fn record_outcome_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
    outcome: &Value,
) -> Result<(), ActionError> {
    store::coach::record_answer_outcome_tx(conn, tenant, approval_id, outcome)
        .await
        .map_err(|error| store_failure("coach: record what the answer did", error))
}
