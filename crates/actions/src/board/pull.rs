#![forbid(unsafe_code)]
//! S13 §5.8's two computed handlers: `wip.pull` and `err.card`.
//!
//! **`wip.pull`** — the platform job behind S13's re-authored `wip.pull` flow (R346). The old
//! recorded flow selected TODO cards against a WIP limit and moved them to READY. The conveyor's
//! board already carries the cap (`list.wip_limit`) and the move invariants
//! (`domain::board::may_move`), so the selection is the only new code: the **intake** lane's
//! live cards in position order, up to `wip_limit − active_count`. Every move goes through the
//! `cards.move` action — the same matrix check, position arithmetic, event and precondition a
//! person's move uses — so this job cannot invent a transition the board refuses.
//!
//! **`err.card`** — the old error trigger, now a `run.failed` consumer. One `err.card` job per
//! failed run reaches [`err_card`], which moves the card to the board's waiting lane (the old
//! flow's BLOCKED), writes one failure comment and starts the coach as a root run. Every step
//! is a real action invocation with a per-run `Idempotency-Key`, so an at-least-once delivery
//! cannot comment or start the coach twice.
//!
//! Recorded deltas vs. the old flows (`parity/flow-dispositions.tsv`): the conveyor has no
//! per-card `requires` graph, no structural/closure card-type classes and no `DROPPED` lane;
//! the kata-board exclusion is not ported (a kata project uses its own board). A card the
//! matrix refuses is skipped and counted, never treated as a job failure.

use conveyor_auth::Role;
use conveyor_domain::{ListKind, RunStatus, TenantId, WipLimit, WipSlots, wip_slots};
use conveyor_store as store;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::invoke::{ActionError, Authority, HandlerCtx, InvokeRequest, invoke};
use crate::registry::registry;

use super::{list_error, store_error};

/// What one pull did.
#[derive(Clone, Debug, Default)]
pub struct PullOutcome {
    /// Cards already in the active lane.
    pub busy: i64,
    /// The effective active-lane cap (explicit `wip_limit`, or the automatic default 3).
    pub limit: Option<i32>,
    /// Cards moved to active.
    pub moved: usize,
    /// Cards the matrix refused (logged, never a job failure), and cards the coach holds in intake.
    pub skipped: usize,
    /// Moved non-start cards handed to a delivery run.
    pub started: usize,
    /// Moved non-start cards left in active with a named pending delivery reason.
    pub pending: usize,
}

/// Whether a card entering a lane of this kind makes the board pull (S13 §5.8).
///
/// The bus consumer pulls on it, and the coach reads it before an agent may answer an ask, so the
/// two cannot disagree about which move sets other cards in motion (#4593).
pub fn lane_entry_pulls(kind: ListKind) -> bool {
    kind == ListKind::Active
}

/// How many intake cards one read of the selection takes.
const INTAKE_PAGE: i64 = 200;

/// Pull eligible intake cards into the active lane for one board.
pub async fn wip_pull(
    pool: &PgPool,
    app_key: &str,
    tenant: TenantId,
    board_id: Uuid,
) -> Result<PullOutcome, ActionError> {
    pull(pool, app_key, tenant, board_id, None).await
}

/// Pull one intake card, the one a yes to the coach's question was about (#4593).
///
/// It takes a free slot or none: when the lane is full the card waits for the board's next pull.
pub async fn wip_pull_card(
    pool: &PgPool,
    app_key: &str,
    tenant: TenantId,
    board_id: Uuid,
    card_id: Uuid,
) -> Result<PullOutcome, ActionError> {
    pull(pool, app_key, tenant, board_id, Some(card_id)).await
}

