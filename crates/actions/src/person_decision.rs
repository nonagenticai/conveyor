//! Where a decision in a person's name may be taken.
//!
//! An approval, a vote or a change of rights is the act of the person it is stored under. On two
//! lanes a model chooses the call while the session is the person's: the copilot and `/mcp`. This
//! module holds the one question both are asked — did the person demonstrably confirm this
//! decision ([`confirmed_by_the_person`])? — and the lists it is asked for.
//!
//! * **Copilot.** None of [`PERSON_DECISIONS`] runs or becomes a proposal. A proposal is no way
//!   out: it is confirmed by somebody other than its requester, so it would still not be the
//!   person's own decision. The person decides on the approval card in the conversation
//!   (`surfaces.show`), whose button is an ordinary web request.
//! * **MCP.** [`MCP_CLOSED_ACTS`] are refused, and so is deciding a gate that
//!   [`is_reserved_gate`] names. Carrying out what persons approved stays open where the handler
//!   checks that approval. Every other decision over MCP is unchanged.
//! * **Web, Telegram, the operator CLI and the engine** are not asked.
//!
//! `every_deciding_action_has_a_choice` walks the registry, so a new action whose name or scope
//! marks a decision fails until somebody puts it on a list.

use conveyor_domain::TenantId;
use conveyor_domain::inference::CallerKind;
use conveyor_store as store;
use serde_json::Value;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::invoke::{ActionError, Authority, InvokeRequest};

/// The refusal's code on both lanes.
pub const REFUSED: &str = "person_decision_required";

/// Actions that record a decision, or change who may decide, in the caller's own name.
pub const PERSON_DECISIONS: [&str; 84] = [
    // Approvals, reviews and sign-offs.
    "approvals.decide",
    "eval_findings.decide",
    "eval_results.label",
    "eval_signoffs.decide",
    // It can approve a pull request; a plain remark goes through `github.pulls_comment`.
    "github.pulls_review",
    "kata.adopt",
    "lessons.promote",
    "lessons.review",
    "prompt_findings.decide",
    "review.dismiss",
    "review.reject",
    "review.waive",
    // Policies and rights.
    "approval_policies.set",
    "authority.grant",
    "authority.revoke",
    "channels.policy_reset",
    "channels.policy_set",
    "decision_policies.create",
    "decision_policies.update",
    "dev.gate_set_set",
    "invites.create",
    "job_authorities.set",
    "members.set_role",
    "positions.delegate",
    "positions.revoke_delegation",
    "raci.assign",
    "raci.revoke",
    "roles.policy_reset",
    "roles.policy_set",
    // Programme, projects and votes.
    "cadences.approve_plan",
    "meetings.position",
    "pi_confidence_votes.cast",
    "portfolio.recommendation_set_status",
    "programmes.baseline_approve",
    "project_requests.approve",
    "project_requests.reject",
    "projects.reopen",
    "tranches.authorise",
    "tranches.reopen",
    "tranches.resume",
    "tranches.retire",
    "tranches.review",
    // Architecture, governance and compliance.
    "architecture.artifacts_approve",
    "architecture.board_decide",
    "architecture.board_sit_decide",
    "architecture.contracts_approve",
    "architecture.reviews_record",
    "architecture.reviews_waive",
    "architecture.waivers_close",
    "architecture.waivers_renew",
    "compliance.assessments_complete",
    "compliance.exceptions_close",
    "compliance.exceptions_renew",
    "compliance.findings_verify_close",
    "decisions.transition",
    "governed_assets.approve",
    "principles.dismiss_conflict",
    "principles.transition",
    "requirements.transition",
    // Research.
    "research.analysis_decide",
    "research.claim_reject",
    "research.dedupe_resolve",
    "research.observation_reject",
    "research.output_supersede",
    "research.output_withdraw",
    "research.screen_adjudicate",
    "research.screen_decide",
    // Content, tools and sales.
    "authoring.answer",
    "authoring.proposal_accept",
    "authoring.publish",
    "authoring.review",
    "authoring.waive",
    "blog.review_certify",
    "collaboration.answer",
    "contract.accept",
    "erp.delivery_accept",
    "erp.delivery_reject",
    "narration.pronunciation_accept",
    "procedures.review_source",
    "proposal.accept",
    "storyboards.approve",
    "studio.proposal_decide",
    "tool_authoring.review",
    "tools.drop_sign",
];

