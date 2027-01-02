#![forbid(unsafe_code)]
//! Erase a website prospect's personal data on request (#4773).
//!
//! `lead.erasure_preview` shows what would be erased, what stays and what cannot be reached, with
//! a plan code. `lead.erase` runs exactly that plan, after a second person approved it. They are
//! two actions because the approval gate also covers a dry run of a destructive action.
//!
//! No input, reply, event, receipt or log of these actions holds a name, an address or a message:
//! the input is a record id, and the approval is bound to the plan code.
//!
//! What belongs to the person, and how it is replaced, is `conveyor_store::lead_erasure`. The
//! person's address stays behind as a keyed fingerprint only, so that they are not contacted
//! again (`conveyor_store::suppression`).

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Utc};
use conveyor_store as store;
use conveyor_store::lead_erasure::{Erasure, FINISH_KIND, NewErasure, Plan, Scope, UNREACHABLE};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::board::events::{LEAD_ERASED, RawEvent, append_raw_event};
use crate::board::{invalid, store_error};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

/// How long the erasure waits for a lock before it answers that work is under way.
const LOCK_TIMEOUT: &str = "SET LOCAL lock_timeout = '5s'";
/// How often the follow-up job tries again.
const FINISH_ATTEMPTS: i32 = 10;
/// When the follow-up job starts: after every call that was running has ended.
const FINISH_DELAY: chrono::Duration = chrono::Duration::minutes(2);

/// `lead.erasure_preview` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ErasurePreviewIn {
    /// A card of the prospect, or an enquiry that is held for review.
    pub id: Uuid,
}

/// `lead.erase` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EraseIn {
    /// The card or held enquiry that was previewed.
    pub id: Uuid,
    /// The `plan_code` of the preview. The approval is for exactly this plan.
    pub plan_code: String,
}

/// Records of one place that stay.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct KeptOut {
    /// How many.
    pub count: i64,
    /// Their ids.
    pub ids: Vec<Uuid>,
}

/// A record that a person should look at; it is not changed.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ToCheckOut {
    /// `company` or `card`.
    pub kind: String,
    /// Its card id.
    pub id: Uuid,
}

/// A place that this action cannot reach.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct UnreachableOut {
    /// Which place.
    pub place: String,
    /// What that means and who must act.
    pub note: String,
}

/// Work outside the database that follows the erasure.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct FollowUpOut {
    /// `file`, `knowledge`, `knowledge_document`, `event_stream` or `receipt_copy`.
    pub kind: String,
    /// Still to do. A `knowledge_document` is removed by a person.
    pub open: i64,
    /// Done.
    pub done: i64,
}

/// The reply of both actions: a plan before the erasure, the receipt after it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ErasureOut {
    /// `planned` or `erased`.
    pub status: String,
    /// The card or held enquiry it was asked for.
    pub id: Uuid,
    /// The code of the plan.
    pub plan_code: String,
    /// What an approval must be for (`approvals.request` with the input of `lead.erase`).
    pub approval_target: String,
    /// How many records are erased, per place.
    pub erased: BTreeMap<String, i64>,
    /// What stays, per place.
    pub kept: BTreeMap<String, KeptOut>,
    /// The cards that are erased, to open before asking for approval. Empty on a receipt.
    pub cards: Vec<Uuid>,
    /// Further addresses on those cards. They are erased from the cards, but nothing else is
    /// searched by them and they may be contacted again.
    pub other_addresses: i64,
    /// Records to look at by hand. Empty on a receipt.
    pub to_check: Vec<ToCheckOut>,
    /// Places that cannot be reached from here.
    pub unreachable: Vec<UnreachableOut>,
    /// Work outside the database, once erased.
    pub follow_up: Vec<FollowUpOut>,
    /// Whether the service can recognise the person later. An erasure is refused while it cannot.
    pub fingerprint_key_ready: bool,
    /// The receipt id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub receipt_id: Option<Uuid>,
    /// The approval that was used.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approval_id: Option<Uuid>,
    /// Who ran it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub executed_by: Option<Uuid>,
    /// When it was done.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub erased_at: Option<DateTime<Utc>>,
}

