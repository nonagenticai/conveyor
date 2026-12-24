#![forbid(unsafe_code)]
//! The capability readiness projection (S15 step 12; D22 / CONTRACT §17).
//!
//! One computation, two surfaces: `capabilities.get` returns it as `{ready, blocking[]}`, and
//! `process_runs.start` refuses on it with `409 capability_not_ready` **before** the run row,
//! the `run_step` rows or the first job — so a blocked capability holds no live-run slot and
//! leaves nothing to reap.
//!
//! The blockers are the domain's [`ReadinessBlocker`] vocabulary; [`readiness_fields`] is the ONE
//! mapping to the wire `FieldError`, used by both surfaces, so the GET's `blocking[]` and the
//! 409's `errors[]` cannot drift apart. `blocking[]` is CONTRACT §17's name for the set; the
//! 409 carries it in the API-wide `errors[]` envelope (build record, S15 §13, CCR 1).
//!
//! **What makes a capability ready** — every check is a fact, never a stored flag:
//!
//! * it exists and is `active`;
//! * exactly one active `capability_agent` exists (zero or several is a blocker, never a silent
//!   pick);
//! * that agent's `prompt_ref`, when set, is a prompt the tenant's catalogue has at that exact pin
//!   **and** at `active` status — a retired pin is not runnable (the prompt catalogue is
//!   `s13-agent-inference-nodes`' module; this is a read-only consumer);
//! * every `allowed_actions` entry is in the live registry (so `agent.run` may be named before
//!   S13 registers it — a readiness blocker, not a write error);
//! * every **required** knowledge pack resolves to at least one leaf. `pack_leaves` returns
//!   `Ok(vec![])` for a published-but-empty pack (strata's own comment says the caller decides),
//!   and CONTRACT §17 says "no resolvable leaves" is not ready.
//!
//! The result also carries a [`ReadinessStatus`](conveyor_domain::capability::ReadinessStatus),
//! check counts and a detail. A capability with zero required checks — active, no executor
//! requirement (`meta.executor_required = false`) and no required knowledge bindings — reports
//! `not_applicable` with zero counts, never a failing or todo check; `is_ready()` still says it
//! may start because nothing blocks it.
//!
//! ⚠️ Do **not** reuse `knowledge/query.rs`'s pack-leaves cache here. A cached leaf set can say
//! "ready" after the pack was pruned, which is exactly what this guard exists to catch. Readiness
//! pays the same live call the start path already paid before step 12.

use conveyor_domain::TenantId;
use conveyor_domain::capability::{PromptRef, Readiness, ReadinessBlocker, ReadinessCounts};
use conveyor_store as store;
use conveyor_store::capability::CapabilityStoreError;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::integrations::strata::{Strata, StrataError};
use crate::integrations::strata_dependency::{
    StrataDependencyError, StrataService, resolve_strata_dependency,
};
use crate::invoke::ActionError;
use crate::registry::registry;
use crate::spec::FieldError;

use super::{ReadinessCountsOut, ReadinessOut};

/// Tally of the required checks the computation evaluated, beside the blockers it collected.
///
/// Every `pass`/`fail` is one required check; `fail` also pushes the blocking reason. Together
/// they give `required = passed + blocking`, `todo = 0` (readiness is synchronous). An active
/// capability with zero requirements — no executor requirement (`meta.executor_required =
/// false`) and no `required = true` knowledge bindings — therefore tallies zero checks and
/// reports `not_applicable`.
#[derive(Default)]
struct CheckTally {
    required: u32,
    passed: u32,
    blocking: u32,
}

impl CheckTally {
    fn pass(&mut self) {
        self.required += 1;
        self.passed += 1;
    }

    fn fail(&mut self, blocking: &mut Vec<ReadinessBlocker>, blocker: ReadinessBlocker) {
        self.required += 1;
        self.blocking += 1;
        blocking.push(blocker);
    }

