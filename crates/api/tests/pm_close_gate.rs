//! T3 (#74) P1.2 — a baselined project closes only after the closure gate approves.
//!
//! The project is chartered, planned and baselined exactly as P1.1 runs it (the charter gate and
//! the baseline gate each approved by the second principal). `pm.route_gate` opens no `closure`
//! gate; the project's gate names its closure asset. `pm.close` is refused
//! `409 closure_gate_pending` while that gate is pending and writes nothing, and only after the
//! second principal approves it does the close land — the project at `closed` and its closure
//! governed asset at `approved`.
//!
//! The fixture follows `pm_lifecycle.rs`: a fresh database, the dev tenant, the catalogue seed
//! and a real served app. The organisation rows T0 owns (industry, job catalogue, release and
//! binding) have no action a task could call without first having a binding, so they are seeded
//! directly inside the tenant's RLS scope — exactly as `pm_lifecycle` seeds them.

use crate::support;

use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

const PM: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn id_of(value: &Value, field: &str) -> Uuid {
    let raw = value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"));
    Uuid::parse_str(raw).unwrap_or_else(|error| panic!("{field} is not a uuid: {error}"))
}

/// The PM's active job binding — the one principal every scenario acts as.
struct Bindings {
    pm: Uuid,
}

async fn fixture() -> (support::Pg, support::Running, support::Seeded, Bindings) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    conveyor_actions::board::matrix::clear_cache();
    let bindings = seed_pm_binding(&pg, &seeded).await;
    let running = support::Running::start(&pg).await;
    (pg, running, seeded, bindings)
}

