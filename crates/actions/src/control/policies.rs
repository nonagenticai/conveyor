#![forbid(unsafe_code)]
//! `approval_policies.list|get|set` — the tenant's own decision about how a destructive action is
//! gated (conveyor#282, SPEC_V2 §10.4).
//!
//! The mechanism lives in [`super::approvals::enforce_destructive_gate`]; this family is the only
//! way a tenant changes what that gate does. Two settings per action, and nothing else:
//! whether an approval is required at all, and whether the person who asked for a gate may decide
//! it. Both defaults are the strict §11.4 / §5.4 rule, so a tenant that never calls `set` is
//! already correct.
//!
//! ⛔ A policy can only ever **lower** a requirement for one named action. It cannot grant a
//! scope, widen an effect ceiling or authorise an action that the caller's role does not already
//! carry — the scope check happens before this gate is ever reached.

use std::str::FromStr;

use chrono::Utc;
use conveyor_domain::development::{ApproverKind, AutoMergeConditions};
use conveyor_store as store;
use conveyor_store::approval_policy::{ApprovalPolicy, ApprovalRequirement, SelfApproval};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::Effect;

use super::views::{ApprovalPolicyGetIn, ApprovalPolicyOut, ApprovalPolicySetIn};
use super::{invalid, store_error};

impl From<&ApprovalPolicy> for ApprovalPolicyOut {
    fn from(policy: &ApprovalPolicy) -> Self {
        Self {
            action: policy.action.clone(),
            approval: policy.approval.as_str().to_owned(),
            self_approval: policy.self_approval.as_str().to_owned(),
            approver_kind: policy.approver_kind.as_str().to_owned(),
            conditions: policy.conditions.clone(),
            expires_at: policy.expires_at,
            required_decisions: policy.required_decisions,
        }
    }
}

/// The project gates `pm::open_gate` opens.
///
/// A gate is not an action: nothing in the registry carries its name, yet its decision is
/// tenant policy data all the same. These are the gate names the `open_gate` call sites use
/// (`charter`, `baseline`, `closure`, `change`, and `design` through `pm.route_gate`).
pub(crate) const GATE_POLICY_NAMES: &[&str] = &[
    "charter",
    "baseline",
    "design",
    "closure",
    "change",
    // The work package's close gate (SPEC_V2 §5.8): its policy names the human quorum. The
    // laya gate and reviewer-agent recommendations are enforced by the close chain itself.
    "card_done",
    // The compliance exception gate opened by `compliance.exceptions_request`: a gate name,
    // not a registry action, whose policy sets the quorum and deciding kind.
    "compliance_exception",
];

/// The development review gate has no registry action of its own (`development_projects.review_gate`
/// opens it), but it is a policy name like the project gates: required, human, and — since D77 —
/// the place a sole-holder tenant records its waiver.
///
/// The merge gate's name is likewise a tenant `approval_policy` key: `development_projects.merge_gate`
/// is gated by `development::merge_gate_policy`, which reads this row directly, not by an
/// invoke-boundary approval target. A read must therefore answer from the stored row (or the strict
/// default), never `not_applicable`.
fn is_gate_policy(name: &str) -> bool {
    GATE_POLICY_NAMES.contains(&name)
        || name == crate::development::REVIEW_GATE
        || name == crate::development::MERGE_GATE
        || name == crate::development::DEPLOY_GATE
}

/// The action this policy names, refused unless the registry carries it.
///
/// A row for an unknown name is unreadable configuration: it would sit in the table looking like
/// a decision while no call ever consults it.
fn known_action(name: &str) -> Result<&'static crate::spec::ActionSpec, ActionError> {
    crate::registry::registry().get(name).ok_or_else(|| {
        invalid(
            "action",
            "invalid_value",
            format!("no action named {name:?}"),
        )
    })
}

/// `approval_policies.list` — every policy this tenant has set, by action name.
#[crate::action(
    name = "approval_policies.list",
    version = 1,
    kind = "internal",
    scopes = ["approvals:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn approval_policies_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    _input: crate::views::EmptyIn,
) -> Result<Vec<ApprovalPolicyOut>, ActionError> {
    let policies = store::approval_policy::list(&mut *tx, ctx.tenant)
        .await
        .map_err(|error| policy_error(error, "approval_policies.list"))?;
    Ok(policies.iter().map(ApprovalPolicyOut::from).collect())
}

