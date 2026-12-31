#![forbid(unsafe_code)]
//! The kanban coach — one interruption, one coach card, one triage, at most one remedy
//! (SPEC_V2 §6.2 · §10.4; T4, issue #75).
//!
//! # The shape
//!
//! `err.card` calls [`coach.interrupt`] once per failed run. That action creates the **coach
//! card** — an ordinary card of the catalogue type `coach`, on the interrupted card's board
//! (decision Q1) — records the interruption and starts the coach run on it. The coach run's
//! agent step calls [`coach.triage`] with one class from the closed set and the diagnosis
//! narrative; its computed step calls [`coach.remedy`], which writes the one remedy (and opens
//! exactly one kata when the class is systemic).
//!
//! # What this module refuses, and why
//!
//! * A triage or remedy outside the closed sets is a `422` **before** any write (§6.2: the sets
//!   are the contract, not a suggestion).
//! * A repeat signature inside the window never opens a second card: [`coach.interrupt`] closes
//!   the interruption `escalated` and raises a human approval instead (P2).
//! * A coach card's own failure never opens another coach card (P3) — refused here and at the
//!   enqueue boundary (`store::run::enqueue_run_failed_trigger_tx`).
//! * The remedy is never the model's choice: the coach agent's `allowed_actions` carries
//!   `coach.triage` and not `coach.remedy`, and the computed step supplies the class.
//!
//! # The remedy is APPLIED, not only recorded
//!
//! `coach.remedy` writes its one row **after** the class's effect has succeeded, in the same
//! transaction: `retry` starts the failed process again on the interrupted card, `repull`
//! queues the board's `wip.pull`, `move` and `block` move the card through the registered
//! `cards.move` handler, `ask` opens the one approval that carries the question, and a systemic
//! class opens `kata.open`. A failed effect rolls the remedy back, so an interruption is never
//! `remedied` by a write alone. The effect's run/job ids travel in the remedy's `detail`
//! (`detail.effect`) and in the `coach.remedied` event.
//!
//! # Which reruns start by themselves (#4593)
//!
//! A remedy that sets the interrupted card's work in motion again is judged by the same reading of
//! the process as an ask: a `retry`, a `move` whose lane starts the card type's own process, and a
//! `repull` of a card that waits in intake. Listed harmless reads and listed internal work start by
//! themselves. Anything else becomes the owner's ask, however sure the diagnosis is, and a remedy
//! the caller named is refused with [`RERUN_NEEDS_PERSON`]. The version that is judged is the
//! version that starts. Other cards that a pull takes from intake follow the board's own rules.
//!
//! # Policy, not constants
//!
//! The repeat window, the confidence floor and the systemic classes are read from the tenant's
//! `decision_policy` row of kind `coach.window` (decision Q3) — the T2 store, never a second
//! one. An absent row is the safe default, never "no policy": 24 h, 0.7 and
//! `conveyor_defect` systemic.
//!
//! # One question, one approval, and who answers it (#4593)
//!
//! An ask opens one approval on the interrupted card, or joins the one already open there; it
//! starts no run, so a live run or an earlier ask on the card cannot refuse it. The gate names who
//! may answer. [`ASK_GATE`] is for a card whose failed process can only do listed harmless reads
//! ([`reads::INTERNAL_READS`]) or listed internal work: a tenant's `approval_policy` row may let an
//! agent decide it, and the decision is recorded `decided_by_kind = 'agent'`. [`ASK_OWNER_GATE`] is for money, deletion, publishing and outside
//! contact, and for everything the engine cannot classify: only a person decides it, whatever the
//! policy says. An [`ASK_GATE`] nobody answers in time becomes an [`ASK_OWNER_GATE`]; the owner's
//! gate does not expire, and the card starts no new run while either is open.
//!
//! # What the answer does (#4593)
//!
//! The question names one piece of work. A yes starts it once, in the decision's transaction, or
//! asks a person again when the card or its process has changed since ([`answer`]). A no holds the
//! card: no remedy, pull or automatic start begins its work. A person's own start lifts it, and so
//! does a person's yes to a later question of the coach.

use chrono::{DateTime, Duration, Utc};
use conveyor_domain::ladder::{FailAction, Outcome};
use conveyor_domain::{ListKind, RunStatus, TenantId};
use conveyor_store as store;
use rust_decimal::Decimal;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{Connection, PgConnection, PgPool};
use uuid::Uuid;

use crate::board::pull::service_request;
use crate::board::views::CardCreateIn;
use crate::invoke::{ActionError, HandlerCtx, invoke};
use crate::process::views::ProcessRunStartIn;
use crate::registry::registry;
use crate::spec::{Effect, HandlerOutput, HandlerRef};
use crate::views::{Page, PageIn};

pub(crate) mod answer;
pub mod reads;

use reads::INTERNAL_READS;

/// The decision-policy kind the coach reads its window, floor and systemic classes from.
pub const COACH_POLICY_KIND: &str = "coach.window";

/// The default repeat window when the tenant has no policy row.
pub const DEFAULT_WINDOW_HOURS: i64 = 24;

/// The default confidence floor: below it the coach records `ask` rather than a remedy.
pub const DEFAULT_CONFIDENCE_FLOOR: f64 = 0.7;

/// The default systemic class when the tenant has no policy row: a conveyor defect is the
/// conveyor's own, so the evidence says systemic.
pub const DEFAULT_SYSTEMIC_CLASS: &str = "conveyor_defect";

/// The escalation gate's name.
pub const ESCALATION_GATE: &str = "coach.escalation";

/// The ask a tenant policy may let an agent decide.
pub const ASK_GATE: &str = store::coach::ASK_GATE;

/// The ask only a person decides (`store::approval::record_decision_tx` refuses a machine).
pub const ASK_OWNER_GATE: &str = store::coach::ASK_OWNER_GATE;

/// How long an [`ASK_GATE`] waits before it goes to the owner, when the policy names no
/// `ask_hours`.
pub const DEFAULT_ASK_HOURS: i64 = 24;

/// The write actions known to stay inside the conveyor's own cards and drafts. An action declared
/// `write` and absent here is not presumed internal: `effect` alone does not say so
/// (`youtube.upload` and `erp.invoice_pay` are declared `write`). `cards.move` is absent because
/// a move can start work; [`move_reason_tx`] judges it by where it goes.
const INTERNAL_WRITES: [&str; 7] = [
    "cards.add_label",
    "cards.comment",
    "cards.create",
    "cards.update",
    "documents.compose",
    "documents.create",
    "documents.update",
];

/// The refusal of a remedy that would start a process only a person may start again.
pub const RERUN_NEEDS_PERSON: &str = "coach.rerun_needs_person";

/// The refusal of a start on a card whose question was answered no.
const ANSWERED_NO: &str = "coach_answered_no";

/// The gate a systemic class opens when the policy cannot name a kata instrument.
pub const KATA_ESCALATION_GATE: &str = "coach.kata";

/// The platform job that re-pulls a board's queue: the `repull` remedy's trigger.
pub const WIP_PULL_KIND: &str = "wip.pull";

// ── the inputs and outputs ───────────────────────────────────────────────────────────────

/// The §6.2 flow inputs that are not run failures: each carries its own repeat key and no run.
pub const FLOW_TRIGGER_KINDS: [&str; 4] =
    ["wip_breach", "stale_lease", "gate_timeout", "board_event"];

/// `coach.interrupt`.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
pub struct CoachInterruptIn {
    /// The failed run to coach. Absent for the four flow inputs (§6.2).
    #[serde(default)]
    pub run_id: Option<Uuid>,
    /// The card the interruption is about, required when `run_id` is absent.
    #[serde(default)]
    pub card_id: Option<Uuid>,
    /// The flow input that opened it — one of [`FLOW_TRIGGER_KINDS`]. Absent for a failed run.
    #[serde(default)]
    pub trigger_kind: Option<String>,
    /// The producer's own repeat key, required when `run_id` is absent.
    #[serde(default)]
    pub signature: Option<String>,
}

/// What one interruption did.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct CoachInterruptOut {
    /// The interruption row.
    pub interruption_id: String,
    /// The coach card carrying it (`None` on a repeat: no second card is created).
    pub coach_card_id: Option<String>,
    /// The coach run started on the coach card (`None` on a repeat).
    pub coach_run_id: Option<String>,
    /// True when this call created the interruption.
    pub created: bool,
    /// True when this call escalated a repeat instead of creating one.
    pub escalated: bool,
    /// The escalation approval, when one was raised.
    pub approval_id: Option<String>,
}

/// `coach.triage`.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
pub struct CoachTriageIn {
    /// The interruption being triaged.
    pub interruption_id: Uuid,
    /// One of `transient | conveyor_defect | job_defect | project_decision | external`.
    pub triage_class: String,
    /// The triage's confidence, 0..=1.
    pub confidence: f64,
    /// The diagnosis narrative. The model writes this; it never writes the remedy.
    pub narrative: String,
}

/// `coach.remedy`.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
pub struct CoachRemedyIn {
    /// The interruption to remedy.
    pub interruption_id: Uuid,
    /// The remedy class. Omitted by the computed step, which lets the action derive it from the
    /// triage class and the confidence floor; a supplied value must be in the closed set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remedy_class: Option<String>,
    /// The remedy's own detail document.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<Value>,
}

/// One interruption, as the coach actions return it.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct InterruptionOut {
    /// The row id.
    pub id: String,
    /// The coach card.
    pub coach_card_id: String,
    /// The card whose run failed.
    pub interrupted_card_id: String,
    /// The repeated fault's signature.
    pub signature: String,
    /// The closed-set triage, once triaged.
    pub triage_class: Option<String>,
    /// The triage's confidence.
    pub confidence: Option<f64>,
    /// The diagnosis narrative.
    pub narrative: Option<String>,
    /// `open | remedied | escalated | closed`.
    pub state: String,
    /// The escalation or ask approval.
    pub approval_id: Option<String>,
    /// The Definition-of-Done override reason the coach read for the interrupted card, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub override_reason: Option<String>,
    /// The kata run a systemic class opened.
    pub kata_candidate_id: Option<String>,
}

/// The remedy that was written.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct RemedyOut {
    /// The remedy row.
    pub id: String,
    /// The class recorded.
    pub remedy_class: String,
    /// The measured kata opened for a systemic class, if any (a systemic class without a
    /// policy-pinned instrument escalates instead and names no kata).
    pub kata_id: Option<String>,
}

/// `coach.list` — one page of the coach queue.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
pub struct CoachListIn {
    /// One of `open | remedied | escalated | closed`; omitted means every state.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// The shared pagination envelope.
    #[serde(flatten)]
    pub page: PageIn,
}

/// One queue row: the interruption and its one remedy, when it has been recorded.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct QueueItemOut {
    /// The interruption's own fields.
    #[serde(flatten)]
    pub interruption: InterruptionOut,
    /// When the repeat window ends.
    pub window_ends_at: DateTime<Utc>,
    /// When a repeat escalated it.
    pub escalated_at: Option<DateTime<Utc>>,
    /// When it was opened.
    pub created_at: DateTime<Utc>,
    /// The interruption's one remedy, when recorded.
    pub remedy: Option<QueueRemedyOut>,
}

