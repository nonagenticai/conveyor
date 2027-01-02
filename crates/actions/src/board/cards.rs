#![forbid(unsafe_code)]
//! `cards.create` · `.get` · `.update` · `.move` · `.archive` · `.unarchive` · `.duplicate`
//! · `.comment` · `.add_label` · `.remove_label`.
//!
//! The lane is the state (CONTRACT §4): `cards.archive` resolves the board's archive lane by
//! KIND, and `cards.move` asks the project-type matrix (`domain::board::may_move`) before it
//! writes. A move inside one lane — or between two lanes of the same kind — is a reorder, not
//! a transition, so it is not a matrix question; a move between kinds is.
//!
//! `cards.duplicate` copies the card, its labels, its checklists and its field values, and
//! **never its comments** (S05 §8 trap 8: a copied thread is false history).
//!
//! Every mutation writes exactly one `event` row in the same transaction (CONTRACT §7).

use chrono::Utc;
use conveyor_domain::work_package_spec::{Scenario, WorkPackageSpecIn, validate};
use conveyor_domain::{
    ArchiveError, AssetKind, AssetStatus, Card, CardType, ListKind, TenantId, Version,
};
use conveyor_store as store;
use conveyor_store::card::{CardRecord, CardUpdate, NewCard};
use conveyor_store::trace_link::{END_TYPES, LINK_KINDS, NewTraceLink};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::board::events::{
    self, BoardEvent, CARD_ARCHIVED, CARD_CREATED, CARD_MOVED, CARD_UNARCHIVED, CARD_UPDATED,
    COMMENT_CREATED,
};
use crate::board::matrix;
use crate::board::read::card_view_tx;
use crate::board::views::{
    CardCreateIn, CardCreateTraceIn, CardDuplicateIn, CardFeatureIn, CardLabelIn, CardOut,
    CardUpdateIn, CardView, CardsCommentIn, CardsListIn, CardsMoveIn, CommentOut, IdIn, card_out,
    comment_out,
};
use crate::board::{etag_of, invalid, require_precondition_with, row_version, store_error};
use crate::governance::trace::trace_error;
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;
use crate::views::Page;

use super::CARD_DONE_GATE;
use super::work_package_specs::verified_dod_tx;

/// The card type code that marks a handoff card: a `delivery` card enters a work lane only
/// with a job binding (v1-p66-1). The marker is the card type's code, never the project type —
/// a process's computed move runs on a delivery project's board and must not be caught here.
const DELIVERY_CARD_TYPE: &str = "delivery";

/// A card may enter a `done` lane only through an approved `card_done` gate.
///
/// The card type's `definition.acceptance` is the Definition of Done; a type that declares no
/// acceptance has none to enforce. An approved gate satisfies it with typed evidence
/// (`meta.evidence`), or with the explicit waiver reason the approval stored
/// (`meta.evidence_waiver`); a gate carrying neither is refused. The gate is card-scoped, so it
/// cannot be borrowed from another card.
///
/// A work package (SPEC_V2 §5.8, D69) owes more: its spec must exist, its stored `feature` must
/// parse into acceptance scenarios, and — unless the approval recorded a non-empty
/// `evidence_waiver` — every scenario needs an evidence object that names its key and carries a
/// `run_id` or `step_id` of *this* card. The spec is read first: a missing spec is the first
/// §5.8 refusal, and a waiver excuses evidence, never the spec. The type-level acceptance
/// remains the floor; the scenario rule is additional, and applies even when the type declares
/// no acceptance.
async fn assert_card_done_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card: &Card,
    card_type: &CardType,
) -> Result<(), ActionError> {
    let acceptance = card_type
        .definition
        .get("acceptance")
        .and_then(serde_json::Value::as_array)
        .map_or(0, Vec::len);
    let work_package =
        store::work_package_spec::is_work_package_card_tx(&mut *conn, tenant, card.id)
            .await
            .map_err(|error| store_error(error, "cards.move"))?;
    if acceptance == 0 && !work_package {
        return Ok(());
    }
    let scenarios = if work_package {
        Some(work_package_scenarios_tx(&mut *conn, tenant, card.id).await?)
    } else {
        None
    };
    let gate = store::approval::approved_card_gate_tx(&mut *conn, tenant, card.id, CARD_DONE_GATE)
        .await
        .map_err(|error| store_error(error, "cards.move"))?;
    let Some(gate) = gate else {
        let detail = if work_package {
            "a work package enters done only with an approved card_done gate carrying \
             per-scenario evidence"
        } else {
            "the card type declares a Definition of Done; entering done needs an approved \
             card_done gate"
        };
        return Err(ActionError::new(409, "card_done_criteria_unmet", detail));
    };
    let store::approval::ApprovedCardGate {
        id: gate_id,
        required_decisions: gate_required,
        meta,
    } = gate;
    let evidence = meta
        .get("evidence")
        .and_then(serde_json::Value::as_array)
        .cloned()
        .unwrap_or_default();
    let waiver = meta
        .get("evidence_waiver")
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .unwrap_or("");
    match scenarios {
        None => {
            if evidence.is_empty() && waiver.is_empty() {
                return Err(ActionError::new(
                    409,
                    "card_done_evidence_missing",
                    "the Definition-of-Done gate carries no evidence and no waiver reason",
                ));
            }
            Ok(())
        }
        Some(scenarios) => {
            assert_work_package_done_tx(conn, tenant, card, &scenarios, &evidence, waiver).await?;
            // The owner-mandated work-package chain: laya accepted, an independent reviewer
            // agent approved, and a human approved with quorum. Checked on the move as well as
            // on the decision path, so a stored approved row cannot outrun a laya refusal.
            assert_card_done_chain_tx(conn, tenant, card.id, gate_id, gate_required).await
        }
    }
}

/// The work-package close chain read from the existing `decision` and `approval_decision`
/// tables: laya accepted -> an independent reviewer agent approved -> a human approved with
/// quorum. A human approval can never override a laya refusal.
async fn assert_card_done_chain_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    approval_id: Uuid,
    required_decisions: u16,
) -> Result<(), ActionError> {
    let chain = store::approval::card_done_chain_tx(
        &mut *conn,
        tenant,
        Some(card_id),
        approval_id,
        required_decisions,
    )
    .await
    .map_err(|error| store_error(error, "cards.move"))?;
    match &chain.laya {
        store::approval::LayaGate::Accepted => {}
        store::approval::LayaGate::Refused => {
            return Err(ActionError::new(
                422,
                "card_done_laya_refused",
                "the work package's laya gate refused this close; a human approval cannot \
                 override a laya refusal",
            ));
        }
        store::approval::LayaGate::Missing => {
            return Err(ActionError::new(
                422,
                "card_done_laya_not_accepted",
                "the work package's laya gate has not accepted this close; no accepted laya \
                 decision exists for the card",
            ));
        }
        store::approval::LayaGate::NotAccepted(outcome) => {
            return Err(ActionError::new(
                422,
                "card_done_laya_not_accepted",
                format!(
                    "the work package's laya gate has not accepted this close (outcome \
                     {outcome}); only an accepted laya decision closes the card"
                ),
            ));
        }
    }
    if !chain.reviewer_approved {
        return Err(ActionError::new(
            422,
            "card_done_reviewer_missing",
            "the work package's card_done gate carries no independent reviewer agent's approve \
             decision",
        ));
    }
    if chain.human_approvals == 0 || chain.human_approvals < chain.required_human {
        return Err(ActionError::new(
            422,
            "card_done_human_missing",
            format!(
                "the work package's card_done gate needs {} independent human approve \
                 decision(s) to close; it has {}",
                chain.required_human, chain.human_approvals
            ),
        ));
    }
    Ok(())
}