/// `approval_policies.get` — one action's policy, or the default when the tenant set none.
#[crate::action(
    name = "approval_policies.get",
    version = 1,
    kind = "internal",
    scopes = ["approvals:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn approval_policies_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ApprovalPolicyGetIn,
) -> Result<ApprovalPolicyOut, ActionError> {
    // A project gate is a policy name even though the registry does not carry it.
    if !is_gate_policy(&input.action) {
        let spec = known_action(&input.action)?;
        // An action that declares no approval target is not gated at the invoke boundary, so
        // no tenant policy applies to it. Answering the strict default here reported every read
        // action as `required`, which is not a decision any tenant can make or waive.
        if spec.approval_target.is_none() {
            return Ok(ApprovalPolicyOut::not_applicable(&input.action));
        }
    }
    let policy = store::approval_policy::get(&mut *tx, ctx.tenant, &input.action)
        .await
        .map_err(|error| policy_error(error, "approval_policies.get"))?
        // ⛔ An unset policy answers with the strict default, never with "no policy": the reader
        // that reported `null` here would invite a caller to treat absence as a waiver.
        .unwrap_or_else(|| ApprovalPolicy::default_for(&input.action));
    Ok(ApprovalPolicyOut::from(&policy))
}

/// The actions whose approver a tenant hands to something other than a person only with a
/// person's approval first (owner decision 2026-12-30). A tenant keeps the choice (D43, D50).
const PERSON_CHANGED: [&str; 1] = [crate::tool_authoring::PUBLISH_GATE];

/// Whether `policy` hands a PERSON_CHANGED action to something other than a person.
fn hands_over(policy: &ApprovalPolicy) -> bool {
    PERSON_CHANGED.contains(&policy.action.as_str())
        && (policy.approval == ApprovalRequirement::Waived
            || policy.approver_kind != ApproverKind::Human)
}

/// One change of who decides, as its approver is shown it and as it is compared when it is made.
pub(super) struct PolicyChange {
    pub(super) action: String,
    pub(super) content_hash: String,
    /// Every term before and after the change.
    pub(super) terms: Value,
    pub(super) description: String,
}

/// The change from the stored policy to `policy`.
async fn policy_change_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    policy: &ApprovalPolicy,
) -> Result<PolicyChange, ActionError> {
    let stored = store::approval_policy::stored_or_default(&mut *tx, ctx.tenant, &policy.action)
        .await
        .map_err(|error| policy_error(error, "approval_policies.set"))?;
    let terms = |policy: &ApprovalPolicy| {
        json!({
            "approval": policy.approval.as_str(),
            "self_approval": policy.self_approval.as_str(),
            "approver_kind": policy.approver_kind.as_str(),
            "conditions": policy.conditions,
            "expires_at": policy.expires_at,
            "required_decisions": policy.required_decisions,
        })
    };
    // The terms a person weighs come first; the free-form conditions last, as JSON.
    let read = |policy: &ApprovalPolicy| {
        format!(
            "approver {}; approval {}; decisions {}; requester may decide: {}; expires {}; \
             conditions {}",
            policy.approver_kind.as_str(),
            policy.approval.as_str(),
            policy.required_decisions,
            if policy.self_approval == SelfApproval::Allowed {
                "yes, in a one-person tenant"
            } else {
                "no"
            },
            policy
                .expires_at
                .map_or_else(|| "never".to_owned(), |at| at.to_rfc3339()),
            policy.conditions,
        )
    };
    let terms = json!({"before": terms(&stored), "after": terms(policy)});
    let content_hash = conveyor_domain::compare::content_hash(&json!({
        "tenant": ctx.tenant.as_uuid(),
        "action": policy.action,
        "terms": terms,
    }));
    Ok(PolicyChange {
        action: policy.action.clone(),
        description: format!(
            "Change who approves {:?}; change {content_hash}. New policy: {}. Policy it \
             replaces: {}.",
            policy.action,
            read(policy),
            read(&stored),
        ),
        content_hash,
        terms,
    })
}

/// The change a gate for `approval_policies.set` is requested for, when a person must approve
/// it. `None` for a policy of any other action, which keeps the request rules it had.
pub(super) async fn requested_change_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    input: &Value,
) -> Result<Option<PolicyChange>, ActionError> {
    let named = input.get("action").and_then(Value::as_str);
    if !named.is_some_and(|action| PERSON_CHANGED.contains(&action)) {
        return Ok(None);
    }
    let input: ApprovalPolicySetIn = serde_json::from_value(input.clone())
        .map_err(|error| invalid("input", "invalid_value", error.to_string()))?;
    let policy = requested_policy(input)?;
    if !hands_over(&policy) {
        return Err(invalid(
            "input",
            "invalid_value",
            "naming a person as the approver needs no approval; call approval_policies.set",
        ));
    }
    policy_change_tx(&mut *tx, ctx, &policy).await.map(Some)
}

