#![forbid(unsafe_code)]
//! T3 — the PM job (SPEC_V2 §6.1, §5.4, §8.4; issue #74).
//!
//! The PM is a job, not a code path: the PM's own actions name the caller's `job_binding_id` and
//! refuse unless that binding resolves to an active `job_catalogue(job_key='pm')` job. The one
//! exception is `changes.request`: a tenant with no PM process satisfies the WBS change guard
//! through the project's approved scope baseline instead (v1-change-1). The PM creates the
//! project, writes its charter, plans the WBS, takes the baseline, routes the gates with typed
//! evidence, requests a baseline change, and closes the project after the closure gate — never
//! approving any of those gates itself (the store's single decision writer already refuses a
//! requester's decision, T1/#72).
//!
//! Reused, not rebuilt: the approval primitive, the WBS/baseline/register rows (T1, 0044), the
//! governed-asset lifecycle (S07), the project/board/start-card creation (S13), and the trace
//! edge (S07).

use conveyor_domain::spine::{WbsKind, WsjfInputs};
use conveyor_domain::{ApprovalStatus, AssetKind, AssetStatus};
use conveyor_store as store;
use conveyor_store::approval::{ApprovalRecord, NewApproval};
use conveyor_store::governance::NewAsset;
use conveyor_store::spine::{NewRegisterItem, NewWbsNode, PlanStoreError};
use conveyor_store::trace_link::NewTraceLink;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::board::projects::{insert_board_from_template, insert_start_card_and_run};
use crate::control::{invalid, store_error};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

/// The job key the PM binding must name.
const PM_JOB_KEY: &str = "pm";

/// The gate whose approval approves the project charter it names.
const CHARTER_GATE: &str = "charter";
/// The gate whose approval approves the project baseline it names.
const BASELINE_GATE: &str = "baseline";
/// The gate whose approval approves the change request it names.
pub(crate) const CHANGE_GATE: &str = "change";

/// One typed evidence reference a gate is asked to resolve.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct EvidenceRef {
    /// `governed_asset | baseline | lean_proof` (`architecture_contract` lands with T9).
    pub kind: String,
    /// The row in that kind's table.
    pub id: Uuid,
}

/// The one `gate_evidence_missing` refusal, so a required kind reads identically whether a PM
/// gate or the unit's Definition of done resolves it (#837).
pub(crate) fn missing_required_kind(kind: &str) -> ActionError {
    ActionError::new(
        422,
        "gate_evidence_missing",
        format!("this gate requires a {kind:?} evidence item to open; the request names none"),
    )
}

/// Resolve one `lean_proof` certificate against a gate's specification pin.
///
/// Factored out of [`resolve_evidence`] because the unit's Definition of done resolves the same
/// arm at close (`development_projects.close`, #837) — one evidence path, not a second one that
/// could disagree. Each refusal names which check failed: a gate that answers only "invalid" is
/// useless to the person who has to fix the evidence (§5.4).
pub(crate) async fn resolve_lean_proof(
    conn: &mut PgConnection,
    tenant: store::TenantId,
    id: Uuid,
    spec_pin: Option<&str>,
    required_link_grade: Option<&store::proof::LinkGrade>,
) -> Result<Value, ActionError> {
    let proof = store::proof::get_tx(&mut *conn, tenant, id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "gate evidence: read proof");
            ActionError::internal()
        })?
        .ok_or_else(|| {
            ActionError::new(
                422,
                "gate_evidence_not_found",
                format!("no proof {id} in this tenant"),
            )
        })?;
    if !proof.is_proven() {
        return Err(ActionError::new(
            422,
            "gate_evidence_proof_unproven",
            format!(
                "proof {id} records verdict {}; a gate needs a proven certificate",
                proof.verdict
            ),
        ));
    }
    let pin = spec_pin.ok_or_else(|| {
        ActionError::new(
            422,
            "gate_evidence_proof_unpinned",
            "a lean_proof reference needs the gate's pinned_spec_sha256; a proof of \
             an unnamed specification evidences nothing",
        )
    })?;
    if proof.spec_sha256 != pin {
        return Err(ActionError::new(
            422,
            "gate_evidence_proof_wrong_spec",
            format!(
                "proof {id} answers specification {}, not the gate's pinned {}",
                proof.spec_sha256, pin
            ),
        ));
    }
    // A row whose digest no longer describes its columns was rewritten after the prover
    // answered. Certifying it would launder a tampered record into a pass.
    if !proof.digest_matches() {
        return Err(ActionError::new(
            422,
            "gate_evidence_proof_digest",
            format!("proof {id}: certificate_sha256 does not describe the stored columns"),
        ));
    }
    if !proof.facts_match() {
        return Err(ActionError::new(
            422,
            "gate_evidence_proof_facts",
            format!("proof {id}: facts_sha256 does not describe the stored facts"),
        ));
    }
    // The policy's link-grade floor (#2335): `assumed < traced < extracted`. A certificate about
    // a hand-written model cannot answer a gate that requires extracted code. The grade is the
    // producer's recorded metadata, never a caller's claim about what was proven.
    if let Some(required) = required_link_grade {
        let stored = store::proof::LinkGrade::parse(&proof.link_grade)
            .unwrap_or(store::proof::LinkGrade::Assumed);
        if !stored.satisfies(*required) {
            return Err(ActionError::new(
                422,
                "gate_evidence_proof_link_grade",
                format!(
                    "proof {id} records link_grade {}; the gate requires at least {}",
                    stored.as_str(),
                    required.as_str()
                ),
            ));
        }
    }
    // A programme bundle is a set statement about its leaves, not a verdict about them
    // (#1472). Resolve every certificate the bundle names, so a `proven` bundle cannot launder
    // an `unproven` leaf.
    if proof.subject_type == "programme" {
        resolve_programme_leaves(&mut *conn, tenant, &proof).await?;
    }
    Ok(json!({
        "kind": "lean_proof",
        "id": proof.id,
        "spec_sha256": proof.spec_sha256,
        "certificate_sha256": proof.certificate_sha256,
    }))
}

/// Resolve every leaf certificate a programme bundle names (#1472).
///
/// The Lean bundle proves the leaves are the expected set with distinct digests; it does not prove
/// that any leaf is `proven`. This gate-side check does: each named certificate must exist in the
/// tenant, be `proven`, answer the same specification as the bundle, carry an intact digest and
/// facts, and not itself be a programme bundle (a nested bundle could hide unproven leaves).
async fn resolve_programme_leaves(
    conn: &mut PgConnection,
    tenant: store::TenantId,
    bundle: &store::proof::Proof,
) -> Result<(), ActionError> {
    let facts: Value = serde_json::from_str(&bundle.facts_canonical).map_err(|error| {
        tracing::error!(%error, "gate evidence: parse programme facts");
        ActionError::new(
            422,
            "gate_evidence_proof_facts",
            format!("proof {}: facts_canonical is not JSON", bundle.id),
        )
    })?;
    let leaves = crate::proof::programme::leaf_pairs(&facts).map_err(|detail| {
        ActionError::new(
            422,
            "gate_evidence_proof_leaf_shape",
            format!("proof {}: {detail}", bundle.id),
        )
    })?;
    for leaf in leaves {
        let row = store::proof::find_by_certificate_tx(
            &mut *conn,
            tenant,
            &leaf.certificate_sha256,
        )
        .await
        .map_err(|error| {
            tracing::error!(%error, "gate evidence: read programme leaf");
            ActionError::internal()
        })?
        .ok_or_else(|| {
            ActionError::new(
                422,
                "gate_evidence_proof_leaf_missing",
                format!(
                    "programme bundle {}: leaf {:?} names certificate {} which is not stored \
                         in this tenant",
                    bundle.id, leaf.slice, leaf.certificate_sha256
                ),
            )
        })?;
        if !row.is_proven() {
            return Err(ActionError::new(
                422,
                "gate_evidence_proof_leaf_unproven",
                format!(
                    "programme bundle {}: leaf {:?} names certificate {} with verdict {}; a \
                     release bundle needs every leaf proven",
                    bundle.id, leaf.slice, leaf.certificate_sha256, row.verdict
                ),
            ));
        }
        if row.subject_type == "programme" {
            return Err(ActionError::new(
                422,
                "gate_evidence_proof_leaf_nested",
                format!(
                    "programme bundle {}: leaf {:?} names another programme bundle; a bundle \
                     cannot be a leaf",
                    bundle.id, leaf.slice
                ),
            ));
        }
        if !row.digest_matches() {
            return Err(ActionError::new(
                422,
                "gate_evidence_proof_leaf_digest",
                format!(
                    "programme bundle {}: leaf {:?} certificate {} no longer describes its \
                     stored columns",
                    bundle.id, leaf.slice, leaf.certificate_sha256
                ),
            ));
        }
        if !row.facts_match() {
            return Err(ActionError::new(
                422,
                "gate_evidence_proof_leaf_facts",
                format!(
                    "programme bundle {}: leaf {:?} certificate {} facts no longer describe the \
                     stored facts",
                    bundle.id, leaf.slice, leaf.certificate_sha256
                ),
            ));
        }
        if row.spec_sha256 != bundle.spec_sha256 {
            return Err(ActionError::new(
                422,
                "gate_evidence_proof_leaf_spec",
                format!(
                    "programme bundle {}: leaf {:?} answers specification {}, not the bundle's {}",
                    bundle.id, leaf.slice, row.spec_sha256, bundle.spec_sha256
                ),
            ));
        }
    }
    Ok(())
}