/// A work package's acceptance scenarios, re-parsed from its stored spec.
///
/// The spec is required before the gate is judged: a work package with no spec has nothing its
/// `card_done` evidence could name, so the missing spec is the first §5.8 refusal. The stored
/// `feature` was validated on write, but a document that no longer yields an acceptance
/// scenario is a typed refusal too, because the gate would have nothing to judge.
async fn work_package_scenarios_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
) -> Result<Vec<Scenario>, ActionError> {
    let spec = store::work_package_spec::get_tx(&mut *conn, tenant, card_id)
        .await
        .map_err(|error| spec_store_error(error, "cards.move"))?
        .ok_or_else(|| {
            ActionError::new(
                409,
                "work_package_evidence_unmet",
                "the work package has no spec",
            )
        })?;
    validate(&WorkPackageSpecIn {
        story_persona: spec.story_persona,
        story_action: spec.story_action,
        story_benefit: spec.story_benefit,
        feature: spec.feature,
        dor: spec.dor,
    })
    .map_err(|error| {
        crate::board::work_package_specs::unsupported_stored_spec(spec.card_id, &error)
    })
}

/// The work-package half of the `done` gate (SPEC_V2 §5.8, D69).
///
/// A non-empty waiver satisfies the per-scenario requirement (the governance audit reads the
/// same `meta.evidence_waiver`); the spec is still required, and the caller has already refused
/// a missing one. Otherwise every DoD row must be verified: the rows come from
/// [`verified_dod_tx`], the same projection `cards.spec_get` returns, so a scenario is done only
/// where the read model says it is, and evidence of another card's run or step never counts.
async fn assert_work_package_done_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card: &Card,
    scenarios: &[Scenario],
    evidence: &[serde_json::Value],
    waiver: &str,
) -> Result<(), ActionError> {
    if !waiver.is_empty() {
        return Ok(());
    }
    let rows = verified_dod_tx(conn, tenant, card.id, scenarios, evidence).await?;
    if let Some(row) = rows.iter().find(|row| !row.verified) {
        return Err(ActionError::new(
            409,
            "work_package_evidence_unmet",
            format!(
                "the work package's scenario '{}' has no evidence naming it with a run or step \
                 of this card",
                row.scenario
            ),
        ));
    }
    Ok(())
}

/// A work-package-spec store failure as an action refusal: the card was resolved in-tenant
/// before this read, so a parent or id failure is a stored-row defect, not a caller error.
fn spec_store_error(
    error: store::work_package_spec::WorkPackageSpecStoreError,
    action: &str,
) -> ActionError {
    match error {
        store::work_package_spec::WorkPackageSpecStoreError::Database(error) => {
            store_error(error, action)
        }
        other => {
            tracing::error!(error = %other, action, "read the work-package spec");
            ActionError::internal()
        }
    }
}

use super::events::card_event;

/// The project type whose cards are architecture-governed (TOGAF §8.5, v1-w2c-6).
const ARCHITECTURE_PROJECT_TYPE: &str = "architecture";

/// A validated birth edge: the card is always the `from` end, so only the other end survives
/// validation. The id of the `from` end does not exist until the card is inserted, which is
/// why the edge is described here and written immediately after the insert.
struct CardTrace {
    to_type: String,
    to_id: Uuid,
    kind: String,
}

/// Whether a WBS node is an ADM-phase node or sits under one: the phase nodes the ADM
/// materialises carry `kind = 'phase'` and `meta.phase_code`, and a deliverable/work package
/// node below a phase is ADM-phase work too (SPEC_V2 §8.1, §8.5).
async fn wbs_node_under_adm_phase_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    wbs_node_id: Option<Uuid>,
) -> Result<bool, ActionError> {
    let Some(node_id) = wbs_node_id else {
        return Ok(false);
    };
    let under: bool = sqlx::query_scalar(
        "WITH RECURSIVE ancestors AS (
             SELECT id, parent_id, kind, COALESCE(meta, '{}'::jsonb) AS meta
               FROM wbs_node
              WHERE tenant_id = $1 AND id = $2
             UNION ALL
             SELECT w.id, w.parent_id, w.kind, COALESCE(w.meta, '{}'::jsonb)
               FROM wbs_node w
               JOIN ancestors a ON a.parent_id = w.id AND w.tenant_id = $1
         )
         SELECT EXISTS (
             SELECT 1 FROM ancestors
              WHERE kind = 'phase'
                AND btrim(COALESCE(meta->>'phase_code', '')) <> ''
         )",
    )
    .bind(tenant.as_uuid())
    .bind(node_id)
    .fetch_one(&mut *conn)
    .await
    .map_err(|error| {
        tracing::error!(%error, %node_id, "read the card's WBS phase ancestry");
        ActionError::internal()
    })?;
    Ok(under)
}