async fn pull(
    pool: &PgPool,
    app_key: &str,
    tenant: TenantId,
    board_id: Uuid,
    only: Option<Uuid>,
) -> Result<PullOutcome, ActionError> {
    let action = "wip.pull";
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(|error| {
        tracing::error!(%error, "wip.pull: open the scoped transaction");
        ActionError::internal()
    })?;
    let board = store::board::get_board_tx(&mut tx, tenant, board_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("board"))?;
    // #2604 P3: the board's pull is a launch path too — a card on a project that may not start
    // is refused by the same project-start authority as process, workflow and project starts.
    crate::programme::assert_project_can_start(&mut tx, tenant, board.project_id).await?;
    // #4677/#4690 one shared automatic-start brake: the pull only runs for a board whose
    // project is standalone or whose tranche is the closure turn in `authorised`/`in_review`;
    // planned is not auto-pulled, and paused/stopped/retired refuse.
    match store::spine::automatic_project_start_gate_tx(&mut tx, tenant, board.project_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "wip.pull: read the automatic-start brake");
            ActionError::internal()
        })? {
        store::spine::AutomaticStartGate::Allowed
        | store::spine::AutomaticStartGate::Standalone => {}
        store::spine::AutomaticStartGate::Missing => {
            return Err(ActionError::new(
                409,
                "tranche_not_authorised",
                format!(
                    "project {} belongs to a programme that declares no tranche row; automatic pull is refused",
                    board.project_id
                ),
            ));
        }
        store::spine::AutomaticStartGate::NotClosureTurn { number, turn } => {
            return Err(ActionError::new(
                409,
                "tranche_not_closure_turn",
                format!(
                    "project {} sits in tranche {number}, not the closure turn {}; automatic pull waits for the closure turn",
                    board.project_id,
                    turn.map(|value| value.to_string())
                        .unwrap_or_else(|| "none".to_owned())
                ),
            ));
        }
        store::spine::AutomaticStartGate::TrancheNotAuthorised { state } => {
            return Err(ActionError::new(
                409,
                "tranche_not_authorised",
                format!(
                    "project {} sits in {state} tranche; automatic pull requires authorised or in_review (paused and stopped refuse)",
                    board.project_id
                ),
            ));
        }
    }
    let intake = store::list::list_of_kind_tx(&mut tx, tenant, board_id, ListKind::Intake)
        .await
        .map_err(|error| list_error(error, action))?
        .ok_or_else(|| ActionError::new(409, "no_intake_lane", "the board has no intake lane"))?;
    let active = store::list::list_of_kind_tx(&mut tx, tenant, board_id, ListKind::Active)
        .await
        .map_err(|error| list_error(error, action))?
        .ok_or_else(|| ActionError::new(409, "no_active_lane", "the board has no active lane"))?;
    let busy = store::card::count_live_cards_in_list_tx(&mut tx, tenant, active.list.id)
        .await
        .map_err(|error| store_error(error, action))?;
    // A missing `wip_limit` is the small automatic default (3 active cards per board), never
    // unlimited; an explicit lane limit keeps precedence. A cap that is already met selects
    // nothing, so the job is a no-op rather than an error. `busy` is a live-card count (never
    // negative); a negative stored cap clamps to zero, as the old formula did.
    let limit = store::list::automatic_wip_limit(active.list.wip_limit);
    let slots = match wip_slots(
        WipLimit::Capped(u32::try_from(limit.max(0)).unwrap_or(u32::MAX)),
        u32::try_from(busy).unwrap_or(u32::MAX),
    ) {
        WipSlots::Unlimited => i64::MAX,
        WipSlots::Remaining(remaining) => i64::from(remaining),
    };
    let mut selected = Vec::new();
    let mut held = 0;
    let wanted = usize::try_from(slots)
        .unwrap_or(usize::MAX)
        .min(only.map_or(usize::MAX, |_| 1));
    let mut cursor = None;
    // Held cards keep their place in front, so the read goes on past them to the free ones.
    while selected.len() < wanted {
        let page = store::card::card_page_in_list_tx(
            &mut tx,
            tenant,
            board_id,
            Some(intake.list.id),
            cursor,
            INTAKE_PAGE,
        )
        .await
        .map_err(|error| store_error(error, action))?;
        let Some(last) = page.last() else {
            break;
        };
        cursor = Some((last.position, last.card.id));
        for record in page {
            if selected.len() >= wanted {
                break;
            }
            if only.is_some_and(|only| only != record.card.id) {
                continue;
            }
            // A card the coach holds keeps its place in intake and takes no slot; a pull after the
            // hold is lifted finds it there (#4593).
            match crate::coach::answer::admits_pull_tx(&mut tx, tenant, &record, action).await {
                Ok(()) => {
                    selected.push((record.card.id, record.card.version.get(), record.position));
                }
                Err(error) if error.status >= 500 => return Err(error),
                Err(_) => held += 1,
            }
        }
    }
    tx.commit().await.map_err(|error| {
        tracing::error!(%error, "wip.pull: commit the selection");
        ActionError::internal()
    })?;

    let mut outcome = PullOutcome {
        busy,
        limit: Some(limit),
        skipped: held,
        ..PullOutcome::default()
    };
    let restore_lane = RestoreLane {
        board_id,
        active_list_id: active.list.id,
        intake_list_id: intake.list.id,
        intake_wip_limit: intake.list.wip_limit,
    };
    let mut moved = Vec::new();
    for (card_id, version, original_position) in selected {
        let request = InvokeRequest {
            credential_alias: None,
            action: "cards.move".to_owned(),
            input: json!({
                "id": card_id,
                "list_id": active.list.id,
                "_version": version,
            }),
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id: Uuid::nil(),
            actor_kind: "service".to_owned(),
            role: Role::KataExecutor,
            policy: Default::default(),
            authority: Authority::Internal,
            request_id: None,
            trace_id: None,
            depth: 0,
            app_key: app_key.to_owned(),
            usage: None,
        };
        match invoke(pool, registry(), tenant, request).await {
            Ok(_) => {
                outcome.moved += 1;
                moved.push((card_id, original_position));
            }
            Err(error) => {
                // A matrix refusal is a real answer about that card (e.g. a phase gate);
                // skipping it is correct. A transport failure is the job's problem and the
                // worker maps the status; any cards already moved this pull are put back so a
                // failed pull strands nothing in Active.
                if error.status >= 500 {
                    if !moved.is_empty() {
                        restore_moved_cards(pool, app_key, tenant, &restore_lane, &moved).await;
                    }
                    return Err(error);
                }
                tracing::warn!(%error, %card_id, "wip.pull: the move was refused");
                outcome.skipped += 1;
            }
        }
    }
    // #2609: moving cards toward active is a handoff — call the one project-start seam once
    // this pull actually moved a card. A project whose start was pending starts its start
    // process once when the content is ready; otherwise the seam records the named pending
    // prerequisite. A refusal other than a pending prerequisite is surfaced; because the seam
    // runs after the moves, the moved cards are put back in intake first (#2654 P2), so a
    // refusal never leaves a card in Active with neither a live run nor a pending reason.
    if outcome.moved > 0 {
        if let Err(error) =
            crate::board::projects::handoff_project_start(pool, app_key, tenant, board.project_id)
                .await
        {
            restore_moved_cards(pool, app_key, tenant, &restore_lane, &moved).await;
            return Err(error);
        }
        // #2701: every moved non-start card is handed to the existing delivery run-admission
        // path, so a pulled card has either a queued delivery run or a named pending reason.
        for (index, (card_id, _)) in moved.iter().enumerate() {
            match super::delivery::handoff_delivery(pool, app_key, tenant, *card_id).await {
                Ok(super::delivery::DeliveryOutcome::Started { .. }) => outcome.started += 1,
                Ok(super::delivery::DeliveryOutcome::Pending { .. }) => outcome.pending += 1,
                Ok(super::delivery::DeliveryOutcome::StartCard) => {}
                Err(error) => {
                    // A hard admission failure (5xx / database) is the job's problem: the cards
                    // not yet handed off are put back in intake, while the cards already handed
                    // off keep their run or named pending meta in Active.
                    restore_unhandled_moved_cards(
                        pool,
                        app_key,
                        tenant,
                        &restore_lane,
                        board.project_id,
                        &moved[index..],
                    )
                    .await;
                    return Err(error);
                }
            }
        }
    }
    Ok(outcome)
}