/// The remedy as the queue shows it.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct QueueRemedyOut {
    /// The remedy row.
    pub id: String,
    /// One of [`store::coach::REMEDY_CLASSES`].
    pub remedy_class: String,
    /// The remedy's own detail document.
    pub detail: Value,
    /// When it was recorded.
    pub created_at: DateTime<Utc>,
}

/// `coach.escalate`.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
pub struct CoachEscalateIn {
    /// The interruption to escalate.
    pub interruption_id: Uuid,
    /// Why a human is needed. Recorded on the approval.
    pub reason: String,
}

// ── helpers ──────────────────────────────────────────────────────────────────────────────

fn store_failure(what: &str, error: impl std::fmt::Display) -> ActionError {
    tracing::error!(%error, what, "coach: store call failed");
    ActionError::internal()
}

fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::new(422, "action-invalid-input", format!("{field}: {code}")).with_errors(vec![
        crate::spec::FieldError {
            field: field.to_owned(),
            code: code.to_owned(),
            detail: detail.into(),
        },
    ])
}

/// The coach's policy in force: window, confidence floor and systemic classes.
#[derive(Clone, Debug)]
struct CoachPolicy {
    window: Duration,
    floor: f64,
    systemic: Vec<String>,
    /// How long an ask waits before it goes to the owner.
    ask_wait: Duration,
    /// The measured kata pin a systemic class opens (SPEC_V2 §6.3). Absent means the policy
    /// cannot name an instrument, and a systemic candidate escalates to a person instead.
    kata: Option<KataPin>,
}

/// The instrument and pre-registered prediction `kata.open` requires.
#[derive(Clone, Debug)]
struct KataPin {
    instrument_kind: String,
    instrument_id: Option<Uuid>,
    instrument_version: String,
    split: String,
    split_sha256: String,
    prediction: Value,
    base_ref: Value,
}

/// Parse the policy's `kata` block. Every field the open contract requires must be present and
/// well-formed; a partial block is treated as no pin, never guessed at.
fn kata_pin_of(meta: &Value) -> Option<KataPin> {
    let block = meta.get("kata")?.as_object()?;
    let text = |key: &str| {
        block
            .get(key)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
    };
    let instrument_id = block
        .get("instrument_id")
        .and_then(Value::as_str)
        .and_then(|raw| Uuid::parse_str(raw).ok());
    let prediction = block.get("prediction")?.clone();
    if !prediction.is_object() || prediction.as_object().is_some_and(|map| map.is_empty()) {
        return None;
    }
    Some(KataPin {
        instrument_kind: text("instrument_kind")?,
        instrument_id,
        instrument_version: text("instrument_version")?,
        split: text("split")?,
        split_sha256: text("split_sha256")?,
        prediction,
        base_ref: block.get("base_ref")?.clone(),
    })
}

async fn policy_tx(conn: &mut PgConnection, tenant: conveyor_domain::TenantId) -> CoachPolicy {
    let policy = store::ladder::effective_policy_tx(&mut *conn, tenant, COACH_POLICY_KIND, None)
        .await
        .ok()
        .flatten();
    let floor = policy
        .as_ref()
        .and_then(|policy| policy.threshold())
        .unwrap_or(DEFAULT_CONFIDENCE_FLOOR);
    let meta = policy
        .as_ref()
        .map(|policy| policy.policy.meta.clone())
        .unwrap_or_else(|| json!({}));
    let hours = meta
        .get("window_hours")
        .and_then(Value::as_i64)
        .filter(|hours| *hours > 0)
        .unwrap_or(DEFAULT_WINDOW_HOURS);
    let ask_hours = meta
        .get("ask_hours")
        .and_then(Value::as_i64)
        .filter(|hours| *hours > 0)
        .unwrap_or(DEFAULT_ASK_HOURS);
    let systemic: Vec<String> = meta
        .get("systemic_classes")
        .and_then(|value| serde_json::from_value(value.clone()).ok())
        .unwrap_or_else(|| vec![DEFAULT_SYSTEMIC_CLASS.to_owned()]);
    CoachPolicy {
        window: Duration::hours(hours),
        floor,
        systemic,
        ask_wait: Duration::hours(ask_hours),
        kata: kata_pin_of(&meta),
    }
}

/// Whether a remedy's effect refused because the interruption or the card cannot carry it —
/// the refusals that route the run to the human ask instead of failing inside the effect
/// (#1645). Any other failure is a real defect and propagates.
fn remedy_cannot_apply(error: &ActionError) -> bool {
    matches!(
        error.code,
        "coach.no_run"
            | "coach.no_process"
            | "coach.no_active_lane"
            | "coach.no_waiting_lane"
            // An earlier ask holds the card: a retry waits for the same answer (#4593).
            | "coach_ask_pending"
            | "coach_blocked"
            | ANSWERED_NO
            | RERUN_NEEDS_PERSON
            // The version that was judged is no longer the published one.
            | "process.not_published"
            | crate::board::matrix::MOVE_REFUSED
    )
}

/// A human gate for the interruption: the escalation and the low-confidence ask share one shape.
async fn open_gate_tx(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    gate: &str,
    card_id: Uuid,
    project_id: Uuid,
    meta: Value,
) -> Result<Uuid, ActionError> {
    let mut approval = store::approval::NewApproval::new(gate, "human_approval");
    approval.card_id = Some(card_id);
    approval.project_id = Some(project_id);
    approval.requested_by = if ctx.actor_kind == "user" {
        Some(ctx.actor_id)
    } else {
        None
    };
    approval.meta = meta;
    store::approval::insert_approval_tx(&mut *conn, ctx.tenant, &approval)
        .await
        .map(|approval| approval.id)
        .map_err(|error| store_failure("coach: open the human gate", error))
}

/// Why only the owner may decide an ask about a run that may call this action; `None` when the
/// action is a listed harmless read or listed internal work.
fn owner_reason(action: &str) -> Option<String> {
    let Some(spec) = registry().get(action) else {
        return Some(format!("the engine does not know what `{action}` does"));
    };
    let kind = match spec.effect {
        Effect::Read if INTERNAL_READS.contains(&action) => return None,
        Effect::Read => return Some(format!("`{action}` is not listed as a harmless read")),
        Effect::Write if INTERNAL_WRITES.contains(&action) => return None,
        Effect::Write => return Some(format!("`{action}` is not listed as internal work")),
        Effect::Publish => "publishes",
        Effect::Send => "contacts someone outside",
        Effect::Spend => "spends money",
        Effect::Destructive => "deletes or stops something",
    };
    Some(format!("`{action}` {kind}"))
}

/// Why a step that moves a card is the owner's, or `None` when the move starts nothing.
///
/// Only the seeded shape can be read beforehand: the run's own card, to a lane named by its kind.
/// The interruption that a waiting or overfull lane raises is not counted. It is the coach's own
/// work, and a question that comes out of it goes through this same check.
async fn move_reason_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card: &store::card::CardRecord,
    template: &Value,
) -> Result<Option<String>, ActionError> {
    let text = |member: &str| template.get(member).and_then(Value::as_str);
    let known_members = template.as_object().is_some_and(|members| {
        members
            .keys()
            .all(|member| matches!(member.as_str(), "id" | "list_id" | "_version"))
    });
    let lane = text("list_id")
        .and_then(|raw| raw.strip_prefix("{{board.lists."))
        .and_then(|raw| raw.strip_suffix("}}"))
        .and_then(|kind| kind.parse::<ListKind>().ok());
    match lane {
        Some(lane) if known_members && text("id") == Some("{{card.id}}") => {
            crate::board::delivery::started_by_move_tx(conn, tenant, card, lane).await
        }
        _ => Ok(Some(
            "`cards.move` names a card or a lane that is not known beforehand".to_owned(),
        )),
    }
}

/// Why the owner must decide this interruption's ask, or `None` when an agent may.
///
/// The answer releases the card for its next run, so what that run may do is what the answer may
/// set in motion. A run starts by process key, so the published version is read, not the one that
/// failed. Anything that cannot be read is the owner's: no failed run, no published process, or a
/// process [`process_reason_tx`] cannot classify.
async fn owner_only_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    interruption: &store::coach::CoachInterruption,
) -> Result<Option<String>, ActionError> {
    let unknown = |what: &str| Ok(Some(what.to_owned()));
    if store::coach::standing_no_tx(&mut *conn, tenant, interruption.interrupted_card_id)
        .await
        .map_err(|error| store_failure("coach: read the card's answers", error))?
    {
        return unknown("a person answered an earlier question about this card with no");
    }
    if store::coach::is_blocked_tx(&mut *conn, tenant, interruption.interrupted_card_id)
        .await
        .map_err(|error| store_failure("coach: read the card's block", error))?
    {
        return unknown("the coach blocks this card, and only a person lifts that");
    }
    let Some(run_id) = interruption.failed_run_id else {
        return unknown("no failed run says what the card would do next");
    };
    let Some(process_key) = store::run::process_key_of_run_tx(&mut *conn, tenant, run_id)
        .await
        .map_err(|error| store_failure("coach: read the failed run's process", error))?
    else {
        return unknown("the failed run names no process");
    };
    let Some(process) = store::process::published_by_key_tx(&mut *conn, tenant, &process_key)
        .await
        .map_err(|error| store_failure("coach: read the published process", error))?
    else {
        return unknown("the failed process has no published version");
    };
    let Some(card) =
        store::card::get_card_record_tx(&mut *conn, tenant, interruption.interrupted_card_id)
            .await
            .map_err(|error| store_failure("coach: read the interrupted card", error))?
    else {
        return unknown("the interrupted card cannot be read");
    };
    if let Some(reason) = intake_reason_tx(&mut *conn, tenant, &card).await? {
        return Ok(Some(reason));
    }
    process_reason_tx(&mut *conn, tenant, &card, &process).await
}

/// Why a pull of the board is a person's to set off for this card, or `None` when the card does
/// not wait in intake.
///
/// The pull runs later and hands the card to whatever its type or its job binding names by then,
/// so nothing can be judged beforehand.
async fn intake_reason_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card: &store::card::CardRecord,
) -> Result<Option<String>, ActionError> {
    let lane = store::list::get_list_tx(&mut *conn, tenant, card.card.list_id)
        .await
        .map_err(|error| store_failure("coach: read the card's lane", error))?
        .ok_or_else(|| ActionError::resource_not_found("list"))?;
    Ok((lane.kind == ListKind::Intake).then(|| {
        "the card waits in intake, and the board's pull starts work on it that is not known \
         beforehand"
            .to_owned()
    }))
}