/// Resolve every typed reference against its live row, refusing the whole request when one is
/// absent, not in a qualifying state, or of an unknown kind.
///
/// Qualifying state: a governed asset must be `approved`; a baseline must be `approved`
/// (`approved_by IS NOT NULL`); a `lean_proof` certificate must be `proven`, on the gate's
/// `spec_pin`, with a digest that still describes its own columns. `require` turns an empty list
/// into `gate_evidence_missing`.
///
/// `spec_pin` is the gate's pinned specification digest (#744). It is consulted only by the
/// `lean_proof` arm — the other kinds answer to their own columns — and a proof presented to a
/// gate with no pin is refused rather than accepted against an unnamed specification.
pub(crate) async fn resolve_evidence(
    conn: &mut PgConnection,
    tenant: store::TenantId,
    evidence: &[EvidenceRef],
    require: bool,
    required_kinds: &[String],
    spec_pin: Option<&str>,
    required_link_grade: Option<&store::proof::LinkGrade>,
) -> Result<Vec<Value>, ActionError> {
    // Validate the named kinds first: an unknown kind is a caller bug whether or not any evidence
    // was supplied, and it is the more precise refusal.
    for kind in required_kinds {
        if !EVIDENCE_KINDS.contains(&kind.as_str()) {
            return Err(ActionError::new(
                422,
                "gate_evidence_unknown_kind",
                format!(
                    "required_kinds names {kind:?}, which is not a typed evidence kind; use \
                     governed_asset, baseline or lean_proof"
                ),
            ));
        }
    }
    if require && evidence.is_empty() {
        // When the gate names what it requires, say so: "requires at least one reference" leaves
        // the caller guessing which one.
        return Err(match required_kinds.first() {
            Some(kind) => missing_required_kind(kind),
            None => ActionError::new(
                422,
                "gate_evidence_missing",
                "this gate requires at least one typed evidence reference",
            ),
        });
    }
    let mut stored = Vec::with_capacity(evidence.len());
    for item in evidence {
        match item.kind.as_str() {
            "governed_asset" => {
                let asset = store::governance::get_asset_tx(&mut *conn, tenant, item.id)
                    .await
                    .map_err(|error| {
                        tracing::error!(%error, "gate evidence: read governed asset");
                        ActionError::internal()
                    })?
                    .ok_or_else(|| {
                        ActionError::new(
                            422,
                            "gate_evidence_not_found",
                            format!("no governed asset {} in this tenant", item.id),
                        )
                    })?;
                if asset.status != AssetStatus::Approved {
                    return Err(ActionError::new(
                        422,
                        "gate_evidence_not_live",
                        format!(
                            "governed asset {} is {}; a gate needs an approved asset",
                            item.id,
                            asset.status.as_str()
                        ),
                    ));
                }
            }
            "baseline" => {
                let baseline = store::spine::get_baseline_tx(&mut *conn, tenant, item.id)
                    .await
                    .map_err(|error| {
                        tracing::error!(%error, "gate evidence: read baseline");
                        ActionError::internal()
                    })?
                    .ok_or_else(|| {
                        ActionError::new(
                            422,
                            "gate_evidence_not_found",
                            format!("no baseline {} in this tenant", item.id),
                        )
                    })?;
                if baseline.approved_by.is_none() {
                    return Err(ActionError::new(
                        422,
                        "gate_evidence_not_live",
                        format!(
                            "baseline {} is not approved; a gate needs the approved baseline",
                            item.id
                        ),
                    ));
                }
            }
            "lean_proof" => {
                let entry =
                    resolve_lean_proof(&mut *conn, tenant, item.id, spec_pin, required_link_grade)
                        .await?;
                stored.push(entry);
                continue;
            }
            other => {
                return Err(ActionError::new(
                    422,
                    "gate_evidence_unknown_kind",
                    format!(
                        "evidence kind {other:?} is not typed; use governed_asset, baseline or \
                         lean_proof (the architecture_contract kind lands with T9)"
                    ),
                ));
            }
        }
        stored.push(json!({ "kind": item.kind, "id": item.id }));
    }

    // `require` alone only refuses an *empty* list, so a caller that supplies some other evidence
    // and omits the proof is still accepted — advisory, not a gate. §5.4: a gate that cannot
    // refuse a defect is broken. A required kind names what must be present.
    for kind in required_kinds {
        if !stored
            .iter()
            .any(|item| item.get("kind").and_then(Value::as_str) == Some(kind.as_str()))
        {
            return Err(missing_required_kind(kind));
        }
    }
    Ok(stored)
}

/// The typed evidence kinds a gate can carry; `architecture_contract` lands with T9.
const EVIDENCE_KINDS: [&str; 3] = ["governed_asset", "baseline", "lean_proof"];

/// The PM's binding check: an active binding of an active job whose key is `pm`.
async fn assert_pm(
    conn: &mut PgConnection,
    tenant: store::TenantId,
    binding_id: Uuid,
) -> Result<(), ActionError> {
    let binding =
        match store::organisation::job_binding_get_tx(&mut *conn, tenant, binding_id).await {
            Ok(binding) => binding,
            Err(store::organisation::OrganisationStoreError::NotFound(_)) => {
                return Err(ActionError::new(
                    403,
                    "not_pm_job",
                    "the job binding is unknown in this tenant",
                ));
            }
            Err(other) => {
                tracing::error!(error = %other, "pm: read binding");
                return Err(ActionError::internal());
            }
        };
    let job = store::organisation::job_get_tx(&mut *conn, tenant, binding.job_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "pm: read job");
            ActionError::internal()
        })?;
    if !job.job_key.eq_ignore_ascii_case(PM_JOB_KEY)
        || job.status != "active"
        || binding.status != "active"
    {
        return Err(ActionError::new(
            403,
            "not_pm_job",
            format!(
                "binding {binding_id} is not an active PM binding (job {:?} is {})",
                job.job_key, job.status
            ),
        ));
    }
    Ok(())
}

/// Insert one approval and return its id.
///
/// The tenant's gate policy row (`approval_policies.set` on the gate's name) is the floor: the
/// caller may ask for more decisions, never fewer. The row's approver kind and the floor it set
/// are recorded on the approval, which is what the decide path reads.
///
/// `pub(crate)`: `projects.charter` (the existing-project charter path) opens the same gate
/// `pm.charter` opens, and must not grow a second approval writer.
pub(crate) async fn open_gate(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    project_id: Uuid,
    gate: &str,
    kind: &str,
    requested_decisions: Option<u16>,
    mut meta: Value,
) -> Result<Uuid, ActionError> {
    // An absent row is the strict default (one human decision), never a waiver. A row this
    // build cannot parse is treated the same way: the gate opens at the default, and the decide
    // path independently refuses a non-human decider it cannot authorise.
    let (policy, source) = match store::approval_policy::get(&mut *conn, ctx.tenant, gate).await {
        Ok(Some(policy)) => (policy, "tenant"),
        Ok(None) => (
            store::approval_policy::ApprovalPolicy::default_for(gate),
            "default",
        ),
        Err(store::approval_policy::ApprovalPolicyStoreError::Database(error)) => {
            tracing::error!(%error, "pm: read gate policy");
            return Err(ActionError::internal());
        }
        Err(other) => {
            // A row the build cannot parse is a configuration fault, not a waiver: falling back
            // to the default would let a corrupted row lower the tenant's floor silently.
            tracing::error!(%other, gate, "pm: unreadable gate policy");
            return Err(ActionError::internal());
        }
    };
    let floor = policy.required_decisions;
    // ⛔ A caller may raise the quorum, never lower the tenant's floor.
    let required_decisions = requested_decisions.unwrap_or(floor).max(floor);
    let Some(meta) = meta.as_object_mut() else {
        tracing::error!(gate, "pm: gate meta is not an object");
        return Err(ActionError::internal());
    };
    meta.insert(
        "approver_kind".to_owned(),
        json!(policy.approver_kind.as_str()),
    );
    meta.insert(
        "gate_policy".to_owned(),
        json!({"source": source, "floor": floor}),
    );
    let mut approval = NewApproval::new(gate, kind);
    approval.project_id = Some(project_id);
    approval.required_decisions = required_decisions;
    approval.requested_by = Some(ctx.actor_id);
    approval.meta = Value::Object(std::mem::take(meta));
    let record = store::approval::insert_approval_tx(&mut *conn, ctx.tenant, &approval)
        .await
        .map_err(|error| match error {
            store::ApprovalStoreError::ClosureGateReserved { .. } => {
                crate::control::approval_error(error, ctx.action)
            }
            error => {
                tracing::error!(%error, "pm: open gate");
                ActionError::internal()
            }
        })?;
    Ok(record.id)
}