/// The way forward every refused approval of such a change names.
const REQUEST_THE_CHANGE: &str = "request a gate with approvals.request, naming the action \
                                  approval_policies.set and the input of this call";

/// The policy a call asks for, with every rule that needs no stored state applied.
fn requested_policy(input: ApprovalPolicySetIn) -> Result<ApprovalPolicy, ActionError> {
    // A project gate (`pm::open_gate`'s names) is policy data even though no registry action
    // carries it. It has its own narrower contract below; the action path is unchanged.
    let gate_policy = is_gate_policy(&input.action);
    let spec = if gate_policy {
        None
    } else {
        Some(known_action(&input.action)?)
    };
    // A waiver for an action nothing gates is dead configuration that reads like a decision. The
    // destructive gate only ever consults policies for destructive actions; T6's development
    // gates are the one other governed surface (their policy row is §6.4's auto-merge). A
    // non-destructive write action that declares an `approval_target` (`produce.deck`,
    // `decks.render`, `kata.adopt`, `tranches.review`) enforces that gate itself, so its policy
    // row is a real decision too.
    let governed = spec.is_some_and(|spec| {
        crate::development::is_governed_gate(&spec.name)
            || crate::tool_authoring::is_governed_gate(&spec.name)
    }) || input.action == crate::development::MERGE_GATE;
    let target_gated = spec
        .is_some_and(|spec| spec.effect != Effect::Destructive && spec.approval_target.is_some());
    let policy_governed = governed || target_gated;
    if let Some(spec) = spec
        && spec.effect != Effect::Destructive
        && !policy_governed
    {
        return Err(invalid(
            "action",
            "invalid_value",
            format!(
                "{} is not a destructive action or a governed gate, so it has no approval to \
                 waive",
                spec.name
            ),
        ));
    }
    let approval = ApprovalRequirement::from_str(&input.approval).map_err(|_| {
        invalid(
            "approval",
            "invalid_value",
            "must be `required` or `waived`",
        )
    })?;
    let self_approval = SelfApproval::from_str(&input.self_approval).map_err(|_| {
        invalid(
            "self_approval",
            "invalid_value",
            "must be `forbidden` or `allowed`",
        )
    })?;
    // D77 (owner decision 2026-12-01): `allowed` is the sole-holder waiver. It is admissible only
    // for a governance gate, and the store additionally requires exactly one active human member.
    // A destructive action keeps §11.4's dual-control floor, and an earned auto waiver cannot
    // also carry a human self-approval waiver.
    if self_approval == SelfApproval::Allowed {
        let waivable = gate_policy
            || governed
            || spec.is_some_and(|spec| spec.name == crate::development::DEPLOY_GATE);
        if !waivable {
            return Err(invalid(
                "self_approval",
                "invalid_value",
                "the sole-holder waiver names a governance gate (a project gate, the development \
                 review/merge/deploy gate or the publication gate); this action has none",
            ));
        }
        if spec.is_some_and(|spec| spec.effect == Effect::Destructive) {
            return Err(invalid(
                "self_approval",
                "invalid_value",
                "a destructive action keeps §11.4's dual-control floor; self-approval cannot be \
                 allowed for it",
            ));
        }
        if approval != ApprovalRequirement::Required {
            return Err(invalid(
                "self_approval",
                "invalid_value",
                "a waived approval cannot also carry a self-approval waiver",
            ));
        }
    }
    let approver_kind = match input.approver_kind.as_deref() {
        None => ApproverKind::Human,
        Some(raw) => ApproverKind::from_str(raw).map_err(|_| {
            invalid(
                "approver_kind",
                "invalid_value",
                "must be `human`, `auto`, `triage_agent`, `rule`, `agent` or `service`",
            )
        })?,
    };
    if gate_policy {
        // A project gate's policy names who decides and how many decisions resolve it; it can
        // neither waive the gate nor carry an auto-merge condition set. The development merge
        // gate is the one exception: §6.4's earned auto-merge policy is its `auto` row. The
        // review and deploy gates stay human (§9.3), and the refusal names `approver_kind` even
        // when an `approval = waived` shield was supplied.
        if approver_kind == ApproverKind::Auto && input.action != crate::development::MERGE_GATE {
            return Err(invalid(
                "approver_kind",
                "invalid_value",
                "auto-merge belongs to the development merge gate only; the review and deploy \
                 gates stay human (SPEC_V2 §9.3)",
            ));
        }
        if approval != ApprovalRequirement::Required {
            return Err(invalid(
                "approval",
                "invalid_value",
                "a project gate is always required; its policy sets the quorum, never a waiver",
            ));
        }
        if input.action == crate::board::CARD_DONE_GATE && self_approval == SelfApproval::Allowed {
            // The work-package close chain always needs an independent human approver after an
            // independent reviewer agent; the tenant may set its human quorum, never a
            // self-approval waiver.
            return Err(invalid(
                "self_approval",
                "invalid_value",
                "a card_done gate requires an independent human approval; self-approval \
                 cannot be allowed",
            ));
        }
    }
    let conditions = input.conditions.unwrap_or_else(|| json!({}));
    if !conditions.is_object() {
        return Err(invalid(
            "conditions",
            "invalid_value",
            "must be a JSON object",
        ));
    }

    // ⛔ §9.3 / D34: a waiver is never an unconditional off switch. It is an EARNED auto policy —
    // the tenant's rule engine as approver, typed conditions and a future expiry. Anything less
    // would let one `approvals:write` holder disable a destructive gate permanently.
    if approval == ApprovalRequirement::Waived {
        if approver_kind != ApproverKind::Auto {
            return Err(invalid(
                "approver_kind",
                "invalid_value",
                "a waiver must be earned by an `auto` approver kind; a human policy cannot waive \
                 its gate (SPEC_V2 §9.3 / D34)",
            ));
        }
        AutoMergeConditions::parse(&conditions)
            .map_err(|error| invalid("conditions", "invalid_value", error.to_string()))?;
        let expires_at = input.expires_at.ok_or_else(|| {
            invalid(
                "expires_at",
                "missing",
                "an earned waiver is time-bounded and must carry an expiry",
            )
        })?;
        if expires_at <= Utc::now() {
            return Err(invalid(
                "expires_at",
                "invalid_value",
                "an earned waiver must expire in the future",
            ));
        }
    }

    match approver_kind {
        // A human (or the lane's explicit non-human decider) policy does not carry terms.
        // Silently accepting them would store a row that reads like an auto policy.
        ApproverKind::Human
        | ApproverKind::TriageAgent
        | ApproverKind::Rule
        | ApproverKind::Agent
        | ApproverKind::Service => {
            if conditions
                .as_object()
                .is_some_and(|object| !object.is_empty())
                || input.expires_at.is_some()
            {
                return Err(invalid(
                    "conditions",
                    "invalid_value",
                    "a non-auto policy carries no conditions and no expiry; use `auto`",
                ));
            }
        }
        // `waived` on an auto row is the earned waiver validated above. `required` is §6.4's
        // auto-merge policy and keeps its full validation set.
        ApproverKind::Auto if approval == ApprovalRequirement::Required => {
            if !policy_governed {
                return Err(invalid(
                    "approver_kind",
                    "invalid_value",
                    format!(
                        "{} is not a governed gate; an auto policy applies only to a \
                         development gate or the tool-authoring publication gate",
                        input.action
                    ),
                ));
            }
            // A development gate carries §6.4's typed auto-merge conditions; the publication
            // gate carries `max_effect`, the highest effect a rule may publish. The action that
            // evaluates the policy reads the shape it owns.
            if crate::development::is_governed_gate(input.action.as_str()) {
                AutoMergeConditions::parse(&conditions)
                    .map_err(|error| invalid("conditions", "invalid_value", error.to_string()))?;
            } else if let Some(raw) = conditions
                .get("max_effect")
                .and_then(serde_json::Value::as_str)
                && Effect::parse(raw).is_none()
            {
                return Err(invalid(
                    "conditions",
                    "invalid_value",
                    "max_effect must be read, write, spend or destructive",
                ));
            }
            let expires_at = input.expires_at.ok_or_else(|| {
                invalid(
                    "expires_at",
                    "missing",
                    "an auto-merge policy is earned for a period and must carry an expiry",
                )
            })?;
            if expires_at <= Utc::now() {
                return Err(invalid(
                    "expires_at",
                    "invalid_value",
                    "an auto-merge policy must expire in the future",
                ));
            }
        }
        ApproverKind::Auto => {}
    }

    let required_decisions = input.required_decisions.unwrap_or(1);
    if !(1..=255).contains(&required_decisions) {
        return Err(invalid(
            "required_decisions",
            "invalid_value",
            "a gate needs between 1 and 255 decisions",
        ));
    }
    if approver_kind == ApproverKind::Auto && required_decisions != 1 {
        return Err(invalid(
            "required_decisions",
            "invalid_value",
            "an auto policy is one rule decision; the quorum is 1",
        ));
    }
    Ok(ApprovalPolicy {
        action: input.action,
        approval,
        self_approval,
        approver_kind,
        conditions,
        expires_at: input.expires_at,
        required_decisions,
    })
}