fn target_of(plan_code: &str) -> String {
    format!("lead-erasure/{plan_code}")
}

fn target_erase(input: &EraseIn) -> Result<String, String> {
    let code = &input.plan_code;
    if code.len() == 64
        && code
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
    {
        Ok(target_of(code))
    } else {
        Err("plan_code is the 64-character code of a preview".to_owned())
    }
}

/// Only a person runs an erasure; neither an agent or connector, an unattended run, nor an
/// account registered as operated by an agent or a test (#4616/#4717).
async fn require_person(tx: &mut PgConnection, ctx: &HandlerCtx) -> Result<(), ActionError> {
    if ctx.actor_kind != "user" || ctx.channel.is_some() || ctx.engine {
        return Err(ActionError::new(
            403,
            "person_required",
            "a prospect's data is erased by a person",
        ));
    }
    if !store::lead_erasure::approver_is_person_tx(&mut *tx, ctx.actor_id)
        .await
        .map_err(|error| store_error(error, "lead.erase"))?
    {
        return Err(ActionError::new(
            403,
            "person_required",
            "a prospect's data is erased by a person, not an account operated by an agent or a test",
        ));
    }
    Ok(())
}

/// An administrator, or an agent that holds a machine's administrator role: it may prepare an
/// erasure, not run or approve one.
fn require_administrator(ctx: &HandlerCtx) -> Result<(), ActionError> {
    if !ctx.role.is_admin() && !ctx.role.is_kata_executor() {
        return Err(ActionError::new(
            403,
            "administrator_required",
            "only an administrator may erase a prospect's data",
        ));
    }
    Ok(())
}

/// A lock that was not free, or a deadlock, means that somebody is working with the person's data.
fn erase_error(error: sqlx::Error, action: &str) -> ActionError {
    let code = error
        .as_database_error()
        .and_then(|database| database.code().map(|code| code.into_owned()));
    if matches!(code.as_deref(), Some("55P03" | "40P01")) {
        return busy("another request is using these records");
    }
    store_error(error, action)
}

fn busy(what: &str) -> ActionError {
    ActionError::new(
        409,
        "erasure_busy",
        format!("work for this person is under way ({what}); nothing was changed, try again"),
    )
}

fn unreachable_places() -> Vec<UnreachableOut> {
    UNREACHABLE
        .iter()
        .map(|(place, note)| UnreachableOut {
            place: (*place).to_owned(),
            note: (*note).to_owned(),
        })
        .collect()
}

/// The person of a record, or why there is none.
async fn scope_of(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    id: Uuid,
    action: &str,
) -> Result<Scope, ActionError> {
    let scope = store::lead_erasure::scope_tx(&mut *tx, ctx.tenant, id)
        .await
        .map_err(|error| erase_error(error, action))?;
    if !scope.is_empty() {
        return Ok(scope);
    }
    let card: bool =
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM card WHERE tenant_id = $1 AND id = $2)")
            .bind(ctx.tenant.as_uuid())
            .bind(id)
            .fetch_one(&mut *tx)
            .await
            .map_err(|error| erase_error(error, action))?;
    if card {
        return Err(ActionError::new(
            422,
            "not_a_prospect",
            "this card is not a website prospect, lead, contact or opportunity",
        ));
    }
    Err(ActionError::resource_not_found("such prospect"))
}