/// The newest approved charter gate of the project that carries its planning and its closing.
///
/// A gate that names its charter took effect when it was decided: the charter was approved then,
/// and stays so. One that names none has its first effect here, so an agent role's decision on it
/// counts only while its setting stands (conveyor#4717).
pub(crate) async fn standing_charter_gate(
    conn: &mut PgConnection,
    tenant: store::TenantId,
    project_id: Uuid,
) -> Result<Option<Uuid>, ActionError> {
    let gates: Vec<(Uuid, Value)> = sqlx::query_as(
        "SELECT id, meta FROM approval WHERE tenant_id = $1 AND project_id = $2 \
         AND gate = 'charter' AND status = 'approved' ORDER BY created_at DESC, id DESC",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .fetch_all(&mut *conn)
    .await
    .map_err(|error| {
        tracing::error!(%error, "pm: read the charter gates");
        ActionError::internal()
    })?;
    for (id, meta) in gates {
        let names_its_charter = meta
            .get("charter_asset_id")
            .and_then(Value::as_str)
            .is_some_and(|raw| raw.parse::<Uuid>().is_ok());
        if names_its_charter
            || store::approval::agent_decisions_stand_tx(&mut *conn, tenant, id)
                .await
                .map_err(|error| {
                    tracing::error!(%error, "pm: read whether the charter decision stands");
                    ActionError::internal()
                })?
        {
            return Ok(Some(id));
        }
    }
    Ok(None)
}

/// The newest gate of `gate` on the project, with its status, optionally only those created
/// after `since`.
///
/// The closure gate is per lifecycle: a reopened project's old closure gate is older than its
/// `reopened_at` and must not authorise the new close. The same read also lets a closure
/// request refuse a second pending gate instead of opening one beside it.
///
/// A closure gate that names no closure asset was not opened by `projects.close_request` and
/// cannot close anything, so it does not hide the gate that can. A rejected one does count: a
/// decision refused the closure, and an older approval must not close the project after that. For
/// a gate that names its asset every status counts.
pub(crate) async fn latest_gate_tx(
    conn: &mut PgConnection,
    tenant: store::TenantId,
    project_id: Uuid,
    gate: &str,
    since: Option<chrono::DateTime<chrono::Utc>>,
) -> Result<Option<(Uuid, String)>, ActionError> {
    let row: Option<(Uuid, String)> = sqlx::query_as(
        "SELECT id, status FROM approval
          WHERE tenant_id = $1 AND project_id = $2 AND gate = $3
            AND ($4::timestamptz IS NULL OR created_at > $4)
            AND ($3 <> 'closure' OR status = 'rejected' OR meta->>'closure_asset_id' IS NOT NULL)
          ORDER BY created_at DESC, id DESC LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .bind(gate)
    .bind(since)
    .fetch_optional(&mut *conn)
    .await
    .map_err(|error| {
        tracing::error!(%error, "pm: read the newest gate");
        ActionError::internal()
    })?;
    Ok(row)
}

/// Refuse while a closure gate on the project waits for its decision, with a closure asset or
/// without one.
pub(crate) async fn refuse_pending_closure_gate_tx(
    conn: &mut PgConnection,
    tenant: store::TenantId,
    project_id: Uuid,
    since: Option<chrono::DateTime<chrono::Utc>>,
) -> Result<(), ActionError> {
    let pending: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM approval
          WHERE tenant_id = $1 AND project_id = $2 AND gate = 'closure' AND status = 'pending'
            AND ($3::timestamptz IS NULL OR created_at > $3))",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .bind(since)
    .fetch_one(&mut *conn)
    .await
    .map_err(|error| {
        tracing::error!(%error, "pm: read the pending closure gates");
        ActionError::internal()
    })?;
    if pending {
        return Err(ActionError::new(
            409,
            "closure_gate_pending",
            "a closure gate on the project is pending; it must be decided first",
        ));
    }
    Ok(())
}

/// Refuse while the project holds any closure gate of this lifecycle, whatever its status.
///
/// For a standalone project whose closure gates all name no closure asset: none of them can
/// authorise the close, and one that was approved, expired or voided is not the absence of a
/// closure decision.
pub(crate) async fn refuse_unsettled_closure_gate_tx(
    conn: &mut PgConnection,
    tenant: store::TenantId,
    project_id: Uuid,
    since: Option<chrono::DateTime<chrono::Utc>>,
) -> Result<(), ActionError> {
    refuse_pending_closure_gate_tx(&mut *conn, tenant, project_id, since).await?;
    let status: Option<String> = sqlx::query_scalar(
        "SELECT status FROM approval
          WHERE tenant_id = $1 AND project_id = $2 AND gate = 'closure'
            AND ($3::timestamptz IS NULL OR created_at > $3)
          ORDER BY created_at DESC, id DESC LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .bind(since)
    .fetch_optional(&mut *conn)
    .await
    .map_err(|error| {
        tracing::error!(%error, "pm: read the closure gates");
        ActionError::internal()
    })?;
    match status.as_deref() {
        None => Ok(()),
        Some("approved") => Err(ActionError::new(
            409,
            "closure_asset_missing",
            "the closure gate does not name the closure asset it authorises",
        )),
        Some(status) => Err(ActionError::new(
            409,
            "closure_gate_pending",
            format!("the closure gate is {status}; it does not authorise the close"),
        )),
    }
}

/// `pm.charter` — create the project, its charter and the charter gate.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PmCharterIn {
    /// The PM's active job binding.
    pub job_binding_id: Uuid,
    /// The project's title.
    pub title: String,
    /// The charter body.
    pub charter: String,
    /// An explicit project key; derived from the title when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// The project type the board matrix uses.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_type_code: Option<String>,
    /// The request card this charter answers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card_id: Option<Uuid>,
}

/// `pm.charter`'s result.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PmCharterOut {
    /// The new project.
    pub project_id: Uuid,
    /// The project key.
    pub key: String,
    /// The charter asset.
    pub charter_asset_id: Uuid,
    /// The charter gate.
    pub approval_id: Uuid,
}

#[crate::action(
    name = "pm.charter",
    version = 1,
    kind = "internal",
    scopes = ["projects:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn pm_charter(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PmCharterIn,
) -> Result<HandlerOutput<PmCharterOut>, ActionError> {
    assert_pm(&mut *tx, ctx.tenant, input.job_binding_id).await?;
    let title = input.title.trim();
    if title.is_empty() {
        return Err(ActionError::new(422, "required", "title must not be empty"));
    }
    let key = match input.key.as_deref() {
        Some(raw) => raw.trim().to_ascii_uppercase(),
        None => store::project::derive_project_key_tx(&mut *tx, ctx.tenant, title)
            .await
            .map_err(|error| {
                tracing::error!(%error, "pm.charter: derive key");
                ActionError::internal()
            })?,
    };
    let project = store::project::insert_project_tx(
        &mut *tx,
        ctx.tenant,
        &store::project::NewProject {
            key: key.clone(),
            name: title.to_owned(),
            description: String::new(),
            status: Some("active".to_owned()),
            programme_id: None,
            portfolio_id: None,
            tranche_id: None,
            project_type_code: input.project_type_code,
            phase_code: None,
            owner_user_id: Some(ctx.actor_id),
            repo_url: None,
            meta: json!({ "pm_job_binding_id": input.job_binding_id.to_string() }),
        },
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "pm.charter: insert project");
        ActionError::internal()
    })?;
    // Materialise the nine ADM phase nodes for project_type_code = "architecture" and for a
    // project declaring meta.adm_phase.
    store::architecture::materialise_adm_phases_for_project_tx(
        &mut *tx,
        ctx.tenant,
        project.id,
        project.project_type_code.as_deref(),
        &project.meta,
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "pm.charter: materialise architecture phases");
        ActionError::internal()
    })?;
    insert_board_from_template(&mut *tx, &ctx, project.id, None).await?;
    insert_start_card_and_run(&mut *tx, &ctx, project.id).await?;

    let mut charter = NewAsset::new(
        AssetKind::Charter,
        format!("{key}-CHARTER"),
        format!("Charter — {title}"),
    );
    charter.body = input.charter;
    charter.project_id = Some(project.id);
    charter.owner_user_id = Some(ctx.actor_id);
    charter.author_id = Some(ctx.actor_id);
    let asset = store::governance::insert_asset_tx(&mut *tx, ctx.tenant, &charter)
        .await
        .map_err(|error| {
            tracing::error!(%error, "pm.charter: insert charter");
            ActionError::internal()
        })?;
    let approval_id = open_gate(
        &mut *tx,
        &ctx,
        project.id,
        "charter",
        "pm",
        None,
        json!({
            "charter_asset_id": asset.id.to_string(),
            "description": format!("Approve the charter for {}", project.key),
            "request_card_id": input.card_id.map(|id| id.to_string()),
        }),
    )
    .await?;
    Ok(HandlerOutput::created(PmCharterOut {
        project_id: project.id,
        key: project.key,
        charter_asset_id: asset.id,
        approval_id,
    }))
}