/// Why a run of this process on this card is a person's to start, or `None` when every step only
/// does listed harmless reads or listed internal work.
///
/// A step without an action, a step that starts another process and an unknown executor cannot be
/// classified, so they are a person's too.
async fn process_reason_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card: &store::card::CardRecord,
    process: &store::process::ProcessRecord,
) -> Result<Option<String>, ActionError> {
    let unknown = |what: &str| Ok(Some(what.to_owned()));
    let executor = crate::process::runs::resolve_start_context(
        &mut *conn,
        tenant,
        card.card.card_type_id,
        process,
    )
    .await?
    .capability_agent_id();
    let steps = store::process::list_steps_tx(&mut *conn, tenant, process.id)
        .await
        .map_err(|error| store_failure("coach: read the process's steps", error))?;
    if steps.is_empty() {
        return unknown("the process has no readable steps");
    }
    for step in steps {
        let action = step
            .action
            .as_deref()
            .map(str::trim)
            .filter(|action| !action.is_empty());
        let reason = match (step.kind.as_str(), action) {
            // A wait step calls its action on every poll. A gate calls none and publishing
            // refuses one; if a row carries one anyway, it is judged like any other.
            ("computed" | "wait" | "gate", Some("cards.move")) => {
                move_reason_tx(&mut *conn, tenant, card, &step.input_template).await?
            }
            ("computed" | "wait" | "gate", Some(action)) => owner_reason(action),
            ("gate", None) => None,
            ("computed" | "wait", None) => {
                return unknown("a step of the process names no action");
            }
            ("agent", _) => {
                let Some(agent_id) = step.process_agent_id.or(executor) else {
                    return unknown("a step of the process names no agent");
                };
                match store::capability::get_agent_tx(&mut *conn, tenant, agent_id)
                    .await
                    .map_err(|error| store_failure("coach: read the step's agent", error))?
                {
                    Some(agent) => agent
                        .allowed_actions
                        .iter()
                        .find_map(|action| owner_reason(action)),
                    None => return unknown("the agent of the process cannot be read"),
                }
            }
            _ => return unknown("the process starts another process"),
        };
        if reason.is_some() {
            return Ok(reason);
        }
    }
    Ok(None)
}

/// Refuse a machine's answer to an ask that has become the owner's since it was opened.
///
/// A process can be published again, and an agent can be granted more actions, while the ask
/// waits. The refusal leaves the ask open: a person may answer it, and when nobody does its
/// expiry hands it to the owner.
async fn ensure_agent_may_answer_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
) -> Result<(), ActionError> {
    let asked = store::coach::asked_interruptions_tx(&mut *conn, tenant, approval_id)
        .await
        .map_err(|error| store_failure("coach: read what the ask is about", error))?;
    let mut reason = asked
        .is_empty()
        .then(|| "the ask names no interruption".to_owned());
    for interruption in &asked {
        if reason.is_none() {
            reason = owner_only_tx(&mut *conn, tenant, interruption).await?;
        }
    }
    match reason {
        None => Ok(()),
        Some(reason) => Err(ActionError::new(
            403,
            "human_only_gate",
            format!("only a person may answer this ask now: {reason}"),
        )),
    }
}

/// Whether this caller may answer the approval, when it is a question of the coach.
///
/// The card is locked before the approval, in the order in which an ask is opened and joined. A
/// model that works in a person's name does not answer for that person. What an ask may set in
/// motion can change while it waits, so a machine's answer is checked against today's process.
pub(crate) async fn ensure_may_answer_tx(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    approval_id: Uuid,
    as_person: bool,
) -> Result<(), ActionError> {
    let Some(record) = store::approval::get_approval_tx(&mut *conn, ctx.tenant, approval_id)
        .await
        .map_err(|error| store_failure("coach: read the approval", error))?
        .filter(|record| store::coach::is_ask_gate(&record.approval.gate))
    else {
        return Ok(());
    };
    if as_person && answer::is_by_model(ctx) {
        return Err(ActionError::new(
            403,
            "human_only_gate",
            "a person answers this question of the coach in their own name",
        ));
    }
    if let Some(card_id) = record.approval.card_id {
        store::card::lock_card_tx(&mut *conn, ctx.tenant, card_id)
            .await
            .map_err(|error| store_failure("coach: lock the card", error))?;
    }
    if !as_person && record.approval.gate == ASK_GATE {
        ensure_agent_may_answer_tx(conn, ctx.tenant, approval_id).await?;
    }
    Ok(())
}

/// The approval an ask waits on.
struct Ask {
    approval_id: Uuid,
    gate: String,
    /// True when the card already had this approval open.
    joined: bool,
}

/// Why the coach asks.
struct AskReason<'a> {
    /// The coach's own reason, in the question's words.
    why: &'a str,
    /// Why the remedy this ask replaces was a person's to decide, when it was.
    owner_only: Option<String>,
}

/// Open the one approval that carries this interruption's question, or join the one already open
/// on the card.
///
/// The card row is locked first, so two interruptions cannot both find no open ask. A question
/// for the owner never joins an ask an agent may answer; the reverse is safe.
async fn open_or_join_ask_tx(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    interruption: &store::coach::CoachInterruption,
    card: &store::card::CardRecord,
    project_id: Uuid,
    reason: AskReason<'_>,
    wait: Duration,
) -> Result<Ask, ActionError> {
    let why = reason.why;
    let owner_only = match reason.owner_only {
        Some(reason) => Some(reason),
        None => owner_only_tx(&mut *conn, ctx.tenant, interruption).await?,
    };
    let class = interruption.triage_class.as_deref().unwrap_or("untriaged");
    // Whoever asked may not answer. The remedy step runs as a service, so the agent that triaged
    // asked too; a joined question keeps its own askers beside the first one's.
    let asked_by: Vec<Uuid> = (ctx.actor_kind == "user")
        .then_some(ctx.actor_id)
        .into_iter()
        .chain(interruption.triaged_by())
        .collect();
    let asked_for = answer::asked_for_tx(&mut *conn, ctx.tenant, interruption, card).await?;
    let mut meta = json!({
        "asked_by": asked_by,
        "asked_for": asked_for,
        "interruption_id": interruption.id,
        "signature": interruption.signature,
        "triage_class": class,
        "confidence": interruption.confidence.map(|value| value.to_string()),
        "narrative": interruption.narrative,
        "why": why,
    });
    let open = store::coach::pending_ask_for_update_tx(
        &mut *conn,
        ctx.tenant,
        interruption.interrupted_card_id,
    )
    .await
    .map_err(|error| store_failure("coach.remedy: read the card's open ask", error))?;
    if let Some((approval_id, gate)) = open
        && (owner_only.is_none() || gate == ASK_OWNER_GATE)
    {
        store::coach::append_ask_meta_tx(&mut *conn, ctx.tenant, approval_id, "joined", &meta)
            .await
            .map_err(|error| store_failure("coach.remedy: join the open ask", error))?;
        return Ok(Ask {
            approval_id,
            gate,
            joined: true,
        });
    }
    meta["requires_answer"] = json!(true);
    meta["owner_only"] = json!(owner_only);
    meta["description"] = json!(answer::question(interruption, &card.name, why, &asked_for));
    let gate = if owner_only.is_some() {
        ASK_OWNER_GATE
    } else {
        ASK_GATE
    };
    let mut approval = store::approval::NewApproval::new(gate, "human_approval");
    approval.card_id = Some(interruption.interrupted_card_id);
    approval.project_id = Some(project_id);
    approval.requested_by = asked_by.first().copied();
    approval.expires_at = (gate == ASK_GATE).then(|| Utc::now() + wait);
    approval.meta = meta;
    let approval = store::approval::insert_approval_tx(&mut *conn, ctx.tenant, &approval)
        .await
        .map_err(|error| store_failure("coach.remedy: open the ask", error))?;
    Ok(Ask {
        approval_id: approval.id,
        gate: gate.to_owned(),
        joined: false,
    })
}

/// The project behind an interrupted card: the kata's project (a kata is a project type).
async fn project_of_card_tx(
    conn: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    card_id: Uuid,
) -> Result<Uuid, ActionError> {
    let card = store::card::get_card_record_tx(&mut *conn, tenant, card_id)
        .await
        .map_err(|error| store_failure("coach: read the interrupted card", error))?
        .ok_or_else(|| ActionError::resource_not_found("card"))?;
    let board = store::board::get_board_tx(&mut *conn, tenant, card.card.board_id)
        .await
        .map_err(|error| store_failure("coach: read the card's board", error))?
        .ok_or_else(|| ActionError::resource_not_found("board"))?;
    Ok(board.project_id)
}

/// The refusal of a remedy that would start a process only a person may start again.
fn rerun_needs_person(work: &str, reason: &str) -> ActionError {
    ActionError::new(
        409,
        RERUN_NEEDS_PERSON,
        format!("a person decides whether `{work}` runs again: {reason}"),
    )
}

/// Start a ROOT process run on the interrupted card, in the remedy's transaction.
///
/// The run names the version, not the key, so the version that was judged is the one that starts;
/// a version that is no longer published is refused by the start itself.
async fn start_process_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    card_id: Uuid,
    process_id: Uuid,
    inputs: Value,
    job: Option<(Uuid, String)>,
) -> Result<String, ActionError> {
    let (job_binding_id, release_hash) = job.unzip();
    // A model-calling run declares its spend ceiling before it may start (D45). The coach's
    // machine-owned runs are one bounded turn each; the ceiling is explicit here rather than
    // inherited from a job release the coach does not have.
    let mut inputs = inputs;
    if inputs.get("limits").is_none() {
        inputs["limits"] = json!({ "cost_budget_usd": 1.0 });
    }
    let started = crate::process::runs::process_runs_start(
        &mut *tx,
        ctx.clone(),
        ProcessRunStartIn {
            card_id,
            process_id: Some(process_id),
            process_key: None,
            inputs,
            parent_run_id: None,
            step_id: None,
            workflow_step_id: None,
            job_binding_id,
            release_hash,
        },
    )
    .await?;
    Ok(started.value.id)
}

/// Move one card through the registered `cards.move` handler, in this transaction.
///
/// The handler is the action's own body: it applies the precondition, the project-type matrix,
/// the position arithmetic and the `card.moved` event exactly as a person's move does. The
/// coach passes the version it just read as the precondition.
async fn move_card_action_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    card_id: Uuid,
    list_id: Uuid,
    version: u64,
) -> Result<(), ActionError> {
    let spec = crate::registry::registry()
        .get("cards.move")
        .ok_or_else(ActionError::internal)?;
    let HandlerRef::Internal(handler) = spec.handler else {
        return Err(ActionError::internal());
    };
    let mut move_ctx = ctx.clone();
    move_ctx.version = i64::try_from(version).ok();
    handler(
        &mut *tx,
        move_ctx,
        json!({ "id": card_id, "list_id": list_id, "internal_coach": true }),
    )
    .await
    .map(|_| ())
}

