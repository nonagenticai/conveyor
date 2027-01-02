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
use conveyor_domain::DeciderKind;
use conveyor_domain::development::{ApproverKind, AutoMergeConditions};
use conveyor_store as store;
use conveyor_store::approval_policy::{
    AGENT_ROLE_GATES, AgentRole, ApprovalPolicy, ApprovalRequirement, SelfApproval,
    agent_role_refusal, always_person,
};
use serde_json::json;
use sqlx::PgConnection;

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
        // #4593: names who may answer the coach's internal asks. The owner's gate is absent: only
        // a person decides it.
        || name == crate::coach::ASK_GATE
}

/// The publication gates of a procedure, a process and a capability. Their action checks the gate
/// itself (`approvals::require_human_gate_tx`) and declares no approval target; the tenant's one
/// choice about them is who decides (conveyor#4717).
const PUBLICATION_GATES: [&str; 3] = [
    "capabilities.publish",
    "procedures.publish",
    "processes.publish",
];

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

/// Whether `name` is a governed gate's: a decision on it is taken through `approvals.decide` and
/// by its rules. **The one list of governed names**, for what is recorded beside a decision
/// (`review.waive`).
///
/// Governed are the name of an action, compiled or imported by the tenant, a gate policy's name, a
/// gate that can be given to an agent role, one that stays with a person, a board's gate, and every
/// gate the tenant has stored a policy for. A gate keeps the name it was opened with, so the name is
/// compared without the spaces around it and in lower case too.
pub(crate) async fn is_governed_name_tx(
    conn: &mut PgConnection,
    tenant: store::TenantId,
    name: &str,
) -> Result<bool, ActionError> {
    let given = name.trim();
    let lower = given.to_lowercase();
    for name in [given, lower.as_str()] {
        if crate::registry::registry().get(name).is_some()
            || is_gate_policy(name)
            || AGENT_ROLE_GATES.contains(&name)
            || always_person(name)
            || store::approval::BOARD_GATES.contains(&name)
        {
            return Ok(true);
        }
        let policy = store::approval_policy::get(&mut *conn, tenant, name)
            .await
            .map_err(|error| policy_error(error, "read the policy of a gate"))?;
        if policy.is_some() {
            return Ok(true);
        }
        let imported = store::actions::approved_registry_by_name(&mut *conn, name)
            .await
            .map_err(|error| {
                tracing::error!(%error, "policies: read the tenant's imported action");
                ActionError::internal()
            })?;
        if imported.is_some() {
            return Ok(true);
        }
    }
    Ok(false)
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
    if !is_gate_policy(&input.action) && !PUBLICATION_GATES.contains(&input.action.as_str()) {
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

/// `approval_policies.set` — record this tenant's decision about one action.
///
/// A write that waives a gate or names an `auto` approver is itself gated: the caller must name
/// an approved `approval_policies.set` gate for exactly this action (SPEC_V2 §6.4 / §9.3, D34).
///
/// Only a person writes a policy (conveyor#4717). `approver_kind = "agent"` with
/// `conditions = {"agent_role": "quality|release|governance|operations"}` gives this kind of gate
/// to an agent role; the row records who set it and when.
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
    let caller = super::approvals::decider_kind_tx(&mut *tx, &ctx).await?;
    if caller != DeciderKind::Human {
        return Err(super::approvals::person_only(
            ctx.action,
            "only a person changes an approval policy",
        ));
    }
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
    let publication_gate = PUBLICATION_GATES.contains(&input.action.as_str());
    if let Some(spec) = spec
        && spec.effect != Effect::Destructive
        && !policy_governed
        && !publication_gate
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
    // conveyor#4717: giving a gate to an agent role, and changing a gate that has one, is a
    // person's own act in their own session. The admin command acts for a member, so it does
    // neither.
    let had_agent = match store::approval_policy::get(&mut *tx, ctx.tenant, &input.action).await {
        Ok(stored) => stored.is_some_and(|policy| policy.approver_kind == ApproverKind::Agent),
        Err(store::approval_policy::ApprovalPolicyStoreError::Database(error)) => {
            return Err(store_error(error, "approval_policies.set"));
        }
        // A row this build cannot read may be that setting; a person can still replace it.
        Err(_) => true,
    };
    if (had_agent || approver_kind == ApproverKind::Agent) && ctx.actor_kind != "user" {
        return Err(super::approvals::person_only(
            ctx.action,
            "a person gives a gate to an agent role, or takes it back, in their own session",
        ));
    }
    if publication_gate
        && (approval != ApprovalRequirement::Required
            || !matches!(approver_kind, ApproverKind::Human | ApproverKind::Agent))
    {
        return Err(invalid(
            "approver_kind",
            "invalid_value",
            "a publication gate is always required; its policy names a person or an agent role",
        ));
    }
    if gate_policy {
        // A project gate's policy names who decides and how many decisions resolve it; it can
        // neither waive the gate nor carry an auto-merge condition set. The development merge
        // gate is the one exception: §6.4's earned auto-merge policy is its `auto` row. The
        // review and deploy gates take no such policy (§9.3), and the refusal names
        // `approver_kind` even when an `approval = waived` shield was supplied.
        if approver_kind == ApproverKind::Auto && input.action != crate::development::MERGE_GATE {
            return Err(invalid(
                "approver_kind",
                "invalid_value",
                "auto-merge belongs to the development merge gate only; the review and deploy \
                 gates take no automatic decision (SPEC_V2 §9.3)",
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
        if always_person(&input.action) {
            return Err(invalid(
                "approver_kind",
                "invalid_value",
                format!(
                    "{} stays with a person; a waiver does not replace that decision",
                    input.action
                ),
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
        // The autonomy setting: one known role and nothing else, on a gate that may be given away.
        ApproverKind::Agent => {
            if let Some(why) = agent_role_refusal(&input.action) {
                return Err(invalid(
                    "approver_kind",
                    "invalid_value",
                    format!("{}: {why}", input.action),
                ));
            }
            if AgentRole::from_conditions(&conditions).is_none() || input.expires_at.is_some() {
                return Err(invalid(
                    "conditions",
                    "invalid_value",
                    "an agent approver carries exactly one condition, agent_role (quality, \
                     release, governance or operations), and no expiry",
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
    // §6.4 / D34: the policy change is itself a gated change. Both a waiver and an auto policy
    // reach this point, so no `approvals:write` holder can switch a gate off — or hand it to the
    // rule engine — behind a plain write. The approval is opened by the tenant's governance path
    // (`approvals.request`, gate `approval_policies.set`) and its target is the action this
    // policy governs, so an approval for one gate can never authorise another.
    if approval == ApprovalRequirement::Waived || approver_kind == ApproverKind::Auto {
        super::approvals::require_approval_tx(
            &mut *tx,
            &ctx,
            "approval_policies.set",
            input.action.as_str(),
            ctx.approval_id,
        )
        .await?;
    }
    let policy = ApprovalPolicy {
        action: input.action.clone(),
        approval,
        self_approval,
        approver_kind,
        conditions,
        expires_at: input.expires_at,
        required_decisions,
    };
    store::approval_policy::set(&mut *tx, ctx.tenant, &policy, Some(ctx.actor_id))
        .await
        .map_err(|error| policy_error(error, "approval_policies.set"))?;
    Ok(ApprovalPolicyOut::from(&policy))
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
        refused @ store::approval_policy::ApprovalPolicyStoreError::AgentRoleRefused { .. } => {
            invalid("approver_kind", "invalid_value", refused.to_string())
        }
        other => {
            tracing::error!(%other, action, "approval policy");
            ActionError::internal()
        }
    }
}
