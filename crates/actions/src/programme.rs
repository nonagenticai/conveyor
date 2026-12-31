#![forbid(unsafe_code)]
//! Programme ordering — a project may not start while a typed dependency blocks it, a delivery
//! project may not start until its inception outputs are published, and a project may not close
//! until every output it declares (`expected_outputs` and `closure_outputs`) is published.
//!
//! The dependency authority is the typed `project_dependency` table (#2604): a `blocks` edge
//! `from A to B` says A blocks B, and B may not start until A is `closed` or `archived`. Legacy
//! `project.meta.depends_on` rows are backfilled to those edges by `seed_programme` and migration
//! 0183 (`migrations/0183_project_dependency_backfill.sql`); the gate never reads the meta key.
//! `project.meta.expected_outputs` remains the project's output standard. Both are enforced at
//! every start path, never left to the UI:
//!
//! * `process_runs.start` — a card's run (`crates/actions/src/process/runs.rs`);
//! * `workflow_runs.start` — a workflow run (`crates/actions/src/workflow/runs.rs`);
//! * `projects.execute` — the project's start-process run on its start card;
//! * `wip.pull` — the board's pull into the active lane.
//!
//! The closure counterpart is enforced by `projects.close` (#302): the same declared outputs are
//! re-read at close time, so a project cannot be closed with a missing output.
//!
//! A dependency is met when its project is `closed` or `archived` (an archived/superseded slice
//! cannot gate a successor forever).

use std::collections::{BTreeSet, HashMap};

use conveyor_domain::{AssetStatus, Project, project_meta};
use conveyor_store::{
    TenantId, approval as approval_store, architecture as architecture_store, card as card_store,
    document as document_store, governance as governance_store, project as project_store,
    run as run_store, spine as spine_store,
};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::ActionError;

/// Refuse with `409 blocked_by` unless every typed `blocks` dependency of the project is met.
///
/// A `project_dependency` edge `from_project → to_project` of kind `blocks` says the source
/// blocks the target. The dependents of `project_id` are the edges whose `to_project` is the
/// project; each blocker's project status decides whether the edge is met (`closed` or
/// `archived`). The error names the project and the open blockers, so the console and an agent
/// see the same reason. With no blocking edges the call is a no-op.
pub(crate) async fn assert_dependencies_met(
    tx: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
) -> Result<(), ActionError> {
    let project = project_store::get_project_tx(&mut *tx, tenant, project_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "programme: read project");
            ActionError::internal()
        })?
        .ok_or_else(|| ActionError::resource_not_found("project"))?;
    let blockers: Vec<(String, String)> = sqlx::query_as(
        "SELECT blocker.key, blocker.status
           FROM project_dependency d
           JOIN project blocker
             ON blocker.tenant_id = d.tenant_id AND blocker.id = d.from_project
          WHERE d.tenant_id = $1 AND d.to_project = $2 AND d.kind = 'blocks'
          ORDER BY blocker.key, blocker.id",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .fetch_all(&mut *tx)
    .await
    .map_err(|error| {
        tracing::error!(%error, "programme: read project dependencies");
        ActionError::internal()
    })?;
    let open: Vec<String> = blockers
        .into_iter()
        .filter(|(_, status)| !is_met(status))
        .map(|(key, _)| key)
        .collect();
    if open.is_empty() {
        return Ok(());
    }
    Err(ActionError::new(
        409,
        "blocked_by",
        format!(
            "project {} is blocked by open {}: {}",
            project.key,
            if open.len() == 1 {
                "dependency"
            } else {
                "dependencies"
            },
            open.join(", ")
        ),
    ))
}

/// The two inception categories the output standard declares for a delivery project (P0's
/// inception standard, #221's canonical spelling). A project that names both in
/// `meta.expected_outputs` may not start a build run until both are published.
pub(crate) const INCEPTION_CATEGORIES: [&str; 2] = ["inception-analysis", "architecture-design"];

/// The output-standard categories a project declares it will produce, trimmed, de-duplicated and
/// in declaration order. Absent or non-array `expected_outputs` is empty — a project that declares
/// nothing is subject to no output gate.
pub(crate) fn expected_outputs(meta: &Value) -> Vec<String> {
    let mut outputs: Vec<String> = Vec::new();
    if let Some(items) = meta.get("expected_outputs").and_then(Value::as_array) {
        for item in items {
            let Some(slot) = item.as_str().map(str::trim).filter(|slot| !slot.is_empty()) else {
                continue;
            };
            if !outputs.iter().any(|seen| seen.as_str() == slot) {
                outputs.push(slot.to_owned());
            }
        }
    }
    outputs
}

/// The categories a project declares for closure: `meta.expected_outputs` first, then
/// `meta.closure_outputs` (the output standard's two declarations), trimmed, de-duplicated and in
/// declaration order. A category declared in both arrays is required once.
///
/// The two arrays are read together because the standard's classes use both (#221): `now` is what
/// the project produces, `closure` is what its class must additionally publish to close (an
/// `evidence` page, a `closure-review`). Absent arrays are empty — a project that declares
/// nothing is subject to no closure gate.
pub(crate) fn closure_outputs(meta: &Value) -> Vec<String> {
    let mut outputs = expected_outputs(meta);
    if let Some(items) = meta.get("closure_outputs").and_then(Value::as_array) {
        for item in items {
            let Some(slot) = item.as_str().map(str::trim).filter(|slot| !slot.is_empty()) else {
                continue;
            };
            if !outputs.iter().any(|seen| seen.as_str() == slot) {
                outputs.push(slot.to_owned());
            }
        }
    }
    outputs
}

/// Refuse with `409 inception_missing` unless every inception category the project declares is
/// published.
///
/// The switch is the project's own `meta.expected_outputs`: a project that names neither
/// category (P0, the platform, every V1-built slice) is unchanged, and a project that gains the
/// pair applies the gate without a code change. Publication is `published_at IS NOT NULL` on an
/// active document of this project with the category — a draft is not publication.
pub(crate) async fn assert_inception_published(
    tx: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
) -> Result<(), ActionError> {
    let project = project_store::get_project_tx(&mut *tx, tenant, project_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "inception: read project");
            ActionError::internal()
        })?
        .ok_or_else(|| ActionError::resource_not_found("project"))?;
    let outputs = expected_outputs(&project.meta);
    let required: Vec<&str> = INCEPTION_CATEGORIES
        .iter()
        .copied()
        .filter(|category| outputs.iter().any(|slot| slot.as_str() == *category))
        .collect();
    if required.is_empty() {
        return Ok(());
    }
    let published = document_store::published_categories_tx(&mut *tx, tenant, project_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "inception: read published categories");
            ActionError::internal()
        })?;
    let missing: Vec<&str> = required
        .iter()
        .copied()
        .filter(|category| !published.iter().any(|slot| slot.as_str() == *category))
        .collect();
    if missing.is_empty() {
        return Ok(());
    }
    Err(ActionError::new(
        409,
        "inception_missing",
        format!(
            "project {} cannot start until its inception outputs are published (missing: {})",
            project.key,
            missing.join(", ")
        ),
    ))
}