async fn receipt(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    erasure: Erasure,
    action: &str,
) -> Result<ErasureOut, ActionError> {
    let follow_up = store::lead_erasure::followup_counts_tx(&mut *tx, ctx.tenant, erasure.id)
        .await
        .map_err(|error| store_error(error, action))?
        .into_iter()
        .map(|(kind, open, done)| FollowUpOut { kind, open, done })
        .collect();
    let erased: BTreeMap<String, i64> =
        serde_json::from_value(erasure.erased).map_err(|_| ActionError::internal())?;
    let kept: BTreeMap<String, Vec<Uuid>> =
        serde_json::from_value(erasure.kept).map_err(|_| ActionError::internal())?;
    Ok(ErasureOut {
        status: "erased".to_owned(),
        id: erasure.subject_id,
        approval_target: target_of(&erasure.plan_code),
        plan_code: erasure.plan_code,
        erased,
        kept: kept
            .into_iter()
            .map(|(place, ids)| (place, kept_out(ids)))
            .collect(),
        cards: Vec::new(),
        other_addresses: 0,
        to_check: Vec::new(),
        unreachable: unreachable_places(),
        follow_up,
        fingerprint_key_ready: store::suppression::keyring().is_ok(),
        receipt_id: Some(erasure.id),
        approval_id: Some(erasure.approval_id),
        executed_by: Some(erasure.executed_by),
        erased_at: erasure.applied_at,
    })
}

fn kept_out(ids: Vec<Uuid>) -> KeptOut {
    KeptOut {
        count: ids.len() as i64,
        ids,
    }
}

/// Show what an erasure would do. It changes nothing.
///
/// For a prospect that was erased it answers with the receipt.
#[crate::action(
    name = "lead.erasure_preview",
    version = 1,
    kind = "internal",
    scopes = ["cards:read"],
    idempotent = true,
    timeout_ms = 120000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn lead_erasure_preview(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ErasurePreviewIn,
) -> Result<HandlerOutput<ErasureOut>, ActionError> {
    let action = "lead.erasure_preview";
    require_administrator(&ctx)?;
    if let Some(erasure) =
        store::lead_erasure::find_erasure_tx(&mut *tx, ctx.tenant, Some(input.id), None)
            .await
            .map_err(|error| store_error(error, action))?
    {
        return Ok(HandlerOutput::ok(
            receipt(&mut *tx, &ctx, erasure, action).await?,
        ));
    }
    let scope = scope_of(&mut *tx, &ctx, input.id, action).await?;
    let plan = store::lead_erasure::plan_tx(&mut *tx, ctx.tenant, &scope)
        .await
        .map_err(|error| store_error(error, action))?;
    let to_check = store::lead_erasure::to_check_tx(&mut *tx, ctx.tenant, &scope)
        .await
        .map_err(|error| store_error(error, action))?
        .into_iter()
        .map(|(kind, id)| ToCheckOut { kind, id })
        .collect();
    Ok(HandlerOutput::ok(ErasureOut {
        status: "planned".to_owned(),
        id: input.id,
        approval_target: target_of(&plan.code),
        erased: Plan::counts(&plan.erase),
        kept: plan
            .keep
            .iter()
            .filter(|(_, ids)| !ids.is_empty())
            .map(|(place, ids)| ((*place).to_owned(), kept_out(ids.clone())))
            .collect(),
        plan_code: plan.code,
        cards: scope.cards.clone(),
        other_addresses: scope.other_addresses as i64,
        to_check,
        unreachable: unreachable_places(),
        follow_up: Vec::new(),
        fingerprint_key_ready: store::suppression::keyring().is_ok(),
        receipt_id: None,
        approval_id: None,
        executed_by: None,
        erased_at: None,
    }))
}

