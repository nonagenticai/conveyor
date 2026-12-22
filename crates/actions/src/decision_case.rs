#![forbid(unsafe_code)]
//! The §7.3 mandatory decision path: one case evaluated through the real three-call ladder
//! (`ladder.prepare` → `laya.classify` → `ladder.evaluate`), recorded on the decision ladder
//! with its option set and pinned policy, refinement and laya config versions.
//!
//! A production action calls [`decide`] only when the tenant has an effective policy for the
//! case (the freshly seeded defaults supply one for all seven §7.3 cases). `None` means the
//! tenant has no effective policy for the case, so the caller keeps its documented legacy
//! path (the gate pre-check refuses instead of skipping when the gate anatomy names a gate).
//!
//! The helper runs the three actions through the engine on the caller's pool — the same seam
//! `approvals.escalate`'s `card_done` evaluation uses — because the external `laya.classify`
//! call cannot run inside a decision transaction. An unavailable or low-confidence answer is
//! recorded by `ladder.evaluate` (the outage is a rule-rung decision pinning the fail policy),
//! and the returned [`CaseDecision`] carries the fail policy's outcome so the caller applies
//! it: `accepted` proceeds, `refused`/`escalated` refuses or routes to a human per policy.

use conveyor_auth::Role;
use conveyor_domain::ladder::{FailAction, FailPolicy, unavailable};
use conveyor_store as store;
use serde_json::{Value, json};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::invoke::{
    ActionError, Authority, HandlerCtx, InvokeOutcome, InvokeRequest, PostRollback,
    invoke_with_timeout,
};
use crate::registry::registry;

/// The outcome of one mandatory laya decision, read from the recorded `decision` row.
#[derive(Clone, Debug)]
pub struct CaseDecision {
    /// The answer the verified laya call produced (`unavailable` on an outage).
    pub answer: String,
    /// The answer's confidence in 0–1; `None` on an outage.
    pub confidence: Option<f64>,
    /// `accepted | refused | escalated`.
    pub outcome: String,
    /// The recorded `decision` row id, when the call was answered and recorded.
    pub decision_id: Option<Uuid>,
    /// The policy the decision enforced.
    pub policy_id: Uuid,
    /// The policy version pinned on the decision.
    pub policy_version: Option<i64>,
    /// The tenant's refinement version pinned on the decision, when one applied.
    pub refinement_version: Option<i64>,
    /// The laya inference config version pinned on the decision.
    pub laya_config_version: Option<i64>,
    /// The option set the decision was constrained to.
    pub option_set_id: Option<Uuid>,
    /// The option set version pinned on the decision.
    pub option_set_version: Option<i64>,
    /// `closed | open` from the policy the decision enforced.
    pub fail_policy: String,
    /// `handover | block | annotate` from the policy the decision enforced.
    pub action: String,
}

impl CaseDecision {
    /// Whether the answer met the policy's threshold.
    pub fn accepted(&self) -> bool {
        self.outcome == "accepted"
    }
}

/// One case to decide.
pub struct CaseInput<'a> {
    /// The case kind (for example `project.type`, `coach.triage`).
    pub kind: &'a str,
    /// The gate the policy is specific to, if any.
    pub gate: Option<&'a str>,
    /// The question in the case's terms.
    pub question: &'a str,
    /// The facts the answer consumes.
    pub facts: &'a Value,
    /// The project the decision belongs to, when one exists.
    pub project_id: Option<Uuid>,
    /// The card the decision belongs to, when one exists.
    pub card_id: Option<Uuid>,
    /// Free-form metadata recorded on the decision.
    pub meta: Option<Value>,
}

fn decision_request(
    ctx: &HandlerCtx,
    action: &str,
    input: Value,
    idempotency_key: Option<String>,
    request_id: String,
) -> InvokeRequest {
    InvokeRequest {
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key,
        approval_id: None,
        actor_id: ctx.actor_id,
        actor_kind: "service".to_owned(),
        role: Role::KataExecutor,
        policy: Default::default(),
        authority: Authority::Internal,
        request_id: Some(request_id),
        trace_id: None,
        depth: ctx.depth.saturating_add(1),
        app_key: ctx.app_key.clone(),
        usage: None,
        credential_alias: None,
    }
}