/// Apply one remedy's effect and return the document recorded on the remedy row.
///
/// Every effect is a real mutation through an existing surface — a process run, a job, or the
/// `cards.move` handler — not a marker. `note` is the one class that changes nothing: its
/// contract is to record the diagnosis and not act on a third party's behalf.
async fn apply_effect_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    interruption: &store::coach::CoachInterruption,
    remedy_class: &str,
    reason: AskReason<'_>,
    ask_wait: Duration,
) -> Result<Value, ActionError> {
    if remedy_class == "note" {
        return Ok(json!({ "kind": "note" }));
    }
    let card =
        store::card::get_card_record_tx(&mut *tx, ctx.tenant, interruption.interrupted_card_id)
            .await
            .map_err(|error| store_failure("coach.remedy: read the interrupted card", error))?
            .ok_or_else(|| ActionError::resource_not_found("card"))?;
    let board = store::board::get_board_tx(&mut *tx, ctx.tenant, card.card.board_id)
        .await
        .map_err(|error| store_failure("coach.remedy: read the board", error))?
        .ok_or_else(|| ActionError::resource_not_found("board"))?;
    // Naming a remedy is not a person starting the card, so a hold refuses these for everyone.
    if matches!(remedy_class, "retry" | "repull" | "move") {
        crate::process::runs::ensure_coach_admits_tx(
            &mut *tx,
            ctx.tenant,
            card.card.id,
            ctx.action,
        )
        .await?;
    }
    match remedy_class {
        // The rerun guard is `process_runs.start`'s own `uq_run_live`: a retry while another
        // execution is live is refused, and the remedy is not written.
        "retry" => {
            // §6.2 flow inputs carry no run; there is nothing to rerun, and inventing one would
            // put a stranger's execution behind the remedy.
            let Some(failed_run_id) = interruption.failed_run_id else {
                return Err(ActionError::new(
                    409,
                    "coach.no_run",
                    "a flow interruption has no failed run to retry",
                ));
            };
            let failed = store::run::get_run_detail_tx(&mut *tx, ctx.tenant, failed_run_id)
                .await
                .map_err(|error| store_failure("coach.remedy: read the failed run", error))?
                .ok_or_else(|| ActionError::resource_not_found("run"))?;
            let process_key =
                store::run::process_key_of_run_tx(&mut *tx, ctx.tenant, failed_run_id)
                    .await
                    .map_err(|error| {
                        store_failure("coach.remedy: read the failed run's process", error)
                    })?
                    .ok_or_else(|| {
                        ActionError::new(
                            409,
                            "coach.no_process",
                            "the failed run has no published process to rerun",
                        )
                    })?;
            let process = store::process::published_by_key_tx(&mut *tx, ctx.tenant, &process_key)
                .await
                .map_err(|error| store_failure("coach.remedy: read the published process", error))?
                .ok_or_else(|| rerun_needs_person(&process_key, "it has no published version"))?;
            if let Some(reason) = process_reason_tx(&mut *tx, ctx.tenant, &card, &process).await? {
                return Err(rerun_needs_person(&process_key, &reason));
            }
            let run_id =
                start_process_tx(&mut *tx, ctx, card.card.id, process.id, failed.inputs, None)
                    .await?;
            Ok(json!({
                "kind": "retry",
                "run_id": run_id,
                "process_key": process_key,
            }))
        }
        "repull" => {
            if let Some(reason) = intake_reason_tx(&mut *tx, ctx.tenant, &card).await? {
                return Err(rerun_needs_person(&card.name, &reason));
            }
            let job = store::jobs::enqueue_tx(
                &mut *tx,
                ctx.tenant,
                WIP_PULL_KIND,
                &format!("{WIP_PULL_KIND}:{}", board.id),
                json!({ "board_id": board.id }),
                None,
                3,
            )
            .await
            .map_err(|error| store_failure("coach.remedy: queue the re-pull", error))?;
            Ok(json!({
                "kind": "repull",
                "board_id": board.id,
                "job_id": job.map(|id| id.to_string()),
            }))
        }
        "move" => {
            let active =
                store::list::list_of_kind_tx(&mut *tx, ctx.tenant, board.id, ListKind::Active)
                    .await
                    .map_err(|error| store_failure("coach.remedy: read the active lane", error))?
                    .ok_or_else(|| {
                        ActionError::new(
                            409,
                            "coach.no_active_lane",
                            "the board has no active lane to move the card to",
                        )
                    })?;
            let before = store::run::live_run_for_card_tx(&mut *tx, ctx.tenant, card.card.id)
                .await
                .map_err(|error| store_failure("coach.remedy: read the card's live run", error))?
                .map(|run| run.id);
            move_card_action_tx(
                &mut *tx,
                ctx,
                card.card.id,
                active.list.id,
                card.card.version.get(),
            )
            .await?;
            // The lane may have started the card type's own process: that is a rerun too, and the
            // started run names the version to judge. A refusal rolls the move and the run back.
            let started = store::run::live_run_for_card_tx(&mut *tx, ctx.tenant, card.card.id)
                .await
                .map_err(|error| store_failure("coach.remedy: read the started run", error))?
                .map(|run| run.id)
                .filter(|run| Some(*run) != before);
            if let Some(run_id) = started {
                let process_id = store::run::get_run_detail_tx(&mut *tx, ctx.tenant, run_id)
                    .await
                    .map_err(|error| store_failure("coach.remedy: read the started run", error))?
                    .and_then(|run| run.process_id);
                let process = match process_id {
                    Some(id) => store::process::get_process_tx(&mut *tx, ctx.tenant, id)
                        .await
                        .map_err(|error| {
                            store_failure("coach.remedy: read the started process", error)
                        })?,
                    None => None,
                };
                let Some(process) = process else {
                    return Err(rerun_needs_person(
                        &card.name,
                        "the move starts a run that names no process",
                    ));
                };
                if let Some(reason) =
                    process_reason_tx(&mut *tx, ctx.tenant, &card, &process).await?
                {
                    return Err(rerun_needs_person(&process.key, &reason));
                }
            }
            Ok(json!({
                "kind": "move",
                "card_id": card.card.id,
                "list_id": active.list.id,
            }))
        }
        "block" => {
            let waiting =
                store::list::list_of_kind_tx(&mut *tx, ctx.tenant, board.id, ListKind::Waiting)
                    .await
                    .map_err(|error| store_failure("coach.remedy: read the waiting lane", error))?
                    .ok_or_else(|| {
                        ActionError::new(
                            409,
                            "coach.no_waiting_lane",
                            "the board has no waiting lane to block the card in",
                        )
                    })?;
            move_card_action_tx(
                &mut *tx,
                ctx,
                card.card.id,
                waiting.list.id,
                card.card.version.get(),
            )
            .await?;
            Ok(json!({
                "kind": "block",
                "card_id": card.card.id,
                "list_id": waiting.list.id,
            }))
        }
        "ask" => {
            let ask = open_or_join_ask_tx(
                &mut *tx,
                ctx,
                interruption,
                &card,
                board.project_id,
                reason,
                ask_wait,
            )
            .await?;
            store::coach::set_approval_tx(&mut *tx, ctx.tenant, interruption.id, ask.approval_id)
                .await
                .map_err(|error| store_failure("coach.remedy: record the ask gate", error))?;
            Ok(json!({
                "kind": "ask",
                "approval_id": ask.approval_id,
                "gate": ask.gate,
                "joined": ask.joined,
            }))
        }
        other => {
            // The caller validated the closed set; a value outside it here is a build defect.
            tracing::error!(remedy_class = other, "coach.remedy: unknown remedy class");
            Err(ActionError::internal())
        }
    }
}

async fn emit(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    event_type: &str,
    interruption_id: Uuid,
    payload: Value,
) -> Result<(), ActionError> {
    store::outbox::append_occurrence(
        &mut *conn,
        ctx.tenant,
        &store::NewEvent {
            topic: format!("coach_interruption:{interruption_id}"),
            event_type: event_type.to_owned(),
            aggregate_type: "coach_interruption".to_owned(),
            aggregate_id: interruption_id,
            payload,
            correlation_id: None,
            causation_id: None,
        },
    )
    .await
    .map(|_| ())
    .map_err(|error| store_failure("coach: append the event", error))
}

fn view(interruption: &store::coach::CoachInterruption) -> InterruptionOut {
    InterruptionOut {
        id: interruption.id.to_string(),
        coach_card_id: interruption.coach_card_id.to_string(),
        interrupted_card_id: interruption.interrupted_card_id.to_string(),
        signature: interruption.signature.clone(),
        triage_class: interruption.triage_class.clone(),
        confidence: interruption
            .confidence
            .map(|value| value.to_string().parse().unwrap_or(0.0)),
        narrative: interruption.narrative.clone(),
        state: interruption.state.clone(),
        approval_id: interruption.approval_id.map(|id| id.to_string()),
        override_reason: None,
        kata_candidate_id: interruption.kata_candidate_id.map(|id| id.to_string()),
    }
}

/// The interruption view with the card's Definition-of-Done override reason, when one is
/// recorded. SPEC_V2 §5.4: the coach reads the reason the approval recorded.
async fn view_with_reason(
    tx: &mut PgConnection,
    tenant: TenantId,
    interruption: &store::coach::CoachInterruption,
) -> Result<InterruptionOut, ActionError> {
    let mut out = view(interruption);
    out.override_reason = store::approval::approved_card_gate_meta_tx(
        &mut *tx,
        tenant,
        interruption.interrupted_card_id,
        crate::board::CARD_DONE_GATE,
    )
    .await
    .map_err(|error| {
        tracing::error!(
            %error,
            interruption = %interruption.id,
            "read the Definition-of-Done gate"
        );
        ActionError::internal()
    })?
    .and_then(|meta| {
        meta.get("evidence_waiver")
            .and_then(Value::as_str)
            .map(str::to_owned)
    });
    Ok(out)
}

// ── coach.list ──────────────────────────────────────────────────────────────────────────

/// One page of the coach queue: the tenant's interruptions, newest first.
#[crate::action(
    name = "coach.list",
    version = 1,
    kind = "internal",
    scopes = ["coach:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn coach_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CoachListIn,
) -> Result<Page<QueueItemOut>, ActionError> {
    if let Some(state) = input
        .state
        .as_deref()
        .filter(|state| !store::coach::INTERRUPTION_STATES.contains(state))
    {
        return Err(invalid(
            "state",
            "invalid_value",
            format!(
                "{state:?} is not one of {}",
                store::coach::INTERRUPTION_STATES.join(", ")
            ),
        ));
    }
    let limit = store::actions::clamp_limit(input.page.limit);
    let cursor = match input.page.cursor.as_deref() {
        None => None,
        Some(raw) => Some(store::actions::decode_time_cursor(raw).ok_or_else(|| {
            invalid(
                "cursor",
                "invalid_cursor",
                "not a cursor this service issued",
            )
        })?),
    };
    let mut rows = store::coach::queue_tx(
        &mut *tx,
        ctx.tenant,
        input.state.as_deref(),
        cursor,
        limit + 1,
    )
    .await
    .map_err(|error| store_failure("coach.list: read the queue", error))?;
    let next_cursor = if rows.len() as i64 > limit {
        rows.pop();
        rows.last()
            .map(|row| store::actions::encode_time_cursor(row.created_at, row.id))
    } else {
        None
    };
    let ids: Vec<Uuid> = rows.iter().map(|row| row.id).collect();
    let mut remedies = if ids.is_empty() {
        Vec::new()
    } else {
        store::coach::list_remedies_tx(&mut *tx, ctx.tenant, &ids)
            .await
            .map_err(|error| store_failure("coach.list: read the remedies", error))?
    };
    let items = rows
        .iter()
        .map(|interruption| {
            let remedy = remedies
                .iter()
                .position(|row| row.interruption_id == interruption.id)
                .map(|index| {
                    let row = remedies.swap_remove(index);
                    QueueRemedyOut {
                        id: row.id.to_string(),
                        remedy_class: row.remedy_class,
                        detail: row.detail,
                        created_at: row.created_at,
                    }
                });
            QueueItemOut {
                interruption: view(interruption),
                window_ends_at: interruption.window_ends_at,
                escalated_at: interruption.escalated_at,
                created_at: interruption.created_at,
                remedy,
            }
        })
        .collect();
    Ok(Page { items, next_cursor })
}