/// Erase a prospect's personal data: exactly the previewed plan, all of it or nothing.
///
/// An administrator runs it with the approval of another person. It cannot be undone. Quotes, sent
/// proposals and contracts, acceptances and invoices stay and are listed.
#[crate::action(
    name = "lead.erase",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = true,
    timeout_ms = 120000,
    effect = "destructive",
    confirm = "none",
    tenancy = "tenant",
    approval_target = "target_erase",
    proposal_required = true
)]
async fn lead_erase(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: EraseIn,
) -> Result<HandlerOutput<ErasureOut>, ActionError> {
    let action = "lead.erase";
    require_person(&mut *tx, &ctx).await?;
    require_administrator(&ctx)?;
    let target =
        target_erase(&input).map_err(|detail| invalid("plan_code", "invalid_value", detail))?;
    let approval = require_second_person(&mut *tx, &ctx, action, &target).await?;
    let failed = |error: sqlx::Error| erase_error(error, action);

    sqlx::query(LOCK_TIMEOUT)
        .execute(&mut *tx)
        .await
        .map_err(failed)?;
    // No enquiry is recorded, released or dismissed until this ends.
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(format!("lead:intake:{}", ctx.tenant.as_uuid()))
        .execute(&mut *tx)
        .await
        .map_err(failed)?;
    if let Some(erasure) =
        store::lead_erasure::find_erasure_tx(&mut *tx, ctx.tenant, None, Some(approval))
            .await
            .map_err(failed)?
    {
        if erasure.subject_id == input.id && erasure.plan_code == input.plan_code {
            return Ok(HandlerOutput::ok(
                receipt(&mut *tx, &ctx, erasure, action).await?,
            ));
        }
        return Err(ActionError::new(
            409,
            "approval_already_used",
            "this approval was used for another erasure",
        ));
    }
    let keys = store::suppression::keyring().map_err(|_| {
        store_error(
            sqlx::Error::Configuration(Box::new(store::suppression::KeyUnavailable)),
            action,
        )
    })?;

    let first = scope_of(&mut *tx, &ctx, input.id, action).await?;
    lock_work_tx(&mut *tx, &ctx, &first).await.map_err(failed)?;
    // Counted again under the locks: what was approved is what is erased.
    let scope = scope_of(&mut *tx, &ctx, input.id, action).await?;
    let plan = store::lead_erasure::plan_tx(&mut *tx, ctx.tenant, &scope)
        .await
        .map_err(failed)?;
    if plan.code != input.plan_code {
        return Err(ActionError::new(
            409,
            "erasure_plan_changed",
            "the prospect's records changed after the preview; nothing was erased. Preview again \
             and ask for a new approval",
        ));
    }
    for address in &scope.addresses {
        if !store::suppression::try_lock_address_tx(&mut *tx, ctx.tenant, address)
            .await
            .map_err(failed)?
        {
            return Err(busy("a message is being sent"));
        }
    }
    refuse_while_busy(&mut *tx, &ctx, &scope, action).await?;

    stop_runs(&mut *tx, &ctx, &scope, action).await?;
    let boards = boards_tx(&mut *tx, &ctx, &scope).await.map_err(failed)?;
    let mut followups = store::lead_erasure::outside_copies_tx(&mut *tx, ctx.tenant, &scope)
        .await
        .map_err(failed)?;
    if store::lead_erasure::has_published_tx(&mut *tx, ctx.tenant)
        .await
        .map_err(failed)?
    {
        followups.push(("event_stream".to_owned(), "records".to_owned()));
    }

    let erasure = store::lead_erasure::insert_tx(
        &mut *tx,
        ctx.tenant,
        &NewErasure {
            subject: input.id,
            approval,
            executor: ctx.actor_id,
            plan: &plan,
        },
    )
    .await
    .map_err(failed)?;
    store::lead_erasure::apply_locked_tx(&mut *tx, erasure)
        .await
        .map_err(failed)?;
    crate::lead_held::dismiss_for_erasure_tx(
        &mut *tx,
        ctx.tenant,
        ctx.actor_id,
        plan.to_erase("lead_held_enquiry"),
    )
    .await
    .map_err(failed)?;
    store::lead_erasure::redact_shared_tx(&mut *tx, ctx.tenant, &scope)
        .await
        .map_err(failed)?;
    store::lead_erasure::apply_tx(&mut *tx, ctx.tenant, &scope, &plan)
        .await
        .map_err(failed)?;
    for event in store::lead_erasure::delete_events_tx(&mut *tx, ctx.tenant, &scope)
        .await
        .map_err(failed)?
    {
        followups.push(("event_stream".to_owned(), format!("event:{event}")));
    }
    // Work that started while this ran has committed its status by now.
    refuse_while_busy(&mut *tx, &ctx, &scope, action).await?;

    for address in &scope.addresses {
        let print = keys
            .current(ctx.tenant, address)
            .map_err(|_| ActionError::internal())?;
        store::suppression::remember_tx(&mut *tx, ctx.tenant, erasure, &print)
            .await
            .map_err(failed)?;
    }
    followups.push(("receipt_copy".to_owned(), format!("erasure:{erasure}")));
    store::lead_erasure::add_followups_tx(&mut *tx, ctx.tenant, erasure, &followups)
        .await
        .map_err(failed)?;
    store::jobs::enqueue_tx(
        &mut *tx,
        ctx.tenant,
        FINISH_KIND,
        &format!("lead-erasure:{erasure}"),
        json!({"erasure_id": erasure}),
        Some(Utc::now() + FINISH_DELAY),
        FINISH_ATTEMPTS,
    )
    .await
    .map_err(failed)?;
    announce(&mut *tx, &ctx, erasure, &boards).await?;

    let stored = store::lead_erasure::find_erasure_tx(&mut *tx, ctx.tenant, None, Some(approval))
        .await
        .map_err(failed)?
        .ok_or_else(ActionError::internal)?;
    Ok(HandlerOutput::ok(
        receipt(&mut *tx, &ctx, stored, action).await?,
    ))
}