/// Acts that are themselves the decision: no handler check asks whether persons approved them.
/// Closed over MCP for every caller.
pub const MCP_CLOSED_ACTS: [&str; 12] = [
    "approval_policies.set",
    "channels.policy_reset",
    "channels.policy_set",
    "decision_policies.create",
    "decision_policies.update",
    "invites.create",
    "members.set_role",
    "roles.policy_reset",
    "roles.policy_set",
    "tranches.authorise",
    "tranches.reopen",
    "tranches.resume",
];

/// Gates on a tranche or a policy that are not a closure ([`store::approval::is_closure_gate`])
/// and do not carry the name of a [`MCP_CLOSED_ACTS`] entry.
const RESERVED_GATES: [&str; 3] = ["dev.gate_set_set", "tranche.reopen", "tranche.resume"];

/// The gate a document's publication is approved under.
const PUBLISH_GATE: &str = "documents.publish";

/// The category of a document that records a decision, a delegation included.
const DECISION_CATEGORY: &str = "decision";

/// A lane on which a model chooses the call while the session is a person's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ModelLane {
    Copilot,
    Mcp,
}

/// The lane of a request, or `None` where the person or the engine makes the call itself.
fn model_lane(request: &InvokeRequest) -> Option<ModelLane> {
    if matches!(request.authority, Authority::Internal) {
        // The engine's own lanes, a copilot seat included: they act as an agent or a service and
        // are never stored as a person.
        return None;
    }
    if request
        .usage
        .as_ref()
        .is_some_and(|usage| usage.caller_kind == CallerKind::Copilot)
    {
        return Some(ModelLane::Copilot);
    }
    match &request.authority {
        Authority::Channel(channel) | Authority::Surface(channel)
            if channel.kind() == conveyor_domain::channel::MCP =>
        {
            Some(ModelLane::Mcp)
        }
        _ => None,
    }
}

/// Whether the person demonstrably confirmed this decision themselves.
///
/// ⛔ The one place where a confirmation counts. Neither lane carries one today, so the answer is
/// no. A client that can prove the person's own answer is recognised here, for the MCP lane, and
/// nowhere else. What the model can write itself — a field, a text, a flag — is not proof.
fn confirmed_by_the_person(_lane: ModelLane, _request: &InvokeRequest) -> bool {
    false
}

/// Whether `action` with this input is a decision in the caller's own name.
///
/// `cadences.approve_plan` without a `decision` only asks for one.
pub fn is_person_decision(action: &str, input: &Value) -> bool {
    if action == "cadences.approve_plan" {
        return input
            .get("decision")
            .and_then(Value::as_str)
            .is_some_and(|decision| !decision.trim().is_empty());
    }
    PERSON_DECISIONS.contains(&action)
}

/// Whether deciding `gate` is reserved to a place where the person takes the decision: a project
/// or tranche closure, a tranche decision, a change of policy or rights.
pub fn is_reserved_gate(gate: &str) -> bool {
    store::approval::is_closure_gate(gate)
        || MCP_CLOSED_ACTS.contains(&gate)
        || RESERVED_GATES.contains(&gate)
}