/// One WBS node in `pm.plan`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PmWbsNode {
    /// `phase | deliverable | work_package | milestone`.
    pub kind: String,
    /// The node's title.
    pub title: String,
    /// The card a `work_package` node executes. Required for that kind — a work package with no
    /// card has no path to the work (SPEC_V2 §5.1, v1-p5-5) — and ignored for the other kinds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card_id: Option<Uuid>,
    /// The index (in this array) of the parent node.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_index: Option<usize>,
    /// The four WSJF inputs; all default to zero/one.
    #[serde(default)]
    pub business_value: i32,
    /// Time criticality.
    #[serde(default)]
    pub time_criticality: i32,
    /// Risk reduction.
    #[serde(default)]
    pub risk_reduction: i32,
    /// The job size; defaults to 1 and must be positive.
    #[serde(default)]
    pub job_size: Option<i32>,
}

/// `pm.plan` — the WBS and the scope baseline, after the charter gate.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PmPlanIn {
    /// The PM's active job binding.
    pub job_binding_id: Uuid,
    /// The project.
    pub project_id: Uuid,
    /// The WBS, parents before children.
    pub wbs: Vec<PmWbsNode>,
    /// `scope | schedule | cost`; `scope` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub baseline_kind: Option<String>,
    /// The approved change request that names the baseline this plan replaces (§6.1). Required
    /// when the project already holds an approved baseline of `baseline_kind`; an initial
    /// baseline needs none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub change_id: Option<Uuid>,
}

/// `pm.plan`'s result.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PmPlanOut {
    /// The baseline row.
    pub baseline_id: Uuid,
    /// The WBS node ids, in input order.
    pub wbs_ids: Vec<Uuid>,
    /// The baseline gate.
    pub approval_id: Uuid,
}

#[crate::action(
    name = "pm.plan",
    version = 1,
    kind = "internal",
    scopes = ["projects:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn pm_plan(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PmPlanIn,
) -> Result<HandlerOutput<PmPlanOut>, ActionError> {
    assert_pm(&mut *tx, ctx.tenant, input.job_binding_id).await?;
    plan_project(
        tx,
        &ctx,
        input.project_id,
        input.wbs,
        input.baseline_kind,
        input.change_id,
    )
    .await
}

/// `projects.baseline` — the charter-gated plan without a PM job binding.
///
/// `pm.plan` is the PM's route and requires an active PM binding. A programme actor baselining a
/// chartered project has no PM binding, which is why the programme had zero project baselines.
/// Both routes take the same charter gate and open the same baseline approval.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProjectBaselineIn {
    /// The project.
    pub project_id: Uuid,
    /// The WBS, parents before children.
    pub wbs: Vec<PmWbsNode>,
    /// `scope | schedule | cost`; `scope` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub baseline_kind: Option<String>,
    /// The approved change request that names the baseline this plan replaces (§6.1); required
    /// only when the project already holds an approved baseline of `baseline_kind`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub change_id: Option<Uuid>,
}

#[crate::action(
    name = "projects.baseline",
    version = 1,
    kind = "internal",
    scopes = ["projects:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn projects_baseline(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProjectBaselineIn,
) -> Result<HandlerOutput<PmPlanOut>, ActionError> {
    plan_project(
        tx,
        &ctx,
        input.project_id,
        input.wbs,
        input.baseline_kind,
        input.change_id,
    )
    .await
}

/// `pm.baseline` — the PM's route to the charter-gated WBS and baseline (§10.4).
///
/// Shares `plan_project` with `pm.plan` and `projects.baseline`: the PM job binding is required,
/// the charter gate must be approved, and replacing an approved baseline requires an approved
/// change request. No second baseline path is introduced.
#[crate::action(
    name = "pm.baseline",
    version = 1,
    kind = "internal",
    scopes = ["projects:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn pm_baseline(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PmPlanIn,
) -> Result<HandlerOutput<PmPlanOut>, ActionError> {
    assert_pm(&mut *tx, ctx.tenant, input.job_binding_id).await?;
    plan_project(
        tx,
        &ctx,
        input.project_id,
        input.wbs,
        input.baseline_kind,
        input.change_id,
    )
    .await
}

/// The charter-gated plan shared by `pm.plan` and `projects.baseline`: WBS nodes, the baseline
/// and its approval, all in the caller's transaction.
async fn plan_project(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    project_id: Uuid,
    wbs: Vec<PmWbsNode>,
    baseline_kind: Option<String>,
    change_id: Option<Uuid>,
) -> Result<HandlerOutput<PmPlanOut>, ActionError> {
    let charter_gate = standing_charter_gate(&mut *tx, ctx.tenant, project_id).await?;
    let Some(_charter_gate) = charter_gate else {
        return Err(ActionError::new(
            409,
            "charter_not_approved",
            "the charter gate must be approved before the project can be planned",
        ));
    };
    let kind = baseline_kind.unwrap_or_else(|| "scope".to_owned());
    if !matches!(kind.as_str(), "scope" | "schedule" | "cost") {
        return Err(ActionError::new(
            422,
            "unknown_kind",
            "baseline_kind must be scope, schedule or cost",
        ));
    }
    // §6.1: replacing an approved baseline needs a named, approved change request. The guard
    // runs BEFORE the WBS inserts so a refused re-plan writes nothing — no duplicate WBS.
    crate::spine::baseline_change_guard(&mut *tx, ctx, project_id, &kind, change_id).await?;
    let mut wbs_ids = Vec::with_capacity(wbs.len());
    for node in &wbs {
        let parent_id = match node.parent_index {
            Some(index) => Some(*wbs_ids.get(index).ok_or_else(|| {
                ActionError::new(
                    422,
                    "parent_index_invalid",
                    "parent_index must name an earlier node in the same plan",
                )
            })?),
            None => None,
        };
        // v1-p5-5 (SPEC_V2 §5.1): a work-package node names the card that executes it; every
        // other kind has no executor and stores none.
        let card_id = if node.kind.trim() == WbsKind::WorkPackage.as_str() {
            Some(node.card_id.ok_or_else(|| {
                crate::spine::spine_error(PlanStoreError::CardRequired, ctx.action)
            })?)
        } else {
            None
        };
        let row = store::spine::insert_wbs_tx(
            &mut *tx,
            ctx.tenant,
            &NewWbsNode {
                project_id,
                parent_id,
                position: None,
                kind: node.kind.clone(),
                title: node.title.clone(),
                body: String::new(),
                acceptance: Value::Array(Vec::new()),
                card_id,
                inputs: WsjfInputs {
                    business_value: node.business_value,
                    time_criticality: node.time_criticality,
                    risk_reduction: node.risk_reduction,
                    job_size: node.job_size.unwrap_or(1),
                },
                meta: Value::Object(serde_json::Map::new()),
            },
        )
        .await
        .map_err(|error| {
            tracing::error!(%error, "pm.plan: insert wbs");
            ActionError::internal()
        })?;
        wbs_ids.push(row.id);
    }
    // Reconcile the ADM phase nodes: a plan for an architecture-governed project (type
    // architecture or meta.adm_phase declared) carries the nine phase nodes exactly once.
    if let Some(project) = store::project::get_project_tx(&mut *tx, ctx.tenant, project_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "pm.plan: read project for ADM phases");
            ActionError::internal()
        })?
    {
        store::architecture::materialise_adm_phases_for_project_tx(
            &mut *tx,
            ctx.tenant,
            project.id,
            project.project_type_code.as_deref(),
            &project.meta,
        )
        .await
        .map_err(|error| {
            tracing::error!(%error, "pm.plan: materialise ADM phases");
            ActionError::internal()
        })?;
    }
    let baseline =
        crate::spine::take_baseline_linked(&mut *tx, ctx, project_id, &kind, change_id).await?;
    // H5 (anchor #4725): a re-baseline's approval request names the change that caused it, so
    // the closure gate can tell a compliant re-baseline from an unapproved scope rewrite.
    let mut gate_meta = json!({
        "baseline_id": baseline.id.to_string(),
        "description": format!("Approve the {kind} baseline"),
    });
    if let Some(change_id) = change_id {
        gate_meta["change_id"] = Value::String(change_id.to_string());
    }
    let approval_id =
        open_gate(&mut *tx, ctx, project_id, "baseline", "pm", None, gate_meta).await?;
    Ok(HandlerOutput::created(PmPlanOut {
        baseline_id: baseline.id,
        wbs_ids,
        approval_id,
    }))
}