/// Refuse with `409 closure_open_items_present` when a published `closure-review` document of the
/// project still records an open item.
///
/// Owner ruling 2026-12-11: a closure review carrying **any** open item is not a closure — an item
/// deferred to a later tranche, named as a follow-up, or left with an owner is still open. The
/// record-side check (`scripts/ci/tests/closure_reviews.sh`) is one arm; this is the server arm, so
/// a close that never runs that checker cannot bury the item either.
///
/// The closed set is that checker's: the `## Open items` body is empty, or exactly `none`,
/// `no open items`, or `None.` (case-insensitive, optional trailing period). Anything else — a
/// numbered item, a sentence, or the standard's authoring placeholder — is open. The refusal names
/// the first item so the caller knows what to deliver; it writes nothing.
pub(crate) async fn assert_closure_reviews_carry_no_open_items(
    tx: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
) -> Result<(), ActionError> {
    let reviews =
        document_store::published_bodies_tx(&mut *tx, tenant, project_id, "closure-review")
            .await
            .map_err(|error| {
                tracing::error!(%error, "close gate: read the closure reviews");
                ActionError::internal()
            })?;
    for (_, title, body) in reviews {
        let Some(items) = closure_review_open_items(&body) else {
            return Err(ActionError::new(
                409,
                "closure_open_items_present",
                format!(
                    "the closure review {title:?} has no '## Open items' section — a closure \
                     review must state that none remains (owner ruling 2026-12-11)"
                ),
            ));
        };
        if closure_review_items_are_none(&items) {
            continue;
        }
        let first = items.first().map(String::as_str).unwrap_or("");
        return Err(ActionError::new(
            409,
            "closure_open_items_present",
            format!(
                "the closure review {title:?} carries an open item — that is not a closure \
                 (owner ruling 2026-12-11): {first}"
            ),
        ));
    }
    Ok(())
}

/// The lines of a closure review's `## Open items` section, blank lines and HTML comments removed;
/// `None` when the section is absent.
///
/// The extraction mirrors `scripts/ci/tests/closure_reviews.sh`'s `open_items` awk: the section
/// starts at a line beginning `## Open items` and ends at the next level-two heading.
fn closure_review_open_items(body: &str) -> Option<Vec<String>> {
    let mut inside = false;
    let mut items = Vec::new();
    for line in body.lines() {
        if !inside {
            if line.starts_with("## Open items") {
                inside = true;
            }
            continue;
        }
        if line.starts_with("## ") {
            break;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("<!--") {
            continue;
        }
        items.push(trimmed.to_owned());
    }
    inside.then_some(items)
}

/// Whether the section records no open item: empty, or the one closed-set form.
///
/// The same set `closure_reviews.sh`'s `is_none` accepts — `none`, `no open items`, or `None.`,
/// case-insensitive, with an optional trailing period. One closed-set line beside any other text is
/// open: the review's own words decide, not a token somewhere in the section.
fn closure_review_items_are_none(items: &[String]) -> bool {
    match items {
        [] => true,
        [only] => {
            let normalised = only
                .trim()
                .trim_end_matches('.')
                .trim()
                .to_ascii_lowercase();
            normalised == "none" || normalised == "no open items"
        }
        _ => false,
    }
}

/// Refuse with `409 closure_outputs_missing` unless every category the project declares —
/// `meta.expected_outputs` plus `meta.closure_outputs` — is published.
///
/// The closure counterpart of [`assert_inception_published`]: #264 stops a build from starting on
/// unpublished inception outputs, this stops a project from closing on unpublished declared
/// outputs, so P0 cannot close without its owner's `tranche-review` and T9 cannot close without
/// its ADM artefacts.
///
/// Publication is the inception gate's own read: an active document of this project with the
/// category and `published_at IS NOT NULL`. A draft, a tombstone (`status='deleted'`) or another
/// project's document is not publication. The switch is the project's meta: a project that
/// declares nothing is unchanged. The refusal names every missing category, sorted, so the console
/// can render the full gap; it writes nothing (the caller checks before the close update).
pub(crate) async fn assert_closure_outputs_published(
    tx: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
) -> Result<(), ActionError> {
    let project = project_store::get_project_tx(&mut *tx, tenant, project_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "closure: read project");
            ActionError::internal()
        })?
        .ok_or_else(|| ActionError::resource_not_found("project"))?;
    if let Some(key) = project_meta::OUTPUT_DECLARATIONS.into_iter().find(|key| {
        project
            .meta
            .get(*key)
            .is_some_and(|value| !project_meta::is_output_declaration(value))
    }) {
        return Err(closure_fact_malformed(key, "a list of output names"));
    }
    let required = closure_outputs(&project.meta);
    if required.is_empty() {
        return Ok(());
    }
    let published = document_store::published_categories_tx(&mut *tx, tenant, project_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "closure: read published categories");
            ActionError::internal()
        })?;
    let mut missing: Vec<&str> = required
        .iter()
        .map(String::as_str)
        .filter(|category| !published.iter().any(|slot| slot.as_str() == *category))
        .collect();
    if missing.is_empty() {
        return Ok(());
    }
    missing.sort_unstable();
    Err(ActionError::new(
        409,
        "closure_outputs_missing",
        format!(
            "project {} cannot close until its declared outputs are published (missing: {})",
            project.key,
            missing.join(", ")
        ),
    ))
}

/// The one project-start authority every launch path calls, so they cannot diverge: the project
/// must be active, then its tranche must be authorised, then its typed `blocks` dependencies
/// must be met, then its inception outputs must be published.
pub(crate) async fn assert_project_can_start(
    tx: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
) -> Result<(), ActionError> {
    let project = project_store::get_project_tx(&mut *tx, tenant, project_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "programme: read project");
            ActionError::internal()
        })?
        .ok_or_else(|| ActionError::resource_not_found("project"))?;
    if project.status != "active" {
        return Err(ActionError::new(
            409,
            "project_not_active",
            format!(
                "project {} is not active ({}); only an active project can start work",
                project.key, project.status
            ),
        ));
    }
    // T10 (#82): the MSP order comes first — the sponsoring group authorises the tranche
    // before any project in it starts.
    conveyor_store::spine::assert_project_tranche_authorised_tx(&mut *tx, tenant, project_id)
        .await
        .map_err(|error| match error {
            conveyor_store::spine::PlanStoreError::Illegal(
                conveyor_domain::spine::PlanError::TrancheNotAuthorised,
            ) => ActionError::new(
                409,
                "tranche_not_authorised",
                "the project's tranche is not authorised; the sponsoring group's review authorises it",
            ),
            other => {
                tracing::error!(error = %other, "programme: tranche authorisation");
                ActionError::internal()
            }
        })?;
    assert_dependencies_met(&mut *tx, tenant, project_id).await?;
    assert_inception_published(&mut *tx, tenant, project_id).await
}

/// The project's reopen timestamp, when the retrospective rework reopened it.
///
/// `projects.reopen` writes this with the reason, the decision reference, the measured cost and
/// the scope. The closure gate is per lifecycle: a gate created before the reopen cannot
/// authorise the new close, so the close gate reads only the gates created after this instant.
///
/// An absent key is a project never reopened. A value that is present but is not an RFC 3339 time
/// is refused (`409 closure_fact_malformed`): read as "never reopened", it would let a decision of
/// an earlier lifecycle count.
pub(crate) fn reopened_at(
    project: &Project,
) -> Result<Option<chrono::DateTime<chrono::Utc>>, ActionError> {
    let Some(value) = project.meta.get(project_meta::REOPENED_AT) else {
        return Ok(None);
    };
    value
        .as_str()
        .and_then(|raw| chrono::DateTime::parse_from_rfc3339(raw).ok())
        .map(|at| Some(at.with_timezone(&chrono::Utc)))
        .ok_or_else(|| closure_fact_malformed(project_meta::REOPENED_AT, "an RFC 3339 time"))
}