/// `approval_policies.set` — record this tenant's decision about one action.
///
/// A write that waives a gate or names an `auto` approver is itself gated: the caller must name
/// an approved `approval_policies.set` gate for exactly this action (SPEC_V2 §6.4 / §9.3, D34).
/// For `tools.publish` that gate names the exact change, a person approved it, and it counts once.
#[crate::action(
    name = "approval_policies.set",
    version = 1,
    kind = "internal",
    scopes = ["approvals:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn approval_policies_set(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ApprovalPolicySetIn,
) -> Result<ApprovalPolicyOut, ActionError> {
    let policy = requested_policy(input)?;
    // The stored policy is compared below, so it stays as read until this change is made.
    store::approval_policy::lock_tx(&mut *tx, ctx.tenant, &policy.action)
        .await
        .map_err(|error| policy_error(error, "approval_policies.set"))?;
    // §6.4 / D34: the policy change is itself a gated change. Both a waiver and an auto policy
    // reach this point, so no `approvals:write` holder can switch a gate off — or hand it to the
    // rule engine — behind a plain write. The approval is opened by the tenant's governance path
    // (`approvals.request`, gate `approval_policies.set`) and its target is the action this
    // policy governs, so an approval for one gate can never authorise another.
    //
    // For a PERSON_CHANGED action every approver other than a person takes this path: a person
    // approved exactly this change of exactly this stored policy, and it is made once. Naming a
    // person again needs no approval.
    if policy.approval == ApprovalRequirement::Waived
        || policy.approver_kind == ApproverKind::Auto
        || hands_over(&policy)
    {
        let approval_id = super::approvals::require_approval_tx(
            &mut *tx,
            &ctx,
            "approval_policies.set",
            policy.action.as_str(),
            ctx.approval_id,
        )
        .await?;
        if hands_over(&policy) {
            require_approved_change_tx(&mut *tx, &ctx, &policy, approval_id).await?;
        }
    }
    store::approval_policy::set(&mut *tx, ctx.tenant, &policy, Some(ctx.actor_id))
        .await
        .map_err(|error| policy_error(error, "approval_policies.set"))?;
    Ok(ApprovalPolicyOut::from(&policy))
}