/// The approval of this plan by a person who neither asked for it nor runs it.
///
/// The gate before the handler checks the same, but lets a tenant whose policy waives approvals
/// through. That policy does not apply to an erasure.
async fn require_second_person(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    action: &'static str,
    target: &str,
) -> Result<Uuid, ActionError> {
    use crate::control::approvals::{refuse_approver_execution_tx, require_approval_tx};
    let approval = require_approval_tx(&mut *tx, ctx, action, target, ctx.approval_id).await?;
    refuse_approver_execution_tx(&mut *tx, ctx, action, approval).await?;
    let second = store::lead_erasure::second_person_approved_tx(
        &mut *tx,
        ctx.tenant,
        approval,
        ctx.actor_id,
    )
    .await
    .map_err(|error| store_error(error, action))?;
    if second {
        return Ok(approval);
    }
    Err(ActionError::new(
        403,
        "second_person_required",
        "an erasure needs the approval of a second person, given by that person in the application",
    ))
}

/// Take the locks of every action that hands a prospect over or runs a sequence, then the cards.
/// Each kind is taken in the order of its ids, so two erasures cannot block each other.
async fn lock_work_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    scope: &Scope,
) -> Result<(), sqlx::Error> {
    let tenant = ctx.tenant.as_uuid();
    let enrollments: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM demand_sequence_enrollment WHERE tenant_id = $1 AND card_id = ANY($2)",
    )
    .bind(tenant)
    .bind(&scope.cards)
    .fetch_all(&mut *tx)
    .await?;
    for (kind, ids) in [
        ("sdr:handover", &scope.conversations),
        ("lead:handover", &scope.cards),
        ("sequence:enrollment", &enrollments),
    ] {
        for id in ids.iter().collect::<BTreeSet<_>>() {
            sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
                .bind(format!("{kind}:{tenant}:{id}"))
                .execute(&mut *tx)
                .await?;
        }
    }
    store::lead_erasure::lock_cards_tx(&mut *tx, ctx.tenant, &scope.cards).await
}

async fn refuse_while_busy(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    scope: &Scope,
    action: &str,
) -> Result<(), ActionError> {
    match store::lead_erasure::busy_with_tx(&mut *tx, ctx.tenant, scope)
        .await
        .map_err(|error| erase_error(error, action))?
    {
        Some(what) => Err(busy(&what)),
        None => Ok(()),
    }
}