/// Refuse a closure that would have to guess what a recorded fact means.
fn closure_fact_malformed(key: &str, expected: &str) -> ActionError {
    ActionError::new(
        409,
        "closure_fact_malformed",
        format!("the project's `{key}` is not {expected}; the closure cannot be judged on it"),
    )
}

/// Refuse unless `delegation_ref` is the published standing-delegation decision output under P0.
///
/// The reference is the owner's delegation record, not a caller's claim: it must be an active,
/// publishable document in the `decision` category owned by the programme-definition project.
/// Every delegated act validates it and records it, so the act reads back with its authority.
pub(crate) async fn assert_delegation_ref(
    tx: &mut PgConnection,
    tenant: TenantId,
    delegation_ref: Uuid,
) -> Result<(), ActionError> {
    let document = document_store::get_document_tx(&mut *tx, tenant, delegation_ref)
        .await
        .map_err(|error| {
            tracing::error!(%error, "delegation: read document");
            ActionError::internal()
        })?
        .ok_or_else(|| {
            ActionError::new(
                409,
                "delegation_ref_invalid",
                format!("no document {delegation_ref} in this tenant"),
            )
        })?;
    if document.status != "active" || !document.publishable || document.published_at.is_none() {
        return Err(ActionError::new(
            409,
            "delegation_unpublished",
            "the delegation reference is not a published, publishable decision output",
        ));
    }
    if document.category.as_deref() != Some("decision") {
        return Err(ActionError::new(
            409,
            "delegation_wrong_category",
            "the delegation reference is not a decision output",
        ));
    }
    let Some(project_id) = document.project_id else {
        return Err(ActionError::new(
            409,
            "delegation_wrong_project",
            "the delegation output is not owned by P0",
        ));
    };
    let project = project_store::get_project_tx(&mut *tx, tenant, project_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "delegation: read the owning project");
            ActionError::internal()
        })?
        .ok_or_else(|| {
            ActionError::new(
                409,
                "delegation_wrong_project",
                "the delegation output's owning project no longer exists",
            )
        })?;
    // The standing delegation is a programme-governance output. P0 is the programme definition
    // project and PLATFORM is the platform record project; the live delegation
    // (01a2021d-cca2-757c-bfc2-21bd4e4b6d85) is owned by PLATFORM. Accepting only P0 refused the
    // owner's own published delegation.
    if project.key != "P0" && project.key != "PLATFORM" {
        return Err(ActionError::new(
            409,
            "delegation_wrong_project",
            "the delegation output is not owned by P0 or PLATFORM",
        ));
    }
    Ok(())
}

/// What happened to the project after an approval was decided.
enum Superseding {
    ScopeBaseline(Uuid),
    Reopening,
}

/// An approval decided before the project's current scope baseline was approved, or before the
/// project was last reopened.
pub(crate) struct StaleApproval {
    approval_id: Uuid,
    decided_at: chrono::DateTime<chrono::Utc>,
    superseded_by: Superseding,
    superseded_at: chrono::DateTime<chrono::Utc>,
}

impl StaleApproval {
    /// The refusal of a close that rests on this approval.
    fn refusal(&self, gate: &str) -> ActionError {
        let at = self.superseded_at.to_rfc3339();
        let event = match self.superseded_by {
            Superseding::ScopeBaseline(id) => {
                format!("the project's scope baseline {id} was approved at {at}")
            }
            Superseding::Reopening => format!("the project was reopened at {at}"),
        };
        ActionError::new(
            409,
            "closure_approval_stale",
            format!(
                "the {gate} approval {} was decided at {}, before {event}; request a new {gate} \
                 approval",
                self.approval_id,
                self.decided_at.to_rfc3339(),
            ),
        )
    }
}

/// `Some` when `approval_id` was decided before the project's latest approved scope baseline was
/// approved, or before the project was last reopened: the decision was taken about an older scope
/// or an earlier lifecycle and does not authorise a close. The newer of the two events is named.
///
/// The approval's time is its earliest approving decision, whoever made it, so a quorum that spans
/// the event is stale too. A project never reopened and with no approved scope baseline has no
/// stale approval.
pub(crate) async fn stale_close_approval(
    tx: &mut PgConnection,
    tenant: TenantId,
    project: &Project,
    approval_id: Uuid,
) -> Result<Option<StaleApproval>, ActionError> {
    let failed = |error: spine_store::PlanStoreError| {
        tracing::error!(%error, "close gate: read the scope baseline's approval");
        ActionError::internal()
    };
    let mut newest = reopened_at(project)?.map(|at| (at, Superseding::Reopening));
    if let Some(baseline) =
        spine_store::latest_approved_baseline_tx(&mut *tx, tenant, project.id, "scope")
            .await
            .map_err(failed)?
        && let Some(at) = spine_store::baseline_approved_at_tx(&mut *tx, tenant, baseline.id)
            .await
            .map_err(failed)?
        && newest.as_ref().is_none_or(|(reopened, _)| at > *reopened)
    {
        newest = Some((at, Superseding::ScopeBaseline(baseline.id)));
    }
    let Some((superseded_at, superseded_by)) = newest else {
        return Ok(None);
    };
    let decisions =
        approval_store::list_decisions_for_approvals_tx(&mut *tx, tenant, &[approval_id])
            .await
            .map_err(|error| {
                tracing::error!(%error, "close gate: read the approval's decisions");
                ActionError::internal()
            })?;
    Ok(decisions
        .iter()
        .filter(|decision| decision.decision == "approve")
        .map(|decision| decision.decided_at)
        .min()
        .filter(|decided_at| *decided_at < superseded_at)
        .map(|decided_at| StaleApproval {
            approval_id,
            decided_at,
            superseded_by,
            superseded_at,
        }))
}

/// Refuse a close whose named destructive-action approval predates the current scope baseline or
/// the project's last reopening, or was decided by an agent role on another closure review than the
/// project's current one.
///
/// The invoke boundary has already proved the approval authorises this action and target, but an
/// approval is not used up by a close, so its age is read here. `None` means the tenant's policy
/// waived the approval.
pub(crate) async fn assert_close_approval_current(
    tx: &mut PgConnection,
    ctx: &crate::invoke::HandlerCtx,
    project: &Project,
) -> Result<(), ActionError> {
    let Some(approval_id) = ctx.approval_id else {
        return Ok(());
    };
    if let Some(stale) = stale_close_approval(&mut *tx, ctx.tenant, project, approval_id).await? {
        return Err(stale.refusal(ctx.action));
    }
    match agent_review_changed(&mut *tx, ctx.tenant, approval_id).await? {
        Some(detail) => Err(ActionError::new(409, "closure_document_stale", detail)),
        None => Ok(()),
    }
}

/// Why an agent role's decision on this closing gate is not about the project's current closure
/// review, or `None` when it is or when a person decided.
async fn agent_review_changed(
    tx: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
) -> Result<Option<String>, ActionError> {
    approval_store::agent_review_changed_tx(&mut *tx, tenant, approval_id, None)
        .await
        .map_err(|error| {
            tracing::error!(%error, "close gate: read the review an agent role judged");
            ActionError::internal()
        })
}