/// Validate the trace edge an architecture-governed card must be born with (v1-w2c-6).
///
/// The board's project type is the switch. A board whose project type is `architecture`
/// refuses a card with no `trace_link` (`409 card_trace_link_required`) and one whose target
/// is not an APPROVED requirement or ADR (`409 card_trace_link_unapproved`); the edge is
/// written in the same transaction as the card, so a card with no valid edge never commits.
/// Every other project type keeps creating cards with no link; a link the caller does supply
/// there is still validated and written, never silently ignored.
///
/// `internal` covers the actions that open a system record — `coach.interrupt`'s coach card
/// and the ops/reconciliation incident cards — which are records of what happened, not
/// governed work, so the required-edge rule does not apply to them. The flags are
/// `serde(skip)`/`schemars(skip)` on the input, so no caller of the public action can reach
/// them.
async fn card_trace_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    board_id: Uuid,
    wbs_node_id: Option<Uuid>,
    trace: Option<CardCreateTraceIn>,
    internal: bool,
) -> Result<Option<CardTrace>, ActionError> {
    let project_type = store::board::project_type_code_for_board_tx(&mut *conn, tenant, board_id)
        .await
        .map_err(|error| store_error(error, "cards.create"))?;
    let governed = project_type.as_deref() == Some(ARCHITECTURE_PROJECT_TYPE)
        || wbs_node_under_adm_phase_tx(&mut *conn, tenant, wbs_node_id).await?;
    let Some(trace) = trace else {
        if governed && !internal {
            return Err(ActionError::new(
                409,
                "card_trace_link_required",
                "an architecture-governed board accepts no card without a trace link to an \
                 APPROVED requirement or architecture asset (TOGAF §8.5)",
            ));
        }
        return Ok(None);
    };
    if !END_TYPES.contains(&trace.to_type.as_str()) {
        return Err(invalid(
            "trace_link.to_type",
            "invalid_value",
            format!(
                "{:?} is not a trace end type; expected one of {}",
                trace.to_type,
                END_TYPES.join(", ")
            ),
        ));
    }
    let kind = trace.kind.as_deref().unwrap_or("traces");
    if !LINK_KINDS.contains(&kind) {
        return Err(invalid(
            "trace_link.kind",
            "invalid_value",
            format!(
                "{kind:?} is not a trace kind; expected one of {}",
                LINK_KINDS.join(", ")
            ),
        ));
    }
    if governed {
        match trace.to_type.as_str() {
            "governed_asset" => {
                let asset = store::governance::get_asset_tx(&mut *conn, tenant, trace.to_id)
                    .await
                    .map_err(|error| {
                        tracing::error!(%error, "read the card's trace target");
                        ActionError::internal()
                    })?
                    .ok_or_else(|| {
                        ActionError::new(
                            409,
                            "card_trace_link_unapproved",
                            format!(
                                "no governed asset {} in this tenant; a governed card traces \
                                 to an APPROVED requirement or architecture asset",
                                trace.to_id
                            ),
                        )
                    })?;
                if asset.status != AssetStatus::Approved
                    || !matches!(asset.kind, AssetKind::Requirement | AssetKind::Adr)
                {
                    return Err(ActionError::new(
                        409,
                        "card_trace_link_unapproved",
                        format!(
                            "governed asset {} is {} {}; a governed card traces to an \
                             APPROVED requirement or architecture asset",
                            asset.id,
                            asset.status.as_str(),
                            asset.kind.as_str()
                        ),
                    ));
                }
            }
            "architecture_artifact" => {
                let status: Option<String> = sqlx::query_scalar(
                    "SELECT status FROM architecture_artifact
                      WHERE tenant_id = $1 AND id = $2",
                )
                .bind(tenant.as_uuid())
                .bind(trace.to_id)
                .fetch_optional(&mut *conn)
                .await
                .map_err(|error| {
                    tracing::error!(%error, "read the card's architecture artefact target");
                    ActionError::internal()
                })?;
                if status.as_deref() != Some("approved") {
                    return Err(ActionError::new(
                        409,
                        "card_trace_link_unapproved",
                        format!(
                            "architecture artefact {} is {}; a governed card traces to an \
                             APPROVED requirement or architecture asset",
                            trace.to_id,
                            status.as_deref().unwrap_or("absent")
                        ),
                    ));
                }
            }
            "architecture_contract" => {
                let status: Option<String> = sqlx::query_scalar(
                    "SELECT status FROM architecture_contract
                      WHERE tenant_id = $1 AND id = $2",
                )
                .bind(tenant.as_uuid())
                .bind(trace.to_id)
                .fetch_optional(&mut *conn)
                .await
                .map_err(|error| {
                    tracing::error!(%error, "read the card's architecture contract target");
                    ActionError::internal()
                })?;
                if status.as_deref() != Some("live") {
                    return Err(ActionError::new(
                        409,
                        "card_trace_link_unapproved",
                        format!(
                            "architecture contract {} is {}; a governed card traces to an \
                             APPROVED requirement or architecture asset",
                            trace.to_id,
                            status.as_deref().unwrap_or("absent")
                        ),
                    ));
                }
            }
            _ => {
                return Err(ActionError::new(
                    409,
                    "card_trace_link_unapproved",
                    "architecture-governed work traces to an approved governed asset (a \
                     requirement or an architecture decision), an approved architecture \
                     artefact or a live architecture contract, not to another end type",
                ));
            }
        }
    }
    Ok(Some(CardTrace {
        to_type: trace.to_type,
        to_id: trace.to_id,
        kind: kind.to_owned(),
    }))
}

/// A card-store failure as the status the caller can act on.
///
/// The feature-link refusals are `422`s naming `feature_id`: the card names a row the caller can
/// fix, and the invariant (`project.tranche_id = feature.tranche_id`) is a request problem, not a
/// server one. A stale version stays `412`/stale handling at the call site.
pub(crate) fn card_store_error(error: store::card::CardStoreError, action: &str) -> ActionError {
    use store::card::CardStoreError;
    use store::safe_work_items::FeatureLinkError;
    match error {
        CardStoreError::Parent(parent) => crate::board::parent_error(parent, action),
        CardStoreError::ListNotFound => ActionError::resource_not_found("lane"),
        CardStoreError::ParentCardOnAnotherBoard => invalid(
            "parent_card_id",
            "invalid_value",
            "the parent card is on another board",
        ),
        CardStoreError::Feature(FeatureLinkError::FeatureNotFound) => invalid(
            "feature_id",
            "invalid_value",
            "no feature with this id exists in this tenant",
        ),
        CardStoreError::Feature(FeatureLinkError::CardNotFound) => {
            ActionError::resource_not_found("card")
        }
        CardStoreError::Feature(FeatureLinkError::ProjectWithoutTranche) => invalid(
            "feature_id",
            "invalid_value",
            "the card's project is not in a tranche, so it cannot deliver a feature",
        ),
        CardStoreError::Feature(FeatureLinkError::OutsideTranche) => invalid(
            "feature_id",
            "invalid_value",
            "the feature is not in the card's project tranche",
        ),
        CardStoreError::Feature(FeatureLinkError::Database(error)) => store_error(error, action),
        CardStoreError::Database(error) => store_error(error, action),
    }
}

/// Create a card in a live lane.
///
/// Birth is not a transition (S5-D6): the matrix has no from-state, so any lane except the
/// archive kind is accepted. The position is appended under the board's advisory lock.
///
/// On an architecture-governed board (`project.project_type_code = "architecture"`) the card
/// is born with a trace edge to an APPROVED requirement or architecture asset, written in the
/// same transaction (TOGAF §8.5, v1-w2c-6); see [`card_trace_tx`]. Every other board is
/// unchanged.
#[crate::action(
    name = "cards.create",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
