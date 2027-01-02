#![forbid(unsafe_code)]
//! Programme ordering — a project may not start while a typed dependency blocks it, a delivery
//! project may not start until its inception outputs are published, and a project may not close
//! until every output it declares (`expected_outputs` and `closure_outputs`) is published.
//!
//! The dependency authority is the typed `project_dependency` table (#2604): a `blocks` edge
//! `from A to B` says A blocks B, and B may not start until A is FULLY DONE. Legacy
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
//! A dependency is met when its project is FULLY DONE
//! ([`conveyor_store::tranche_exit::project_fully_done_tx`]); an `archived` project is not.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use conveyor_domain::{AssetStatus, Project, project_meta};
use conveyor_store::closure_review::{
    ClosureReviewGap, closure_reviews_gap, open_item_text, proof_is_substantive,
};
use conveyor_store::tranche_exit::project_fully_done_tx;
use conveyor_store::{
    TenantId, approval as approval_store, architecture as architecture_store, card as card_store,
    document as document_store, governance as governance_store, project as project_store,
    run as run_store, spine as spine_store,
};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::ActionError;

/// Refuse with `409 blocked_by` unless every typed `blocks` dependency of the project is
/// FULLY DONE (#4677 G8).
///
/// A `project_dependency` edge `from_project → to_project` of kind `blocks` says the source
/// blocks the target. The dependents of `project_id` are the edges whose `to_project` is the
/// project; a blocker's status alone (`closed` or `archived`) no longer satisfies the edge: the
/// blocker must be FULLY DONE — `closed` (never merely `archived`), carrying a published
/// `closure-review` with no open item, and recording no `unproven` or `held-open` claim. The
/// error names the project and the blockers, so the console and an agent see the same reason.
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
    let blockers: Vec<(Uuid, String, String, Value)> = sqlx::query_as(
        "SELECT blocker.id, blocker.key, blocker.status, blocker.meta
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
    let mut open: Vec<String> = Vec::new();
    for (blocker_id, key, status, meta) in blockers {
        let done = project_fully_done_tx(&mut *tx, tenant, blocker_id, &status, &meta)
            .await
            .map_err(|error| {
                tracing::error!(%error, "programme: read the prerequisite closure reviews");
                ActionError::internal()
            })?;
        if !done {
            open.push(key);
        }
    }
    if open.is_empty() {
        return Ok(());
    }
    Err(ActionError::new(
        409,
        "blocked_by",
        format!(
            "project {} is blocked by {} not FULLY DONE: {}",
            project.key,
            if open.len() == 1 {
                "a prerequisite"
            } else {
                "prerequisites"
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

/// Refuse with `409 closure_open_items_present` when a counted published `closure-review`
/// document of the project still records an unresolved open item, and with
/// `409 closure_review_stale` when the project was reopened and no review was published at or
/// after the reopening.
///
/// Owner ruling 2026-12-11, refined by the Part 3 rulings (2026-12-31):
///
/// * only published, active closure reviews count, and each must carry a plain `## Open items`
///   section;
/// * every currently published counted review is read (not only the newest): an older open item
///   stops counting only when a later counted review names that item as resolved, with proof;
/// * when the project has `meta.reopened_at`, only reviews published at or after that instant
///   count, and a project with no such review is refused `closure_review_stale`;
/// * the reading is [`closure_reviews_gap`], which the start of a dependent project asks too.
///
/// The refusal names the review and the first unresolved item; it writes nothing.
pub(crate) async fn assert_closure_reviews_carry_no_open_items(
    tx: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
) -> Result<(), ActionError> {
    let project = project_store::get_project_tx(&mut *tx, tenant, project_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "close gate: read the project");
            ActionError::internal()
        })?
        .ok_or_else(|| ActionError::resource_not_found("project"))?;
    let since = reopened_at(&project)?;
    let reviews = document_store::published_bodies_with_published_at_tx(
        &mut *tx,
        tenant,
        project_id,
        "closure-review",
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "close gate: read the closure reviews");
        ActionError::internal()
    })?;
    match closure_reviews_gap(&reviews, since) {
        None => Ok(()),
        Some(ClosureReviewGap::Stale { reopened_at }) => Err(ActionError::new(
            409,
            "closure_review_stale",
            format!(
                "the project {} was reopened at {} and has no closure review published at or \
                 after that time; a review published before the reopening does not count",
                project.key,
                reopened_at.to_rfc3339()
            ),
        )),
        Some(ClosureReviewGap::NoSection { title }) => Err(ActionError::new(
            409,
            "closure_open_items_present",
            format!(
                "the closure review {title:?} has no '## Open items' section — a closure \
                 review must state that none remains (owner ruling 2026-12-11)"
            ),
        )),
        Some(ClosureReviewGap::OpenItem { title, item }) => Err(ActionError::new(
            409,
            "closure_open_items_present",
            format!(
                "the closure review {title:?} carries an open item — that is not a closure \
                 (owner ruling 2026-12-11): {item}; to discharge it, publish a later closure \
                 review whose section \"## Open items of the earlier review — discharged\" \
                 holds the line \"- {} — discharged by <evidence>\", with a commit, a link, a \
                 file path or an issue number as <evidence>",
                open_item_text(&item)
            ),
        )),
    }
}

/// The bodies of the closure reviews that count for `project_id`: published, active, and (when
/// the project was reopened) published at or after the reopening.
async fn counted_closure_review_bodies(
    tx: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
) -> Result<Vec<String>, ActionError> {
    let project = project_store::get_project_tx(&mut *tx, tenant, project_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "close gate: read the project");
            ActionError::internal()
        })?
        .ok_or_else(|| ActionError::resource_not_found("project"))?;
    let since = reopened_at(&project)?;
    let reviews = document_store::published_bodies_with_published_at_tx(
        &mut *tx,
        tenant,
        project_id,
        "closure-review",
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "close gate: read the closure reviews");
        ActionError::internal()
    })?;
    Ok(reviews
        .into_iter()
        .filter(|review| since.is_none_or(|at| review.3 >= at))
        .map(|review| review.2)
        .collect())
}