/// Refuse a decision a model would take in a person's name. `input` is the validated input; nothing
/// has been written yet.
pub(crate) async fn enforce(
    pool: &PgPool,
    tenant: TenantId,
    request: &InvokeRequest,
    action: &str,
    input: &Value,
) -> Result<(), ActionError> {
    let Some(lane) = model_lane(request) else {
        return Ok(());
    };
    let refused = match lane {
        ModelLane::Copilot => is_person_decision(action, input),
        ModelLane::Mcp => closed_over_mcp(pool, tenant, request, action, input).await?,
    };
    if !refused || confirmed_by_the_person(lane, request) {
        return Ok(());
    }
    Err(ActionError::new(
        403,
        REFUSED,
        match lane {
            ModelLane::Copilot => format!(
                "{action} is the person's own decision; the copilot cannot take or propose it. \
                 For an approval, show its card with surfaces.show and let the person decide \
                 there; for anything else, point the person to the web interface"
            ),
            ModelLane::Mcp => format!(
                "{action} is a decision the person takes themselves here; it is not accepted over \
                 MCP. Ask for it with approvals.request where a gate exists, and let the person \
                 decide in the web interface or in Telegram"
            ),
        },
    ))
}

fn internal(error: impl std::fmt::Display, what: &str) -> ActionError {
    tracing::error!(%error, "person decision: {what}");
    ActionError::internal()
}

async fn closed_over_mcp(
    pool: &PgPool,
    tenant: TenantId,
    request: &InvokeRequest,
    action: &str,
    input: &Value,
) -> Result<bool, ActionError> {
    if MCP_CLOSED_ACTS.contains(&action) {
        return Ok(true);
    }
    let id = |field: &str| {
        input
            .get(field)
            .and_then(Value::as_str)
            .and_then(|raw| Uuid::parse_str(raw).ok())
    };
    // An input without a usable id is left to the schema check, which refuses it.
    match action {
        "review.waive" => Ok(input
            .get("gate")
            .and_then(Value::as_str)
            .is_some_and(|gate| is_reserved_gate(gate.trim()))),
        "approvals.decide" => {
            let Some(approval) = id("approval_id") else {
                return Ok(false);
            };
            let mut tx = scoped(pool, tenant).await?;
            let closed = reserved_approval_tx(&mut tx, tenant, approval).await;
            let _ = tx.rollback().await;
            closed
        }
        "meetings.position" => {
            let Some(item) = id("agenda_item_id") else {
                return Ok(false);
            };
            let mut tx = scoped(pool, tenant).await?;
            let closed = reserved_agenda_item_tx(&mut tx, tenant, item).await;
            let _ = tx.rollback().await;
            closed
        }
        // The handler asks for the closure approval of every project that has a closure gate or a
        // programme. For the remaining ones a policy waiver would let a person's session close
        // the project with nobody's approval, so the call has to name one that persons decided. A
        // machine does not get that waiver.
        "projects.close" if matches!(request.authority, Authority::Surface(_)) => {
            let Some(project) = id("id") else {
                return Ok(false);
            };
            let mut tx = scoped(pool, tenant).await?;
            let closed =
                closes_without_approval_tx(&mut tx, tenant, project, request.approval_id).await;
            let _ = tx.rollback().await;
            closed
        }
        _ => Ok(false),
    }
}

async fn scoped(
    pool: &PgPool,
    tenant: TenantId,
) -> Result<sqlx::Transaction<'static, sqlx::Postgres>, ActionError> {
    store::begin_scoped_read_only(pool, tenant)
        .await
        .map_err(|error| internal(error, "scope the read"))
}

async fn reserved_approval_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval: Uuid,
) -> Result<bool, ActionError> {
    let Some(record) = store::approval::get_approval_tx(&mut *conn, tenant, approval)
        .await
        .map_err(|error| internal(error, "read the approval"))?
    else {
        return Ok(false);
    };
    if is_reserved_gate(&record.approval.gate) {
        return Ok(true);
    }
    if record.approval.gate != PUBLISH_GATE {
        return Ok(false);
    }
    let document = record
        .meta
        .get("target")
        .and_then(Value::as_str)
        .and_then(|target| target.strip_prefix("document/"))
        .and_then(|raw| Uuid::parse_str(raw).ok());
    let Some(document) = document else {
        return Ok(false);
    };
    Ok(
        store::document::get_document_tx(&mut *conn, tenant, document)
            .await
            .map_err(|error| internal(error, "read the document"))?
            .is_some_and(|row| row.category.as_deref() == Some(DECISION_CATEGORY)),
    )
}