/// `pm.route_gate` — open a project gate with typed evidence.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PmGateIn {
    /// The PM's active job binding.
    pub job_binding_id: Uuid,
    /// The project the gate belongs to.
    pub project_id: Uuid,
    /// The gate name (e.g. `design`). `closure` is refused: `projects.close_request` opens it.
    pub gate: String,
    /// The gate's kind.
    pub kind: String,
    /// How many distinct approvals resolve it; defaults to one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub required_decisions: Option<u16>,
    /// The typed evidence the gate resolves against. §5.4: a gate with no evidence is refused
    /// (`422 gate_evidence_missing`); the only opt-out is [`Self::evidence_waiver`].
    #[serde(default)]
    pub evidence: Vec<EvidenceRef>,
    /// Why this gate carries no evidence — the explicit §5.4 override.
    ///
    /// A gate is required to name the artefact or run it judges. There is no boolean that turns
    /// that off: the one override is this non-empty reason, which is stored on the approval
    /// (`meta.evidence_waiver`) so the override is a row the governance audit reads, not a
    /// caller's unrecorded flag.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evidence_waiver: Option<String>,
    /// Refuse an empty evidence list when true.
    #[serde(default)]
    pub require_evidence: bool,
    /// Evidence kinds this gate refuses to open without (#746).
    ///
    /// `require_evidence` only refuses an *empty* list; a caller that omits the proof is still
    /// accepted, which makes the gate advisory. Naming a kind here is what makes it required.
    #[serde(default)]
    pub required_kinds: Vec<String>,
    /// What is being asked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The specification digest a `lean_proof` evidence item must answer (#744).
    ///
    /// Stored in the gate's `meta` beside the resolved evidence, so a reader can see what the
    /// certificate was checked against rather than trusting that it was checked against
    /// something.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pinned_spec_sha256: Option<String>,
    /// The weakest link grade a `lean_proof` evidence item may carry (#2335): `assumed`,
    /// `traced` or `extracted`. Unset keeps today's behaviour (no link-grade check).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub required_link_grade: Option<String>,
}

/// `pm.route_gate`'s result.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PmGateOut {
    /// The gate.
    pub approval_id: Uuid,
}

#[crate::action(
    name = "pm.route_gate",
    version = 1,
    kind = "internal",
    scopes = ["projects:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn pm_route_gate(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PmGateIn,
) -> Result<HandlerOutput<PmGateOut>, ActionError> {
    assert_pm(&mut *tx, ctx.tenant, input.job_binding_id).await?;
    let gate = input.gate.trim();
    if gate.is_empty() {
        return Err(ActionError::new(422, "required", "gate must not be empty"));
    }
    let kind = input.kind.trim();
    if kind.is_empty() {
        return Err(ActionError::new(422, "required", "kind must not be empty"));
    }
    let required = input.required_decisions.unwrap_or(1);
    if !(1..=255).contains(&required) {
        return Err(ActionError::new(
            422,
            "invalid_value",
            "required_decisions must be between 1 and 255",
        ));
    }
    // T9 (SPEC_V2 §8.1, D63): a delivery project cannot pass its design gate without the live
    // architecture contract that governs it. The refusal writes no approval row.
    if gate == "design" {
        store::architecture::assert_phase_g_tx(&mut *tx, ctx.tenant, input.project_id)
            .await
            .map_err(|error| match error {
                store::architecture::ArchitectureStoreError::Database(error) => {
                    store_error(error, ctx.action)
                }
                store::architecture::ArchitectureStoreError::Illegal(
                    store::architecture::ArchitectureRule::ContractNotLive(status),
                ) => ActionError::new(
                    409,
                    "architecture_contract_not_live",
                    format!("the delivery project's architecture contract is not live: {status}"),
                ),
                store::architecture::ArchitectureStoreError::Illegal(
                    store::architecture::ArchitectureRule::ComplianceReviewMissing,
                ) => ActionError::new(
                    409,
                    "architecture_review_missing",
                    "the delivery project's live delivery contract has no Phase-G compliance review",
                ),
                store::architecture::ArchitectureStoreError::Illegal(
                    store::architecture::ArchitectureRule::ComplianceWaiverMissing,
                ) => ActionError::new(
                    409,
                    "architecture_review_non_conformant",
                    "the Phase-G compliance review is non-conformant; an active waiver is required",
                ),
                store::architecture::ArchitectureStoreError::Illegal(
                    store::architecture::ArchitectureRule::StatementOfIntentMissing,
                ) => ActionError::new(
                    409,
                    "architecture_soi_missing",
                    "the delivery project has no live statement_of_intent contract for Phase G",
                ),
                _ => ActionError::new(
                    409,
                    "architecture_contract_missing",
                    "the delivery project has no live architecture contract",
                ),
            })?;
    }
    // SPEC_V2 §5.4: a gate with no evidence is refused. The one override is an explicit,
    // recorded waiver reason; a caller's flag alone cannot open an evidence-less gate.
    let waiver = input
        .evidence_waiver
        .as_deref()
        .map(str::trim)
        .filter(|reason| !reason.is_empty());
    if input.evidence.is_empty() && waiver.is_none() {
        return Err(ActionError::new(
            422,
            "gate_evidence_missing",
            "a gate needs at least one typed evidence reference; pass `evidence`, or record an \
             explicit `evidence_waiver` reason (the waiver is stored on the approval)",
        ));
    }
    let required_link_grade = input
        .required_link_grade
        .as_deref()
        .map(|raw| {
            store::proof::LinkGrade::parse(raw.trim()).ok_or_else(|| {
                ActionError::new(
                    422,
                    "gate_evidence_link_grade_unknown",
                    "required_link_grade is `assumed`, `traced` or `extracted`",
                )
            })
        })
        .transpose()?;
    let evidence = resolve_evidence(
        &mut *tx,
        ctx.tenant,
        &input.evidence,
        input.require_evidence && waiver.is_none(),
        if waiver.is_none() {
            &input.required_kinds
        } else {
            &[]
        },
        input.pinned_spec_sha256.as_deref(),
        required_link_grade.as_ref(),
    )
    .await?;
    let mut meta = json!({
        "description": input.description,
        "evidence": evidence,
    });
    if let Some(reason) = waiver {
        // The override is recorded where the governance audit reads it (§5.4).
        meta["evidence_waiver"] = json!(reason);
    }
    if let Some(pin) = input.pinned_spec_sha256.as_deref() {
        meta["pinned_spec_sha256"] = Value::String(pin.to_owned());
    }
    if let Some(required) = required_link_grade.as_ref() {
        meta["required_link_grade"] = json!(required.as_str());
    }
    let approval_id = open_gate(
        &mut *tx,
        &ctx,
        input.project_id,
        gate,
        kind,
        Some(required),
        meta,
    )
    .await?;
    Ok(HandlerOutput::created(PmGateOut { approval_id }))
}

/// `pm.close` — the PM's close, after the closure gate. The closure request (the draft asset
/// and the gate) is `projects.close_request`; this action passes the one close gate and closes.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PmCloseIn {
    /// The PM's active job binding.
    pub job_binding_id: Uuid,
    /// The project.
    pub project_id: Uuid,
    /// The PM's closing narrative; recorded as the close reason when `reason` is absent.
    pub closure: String,
    /// Why the project closes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// `pm.close`'s result.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PmCloseOut {
    /// The closed project.
    pub project_id: Uuid,
    /// The project's status after the close.
    pub status: String,
    /// The closure asset.
    pub closure_asset_id: Uuid,
}

/// `pm.close`'s approval target: what the gate authorises, computed from the input alone.
fn target_pm_close(input: &PmCloseIn) -> Result<String, String> {
    Ok(format!(
        "job_binding/{}/project/{}/close",
        input.job_binding_id, input.project_id
    ))
}