/// The one close gate every writer that reaches `closed` calls.
///
/// A bare standalone project keeps the #302 output gate only: the MSP and TOGAF obligations
/// attach to the programme's projects. A project with a closure decision (a standalone one, or
/// every programme project) closes only when every declared closure output is published, the
/// decision was taken by a distinct actor over an approved closure asset, and (v1-close-1) its
/// mandatory artefact set is complete, it owns no open P0 and it owns no open card or live run
/// (G6 closure truth, conveyor#4295). A programme project additionally closes only when its
/// tranche is authorised and — for a delivery project — the charter, the scope baseline, a live
/// board-approved delivery contract and its Phase-G compliance review (or an active waiver) all
/// exist. A closure decision older than the latest approved scope baseline is stale and does not
/// count (conveyor#4608). The refusal writes nothing; the caller checks before its update.
pub(crate) async fn assert_project_can_close(
    tx: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
) -> Result<(), ActionError> {
    assert_closure_outputs_published(&mut *tx, tenant, project_id).await?;
    // The owner ruling (2026-12-11): a closure review carrying any open item is not a closure.
    // Before the project read and before both callers' programme/standalone split, so one gate
    // governs `projects.close`, `pm.close` and every project kind.
    assert_closure_reviews_carry_no_open_items(&mut *tx, tenant, project_id).await?;
    let project = project_store::get_project_tx(&mut *tx, tenant, project_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "close gate: read project");
            ActionError::internal()
        })?
        .ok_or_else(|| ActionError::resource_not_found("project"))?;
    let since = reopened_at(&project)?;
    let gate = crate::pm::latest_gate_tx(&mut *tx, tenant, project_id, "closure", since).await?;
    // A standalone project with no closure decision keeps the #302 output gate only. Once a
    // closure gate exists, it governs the close even for a standalone project, whatever its
    // status and although it names no closure asset.
    if project.programme_id.is_none() && gate.is_none() {
        return crate::pm::refuse_unsettled_closure_gate_tx(&mut *tx, tenant, project_id, since)
            .await;
    }
    if project.programme_id.is_some() {
        spine_store::assert_project_tranche_authorised_tx(&mut *tx, tenant, project_id)
            .await
            .map_err(|error| match error {
                spine_store::PlanStoreError::Illegal(
                    conveyor_domain::spine::PlanError::TrancheNotAuthorised,
                ) => ActionError::new(
                    409,
                    "closure_tranche_not_authorised",
                    "the project's tranche is not authorised; the programme's review authorises it",
                ),
                other => {
                    tracing::error!(error = %other, "close gate: tranche authorisation");
                    ActionError::internal()
                }
            })?;
    }

    let (gate_id, gate_status) = gate.ok_or_else(|| {
        ActionError::new(
            409,
            "closure_gate_missing",
            "the project has no closure gate; request the closure first",
        )
    })?;
    if gate_status != "approved" {
        return Err(ActionError::new(
            409,
            "closure_gate_pending",
            format!(
                "the closure gate is {gate_status}; a distinct approver must decide it before the close"
            ),
        ));
    }
    let gate = approval_store::get_approval_tx(&mut *tx, tenant, gate_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "close gate: read the closure gate");
            ActionError::internal()
        })?
        .ok_or_else(|| {
            ActionError::new(
                409,
                "closure_gate_missing",
                "the closure gate is no longer readable",
            )
        })?;
    let approver = approval_store::deciding_approver_tx(&mut *tx, tenant, gate_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "close gate: read the deciding approver");
            ActionError::internal()
        })?
        .ok_or_else(|| {
            ActionError::new(
                409,
                "closure_gate_pending",
                "the closure gate has no approving decision",
            )
        })?;
    if gate.requested_by == Some(approver) {
        return Err(ActionError::new(
            409,
            "closure_self_approved",
            "the actor who requested the closure gate also decided it",
        ));
    }
    // close_gate.bpmn's "record the owner or SRO decision": a closure needs the gate's required
    // number of approving decisions, each a person's, or an agent's under the tenant's setting
    // that gives the closure to an agent role (conveyor#4717).
    let human_approved = approval_store::approval_counts_tx(&mut *tx, tenant, gate_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "close gate: read the closure decisions");
            ActionError::internal()
        })?;
    if !human_approved {
        return Err(ActionError::new(
            409,
            "closure_human_decision_required",
            "the closure gate carries too few approval decisions by a person; unless the \
             tenant gave the closure to an agent role, the process records the owner or SRO \
             decision, not a rule, agent or self-approved waiver; an approval given only under a \
             delegation does not count, so request a new closure gate for a person to decide",
        ));
    }
    // conveyor#4608: the decision must be about the current scope. A terminal project is already
    // decided, so its caller's own status refusal stands.
    if !matches!(project.status.as_str(), "closed" | "archived")
        && let Some(stale) = stale_close_approval(&mut *tx, tenant, &project, gate_id).await?
    {
        return Err(stale.refusal("closure"));
    }
    let asset_id = gate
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
    if project.programme_id.is_some() {
        let delegation_ref = gate
            .meta
            .get("delegation_ref")
            .and_then(Value::as_str)
            .and_then(|raw| raw.parse::<Uuid>().ok())
            .ok_or_else(|| {
                ActionError::new(
                    409,
                    "delegation_ref_missing",
                    "the closure gate does not cite the standing delegation",
                )
            })?;
        assert_delegation_ref(&mut *tx, tenant, delegation_ref).await?;
    }
    let asset = governance_store::get_asset_record_tx(&mut *tx, tenant, asset_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "close gate: read the closure asset");
            ActionError::internal()
        })?
        .ok_or_else(|| {
            ActionError::new(
                409,
                "closure_asset_missing",
                "the closure asset named by the gate does not exist",
            )
        })?;
    if asset.kind != conveyor_domain::AssetKind::Closure || asset.project_id != Some(project_id) {
        return Err(ActionError::new(
            409,
            "closure_asset_missing",
            "the asset named by the closure gate is not a closure of this project",
        ));
    }
    if asset.status != AssetStatus::Approved {
        return Err(ActionError::new(
            409,
            "closure_asset_not_approved",
            format!(
                "the closure asset is {}; the gate's approver must approve it",
                asset.status.as_str()
            ),
        ));
    }
    if asset.owner_user_id.is_some_and(|owner| owner == approver) {
        return Err(ActionError::new(
            409,
            "closure_self_approved",
            "the closure author approved their own closure",
        ));
    }
    // The decision and the asset govern a standalone project's close; the programme records
    // (charter, baseline, delivery contract, Phase-G) apply only to a programme project. The
    // artefact standard and the P0 rule bind every close, so a project that got this far — a
    // standalone project has a closure gate — meets them before this return.
    if project.programme_id.is_none() {
        assert_mandatory_artefacts(&mut *tx, tenant, &project, gate.requested_by).await?;
        assert_no_open_p0(&mut *tx, tenant, &project).await?;
        assert_no_open_work(&mut *tx, tenant, &project).await?;
        assert_closure_decision_document_current_tx(&mut *tx, tenant, gate_id).await?;
        return Ok(());
    }

    if crate::pm::standing_charter_gate(&mut *tx, tenant, project_id)
        .await?
        .is_none()
    {
        return Err(ActionError::new(
            409,
            "closure_charter_missing",
            "the project has no approved charter gate",
        ));
    }
    let baseline = spine_store::latest_approved_baseline_tx(&mut *tx, tenant, project_id, "scope")
        .await
        .map_err(|error| {
            tracing::error!(%error, "close gate: read the baseline");
            ActionError::internal()
        })?;
    if baseline.is_none() {
        return Err(ActionError::new(
            409,
            "closure_baseline_missing",
            "the project has no approved scope baseline",
        ));
    }

    // The board-approved live delivery contract is the design approval at programme level: the
    // PM's own `design` gate is PM-binding-only, and `contracts_approve` already requires the
    // board decision about this contract. Phase G binds EVERY programme project — no `meta.track`
    // is exempt from the contract, its compliance review or the waiver rule.
    let contract = architecture_store::live_delivery_contract_tx(&mut *tx, tenant, project_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "close gate: read the delivery contract");
            ActionError::internal()
        })?
        .ok_or_else(|| {
            ActionError::new(
                409,
                "closure_contract_missing",
                "the delivery project has no live, board-approved delivery contract",
            )
        })?;
    let review = architecture_store::review_for_contract_tx(&mut *tx, tenant, contract.id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "close gate: read the compliance review");
            ActionError::internal()
        })?
        .ok_or_else(|| {
            ActionError::new(
                409,
                "closure_review_missing",
                "the delivery contract has no Phase-G compliance review",
            )
        })?;
    if matches!(review.level.as_str(), "non_conformant" | "irrelevant") {
        let waiver = architecture_store::active_waiver_for_review_tx(&mut *tx, tenant, review.id)
            .await
            .map_err(|error| {
                tracing::error!(%error, "close gate: read the waiver");
                ActionError::internal()
            })?;
        if waiver.is_none() {
            return Err(ActionError::new(
                409,
                "closure_review_non_conformant",
                format!(
                    "the Phase-G review is {}; an active waiver is required",
                    review.level
                ),
            ));
        }
    }
    // v1-close-1 (SPEC_V2 §5.4): the closure also reads the artefact standard and the committed
    // findings ledger directly. For a programme project both run after Phase G so the refusal
    // order above is unchanged; a standalone project with a closure gate met them at its branch.
    assert_mandatory_artefacts(&mut *tx, tenant, &project, gate.requested_by).await?;
    assert_no_open_p0(&mut *tx, tenant, &project).await?;
    assert_no_open_work(&mut *tx, tenant, &project).await?;

    // v1-p83-6 (PMP §8.4): the plan the closure freezes must itself be complete — the schedule
    // and cost baselines approved, at least one deliverable accepted, and the four running
    // registers populated. An archived or folded project is history, so it keeps the same
    // exemption the mandatory artefact set applies.
    if !mandatory_artefacts_exempt(&project) {
        for (kind, code) in [
            ("schedule", "closure_schedule_baseline_missing"),
            ("cost", "closure_cost_baseline_missing"),
        ] {
            let baseline =
                spine_store::latest_approved_baseline_tx(&mut *tx, tenant, project_id, kind)
                    .await
                    .map_err(|error| {
                        tracing::error!(%error, kind, "close gate: read the baseline");
                        ActionError::internal()
                    })?;
            if baseline.is_none() {
                return Err(ActionError::new(
                    409,
                    code,
                    format!("the project has no approved {kind} baseline"),
                ));
            }
        }
        let wbs = spine_store::list_wbs_tx(&mut *tx, tenant, project_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, "close gate: read the project's WBS");
                ActionError::internal()
            })?;
        if !wbs
            .iter()
            .any(|node| node.kind == "deliverable" && node.status == "accepted")
        {
            return Err(ActionError::new(
                409,
                "closure_deliverable_missing",
                "the project has no accepted deliverable",
            ));
        }
        let registers = spine_store::list_register_tx(&mut *tx, tenant, project_id, None)
            .await
            .map_err(|error| {
                tracing::error!(%error, "close gate: read the project's registers");
                ActionError::internal()
            })?;
        let missing: Vec<&str> = ["risk", "issue", "assumption", "dependency"]
            .into_iter()
            .filter(|kind| {
                !registers
                    .iter()
                    .any(|row| row.kind == *kind && register_row_is_live(row))
            })
            .collect();
        if !missing.is_empty() {
            return Err(ActionError::new(
                409,
                "closure_register_missing",
                format!(
                    "the project's registers are incomplete (missing: {})",
                    missing.join(", ")
                ),
            ));
        }
    }
    assert_closure_decision_document_current_tx(&mut *tx, tenant, gate_id).await?;
    Ok(())
}