// ── coach.interrupt ──────────────────────────────────────────────────────────────────────

/// Admit one interruption: one coach card, one interruption row, one coach run.
///
/// A repeat signature inside the window **escalates** instead: no second card, no second run.
/// The check runs inside this transaction, before any card write, so a redelivery reaches the
/// same answer.
#[crate::action(
    name = "coach.interrupt",
    version = 1,
    kind = "internal",
    scopes = ["cards:write", "processes:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn coach_interrupt(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CoachInterruptIn,
) -> Result<HandlerOutput<CoachInterruptOut>, ActionError> {
    // §6.2 names four flow inputs that are not run failures. Exactly one cause is named: a
    // failed run, or one flow trigger carrying its own card and its own repeat key.
    let (failed_run_id, flow_trigger) = match (input.run_id, input.trigger_kind.as_deref()) {
        (Some(run_id), None) => (Some(run_id), None),
        (None, Some(kind)) if FLOW_TRIGGER_KINDS.contains(&kind) => (None, Some(kind.to_owned())),
        (None, Some(kind)) => {
            return Err(ActionError::new(
                400,
                "coach.trigger_unknown",
                format!("{kind:?} is not a §6.2 flow input"),
            ));
        }
        (None, None) => {
            return Err(ActionError::new(
                400,
                "coach.no_cause",
                "an interruption names a failed run or a flow trigger",
            ));
        }
        (Some(_), Some(_)) => {
            return Err(ActionError::new(
                400,
                "coach.two_causes",
                "an interruption names a failed run or one flow trigger, never both",
            ));
        }
    };
    let trigger_kind = flow_trigger
        .clone()
        .unwrap_or_else(|| "failed_run".to_owned());

    let (interrupted_card_id, error_class, process_key, failing_step) = match failed_run_id {
        Some(run_id) => {
            let run = store::run::get_run_tx(&mut *tx, ctx.tenant, run_id)
                .await
                .map_err(|error| store_failure("coach.interrupt: read the run", error))?
                .ok_or_else(|| ActionError::resource_not_found("run"))?;
            // v1-p6-5 (COACH.6): every failing terminal state is coachable, not only `failed`.
            // A timed-out run is stored `failed` with `error_class = 'timeout'`; an interrupted
            // run is stored `cancelled`. Both are terminal failures a person must see, so both
            // open an interruption. `succeeded` is the only terminal state that does not.
            if !matches!(run.status, RunStatus::Failed | RunStatus::Cancelled) {
                return Err(ActionError::new(
                    409,
                    "coach.run_not_failed",
                    "only a failing terminal run has an interruption to coach",
                ));
            }
            let Some(card_id) = run.card_id else {
                return Err(ActionError::new(
                    409,
                    "coach.no_card",
                    "a project-scoped run has no card to coach",
                ));
            };
            let process_key = store::run::process_key_of_run_tx(&mut *tx, ctx.tenant, run_id)
                .await
                .map_err(|error| {
                    store_failure("coach.interrupt: read the failed run's process", error)
                })?;
            let failing_step = store::coach::failing_step_position_tx(&mut *tx, ctx.tenant, run_id)
                .await
                .map_err(|error| store_failure("coach.interrupt: read the failing step", error))?;
            (
                card_id,
                run.error_class
                    .clone()
                    .unwrap_or_else(|| "unknown".to_owned()),
                process_key,
                failing_step,
            )
        }
        None => {
            let card_id = input.card_id.ok_or_else(|| {
                ActionError::new(
                    400,
                    "coach.no_card",
                    "a flow interruption names the card it is about",
                )
            })?;
            (card_id, trigger_kind.clone(), None, None)
        }
    };
    // P3: a coach card is terminal for the interruption path. The enqueue boundary refuses
    // this too; the handler refuses again so an already-queued job cannot open a second card.
    if store::coach::is_coach_card_tx(&mut *tx, ctx.tenant, interrupted_card_id)
        .await
        .map_err(|error| store_failure("coach.interrupt: read the card type", error))?
    {
        return Err(ActionError::new(
            409,
            "coach.about_a_coach",
            "a coach card's failure never opens another coach card",
        ));
    }
    let card = store::card::get_card_record_tx(&mut *tx, ctx.tenant, interrupted_card_id)
        .await
        .map_err(|error| store_failure("coach.interrupt: read the card", error))?
        .ok_or_else(|| ActionError::resource_not_found("card"))?;
    let board = store::board::get_board_tx(&mut *tx, ctx.tenant, card.card.board_id)
        .await
        .map_err(|error| store_failure("coach.interrupt: read the board", error))?
        .ok_or_else(|| ActionError::resource_not_found("board"))?;

    // There is deliberately no per-card breadth cap: §6.2 makes every interruption exactly one
    // coach card, and the (card_id, signature) window below is the recursion guard — a repeat
    // inside the window escalates to a person, and a marker never opens a second coach card.
    // A distinct signature is always admitted (v1-p6-4).

    let (signature, signature_parts) = match failed_run_id {
        Some(_) => (
            format!(
                "{error_class}|{}|{}",
                process_key.as_deref().unwrap_or("-"),
                failing_step
                    .map(|position| position.to_string())
                    .unwrap_or_else(|| "-".to_owned())
            ),
            json!({
                "error_class": error_class,
                "process_key": process_key,
                "step_position": failing_step,
            }),
        ),
        None => {
            let supplied = input
                .signature
                .as_deref()
                .map(str::trim)
                .unwrap_or_default();
            if supplied.is_empty() {
                return Err(ActionError::new(
                    400,
                    "coach.no_signature",
                    "a flow interruption carries its own repeat key",
                ));
            }
            (
                supplied.to_owned(),
                json!({ "trigger_kind": trigger_kind.clone(), "supplied": supplied }),
            )
        }
    };

    let policy = policy_tx(&mut *tx, ctx.tenant).await;
    let now = Utc::now();
    // A window that has passed closes first: the partial unique index is immutable, so this is
    // what makes a post-window repeat a new interruption instead of a second card.
    store::coach::close_expired_tx(&mut *tx, ctx.tenant, interrupted_card_id, &signature, now)
        .await
        .map_err(|error| store_failure("coach.interrupt: close the expired window", error))?;

    if let Some(open) =
        store::coach::open_interruption_tx(&mut *tx, ctx.tenant, interrupted_card_id, &signature)
            .await
            .map_err(|error| store_failure("coach.interrupt: read the open interruption", error))?
    {
        return escalate_open_tx(
            tx,
            &ctx,
            open,
            interrupted_card_id,
            board.project_id,
            &signature,
        )
        .await;
    }

    // The coach card: an ordinary card of type `coach`, in the interrupted card's lane, on its
    // board (decision Q1). Created through `cards.create` so the board's own rules apply.
    //
    // The card creation and the interruption insert share a savepoint (COACH.3): two concurrent
    // evaluations of the same signature both pass the open check above, and one loses the
    // `uq_coach_interruption_open` race. The savepoint lets the loser drop its own coach card
    // and take the winner's row as an escalation, never a rollback of the whole admission.
    sqlx::query("SAVEPOINT coach_admit")
        .execute(&mut *tx)
        .await
        .map_err(|error| store_failure("coach.interrupt: open the admission savepoint", error))?;
    let coach_card = crate::board::cards::cards_create(
        &mut *tx,
        ctx.clone(),
        CardCreateIn {
            board_id: card.card.board_id,
            list_id: card.card.list_id,
            name: format!("Coach: {}", card.name),
            description: None,
            card_type_code: store::coach::COACH_CARD_TYPE.to_owned(),
            due_at: None,
            start_at: None,
            parent_card_id: None,
            job_binding_id: None,
            feature_id: None,
            meta: Some(json!({ "interrupted_card_id": interrupted_card_id })),
            // The one caller allowed to create a coach card (SPEC_V2 §6.2): the interruption
            // that references it is inserted in the same transaction (v1-p6-6).
            internal_coach_card: true,
            internal_system_card: false,
            // A coach card is the interruption's own record, not architecture-governed work;
            // it carries no trace edge of its own (v1-w2c-6).
            trace_link: None,
        },
    )
    .await?
    .value;
    let coach_card_id = Uuid::parse_str(&coach_card.id).map_err(|error| {
        tracing::error!(%error, "coach.interrupt: the created card id is not a uuid");
        ActionError::internal()
    })?;

    let interruption = match store::coach::insert_interruption_tx(
        &mut *tx,
        ctx.tenant,
        &store::coach::NewInterruption {
            coach_card_id,
            interrupted_card_id,
            failed_run_id,
            trigger_kind: trigger_kind.clone(),
            signature: signature.clone(),
            signature_parts,
            window_ends_at: now + policy.window,
        },
    )
    .await
    {
        Ok(interruption) => {
            sqlx::query("RELEASE SAVEPOINT coach_admit")
                .execute(&mut *tx)
                .await
                .map_err(|error| {
                    store_failure("coach.interrupt: release the admission savepoint", error)
                })?;
            interruption
        }
        // COACH.3: a concurrent admission of this signature won the partial unique index. The
        // store reports the loser as the typed `Duplicate` (P1.3); undo our coach card, read the
        // winner's open row (committed under READ COMMITTED) and take the same escalation path a
        // sequential repeat takes. A typed non-created outcome, never an internal error.
        Err(store::coach::CoachStoreError::Duplicate { .. }) => {
            sqlx::query("ROLLBACK TO SAVEPOINT coach_admit")
                .execute(&mut *tx)
                .await
                .map_err(|error| {
                    store_failure("coach.interrupt: roll back the admission savepoint", error)
                })?;
            sqlx::query("RELEASE SAVEPOINT coach_admit")
                .execute(&mut *tx)
                .await
                .map_err(|error| {
                    store_failure("coach.interrupt: release the admission savepoint", error)
                })?;
            let open = store::coach::open_interruption_tx(
                &mut *tx,
                ctx.tenant,
                interrupted_card_id,
                &signature,
            )
            .await
            .map_err(|error| store_failure("coach.interrupt: re-read the won interruption", error))?
            .ok_or_else(|| {
                tracing::error!(
                    "coach.interrupt: the open-signature index fired but no row is visible"
                );
                ActionError::internal()
            })?;
            return escalate_open_tx(
                tx,
                &ctx,
                open,
                interrupted_card_id,
                board.project_id,
                &signature,
            )
            .await;
        }
        Err(other) => {
            return Err(store_failure(
                "coach.interrupt: insert the interruption",
                other,
            ));
        }
    };

    // The coach run, on the coach card. Its agent step triages; its computed step remedies.
    let started = crate::process::runs::process_runs_start(
        &mut *tx,
        ctx.clone(),
        ProcessRunStartIn {
            card_id: coach_card_id,
            process_id: None,
            process_key: Some(crate::board::pull::COACH_ERROR_PROCESS.to_owned()),
            inputs: json!({
                "interruption_id": interruption.id,
                // #1613: the triage run reads the INTERRUPTED card, never the coach card it runs
                // on. The card id and name travel as run inputs so the step-1 template can put
                // them in the agent's input; the agent cannot derive either from the coach card.
                "interrupted_card_id": interrupted_card_id,
                "interrupted_card_name": card.name.clone(),
                // One triage turn is the coach's whole spend; declare it, never inherit it.
                "limits": { "cost_budget_usd": 1.0 },
            }),
            parent_run_id: None,
            step_id: None,
            workflow_step_id: None,
            job_binding_id: None,
            release_hash: None,
        },
    )
    .await?;
    let coach_run_id = Some(started.value.id.clone());

    emit(
        &mut *tx,
        &ctx,
        "coach.interrupted",
        interruption.id,
        json!({
            "interruption_id": interruption.id,
            "coach_card_id": coach_card_id,
            "interrupted_card_id": interrupted_card_id,
            "failed_run_id": failed_run_id,
            "trigger_kind": trigger_kind,
            "signature": interruption.signature,
        }),
    )
    .await?;

    Ok(HandlerOutput::created(CoachInterruptOut {
        interruption_id: interruption.id.to_string(),
        coach_card_id: Some(coach_card_id.to_string()),
        coach_run_id,
        created: true,
        escalated: false,
        approval_id: None,
    }))
}