/// One industry, one published executor process and one active `pm` job with its release and
/// binding — the FK and CHECK targets 0040's organisation spine requires.
async fn seed_pm_binding(pg: &support::Pg, seeded: &support::Seeded) -> Bindings {
    let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scope the organisation seed");
    let industry: Uuid = sqlx::query_scalar(
        "INSERT INTO industry (tenant_id, key, name) VALUES ($1, 'software', 'Software')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&mut *tx)
    .await
    .expect("the industry");
    // A published process when the catalogue has one; otherwise the FK target itself, which no
    // scenario executes (the binding's executor is checked, never run, by the PM actions).
    let existing: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM process WHERE tenant_id = $1 AND status = 'published' LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .fetch_optional(&mut *tx)
    .await
    .expect("read a published process");
    let process = match existing {
        Some(id) => id,
        None => sqlx::query_scalar(
            "INSERT INTO process (tenant_id, key, title, status)
             VALUES ($1, $2, 'PM closure procedure', 'published') RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(format!("pm_close_{}", Uuid::now_v7().simple()))
        .fetch_one(&mut *tx)
        .await
        .expect("the process"),
    };
    let job: Uuid = sqlx::query_scalar(
        "INSERT INTO job_catalogue (tenant_id, job_key, industry_id, family, title, status,
                                    definition)
         VALUES ($1, 'pm', $2, 'delivery', 'Project manager', 'active', '{}'::jsonb)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(industry)
    .fetch_one(&mut *tx)
    .await
    .expect("the job");
    let release_hash = "a".repeat(64);
    let release: Uuid = sqlx::query_scalar(
        "INSERT INTO job_release (tenant_id, job_id, release_hash, release_snapshot)
         VALUES ($1, $2, $3, '{}'::jsonb) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(job)
    .bind(&release_hash)
    .fetch_one(&mut *tx)
    .await
    .expect("the release");
    let binding: Uuid = sqlx::query_scalar(
        "INSERT INTO job_binding (tenant_id, job_id, release_id, release_hash, release_snapshot,
                                  process_id, executor_kind, status)
         VALUES ($1, $2, $3, $4, '{}'::jsonb, $5, 'procedure', 'active') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(job)
    .bind(release)
    .bind(&release_hash)
    .bind(process)
    .fetch_one(&mut *tx)
    .await
    .expect("the binding");
    tx.commit().await.expect("commit the organisation seed");
    Bindings { pm: binding }
}

/// Register the account behind `subject` as `kind`.
async fn register(pg: &support::Pg, subject: &str, kind: &str) {
    let updated = sqlx::query("UPDATE app_user SET kind = $2 WHERE oidc_subject = $1")
        .bind(subject)
        .bind(kind)
        .execute(&pg.super_pool)
        .await
        .expect("register the account's kind");
    assert_eq!(updated.rows_affected(), 1, "one account {subject}");
}

/// One decision by the second principal (the requester cannot decide its own gate, §5.4).
async fn decide(running: &support::Running, approval_id: Uuid, decision: &str) -> (u16, Value) {
    running
        .invoke(
            "approvals.decide",
            support::REVIEWER,
            json!({"approval_id": approval_id, "decision": decision}),
            None,
            None,
            None,
        )
        .await
}

/// `pm.charter` as the PM, then the second principal approves its gate.
async fn chartered(running: &support::Running, binding: Uuid) -> (Uuid, Uuid) {
    let (status, body) = running
        .invoke(
            "pm.charter",
            PM,
            json!({
                "job_binding_id": binding,
                "title": "Deliver the request",
                "charter": "The request is delivered under a governed charter.",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let created = output(&body);
    let project_id = id_of(created, "project_id");
    let charter_gate = id_of(created, "approval_id");

    let (status, body) = decide(running, charter_gate, "approve").await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["status"], "approved", "{body}");
    (project_id, charter_gate)
}

/// `pm.plan` as the PM (WBS + scope baseline + baseline gate), then the second principal
/// approves the baseline gate — the "baselined project" P1.2 starts from.
///
/// The plan holds a deliverable and a work package executed by a finished card: a baseline over
/// a plan without one is not a baseline (anchor #4725).
async fn baselined(
    pg: &support::Pg,
    running: &support::Running,
    binding: Uuid,
    project_id: Uuid,
) -> Uuid {
    let tenant: Uuid = sqlx::query_scalar("SELECT tenant_id FROM project WHERE id = $1")
        .bind(project_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the project's tenant");
    let card = support::close::done_card_of(
        pg,
        running,
        tenant,
        &project_id.to_string(),
        "Deliver the charter and plan",
    )
    .await;
    let (status, body) = running
        .invoke(
            "pm.plan",
            PM,
            json!({
                "job_binding_id": binding,
                "project_id": project_id,
                "wbs": [
                    {"kind": "phase", "title": "Discovery"},
                    {"kind": "deliverable", "title": "Charter and plan", "parent_index": 0},
                    {
                        "kind": "work_package",
                        "title": "Deliver the charter and plan",
                        "parent_index": 1,
                        "card_id": card,
                    },
                    {"kind": "milestone", "title": "Baseline approved", "parent_index": 0},
                ],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let baseline_id = id_of(output(&body), "baseline_id");
    let baseline_gate = id_of(output(&body), "approval_id");

    let (status, body) = decide(running, baseline_gate, "approve").await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["status"], "approved", "{body}");

    let approved_by: Option<Uuid> =
        sqlx::query_scalar("SELECT approved_by FROM project_baseline WHERE id = $1")
            .bind(baseline_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the approved baseline");
    assert!(
        approved_by.is_some(),
        "approving the baseline gate did not approve baseline {baseline_id}"
    );
    baseline_id
}

/// v1-close-1: a standalone project that has a closure gate owes the standard's mandatory set.
/// This project declares no track (so no class) and holds no delivery contract (so it is not
/// governed); its set is the four PMP documents plus the `change` register row. The baseline
/// `pm.plan` approved is the `project-baseline` row.
async fn satisfy_mandatory_set(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    project: Uuid,
    baseline: Uuid,
) {
    const DOCUMENTS: [&str; 4] = [
        "project-brief",
        "closure-review",
        "project-wbs",
        "project-registers",
    ];
    for category in DOCUMENTS {
        // The standard's skeleton is authoring guidance under `## Open items`; published verbatim
        // it reads as an open item — correctly, under the 2026-12-11 ruling. A clean fixture
        // states `None.`.
        let body = if category == "closure-review" {
            "# Closure review\n\n## Outcome vs acceptance\n\nEvery acceptance criterion is met.\n\n\
             ## Evidence\n\nThe close fixture's checks and pages.\n\n## Open items\n\nNone.\n\n\
             ## Decision\n\nClose.\n"
                .to_owned()
        } else {
            conveyor_domain::output_standard::template(category)
                .map(|template| template.skeleton)
                .unwrap_or_else(|| format!("# {category}\n\nWritten by the close gate test.\n"))
        };
        // #1460 (SPEC_V2 §8.3 independent acceptance): a set whose every required document the
        // builder — here, the close requester — authored is refused `closure_acceptance_missing`.
        // The brief is composed by the second principal; publishing stays the PM's admin act.
        let composer = if category == "project-brief" {
            support::REVIEWER
        } else {
            PM
        };
        let (status, body) = running
            .invoke(
                "documents.compose",
                composer,
                json!({
                    "title": format!("{category} of {project}"),
                    "project_id": project,
                    "body": body,
                    "category": category,
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "{body}");
        let document = id_of(output(&body), "id");
        let version = output(&body)["version"].as_i64().expect("a version");
        // #2083: each required document enters the public window on its own approving gate.
        support::publish_gate(pg, seeded.tenant, &document).await;
        let (status, body) = running
            .invoke(
                "documents.publish",
                PM,
                json!({"id": document, "publish": true}),
                Some(&format!("\"{version}\"")),
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "{body}");
    }
    sqlx::query(
        "INSERT INTO project_register_item
            (tenant_id, project_id, kind, code, title, body, baseline_ref, meta)
         VALUES ($1, $2, 'change', 'CHG-1', 'A requested change', 'A change to the baseline.',
                 $3, '{\"impact\": {\"scope\": \"the accepted scope widens\"}}'::jsonb)",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .bind(baseline)
    .execute(&pg.super_pool)
    .await
    .expect("insert the change register row");
}

/// `pm.close` as the PM.
///
/// #283: the close is destructive, so it names an approved gate for this binding and project.
/// The gate under test here is the CLOSURE gate — a different gate — so the approval is opened
/// first and what the PM's close meets is still the closure refusal (or the close itself).
async fn close(
    pg: &support::Pg,
    tenant: conveyor_domain::TenantId,
    running: &support::Running,
    binding: Uuid,
    project_id: Uuid,
) -> (u16, Value) {
    running
        .invoke_gated(
            pg,
            tenant,
            "pm.close",
            PM,
            json!({
                "job_binding_id": binding,
                "project_id": project_id,
                "closure": "The request is delivered and the project is closed.",
                "reason": "Delivered",
            }),
            None,
        )
        .await
}

/// The project aggregate's own events, oldest first:
/// `(type, aggregate_type, aggregate_id, payload)`.
async fn project_events(
    pg: &support::Pg,
    tenant: Uuid,
    project: Uuid,
) -> Vec<(String, String, Uuid, Value)> {
    sqlx::query_as(
        "SELECT type, aggregate_type, aggregate_id, payload
           FROM event
          WHERE tenant_id = $1 AND aggregate_type = 'project' AND aggregate_id = $2
          ORDER BY seq",
    )
    .bind(tenant)
    .bind(project)
    .fetch_all(&pg.super_pool)
    .await
    .expect("read the project's events")
}

/// P1.2 — the close is refused before the closure gate approves, and lands after.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_project_closes_only_after_the_closure_gate() {
    let (pg, running, seeded, bindings) = fixture().await;
    let (project_id, _charter_gate) = chartered(&running, bindings.pm).await;
    let baseline_id = baselined(&pg, &running, bindings.pm, project_id).await;

    // ── the general route opens no closure gate, whoever asks ────────────────────────────
    // An account registered as an agent acts through the `mcp` grant set, over HTTP too. The
    // grant lets its call reach the rule under test.
    let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scope the grant");
    store::rbac::set_channel_policy_tx(&mut tx, seeded.tenant, "mcp", &[("pm.route_gate", true)])
        .await
        .expect("grant pm.route_gate");
    tx.commit().await.expect("commit the grant");
    for kind in ["human", "agent"] {
        register(&pg, PM, kind).await;
        let (status, body) = running
            .invoke(
                "pm.route_gate",
                PM,
                json!({
                    "job_binding_id": bindings.pm,
                    "project_id": project_id,
                    "gate": "closure",
                    "kind": "pm",
                    "evidence": [{"kind": "baseline", "id": baseline_id}],
                    "description": "Approve the closure of the project",
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 422, "pm.route_gate closure by {kind}: {body}");
        assert_eq!(body["type"], "closure_gate_internal", "{kind}: {body}");
    }
    register(&pg, PM, "human").await;
    let stored: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval WHERE tenant_id = $1 AND gate = 'closure'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the closure gates");
    assert_eq!(stored, 0, "a refused pm.route_gate stored a closure gate");

    let (closure_gate, closure_asset) = requested_closure(&pg, &seeded, project_id).await;

    // ── a close while the gate is pending is refused and writes nothing ──────────────────
    let (status, body) = close(&pg, seeded.tenant, &running, bindings.pm, project_id).await;
    assert_eq!(
        status, 409,
        "a pending closure gate must refuse the close: {body}"
    );
    assert_eq!(body["type"], "closure_gate_pending", "{body}");

    let project_status: String =
        sqlx::query_scalar("SELECT status FROM project WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(project_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the project");
    assert_eq!(
        project_status, "active",
        "a refused pm.close changed the project's status"
    );
    assert!(
        project_events(&pg, seeded.tenant_id, project_id)
            .await
            .is_empty(),
        "the refused pm.close appended a project event"
    );
    let closures: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM governed_asset
          WHERE tenant_id = $1 AND project_id = $2 AND kind = 'closure'",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("closure assets");
    assert_eq!(
        closures, 1,
        "the seeded draft asset is the only closure asset; the refused close wrote none"
    );
    let asset_status: String =
        sqlx::query_scalar("SELECT status FROM governed_asset WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(closure_asset)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the draft asset");
    assert_eq!(
        asset_status, "draft",
        "the refused close approved the asset"
    );

    // ── the second principal approves; the close then lands ─────────────────────────────
    let (status, body) = decide(&running, closure_gate, "approve").await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["status"], "approved", "{body}");

    // v1-close-1: the close reads the standard directly, so the standalone project's PMP set
    // must exist before the gate lets it through.
    satisfy_mandatory_set(&pg, &running, &seeded, project_id, baseline_id).await;

    let (status, body) = close(&pg, seeded.tenant, &running, bindings.pm, project_id).await;
    // The closure request wrote the asset; the gate's deciding approver approved it, and
    // `pm.close` passes the one close gate. The action is a `201 Created` (the same
    // `HandlerOutput::created` shape `pm.charter` and `pm.plan` return).
    assert_eq!(
        status, 201,
        "pm.close after the approved closure gate: {body}"
    );
    let closed = output(&body);
    assert_eq!(closed["project_id"], project_id.to_string(), "{body}");
    assert_eq!(closed["status"], "closed", "{body}");
    let closure_asset_id = id_of(closed, "closure_asset_id");

    // The project row itself.
    let project_status: String =
        sqlx::query_scalar("SELECT status FROM project WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(project_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the closed project");
    assert_eq!(
        project_status, "closed",
        "pm.close did not close the project"
    );

    // The closure record is a governed asset at `approved`, and it is the one this close wrote.
    let assets: Vec<(Uuid, String)> = sqlx::query_as(
        "SELECT id, status FROM governed_asset
          WHERE tenant_id = $1 AND project_id = $2 AND kind = 'closure'",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .fetch_all(&pg.super_pool)
    .await
    .expect("the closure asset");
    assert_eq!(
        assets.len(),
        1,
        "a close leaves exactly one closure governed asset"
    );
    assert_eq!(
        assets[0].0, closure_asset_id,
        "the action's closure_asset_id is not the row it wrote"
    );
    assert_eq!(
        assets[0].1, "approved",
        "the closure governed asset is not at approved"
    );

    // The close is a domain event (v1-project-1): exactly one `project.updated` on the project
    // aggregate, written in the close's own transaction.
    let events = project_events(&pg, seeded.tenant_id, project_id).await;
    assert_eq!(events.len(), 1, "exactly one project event: {events:?}");
    let (event_type, aggregate_type, aggregate_id, payload) = &events[0];
    assert_eq!(event_type, "project.updated", "{events:?}");
    assert_eq!(aggregate_type, "project", "{events:?}");
    assert_eq!(*aggregate_id, project_id, "{events:?}");
    assert_eq!(payload["id"], project_id.to_string(), "{payload}");
    assert_eq!(payload["changed"], json!(["status"]), "{payload}");

    running.shutdown().await;
}

/// A pending closure gate that names its own draft asset, requested by the PM. Stored directly:
/// `projects.close_request` opens it for a programme project, and these projects are standalone.
/// Returns `(gate, asset)`.
async fn requested_closure(
    pg: &support::Pg,
    seeded: &support::Seeded,
    project_id: Uuid,
) -> (Uuid, Uuid) {
    let asset: Uuid = sqlx::query_scalar(
        "INSERT INTO governed_asset
             (tenant_id, kind, key, title, body, status, project_id, owner_user_id)
         VALUES ($1, 'closure', $2, 'Closure', 'The closure narrative.', 'draft', $3, $4)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("closure-{}", Uuid::now_v7().simple()))
    .bind(project_id)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the draft closure asset");
    let gate: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, project_id, gate, kind, status, requested_by, meta)
         VALUES ($1, $2, 'closure', 'pm', 'pending', $3,
                 jsonb_build_object('closure_asset_id', $4::text))
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .bind(seeded.user_id)
    .bind(asset.to_string())
    .fetch_one(&pg.super_pool)
    .await
    .expect("the pending closure gate");
    (gate, asset)
}

/// [`requested_closure`], approved by the second principal. Returns the gate.
async fn approved_closure(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    project_id: Uuid,
) -> Uuid {
    let (gate, _) = requested_closure(pg, seeded, project_id).await;
    let (status, body) = decide(running, gate, "approve").await;
    assert_eq!(status, 200, "{body}");
    gate
}

/// conveyor#4608: `pm.close` refuses a closure gate, and its own approval, that were decided
/// before the project's newest scope baseline was approved.
/// @verify=STALECLOSE.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pm_close_refuses_approvals_older_than_the_scope_baseline() {
    let (pg, running, seeded, bindings) = fixture().await;
    let (project_id, _) = chartered(&running, bindings.pm).await;
    let first = baselined(&pg, &running, bindings.pm, project_id).await;
    satisfy_mandatory_set(&pg, &running, &seeded, project_id, first).await;
    let old_closure = approved_closure(&pg, &running, &seeded, project_id).await;
    let input = json!({
        "job_binding_id": bindings.pm,
        "project_id": project_id,
        "closure": "The request is delivered and the project is closed.",
        "reason": "Delivered",
    });
    let old_approval =
        support::approved_gate(&pg, seeded.tenant, &running, PM, "pm.close", &input).await;

    // The scope advances through an approved change.
    let (status, body) = running
        .invoke(
            "changes.request",
            PM,
            json!({
                "job_binding_id": bindings.pm,
                "project_id": project_id,
                "baseline_id": first,
                "title": "Widen the scope",
                "body": "The impact block names the scope.",
                "impact": {"scope": "the scope widens"},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let change = id_of(output(&body), "change_id");
    // A change decision carries its rationale.
    let (status, body) = running
        .invoke(
            "approvals.decide",
            support::REVIEWER,
            json!({
                "approval_id": id_of(output(&body), "approval_id"),
                "decision": "approve",
                "note": "The wider scope is accepted.",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = running
        .invoke(
            "pm.plan",
            PM,
            json!({
                "job_binding_id": bindings.pm,
                "project_id": project_id,
                "wbs": [],
                "change_id": change,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let second = id_of(output(&body), "baseline_id");
    let (status, body) = decide(&running, id_of(output(&body), "approval_id"), "approve").await;
    assert_eq!(status, 200, "{body}");

    let assert_stale = |status: u16, body: &Value, approval: Uuid| {
        assert_eq!(status, 409, "{body}");
        assert_eq!(body["type"], "closure_approval_stale", "{body}");
        let detail = body["detail"].as_str().unwrap_or_default();
        assert!(
            detail.contains(&approval.to_string()) && detail.contains(&second.to_string()),
            "the refusal names approval {approval} and baseline {second}: {body}"
        );
    };
    let (status, body) = close(&pg, seeded.tenant, &running, bindings.pm, project_id).await;
    assert_stale(status, &body, old_closure);

    approved_closure(&pg, &running, &seeded, project_id).await;
    let (status, body) = running
        .invoke_approved("pm.close", PM, input, None, old_approval)
        .await;
    assert_stale(status, &body, old_approval);
    assert!(
        project_events(&pg, seeded.tenant_id, project_id)
            .await
            .is_empty(),
        "a refused pm.close appended a project event"
    );

    let (status, body) = close(&pg, seeded.tenant, &running, bindings.pm, project_id).await;
    assert_eq!(status, 201, "current approvals close: {body}");
    assert_eq!(output(&body)["status"], "closed", "{body}");

    // A closed project keeps its present answer when its scope is baselined again.
    sqlx::query(
        "INSERT INTO project_baseline
             (tenant_id, project_id, kind, snapshot, taken_by, approved_by)
         VALUES ($1, $2, 'scope', '{}'::jsonb, $3, $3)",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .bind(seeded.user_id)
    .execute(&pg.super_pool)
    .await
    .expect("insert a later baseline");
    let (status, body) = close(&pg, seeded.tenant, &running, bindings.pm, project_id).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "conflict", "{body}");

    running.shutdown().await;
}

/// `(status, version)` of the project row.
async fn project_row(pg: &support::Pg, project: Uuid) -> (String, i64) {
    sqlx::query_as("SELECT status, version::bigint FROM project WHERE id = $1")
        .bind(project)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the project row")
}

async fn set_project_status(pg: &support::Pg, project: Uuid, status: &str) {
    sqlx::query("UPDATE project SET status = $2 WHERE id = $1")
        .bind(project)
        .bind(status)
        .execute(&pg.super_pool)
        .await
        .expect("set the project status");
}

/// Anchor #4725: whatever a closure rule finds in the record of a project that is already closed,
/// `pm.close` and `projects.close` answer that it is closed, and nothing is written. Each finding
/// is first shown to refuse the same project while it is open, so the test cannot pass on a
/// record the rule accepts. The findings are added from the last rule the gate reads to the
/// first, so each new one answers before those already present.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_closed_project_keeps_its_answer_whatever_the_closure_rules_find() {
    let (pg, running, seeded, bindings) = fixture().await;
    let project = support::close::closable_project(&pg, &running, &seeded).await;
    let project_id: Uuid = project.parse().expect("the project uuid");
    let (status, body) = close(&pg, seeded.tenant, &running, bindings.pm, project_id).await;
    assert_eq!(status, 201, "the clean project closes: {body}");
    let closed = project_row(&pg, project_id).await;
    assert_eq!(closed.0, "closed");
    let events = project_events(&pg, seeded.tenant_id, project_id).await;

    for (code, finding) in [
        (
            "closure_register_unstated",
            "DELETE FROM project_register_item WHERE project_id = $1 AND kind = 'dependency'",
        ),
        (
            "closure_open_register_rows",
            "UPDATE project_register_item SET status = 'open'
              WHERE project_id = $1 AND kind = 'risk'",
        ),
        (
            "closure_scope_change_uncovered",
            "INSERT INTO wbs_node (tenant_id, project_id, kind, title, status)
             SELECT tenant_id, id, 'deliverable', 'An added deliverable', 'accepted'
               FROM project WHERE id = $1",
        ),
        (
            "closure_deliverable_open",
            "INSERT INTO wbs_node (tenant_id, project_id, kind, title, status)
             SELECT tenant_id, id, 'deliverable', 'An open deliverable', 'open'
               FROM project WHERE id = $1",
        ),
        (
            "closure_work_package_open",
            "UPDATE wbs_node SET status = 'open'
              WHERE project_id = $1 AND kind = 'work_package'",
        ),
        (
            "closure_baseline_empty",
            "UPDATE project_baseline SET snapshot = jsonb_set(snapshot, '{wbs}', '[]'::jsonb)
              WHERE project_id = $1",
        ),
        (
            "closure_output_class_missing",
            "UPDATE project SET meta = meta || '{\"track\": \"unclassed\"}'::jsonb
              WHERE id = $1",
        ),
        (
            "closure_review_empty",
            "UPDATE architecture_compliance_review SET evidence = evidence - 'checks'
              WHERE project_id = $1",
        ),
        (
            "closure_open_items_present",
            "UPDATE document SET body = replace(body, 'None.', '1. the leftover item')
              WHERE project_id = $1 AND category = 'closure-review'",
        ),
        (
            "closure_review_stale",
            "WITH aged AS (
                 UPDATE document SET published_at = now() - interval '2 days'
                  WHERE project_id = $1 AND category = 'closure-review')
             UPDATE project
                SET meta = meta || jsonb_build_object('reopened_at', now() - interval '1 day')
              WHERE id = $1",
        ),
    ] {
        let found = sqlx::query(finding)
            .bind(project_id)
            .execute(&pg.super_pool)
            .await
            .unwrap_or_else(|error| panic!("{code}: {error}"))
            .rows_affected();
        assert!(found >= 1, "{code}: the finding is written");

        set_project_status(&pg, project_id, "active").await;
        let (status, body) = close(&pg, seeded.tenant, &running, bindings.pm, project_id).await;
        assert_eq!(status, 409, "{code}: {body}");
        assert_eq!(body["type"], code, "an open project is refused: {body}");

        set_project_status(&pg, project_id, "closed").await;
        let (status, body) = close(&pg, seeded.tenant, &running, bindings.pm, project_id).await;
        assert_eq!(status, 409, "{code}: {body}");
        assert_eq!(
            body["type"], "conflict",
            "{code} on a closed project: {body}"
        );
        let (status, body) = support::close::close(&pg, &running, &seeded, &project).await;
        assert_eq!(status, 409, "{code}: {body}");
        assert_eq!(body["type"], "conflict", "{code} on projects.close: {body}");
        assert_eq!(project_row(&pg, project_id).await, closed, "{code}");
    }
    assert_eq!(
        project_events(&pg, seeded.tenant_id, project_id).await,
        events,
        "a refused close appends no project event"
    );

    running.shutdown().await;
}

/// Run `close` while another transaction holds an uncommitted reopening of `project`, and commit
/// that reopening once the close waits for the row. The wait is read from the server
/// (`pg_blocking_pids`), so the order is fixed and nothing sleeps.
async fn close_during_a_reopening(
    pg: &support::Pg,
    project: Uuid,
    close: impl Future<Output = (u16, Value)>,
) -> (u16, Value) {
    let mut reopening = pg.super_pool.begin().await.expect("begin the reopening");
    let holder: i32 = sqlx::query_scalar("SELECT pg_backend_pid()")
        .fetch_one(&mut *reopening)
        .await
        .expect("the reopening's backend");
    sqlx::query(
        "UPDATE project
            SET status = 'active', version = version + 1,
                meta = meta || jsonb_build_object('reopened_at', now())
          WHERE id = $1",
    )
    .bind(project)
    .execute(&mut *reopening)
    .await
    .expect("reopen the project");
    let commit_when_awaited = async {
        tokio::time::timeout(std::time::Duration::from_secs(30), async {
            loop {
                let waiting: bool = sqlx::query_scalar(
                    "SELECT EXISTS (SELECT 1 FROM pg_stat_activity
                                     WHERE $1 = ANY(pg_blocking_pids(pid)))",
                )
                .bind(holder)
                .fetch_one(&pg.super_pool)
                .await
                .expect("read the blocked backends");
                if waiting {
                    break;
                }
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("the close waits for the project row");
        reopening.commit().await.expect("commit the reopening");
    };
    let (answer, ()) = tokio::join!(close, commit_when_awaited);
    answer
}

/// Anchor #4725: `pm.close` starts while the project is closed and a reopening commits before it
/// writes. The project is active again, so it meets the closure rules: the closure decided before
/// the reopening does not close it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pm_close_during_a_reopening_meets_the_closure_rules() {
    let (pg, running, seeded, bindings) = fixture().await;
    let project = support::close::closable_project(&pg, &running, &seeded).await;
    let project_id: Uuid = project.parse().expect("the project uuid");
    let (status, body) = close(&pg, seeded.tenant, &running, bindings.pm, project_id).await;
    assert_eq!(status, 201, "the clean project closes: {body}");
    let events = project_events(&pg, seeded.tenant_id, project_id).await;
    let (_, version) = project_row(&pg, project_id).await;

    let input = json!({
        "job_binding_id": bindings.pm,
        "project_id": project_id,
        "closure": "The request is delivered and the project is closed.",
        "reason": "Delivered",
    });
    let gate = support::approved_gate(&pg, seeded.tenant, &running, PM, "pm.close", &input).await;
    let (status, body) = close_during_a_reopening(
        &pg,
        project_id,
        running.invoke_approved("pm.close", PM, input, None, gate),
    )
    .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_gate_missing", "{body}");
    assert_eq!(
        project_row(&pg, project_id).await,
        ("active".to_owned(), version + 1),
        "only the reopening wrote the project"
    );
    assert_eq!(
        project_events(&pg, seeded.tenant_id, project_id).await,
        events,
        "a refused close appends no project event"
    );
    running.shutdown().await;
}

/// Anchor #4725: the same order for `projects.close` on a project it would read as open. A close
/// and a reopening commit before it writes, so the closure decided before them does not count.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn projects_close_during_a_reopening_meets_the_closure_rules() {
    let (pg, running, seeded, _bindings) = fixture().await;
    let project = support::close::closable_project(&pg, &running, &seeded).await;
    let project_id: Uuid = project.parse().expect("the project uuid");
    let (before, version) = project_row(&pg, project_id).await;
    assert_eq!(before, "active");

    let input = json!({"id": project});
    let gate =
        support::approved_gate(&pg, seeded.tenant, &running, PM, "projects.close", &input).await;
    let (status, body) = close_during_a_reopening(
        &pg,
        project_id,
        running.invoke_approved("projects.close", PM, input, None, gate),
    )
    .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_review_stale", "{body}");
    assert_eq!(
        project_row(&pg, project_id).await,
        ("active".to_owned(), version + 1),
        "only the reopening wrote the project"
    );
    running.shutdown().await;
}

/// conveyor#4608: an approval that closed the project once does not close it after a reopening,
/// although no newer scope baseline exists.
/// @verify=STALECLOSE.15
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pm_close_refuses_an_approval_used_before_a_reopening() {
    let (pg, running, seeded, bindings) = fixture().await;
    let (project_id, _) = chartered(&running, bindings.pm).await;
    let baseline = baselined(&pg, &running, bindings.pm, project_id).await;
    satisfy_mandatory_set(&pg, &running, &seeded, project_id, baseline).await;
    approved_closure(&pg, &running, &seeded, project_id).await;
    let input = json!({
        "job_binding_id": bindings.pm,
        "project_id": project_id,
        "closure": "The request is delivered and the project is closed.",
        "reason": "Delivered",
    });
    let old = support::approved_gate(&pg, seeded.tenant, &running, PM, "pm.close", &input).await;
    let (status, body) = running
        .invoke_approved("pm.close", PM, input.clone(), None, old)
        .await;
    assert_eq!(status, 201, "a project never reopened closes: {body}");

    sqlx::query(
        "UPDATE project SET meta = meta || '{\"viability\": \"rework\"}'::jsonb
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .execute(&pg.super_pool)
    .await
    .expect("record the rework verdict");
    let (status, body) = running
        .invoke(
            "projects.reopen",
            PM,
            json!({
                "id": project_id,
                "reason": "the closure is decided again",
                "decision_ref": "DR-4608",
                "cost": "one day",
                "scope": "the closure decision",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    // A review published before the reopening does not count: the project is reviewed again.
    support::close::publish_closure_review(
        &pg,
        seeded.tenant,
        &running,
        &project_id.to_string(),
        "None.",
    )
    .await;
    let reopened_at: chrono::DateTime<chrono::Utc> = sqlx::query_scalar(
        "SELECT (meta->>'reopened_at')::timestamptz FROM project
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the reopening time");
    approved_closure(&pg, &running, &seeded, project_id).await;

    let (status, body) = running
        .invoke_approved("pm.close", PM, input, None, old)
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_approval_stale", "{body}");
    let detail = body["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains(&old.to_string())
            && detail.contains(&format!("reopened at {}", reopened_at.to_rfc3339())),
        "the refusal names approval {old} and the reopening at {reopened_at}: {body}"
    );

    let (status, body) = close(&pg, seeded.tenant, &running, bindings.pm, project_id).await;
    assert_eq!(status, 201, "a fresh approval closes: {body}");
    running.shutdown().await;
}

/// conveyor#4627: a recorded reopening time that is not a time refuses the close.
/// @verify=CLOSEFACT.8
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pm_close_refuses_a_malformed_reopening_time() {
    let (pg, running, seeded, bindings) = fixture().await;
    let (project_id, _) = chartered(&running, bindings.pm).await;
    let baseline = baselined(&pg, &running, bindings.pm, project_id).await;
    satisfy_mandatory_set(&pg, &running, &seeded, project_id, baseline).await;
    approved_closure(&pg, &running, &seeded, project_id).await;
    let store = async |sql: &str| {
        sqlx::query(sqlx::AssertSqlSafe(sql.to_owned()))
            .bind(seeded.tenant_id)
            .bind(project_id)
            .execute(&pg.super_pool)
            .await
            .expect("write the metadata");
    };

    store(
        "UPDATE project SET meta = meta || '{\"reopened_at\": \"yesterday\"}'::jsonb
          WHERE tenant_id = $1 AND id = $2",
    )
    .await;
    let (status, body) = close(&pg, seeded.tenant, &running, bindings.pm, project_id).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_fact_malformed", "{body}");
    assert!(body.to_string().contains("`reopened_at`"), "{body}");

    store("UPDATE project SET meta = meta - 'reopened_at' WHERE tenant_id = $1 AND id = $2").await;
    let (status, body) = close(&pg, seeded.tenant, &running, bindings.pm, project_id).await;
    assert_eq!(status, 201, "a project never reopened closes: {body}");
    running.shutdown().await;
}

/// conveyor#4616: by default an approval made under an account that is registered as an agent now
/// closes nothing, neither as the closure gate nor as the approval `pm.close` names.
/// Also proves PERSON.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_closure_gate_decided_by_an_agent_account_does_not_close_by_default() {
    let (pg, running, seeded, bindings) = fixture().await;
    let (project_id, _) = chartered(&running, bindings.pm).await;
    let first = baselined(&pg, &running, bindings.pm, project_id).await;
    satisfy_mandatory_set(&pg, &running, &seeded, project_id, first).await;
    let closure = approved_closure(&pg, &running, &seeded, project_id).await;
    let input = json!({
        "job_binding_id": bindings.pm,
        "project_id": project_id,
        "closure": "The request is delivered and the project is closed.",
        "reason": "Delivered",
    });
    let approval =
        support::approved_gate(&pg, seeded.tenant, &running, PM, "pm.close", &input).await;
    let recorded: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, display_name, kind)
         VALUES ('dev:recorded', 'Recorded approver', 'agent') RETURNING id",
    )
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the recorded approver");
    let reviewer = support::reviewer_id(&pg).await;
    let record_under = |gate: Uuid, from: Uuid, to: Uuid| {
        sqlx::query(
            "UPDATE approval_decision SET approver_id = $3
              WHERE approval_id = $1 AND approver_id = $2",
        )
        .bind(gate)
        .bind(from)
        .bind(to)
        .execute(&pg.super_pool)
    };

    record_under(closure, reviewer, recorded)
        .await
        .expect("move the closure decision");
    let (status, body) = running
        .invoke_approved("pm.close", PM, input.clone(), None, approval)
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_human_decision_required", "{body}");

    assert!(
        project_events(&pg, seeded.tenant_id, project_id)
            .await
            .is_empty(),
        "a refused pm.close appended a project event"
    );

    record_under(closure, recorded, reviewer)
        .await
        .expect("move the closure decision back");
    record_under(approval, reviewer, recorded)
        .await
        .expect("move the named approval's decision");
    let (status, body) = running
        .invoke_approved("pm.close", PM, input.clone(), None, approval)
        .await;
    assert_eq!(status, 403, "{body}");
    assert_eq!(body["type"], "closure_person_required", "{body}");
    assert!(
        project_events(&pg, seeded.tenant_id, project_id)
            .await
            .is_empty(),
        "a refused pm.close appended a project event"
    );

    record_under(approval, recorded, reviewer)
        .await
        .expect("move the named approval's decision back");
    let (status, body) = running
        .invoke_approved("pm.close", PM, input, None, approval)
        .await;
    assert_eq!(status, 201, "persons' decisions close: {body}");
    assert!(
        !project_events(&pg, seeded.tenant_id, project_id)
            .await
            .is_empty(),
        "the close appended a project event"
    );
}