/// Refuse a close whose closure decision was taken against another revision or content_hash of
/// the closure-review document than the document carries now.
async fn assert_closure_decision_document_current_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    gate_id: Uuid,
) -> Result<(), ActionError> {
    match stale_closure_document_tx(&mut *tx, tenant, gate_id).await? {
        Some(detail) => Err(ActionError::new(409, "closure_document_stale", detail)),
        None => Ok(()),
    }
}

/// Why the closure decisions of this gate no longer describe the closure-review document they
/// relied on, or `None` while they do. `projects.close` refuses on it and
/// `projects.close_request` opens a new gate on it, so the refusal always has a way forward.
///
/// The decision records the closure-review document id, revision (`version`) and `content_hash`
/// it saw in `via.closure_document`. An edit after the approval changes the row's version and
/// content_hash, so the old decision no longer describes what is being closed.
///
/// `approvals.decide` records the document it saw when the project has a published one. A decision
/// from another writer carries none, and only a decision that names a document is judged here. An
/// agent role's decision is also about the project's newest review: one published since asks for a
/// new decision.
pub(crate) async fn stale_closure_document_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    gate_id: Uuid,
) -> Result<Option<String>, ActionError> {
    let decisions = approval_store::list_decisions_for_approvals_tx(&mut *tx, tenant, &[gate_id])
        .await
        .map_err(|error| {
            tracing::error!(%error, "close gate: read the closure decisions' documents");
            ActionError::internal()
        })?;
    for decision in decisions
        .iter()
        .filter(|decision| decision.decision == "approve")
    {
        let Some(reference) = decision
            .via
            .as_ref()
            .and_then(|via| via.get("closure_document"))
        else {
            continue;
        };
        let Some(id) = reference
            .get("id")
            .and_then(Value::as_str)
            .and_then(|raw| raw.parse::<Uuid>().ok())
        else {
            return Ok(Some(
                "the closure decision names no readable closure-review document; request a new \
                 closure decision"
                    .to_owned(),
            ));
        };
        let revision = reference.get("revision").and_then(Value::as_i64);
        let content_hash = reference.get("content_hash").and_then(Value::as_str);
        let published_at = reference.get("published_at").and_then(Value::as_str);
        let updated_at = reference.get("updated_at").and_then(Value::as_str);
        let current = document_store::get_document_tx(&mut *tx, tenant, id)
            .await
            .map_err(|error| {
                tracing::error!(%error, "close gate: read the closure review document");
                ActionError::internal()
            })?;
        let Some(current) = current else {
            return Ok(Some(format!(
                "the closure-review document {id} the closure decision relied on no longer \
                 exists; request a new closure decision"
            )));
        };
        let current_published_at = current.published_at.map(|at| at.to_rfc3339());
        let current_updated_at = current.updated_at.to_rfc3339();
        let current_revision = i64::try_from(current.version.get()).unwrap_or(i64::MAX);
        // A document without a content hash is recorded with an empty one.
        if current.status != "active"
            || current.published_at.is_none()
            || Some(current_revision) != revision
            || current.content_hash.as_deref().unwrap_or_default()
                != content_hash.unwrap_or_default()
            || current_published_at.as_deref() != published_at
            || Some(current_updated_at.as_str()) != updated_at
        {
            return Ok(Some(format!(
                "the closure-review document {id} changed after the closure decision: it was revision {revision:?} / content_hash {content_hash:?} / published_at {published_at:?} / updated_at {updated_at:?}, now revision {current_revision} / content_hash {:?} / published_at {:?} / updated_at {current_updated_at:?}; request a new closure decision",
                current.content_hash, current_published_at
            )));
        }
    }
    agent_review_changed(&mut *tx, tenant, gate_id).await
}