    fn counts(self) -> ReadinessCounts {
        ReadinessCounts {
            required: self.required,
            passed: self.passed,
            blocking: self.blocking,
            todo: 0,
        }
    }
}

/// Compute every blocking reason for one capability. Fail-soft: a readiness answer, never a
/// refusal — the caller decides whether to report it (`capabilities.get`) or refuse with it
/// (`process_runs.start`). An infrastructure failure (a database read, the tenant secret read)
/// is still an internal error: it is not a fact about the capability.
///
/// `bound_agents` are the executors the process's steps name (`process_step.process_agent_id`,
/// D29). When it is non-empty, EACH of those agents is checked directly and the capability's
/// "exactly one active executor" rule does not apply — the rule is about unbound capability runs,
/// not a process whose steps already say who runs them. Empty keeps the capability rule.
///
/// **What "no required checks" means.** The admission fact (the capability exists and is
/// `active`) is a precondition: when it fails it is reported as one failed required check, and
/// when it holds it is not itself a requirement item. The requirements are then (1) the executor
/// checks — the v1 unique-active-executor rule and the executor's prompt/action checks, unless
/// the capability opts out with `meta.executor_required = false` (a capability that is not
/// executor-backed), and (2) one check per knowledge binding with `required = true`. A capability
/// that is active, declares no executor requirement and has no required knowledge bindings has
/// zero required checks; the result is [`ReadinessStatus::NotApplicable`] with zero counts and a
/// detail naming that nothing is required — never a failing or todo check.
pub(crate) async fn capability_readiness_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    capability_id: Uuid,
    bound_agents: &[Uuid],
) -> Result<Readiness, ActionError> {
    let mut blocking: Vec<ReadinessBlocker> = Vec::new();
    let mut tally = CheckTally::default();

    let record = match store::capability::get_capability_tx(&mut *conn, tenant, capability_id)
        .await
        .map_err(capability_error)?
    {
        None => {
            // Every other check would be noise against a row that does not exist.
            tally.fail(&mut blocking, ReadinessBlocker::CapabilityMissing);
            return Ok(Readiness::from_checks(blocking, tally.counts()));
        }
        Some(record) => {
            if record.status != "active" {
                tally.fail(
                    &mut blocking,
                    ReadinessBlocker::CapabilityNotActive {
                        status: record.status.clone(),
                    },
                );
            }
            record
        }
    };

    // A capability that is not executor-backed declares it in `meta.executor_required = false`
    // (absent means the v1 rule applies). Bound process agents are still checked: the process
    // named those executors directly, whatever the capability defaults to.
    let executor_required = record
        .meta
        .get("executor_required")
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(true);

    // One executor, two ways to name it (D29). A process step binds `process_agent_id`, so every
    // bound agent is checked directly; a capability run with no bound process agent keeps the v1
    // rule — exactly one active executor, ambiguity reported, never guessed. A process that binds
    // a DIFFERENT agent per step passes several ids and is still coherent: each is checked.
    if bound_agents.is_empty() {
        if executor_required {
            let agents =
                store::capability::list_agents_tx(&mut *conn, tenant, Some(capability_id), 100)
                    .await
                    .map_err(capability_error)?;
            let active: Vec<_> = agents
                .into_iter()
                .filter(|agent| agent.status == "active")
                .collect();
            match active.as_slice() {
                [] => tally.fail(&mut blocking, ReadinessBlocker::AgentMissing),
                [agent] => {
                    tally.pass();
                    check_executor(&mut *conn, tenant, agent, &mut blocking, &mut tally).await?;
                }
                _ => tally.fail(&mut blocking, ReadinessBlocker::AgentAmbiguous),
            }
        }
    } else {
        for agent_id in bound_agents {
            let record = store::capability::get_agent_tx(&mut *conn, tenant, *agent_id)
                .await
                .map_err(capability_error)?;
            match record {
                None => tally.fail(&mut blocking, ReadinessBlocker::AgentMissing),
                Some(agent) if agent.status != "active" => tally.fail(
                    &mut blocking,
                    ReadinessBlocker::AgentNotActive {
                        status: agent.status.clone(),
                    },
                ),
                Some(agent) => {
                    tally.pass();
                    check_executor(&mut *conn, tenant, &agent, &mut blocking, &mut tally).await?;
                }
            }
        }
    }

    let bindings = store::capability::packs_for_capability_tx(&mut *conn, tenant, capability_id)
        .await
        .map_err(capability_error)?;
    let required: Vec<_> = bindings
        .into_iter()
        .filter(|binding| binding.required)
        .collect();
    if !required.is_empty() {
        match resolve_strata_dependency(&mut *conn, tenant, StrataService::Rag, None).await {
            Ok(dependency) => match Strata::from_base(&dependency.base_url) {
                Some(client) => {
                    let client = client.with_actor(dependency.actor);
                    for binding in &required {
                        let pack = format!("{}@{}", binding.pack_key, binding.pack_version);
                        let result = client
                            .pack_leaves(
                                &dependency.token,
                                tenant,
                                &binding.pack_key,
                                binding.pack_version,
                            )
                            .await;
                        if let Err(error) = &result {
                            tracing::warn!(
                                %error,
                                pack,
                                "capability readiness: the required pack did not resolve"
                            );
                        }
                        match pack_state(&result) {
                            None => tally.pass(),
                            Some(PackFault::NotPublished) => tally.fail(
                                &mut blocking,
                                ReadinessBlocker::PackNotPublished {
                                    pack_key: binding.pack_key.clone(),
                                    pack_version: binding.pack_version,
                                },
                            ),
                            Some(PackFault::Unavailable) => tally.fail(
                                &mut blocking,
                                ReadinessBlocker::PackUnavailable {
                                    pack_key: binding.pack_key.clone(),
                                    pack_version: binding.pack_version,
                                },
                            ),
                        }
                    }
                }
                // One configuration check covers the knowledge requirement: no base URL means no
                // pack can be resolved, reported once as `knowledge_not_configured`.
                None => tally.fail(&mut blocking, ReadinessBlocker::KnowledgeNotConfigured),
            },
            Err(StrataDependencyError::Database { detail, .. }) => {
                tracing::error!(%detail, "capability readiness: read the strata dependency");
                return Err(ActionError::internal());
            }
            Err(error) => {
                tracing::warn!(%error, "capability readiness: strata_rag dependency unavailable");
                tally.fail(&mut blocking, ReadinessBlocker::KnowledgeNotConfigured);
            }
        }
    }

    Ok(Readiness::from_checks(blocking, tally.counts()))
}