#[crate::action(
    name = "pm.close",
    version = 1,
    kind = "internal",
    scopes = ["projects:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "destructive",
    confirm = "none",
    tenancy = "tenant",
    approval_target = "target_pm_close",
)]
async fn pm_close(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PmCloseIn,
) -> Result<HandlerOutput<PmCloseOut>, ActionError> {
    assert_pm(&mut *tx, ctx.tenant, input.job_binding_id).await?;
    // The row stays locked until the close is written: the project the gate judges is the
    // project that closes, and a reopening cannot commit in between (anchor #4725).
    let project = store::project::lock_project_tx(&mut *tx, ctx.tenant, input.project_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "pm.close: read project");
            ActionError::internal()
        })?
        .ok_or_else(|| ActionError::resource_not_found("project"))?;
    if matches!(project.status.as_str(), "closed" | "archived") {
        return Err(ActionError::new(
            409,
            "conflict",
            format!(
                "project {} is {}; only an open project can be closed",
                project.id, project.status
            ),
        ));
    }
    let since = crate::programme::reopened_at(&project)?;
    let (gate_id, _gate_status) = latest_gate_tx(
        &mut *tx, ctx.tenant, project.id, "closure", since,
    )
    .await?
    .ok_or_else(|| {
        ActionError::new(
            409,
            "closure_gate_missing",
            "the closure gate must be requested and approved before the PM may close the project",
        )
    })?;
    let gate = store::approval::get_approval_tx(&mut *tx, ctx.tenant, gate_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "pm.close: read the closure gate");
            ActionError::internal()
        })?
        .ok_or_else(|| {
            ActionError::new(
                409,
                "closure_gate_missing",
                "the closure gate is no longer readable",
            )
        })?;
    let closure_asset_id = gate
        .meta
        .get("closure_asset_id")
        .and_then(Value::as_str)
        .and_then(|raw| raw.parse::<Uuid>().ok())
        .ok_or_else(|| {
            ActionError::new(
                409,
                "closure_asset_missing",
                "the closure gate does not name the closure asset it authorises",
            )
        })?;
    // The one close gate: the tranche, the published outputs, the distinct closure decision,
    // the approved closure asset, the charter, the baseline and (for a delivery project) the
    // board-approved live contract and its Phase-G review.
    crate::programme::assert_project_can_close(&mut *tx, ctx.tenant, input.project_id).await?;
    crate::programme::assert_close_approval_current(&mut *tx, &ctx, &project).await?;
    let closed = store::project::close_project_tx(
        &mut *tx,
        ctx.tenant,
        input.project_id,
        input.reason.as_deref().or(Some(input.closure.as_str())),
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "pm.close: close");
        ActionError::internal()
    })?;
    let Some(closed) = closed else {
        return Err(ActionError::new(
            409,
            "conflict",
            "only an open project can be closed",
        ));
    };
    // The row is not the whole close: a consumer subscribed to the project aggregate must see
    // it, so the event is appended in the same transaction as the status change (v1-project-1).
    let event = store::NewEvent {
        topic: format!("project:{}", project.id),
        event_type: "project.updated".to_owned(),
        aggregate_type: "project".to_owned(),
        aggregate_id: project.id,
        payload: json!({"id": project.id, "changed": ["status"]}),
        correlation_id: None,
        causation_id: None,
    };
    store::outbox::append_occurrence(&mut *tx, ctx.tenant, &event)
        .await
        .map_err(|error| {
            tracing::error!(%error, "pm.close: append project event");
            ActionError::internal()
        })?;
    Ok(HandlerOutput::created(PmCloseOut {
        project_id: closed.id,
        status: closed.status,
        closure_asset_id,
    }))
}

/// `pm.get` — the PM's view: project, charter, WBS, baselines and gates.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PmGetIn {
    /// The project.
    pub project_id: Uuid,
}

/// `pm.get`'s result.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PmGetOut {
    /// The project row.
    pub project: Value,
    /// The charter asset, when one exists.
    pub charter_asset_id: Option<Uuid>,
    /// The WBS.
    pub wbs: Value,
    /// The baselines.
    pub baselines: Value,
    /// The gates.
    pub gates: Value,
}

#[crate::action(
    name = "pm.get",
    version = 1,
    kind = "internal",
    scopes = ["projects:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn pm_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PmGetIn,
) -> Result<HandlerOutput<PmGetOut>, ActionError> {
    let project = store::project::get_project_tx(&mut *tx, ctx.tenant, input.project_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "pm.get: read project");
            ActionError::internal()
        })?
        .ok_or_else(|| ActionError::resource_not_found("project"))?;
    let wbs = store::spine::list_wbs_tx(&mut *tx, ctx.tenant, input.project_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "pm.get: wbs");
            ActionError::internal()
        })?;
    let baselines = store::spine::list_baselines_tx(&mut *tx, ctx.tenant, input.project_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "pm.get: baselines");
            ActionError::internal()
        })?;
    let gates: Vec<(Uuid, String, String)> = sqlx::query_as(
        "SELECT id, gate, status FROM approval WHERE tenant_id = $1 AND project_id = $2 \
         ORDER BY created_at DESC, id DESC",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(input.project_id)
    .fetch_all(&mut *tx)
    .await
    .map_err(|error| {
        tracing::error!(%error, "pm.get: gates");
        ActionError::internal()
    })?;
    let charter_asset_id: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM governed_asset WHERE tenant_id = $1 AND project_id = $2 \
         AND kind = 'charter' ORDER BY created_at DESC, id DESC LIMIT 1",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(input.project_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|error| {
        tracing::error!(%error, "pm.get: charter");
        ActionError::internal()
    })?;
    Ok(HandlerOutput::ok(PmGetOut {
        project: json!({ "id": project.id, "key": project.key, "name": project.name,
                         "status": project.status, "version": project.version }),
        charter_asset_id,
        wbs: json!(
            wbs.iter()
                .map(|node| json!({
                    "id": node.id, "kind": node.kind, "title": node.title, "status": node.status,
                }))
                .collect::<Vec<_>>()
        ),
        baselines: json!(
            baselines
                .iter()
                .map(|row| json!({
                    "id": row.id, "kind": row.kind, "approved_by": row.approved_by,
                    "change_id": row.change_id, "taken_at": row.taken_at,
                }))
                .collect::<Vec<_>>()
        ),
        gates: json!(
            gates
                .iter()
                .map(|(id, gate, status)| json!({
                    "id": id, "gate": gate, "status": status,
                }))
                .collect::<Vec<_>>()
        ),
    }))
}

/// `pm.status` — the PM's status report: a draft governed asset computed from the live row.
///
/// §6.1 lists the status report among the PM's outputs. The body is not free prose: it is
/// recomputed from the project, its WBS, every baseline, every gate and the open changes, and
/// the caller's narrative sits beside those citations. The asset is written `draft` — the
/// report is gated and versioned like every governed artefact, never published by this action.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PmStatusIn {
    /// The PM's active job binding.
    pub job_binding_id: Uuid,
    /// The project the report is about.
    pub project_id: Uuid,
    /// The PM's status narrative.
    pub narrative: String,
}

/// `pm.status`'s result.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PmStatusOut {
    /// The project.
    pub project_id: Uuid,
    /// The draft status-report asset.
    pub status_report_asset_id: Uuid,
}