/// Put the moved cards a failed delivery handoff left unhanded back into the intake lane.
///
/// `remaining` is the suffix of the moved cards the delivery loop did not finish. The project's
/// actual start card is excluded: `handoff_project_start` already succeeded, so the start seam
/// owns it (its start run or its named pending start reason), and returning it to intake would
/// strand a started card. When the start card cannot be resolved (a database error or no live
/// start card), the compensation falls back to excluding cards of the start card type so the
/// real start card is never restored. Cards the loop already handed off are never in
/// `remaining`, so they keep their delivery run or named pending meta in Active.
async fn restore_unhandled_moved_cards(
    pool: &PgPool,
    app_key: &str,
    tenant: TenantId,
    lane: &RestoreLane,
    project_id: Uuid,
    remaining: &[(Uuid, rust_decimal::Decimal)],
) {
    if remaining.is_empty() {
        return;
    }
    let to_restore: Vec<(Uuid, rust_decimal::Decimal)> =
        match resolve_project_start_card(pool, tenant, project_id).await {
            Some(start_card) => remaining
                .iter()
                .copied()
                .filter(|(card_id, _)| *card_id != start_card)
                .collect(),
            None => {
                let excluded = start_card_type_ids(pool, tenant, remaining).await;
                remaining
                    .iter()
                    .copied()
                    .filter(|(card_id, _)| !excluded.contains(card_id))
                    .collect()
            }
        };
    if !to_restore.is_empty() {
        restore_moved_cards(pool, app_key, tenant, lane, &to_restore).await;
    }
}