async fn dispatch(
    ctx: &HandlerCtx,
    pool: &PgPool,
    action: &str,
    input: Value,
    idempotency_key: Option<String>,
    timeout_ms: Option<u64>,
    request_id: String,
) -> Result<InvokeOutcome, ActionError> {
    let request = decision_request(ctx, action, input, idempotency_key, request_id);
    invoke_with_timeout(
        pool,
        registry(),
        ctx.tenant,
        request,
        timeout_ms,
        ctx.build.clone(),
        ctx.sources.clone(),
    )
    .await
}

/// Decide one §7.3 case through laya when the tenant has an effective policy for it.
///
/// Returns `Ok(None)` when no policy is configured for `(kind, gate)` — the caller keeps its
/// documented no-policy path. Otherwise the answer, confidence, outcome and version pins are
/// read from the verified `ladder.evaluate` decision; an unavailable or low-confidence answer
/// returns the policy's fail-policy outcome instead of ever passing silently.
pub async fn decide(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    case: CaseInput<'_>,
) -> Result<Option<CaseDecision>, ActionError> {
    let effective = store::ladder::effective_policy_tx(
        &mut *conn, ctx.tenant, case.kind, case.gate,
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, kind = case.kind, "decision_case: read the effective policy");
        ActionError::internal()
    })?;
    let Some(effective) = effective else {
        return Ok(None);
    };
    // Validate the effective policy's vocabulary before resolving its fail action: the
    // refinement may override the action the decision applies on an outage.
    effective.validate_vocabulary().map_err(|_| {
        ActionError::new(
            503,
            "gate_unavailable",
            format!(
                "the effective {} policy is unusable: it needs a threshold, a laya inference \
                 config and a valid fail policy/action",
                case.kind
            ),
        )
    })?;
    if effective.threshold().is_none() || effective.laya_config.is_none() {
        return Err(ActionError::new(
            503,
            "gate_unavailable",
            format!(
                "the effective {} policy is unusable: it needs a threshold, a laya inference \
                 config and a valid fail policy/action",
                case.kind
            ),
        ));
    }
    let fail_policy_kind = effective.fail_policy().unwrap_or(FailPolicy::Closed);
    let fail_action = effective.action().unwrap_or(FailAction::Block);
    let fail_policy = fail_policy_kind.as_str().to_owned();
    let action_name = fail_action.as_str().to_owned();
    let timeout_ms = effective
        .laya_config
        .as_ref()
        .and_then(|config| u64::try_from(config.timeout_ms).ok());
    let Some(pool) = ctx.pool.clone() else {
        return Err(ActionError::internal());
    };
    let token = Uuid::now_v7();
    let prepared = dispatch(
        ctx,
        &pool,
        "ladder.prepare",
        json!({
            "kind": case.kind,
            "gate": case.gate,
            "question": case.question,
            "input": case.facts,
        }),
        None,
        None,
        format!("decision:{}:{token}:prepare", case.kind),
    )
    .await?;
    let prepared_output = prepared.body.get("output").cloned().unwrap_or(Value::Null);
    let Some(request) = prepared_output.get("request").cloned() else {
        return Err(ActionError::new(
            503,
            "gate_unavailable",
            "ladder.prepare returned no laya wire document",
        ));
    };
    let classify_key = format!("decision:{}:{token}:classify", case.kind);
    // An outage here is an outcome, not an error: `ladder.evaluate` below records the fail
    // policy and returns the payload this helper turns into the caller's refusal or handover.
    let classified = dispatch(
        ctx,
        &pool,
        "laya.classify",
        request,
        Some(classify_key.clone()),
        timeout_ms,
        format!("decision:{}:{token}:classify", case.kind),
    )
    .await;
    let meta = case.meta.unwrap_or_else(|| json!({}));
    let evaluated = dispatch(
        ctx,
        &pool,
        "ladder.evaluate",
        json!({
            "kind": case.kind,
            "gate": case.gate,
            "project_id": case.project_id,
            "card_id": case.card_id,
            "question": case.question,
            "input": case.facts,
            "laya_key": classify_key,
            "meta": meta,
        }),
        None,
        None,
        format!("decision:{}:{token}:evaluate", case.kind),
    )
    .await;
    match evaluated {
        Ok(outcome) => {
            let output = outcome.body.get("output").cloned().unwrap_or(Value::Null);
            Ok(Some(CaseDecision {
                answer: output
                    .get("answer")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned(),
                confidence: output.get("confidence").and_then(Value::as_f64),
                outcome: output
                    .get("outcome")
                    .and_then(Value::as_str)
                    .unwrap_or("refused")
                    .to_owned(),
                decision_id: output
                    .get("id")
                    .and_then(Value::as_str)
                    .and_then(|raw| Uuid::parse_str(raw).ok()),
                policy_id: effective.policy.id,
                policy_version: output.get("policy_version").and_then(Value::as_i64),
                refinement_version: output.get("refinement_version").and_then(Value::as_i64),
                laya_config_version: output.get("laya_config_version").and_then(Value::as_i64),
                option_set_id: output
                    .get("option_set_id")
                    .and_then(Value::as_str)
                    .and_then(|raw| Uuid::parse_str(raw).ok()),
                option_set_version: output.get("option_set_version").and_then(Value::as_i64),
                fail_policy,
                action: action_name,
            }))
        }
        Err(error) => {
            let outage = match error.post_rollback.as_deref() {
                Some(PostRollback::GateOutage(outage)) => Some(outage.as_ref()),
                _ => None,
            };
            if let Some(outage) = outage {
                if let Err(classify_error) = classified {
                    tracing::warn!(
                        code = %classify_error.code,
                        kind = case.kind,
                        "decision_case: the laya classify call was unavailable; the fail policy applied"
                    );
                }
                return Ok(Some(CaseDecision {
                    answer: "unavailable".to_owned(),
                    confidence: None,
                    outcome: outage.outcome.as_str().to_owned(),
                    decision_id: None,
                    policy_id: outage.policy_id,
                    policy_version: outage.policy_version,
                    refinement_version: outage.refinement_version,
                    laya_config_version: outage.laya_config_version,
                    option_set_id: None,
                    option_set_version: None,
                    fail_policy: outage.fail_policy.as_str().to_owned(),
                    action: outage.action.as_str().to_owned(),
                }));
            }
            // #656 P1.4/P3: an unrecorded outage — `laya.classify` answered 503 and left no
            // completed exchange, so `ladder.evaluate` refuses the key `422 laya_call_unverified`
            // without writing a decision row — is the caller's outage to resolve from the
            // effective policy's fail behaviour. Apply it here instead of surfacing the missing
            // exchange as a caller-input error (the seeded `request.classify` policy is open →
            // handover, so a request still opens for a human when the decision model is absent).
            if error.code == "laya_call_unverified" {
                if let Err(classify_error) = classified {
                    tracing::warn!(
                        code = %classify_error.code,
                        kind = case.kind,
                        "decision_case: the laya classify call was unavailable; the fail policy applied"
                    );
                }
                return Ok(Some(CaseDecision {
                    answer: "unavailable".to_owned(),
                    confidence: None,
                    outcome: unavailable(fail_policy_kind, fail_action)
                        .as_str()
                        .to_owned(),
                    decision_id: None,
                    policy_id: effective.policy.id,
                    policy_version: Some(effective.policy.version),
                    refinement_version: effective.refinement.as_ref().map(|row| row.version),
                    laya_config_version: effective.laya_config.as_ref().map(|row| row.version),
                    option_set_id: None,
                    option_set_version: None,
                    fail_policy,
                    action: action_name,
                }));
            }
            Err(error)
        }
    }
}

/// The typed refusal a `refused` decision produces: `503 gate_unavailable` naming the policy
/// outcome and fail policy, so a closed case can never be mistaken for an accepted one.
pub fn refusal(kind: &str, decision: &CaseDecision) -> ActionError {
    ActionError::new(
        503,
        "gate_unavailable",
        format!(
            "the {} decision was {} (answer {:?}, fail_policy={}, action={})",
            kind, decision.outcome, decision.answer, decision.fail_policy, decision.action
        ),
    )
}