pub(crate) async fn cards_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CardCreateIn,
) -> Result<HandlerOutput<CardOut>, ActionError> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err(invalid("name", "required", "must not be empty"));
    }
    // A coach card is the coach's own record of an interruption (SPEC_V2 §6.2): only
    // `coach.interrupt` creates one, atomically with the interruption row that references it.
    // Every other path — a person, an agent, the API — is refused, so an orphan coach card
    // that no interruption can ever triage is impossible (T4, v1-p6-6).
    if input.card_type_code.trim() == store::coach::COACH_CARD_TYPE && !input.internal_coach_card {
        return Err(ActionError::new(
            422,
            "coach_card_internal",
            "a coach card is created by coach.interrupt with its interruption, never by cards.create",
        ));
    }

    let meta = match input.meta {
        None => serde_json::Value::Object(serde_json::Map::new()),
        Some(value) if !value.is_object() => {
            return Err(invalid("meta", "invalid_value", "must be a JSON object"));
        }
        Some(value) => {
            let size = serde_json::to_vec(&value)
                .map(|bytes| bytes.len())
                .unwrap_or(usize::MAX);
            if size > 16 * 1024 {
                return Err(invalid(
                    "meta",
                    "too_large",
                    "meta must be at most 16 KiB when serialized",
                ));
            }
            value
        }
    };

    let lane = store::list::get_list_record_tx(&mut *tx, ctx.tenant, input.list_id)
        .await
        .map_err(|error| crate::board::list_error(error, "cards.create"))?
        .ok_or_else(|| ActionError::resource_not_found("lane"))?;
    if lane.list.board_id != input.board_id {
        return Err(invalid(
            "list_id",
            "invalid_value",
            "the lane is not on the given board",
        ));
    }
    if lane.list.kind == ListKind::Archive {
        return Err(ActionError::new(
            409,
            "card-create-not-allowed",
            "a card is not born in the archive lane; create it in a live lane",
        ));
    }

    let card_type =
        store::board::get_card_type_by_code_tx(&mut *tx, ctx.tenant, &input.card_type_code)
            .await
            .map_err(|error| {
                tracing::error!(%error, "read card type");
                ActionError::internal()
            })?
            .ok_or_else(|| {
                invalid(
                    "card_type_code",
                    "invalid_value",
                    "no card type with this code exists in this tenant",
                )
            })?;

    // A work package is not born in `done` (SPEC_V2 §5.8): its Definition of Done is judged only
    // by the approved `card_done` gate at the `done` move, so a create already in that lane would
    // enter finished work without ever passing it. Non-delivery cards keep their behaviour.
    if card_type.code.as_str() == DELIVERY_CARD_TYPE && lane.list.kind == ListKind::Done {
        return Err(ActionError::new(
            409,
            "card-create-not-allowed",
            "a work package is not born in done; it moves through the card_done gate",
        ));
    }

    let job_binding_id = match input.job_binding_id {
        None => None,
        Some(id) => {
            ensure_card_binding(&mut *tx, ctx.tenant, id).await?;
            Some(id)
        }
    };

    // The governance refusal happens BEFORE the card is written, so a refused create adds no
    // row and no event; the edge itself is written after the insert, in this transaction.
    let wbs_node_id = meta
        .get("wbs_node_id")
        .and_then(serde_json::Value::as_str)
        .and_then(|raw| Uuid::parse_str(raw).ok());
    let trace = card_trace_tx(
        &mut *tx,
        ctx.tenant,
        input.board_id,
        wbs_node_id,
        input.trace_link,
        input.internal_coach_card || input.internal_system_card,
    )
    .await?;

    store::position::lock_board_tx(&mut *tx, ctx.tenant, input.board_id)
        .await
        .map_err(|error| store_error(error, "cards.create"))?;
    let position =
        store::position::next_card_position_tx(&mut *tx, ctx.tenant, input.board_id, input.list_id)
            .await
            .map_err(|error| store_error(error, "cards.create"))?;

    let created = store::card::insert_card_tx(
        &mut *tx,
        ctx.tenant,
        &NewCard {
            list_id: input.list_id,
            card_type_id: card_type.id,
            name: name.to_owned(),
            description: input.description.unwrap_or_default(),
            position,
            parent_card_id: input.parent_card_id,
            due_at: input.due_at,
            start_at: input.start_at,
            assignee_id: None,
            created_by: if ctx.actor_kind == "service" {
                None
            } else {
                Some(ctx.actor_id)
            },
            job_binding_id,
            feature_id: input.feature_id,
            meta,
        },
    )
    .await
    .map_err(|error| card_store_error(error, "cards.create"))?;

    // The birth edge: same transaction as the card, so the two commit together or not at all.
    if let Some(trace) = trace {
        store::trace_link::insert_trace_link_tx(
            &mut *tx,
            ctx.tenant,
            &NewTraceLink {
                from_type: "card".to_owned(),
                from_id: created.id,
                to_type: trace.to_type,
                to_id: trace.to_id,
                kind: trace.kind,
                meta: serde_json::json!({}),
            },
        )
        .await
        .map_err(|error| trace_error(error, "cards.create"))?;
    }

    let record = read_card(tx, ctx.tenant, created.id).await?;
    card_event(
        &mut *tx,
        &ctx,
        &record,
        CARD_CREATED,
        serde_json::json!({
            "card_id": record.card.id,
            "list_id": record.card.list_id,
            "position": crate::board::views::position_f64(record.position),
        }),
        card_json(&record),
        serde_json::Value::Null,
    )
    .await?;

    Ok(HandlerOutput::created(card_out(&record)).with_etag(record.card.version.etag()))
}

/// One card, with its labels, comments, checklists and field values.
#[crate::action(
    name = "cards.get",
    version = 1,
    kind = "internal",
    scopes = ["cards:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant",
    agent_tier = "core"
)]
async fn cards_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IdIn,
) -> Result<HandlerOutput<CardView>, ActionError> {
    let view = card_view_tx(&mut *tx, ctx.tenant, input.id)
        .await?
        .ok_or_else(|| ActionError::resource_not_found("card"))?;
    // conveyor#1453 P2: the read carries the version an edit is preconditioned on, from the
    // same helper `programmes.get` uses. The representation is unchanged.
    let etag = etag_of(view.card.version);
    Ok(HandlerOutput::ok(view).with_etag(etag))
}

/// One page of a board's active cards, optionally restricted to one lane.
///
/// A workflow can only call actions; `wip.pull` therefore needs a page read, not the board
/// route. The cursor is the board route's own (`position, id`), so the two cannot disagree.
#[crate::action(
    name = "cards.list",
    version = 1,
    kind = "internal",
    scopes = ["cards:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn cards_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CardsListIn,
) -> Result<Page<CardOut>, ActionError> {
    store::board::get_board_tx(&mut *tx, ctx.tenant, input.board_id)
        .await
        .map_err(|error| store_error(error, "cards.list"))?
        .ok_or_else(|| ActionError::resource_not_found("board"))?;
    let cursor = match input.page.cursor.as_deref() {
        None => None,
        Some(raw) => Some(store::position::decode_cursor(raw).ok_or_else(|| {
            invalid(
                "cursor",
                "invalid_cursor",
                "not a cursor this endpoint issued",
            )
        })?),
    };
    let limit = store::actions::clamp_limit(input.page.limit);
    // One extra row decides whether a next page exists; it is never returned.
    let mut rows = store::card::card_page_in_list_tx(
        &mut *tx,
        ctx.tenant,
        input.board_id,
        input.list_id,
        cursor,
        limit + 1,
    )
    .await
    .map_err(|error| store_error(error, "cards.list"))?;
    let next_cursor = if rows.len() as i64 > limit {
        rows.pop();
        rows.last()
            .map(|record| store::position::encode_cursor(record.position, record.card.id))
    } else {
        None
    };
    Ok(Page {
        items: rows.iter().map(card_out).collect(),
        next_cursor,
    })
}