/// Resolve the project's actual start card, preferring the id the project recorded in its
/// `meta.start_card_id`. `None` means the lookup failed (a database error or no live start
/// card), so the caller falls back to the start-card type check.
async fn resolve_project_start_card(
    pool: &PgPool,
    tenant: TenantId,
    project_id: Uuid,
) -> Option<Uuid> {
    let mut tx = match store::begin_scoped(pool, tenant).await {
        Ok(tx) => tx,
        Err(error) => {
            tracing::warn!(
                %error,
                "wip.pull: open the start-card read for the compensation"
            );
            return None;
        }
    };
    let project = match store::project::get_project_tx(&mut tx, tenant, project_id).await {
        Ok(Some(project)) => project,
        Ok(None) => {
            tracing::warn!(
                project_id = %project_id,
                "wip.pull: the project is missing; falling back to the start-card type check \
                 for the compensation"
            );
            let _ = tx.rollback().await;
            return None;
        }
        Err(error) => {
            tracing::warn!(
                %error,
                project_id = %project_id,
                "wip.pull: read the project for the start-card compensation; falling back to \
                 the start-card type check"
            );
            let _ = tx.rollback().await;
            return None;
        }
    };
    let preferred = project
        .meta
        .get(super::projects::START_META_CARD_ID)
        .and_then(|value| value.as_str())
        .and_then(|raw| Uuid::parse_str(raw).ok());
    match store::project::project_start_card_tx(
        &mut tx,
        tenant,
        project_id,
        super::projects::START_CARD_TYPE_CODE,
        preferred,
    )
    .await
    {
        Ok(Some(start_card)) => {
            if let Err(error) = tx.commit().await {
                tracing::warn!(
                    %error,
                    "wip.pull: close the start-card read for the compensation"
                );
            }
            Some(start_card)
        }
        Ok(None) => {
            tracing::warn!(
                project_id = %project_id,
                "wip.pull: no live start card resolved; falling back to the start-card type \
                 check for the compensation"
            );
            let _ = tx.rollback().await;
            None
        }
        Err(error) => {
            tracing::warn!(
                %error,
                project_id = %project_id,
                "wip.pull: read the project start card for the compensation; falling back to \
                 the start-card type check"
            );
            let _ = tx.rollback().await;
            None
        }
    }
}

/// The remaining card ids whose card type is the start-card type, for the compensation's
/// type-based fallback when the project's actual start card cannot be resolved. A card whose
/// type cannot be read is excluded too, so a failed lookup never restores the start card.
async fn start_card_type_ids(
    pool: &PgPool,
    tenant: TenantId,
    remaining: &[(Uuid, rust_decimal::Decimal)],
) -> std::collections::HashSet<Uuid> {
    let mut ids = std::collections::HashSet::new();
    let mut tx = match store::begin_scoped(pool, tenant).await {
        Ok(tx) => tx,
        Err(error) => {
            tracing::warn!(
                %error,
                "wip.pull: open the start-card type read for the compensation"
            );
            return remaining.iter().map(|(card_id, _)| *card_id).collect();
        }
    };
    for (card_id, _) in remaining {
        match store::card::get_card_record_tx(&mut tx, tenant, *card_id).await {
            Ok(Some(record)) if record.card_type_code == super::projects::START_CARD_TYPE_CODE => {
                ids.insert(*card_id);
            }
            Ok(Some(_)) | Ok(None) => {}
            Err(error) => {
                tracing::warn!(
                    %error,
                    %card_id,
                    "wip.pull: read a remaining card's type for the compensation; not restoring \
                     it"
                );
                ids.insert(*card_id);
            }
        }
    }
    let _ = tx.rollback().await;
    ids
}

/// The lanes a rejected handoff's moved cards are returned to.
struct RestoreLane {
    board_id: Uuid,
    active_list_id: Uuid,
    intake_list_id: Uuid,
    intake_wip_limit: Option<i32>,
}

/// Put the cards a rejected handoff moved back into the intake lane.
///
/// One tenant-scoped transaction under the board's advisory lock (the same lock `cards.move`
/// takes). Each card that is still in the active lane is moved back to its original intake
/// position through [`store::card::move_card_tx`] — the same store writer `cards.move` uses, so
/// the version bump and `prev_list_id` match — and a `card.moved` event plus the flow inputs
/// are recorded exactly as a `cards.move` reversal would. A card that changed lane meanwhile is
/// left alone and a per-card failure is logged without stopping the others; the caller still
/// returns the original handoff refusal.
async fn restore_moved_cards(
    pool: &PgPool,
    app_key: &str,
    tenant: TenantId,
    lane: &RestoreLane,
    moved: &[(Uuid, rust_decimal::Decimal)],
) {
    let action = "wip.pull";
    let mut tx = match store::begin_scoped(pool, tenant).await {
        Ok(tx) => tx,
        Err(error) => {
            tracing::error!(%error, "wip.pull: open the compensation transaction");
            return;
        }
    };
    if let Err(error) = store::position::lock_board_tx(&mut tx, tenant, lane.board_id).await {
        tracing::error!(%error, "wip.pull: lock the board for the compensation");
        return;
    }
    let ctx = crate::executor::service_ctx(tenant, None, app_key, action);
    for (card_id, original_position) in moved {
        match restore_one_moved_card(&mut tx, &ctx, tenant, lane, *card_id, *original_position)
            .await
        {
            Ok(true) => {}
            Ok(false) => {
                tracing::info!(
                    %card_id,
                    "wip.pull: the moved card changed lane; not restoring it"
                );
            }
            Err(error) => {
                tracing::error!(%error, %card_id, "wip.pull: restore the moved card");
            }
        }
    }
    if let Err(error) = tx.commit().await {
        tracing::error!(%error, "wip.pull: commit the compensation");
    }
}