/// Whether any counted closure review body states explicitly that a register kind had no rows.
///
/// Accepted forms, case-insensitive and ignoring punctuation between words (so `risk: none`,
/// `risk — none`, `No risk rows;` all normalise):
///
/// * `no <kind> row(s)`, `no open <kind>(s)`, `no open <kind> row(s)`;
/// * `no <kind>(s) recorded`;
/// * `<kind>: none`, `<kind> — none`;
/// * `none recorded for (the) <kind>(s)`, `none for (the) <kind>(s)`.
///
/// A positive line such as `registers: risk R-1, issue I-1` matches none of them.
fn closure_review_states_no_register_rows(reviews_bodies: &[&str], kind: &str) -> bool {
    let (singular, plural) = match kind {
        "risk" => ("risk", "risks"),
        "issue" => ("issue", "issues"),
        "assumption" => ("assumption", "assumptions"),
        "dependency" => ("dependency", "dependencies"),
        _ => return false,
    };
    reviews_bodies.iter().any(|body| {
        body.lines()
            .any(|line| line_states_no_register_rows(line, singular, plural))
    })
}

fn line_states_no_register_rows(line: &str, kind: &str, plural: &str) -> bool {
    let mut padded = String::with_capacity(line.len() + 2);
    padded.push(' ');
    let mut last_space = true;
    for ch in line.to_ascii_lowercase().chars() {
        if ch.is_ascii_alphanumeric() {
            padded.push(ch);
            last_space = false;
        } else if !last_space {
            padded.push(' ');
            last_space = true;
        }
    }
    if !last_space {
        padded.push(' ');
    }
    let patterns = [
        format!(" no {kind} row "),
        format!(" no {kind} rows "),
        format!(" no open {kind} "),
        format!(" no open {plural} "),
        format!(" no open {kind} row "),
        format!(" no open {kind} rows "),
        format!(" no open {plural} rows "),
        format!(" no {plural} recorded "),
        format!(" no {kind} recorded "),
        format!(" {kind} none "),
        format!(" {plural} none "),
        format!(" none recorded for {kind} "),
        format!(" none recorded for the {kind} "),
        format!(" none recorded for {plural} "),
        format!(" none recorded for the {plural} "),
        format!(" none for {kind} "),
        format!(" none for the {kind} "),
        format!(" none for {plural} "),
        format!(" none for the {plural} "),
    ];
    patterns
        .iter()
        .any(|pattern| padded.contains(pattern.as_str()))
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
///
/// Every rule binds whatever the project's status: a caller refuses a project that is already
/// closed or archived before it asks the gate (anchor #4725).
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
        // A project closes in any live tranche (#4597); a retired, paused, stopped or undeclared
        // tranche is refused.
        spine_store::assert_project_tranche_can_close_tx(&mut *tx, tenant, project_id)
            .await
            .map_err(|error| match error {
                spine_store::PlanStoreError::Illegal(
                    conveyor_domain::spine::PlanError::TrancheNotAuthorised,
                ) => ActionError::new(
                    409,
                    "closure_tranche_not_authorised",
                    "the project's tranche is retired, paused, stopped or undeclared; a project closes only in a live tranche",
                ),
                other => {
                    tracing::error!(error = %other, "close gate: tranche state");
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
    // conveyor#4608: the decision must be about the current scope.
    if let Some(stale) = stale_close_approval(&mut *tx, tenant, &project, gate_id).await? {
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
    // H6 (anchor #4725): a clean review may have no findings, but it must list what was checked
    // with its evidence; only an empty review is refused.
    if compliance_review_is_empty(&review.findings, &review.evidence) {
        return Err(ActionError::new(
            409,
            "closure_review_empty",
            format!(
                "the Phase-G compliance review {} records no findings and no list of what was \
                 checked with its evidence; an empty review does not count",
                review.id
            ),
        ));
    }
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
        let mut approved_baselines: Vec<(&str, spine_store::BaselineRecord)> = Vec::new();
        if let Some(scope) = baseline.clone() {
            approved_baselines.push(("scope", scope));
        }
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
            let Some(record) = baseline else {
                return Err(ActionError::new(
                    409,
                    code,
                    format!("the project has no approved {kind} baseline"),
                ));
            };
            approved_baselines.push((kind, record));
        }
        // H4 (anchor #4725): for each approved baseline kind the frozen plan must hold at least
        // one work package and one deliverable; an empty plan is not a baseline. An empty
        // register snapshot is not a failure.
        for (kind, record) in &approved_baselines {
            if let Some(gap) = baseline_plan_gap(&record.snapshot) {
                return Err(ActionError::new(
                    409,
                    "closure_baseline_empty",
                    format!(
                        "project {} has an approved {kind} baseline ({}) over an empty plan: {}; \
                         a baseline over an empty plan does not count",
                        project.key, record.id, gap
                    ),
                ));
            }
        }
        let wbs = spine_store::list_wbs_tx(&mut *tx, tenant, project_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, "close gate: read the project's WBS");
                ActionError::internal()
            })?;
        let changes = spine_store::approved_changes_tx(&mut *tx, tenant, project_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, "close gate: read the project's changes");
                ActionError::internal()
            })?;
        // H2 (anchor #4725): a project closes with at least one accepted deliverable, every
        // work package accepted (or cancelled under an approved change naming it), and every
        // deliverable accepted (or cancelled under an approved change naming it).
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
        for (kind, code) in [
            ("work_package", "closure_work_package_open"),
            ("deliverable", "closure_deliverable_open"),
        ] {
            let open: Vec<&spine_store::WbsRecord> = wbs
                .iter()
                .filter(|node| node.kind == kind && !wbs_node_counts_as_done(node, &changes))
                .collect();
            if !open.is_empty() {
                let listed: Vec<String> = open
                    .iter()
                    .map(|node| format!("{:?} ({}, status {})", node.title, node.id, node.status))
                    .collect();
                return Err(ActionError::new(
                    409,
                    code,
                    format!(
                        "project {} still holds a {kind} that is not done ({}): a {kind} counts \
                         as done only when accepted, or when cancelled under a change whose \
                         approval request named its id in covers_node_ids",
                        project.key,
                        listed.join(", ")
                    ),
                ));
            }
        }
        // H5 (anchor #4725): scope drift against the approved scope baseline must be covered by
        // approved changes naming every differing node id, or by a compliant newer scope
        // baseline.
        let scope_baseline = approved_baselines
            .iter()
            .find(|(kind, _)| *kind == "scope")
            .map(|(_, record)| record.clone());
        if let Some(scope) = scope_baseline
            && let Some(detail) = scope_change_uncovered_tx(
                &mut *tx,
                tenant,
                project_id,
                &project.key,
                &scope,
                &wbs,
                &changes,
            )
            .await?
        {
            return Err(ActionError::new(
                409,
                "closure_scope_change_uncovered",
                detail,
            ));
        }
        let registers = spine_store::list_register_tx(&mut *tx, tenant, project_id, None)
            .await
            .map_err(|error| {
                tracing::error!(%error, "close gate: read the project's registers");
                ActionError::internal()
            })?;
        // H1b/H10 (anchor #4725): refuse on any open row of the four running kinds, with or
        // without text; a project with no substantive row of a kind closes only when its closure
        // review states explicitly that there were none for that kind.
        const REGISTER_KINDS: [&str; 4] = ["risk", "issue", "assumption", "dependency"];
        for kind in REGISTER_KINDS {
            let open: Vec<String> = registers
                .iter()
                .filter(|row| row.kind == kind && register_row_is_open(row))
                .map(|row| {
                    let label = if row.code.trim().is_empty() {
                        row.title.as_str()
                    } else {
                        row.code.as_str()
                    };
                    format!("{label} ({}, status {:?})", row.id, row.status)
                })
                .collect();
            if !open.is_empty() {
                return Err(ActionError::new(
                    409,
                    "closure_open_register_rows",
                    format!(
                        "project {} still holds open {kind} register rows ({}): a closure cannot \
                         leave a running register open; a {kind} row is settled only as {}",
                        project.key,
                        open.join(", "),
                        settled_register_statuses(kind).join(", ")
                    ),
                ));
            }
        }
        let review_bodies = counted_closure_review_bodies(&mut *tx, tenant, project_id).await?;
        let review_bodies: Vec<&str> = review_bodies.iter().map(String::as_str).collect();
        for kind in REGISTER_KINDS {
            let satisfied = registers
                .iter()
                .any(|row| row.kind == kind && register_row_satisfies(row));
            if !satisfied && !closure_review_states_no_register_rows(&review_bodies, kind) {
                return Err(ActionError::new(
                    409,
                    "closure_register_unstated",
                    format!(
                        "project {} has no {kind} register row with text; the closure review \
                         must state explicitly that there were none for {kind}",
                        project.key
                    ),
                ));
            }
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
    let standard: Value =
        serde_json::from_str(OUTPUT_STANDARD).expect("seed/output-standard.json is valid JSON");
    // H8 (anchor #4725): a non-exempt programme project must have an output class; a track
    // without one is refused by name (assigning the classes is record work, not code).
    if project.programme_id.is_some() && class_for(&standard, project).is_none() {
        let track = project
            .meta
            .get("track")
            .and_then(Value::as_str)
            .unwrap_or("(none)");
        return Err(ActionError::new(
            409,
            "closure_output_class_missing",
            format!(
                "project {} track {track:?} has no output class in the output standard; assign \
                 one before closing",
                project.key
            ),
        ));
    }
    let (documents, baseline) = mandatory_artefacts(&standard, project, governed);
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
    // H5 (anchor #4725): change control is measured by comparing the approved scope baseline
    // with the current scope at the gate; no change row is demanded when none was made.
    // H9 (anchor #4725): a baseline must be approved (`approved_by IS NOT NULL`), not merely a
    // row; the latest approved baseline of each kind present must freeze a non-empty plan (H4).
    if baseline {
        let rows = spine_store::list_baselines_tx(&mut *tx, tenant, project.id)
            .await
            .map_err(|error| {
                tracing::error!(%error, "close gate: read the project's baselines");
                ActionError::internal()
            })?;
        let mut latest_approved: BTreeMap<String, &spine_store::BaselineRecord> = BTreeMap::new();
        for row in &rows {
            if row.approved_by.is_none() {
                continue;
            }
            latest_approved.entry(row.kind.clone()).or_insert(row);
        }
        if latest_approved.is_empty() {
            missing.push("project-baseline".to_owned());
        } else {
            for (kind, row) in &latest_approved {
                if let Some(gap) = baseline_plan_gap(&row.snapshot) {
                    return Err(ActionError::new(
                        409,
                        "closure_baseline_empty",
                        format!(
                            "project {} has an approved {kind} baseline ({}) over an empty plan: \
                             {}; a baseline over an empty plan does not count",
                            project.key, row.id, gap
                        ),
                    ));
                }
            }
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

/// The plan gaps an approved baseline's snapshot may hold (H4, anchor #4725): its frozen `wbs`
/// must hold at least one `work_package` node and one `deliverable` node. An empty `register`
/// snapshot is not a gap. Returns what is missing, or `None` when the plan holds both.
fn baseline_plan_gap(snapshot: &Value) -> Option<String> {
    let nodes = snapshot.get("wbs").and_then(Value::as_array);
    let Some(nodes) = nodes else {
        return Some("the snapshot holds no wbs".to_owned());
    };
    if nodes.is_empty() {
        return Some("the snapshot's wbs is empty".to_owned());
    }
    let has = |kind: &str| {
        nodes
            .iter()
            .any(|node| node.get("kind").and_then(Value::as_str) == Some(kind))
    };
    let mut gaps: Vec<&str> = Vec::new();
    if !has("work_package") {
        gaps.push("no work_package node");
    }
    if !has("deliverable") {
        gaps.push("no deliverable node");
    }
    if gaps.is_empty() {
        None
    } else {
        Some(format!("{} in the snapshot's wbs", gaps.join(" and ")))
    }
}

/// Whether a JSON value carries text a reader can use: a string that is not blank and not a
/// placeholder, or a list or object holding one. A bare number or boolean says nothing on its own.
fn json_value_states_something(value: &Value) -> bool {
    match value {
        Value::String(text) => proof_is_substantive(text),
        Value::Array(items) => items.iter().any(json_value_states_something),
        Value::Object(map) => map.values().any(json_value_states_something),
        _ => false,
    }
}

/// Whether a Phase-G compliance review is empty (H6, anchor #4725): no findings, and no
/// `evidence.checks` list in which every entry names what was checked (`check`) with its
/// evidence (`evidence`).
pub(crate) fn compliance_review_is_empty(findings: &Value, evidence: &Value) -> bool {
    if json_value_states_something(findings) {
        return false;
    }
    !evidence
        .get("checks")
        .and_then(Value::as_array)
        .is_some_and(|checks| {
            !checks.is_empty()
                && checks.iter().all(|entry| {
                    entry
                        .get("check")
                        .and_then(Value::as_str)
                        .is_some_and(proof_is_substantive)
                        && entry
                            .get("evidence")
                            .is_some_and(json_value_states_something)
                })
        })
}

/// The node ids an approved change covers, lower-cased: the ids its row named when its gate was
/// approved, never the row's present text.
fn change_covers_node_ids(change: &spine_store::ApprovedChange) -> BTreeSet<String> {
    change
        .covers_node_ids
        .as_array()
        .map(|ids| {
            ids.iter()
                .filter_map(Value::as_str)
                .map(|id| id.trim().to_ascii_lowercase())
                .filter(|id| !id.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

/// Whether a change belongs to `baseline`: it was requested against it, or the baseline records
/// it as its cause.
fn change_is_tied_to_baseline(
    change: &spine_store::ApprovedChange,
    baseline: &spine_store::BaselineRecord,
) -> bool {
    change.baseline_ref == Some(baseline.id) || baseline.change_id == Some(change.id)
}

/// Whether a WBS node counts as done (H2, anchor #4725): `accepted`, or `cancelled` when an
/// approved change covers its id.
fn wbs_node_counts_as_done(
    node: &spine_store::WbsRecord,
    changes: &[spine_store::ApprovedChange],
) -> bool {
    match node.status.trim().to_ascii_lowercase().as_str() {
        "accepted" => true,
        "cancelled" => {
            let id = node.id.to_string();
            changes
                .iter()
                .any(|change| change_covers_node_ids(change).contains(&id))
        }
        _ => false,
    }
}

/// The work-package and deliverable node ids frozen in a baseline snapshot.
fn baseline_scope_node_ids(snapshot: &Value) -> BTreeSet<String> {
    snapshot
        .get("wbs")
        .and_then(Value::as_array)
        .map(|nodes| {
            nodes
                .iter()
                .filter(|node| {
                    matches!(
                        node.get("kind").and_then(Value::as_str),
                        Some("work_package" | "deliverable")
                    )
                })
                .filter_map(|node| node.get("id").and_then(Value::as_str))
                .map(|id| id.trim().to_ascii_lowercase())
                .filter(|id| !id.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

/// The project's current work-package and deliverable node ids.
fn current_scope_node_ids(wbs: &[spine_store::WbsRecord]) -> BTreeSet<String> {
    wbs.iter()
        .filter(|node| matches!(node.kind.as_str(), "work_package" | "deliverable"))
        .map(|node| node.id.to_string())
        .collect()
}

/// Whether the newer approved scope baseline `newer` is a compliant re-baseline of `previous`
/// (way (b), H5, anchor #4725): its approval was decided by someone other than the requester,
/// and the record names an approved change that caused it — on the baseline row (`change_id`) or
/// on the approval request, whichever holds it.
async fn re_baseline_is_compliant_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
    newer: &spine_store::BaselineRecord,
    previous: &spine_store::BaselineRecord,
    changes: &[spine_store::ApprovedChange],
) -> Result<bool, ActionError> {
    let Some(approver) = newer.approved_by else {
        return Ok(false);
    };
    let gate: Option<(Option<Uuid>, Value)> = sqlx::query_as(
        "SELECT requested_by, meta FROM approval
          WHERE tenant_id = $1 AND project_id = $2 AND gate = 'baseline'
            AND status = 'approved' AND meta->>'baseline_id' = $3
          ORDER BY created_at DESC, id DESC LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .bind(newer.id.to_string())
    .fetch_optional(&mut *tx)
    .await
    .map_err(|error| {
        tracing::error!(%error, "close gate: read the baseline approval request");
        ActionError::internal()
    })?;
    let (requested_by, meta) = gate.unwrap_or_default();
    if requested_by.unwrap_or(newer.taken_by) == approver {
        return Ok(false);
    }
    let requested_change = meta
        .get("change_id")
        .and_then(Value::as_str)
        .and_then(|raw| raw.parse::<Uuid>().ok());
    Ok(changes.iter().any(|change| {
        newer.change_id == Some(change.id)
            || (requested_change == Some(change.id) && change.baseline_ref == Some(previous.id))
    }))
}

/// The H5 (anchor #4725) scope change-control verdict: `None` when the scope drift is covered,
/// or the refusal detail listing the uncovered node ids and naming both compliant ways.
///
/// The latest approved scope baseline is the reference, unless it replaced an earlier one
/// without being a compliant re-baseline; then the difference is measured against the one it
/// replaced. A compliant re-baseline that holds the whole current scope covers it (way (b)).
/// Otherwise every differing work-package/deliverable id must be covered by the approved changes
/// of those baselines taken together (way (a)). Phases never count as drift.
async fn scope_change_uncovered_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
    project_key: &str,
    scope: &spine_store::BaselineRecord,
    wbs: &[spine_store::WbsRecord],
    changes: &[spine_store::ApprovedChange],
) -> Result<Option<String>, ActionError> {
    let current = current_scope_node_ids(wbs);
    let all = spine_store::list_baselines_tx(&mut *tx, tenant, project_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "close gate: read the project's baselines");
            ActionError::internal()
        })?;
    let mut scope_rows: Vec<&spine_store::BaselineRecord> = all
        .iter()
        .filter(|row| row.kind == "scope" && row.approved_by.is_some())
        .collect();
    scope_rows.sort_by(|a, b| b.taken_at.cmp(&a.taken_at).then_with(|| b.id.cmp(&a.id)));
    let previous = scope_rows
        .iter()
        .find(|row| row.id != scope.id && row.taken_at < scope.taken_at)
        .copied();
    let mut reference = scope;
    if let Some(previous) = previous {
        if !re_baseline_is_compliant_tx(tx, tenant, project_id, scope, previous, changes).await? {
            reference = previous;
        } else if current.is_subset(&baseline_scope_node_ids(&scope.snapshot)) {
            return Ok(None);
        }
    }
    let covered: BTreeSet<String> = changes
        .iter()
        .filter(|change| {
            change_is_tied_to_baseline(change, scope)
                || previous.is_some_and(|previous| change_is_tied_to_baseline(change, previous))
        })
        .flat_map(change_covers_node_ids)
        .collect();
    let uncovered: Vec<String> = baseline_scope_node_ids(&reference.snapshot)
        .symmetric_difference(&current)
        .filter(|id| !covered.contains(*id))
        .cloned()
        .collect();
    if uncovered.is_empty() {
        return Ok(None);
    }
    Ok(Some(format!(
        "project {project_key} scope differs from its approved scope baseline {}: the node ids \
         not covered by an approved change are ({}); comply by either (a) an approved change \
         requested against the baseline with these work_package and deliverable ids in \
         covers_node_ids, or (b) a newer approved scope baseline taken under an approved change, \
         whose approval request was decided by someone other than its requester and whose \
         snapshot contains the current scope. An approval covers only the ids its request \
         showed: for a change approved without them, name them in its meta.covers_node_ids and \
         open a new gate for the same change (approvals.request, gate \"change\", its change_id)",
        reference.id,
        uncovered.join(", ")
    )))
}

/// The statuses in which a row of one of the four running registers is settled. An accepted risk
/// is still carried, so it is not settled (Part 3 ruling 2026-12-31, corrected).
fn settled_register_statuses(kind: &str) -> &'static [&'static str] {
    match kind {
        "risk" => &["closed", "mitigated", "cancelled", "archived", "retired"],
        "issue" => &["closed", "accepted", "cancelled", "archived", "retired"],
        _ => &[
            "accepted",
            "met",
            "satisfied",
            "closed",
            "cancelled",
            "archived",
            "retired",
        ],
    }
}

/// Whether a register row is still open: its status is not one of the settled ones. The column is
/// free text, so an unknown or blocking status is open, and so is a row that carries no text.
fn register_row_is_open(row: &spine_store::RegisterRecord) -> bool {
    let status = row.status.trim().to_ascii_lowercase();
    !settled_register_statuses(&row.kind).contains(&status.as_str())
}

/// Whether a register row shows its register was kept: a settled row with text (H3, anchor
/// #4725: a title-only row is a stub). An archived or retired row is history and does not.
fn register_row_satisfies(row: &spine_store::RegisterRecord) -> bool {
    let status = row.status.trim().to_ascii_lowercase();
    !row.body.trim().is_empty()
        && !register_row_is_open(row)
        && !matches!(status.as_str(), "archived" | "retired")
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
fn mandatory_artefacts(standard: &Value, project: &Project, governed: bool) -> (Vec<String>, bool) {
    let declared = closure_outputs(&project.meta);
    let mut documents: Vec<String> = Vec::new();
    let mut baseline = false;
    if let Some(class) = class_for(standard, project) {
        for field in ["now", "closure"] {
            if let Some(categories) = class[field].as_array() {
                for category in categories.iter().filter_map(Value::as_str) {
                    // A structural category is evidenced by typed rows, and Phase G binds the
                    // contract and its compliance review. The class is mapped the same way the
                    // template loop below maps it, or the class would demand a document for a
                    // record that is a register or a baseline.
                    match category {
                        // H5 (anchor #4725): scope change control is measured by comparing the
                        // approved scope baseline with the current scope at the gate; no change
                        // row is demanded when none is made.
                        "change-control" => continue,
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
                "change-control" => {}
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
    (documents, baseline)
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

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{
        OUTPUT_STANDARD, architecture_track, class_for, closure_outputs,
        closure_review_states_no_register_rows, mandatory_artefacts,
    };

    /// @verify=ARCHCLS.2 — the gate asks an architecture project for every document of the
    /// `programme` class, the baseline included. A change of scope is measured at the gate itself
    /// (#4725), so no change row is asked for.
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

        let (documents, baseline) = mandatory_artefacts(&standard, &project, true);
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
            // Typed rows and the Phase-G records are not documents here.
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

    /// The explicit-none register statements per kind, and a positive register line is not one.
    #[test]
    fn an_explicit_none_statement_is_required_for_each_register_kind() {
        for (kind, statement) in [
            ("risk", "No risk rows."),
            ("issue", "no issues recorded"),
            ("assumption", "assumption: none"),
            ("dependency", "none recorded for the dependencies"),
            ("risk", "risk — none"),
            ("issue", "no open issue rows"),
            ("dependency", "No open dependencies."),
            ("assumption", "none for assumption"),
        ] {
            assert!(
                closure_review_states_no_register_rows(&[statement], kind),
                "{kind}: {statement:?} must count as an explicit none"
            );
        }
        let positive =
            "## Registers\n\nregisters: risk R-1, issue I-1, assumption A-1, dependency D-1";
        for kind in ["risk", "issue", "assumption", "dependency"] {
            assert!(
                !closure_review_states_no_register_rows(&[positive], kind),
                "a positive register line must not count as none for {kind}"
            );
        }
        assert!(!closure_review_states_no_register_rows(
            &["## Registers\n\nNo risk rows."],
            "issue"
        ));
    }
}