/// Escalate a repeat signature inside its window: raise the human gate, mark the interruption
/// escalated and emit, returning the typed non-created outcome.
///
/// Shared by a sequential repeat (the pre-insert open read) and by the concurrent admission that
/// lost `uq_coach_interruption_open` (COACH.3), so both reach the same answer.
async fn escalate_open_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    open: store::coach::CoachInterruption,
    interrupted_card_id: Uuid,
    project_id: Uuid,
    signature: &str,
) -> Result<HandlerOutput<CoachInterruptOut>, ActionError> {
    // P2: an already-escalated signature is not escalated twice and never gets a remedy.
    if open.state == "escalated" {
        return Ok(HandlerOutput::ok(CoachInterruptOut {
            interruption_id: open.id.to_string(),
            coach_card_id: Some(open.coach_card_id.to_string()),
            coach_run_id: None,
            created: false,
            escalated: true,
            approval_id: open.approval_id.map(|id| id.to_string()),
        }));
    }
    let approval_id = open_gate_tx(
        &mut *tx,
        ctx,
        ESCALATION_GATE,
        interrupted_card_id,
        project_id,
        json!({
            "interruption_id": open.id,
            "signature": signature,
            "reason": "the signature repeated inside its window",
        }),
    )
    .await?;
    let escalated =
        store::coach::mark_escalated_tx(&mut *tx, ctx.tenant, open.id, Some(approval_id))
            .await
            .map_err(|error| store_failure("coach.interrupt: escalate", error))?;
    emit(
        &mut *tx,
        ctx,
        "coach.escalated",
        escalated.id,
        json!({
            "interruption_id": escalated.id,
            "approval_id": approval_id,
            "signature": signature,
        }),
    )
    .await?;
    Ok(HandlerOutput::ok(CoachInterruptOut {
        interruption_id: escalated.id.to_string(),
        coach_card_id: Some(escalated.coach_card_id.to_string()),
        coach_run_id: None,
        created: false,
        escalated: true,
        approval_id: Some(approval_id.to_string()),
    }))
}

// ── the flow producers (§6.2 inputs that are not a failed run) ─────────────────────────────

/// Open an interruption from a §6.2 flow input, inside the caller's transaction.
///
/// The producer supplies its own repeat key; everything after it is the one admission path, so
/// the `(card_id, signature)` window, the escalation and one-card-per-interruption apply to a
/// flow exactly as they do to a failed run.
pub(crate) async fn open_flow_interruption_tx(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    card_id: Uuid,
    trigger_kind: &str,
    signature: &str,
) -> Result<HandlerOutput<CoachInterruptOut>, ActionError> {
    coach_interrupt(
        tx,
        ctx,
        CoachInterruptIn {
            run_id: None,
            card_id: Some(card_id),
            trigger_kind: Some(trigger_kind.to_owned()),
            signature: Some(signature.to_owned()),
        },
    )
    .await
}

/// Open an interruption from a §6.2 flow input, owning its transaction — the sweepers' shape.
///
/// A deadline sweep does not hold a handler context, so it reaches the same admission path the
/// way `err.card` does: through the registry, as a service actor. `signature` must already carry
/// the producer's own repeat key.
pub async fn open_flow_interruption(
    pool: &PgPool,
    app_key: &str,
    tenant: TenantId,
    card_id: Uuid,
    trigger_kind: &str,
    signature: &str,
) -> Result<(), ActionError> {
    let request = service_request(
        app_key,
        "coach.interrupt",
        json!({
            "card_id": card_id,
            "trigger_kind": trigger_kind,
            "signature": signature,
        }),
        format!("{trigger_kind}:{card_id}:{signature}"),
    );
    invoke(pool, registry(), tenant, request).await?;
    Ok(())
}

/// Hand an ask nobody answered to the owner, in the expiry sweep's transaction.
///
/// `false` when the expired gate is not an [`ASK_GATE`]; the caller then treats it as any other
/// gate timeout. The owner's gate opens before the sweep commits, so silence never releases the
/// card, and no new interruption is raised about the coach's own question.
pub async fn hand_expired_ask_to_owner_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
) -> Result<bool, ActionError> {
    let Some(expired) = store::approval::get_approval_tx(&mut *conn, tenant, approval_id)
        .await
        .map_err(|error| store_failure("coach: read the expired gate", error))?
    else {
        return Ok(false);
    };
    let Some(card_id) = expired
        .approval
        .card_id
        .filter(|_| expired.approval.gate == ASK_GATE)
    else {
        return Ok(false);
    };
    let open = store::coach::pending_ask_for_update_tx(&mut *conn, tenant, card_id)
        .await
        .map_err(|error| store_failure("coach: read the card's open ask", error))?;
    let owner_ask = if let Some((open_id, _)) = open {
        // The owner already has a question about this card: one approval carries both.
        store::coach::append_ask_meta_tx(&mut *conn, tenant, open_id, "joined", &expired.meta)
            .await
            .map_err(|error| store_failure("coach: join the owner's ask", error))?;
        open_id
    } else {
        let mut approval = store::approval::NewApproval::new(ASK_OWNER_GATE, "human_approval");
        approval.card_id = Some(card_id);
        approval.project_id = expired.approval.project_id;
        approval.requested_by = expired.requested_by;
        approval.meta = expired.meta;
        approval.meta["owner_only"] = json!("nobody answered the ask in time");
        approval.meta["unanswered_approval_id"] = json!(approval_id);
        store::approval::insert_approval_tx(&mut *conn, tenant, &approval)
            .await
            .map_err(|error| store_failure("coach: open the owner's ask", error))?
            .id
    };
    store::coach::move_ask_tx(&mut *conn, tenant, approval_id, owner_ask)
        .await
        .map_err(|error| store_failure("coach: point the interruptions at the owner", error))?;
    Ok(true)
}

/// Observe one flow input without endangering the mutation that produced it.
///
/// A move must never fail because the coach's substrate is unconfigured — a tenant that has not
/// published the coach process has nothing to triage with. The savepoint is what makes that
/// safe: a failed statement inside `coach.interrupt` would otherwise poison the caller's
/// transaction, so the observation rolls back to its own mark and the move stands.
async fn observe_flow(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    card_id: Uuid,
    trigger_kind: &str,
    signature: &str,
) -> bool {
    if let Err(error) = sqlx::query("SAVEPOINT coach_flow").execute(&mut *tx).await {
        tracing::error!(%error, "coach: open the flow savepoint");
        return false;
    }
    match open_flow_interruption_tx(tx, ctx.clone(), card_id, trigger_kind, signature).await {
        Ok(_) => {
            if let Err(error) = sqlx::query("RELEASE SAVEPOINT coach_flow")
                .execute(&mut *tx)
                .await
            {
                tracing::error!(%error, "coach: release the flow savepoint");
            }
            true
        }
        Err(error) => {
            if let Err(rollback) = sqlx::query("ROLLBACK TO SAVEPOINT coach_flow")
                .execute(&mut *tx)
                .await
            {
                tracing::error!(%rollback, "coach: roll back the flow savepoint");
            }
            tracing::warn!(
                %error,
                trigger_kind,
                %card_id,
                "coach: the flow interruption was not opened"
            );
            false
        }
    }
}

/// The §6.2 flow inputs a card move can raise.
///
/// A move that takes its destination past `wip_limit` is a breach; a card landing in a blocked
/// (`waiting`) lane is a board event. **One move yields at most one interruption** — a breach is
/// the more specific signal, so it pre-empts the blocked-lane event. A move inside one lane is a
/// reorder, not a flow event, and raises neither.
pub(crate) async fn flow_inputs_after_move(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    card_id: Uuid,
    from_kind: ListKind,
    to_kind: ListKind,
    wip_limit: Option<i32>,
    list_id: Uuid,
) {
    if let Some(limit) = wip_limit {
        let live =
            match store::card::count_live_cards_in_list_tx(&mut *tx, ctx.tenant, list_id).await {
                Ok(count) => count,
                Err(error) => {
                    tracing::error!(%error, %list_id, "coach: count the destination lane");
                    return;
                }
            };
        if live > i64::from(limit) {
            observe_flow(
                tx,
                &ctx,
                card_id,
                "wip_breach",
                &format!("wip_breach|list:{list_id}|limit:{limit}"),
            )
            .await;
            return;
        }
    }
    if to_kind == ListKind::Waiting && from_kind != ListKind::Waiting {
        observe_flow(
            tx,
            &ctx,
            card_id,
            "board_event",
            &format!("board_event|card.moved|to:{list_id}"),
        )
        .await;
    }
}