/// Move one card back from the active lane to its original intake position, or `Ok(false)` when
/// it is no longer in the active lane.
async fn restore_one_moved_card(
    conn: &mut sqlx::PgConnection,
    ctx: &HandlerCtx,
    tenant: TenantId,
    lane: &RestoreLane,
    card_id: Uuid,
    original_position: rust_decimal::Decimal,
) -> Result<bool, ActionError> {
    let action = "wip.pull";
    for attempt in 0..2 {
        let before = store::card::get_card_record_tx(&mut *conn, tenant, card_id)
            .await
            .map_err(|error| store_error(error, action))?
            .ok_or_else(|| ActionError::resource_not_found("card"))?;
        if before.card.list_id != lane.active_list_id || before.card.archived_at.is_some() {
            return Ok(false);
        }
        match store::card::move_card_tx(
            &mut *conn,
            tenant,
            card_id,
            lane.intake_list_id,
            original_position,
            before.card.version,
        )
        .await
        .map_err(|error| crate::board::cards::card_store_error(error, action))?
        {
            Some(_) => {
                let after = store::card::get_card_record_tx(&mut *conn, tenant, card_id)
                    .await
                    .map_err(|error| store_error(error, action))?
                    .ok_or_else(|| ActionError::resource_not_found("card"))?;
                crate::board::events::card_event(
                    &mut *conn,
                    ctx,
                    &after,
                    crate::board::events::CARD_MOVED,
                    json!({
                        "card_id": after.card.id,
                        "from_list_id": lane.active_list_id,
                        "to_list_id": after.card.list_id,
                        "position": crate::board::views::position_f64(after.position),
                    }),
                    crate::board::cards::card_json(&after),
                    crate::board::cards::card_json(&before),
                )
                .await?;
                crate::coach::flow_inputs_after_move(
                    &mut *conn,
                    ctx.clone(),
                    after.card.id,
                    ListKind::Active,
                    ListKind::Intake,
                    lane.intake_wip_limit,
                    lane.intake_list_id,
                )
                .await;
                return Ok(true);
            }
            // A concurrent edit bumped the version between the read and the conditional UPDATE;
            // re-read once and retry. A second miss leaves the card as another writer set it.
            None if attempt == 0 => continue,
            None => return Ok(false),
        }
    }
    Ok(false)
}

/// The process `err.card` starts on the failed run's card (S13 §5.8).
///
/// It is a **root** run, not a child: the failed run is terminal, so `uq_run_live`'s root slot
/// is free. The old flow's coach child could not start under the card-wide index; since `0035`
/// the index is root-only and a coach for a dead run has no live parent to hang from.
pub const COACH_ERROR_PROCESS: &str = "cap.kanban_coach.handle_error.v2";

/// The failure comment's marker: the old flow's `BLOCKED/flow_error` line, kept verbatim so a
/// person (and the parity ledger) can still recognise it.
pub const ERR_CARD_COMMENT_MARKER: &str = "BLOCKED/flow_error";

/// What one `err.card` handler did.
#[derive(Clone, Debug, Default)]
pub struct ErrCardOutcome {
    /// The card the failed run belongs to; `None` when the run is gone, not failed, or
    /// project-scoped (no card to move).
    pub card_id: Option<Uuid>,
    /// True when this call moved the card to the waiting lane.
    pub moved: bool,
    /// True when the failure comment exists after this call (written or replayed).
    pub commented: bool,
    /// The live root run occupying the card's slot after this call: the coach this handler
    /// started, or the one that was already there (then `coach_skipped` is true).
    pub coach_run_id: Option<Uuid>,
    /// True when no coach was started: a live root run already held the card, or the recursion
    /// guard refused (a coach about a coach, a closed project, the chain cap), or the project's
    /// start authority refused the coach root run.
    pub coach_skipped: bool,
    /// The named reason `coach_skipped` is true: a project-start authority refusal code
    /// (`project_not_active`, `blocked_by`, `inception_missing`, `tranche_not_authorised`) or the
    /// recursion guard's own name for the skip. `None` when a coach was started or the start was
    /// not refused by name (for example a repeat signature escalated to a human).
    pub coach_skip_reason: Option<&'static str>,
}