/// Change a card's name, description or due date.
#[crate::action(
    name = "cards.update",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant",
    precondition = "version"
)]
async fn cards_update(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CardUpdateIn,
) -> Result<HandlerOutput<CardOut>, ActionError> {
    let current = read_card(tx, ctx.tenant, input.id).await?;
    let expected = require_precondition_with(&ctx, "cards.update", card_json(&current))?;

    if let Some(name) = input.name.as_deref()
        && name.trim().is_empty()
    {
        return Err(invalid("name", "required", "must not be empty"));
    }
    let mut changed = Vec::new();
    if input.name.is_some() {
        changed.push("name");
    }
    if input.description.is_some() {
        changed.push("description");
    }
    if input.due_at.is_some() {
        changed.push("due_at");
    }
    if input.start_at.is_some() {
        changed.push("start_at");
    }
    if input.due_done.is_some() {
        changed.push("due_done");
    }
    if let Some(id) = input.job_binding_id {
        changed.push("job_binding_id");
        ensure_card_binding(&mut *tx, ctx.tenant, id).await?;
    }
    if input.feature_id.is_some() {
        changed.push("feature_id");
    }

    let patch = CardUpdate {
        name: input.name.map(|name| name.trim().to_owned()),
        description: input.description,
        due_at: input.due_at,
        start_at: input.start_at,
        due_done: input.due_done,
        job_binding_id: input.job_binding_id,
        feature_id: input.feature_id,
    };
    match store::card::update_card_tx(&mut *tx, ctx.tenant, current.card.id, &patch, expected)
        .await
        .map_err(|error| card_store_error(error, "cards.update"))?
    {
        Some(record) => {
            card_event(
                &mut *tx,
                &ctx,
                &record,
                CARD_UPDATED,
                serde_json::json!({ "card_id": record.card.id, "changed": changed }),
                card_json(&record),
                card_json(&current),
            )
            .await?;
            Ok(HandlerOutput::ok(card_out(&record)).with_etag(record.card.version.etag()))
        }
        None => Err(stale_card(tx, ctx.tenant, current.card.id, "cards.update").await?),
    }
}

/// Move a card to another lane (or another slot) on the same board.
///
/// The move is legal only when `domain::board::may_move` says so: the project declares a
/// `project_type`, that type's matrix has an entry for the card's type and the lane being
/// left, and the target kind is in it. A move that keeps the kind (a reorder inside a lane,
/// or between two lanes of one kind) is not a transition and is not a matrix question; a
/// stamped card is refused either way — it is restored, then moved.
#[crate::action(
    name = "cards.move",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant",
    precondition = "version",
    // S10 §5.3: a copilot may not move a card on its own initiative. `effect = write` and
    // `confirm = none` alone would execute it; the hint is what turns the tool call into a
    // proposal a person decides.
    agent_tier = "core",
    proposal_required = true
)]
async fn cards_move(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CardsMoveIn,
) -> Result<HandlerOutput<CardOut>, ActionError> {
    let current = read_card(tx, ctx.tenant, input.id).await?;
    let expected = require_precondition_with(&ctx, "cards.move", card_json(&current))?;
    // 0197: `start_at` is the card's earliest move instant. A card that has not started cannot
    // be moved (the 40-day follow-up step relies on this so a queued card stays put until due).
    if let Some(start_at) = current.start_at
        && Utc::now() < start_at
    {
        return Err(ActionError::new(
            409,
            "card_not_started",
            format!(
                "card {} cannot move before its start_at ({})",
                current.card.id, start_at
            ),
        ));
    }

    let from = store::list::get_list_record_tx(&mut *tx, ctx.tenant, current.card.list_id)
        .await
        .map_err(|error| crate::board::list_error(error, "cards.move"))?
        .ok_or_else(|| ActionError::resource_not_found("lane"))?;
    let to = store::list::get_list_record_tx(&mut *tx, ctx.tenant, input.list_id)
        .await
        .map_err(|error| crate::board::list_error(error, "cards.move"))?
        .ok_or_else(|| ActionError::resource_not_found("target lane"))?;
    if to.list.board_id != current.card.board_id {
        return Err(matrix::refused(
            "the target lane is on another board; a card cannot change board by moving",
        ));
    }

    // Every move — including a same-kind reorder — goes through the extracted decision kernel
    // (`domain::board::may_move` → `proof-core::board::decide_move`). cards.rs keeps no
    // duplicate archived-card refusal and no bypass for a same-kind move (AS-10 svc-10.4).
    let project_type_code =
        store::board::project_type_code_for_board_tx(&mut *tx, ctx.tenant, current.card.board_id)
            .await
            .map_err(|error| store_error(error, "cards.move"))?
            .ok_or_else(|| {
                matrix::refused("the project declares no project_type, so no move is legal")
            })?;
    let card_type = store::board::get_card_type_tx(&mut *tx, ctx.tenant, current.card.card_type_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "read card type");
            ActionError::internal()
        })?
        .ok_or_else(|| ActionError::resource_not_found("card type"))?;
    let rules = matrix::rules_for_move_tx(
        &mut *tx,
        ctx.tenant,
        &card_type,
        &project_type_code,
        from.list.kind,
        to.list.kind,
    )
    .await?;
    matrix::ensure_move(&current.card, from.list.kind, to.list.kind, &rules)?;

    if from.list.kind != to.list.kind {
        // A handoff card enters a work lane only with the job binding it was handed to: with
        // no binding, nobody was asked to do the work, so the lane would accept a card no job
        // owns (v1-p66-1). A kind change is the only way into `active`, so this is the entry
        // point; a reorder inside an active lane has already entered.
        if to.list.kind == ListKind::Active
            && card_type.code.as_str() == DELIVERY_CARD_TYPE
            && current.job_binding_id.is_none()
        {
            return Err(ActionError::new(
                422,
                "card_unassigned",
                format!(
                    "card {} is a delivery card and names no job binding; bind it with \
                     cards.assign before it enters a work lane",
                    current.card.id
                ),
            ));
        }
        if to.list.kind == ListKind::Done {
            assert_card_done_tx(&mut *tx, ctx.tenant, &current.card, &card_type).await?;
        }
    }

    store::position::lock_board_tx(&mut *tx, ctx.tenant, current.card.board_id)
        .await
        .map_err(|error| store_error(error, "cards.move"))?;
    let position = match input.after_id {
        Some(after_id) => store::position::position_after_card_tx(
            &mut *tx,
            ctx.tenant,
            current.card.board_id,
            input.list_id,
            after_id,
        )
        .await
        .map_err(|error| store_error(error, "cards.move"))?
        .ok_or_else(|| {
            ActionError::resource_not_found("such card in the target lane to land after")
        })?,
        None => store::position::next_card_position_tx(
            &mut *tx,
            ctx.tenant,
            current.card.board_id,
            input.list_id,
        )
        .await
        .map_err(|error| store_error(error, "cards.move"))?,
    };

    match store::card::move_card_tx(
        &mut *tx,
        ctx.tenant,
        current.card.id,
        input.list_id,
        position,
        expected,
    )
    .await
    .map_err(|error| match error {
        store::card::CardStoreError::Database(error) => store_error(error, "cards.move"),
        store::card::CardStoreError::Parent(parent) => {
            crate::board::parent_error(parent, "cards.move")
        }
        store::card::CardStoreError::ListNotFound => ActionError::resource_not_found("target lane"),
        store::card::CardStoreError::ParentCardOnAnotherBoard => {
            matrix::refused("the target lane is on another board")
        }
        feature @ store::card::CardStoreError::Feature(_) => {
            card_store_error(feature, "cards.move")
        }
    })? {
        Some(_) => {
            // `move_card_tx` answers with the domain value; the read record carries the
            // content columns and the card-type code the wire document needs.
            let record = read_card(tx, ctx.tenant, current.card.id).await?;
            card_event(
                &mut *tx,
                &ctx,
                &record,
                CARD_MOVED,
                serde_json::json!({
                    "card_id": record.card.id,
                    "from_list_id": from.list.id,
                    "to_list_id": record.card.list_id,
                    "position": crate::board::views::position_f64(record.position),
                }),
                card_json(&record),
                card_json(&current),
            )
            .await?;
            // C2: a card moved into Active starts the seeded development process its type
            // selects (`<card_type_code>.DOING`) in this same transaction, through the one
            // `process_runs_start` seam. A card whose type names no published development
            // process, and a card that already holds a live root run, start nothing.
            if from.list.kind != to.list.kind {
                super::delivery::start_development_process_tx(
                    &mut *tx,
                    &ctx,
                    &record,
                    to.list.kind,
                    "cards.move",
                )
                .await?;
            }
            // §6.2: a move is itself a flow observation — unless the engine is moving the card
            // while handling an interruption that already exists (`err.card`, the coach's
            // `move` remedy). A move inside one lane is a reorder, not a flow event (v1-p6-5).
            if !input.internal_coach && from.list.id != to.list.id {
                crate::coach::flow_inputs_after_move(
                    &mut *tx,
                    ctx,
                    record.card.id,
                    from.list.kind,
                    to.list.kind,
                    to.list.wip_limit,
                    to.list.id,
                )
                .await;
            }
            Ok(HandlerOutput::ok(card_out(&record)).with_etag(record.card.version.etag()))
        }
        None => Err(stale_card(tx, ctx.tenant, current.card.id, "cards.move").await?),
    }
}