#[crate::action(
    name = "pm.status",
    version = 1,
    kind = "internal",
    scopes = ["projects:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn pm_status(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PmStatusIn,
) -> Result<HandlerOutput<PmStatusOut>, ActionError> {
    // Input is refused before the binding is resolved: an empty narrative is not a report.
    let narrative = input.narrative.trim();
    if narrative.is_empty() {
        return Err(invalid(
            "narrative",
            "status_narrative_required",
            "a status report needs the PM's narrative in `narrative`",
        ));
    }
    assert_pm(&mut *tx, ctx.tenant, input.job_binding_id).await?;
    let project = store::project::get_project_tx(&mut *tx, ctx.tenant, input.project_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "pm.status: read project");
            ActionError::internal()
        })?
        .ok_or_else(|| ActionError::resource_not_found("project"))?;
    let wbs = store::spine::list_wbs_tx(&mut *tx, ctx.tenant, input.project_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "pm.status: wbs");
            ActionError::internal()
        })?;
    let baselines = store::spine::list_baselines_tx(&mut *tx, ctx.tenant, input.project_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "pm.status: baselines");
            ActionError::internal()
        })?;
    let gates: Vec<(Uuid, String, String)> = sqlx::query_as(
        "SELECT id, gate, status FROM approval WHERE tenant_id = $1 AND project_id = $2 \
         ORDER BY created_at DESC, id DESC",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(input.project_id)
    .fetch_all(&mut *tx)
    .await
    .map_err(|error| {
        tracing::error!(%error, "pm.status: gates");
        ActionError::internal()
    })?;
    let changes =
        store::spine::list_register_tx(&mut *tx, ctx.tenant, input.project_id, Some("change"))
            .await
            .map_err(|error| {
                tracing::error!(%error, "pm.status: changes");
                ActionError::internal()
            })?;
    // Every citation is the live row, by id — the same rows the gates and the baseline read.
    // `open` is a change the change gate has not approved yet (approval sets `approved`).
    let report = json!({
        "narrative": narrative,
        "project": {
            "id": project.id,
            "key": project.key,
            "name": project.name,
            "status": project.status,
            "version": project.version,
        },
        "baselines": baselines
            .iter()
            .map(|row| json!({
                "id": row.id, "kind": row.kind, "approved_by": row.approved_by,
                "change_id": row.change_id, "taken_at": row.taken_at,
            }))
            .collect::<Vec<_>>(),
        "wbs": wbs
            .iter()
            .map(|node| json!({
                "id": node.id, "kind": node.kind, "title": node.title, "status": node.status,
            }))
            .collect::<Vec<_>>(),
        "gates": gates
            .iter()
            .map(|(id, gate, status)| json!({ "id": id, "gate": gate, "status": status }))
            .collect::<Vec<_>>(),
        "pending_changes": changes
            .iter()
            .filter(|row| row.status == "open")
            .map(|row| json!({
                "id": row.id, "title": row.title, "status": row.status,
                "baseline_ref": row.baseline_ref,
            }))
            .collect::<Vec<_>>(),
    });
    // A `Value` has no serialisation failure: the pretty form is the readable report, the
    // compact form the fallback no caller should ever see.
    let body = serde_json::to_string_pretty(&report).unwrap_or_else(|_| report.to_string());
    let mut asset = NewAsset::new(
        AssetKind::StatusReport,
        format!("{}-STATUS-{}", project.key, Uuid::now_v7().simple()),
        format!("Status report — {}", project.name),
    );
    asset.body = body;
    asset.project_id = Some(project.id);
    asset.owner_user_id = Some(ctx.actor_id);
    asset.author_id = Some(ctx.actor_id);
    // Draft: the report is gated and versioned like every governed artefact; this action
    // never opens a gate and never publishes.
    let asset = store::governance::insert_asset_tx(&mut *tx, ctx.tenant, &asset)
        .await
        .map_err(|error| {
            tracing::error!(%error, "pm.status: insert status report");
            ActionError::internal()
        })?;
    Ok(HandlerOutput::created(PmStatusOut {
        project_id: project.id,
        status_report_asset_id: asset.id,
    }))
}

/// `changes.request` — the only path that advances an approved baseline.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ChangeRequestIn {
    /// The PM's active job binding — the process route. Omit it to authorise the change by the
    /// project's approved scope baseline in `baseline_id`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub job_binding_id: Option<Uuid>,
    /// The project.
    pub project_id: Uuid,
    /// The approved baseline the change would replace. Required on the direct route (no
    /// `job_binding_id`), where it must be the project's current approved scope baseline.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub baseline_id: Option<Uuid>,
    /// The change's title.
    pub title: String,
    /// The change's body.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// The scope/schedule/cost/risk impact block (SPEC_V2 §5.5): an object carrying at least
    /// one of `scope`, `schedule`, `cost` or `risk`. It is stored in the change's `meta`.
    pub impact: Value,
    /// The ids of the work packages and deliverables the approval is to cover. The gate shows
    /// them to its approver and covers exactly these; an id named later needs a new gate.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub covers_node_ids: Option<Vec<Uuid>>,
}

/// `changes.request`'s result.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ChangeRequestOut {
    /// The change register item.
    pub change_id: Uuid,
    /// The change gate.
    pub approval_id: Uuid,
}

#[crate::action(
    name = "changes.request",
    version = 1,
    kind = "internal",
    scopes = ["projects:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn changes_request(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ChangeRequestIn,
) -> Result<HandlerOutput<ChangeRequestOut>, ActionError> {
    // A change without a rationale cannot be judged by its gate: the body is the rationale, and
    // the refusal is the one SPEC_V2 §8.4 / T18's Plan contract names. Input is refused before
    // the PM binding is resolved.
    let rationale = input
        .body
        .as_deref()
        .map(str::trim)
        .unwrap_or_default()
        .to_owned();
    if rationale.is_empty() {
        return Err(ActionError::new(
            422,
            "change_rationale_required",
            "a change request needs a rationale in `body`",
        ));
    }
    // Two authorities: a PM process run's active binding, or — for a tenant that has no PM
    // process — the project's current approved scope baseline itself (v1-change-1). The direct
    // route validates exactly what the WBS change guard resolves, so the change it opens can
    // authorise a post-baseline mutation.
    let baseline_id = match (input.job_binding_id, input.baseline_id) {
        (None, None) => {
            return Err(invalid(
                "job_binding_id",
                "change_authority_missing",
                "a change needs the PM job's active `job_binding_id` or the project's approved \
                 scope baseline in `baseline_id`",
            ));
        }
        (Some(binding_id), Some(baseline_id)) => {
            assert_pm(&mut *tx, ctx.tenant, binding_id).await?;
            baseline_id
        }
        (Some(binding_id), None) => {
            assert_pm(&mut *tx, ctx.tenant, binding_id).await?;
            return Err(invalid(
                "baseline_id",
                "baseline_required",
                "the process route names the approved baseline the change would replace",
            ));
        }
        (None, Some(baseline_id)) => {
            assert_direct_change_baseline(&mut *tx, &ctx, input.project_id, baseline_id).await?;
            baseline_id
        }
    };
    // The change gate resolves the approved baseline it would replace before it is opened.
    let evidence = resolve_evidence(
        &mut *tx,
        ctx.tenant,
        &[EvidenceRef {
            kind: "baseline".to_owned(),
            id: baseline_id,
        }],
        true,
        // A change gate requires its baseline and nothing else: no proof can answer it, so it
        // names no required kind and has no pin to compare.
        &[],
        // A change gate is about a baseline, not a specification: no proof can answer it, so
        // there is no pin to compare and a `lean_proof` item here would be refused.
        None,
        // ... and no link-grade floor: no certificate can answer this gate at all.
        None,
    )
    .await?;
    let mut change_meta = json!({ "impact": input.impact });
    if let Some(ids) = input.covers_node_ids {
        change_meta["covers_node_ids"] = json!(ids);
    }
    let covers = store::spine::change_requested_coverage(&change_meta);
    // The change can be edited after its approval, so the gate keeps the text that was approved.
    let change_text = format!("{}\n\n{rationale}", input.title);
    let change = store::spine::insert_register_tx(
        &mut *tx,
        ctx.tenant,
        &NewRegisterItem {
            project_id: Some(input.project_id),
            programme_id: None,
            kind: "change".to_owned(),
            code: String::new(),
            title: input.title,
            body: input.body.unwrap_or_default(),
            owner_job_id: None,
            status: "open".to_owned(),
            severity: None,
            probability: None,
            impact: None,
            links: Value::Array(Vec::new()),
            baseline_ref: Some(baseline_id),
            review_at: None,
            response: None,
            msp: Default::default(),
            // The store validates the block (at least one of the four impact keys) in
            // `insert_register_tx`; the numeric `impact` column stays empty for a change.
            meta: change_meta,
        },
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "changes.request: insert");
        ActionError::internal()
    })?;
    let description = store::spine::change_gate_description_tx(
        &mut *tx,
        ctx.tenant,
        Some(input.project_id),
        &format!("Approve change {}", change.id),
        &covers,
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "changes.request: describe the gate");
        ActionError::internal()
    })?;
    let approval_id = open_gate(
        &mut *tx,
        &ctx,
        input.project_id,
        "change",
        "pm",
        None,
        json!({
            "change_id": change.id.to_string(),
            "description": description,
            "change_text": change_text,
            (store::spine::REQUESTED_COVERAGE): covers,
            "evidence": evidence,
        }),
    )
    .await?;
    Ok(HandlerOutput::created(ChangeRequestOut {
        change_id: change.id,
        approval_id,
    }))
}