/// Whether the decision's policy hands it to a human: escalated, with `action = handover`.
///
/// CONTRACT §23: a handover parks, it does not fail. Any other outcome short of `accepted` is a
/// refusal (#4593).
fn handed_to_human(decision: &crate::decision_case::CaseDecision) -> bool {
    decision.outcome == Outcome::Escalated.as_str()
        && decision.action == FailAction::Handover.as_str()
}

// ── coach.triage ─────────────────────────────────────────────────────────────────────────

/// Record the closed-set triage and the model's diagnosis narrative.
#[crate::action(
    name = "coach.triage",
    version = 1,
    kind = "internal",
    scopes = ["runs:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn coach_triage(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CoachTriageIn,
) -> Result<HandlerOutput<InterruptionOut>, ActionError> {
    let provided_class = input.triage_class.trim();
    if !store::coach::TRIAGE_CLASSES.contains(&provided_class) {
        return Err(invalid(
            "triage_class",
            "invalid_value",
            format!(
                "{provided_class:?} is not one of {}",
                store::coach::TRIAGE_CLASSES.join(", ")
            ),
        ));
    }
    let narrative = input.narrative.trim();
    if narrative.is_empty() {
        return Err(invalid(
            "narrative",
            "required",
            "the triage owes the human a diagnosis",
        ));
    }
    let interruption =
        store::coach::get_interruption_tx(&mut *tx, ctx.tenant, input.interruption_id)
            .await
            .map_err(|error| store_failure("coach.triage: read the interruption", error))?
            .ok_or_else(|| ActionError::resource_not_found("coach interruption"))?;
    // SPEC_V2 §7.3: the triage class is a laya decision over the closed option set when the
    // tenant has an effective `coach.triage` policy; the caller/agent-supplied class is never
    // the decision (it is only accepted as a legacy input when no policy exists).
    let facts = json!({
        "signature": interruption.signature,
        "state": interruption.state,
        "narrative": narrative,
    });
    let (triage_class, confidence_value) = match crate::decision_case::decide(
        &mut *tx,
        &ctx,
        crate::decision_case::CaseInput {
            kind: "coach.triage",
            gate: None,
            question: "Which triage class fits this interruption?",
            facts: &facts,
            project_id: None,
            card_id: Some(interruption.coach_card_id),
            meta: Some(json!({"interruption_id": input.interruption_id})),
        },
    )
    .await?
    {
        Some(decision) => {
            let answer = decision.answer.trim().to_owned();
            let known = store::coach::TRIAGE_CLASSES.contains(&answer.as_str());
            // An escalated decision that names a class is recorded with its real confidence, and
            // `coach.remedy` derives the human ask from it (#4593). An outage names no class, so
            // there is nothing to record and it stays a refusal.
            let handed_over = known && handed_to_human(&decision);
            if !decision.accepted() && !handed_over {
                return Err(crate::decision_case::refusal("coach.triage", &decision));
            }
            if !known {
                return Err(ActionError::new(
                    503,
                    "gate_unavailable",
                    format!(
                        "the coach.triage decision answered {answer:?}, outside the closed triage set"
                    ),
                ));
            }
            let confidence = decision.confidence.unwrap_or(0.0);
            // The column keeps three decimals. Round an escalated confidence down, or 0.6998
            // would be stored as 0.700 and read as having met a 0.7 threshold.
            let confidence = if handed_over {
                (confidence * 1000.0).floor() / 1000.0
            } else {
                confidence
            };
            (answer, confidence)
        }
        None => {
            if !(0.0..=1.0).contains(&input.confidence) {
                return Err(invalid(
                    "confidence",
                    "out_of_range",
                    "confidence is a number between 0 and 1",
                ));
            }
            (provided_class.to_owned(), input.confidence)
        }
    };
    if !(0.0..=1.0).contains(&confidence_value) {
        return Err(invalid(
            "confidence",
            "out_of_range",
            "confidence is a number between 0 and 1",
        ));
    }
    let confidence = Decimal::try_from(confidence_value)
        .map_err(|error| store_failure("coach.triage: convert the confidence", error))?;
    let interruption = store::coach::record_triage_tx(
        &mut *tx,
        ctx.tenant,
        input.interruption_id,
        &triage_class,
        confidence,
        narrative,
    )
    .await
    .map_err(|error| match error {
        store::coach::CoachStoreError::AlreadySet { .. } => ActionError::new(
            409,
            "coach.already_triaged",
            "the interruption already carries its one triage",
        ),
        store::coach::CoachStoreError::NotFound(_) => {
            ActionError::resource_not_found("coach interruption")
        }
        other => store_failure("coach.triage: record", other),
    })?;
    // Whoever triaged is who asks when the remedy is an ask, and may not answer it (#4593).
    if matches!(ctx.actor_kind.as_str(), "agent" | "user") {
        store::coach::set_triaged_by_tx(&mut *tx, ctx.tenant, interruption.id, ctx.actor_id)
            .await
            .map_err(|error| store_failure("coach.triage: record the caller", error))?;
    }
    emit(
        &mut *tx,
        &ctx,
        "coach.triaged",
        interruption.id,
        json!({
            "interruption_id": interruption.id,
            "triage_class": interruption.triage_class,
            "confidence": confidence_value,
        }),
    )
    .await?;
    Ok(HandlerOutput::ok(
        view_with_reason(&mut *tx, ctx.tenant, &interruption).await?,
    ))
}

// ── coach.remedy ─────────────────────────────────────────────────────────────────────────