/// The embedded output standard. `include_str!` fails the build if the file moves.
const OUTPUT_STANDARD: &str = include_str!("../../../seed/output-standard.json");

/// The profile phases an artefact requirement binds, in ADM order. Preliminary is the
/// capability page, not a per-project phase.
const PROFILE_PHASES: [&str; 8] = ["a", "b", "c", "d", "e", "f", "g", "h"];

/// Refuse with `409 closure_mandatory_artefacts_missing` unless the project holds every
/// artefact the output standard and the adopted ADM profile require of it.
///
/// Four sources, read directly (never a generated register or the standards pack):
///
/// * the project's first matching standard class (`now` + `closure` documents);
/// * the standard's mandatory project templates that apply — PMP always, the Phase-G pair (the
///   contract and its compliance review are already enforced above), a declared category, and
///   the TOGAF set for a governed project. `change-control` is a register change,
///   `project-baseline` a baseline row, everything else a published document;
/// * the adopted profile's `artifact_requirements` from phase A through the project's phase, as
///   approved artefacts of the required type.
///
/// An archived `measured_status` and a `viability` fold/close-by-decision are the only
/// exemptions: the tranche that is not authorised was already refused above, and a bare
/// standalone project returns before this check.
async fn assert_mandatory_artefacts(
    tx: &mut PgConnection,
    tenant: TenantId,
    project: &Project,
    builder: Option<Uuid>,
) -> Result<(), ActionError> {
    if mandatory_artefacts_exempt(project) {
        return Ok(());
    }
    // A programme project is contract-bound by the Phase-G block above; a standalone project
    // is governed only when it holds a live delivery contract of its own.
    let governed = project.programme_id.is_some()
        || architecture_store::live_delivery_contract_tx(&mut *tx, tenant, project.id)
            .await
            .map_err(|error| {
                tracing::error!(%error, "close gate: read the delivery contract");
                ActionError::internal()
            })?
            .is_some();
    let (documents, change_control, baseline) = mandatory_artefacts(project, governed);
    let mut missing: Vec<String> = Vec::new();

    if !documents.is_empty() {
        let published = document_store::published_categories_tx(&mut *tx, tenant, project.id)
            .await
            .map_err(|error| {
                tracing::error!(%error, "close gate: read published mandatory documents");
                ActionError::internal()
            })?;
        missing.extend(
            documents
                .iter()
                .filter(|category| !published.iter().any(|slot| slot == *category))
                .cloned(),
        );
    }
    if change_control {
        let rows = spine_store::list_register_tx(&mut *tx, tenant, project.id, None)
            .await
            .map_err(|error| {
                tracing::error!(%error, "close gate: read the project's registers");
                ActionError::internal()
            })?;
        if !rows.iter().any(|row| row.kind == "change") {
            missing.push("change-control".to_owned());
        }
    }
    if baseline {
        let rows = spine_store::list_baselines_tx(&mut *tx, tenant, project.id)
            .await
            .map_err(|error| {
                tracing::error!(%error, "close gate: read the project's baselines");
                ActionError::internal()
            })?;
        if rows.is_empty() {
            missing.push("project-baseline".to_owned());
        }
    }
    missing.extend(profile_missing_artefacts(&mut *tx, tenant, project).await?);
    missing.sort_unstable();
    missing.dedup();
    if missing.is_empty() {
        // SPEC_V2 §8.3 independent acceptance (close_gate.bpmn): the builder's own documents do
        // not certify the closure. When every required document was authored by the builder,
        // the closure lacks an independent acceptance and is refused.
        if let Some(builder) = builder {
            let provenance =
                document_store::published_document_provenance_tx(&mut *tx, tenant, project.id)
                    .await
                    .map_err(|error| {
                        tracing::error!(%error, "close gate: read the documents' authors");
                        ActionError::internal()
                    })?;
            let required: Vec<_> = provenance
                .iter()
                .filter(|(category, _)| {
                    category.as_deref().is_some_and(|category| {
                        documents.iter().any(|required| required == category)
                    })
                })
                .collect();
            let independent = required
                .iter()
                .any(|(_, author)| author.is_some_and(|author| author != builder));
            if !required.is_empty() && !independent {
                return Err(ActionError::new(
                    409,
                    "closure_acceptance_missing",
                    "every required document was authored by the builder; the closure needs an \
                     independent acceptance",
                ));
            }
        }
        return Ok(());
    }
    Err(ActionError::new(
        409,
        "closure_mandatory_artefacts_missing",
        format!(
            "project {} cannot close until its mandatory artefacts exist (missing: {})",
            project.key,
            missing.join(", ")
        ),
    ))
}

/// Whether a register row is a live entry, not a closed or archived one.
///
/// `close_gate.bpmn` reads the four running registers. A row that is archived, closed,
/// cancelled or retired is history and does not close its kind; a risk stays live while it is
/// open, assessed, mitigating or accepted (the programme register vocabulary),
/// and an issue is live only while it is open.
fn register_row_is_live(row: &spine_store::RegisterRecord) -> bool {
    let status = row.status.trim().to_ascii_lowercase();
    if matches!(
        status.as_str(),
        "archived" | "closed" | "cancelled" | "retired"
    ) {
        return false;
    }
    match row.kind.as_str() {
        "risk" => matches!(
            status.as_str(),
            "open" | "assessed" | "mitigating" | "accepted"
        ),
        "issue" => status == "open",
        _ => !status.is_empty(),
    }
}

/// Whether the mandatory artefact set does not bind this project.
///
/// An archived measurement is history, and a retrospective's fold/close-by-decision verdict
/// closes a project the programme decided not to complete; neither has live artefacts to owe.
/// A standalone project without a closure gate never reaches this check (the gate's first
/// early return covers it), and an unauthorised tranche was already refused above.
fn mandatory_artefacts_exempt(project: &Project) -> bool {
    if project.meta.get("measured_status").and_then(Value::as_str) == Some("archived") {
        return true;
    }
    matches!(
        project.meta.get("viability").and_then(Value::as_str),
        Some("fold" | "close-by-decision")
    )
}

/// The project's ADM track, from the same two facts the generator uses: `meta.adm_profile`
/// naming an architecture profile wins; otherwise `meta.track == "programme"`.
///
/// The owner's tailoring (2026-11-24) gives the delivery track Preliminary, A-D and the Phase-G
/// review; E-H belong to the architecture track. `mandatory_artefacts` applies this so a
/// delivery project is not asked for artefacts the standard never instanced for it.
fn architecture_track(meta: &Value) -> bool {
    if let Some(named) = meta.get("adm_profile").and_then(Value::as_str) {
        let named = named.trim().to_ascii_lowercase();
        if !named.is_empty() {
            return named.contains("architecture")
                || matches!(named.as_str(), "programme" | "a-h" | "ah");
        }
    }
    meta.get("track")
        .and_then(Value::as_str)
        .is_some_and(|track| track.trim().eq_ignore_ascii_case("programme"))
}