/// The ONE pre-run readiness guard every run-start seam calls **before** its run row.
///
/// `capability_id` is the capability the seam resolved — a process's own or its card type's, a
/// workflow executor's capability, a generic run's card-type capability. `None` means the run
/// declares no capability, so there is nothing to check. `bound_agents` are the executors the
/// process's steps name (`process_step.process_agent_id`, D29) or the single
/// `capability_agent_id` a workflow run names. `action` names the refusing seam in the message.
///
/// The refusal is the existing `409 capability_not_ready` envelope, carrying the SAME
/// `readiness_fields` array `capabilities.get` returns as `blocking[]`. It runs before the run
/// row, so a refusal leaves zero run rows and zero steps.
pub(crate) async fn ensure_run_start_ready_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    capability_id: Option<Uuid>,
    bound_agents: &[Uuid],
    action: &str,
) -> Result<(), ActionError> {
    let Some(capability_id) = capability_id else {
        return Ok(());
    };
    let readiness = capability_readiness_tx(&mut *tx, tenant, capability_id, bound_agents).await?;
    if readiness.is_ready() {
        Ok(())
    } else {
        // The readiness summary rides in the RFC 9457 `detail`; `errors[]` stays exactly the
        // blocking FieldErrors, so `capabilities.get`'s `blocking[]` and this 409's `errors[]`
        // remain the same array.
        Err(ActionError::new(
            409,
            "capability_not_ready",
            format!(
                "{action}: the capability is not ready to run (status={}, required={}, passed={}, \
                 blocking={}, todo={}): {}",
                readiness.status.as_str(),
                readiness.counts.required,
                readiness.counts.passed,
                readiness.counts.blocking,
                readiness.counts.todo,
                readiness.detail,
            ),
        )
        .with_errors(readiness_fields(&readiness)))
    }
}