/// The direct route's authority: `baseline_id` must be the project's current approved scope
/// baseline. That is the baseline `wbs_change_guard` resolves, so a change opened against it is
/// one the guard can accept; an older approved baseline, another project's row or an unapproved
/// row would open a change that authorises nothing.
async fn assert_direct_change_baseline(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    project_id: Uuid,
    baseline_id: Uuid,
) -> Result<(), ActionError> {
    let baseline = store::spine::get_baseline_tx(&mut *conn, ctx.tenant, baseline_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "changes.request: read baseline");
            ActionError::internal()
        })?
        .ok_or_else(|| {
            invalid(
                "baseline_id",
                "not_found",
                format!("no baseline {baseline_id} in this tenant"),
            )
        })?;
    if baseline.project_id != project_id {
        return Err(invalid(
            "baseline_id",
            "baseline_project_mismatch",
            format!("baseline {baseline_id} belongs to another project"),
        ));
    }
    if baseline.kind != "scope" {
        return Err(invalid(
            "baseline_id",
            "baseline_not_scope",
            format!(
                "baseline {baseline_id} is a {} baseline; the direct route needs the scope \
                 baseline",
                baseline.kind
            ),
        ));
    }
    if baseline.approved_by.is_none() {
        return Err(invalid(
            "baseline_id",
            "baseline_not_approved",
            format!("baseline {baseline_id} is not approved"),
        ));
    }
    let current =
        store::spine::latest_approved_baseline_tx(&mut *conn, ctx.tenant, project_id, "scope")
            .await
            .map_err(|error| {
                tracing::error!(%error, "changes.request: read the current scope baseline");
                ActionError::internal()
            })?;
    if current.as_ref().map(|row| row.id) != Some(baseline_id) {
        return Err(invalid(
            "baseline_id",
            "baseline_not_current",
            format!("baseline {baseline_id} is not the project's current approved scope baseline"),
        ));
    }
    Ok(())
}

/// Move a governed asset to `approved` through its legal lifecycle.
///
/// `insert_asset_tx` writes `draft` (0002's default), and the domain refuses `draft -> approved`;
/// the approval is the gate's act, so the effect walks `draft -> in_review -> approved` itself.
async fn approve_asset(
    conn: &mut PgConnection,
    tenant: store::TenantId,
    asset_id: Uuid,
    approval_id: Uuid,
    approver: Uuid,
) -> Result<(), ActionError> {
    let asset = store::governance::get_asset_tx(&mut *conn, tenant, asset_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "gate effect: read asset");
            ActionError::internal()
        })?
        .ok_or_else(|| ActionError::resource_not_found("governed_asset"))?;
    if matches!(asset.status, AssetStatus::Draft | AssetStatus::InReview) {
        store::approval::record_gate_approver_tx(
            &mut *conn,
            tenant,
            asset_id,
            approval_id,
            approver,
        )
        .await
        .map_err(|error| {
            tracing::error!(%error, "gate effect: record the asset's approver");
            ActionError::internal()
        })?;
    }
    match asset.status {
        AssetStatus::Draft => {
            store::governance::transition_asset_tx(
                &mut *conn,
                tenant,
                asset_id,
                AssetStatus::InReview,
                Some(approver),
            )
            .await
            .map_err(|error| {
                tracing::error!(%error, "gate effect: asset in_review");
                ActionError::internal()
            })?;
            store::governance::transition_asset_tx(
                &mut *conn,
                tenant,
                asset_id,
                AssetStatus::Approved,
                Some(approver),
            )
            .await
            .map_err(|error| {
                tracing::error!(%error, "gate effect: asset approved");
                ActionError::internal()
            })?;
        }
        AssetStatus::InReview => {
            store::governance::transition_asset_tx(
                &mut *conn,
                tenant,
                asset_id,
                AssetStatus::Approved,
                Some(approver),
            )
            .await
            .map_err(|error| {
                tracing::error!(%error, "gate effect: asset approved");
                ActionError::internal()
            })?;
        }
        AssetStatus::Approved => {}
        other => {
            return Err(ActionError::new(
                409,
                "asset_not_approvable",
                format!(
                    "asset {asset_id} is {}; it cannot be approved",
                    other.as_str()
                ),
            ));
        }
    }
    Ok(())
}

/// Approve the change a `change` gate names, when it is a change of the gate's own project.
///
/// The refusal rolls the decision back, so the gate stays pending and can still be rejected.
async fn approve_change_tx(
    tx: &mut PgConnection,
    tenant: store::TenantId,
    approval: &ApprovalRecord,
    change_id: Uuid,
    approver: Uuid,
) -> Result<(), ActionError> {
    let change = store::spine::get_register_tx(&mut *tx, tenant, change_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "gate effect: read the change");
            ActionError::internal()
        })?
        .filter(|row| row.kind == "change");
    if change.is_none_or(|row| row.project_id != approval.approval.project_id) {
        return Err(ActionError::new(
            409,
            "change_project_mismatch",
            format!(
                "change {change_id} is not a change of the project approval {} belongs to",
                approval.approval.id
            ),
        ));
    }
    store::spine::approve_register_item_tx(&mut *tx, tenant, change_id, approver)
        .await
        .map_err(|error| {
            tracing::error!(%error, "gate effect: approve change");
            ActionError::internal()
        })?;
    // The decision covers the ids its gate asked for.
    store::spine::record_approved_change_coverage_tx(&mut *tx, tenant, approval.approval.id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "gate effect: record the change's coverage");
            ActionError::internal()
        })
}

/// Apply a resolved gate's effects in the decision's own transaction.
///
/// Called only for an `approved` gate. The `charter`, `closure`, `baseline` and `change` gates each
/// approve the one row they are named for, and every typed evidence reference leaves a trace edge
/// to the project. Any other gate approves nothing here.
pub(crate) async fn apply_gate_effect_tx(
    tx: &mut PgConnection,
    tenant: store::TenantId,
    approval: &ApprovalRecord,
    approver: Uuid,
) -> Result<(), ActionError> {
    if approval.approval.status != ApprovalStatus::Approved {
        return Ok(());
    }
    let meta = store::approval::approval_meta_tx(&mut *tx, tenant, approval.approval.id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "gate effect: read meta");
            ActionError::internal()
        })?
        .unwrap_or(Value::Null);
    let id_of = |key: &str| {
        meta.get(key)
            .and_then(Value::as_str)
            .and_then(|raw| raw.parse::<Uuid>().ok())
    };
    // The name of the gate picks the effect, never the keys its meta happens to carry (#4745): a
    // baseline gate names the change that caused it, and decides the baseline only.
    match approval.approval.gate.as_str() {
        CHARTER_GATE => {
            if let Some(asset_id) = id_of("charter_asset_id") {
                approve_asset(&mut *tx, tenant, asset_id, approval.approval.id, approver).await?;
            }
        }
        // A closure request opens its gate with the draft closure asset it authorises. The gate's
        // deciding approver approves the asset — never the actor who wrote it.
        store::approval::PROJECT_CLOSURE_GATE => {
            if let Some(asset_id) = id_of("closure_asset_id") {
                approve_asset(&mut *tx, tenant, asset_id, approval.approval.id, approver).await?;
            }
        }
        BASELINE_GATE => {
            if let Some(baseline_id) = id_of("baseline_id") {
                store::spine::approve_baseline_tx(&mut *tx, tenant, baseline_id, approver)
                    .await
                    .map_err(|error| {
                        tracing::error!(%error, "gate effect: approve baseline");
                        ActionError::internal()
                    })?;
            }
        }
        CHANGE_GATE => {
            if let Some(change_id) = id_of("change_id") {
                approve_change_tx(&mut *tx, tenant, approval, change_id, approver).await?;
            }
        }
        _ => {}
    }
    if let (Some(project_id), Some(items)) = (
        approval.approval.project_id,
        meta.get("evidence").and_then(Value::as_array),
    ) {
        for item in items {
            let Some(kind) = item.get("kind").and_then(Value::as_str) else {
                continue;
            };
            let Some(id) = item
                .get("id")
                .and_then(Value::as_str)
                .and_then(|raw| raw.parse::<Uuid>().ok())
            else {
                continue;
            };
            if kind != "governed_asset" {
                continue;
            }
            match store::trace_link::insert_trace_link_if_absent_tx(
                &mut *tx,
                tenant,
                &NewTraceLink {
                    from_type: "governed_asset".to_owned(),
                    from_id: id,
                    to_type: "project".to_owned(),
                    to_id: project_id,
                    kind: "traces".to_owned(),
                    meta: serde_json::json!({}),
                },
            )
            .await
            {
                // The same fact recorded twice: the statement is `ON CONFLICT DO NOTHING`, so
                // the duplicate is a no-op and the decision's transaction stays usable.
                Ok(_) => {}
                // Every non-conflict failure is the decision's real cause. Returning it here
                // stops a later statement from masking it as an aborted transaction.
                Err(store::trace_link::TraceLinkStoreError::EndNotFound { .. }) => {
                    return Err(ActionError::new(
                        409,
                        "gate_evidence_not_found",
                        format!("the gate's evidence {id} no longer resolves in this tenant"),
                    ));
                }
                Err(error) => {
                    tracing::error!(%error, "gate effect: trace edge");
                    return Err(ActionError::internal());
                }
            }
        }
    }
    Ok(())
}