/// Cancel the person's waiting runs, before their data goes: cancelling writes one more record.
async fn stop_runs(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    scope: &Scope,
    action: &str,
) -> Result<(), ActionError> {
    let waiting = store::lead_erasure::waiting_runs_tx(&mut *tx, ctx.tenant, &scope.runs)
        .await
        .map_err(|error| erase_error(error, action))?;
    // A direct, narrow cancellation: the normal `run.cancel` path also writes the run's terminal
    // memory row and enqueues a consolidation job, which would put the erased person's data back
    // right before this transaction deletes the memory. The guard repeats the two legal
    // transitions the domain allows (`queued | waiting_approval -> cancelled`).
    if !waiting.is_empty() {
        sqlx::query(
            "UPDATE run SET status = 'cancelled', error_class = 'lead_erased',
                version = version + 1, updated_at = now(),
                finished_at = coalesce(finished_at, now())
              WHERE tenant_id = $1 AND id = ANY($2)
                AND status IN ('queued', 'waiting_approval')",
        )
        .bind(ctx.tenant.as_uuid())
        .bind(&waiting)
        .execute(&mut *tx)
        .await
        .map_err(|error| erase_error(error, action))?;
    }
    sqlx::query(
        "UPDATE run_step SET status = 'skipped', finished_at = now(), updated_at = now()
          WHERE tenant_id = $1 AND run_id = ANY($2) AND status = 'queued'",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(&scope.runs)
    .execute(&mut *tx)
    .await
    .map_err(|error| erase_error(error, action))?;
    sqlx::query(
        "UPDATE approval SET status = 'voided', version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND status = 'pending' AND gate <> 'lead.erase'
            AND (run_id = ANY($2) OR card_id = ANY($3))",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(&scope.runs)
    .bind(&scope.cards)
    .execute(&mut *tx)
    .await
    .map_err(|error| erase_error(error, action))?;
    Ok(())
}

/// The cards per board, for the message to systems that received them.
async fn boards_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    scope: &Scope,
) -> Result<BTreeMap<Uuid, Vec<Uuid>>, sqlx::Error> {
    let rows: Vec<(Uuid, Uuid)> = sqlx::query_as(
        "SELECT board_id, id FROM card WHERE tenant_id = $1 AND id = ANY($2) ORDER BY id",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(&scope.cards)
    .fetch_all(&mut *tx)
    .await?;
    let mut boards: BTreeMap<Uuid, Vec<Uuid>> = BTreeMap::new();
    for (board, card) in rows {
        boards.entry(board).or_default().push(card);
    }
    Ok(boards)
}

/// Tell subscribed systems to erase their copy. Ordinary card events are not written: they would
/// send the old text once more.
async fn announce(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    erasure: Uuid,
    boards: &BTreeMap<Uuid, Vec<Uuid>>,
) -> Result<(), ActionError> {
    let mut messages: Vec<(Option<Uuid>, &[Uuid])> = boards
        .iter()
        .map(|(board, cards)| (Some(*board), cards.as_slice()))
        .collect();
    if messages.is_empty() {
        messages.push((None, &[]));
    }
    for (board_id, cards) in messages {
        let document = json!({"id": erasure, "card_ids": cards});
        append_raw_event(
            &mut *tx,
            ctx,
            &RawEvent {
                topic: board_id.map_or_else(
                    || format!("lead_erasure:{erasure}"),
                    |board| format!("board:{board}"),
                ),
                board_id,
                aggregate_type: "lead_erasure",
                aggregate_id: erasure,
                event_type: LEAD_ERASED,
                payload: document.clone(),
                data: document,
                prev_data: Value::Null,
            },
        )
        .await?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_approval_target_is_the_plan_and_nothing_else() {
        let input = |plan_code: String| EraseIn {
            id: Uuid::nil(),
            plan_code,
        };
        assert_eq!(
            target_erase(&input("a1".repeat(32))),
            Ok(format!("lead-erasure/{}", "a1".repeat(32)))
        );
        for bad in ["", "abc", &"A1".repeat(32), &"g1".repeat(32)] {
            assert!(target_erase(&input(bad.to_owned())).is_err(), "{bad}");
        }
    }
}