/// The approval covers this change, persons decided it, and it was not used before. Any refusal
/// rolls the use back with the transaction.
async fn require_approved_change_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    policy: &ApprovalPolicy,
    approval_id: Uuid,
) -> Result<(), ActionError> {
    let change = policy_change_tx(&mut *tx, ctx, policy).await?;
    let first_use = store::approval_policy::use_change_approval_tx(
        &mut *tx,
        ctx.tenant,
        approval_id,
        &json!({"content_hash": change.content_hash, "by": ctx.actor_id}),
    )
    .await
    .map_err(|error| policy_error(error, "approval_policies.set"))?;
    if !first_use {
        return Err(ActionError::new(
            409,
            "approval_already_used",
            format!("approval {approval_id} already changed this policy; {REQUEST_THE_CHANGE}"),
        ));
    }
    let record = crate::tool_authoring::require_decided_by_other_persons_tx(
        &mut *tx,
        ctx,
        "approval_policies.set",
        approval_id,
    )
    .await?;
    crate::tool_authoring::require_approved_content(
        &record,
        &change.content_hash,
        REQUEST_THE_CHANGE,
    )
}

/// A policy store failure is never a client error except for the vocabulary the action already
/// validated — so it is a scrubbed `500`, exactly like every other store failure here.
fn policy_error(
    error: store::approval_policy::ApprovalPolicyStoreError,
    action: &str,
) -> ActionError {
    match error {
        store::approval_policy::ApprovalPolicyStoreError::SelfApprovalAllowed => invalid(
            "self_approval",
            "invalid_value",
            "the sole-holder waiver (D77) requires a tenant with exactly one active human member; \
             this tenant has more, so the policy reads `forbidden`",
        ),
        store::approval_policy::ApprovalPolicyStoreError::Database(error) => {
            store_error(error, action)
        }
        other => {
            tracing::error!(%other, action, "approval policy");
            ActionError::internal()
        }
    }
}