async fn reserved_agenda_item_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    item: Uuid,
) -> Result<bool, ActionError> {
    let approval: Option<Uuid> = sqlx::query_scalar(
        "SELECT resolved_id FROM meeting_agenda_item
          WHERE tenant_id = $1 AND id = $2 AND resolved_kind = 'approval'",
    )
    .bind(tenant.as_uuid())
    .bind(item)
    .fetch_optional(&mut *conn)
    .await
    .map_err(|error| internal(error, "read the agenda item"))?;
    match approval {
        Some(approval) => reserved_approval_tx(conn, tenant, approval).await,
        None => Ok(false),
    }
}

/// The target a `projects.close` approval names, as the action itself computes it.
fn close_target(project_id: Uuid) -> Option<String> {
    let spec = crate::registry::registry().get("projects.close")?;
    (spec.approval_target?.compute)(&serde_json::json!({ "id": project_id })).ok()
}

async fn closes_without_approval_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
    approval_id: Option<Uuid>,
) -> Result<bool, ActionError> {
    if !store::approval_policy::waives(&mut *conn, tenant, "projects.close")
        .await
        .map_err(|error| internal(error, "read the approval policy"))?
    {
        return Ok(false);
    }
    let Some(project) = store::project::get_project_tx(&mut *conn, tenant, project_id)
        .await
        .map_err(|error| internal(error, "read the project"))?
    else {
        return Ok(false);
    };
    if project.programme_id.is_some() {
        return Ok(false);
    }
    // Under the waiver the gate reads no approval, so a named one is judged here. The handler
    // still refuses one that is older than the project's last reopening or scope baseline.
    if let Some(approval_id) = approval_id
        && let Some(record) = store::approval::get_approval_tx(&mut *conn, tenant, approval_id)
            .await
            .map_err(|error| internal(error, "read the named approval"))?
        && record.approval.gate == "projects.close"
        && record.approval.status == conveyor_domain::ApprovalStatus::Approved
        && record.meta.get("target").and_then(Value::as_str) == close_target(project_id).as_deref()
        && store::approval::approved_by_persons_tx(&mut *conn, tenant, approval_id)
            .await
            .map_err(|error| internal(error, "read who approved"))?
    {
        return Ok(false);
    }
    let since = crate::programme::reopened_at(&project)?;
    Ok(
        crate::pm::latest_gate_tx(&mut *conn, tenant, project_id, "closure", since)
            .await?
            .is_none(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spec::Effect;
    use std::collections::BTreeSet;

    /// Words in an action name that mark a decision.
    const DECIDING_WORDS: [&str; 41] = [
        "accept",
        "adjudicate",
        "adopt",
        "answer",
        "approve",
        "attest",
        "authorise",
        "authorize",
        "cast",
        "certify",
        "close",
        "confirm",
        "consent",
        "decide",
        "delegate",
        "dismiss",
        "endorse",
        "grant",
        "judge",
        "policies",
        "policy",
        "position",
        "promote",
        "publish",
        "ratify",
        "reject",
        "renew",
        "reopen",
        "resume",
        "review",
        "revoke",
        "role",
        "sign",
        "signoff",
        "supersede",
        "transition",
        "verify",
        "vote",
        "votes",
        "waive",
        "withdraw",
    ];

    /// Scopes that mark a decision, or the right to one.
    const DECIDING_SCOPES: [&str; 5] = [
        "approvals:write",
        "channels:write",
        "evals:approve",
        "lessons:review",
        "members:write",
    ];

    /// Flagged by name or scope, looked at, and not a decision in the caller's name.
    const REVIEWED: [(&str, &[&str]); 8] = [
        (
            "asks for a decision or opens its gate; somebody else takes it",
            &[
                "approvals.escalate",
                "approvals.request",
                "campaign.budget_approval_request",
                "coach.escalate",
                "development_projects.deploy_gate",
                "development_projects.merge_gate",
                "development_projects.review_gate",
                "documents.request_publish",
                "projects.close_request",
                "research.appraisal_judge",
                "research.claim_accept",
                "research.claim_supersede",
                "research.extraction_accept",
                "research.mapping_accept",
                "research.observation_accept",
                "research.observation_supersede",
                "research.output_signoff",
                "review.remind",
                "review.request",
                "sales.approve",
            ],
        ),
        (
            "carries out what an approval or the recorded votes already decided",
            &[
                "dev.merge",
                "dev.release",
                "development_projects.close",
                "documents.publish",
                "meetings.close_item",
                "meetings.minutes_publish",
                "project_requests.promote",
                "refinements.publish",
                "research.output_publish",
                "tool_authoring.promote",
                "tools.publish",
            ],
        ),
        (
            "destructive: the copilot can only propose it, and another person approves",
            &["channels.unbind", "pm.close", "projects.close"],
        ),
        (
            "the action itself always asks for a proposal in a copilot chat",
            &["lead.held_decide"],
        ),
        (
            "publishes or replaces content under its own checks; records nobody's approval",
            &[
                "architecture.artifacts_supersede",
                "architecture.contracts_supersede",
                "authoring.promote_source",
                "blog.publish",
                "capabilities.publish",
                "decision_options.publish",
                "job_releases.publish",
                "job_releases.withdraw",
                "memory.record_supersede",
                "models.publish",
                "procedures.publish",
                "process_maps.publish",
                "processes.publish",
                "produce.publish_youtube",
                "publish.start",
                "site.publish",
                "site.publish_page",
                "toolkits.publish",
                "workflows.publish",
            ],
        ),
        (
            "runs a check or a job and records what it measured",
            &[
                "app_review.capture",
                "app_review.start",
                "benchmark_runs.promote",
                "blog.verify_retrieval",
                "blog.verify_start",
                "channels.test",
                "content.build_verify",
                "dev.verify",
                "development_projects.live_verify",
                "eval_climbs.start",
                "eval_climbs.stop",
                "eval_runs.cancel",
                "eval_runs.regrade",
                "eval_runs.start",
                "media.verify_recording",
                "media.verify_selectors",
                "proofs.record",
                "runs.resume",
                "verify.command",
            ],
        ),
        (
            "moves or closes a working record",
            &[
                "annotations.dismiss",
                "benefits.close",
                "benefits.transition",
                "benefits.transition_upsert",
                "campaign.close",
                "campaign.resume",
                "cards.renew",
                "coach.remedy",
                "data.incident_close",
                "deal.close",
                "epics.transition",
                "erp.contract_close",
                "github.issues_close",
                "kata.close",
                "meetings.close",
                "positions.close",
                "retros.close",
            ],
        ),
        (
            "ordinary administration that gives nobody a right to decide",
            &[
                "channels.bind",
                "governance.policies_set_review",
                "invites.revoke",
                "members.remove",
                "research.screen_policy_set",
                "sdr.policy_set",
            ],
        ),
    ];

    fn marks_a_decision<'a>(name: &str, scopes: impl IntoIterator<Item = &'a str>) -> bool {
        name.split(['.', '_'])
            .any(|word| DECIDING_WORDS.contains(&word))
            || scopes
                .into_iter()
                .any(|scope| DECIDING_SCOPES.contains(&scope))
    }

    fn reviewed() -> BTreeSet<&'static str> {
        REVIEWED
            .iter()
            .flat_map(|(_, names)| names.iter().copied())
            .collect()
    }

    /// The names that decide by name or scope and are on neither list.
    fn unclassified<'a>(actions: impl IntoIterator<Item = (&'a str, Vec<&'a str>)>) -> Vec<String> {
        let reviewed = reviewed();
        actions
            .into_iter()
            .filter(|(name, scopes)| marks_a_decision(name, scopes.iter().copied()))
            .filter(|(name, _)| !PERSON_DECISIONS.contains(name) && !reviewed.contains(name))
            .map(|(name, _)| name.to_owned())
            .collect()
    }

    /// @verify=DECIDE.11
    ///
    /// The rule sees a name or a scope. A deciding action with a neutral name and scope is not
    /// caught here; its author adds it to [`PERSON_DECISIONS`].
    #[test]
    fn every_deciding_action_has_a_choice() {
        let registry = crate::registry::registry();
        let actions = registry
            .iter()
            .filter(|spec| spec.effect != Effect::Read)
            .map(|spec| {
                (
                    spec.static_name(),
                    spec.scopes.iter().map(|scope| scope.as_str()).collect(),
                )
            });
        assert_eq!(
            unclassified(actions),
            Vec::<String>::new(),
            "these actions decide something: put each on PERSON_DECISIONS (the copilot may not \
             take it) or, with a reason, on REVIEWED"
        );

        // The rule does flag a new one, by name and by scope.
        assert_eq!(
            unclassified([
                ("invoices.approve", vec!["erp:write"]),
                ("invoices.settle", vec!["approvals:write"]),
                ("invoices.create", vec!["erp:write"]),
            ]),
            ["invoices.approve", "invoices.settle"]
        );
    }

    #[test]
    fn the_lists_name_registered_actions_once() {
        let registry = crate::registry::registry();
        let reviewed_names: Vec<&str> = REVIEWED
            .iter()
            .flat_map(|(_, names)| names.iter().copied())
            .collect();
        let mut seen = BTreeSet::new();
        for name in PERSON_DECISIONS.iter().chain(&reviewed_names) {
            assert!(seen.insert(*name), "{name} is listed twice");
            let spec = registry
                .get(name)
                .unwrap_or_else(|| panic!("{name} is not a registered action"));
            assert_ne!(spec.effect, Effect::Read, "{name} only reads");
        }
        for name in MCP_CLOSED_ACTS {
            assert!(
                PERSON_DECISIONS.contains(&name),
                "{name} is closed over MCP, so the copilot may not take it either"
            );
        }
        // A reviewed destructive action really is one, so the copilot can only propose it.
        for name in ["channels.unbind", "pm.close", "projects.close"] {
            let spec = registry.get(name).expect("registered");
            assert_eq!(spec.effect, Effect::Destructive, "{name}");
        }
        let held = registry.get("lead.held_decide").expect("registered");
        assert!(held.agent.proposal_required, "lead.held_decide");
    }

    #[test]
    fn asking_for_a_plan_decision_is_not_deciding() {
        let ask = serde_json::json!({"cadence_id": Uuid::nil()});
        let decide = serde_json::json!({"cadence_id": Uuid::nil(), "decision": "approve"});
        assert!(!is_person_decision("cadences.approve_plan", &ask));
        assert!(is_person_decision("cadences.approve_plan", &decide));
        assert!(!is_person_decision("approvals.request", &ask));
    }

    #[test]
    fn the_reserved_gates_are_closures_tranches_and_rights() {
        for gate in [
            "closure",
            "projects.close",
            "pm.close",
            "tranches.review",
            "tranche.reopen",
            "tranche.resume",
            "approval_policies.set",
            "members.set_role",
        ] {
            assert!(is_reserved_gate(gate), "{gate}");
        }
        for gate in ["card_done", "charter", "documents.publish", "merge"] {
            assert!(!is_reserved_gate(gate), "{gate}");
        }
    }

    /// @verify=DECIDE.12
    #[test]
    fn the_specification_names_the_closed_actions() {
        let slice = include_str!("../../../docs/plans/slices/S10-copilot-ag-ui.md");
        let start = slice
            .find("#### Who decides on which channel (D17)")
            .expect("S10 §5.5 states D17 per channel");
        let section = &slice[start..];
        let section = &section[..section.find("\n### ").expect("the next section")];
        let closed = section
            .lines()
            .find(|line| line.starts_with("- Closed over MCP: "))
            .expect("the list of closed actions");
        let named: BTreeSet<&str> = closed.split('`').skip(1).step_by(2).collect();
        assert_eq!(named, MCP_CLOSED_ACTS.into_iter().collect::<BTreeSet<_>>());
    }
}