/// The per-executor half of readiness: the prompt pin and the action list. Shared by the bound
/// path and the unique-active-agent path so the two can never disagree about a given agent.
async fn check_executor(
    conn: &mut PgConnection,
    tenant: TenantId,
    agent: &store::capability::AgentRecord,
    blocking: &mut Vec<ReadinessBlocker>,
    tally: &mut CheckTally,
) -> Result<(), ActionError> {
    match agent.prompt_ref.as_deref() {
        Some(reference) => {
            if prompt_is_active(&mut *conn, tenant, reference).await? {
                tally.pass();
            } else {
                tally.fail(
                    blocking,
                    ReadinessBlocker::PromptMissing {
                        prompt_ref: reference.to_owned(),
                    },
                );
            }
        }
        // An active agent with no prompt has no compiled text to call a model over (§7.7).
        None => tally.fail(blocking, ReadinessBlocker::PromptNotConfigured),
    }
    for action in &agent.allowed_actions {
        if registry().get(action).is_none() {
            tally.fail(
                blocking,
                ReadinessBlocker::ActionNotRegistered {
                    action: action.clone(),
                },
            );
        } else {
            tally.pass();
        }
    }
    Ok(())
}

/// The wire projection of a readiness answer: the SAME array `capabilities.get` returns as
/// `blocking[]` and `process_runs.start` returns as `errors[]`.
pub(crate) fn readiness_fields(readiness: &Readiness) -> Vec<FieldError> {
    readiness.blocking.iter().map(blocker_field).collect()
}

/// The additive readiness summary `capabilities.get` returns beside `ready`/`blocking[]`.
pub(crate) fn readiness_out(readiness: &Readiness) -> ReadinessOut {
    ReadinessOut {
        status: readiness.status.as_str().to_owned(),
        counts: ReadinessCountsOut {
            required: readiness.counts.required,
            passed: readiness.counts.passed,
            blocking: readiness.counts.blocking,
            todo: readiness.counts.todo,
        },
        detail: readiness.detail.clone(),
    }
}

fn blocker_field(blocker: &ReadinessBlocker) -> FieldError {
    let (field, detail) = match blocker {
        ReadinessBlocker::CapabilityMissing => (
            "capability_id",
            "the resolved capability no longer exists".to_owned(),
        ),
        ReadinessBlocker::CapabilityNotActive { status } => (
            "capability_id",
            format!("the capability is {status}, not active"),
        ),
        ReadinessBlocker::AgentMissing => (
            "capability_agent_id",
            "the capability has no active executor".to_owned(),
        ),
        ReadinessBlocker::AgentNotActive { status } => (
            "capability_agent_id",
            format!("the bound capability agent is {status}, not active"),
        ),
        ReadinessBlocker::AgentAmbiguous => (
            "capability_agent_id",
            "more than one active executor is configured; exactly one is required".to_owned(),
        ),
        ReadinessBlocker::ActionNotRegistered { action } => (
            "allowed_actions",
            format!("{action} is not a registered action"),
        ),
        ReadinessBlocker::PackNotPublished {
            pack_key,
            pack_version,
        } => (
            "capability_knowledge",
            format!("{pack_key}@{pack_version} has no published leaves"),
        ),
        ReadinessBlocker::PackUnavailable {
            pack_key,
            pack_version,
        } => (
            "capability_knowledge",
            format!("{pack_key}@{pack_version} could not be reached"),
        ),
        ReadinessBlocker::KnowledgeNotConfigured => (
            "capability_knowledge",
            "this tenant has no usable strata configuration".to_owned(),
        ),
        ReadinessBlocker::PromptMissing { prompt_ref } => (
            "prompt_ref",
            format!("{prompt_ref} is not an active prompt in this tenant's catalogue"),
        ),
        ReadinessBlocker::PromptNotConfigured => (
            "prompt_ref",
            "the active executor names no prompt; a model call needs compiled text".to_owned(),
        ),
    };
    FieldError {
        field: field.to_owned(),
        code: blocker.code().to_owned(),
        detail,
    }
}