/// `cards.archive`'s approval target: this card, archived.
///
/// The verb is part of the string because the card survives the change — an approval to archive a
/// card must never authorise anything else done to it (#285).
fn target_archive(input: &IdIn) -> Result<String, String> {
    Ok(format!("card/{}/archive", input.id))
}

/// Archive a card: place it in the board's archive lane and stamp it.
///
/// CONTRACT §3 names `cards.archive` among the edits that require `If-Match`; the input is
/// CONTRACT §6's `IdIn`, so the precondition comes from the header (or `_version`).
#[crate::action(
    name = "cards.archive",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "destructive",
    confirm = "none",
    tenancy = "tenant",
    precondition = "version",
    approval_target = "target_archive"
)]
async fn cards_archive(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IdIn,
) -> Result<HandlerOutput<()>, ActionError> {
    let current = read_card(tx, ctx.tenant, input.id).await?;
    let expected = require_precondition_with(&ctx, "cards.archive", card_json(&current))?;

    let archive = store::list::list_of_kind_tx(
        &mut *tx,
        ctx.tenant,
        current.card.board_id,
        ListKind::Archive,
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "read archive lane");
        ActionError::internal()
    })?
    .ok_or_else(|| {
        ActionError::new(
            409,
            "card-archive-not-allowed",
            "the board has no archive lane",
        )
    })?;

    let stamped = stamp(&current.card, &archive.list)?;
    match store::card::apply_card_transition_tx(&mut *tx, ctx.tenant, &stamped, expected)
        .await
        .map_err(|error| store_error(error, "cards.archive"))?
    {
        Some(record) => {
            card_event(
                &mut *tx,
                &ctx,
                &record,
                CARD_ARCHIVED,
                serde_json::json!({ "card_id": record.card.id, "list_id": record.card.list_id }),
                card_json(&record),
                card_json(&current),
            )
            .await?;
            Ok(HandlerOutput::no_content(()))
        }
        None => Err(stale_card(tx, ctx.tenant, current.card.id, "cards.archive").await?),
    }
}

/// Restore a stamped card to the board's intake lane.
///
/// The destination is the intake lane, and the move must be legal for the card's type
/// (`archive → intake` in the project type's matrix). An absent matrix entry is the same
/// `409 card-move-not-allowed` a drag would get.
#[crate::action(
    name = "cards.unarchive",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant",
    precondition = "version"
)]
async fn cards_unarchive(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IdIn,
) -> Result<HandlerOutput<CardOut>, ActionError> {
    let current = read_card(tx, ctx.tenant, input.id).await?;
    let expected = require_precondition_with(&ctx, "cards.unarchive", card_json(&current))?;
    if current.card.archived_at.is_none() {
        return Err(ActionError::new(
            409,
            "card-unarchive-not-allowed",
            "the card is not archived",
        ));
    }

    let from = store::list::get_list_record_tx(&mut *tx, ctx.tenant, current.card.list_id)
        .await
        .map_err(|error| crate::board::list_error(error, "cards.unarchive"))?
        .ok_or_else(|| ActionError::resource_not_found("lane"))?;
    let intake = store::list::list_of_kind_tx(
        &mut *tx,
        ctx.tenant,
        current.card.board_id,
        ListKind::Intake,
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "read intake lane");
        ActionError::internal()
    })?
    .ok_or_else(|| {
        ActionError::new(
            409,
            "card-unarchive-not-allowed",
            "the board has no intake lane to restore to",
        )
    })?;

    let project_type_code =
        store::board::project_type_code_for_board_tx(&mut *tx, ctx.tenant, current.card.board_id)
            .await
            .map_err(|error| store_error(error, "cards.unarchive"))?
            .ok_or_else(|| {
                ActionError::new(
                    409,
                    matrix::MOVE_REFUSED,
                    "the project declares no project_type, so no restore is legal",
                )
            })?;
    let card_type = store::board::get_card_type_tx(&mut *tx, ctx.tenant, current.card.card_type_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "read card type");
            ActionError::internal()
        })?
        .ok_or_else(|| ActionError::resource_not_found("card type"))?;
    let rules = matrix::rules_tx(&mut *tx, ctx.tenant, &card_type, &project_type_code).await?;

    let restored = current
        .card
        .clone()
        .restore(&from.list, &intake.list, &rules, Utc::now())
        .map_err(map_archive_error)?;
    match store::card::apply_card_transition_tx(&mut *tx, ctx.tenant, &restored, expected)
        .await
        .map_err(|error| store_error(error, "cards.unarchive"))?
    {
        Some(record) => {
            card_event(
                &mut *tx,
                &ctx,
                &record,
                CARD_UNARCHIVED,
                serde_json::json!({ "card_id": record.card.id, "list_id": record.card.list_id }),
                card_json(&record),
                card_json(&current),
            )
            .await?;
            Ok(HandlerOutput::ok(card_out(&record)).with_etag(record.card.version.etag()))
        }
        None => Err(stale_card(tx, ctx.tenant, current.card.id, "cards.unarchive").await?),
    }
}