/// The project-start authority refusals `err.card` accepts as a skipped coach.
///
/// These are the `409` codes `assert_project_can_start` (and the root `process_runs.start` gate
/// that calls it) returns: the project is paused/not active, its tranche is unauthorised, a
/// typed `blocks` dependency is open, or its inception outputs are not published. They are a
/// real answer about starting work, not a transport failure: the failure card still blocks and
/// comments, and only the coach root run is skipped. Every other error — including a 5xx, a
/// transport failure and a different 4xx — is returned so the job retries or fails as before.
fn project_start_refusal_code(error: &ActionError) -> Option<&'static str> {
    (error.status == 409
        && matches!(
            error.code,
            "project_not_active" | "tranche_not_authorised" | "blocked_by" | "inception_missing"
        ))
    .then_some(error.code)
}

/// Run the `err.card` computed handler for one failed run.
///
/// In order, and each through the real action layer:
///
/// 1. `cards.move` the card to the board's **waiting** lane (the old BLOCKED);
/// 2. `cards.comment` with one sentence naming the failed run;
/// 3. `process_runs.start` the coach ([`COACH_ERROR_PROCESS`]) as a **root** run.
///
/// **At-least-once safe.** Each invoke carries its own per-run `Idempotency-Key`
/// (`err.card:<step>:<run_id>`), so a redelivery replays the recorded outcome instead of
/// writing a second comment or starting a second coach. The move also skips when the card is
/// already in waiting, and the coach skips when the card already holds a live root run — the
/// two effects a replay would otherwise duplicate — or when the recursion guard refuses
/// (a coach-about-a-coach, a closed project).
///
/// A matrix refusal of the move is a real answer (not every card type may enter waiting); it is
/// logged and the comment/coach still run. A transport failure is returned so the job retries.
pub async fn err_card(
    pool: &PgPool,
    app_key: &str,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<ErrCardOutcome, ActionError> {
    let action = "err.card";
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(|error| {
        tracing::error!(%error, "err.card: open the scoped transaction");
        ActionError::internal()
    })?;
    let run = store::run::get_run_tx(&mut tx, tenant, run_id)
        .await
        .map_err(|error| match error {
            store::run::RunStoreError::Database(error) => store_error(error, action),
            other => {
                tracing::error!(error = %other, "err.card: read the run");
                ActionError::internal()
            }
        })?;
    let Some(run) = run else {
        tx.commit().await.map_err(|error| {
            tracing::error!(%error, "err.card: close the read transaction");
            ActionError::internal()
        })?;
        tracing::warn!(%run_id, "err.card: the run no longer exists; nothing to do");
        return Ok(ErrCardOutcome::default());
    };
    // Only a failed run has an err.card. A stale payload that names a live or succeeded run
    // must not move a card out from under it.
    if run.status != RunStatus::Failed {
        tx.commit().await.map_err(|error| {
            tracing::error!(%error, "err.card: close the read transaction");
            ActionError::internal()
        })?;
        tracing::info!(
            %run_id,
            status = run.status.as_str(),
            "err.card: the run is not failed; nothing to do"
        );
        return Ok(ErrCardOutcome::default());
    }
    let Some(card_id) = run.card_id else {
        tx.commit().await.map_err(|error| {
            tracing::error!(%error, "err.card: close the read transaction");
            ActionError::internal()
        })?;
        tracing::info!(%run_id, "err.card: the run is project-scoped; no card to block");
        return Ok(ErrCardOutcome::default());
    };
    let Some(card) = store::card::get_card_tx(&mut tx, tenant, card_id)
        .await
        .map_err(|error| store_error(error, action))?
    else {
        tx.commit().await.map_err(|error| {
            tracing::error!(%error, "err.card: close the read transaction");
            ActionError::internal()
        })?;
        // `run_card_fk` makes this unreachable; a run whose card vanished is a data-integrity
        // fault, not a reason to quietly do nothing.
        tracing::error!(%run_id, %card_id, "err.card: the run's card does not exist");
        return Err(ActionError::internal());
    };
    let waiting = store::list::list_of_kind_tx(&mut tx, tenant, card.board_id, ListKind::Waiting)
        .await
        .map_err(|error| list_error(error, action))?
        .ok_or_else(|| {
            ActionError::new(
                409,
                "no_waiting_lane",
                "the card's board has no waiting lane to block it in",
            )
        })?;
    // The root slot. In the ordinary case the failed run is terminal, so this is `None`; a
    // redelivery after this handler started the coach sees the coach and skips it.
    let live = store::run::live_run_for_card_tx(&mut tx, tenant, card_id)
        .await
        .map_err(|error| match error {
            store::run::RunStoreError::Database(error) => store_error(error, action),
            other => {
                tracing::error!(error = %other, "err.card: read the card's live run");
                ActionError::internal()
            }
        })?;

    // The recursion guard (SPEC_V2 §1.4 · §12 T4). Two independent refusals, both read inside
    // this transaction so a redelivery reaches the same answer:
    //   * no coach about a coach — the failed run IS the coach process;
    //   * a closed or archived project produces no work to protect.
    // There is deliberately no per-card breadth cap and no live-run skip: §6.2 makes every
    // interruption exactly one coach card, and `coach.interrupt` — not this producer — decides
    // by the (card_id, signature) window whether a repeat escalates (v1-p6-4).
    //
    // Identity is the process KEY family, never a process-row id: a v2 draft forked from a
    // published coach is a new row, so an id comparison would stop recognising the v1 coach and
    // an id-keyed count would read zero (PR #188 audit finding F1).
    let failed_process_key = store::run::process_key_of_run_tx(&mut tx, tenant, run_id)
        .await
        .map_err(|error| match error {
            store::run::RunStoreError::Database(error) => store_error(error, action),
            other => {
                tracing::error!(error = %other, "err.card: read the failed run's process key");
                ActionError::internal()
            }
        })?;
    let board = store::board::get_board_tx(&mut tx, tenant, card.board_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| {
            tracing::error!(%card_id, "err.card: the card's board does not exist");
            ActionError::internal()
        })?;
    let project_status = store::project::get_project_tx(&mut tx, tenant, board.project_id)
        .await
        .map_err(|error| store_error(error, action))?
        .map(|project| project.status);
    // T4 P3: a coach card is terminal for the interruption path. The failed run's process key
    // still carries the same answer for a coach run started before T4 (the #188 guard); the
    // card type covers the coach card itself.
    let is_coach_card = store::coach::is_coach_card_tx(&mut tx, tenant, card_id)
        .await
        .map_err(|error| {
            tracing::error!(error = %error, "err.card: read the card type");
            ActionError::internal()
        })?;
    let mut coach_refusal: Option<&'static str> = None;
    let mut coach_skip_reason: Option<&'static str> = None;
    if is_coach_card {
        coach_refusal = Some("the card is a coach card");
        coach_skip_reason = Some("coach_card");
    } else if failed_process_key
        .as_deref()
        .is_some_and(|key| key.starts_with(store::run::COACH_PROCESS_FAMILY))
    {
        coach_refusal = Some("no coach about a coach");
        coach_skip_reason = Some("about_a_coach");
    } else if project_status
        .as_deref()
        .is_some_and(|status| matches!(status, "closed" | "archived"))
    {
        coach_refusal = Some("the card's project is closed");
        coach_skip_reason = Some("project_closed");
    } else {
        // #2654 P7: the coach is a root `process_runs.start`, gated by the project-start
        // authority. A paused, dependency-blocked, tranche-unauthorised or inception-gated
        // project is a named answer, not an `err.card` job failure: record the skip and still
        // move and comment on the card. Any other error from the authority is a real failure
        // and propagates.
        match crate::programme::assert_project_can_start(&mut tx, tenant, board.project_id).await {
            Ok(()) => {}
            Err(error) => match project_start_refusal_code(&error) {
                Some(code) => {
                    coach_refusal = Some("the card's project may not start");
                    coach_skip_reason = Some(code);
                }
                None => return Err(error),
            },
        }
    }
    tx.commit().await.map_err(|error| {
        tracing::error!(%error, "err.card: close the read transaction");
        ActionError::internal()
    })?;

    if let Some(reason) = coach_refusal {
        tracing::info!(
            %run_id,
            %card_id,
            reason,
            skip = coach_skip_reason,
            "err.card: the coach is refused"
        );
    }

    let mut outcome = ErrCardOutcome {
        card_id: Some(card_id),
        coach_run_id: live.as_ref().map(|run| run.id),
        coach_skipped: coach_refusal.is_some(),
        coach_skip_reason,
        ..ErrCardOutcome::default()
    };

    // (a) The card enters the waiting lane. A card already there is the replay case: moving it
    // again would be a no-op at best and a matrix refusal at worst.
    if card.list_id != waiting.list.id {
        let mut version = card.version.get();
        for attempt in 0..2 {
            let request = service_request(
                app_key,
                "cards.move",
                json!({
                    "id": card_id,
                    "list_id": waiting.list.id,
                    "_version": version,
                    // The failure is already being coached; blocking the card must not open a
                    // second interruption as a "board event" (v1-p6-5).
                    "internal_coach": true,
                }),
                format!("err.card:move:{run_id}"),
            );
            match invoke(pool, registry(), tenant, request).await {
                Ok(_) => {
                    outcome.moved = true;
                    break;
                }
                // A stale card is a race with a concurrent edit (the message may have changed
                // the version without moving the lane), not a refusal: re-read the version once
                // and try again. Every later step replays on its own key, so this cannot
                // duplicate anything.
                Err(error) if error.status == 412 && attempt == 0 => {
                    tracing::warn!(%run_id, %card_id, "err.card: the card changed; re-reading");
                    match lane_and_version(pool, tenant, card_id).await? {
                        // Someone else already blocked it: the move is done, not ours.
                        Some((list_id, _)) if list_id == waiting.list.id => break,
                        Some((_, fresh)) => version = fresh,
                        None => break,
                    }
                }
                // The matrix is the guard: a card type that may not enter waiting stays where
                // it is. The comment and the coach still record and route the failure.
                Err(error) if error.status < 500 => {
                    tracing::warn!(%error, %run_id, %card_id, "err.card: the move was refused");
                    break;
                }
                Err(error) => return Err(error),
            }
        }
    }

    // (b) One sentence naming the failed run.
    let body = format!("[{ERR_CARD_COMMENT_MARKER}] run {run_id} failed");
    let request = service_request(
        app_key,
        "cards.comment",
        json!({ "id": card_id, "body": body }),
        format!("err.card:comment:{run_id}"),
    );
    invoke(pool, registry(), tenant, request).await?;
    outcome.commented = true;

    // (c) The coach, through the one admission path (T4). `coach.interrupt` creates the coach
    // card, records the interruption (or escalates a repeat instead) and starts the coach run on
    // the coach card. The failed run is terminal, so the coach card's root slot is free.
    if !outcome.coach_skipped {
        let request = service_request(
            app_key,
            "coach.interrupt",
            json!({ "run_id": run_id }),
            format!("err.card:coach:{run_id}"),
        );
        let started = match invoke(pool, registry(), tenant, request).await {
            Ok(started) => started,
            // The project-start authority can refuse between the read above and the coach root
            // start inside `coach.interrupt` (a project paused or blocked concurrently). That
            // refusal is the same clean skip as the read-side check, not a permanent job error;
            // `coach.interrupt`'s transaction rolled back, so no coach card or interruption
            // remains. A real transport/5xx failure still propagates.
            Err(error) => match project_start_refusal_code(&error) {
                Some(code) => {
                    outcome.coach_skipped = true;
                    outcome.coach_skip_reason = Some(code);
                    tracing::info!(
                        %run_id,
                        %card_id,
                        reason = code,
                        detail = %error.detail,
                        "err.card: the coach start is refused by the project-start authority"
                    );
                    return Ok(outcome);
                }
                None => return Err(error),
            },
        };
        let output = started.body.get("output").cloned().unwrap_or(Value::Null);
        // A repeat signature is a legitimate answer with NO run: the interruption escalated to a
        // human instead of starting a second coach. T4 P2.
        let escalated = output
            .get("escalated")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        match output
            .get("coach_run_id")
            .and_then(Value::as_str)
            .and_then(|id| Uuid::parse_str(id).ok())
        {
            Some(coach) => outcome.coach_run_id = Some(coach),
            None if escalated => {
                outcome.coach_skipped = true;
                tracing::info!(%run_id, "err.card: the signature repeated; escalated to a human");
            }
            None => {
                tracing::error!(%run_id, "err.card: coach.interrupt returned no coach run id");
                return Err(ActionError::internal());
            }
        }
    }

    Ok(outcome)
}

/// The card's lane and version, read in its own scoped transaction.
///
/// Only the `err.card` retry uses it: after a `412` the handler owes the move a fresh
/// precondition, and these are the two facts that precondition needs (the lane decides whether
/// a retry is still meaningful).
async fn lane_and_version(
    pool: &PgPool,
    tenant: TenantId,
    card_id: Uuid,
) -> Result<Option<(Uuid, u64)>, ActionError> {
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(|error| {
        tracing::error!(%error, "err.card: open the retry read");
        ActionError::internal()
    })?;
    let card = store::card::get_card_tx(&mut tx, tenant, card_id)
        .await
        .map_err(|error| store_error(error, "err.card"))?;
    tx.commit().await.map_err(|error| {
        tracing::error!(%error, "err.card: close the retry read");
        ActionError::internal()
    })?;
    Ok(card.map(|card| (card.list_id, card.version.get())))
}

/// The executor's invocation for one computed step (the same principal a process step uses).
pub(crate) fn service_request(
    app_key: &str,
    action: &str,
    input: Value,
    idempotency_key: String,
) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: Some(idempotency_key),
        approval_id: None,
        actor_id: Uuid::nil(),
        actor_kind: "service".to_owned(),
        role: Role::KataExecutor,
        policy: Default::default(),
        authority: Authority::Internal,
        request_id: None,
        trace_id: None,
        depth: 0,
        app_key: app_key.to_owned(),
        usage: None,
    }
}