/// The document categories and typed rows the standard requires of `project`.
///
/// The output standard's first matching class is read for every project, so no project can
/// close without the outputs its class declares (`now` + `closure`). The declaration in
/// `meta.expected_outputs` / `meta.closure_outputs` is enforced separately by the output gate
/// above; the class is the standard's own copy and is not weakened by editing it.
fn mandatory_artefacts(project: &Project, governed: bool) -> (Vec<String>, bool, bool) {
    let standard: Value =
        serde_json::from_str(OUTPUT_STANDARD).expect("seed/output-standard.json is valid JSON");
    let declared = closure_outputs(&project.meta);
    let mut documents: Vec<String> = Vec::new();
    let mut change_control = false;
    let mut baseline = false;
    if let Some(class) = class_for(&standard, project) {
        for field in ["now", "closure"] {
            if let Some(categories) = class[field].as_array() {
                for category in categories.iter().filter_map(Value::as_str) {
                    // A structural category is evidenced by typed rows, and Phase G binds the
                    // contract and its compliance review. The class is mapped the same way the
                    // template loop below maps it, or the class would demand a document for a
                    // record that is a register or a baseline.
                    match category {
                        "change-control" => {
                            change_control = true;
                            continue;
                        }
                        "project-baseline" => {
                            baseline = true;
                            continue;
                        }
                        "delivery-contract" | "compliance-review" => continue,
                        _ => {}
                    }
                    if !documents.iter().any(|seen| seen == category) {
                        documents.push(category.to_owned());
                    }
                }
            }
        }
    }
    if let Some(templates) = standard["templates"].as_object() {
        for (key, template) in templates {
            if template["mandatory"].as_bool() != Some(true) {
                continue;
            }
            if template["subject_kind"].as_str() != Some("project") {
                continue;
            }
            let named = template["standard"].as_str().unwrap_or_default();
            let declared_here = declared.iter().any(|slot| slot == key);
            // The TOGAF set follows the ADM tailoring: a delivery project owes the contract and
            // its review (enforced by the Phase-G block, and skipped below) and the outputs its
            // class declares, not the architecture track's E/F artefacts. Demanding the whole
            // governed set put four categories on delivery projects that the standard's own
            // `applies()` never instanced for them (measured 2026-11-25).
            let applies = named == "PMP"
                || (named == "TOGAF"
                    && governed
                    && (declared_here || architecture_track(&project.meta)))
                || declared_here;
            if !applies {
                continue;
            }
            // Phase G above already binds the live contract and its compliance review.
            if matches!(key.as_str(), "delivery-contract" | "compliance-review") {
                continue;
            }
            match key.as_str() {
                "change-control" => change_control = true,
                "project-baseline" => baseline = true,
                _ => {
                    let category = template["document_category"]
                        .as_str()
                        .unwrap_or(key.as_str());
                    if !documents.iter().any(|seen| seen == category) {
                        documents.push(category.to_owned());
                    }
                }
            }
        }
    }
    (documents, change_control, baseline)
}

/// The first standard class whose `when` facts all match the project.
fn class_for<'a>(standard: &'a Value, project: &Project) -> Option<&'a Value> {
    let facts = json!({
        "key": project.key,
        "track": project.meta.get("track").cloned().unwrap_or(Value::Null),
        "status": project.status,
        "measured_status": project.meta.get("measured_status").cloned().unwrap_or(Value::Null),
    });
    standard["classes"].as_array()?.iter().find(|class| {
        class["when"].as_object().is_some_and(|when| {
            when.iter()
                .all(|(key, value)| facts.get(key) == Some(value))
        })
    })
}

/// The profile's required artefact types the project has no approved artefact for.
async fn profile_missing_artefacts(
    tx: &mut PgConnection,
    tenant: TenantId,
    project: &Project,
) -> Result<Vec<String>, ActionError> {
    let profile = architecture_store::get_profile_tx(&mut *tx, tenant, None)
        .await
        .map_err(|error| {
            tracing::error!(%error, "close gate: read the ADM profile");
            ActionError::internal()
        })?;
    let Some(profile) = profile else {
        return Ok(Vec::new());
    };
    if profile.status != "adopted" {
        return Ok(Vec::new());
    }
    let phase = project
        .phase_code
        .as_deref()
        .map(str::trim)
        .map(str::to_ascii_lowercase)
        .or_else(|| {
            project
                .meta
                .get("adm_phase")
                .and_then(Value::as_str)
                .map(str::trim)
                .map(str::to_ascii_lowercase)
        });
    let Some(phase) = phase else {
        return Ok(Vec::new());
    };
    let Some(limit) = PROFILE_PHASES.iter().position(|slot| *slot == phase) else {
        return Ok(Vec::new());
    };
    let mut required: BTreeSet<String> = BTreeSet::new();
    for slot in &PROFILE_PHASES[..=limit] {
        if let Some(plateaus) = profile
            .artifact_requirements
            .get(*slot)
            .and_then(Value::as_object)
        {
            for kinds in plateaus.values().filter_map(Value::as_array) {
                required.extend(kinds.iter().filter_map(Value::as_str).map(str::to_owned));
            }
        }
    }
    if required.is_empty() {
        return Ok(Vec::new());
    }
    let standard = architecture_store::list_standard_tx(&mut *tx, tenant)
        .await
        .map_err(|error| {
            tracing::error!(%error, "close gate: read the artefact standard");
            ActionError::internal()
        })?;
    let key_by_id: HashMap<Uuid, &str> = standard
        .iter()
        .map(|row| (row.id, row.key.as_str()))
        .collect();
    let artifacts =
        architecture_store::list_artifacts_tx(&mut *tx, tenant, Some(project.id), None, None)
            .await
            .map_err(|error| {
                tracing::error!(%error, "close gate: read the project's artefacts");
                ActionError::internal()
            })?;
    let mut actual: BTreeSet<String> = BTreeSet::new();
    for artifact in artifacts.iter().filter(|row| row.status == "approved") {
        match artifact
            .artifact_type_id
            .and_then(|id| key_by_id.get(&id).copied())
        {
            Some(key) => {
                actual.insert(key.to_owned());
            }
            None => {
                actual.insert(artifact.artifact_kind.clone());
            }
        }
    }
    Ok(required.difference(&actual).cloned().collect())
}

/// Refuse with `409 closure_open_p0` while the project owns an open P0 finding or rework card.
///
/// The findings are read from the committed ledger (never the generated rework register) and
/// the materialised cards from the board, so a package whose card does not exist yet (#545) is
/// still caught by its finding, and a finding the audit has not yet picked up is still caught by
/// its card.
async fn assert_no_open_p0(
    tx: &mut PgConnection,
    tenant: TenantId,
    project: &Project,
) -> Result<(), ActionError> {
    let mut open: Vec<String> =
        conveyor_domain::findings::open_p0_findings(&project.key, chrono::Utc::now())
            .into_iter()
            .map(|finding| finding.id)
            .collect();
    let cards = card_store::open_p0_rework_packages_tx(&mut *tx, tenant, &project.key)
        .await
        .map_err(|error| {
            tracing::error!(%error, "close gate: read open P0 rework cards");
            ActionError::internal()
        })?;
    open.extend(cards);
    open.sort_unstable();
    open.dedup();
    if open.is_empty() {
        return Ok(());
    }
    Err(ActionError::new(
        409,
        "closure_open_p0",
        format!(
            "project {} owns open P0 work (open: {})",
            project.key,
            open.join(", ")
        ),
    ))
}