/// Copy a card, its labels, its checklists and its field values — never its comments.
///
/// The copy is born (not moved): the same rules as `cards.create` apply, so a target lane of
/// the archive kind is refused, and a `delivery` card is refused a `done` lane — a work package
/// enters done only through the `card_done` gate. `list_id` absent means "the source card's
/// lane".
#[crate::action(
    name = "cards.duplicate",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn cards_duplicate(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CardDuplicateIn,
) -> Result<HandlerOutput<CardOut>, ActionError> {
    let source = read_card(tx, ctx.tenant, input.id).await?;
    let target_list_id = input.list_id.unwrap_or(source.card.list_id);
    let lane = store::list::get_list_record_tx(&mut *tx, ctx.tenant, target_list_id)
        .await
        .map_err(|error| crate::board::list_error(error, "cards.duplicate"))?
        .ok_or_else(|| ActionError::resource_not_found("target lane"))?;
    if lane.list.board_id != source.card.board_id {
        return Err(invalid(
            "list_id",
            "invalid_value",
            "the lane is not on the card's board",
        ));
    }
    if lane.list.kind == ListKind::Archive {
        return Err(ActionError::new(
            409,
            "card-create-not-allowed",
            "a copy is a birth; the archive lane cannot receive one",
        ));
    }
    // A copy is a birth, so the §5.8 rule follows it: a work package enters `done` only through
    // the approved `card_done` gate, never as a duplicate that lands there already finished.
    // Non-delivery copies keep their behaviour (`cards.create`'s rule, same code and message).
    if source.card_type_code.as_str() == DELIVERY_CARD_TYPE && lane.list.kind == ListKind::Done {
        return Err(ActionError::new(
            409,
            "card-create-not-allowed",
            "a work package is not born in done; it moves through the card_done gate",
        ));
    }

    let name = match input.name.as_deref() {
        Some(raw) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                return Err(invalid("name", "required", "must not be empty"));
            }
            trimmed.to_owned()
        }
        None => source.name.clone(),
    };

    store::position::lock_board_tx(&mut *tx, ctx.tenant, source.card.board_id)
        .await
        .map_err(|error| store_error(error, "cards.duplicate"))?;
    let position = store::position::next_card_position_tx(
        &mut *tx,
        ctx.tenant,
        source.card.board_id,
        target_list_id,
    )
    .await
    .map_err(|error| store_error(error, "cards.duplicate"))?;

    let created = store::card::insert_card_tx(
        &mut *tx,
        ctx.tenant,
        &NewCard {
            list_id: target_list_id,
            card_type_id: source.card.card_type_id,
            name,
            description: source.description.clone(),
            position,
            parent_card_id: source.parent_card_id,
            due_at: source.due_at,
            start_at: source.start_at,
            // A claim is not content: the copy is unclaimed (CONTRACT §4, S5-D8).
            assignee_id: None,
            created_by: if ctx.actor_kind == "service" {
                None
            } else {
                Some(ctx.actor_id)
            },
            job_binding_id: None,
            feature_id: source.feature_id,
            meta: source.meta.clone(),
        },
    )
    .await
    .map_err(|error| match error {
        store::card::CardStoreError::Parent(parent) => {
            crate::board::parent_error(parent, "cards.duplicate")
        }
        store::card::CardStoreError::ListNotFound => ActionError::resource_not_found("target lane"),
        store::card::CardStoreError::ParentCardOnAnotherBoard => invalid(
            "id",
            "invalid_value",
            "the source card's parent is on another board",
        ),
        store::card::CardStoreError::Feature(_) => card_store_error(error, "cards.duplicate"),
        store::card::CardStoreError::Database(error) => store_error(error, "cards.duplicate"),
    })?;

    store::label::copy_card_labels_tx(&mut *tx, ctx.tenant, source.card.id, created.id)
        .await
        .map_err(|error| store_error(error, "cards.duplicate"))?;
    store::custom_field::copy_values_tx(&mut *tx, ctx.tenant, source.card.id, created.id)
        .await
        .map_err(|error| store_error(error, "cards.duplicate"))?;
    store::task::copy_task_lists_tx(&mut *tx, ctx.tenant, source.card.id, created.id)
        .await
        .map_err(|error| store_error(error, "cards.duplicate"))?;
    // Deliberately absent: comments (S05 §8 trap 8). A copied thread is false history.

    let record = read_card(tx, ctx.tenant, created.id).await?;
    card_event(
        &mut *tx,
        &ctx,
        &record,
        CARD_CREATED,
        serde_json::json!({
            "card_id": record.card.id,
            "list_id": record.card.list_id,
            "position": crate::board::views::position_f64(record.position),
            "duplicated_from": source.card.id,
        }),
        card_json(&record),
        serde_json::Value::Null,
    )
    .await?;

    Ok(HandlerOutput::created(card_out(&record)).with_etag(record.card.version.etag()))
}

/// Comment on a card.
#[crate::action(
    name = "cards.comment",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn cards_comment(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CardsCommentIn,
) -> Result<HandlerOutput<CommentOut>, ActionError> {
    let body = input.body.trim();
    if body.is_empty() {
        return Err(invalid("body", "required", "must not be empty"));
    }
    let card = read_card(tx, ctx.tenant, input.id).await?;
    let comment = store::comment::insert_comment_tx(
        &mut *tx,
        ctx.tenant,
        &store::comment::NewComment {
            card_id: card.card.id,
            // A workflow/process node runs as a service principal (`actor_id` nil): it has no
            // `app_user` row, and the parent check would refuse the comment. The column is
            // nullable by design, so a service comment records no author; a user or agent keeps
            // the authored path and its parent check.
            author_id: if ctx.actor_kind == "service" {
                None
            } else {
                Some(ctx.actor_id)
            },
            body: body.to_owned(),
        },
    )
    .await
    .map_err(|error| match error {
        store::comment::CommentStoreError::Parent(parent) => {
            crate::board::parent_error(parent, "cards.comment")
        }
        store::comment::CommentStoreError::Database(error) => store_error(error, "cards.comment"),
    })?;

    events::append_event(
        &mut *tx,
        &ctx,
        &BoardEvent {
            board_id: card.card.board_id,
            aggregate_type: "comment",
            aggregate_id: comment.id,
            event_type: COMMENT_CREATED,
            payload: serde_json::json!({
                "comment_id": comment.id,
                "card_id": card.card.id,
            }),
            data: serde_json::to_value(comment_out(&comment)).unwrap_or(serde_json::Value::Null),
            prev_data: serde_json::Value::Null,
        },
    )
    .await?;

    Ok(HandlerOutput::created(comment_out(&comment)).with_etag(etag_of(comment.version)))
}

/// Label a card.
///
/// The label must be on the card's board. The card's `version` is bumped because `CardView`
/// carries its labels: the `ETag` addresses the representation, and the representation just
/// changed (CONTRACT §3).
#[crate::action(
    name = "cards.add_label",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant",
    precondition = "version"
)]
async fn cards_add_label(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CardLabelIn,
) -> Result<HandlerOutput<CardOut>, ActionError> {
    label_card(tx, ctx, input, true).await
}