/// Apply the interruption's one remedy — then record it — and open exactly one kata for a
/// systemic class.
///
/// The remedy is derived from the triage class and the confidence floor when the caller does not
/// name one; the computed step never does. The class's effect runs through a real surface before
/// the row is written (`retry` → `process_runs.start`, `repull` → a `wip.pull` job, `move` /
/// `block` → `cards.move`, `ask` → the one approval with the question). A class the tenant policy marks
/// systemic opens one `kata.open` run and records it as the interruption's `kata_candidate_id`.
#[crate::action(
    name = "coach.remedy",
    version = 1,
    kind = "internal",
    scopes = ["runs:write", "processes:write", "approvals:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn coach_remedy(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CoachRemedyIn,
) -> Result<HandlerOutput<RemedyOut>, ActionError> {
    let interruption =
        store::coach::get_interruption_tx(&mut *tx, ctx.tenant, input.interruption_id)
            .await
            .map_err(|error| store_failure("coach.remedy: read the interruption", error))?
            .ok_or_else(|| ActionError::resource_not_found("coach interruption"))?;
    let Some(triage_class) = interruption.triage_class.clone() else {
        return Err(ActionError::new(
            409,
            "coach.not_triaged",
            "a remedy follows a triage; none has been recorded",
        ));
    };
    // P2.2: an escalated signature records no further remedy.
    if interruption.state == "escalated" {
        return Err(ActionError::new(
            409,
            "coach.escalated",
            "an escalated interruption stays blocked for its human",
        ));
    }
    // Only an open interruption has a remedy to apply; a closed one is history.
    if interruption.state != "open" {
        return Err(ActionError::new(
            409,
            "coach.not_open",
            "only an open interruption carries a remedy",
        ));
    }
    if store::coach::get_remedy_tx(&mut *tx, ctx.tenant, interruption.id)
        .await
        .map_err(|error| store_failure("coach.remedy: read the remedy", error))?
        .is_some()
    {
        return Err(ActionError::new(
            409,
            "coach.already_remedied",
            "the interruption already carries its one remedy",
        ));
    }

    let policy = policy_tx(&mut *tx, ctx.tenant).await;
    let confidence = interruption
        .confidence
        .map(|value| value.to_string().parse::<f64>().unwrap_or(0.0))
        .unwrap_or(0.0);
    let named_input = input.remedy_class.as_deref().map(str::trim);
    if let Some(remedy) = named_input
        && !store::coach::REMEDY_CLASSES.contains(&remedy)
    {
        return Err(invalid(
            "remedy_class",
            "invalid_value",
            format!(
                "{remedy:?} is not one of {}",
                store::coach::REMEDY_CLASSES.join(", ")
            ),
        ));
    }
    // SPEC_V2 §7.3: when an effective `coach.remedy` policy exists the remedy class is the
    // laya decision over the closed remedy set, never the caller/agent-supplied class.
    let remedy_facts = json!({
        "triage_class": triage_class,
        "confidence": confidence,
        "signature": interruption.signature,
    });
    // Below the floor there is nothing to decide: the coach asks a human. The floor is the
    // higher of the coach's own and the triage policy's threshold, so a triage its policy
    // escalated always reaches a person (#4593).
    let triage_threshold =
        store::ladder::effective_policy_tx(&mut *tx, ctx.tenant, "coach.triage", None)
            .await
            .map_err(|error| store_failure("coach.remedy: read the triage policy", error))?
            .and_then(|policy| policy.threshold());
    let floor = triage_threshold.map_or(policy.floor, |threshold| threshold.max(policy.floor));
    let decision = if confidence < floor {
        None
    } else {
        crate::decision_case::decide(
            &mut *tx,
            &ctx,
            crate::decision_case::CaseInput {
                kind: "coach.remedy",
                gate: None,
                question: "Which remedy fits this interruption?",
                facts: &remedy_facts,
                project_id: None,
                card_id: Some(interruption.coach_card_id),
                meta: Some(json!({"interruption_id": interruption.id})),
            },
        )
        .await?
    };
    // Why the coach asks, for whoever answers. SPEC_V2 §7.3 gives this decision the open fail
    // policy with `ask` as its action, so an unavailable decision asks too; it is named as an
    // outage and never passed off as doubt.
    let mut why = if confidence < floor {
        "its triage is below the confidence its policy requires"
    } else {
        "that class of problem needs a decision"
    };
    let decided_remedy = match decision {
        Some(decision) if handed_to_human(&decision) => {
            why = if decision.answer == "unavailable" {
                "the remedy decision was unavailable"
            } else {
                "its remedy is below the confidence its policy requires"
            };
            Some("ask".to_owned())
        }
        Some(decision) => {
            if !decision.accepted() {
                return Err(crate::decision_case::refusal("coach.remedy", &decision));
            }
            let answer = decision.answer.trim().to_owned();
            if !store::coach::REMEDY_CLASSES.contains(&answer.as_str()) {
                return Err(ActionError::new(
                    503,
                    "gate_unavailable",
                    format!(
                        "the coach.remedy decision answered {answer:?}, outside the closed remedy set"
                    ),
                ));
            }
            Some(answer)
        }
        None => None,
    };
    let named = decided_remedy.as_deref().or(named_input);
    // T4-AM-01: after the closed set, the class→remedy matrix and the confidence floor are the
    // only gates. A refused cell is a typed refusal naming the cell; below the floor the coach
    // asks a human, never acts (P1.1, P1.2).
    let mut remedy_class = store::coach::resolve_remedy(
        &triage_class,
        named,
        confidence,
        floor,
    )
    .map_err(|resolution| match resolution {
        store::coach::RemedyResolution::BelowFloor { floor } => ActionError::new(
            409,
            "coach.low_confidence",
            format!(
                "a triage below the {floor} confidence floor routes to ask, never to an action"
            ),
        ),
        store::coach::RemedyResolution::Refused {
            triage_class,
            remedy_class,
        } => ActionError::new(
            409,
            "coach.remedy_refused",
            format!(
                "the ({triage_class}, {remedy_class}) cell is refused by the T4-AM-01 remedy matrix"
            ),
        ),
    })?;
    // Only the caller's own choice is refused when it cannot apply. The engine's falls back to
    // the ask, whether it came from the class or from the decision.
    let named_class = decided_remedy.is_none() && named_input.is_some();
    let mut detail = input.detail.unwrap_or_else(|| json!({}));
    if !detail.is_object() {
        return Err(invalid(
            "detail",
            "invalid_value",
            "the remedy detail is a JSON object",
        ));
    }

    // The effect is applied FIRST, inside this transaction: a failure rolls the whole remedy
    // back, so the interruption is never marked `remedied` by a row alone.
    //
    // Admission (#1645): the class's implied remedy may be one this interruption or card cannot
    // carry — a flow interruption has no failed run to retry, and an intake card cannot move to
    // the waiting lane to block. The attempt runs on a savepoint; a refusal that says the remedy
    // cannot apply routes the run to the human ask, which every interruption can carry, instead
    // of failing inside the effect. A remedy the caller named is refused here with that reason.
    let mut savepoint = tx.begin().await.map_err(|error| {
        tracing::error!(%error, "begin the remedy savepoint");
        ActionError::internal()
    })?;
    let attempt = apply_effect_tx(
        &mut savepoint,
        &ctx,
        &interruption,
        remedy_class,
        AskReason {
            why,
            owner_only: None,
        },
        policy.ask_wait,
    )
    .await;
    let mut effect = match attempt {
        Ok(effect) => {
            savepoint.commit().await.map_err(|error| {
                tracing::error!(%error, "commit the remedy's effect");
                ActionError::internal()
            })?;
            effect
        }
        Err(error) if remedy_cannot_apply(&error) => {
            savepoint.rollback().await.map_err(|error| {
                tracing::error!(%error, "roll back an unappliable remedy");
                ActionError::internal()
            })?;
            if named_class {
                return Err(error);
            }
            let requested = remedy_class.to_owned();
            if let Some(map) = detail.as_object_mut() {
                map.insert(
                    "fallback_from".to_owned(),
                    json!({
                        "remedy_class": requested,
                        "reason": format!("{}: {}", error.code, error.detail),
                    }),
                );
            }
            remedy_class = "ask";
            let reason = if error.code == RERUN_NEEDS_PERSON {
                AskReason {
                    why: "its work may act outside the board, or cannot be classified, so a \
                          person decides whether it runs again",
                    owner_only: Some(error.detail),
                }
            } else if error.code == ANSWERED_NO {
                AskReason {
                    why: "a person answered an earlier question about this card with no, and it \
                          was interrupted for a reason that question did not cover",
                    owner_only: None,
                }
            } else {
                AskReason {
                    why: "the remedy its diagnosis implies cannot be applied to this card",
                    owner_only: None,
                }
            };
            apply_effect_tx(
                &mut *tx,
                &ctx,
                &interruption,
                remedy_class,
                reason,
                policy.ask_wait,
            )
            .await?
        }
        Err(error) => {
            savepoint.rollback().await.map_err(|rollback| {
                tracing::error!(%error, %rollback, "roll back the failed remedy");
                ActionError::internal()
            })?;
            return Err(error);
        }
    };

    // P4: a systemic class opens exactly one MEASURED kata; every other class opens none.
    // §6.3: an unmeasurable kata is not opened — the instrument, its held-out split and the
    // pre-registered prediction come from the coach policy, and a policy without a complete
    // pin escalates the candidate to a person instead of starting a documentation run
    // (v1-p6-2: the old path terminated at a process-run id).
    let mut kata_id: Option<String> = None;
    if policy.systemic.iter().any(|class| class == &triage_class) {
        let project_id =
            project_of_card_tx(&mut *tx, ctx.tenant, interruption.interrupted_card_id).await?;
        match policy.kata.clone() {
            Some(pin) => {
                let (kata, candidate) = crate::kata::coach_open(
                    &mut *tx,
                    ctx.clone(),
                    crate::kata::CoachKataOpenIn {
                        project_id,
                        card_id: interruption.interrupted_card_id,
                        signature: interruption.signature.clone(),
                        instrument_kind: pin.instrument_kind,
                        instrument_id: pin.instrument_id,
                        instrument_version: pin.instrument_version,
                        split: pin.split,
                        split_sha256: pin.split_sha256,
                        prediction: pin.prediction,
                        base_ref: pin.base_ref,
                    },
                )
                .await?;
                store::coach::set_kata_candidate_tx(
                    &mut *tx,
                    ctx.tenant,
                    interruption.id,
                    candidate,
                )
                .await
                .map_err(|error| store_failure("coach.remedy: record the kata candidate", error))?;
                effect["kata_id"] = json!(kata.to_string());
                kata_id = Some(kata.to_string());
            }
            None => {
                let candidate = json!({
                    "interruption_id": interruption.id,
                    "signature": interruption.signature,
                    "reason": "a systemic class needs a kata; the coach policy names no instrument",
                });
                // One question, one approval: an ask opened for this interruption carries the
                // candidate too (#4593).
                let asked = effect["approval_id"]
                    .as_str()
                    .and_then(|raw| Uuid::parse_str(raw).ok());
                let approval = if let Some(asked) = asked {
                    store::coach::append_ask_meta_tx(
                        &mut *tx,
                        ctx.tenant,
                        asked,
                        "kata_candidates",
                        &candidate,
                    )
                    .await
                    .map_err(|error| store_failure("coach.remedy: name the candidate", error))?;
                    asked
                } else {
                    open_gate_tx(
                        &mut *tx,
                        &ctx,
                        KATA_ESCALATION_GATE,
                        interruption.interrupted_card_id,
                        project_id,
                        candidate,
                    )
                    .await?
                };
                effect["kata_escalation"] = json!(approval);
            }
        }
    }
    if let Some(map) = detail.as_object_mut() {
        map.insert("effect".to_owned(), effect.clone());
    }

    let remedy = store::coach::insert_remedy_tx(
        &mut *tx,
        ctx.tenant,
        interruption.id,
        remedy_class,
        &detail,
    )
    .await
    .map_err(|error| store_failure("coach.remedy: insert", error))?
    .ok_or_else(|| {
        ActionError::new(
            409,
            "coach.already_remedied",
            "the interruption already carries its one remedy",
        )
    })?;
    store::coach::mark_remedied_tx(&mut *tx, ctx.tenant, interruption.id)
        .await
        .map_err(|error| store_failure("coach.remedy: mark remedied", error))?;

    emit(
        &mut *tx,
        &ctx,
        "coach.remedied",
        interruption.id,
        json!({
            "interruption_id": interruption.id,
            "remedy_id": remedy.id,
            "remedy_class": remedy.remedy_class,
            "effect": effect,
            "kata_id": kata_id,
        }),
    )
    .await?;

    Ok(HandlerOutput::created(RemedyOut {
        id: remedy.id.to_string(),
        remedy_class: remedy.remedy_class,
        kata_id,
    }))
}

// ── coach.escalate ───────────────────────────────────────────────────────────────────────

/// Escalate an interruption to a human explicitly (the repeat path escalates automatically).
#[crate::action(
    name = "coach.escalate",
    version = 1,
    kind = "internal",
    scopes = ["approvals:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn coach_escalate(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CoachEscalateIn,
) -> Result<HandlerOutput<InterruptionOut>, ActionError> {
    let reason = input.reason.trim();
    if reason.is_empty() {
        return Err(invalid(
            "reason",
            "required",
            "an escalation names its reason",
        ));
    }
    let interruption =
        store::coach::get_interruption_tx(&mut *tx, ctx.tenant, input.interruption_id)
            .await
            .map_err(|error| store_failure("coach.escalate: read the interruption", error))?
            .ok_or_else(|| ActionError::resource_not_found("coach interruption"))?;
    if interruption.state == "escalated" {
        return Err(ActionError::new(
            409,
            "coach.already_escalated",
            "the interruption already waits on a human",
        ));
    }
    // A closed interruption is settled history: escalating it would reopen a window the store
    // already closed and raise a gate nothing will decide.
    if interruption.state != "open" {
        return Err(ActionError::new(
            409,
            "coach.not_open",
            "only an open interruption escalates",
        ));
    }
    let card =
        store::card::get_card_record_tx(&mut *tx, ctx.tenant, interruption.interrupted_card_id)
            .await
            .map_err(|error| store_failure("coach.escalate: read the card", error))?
            .ok_or_else(|| ActionError::resource_not_found("card"))?;
    let board = store::board::get_board_tx(&mut *tx, ctx.tenant, card.card.board_id)
        .await
        .map_err(|error| store_failure("coach.escalate: read the board", error))?
        .ok_or_else(|| ActionError::resource_not_found("board"))?;
    let approval_id = open_gate_tx(
        &mut *tx,
        &ctx,
        ESCALATION_GATE,
        interruption.interrupted_card_id,
        board.project_id,
        json!({ "interruption_id": interruption.id, "reason": reason }),
    )
    .await?;
    let escalated =
        store::coach::mark_escalated_tx(&mut *tx, ctx.tenant, interruption.id, Some(approval_id))
            .await
            .map_err(|error| store_failure("coach.escalate: mark", error))?;
    emit(
        &mut *tx,
        &ctx,
        "coach.escalated",
        escalated.id,
        json!({ "interruption_id": escalated.id, "approval_id": approval_id, "reason": reason }),
    )
    .await?;
    Ok(HandlerOutput::ok(
        view_with_reason(&mut *tx, ctx.tenant, &escalated).await?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every listed write exists and is a plain write; what the engine cannot
    /// show to be internal is the owner's.
    #[test]
    fn only_listed_internal_work_is_an_agents_to_decide() {
        for action in INTERNAL_WRITES {
            let spec = registry()
                .get(action)
                .unwrap_or_else(|| panic!("{action} is registered"));
            assert_eq!(spec.effect, Effect::Write, "{action}");
            assert_eq!(owner_reason(action), None);
        }
        for action in INTERNAL_READS {
            assert_eq!(owner_reason(action), None, "{action}");
        }
        for action in reads::OWNER_READS {
            assert!(owner_reason(action).is_some(), "{action} is the owner's");
        }
        for action in [
            "erp.payment_create",
            "erp.invoice_pay",
            "documents.delete",
            "documents.publish",
            "blog.publish",
            "youtube.upload",
            "email.send",
            "tools.call",
            // An agent that may pick the lane may start work.
            "cards.move",
            "vendor.unknown",
        ] {
            assert!(owner_reason(action).is_some(), "{action} is the owner's");
        }
    }
}