/// Whether the tenant's catalogue has this exact pin at `active` status. A retired row is
/// deliberately not runnable (the catalogue returns it so the refusal can name the reason).
/// A non-parsing ref is a blocker, not an error: `capability_agents.create` already refused the
/// grammar, so this is the defensive arm, never the normal path.
async fn prompt_is_active(
    conn: &mut PgConnection,
    tenant: TenantId,
    reference: &str,
) -> Result<bool, ActionError> {
    let parsed = match PromptRef::parse(reference) {
        Ok(parsed) => parsed,
        Err(_) => return Ok(false),
    };
    let Ok(version) = i32::try_from(parsed.version) else {
        return Ok(false);
    };
    let record = store::prompt::get_prompt_tx(&mut *conn, tenant, &parsed.name, version)
        .await
        .map_err(|error| {
            tracing::error!(%error, prompt_ref = reference, "capability readiness: prompt read");
            ActionError::internal()
        })?;
    Ok(record.is_some_and(|record| record.status == "active"))
}

/// How a required pack's leaf read is classified.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PackFault {
    /// The pinned version is absent (`404`), refused, or published with no leaves.
    NotPublished,
    /// The service could not answer (transport, auth, 5xx, or a body this client cannot read).
    Unavailable,
}

/// `None` when the pack resolves to at least one leaf; otherwise the reason it does not.
///
/// A published-but-empty pack is `Ok(vec![])` — strata's own contract says the caller decides
/// whether that is a degradation — so emptiness is a fact here, not an upstream error: CONTRACT
/// §17's "no resolvable leaves" is not ready.
fn pack_state(result: &Result<Vec<Uuid>, StrataError>) -> Option<PackFault> {
    match result {
        Ok(leaves) if leaves.is_empty() => Some(PackFault::NotPublished),
        Ok(_) => None,
        Err(StrataError::NotFound | StrataError::Refused { .. }) => Some(PackFault::NotPublished),
        Err(_) => Some(PackFault::Unavailable),
    }
}

fn capability_error(error: CapabilityStoreError) -> ActionError {
    match error {
        CapabilityStoreError::NotFound => ActionError::resource_not_found("such capability"),
        CapabilityStoreError::Database(error) => {
            tracing::error!(%error, "capability readiness: store read failed");
            ActionError::internal()
        }
        other => ActionError::new(500, "internal", format!("capability readiness: {other}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_required_pack_is_ready_only_with_at_least_one_leaf() {
        assert_eq!(pack_state(&Ok(vec![Uuid::nil()])), None);
        assert_eq!(pack_state(&Ok(vec![])), Some(PackFault::NotPublished));
        assert_eq!(
            pack_state(&Err(StrataError::NotFound)),
            Some(PackFault::NotPublished)
        );
        assert_eq!(
            pack_state(&Err(StrataError::Refused {
                status: 422,
                body: String::new(),
            })),
            Some(PackFault::NotPublished)
        );
        for unavailable in [
            StrataError::Unavailable,
            StrataError::Unauthorized,
            StrataError::Server {
                status: 503,
                body: String::new(),
            },
            StrataError::Protocol,
            StrataError::Transport("timed out".to_owned()),
        ] {
            assert_eq!(
                pack_state(&Err(unavailable)),
                Some(PackFault::Unavailable),
                "a service failure is not a publication fact"
            );
        }
    }
}