/// Unlabel a card.
#[crate::action(
    name = "cards.remove_label",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant",
    precondition = "version"
)]
async fn cards_remove_label(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CardLabelIn,
) -> Result<HandlerOutput<CardOut>, ActionError> {
    label_card(tx, ctx, input, false).await
}

/// Clear a card's link to its SAFe feature.
///
/// `cards.update` leaves an absent `feature_id` unchanged (the `job_binding_id` precedent),
/// so unlinking is its own action — the `cards.remove_label` shape. The card's version is
/// bumped because the representation just changed (CONTRACT §3).
#[crate::action(
    name = "cards.remove_feature",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant",
    precondition = "version"
)]
async fn cards_remove_feature(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CardFeatureIn,
) -> Result<HandlerOutput<CardOut>, ActionError> {
    let action = "cards.remove_feature";
    let current = read_card(tx, ctx.tenant, input.card_id).await?;
    let expected = require_precondition_with(&ctx, action, card_json(&current))?;
    let Some(record) =
        store::card::clear_card_feature_tx(&mut *tx, ctx.tenant, current.card.id, expected)
            .await
            .map_err(|error| store_error(error, action))?
    else {
        return Err(stale_card(tx, ctx.tenant, current.card.id, action).await?);
    };

    card_event(
        &mut *tx,
        &ctx,
        &record,
        CARD_UPDATED,
        serde_json::json!({ "card_id": record.card.id, "changed": ["feature_id"] }),
        card_json(&record),
        card_json(&current),
    )
    .await?;

    Ok(HandlerOutput::ok(card_out(&record)).with_etag(record.card.version.etag()))
}

async fn label_card(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CardLabelIn,
    add: bool,
) -> Result<HandlerOutput<CardOut>, ActionError> {
    let action = if add {
        "cards.add_label"
    } else {
        "cards.remove_label"
    };
    let current = read_card(tx, ctx.tenant, input.card_id).await?;
    let expected = require_precondition_with(&ctx, action, card_json(&current))?;

    let label = store::label::get_label_tx(&mut *tx, ctx.tenant, input.label_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("label"))?;
    if label.board_id != current.card.board_id {
        return Err(invalid(
            "label_id",
            "invalid_value",
            "the label belongs to another board",
        ));
    }

    let bumped = store::card::bump_card_version_tx(&mut *tx, ctx.tenant, current.card.id, expected)
        .await
        .map_err(|error| store_error(error, action))?;
    let Some(record) = bumped else {
        return Err(stale_card(tx, ctx.tenant, current.card.id, action).await?);
    };

    if add {
        store::label::add_card_label_tx(&mut *tx, ctx.tenant, record.card.id, label.id)
            .await
            .map_err(|error| store_error(error, action))?;
    } else {
        store::label::remove_card_label_tx(&mut *tx, ctx.tenant, record.card.id, label.id)
            .await
            .map_err(|error| store_error(error, action))?;
    }

    card_event(
        &mut *tx,
        &ctx,
        &record,
        CARD_UPDATED,
        serde_json::json!({ "card_id": record.card.id, "changed": ["labels"] }),
        card_json(&record),
        card_json(&current),
    )
    .await?;

    Ok(HandlerOutput::ok(card_out(&record)).with_etag(record.card.version.etag()))
}

fn stamp(card: &Card, archive: &conveyor_domain::List) -> Result<Card, ActionError> {
    card.clone().archive(archive, Utc::now()).map_err(|error| {
        let detail = match &error {
            ArchiveError::AlreadyArchived => "the card is already archived".to_owned(),
            other => other.to_string(),
        };
        ActionError::new(409, "card-archive-not-allowed", detail)
    })
}

fn map_archive_error(error: ArchiveError) -> ActionError {
    match error {
        ArchiveError::NotArchived => ActionError::new(
            409,
            "card-unarchive-not-allowed",
            "the card is not archived",
        ),
        ArchiveError::NotArchiveList => ActionError::new(
            409,
            "card-unarchive-not-allowed",
            "the card does not sit in an archive lane",
        ),
        ArchiveError::AlreadyArchived => ActionError::new(
            409,
            "card-unarchive-not-allowed",
            "the card is already archived",
        ),
        ArchiveError::Move(move_error) => matrix::refused(move_error.to_string()),
    }
}

pub(crate) fn card_json(record: &CardRecord) -> serde_json::Value {
    serde_json::to_value(card_out(record)).unwrap_or(serde_json::Value::Null)
}

pub(crate) async fn read_card(
    tx: &mut PgConnection,
    tenant: conveyor_store::TenantId,
    id: Uuid,
) -> Result<CardRecord, ActionError> {
    store::card::get_card_record_tx(&mut *tx, tenant, id)
        .await
        .map_err(|error| store_error(error, "cards.get"))?
        .ok_or_else(|| ActionError::resource_not_found("card"))
}

/// Resolve a card's job binding and require it to be usable for a new assignment.
///
/// SPEC_V2 §4.4: a card names a binding, not a free-text role. The id must be a row of this
/// tenant (never another tenant's — the single-column FK would accept it) and it must be
/// `active`; a draft or retired binding cannot be assigned, so the write is refused before it
/// lands. The binding's own pin and freshness are checked by `insert_run_tx` when a run is
/// created; this is only the assignment check.
pub(crate) async fn ensure_card_binding(
    tx: &mut PgConnection,
    tenant: conveyor_store::TenantId,
    job_binding_id: Uuid,
) -> Result<(), ActionError> {
    match store::organisation::job_binding_get_tx(&mut *tx, tenant, job_binding_id).await {
        Ok(binding) if binding.status == "active" => Ok(()),
        Ok(binding) => Err(ActionError::new(
            422,
            "job_binding_unusable",
            format!(
                "job binding {job_binding_id} is {}, not active; a card may only be assigned to \
                 a live binding",
                binding.status
            ),
        )),
        Err(store::organisation::OrganisationStoreError::NotFound(_)) => Err(ActionError::new(
            422,
            "job_binding_unusable",
            format!("job binding {job_binding_id} does not exist in this tenant"),
        )),
        Err(error) => {
            tracing::error!(%error, %job_binding_id, "read the card's job binding");
            Err(ActionError::internal())
        }
    }
}

/// A zero-row edit is either a vanished card (`404`) or a stale version (`412` with the
/// current representation, CONTRACT §3).
pub(crate) async fn stale_card(
    tx: &mut PgConnection,
    tenant: conveyor_store::TenantId,
    id: Uuid,
    action: &str,
) -> Result<ActionError, ActionError> {
    let current = match store::card::get_card_record_tx(&mut *tx, tenant, id)
        .await
        .map_err(|error| store_error(error, action))?
    {
        Some(record) => record,
        None => return Ok(ActionError::resource_not_found("card")),
    };
    let version: Version = row_version(current.card.version.get() as i64);
    Ok(ActionError::precondition_with(
        card_json(&current),
        format!("the card moved to version {version}"),
    ))
}