/// Refuse with `409 closure_open_cards` / `409 closure_open_runs` while the project owns an open
/// card or a live run (G6 closure truth: "no open card or run", conveyor#4295).
///
/// The open cards are the project's non-archived cards on its boards in a lane whose kind is not
/// `done` or `archive`, minus the project's own start card: every project is born with one in its
/// intake lane, the start seam owns it (`projects.start` / `projects.execute`), and a tenant
/// without a published start process records a pending start and can never move that card out of
/// intake — counting it would make closure impossible for a legitimate configuration (the same
/// exclusion `wip.pull`'s compensation makes). A live start run is still caught by the run rule
/// below, which has no exclusion.
///
/// The live runs are every run of the project in `queued`, `running` or `waiting_approval`,
/// card-scoped or project-scoped, root or child (`live_project_run_tx` only reads card-less root
/// runs). Both definitions match `scripts/build-programme-progress.py`'s `open_cards` and
/// `open_runs`, so a project the progress reader reports as having open work cannot close.
async fn assert_no_open_work(
    tx: &mut PgConnection,
    tenant: TenantId,
    project: &Project,
) -> Result<(), ActionError> {
    let preferred = project
        .meta
        .get(crate::board::projects::START_META_CARD_ID)
        .and_then(Value::as_str)
        .and_then(|raw| raw.parse::<Uuid>().ok());
    let start_card = project_store::project_start_card_tx(
        &mut *tx,
        tenant,
        project.id,
        crate::board::projects::START_CARD_TYPE_CODE,
        preferred,
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "close gate: read the project's start card");
        ActionError::internal()
    })?;
    let cards = card_store::open_cards_for_project_tx(&mut *tx, tenant, project.id, start_card)
        .await
        .map_err(|error| {
            tracing::error!(%error, "close gate: read the project's open cards");
            ActionError::internal()
        })?;
    if !cards.is_empty() {
        let open: Vec<String> = cards
            .iter()
            .map(|(id, name)| format!("{name} ({id})"))
            .collect();
        return Err(ActionError::new(
            409,
            "closure_open_cards",
            format!(
                "project {} has open cards (open: {})",
                project.key,
                open.join(", ")
            ),
        ));
    }
    let runs = run_store::live_runs_for_project_tx(&mut *tx, tenant, project.id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "close gate: read the project's live runs");
            ActionError::internal()
        })?;
    if !runs.is_empty() {
        let live: Vec<String> = runs
            .iter()
            .map(|(id, status)| format!("{id} ({status})"))
            .collect();
        return Err(ActionError::new(
            409,
            "closure_open_runs",
            format!(
                "project {} has live runs (open: {})",
                project.key,
                live.join(", ")
            ),
        ));
    }
    Ok(())
}

/// A dependency is met when its project is closed or archived. `archived` covers a superseded
/// slice (S06a); every other status — draft, active, paused — is still open work.
fn is_met(status: &str) -> bool {
    matches!(status, "closed" | "archived")
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{
        OUTPUT_STANDARD, architecture_track, class_for, closure_outputs,
        closure_review_items_are_none, closure_review_open_items, mandatory_artefacts,
    };

    /// @verify=ARCHCLS.2 — the gate asks an architecture project for every document of the
    /// `programme` class, the baseline and change control included.
    #[test]
    fn an_architecture_project_owes_the_programme_set() {
        let project = conveyor_domain::Project {
            id: uuid::Uuid::nil(),
            key: "ARCH-TEST".to_owned(),
            name: "An architecture project".to_owned(),
            description: String::new(),
            status: "active".to_owned(),
            programme_id: None,
            portfolio_id: uuid::Uuid::nil(),
            project_type_code: None,
            phase_code: None,
            owner_user_id: None,
            repo_url: None,
            meta: json!({"track": "architecture"}),
            parent_project_id: None,
            version: conveyor_domain::Version::INITIAL,
        };
        let standard: serde_json::Value =
            serde_json::from_str(OUTPUT_STANDARD).expect("the standard");
        let class = class_for(&standard, &project).expect("an architecture class");
        assert_eq!(class["name"], "architecture");

        let (documents, change_control, baseline) = mandatory_artefacts(&project, true);
        assert!(change_control, "change control is owed");
        assert!(baseline, "the project baseline is owed");
        let programme = standard["classes"]
            .as_array()
            .expect("classes")
            .iter()
            .find(|class| class["name"] == "programme")
            .expect("the programme class");
        for category in ["now", "closure"]
            .into_iter()
            .flat_map(|field| programme[field].as_array().expect("a category list"))
            .filter_map(serde_json::Value::as_str)
        {
            // Typed rows (the two flags above) and the Phase-G records are not documents here.
            if matches!(
                category,
                "change-control" | "project-baseline" | "delivery-contract" | "compliance-review"
            ) {
                continue;
            }
            assert!(
                documents.iter().any(|document| document == category),
                "{category} is not asked for: {documents:?}"
            );
        }
    }

    #[test]
    fn the_adm_track_follows_the_owner_tailoring() {
        assert!(architecture_track(&json!({"track": "programme"})));
        assert!(architecture_track(
            &json!({"adm_profile": "architecture-capability"})
        ));
        assert!(architecture_track(&json!({"adm_profile": "a-h"})));
        assert!(!architecture_track(&json!({"track": "v2"})));
        assert!(!architecture_track(&json!({})));
        assert!(!architecture_track(
            &json!({"adm_profile": "", "track": "v2"})
        ));
    }

    #[test]
    fn closure_outputs_merges_expected_and_closure_in_order() {
        let meta = json!({
            "expected_outputs": ["project-brief", " evidence ", "project-brief", 7],
            "closure_outputs": ["evidence", "closure-review", "", null]
        });
        assert_eq!(
            closure_outputs(&meta),
            vec![
                "project-brief".to_owned(),
                "evidence".to_owned(),
                "closure-review".to_owned()
            ]
        );
    }

    #[test]
    fn closure_outputs_absent_is_empty() {
        assert!(closure_outputs(&json!({})).is_empty());
        assert!(closure_outputs(&json!({"expected_outputs": "project-brief"})).is_empty());
        assert!(closure_outputs(&json!({"closure_outputs": 3})).is_empty());
    }

    /// The closed set is `scripts/ci/tests/closure_reviews.sh`'s, exactly.
    #[test]
    fn a_closure_review_open_items_section_has_the_closed_set() {
        for item in ["", "None.", "none", "No open items.", "no open items."] {
            let body = format!("## Open items\n\n{item}\n\n## Decision\n\nClose.\n");
            let items = closure_review_open_items(&body).expect("the section is present");
            assert!(
                closure_review_items_are_none(&items),
                "{item:?} must read as no open item"
            );
        }
    }

    #[test]
    fn a_closure_review_open_items_section_is_extracted_until_the_next_heading() {
        let body = "# Closure review\n\n## Open items\n\n<!-- owner: PM -->\n\n1. the sandbox \
                    proof has no receipt\n2. the seed row is stale\n\n## Decision\n\nClose.\n";
        let items = closure_review_open_items(body).expect("the section is present");
        assert_eq!(
            items,
            vec![
                "1. the sandbox proof has no receipt".to_owned(),
                "2. the seed row is stale".to_owned()
            ]
        );
        assert!(!closure_review_items_are_none(&items));
    }

    /// The standard's skeleton lesson ("what remains … `none` when nothing does") is authoring
    /// guidance, not a statement that nothing remains; an unfinished review is open. A review with
    /// no section cannot certify "none", so the parser reports it as absent.
    #[test]
    fn the_authoring_placeholder_is_open_and_a_mixed_section_is_open() {
        let placeholder = "## Open items\n\nWhat remains, with an owner and a next step; `none` \
                           when nothing does.\n\n## Decision\n\nClose.\n";
        assert!(!closure_review_items_are_none(
            &closure_review_open_items(placeholder).expect("the section is present")
        ));
        let mixed = "## Open items\n\nNone.\n\n1. one leftover\n\n## Decision\n\nClose.\n";
        assert!(!closure_review_items_are_none(
            &closure_review_open_items(mixed).expect("the section is present")
        ));
        assert!(closure_review_open_items("# Closure review\n\n## Decision\n\nClose.\n").is_none());
    }
}
