//! #511 — the retrospective rework's re-entry path.
//!
//! The rework cannot re-run an existing project's lifecycle today: `pm.charter` INSERTS a new
//! project, `pm.close` needs an OPEN one, and `projects.baseline` needs an approved charter
//! gate. This file proves the two missing actions against real HTTP and real Postgres:
//!
//! * `projects.charter` writes the charter for an EXISTING project and opens its gate; once the
//!   gate is approved the project can be baselined, and a second charter is a `409`;
//! * `projects.reopen` moves a closed project with `meta.viability = "rework"` back to `active`,
//!   records the reason and decision reference, and refuses every other shape;
//! * `projects.programme_meta` is the only writer of `viability`; `projects.update` still
//!   refuses it and an unknown key is still `422`.
//!
//! `dev-a` carries a second admin (`dev:reviewer`) so the deciding principal is never the
//! requester (SPEC_V2 §5.4). The preflight compiles and runs this; no local compiling gate.

use crate::support;

use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";
const REVIEWER: &str = "dev:reviewer";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

fn error_code(body: &Value) -> &str {
    body["errors"][0]["code"]
        .as_str()
        .or_else(|| body["type"].as_str())
        .unwrap_or_else(|| panic!("no error code in {body}"))
}

async fn fixture() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
}

async fn create_project(running: &support::Running, title: &str) -> String {
    let (status, body) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({"title": title, "project_type_code": "delivery"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

async fn charter(running: &support::Running, project: &str) -> (u16, Value) {
    running
        .invoke(
            "projects.charter",
            TOKEN,
            json!({
                "project_id": project,
                "charter": "The rework rebuilds the delivery on the retrospective's findings.",
            }),
            None,
            None,
            None,
        )
        .await
}

async fn approve(running: &support::Running, approval_id: &str) -> (u16, Value) {
    running
        .invoke(
            "approvals.decide",
            REVIEWER,
            json!({"approval_id": approval_id, "decision": "approve"}),
            None,
            None,
            None,
        )
        .await
}

/// A project row inserted directly, so the lifecycle state under test is exact: a project only
/// reaches `closed` through actions the rework path is supposed to serve, and the round-trip
/// through `projects.close` would couple these tests to the closure-output rules.
async fn insert_project(pg: &support::Pg, tenant_id: Uuid, status: &str, meta: Value) -> String {
    let key = format!("PR-{}", Uuid::now_v7().simple());
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, status, meta)
         VALUES ($1, $2, 'Prepared rework project', $3, $4) RETURNING id",
    )
    .bind(tenant_id)
    .bind(&key)
    .bind(status)
    .bind(meta)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the prepared project");
    id.to_string()
}

async fn reopen(
    running: &support::Running,
    id: &str,
    reason: &str,
    decision_ref: &str,
) -> (u16, Value) {
    running
        .invoke(
            "projects.reopen",
            TOKEN,
            json!({
                "id": id,
                "reason": reason,
                "decision_ref": decision_ref,
                "cost": "the measured rework cost",
                "scope": "the retrospective rework of the project",
            }),
            None,
            None,
            None,
        )
        .await
}

/// The missing first half: an EXISTING project gains a charter, its gate is approved by a
/// distinct principal, and `projects.baseline` then succeeds. A second charter is refused.
#[tokio::test(flavor = "multi_thread")]
async fn an_existing_project_is_chartered_then_baselined() {
    let (_pg, running, _seeded) = fixture().await;
    let project = create_project(&running, "Reworked delivery").await;

    let (status, body) = charter(&running, &project).await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(output(&body)["project_id"], project.as_str(), "{body}");
    assert!(
        !text(output(&body), "charter_asset_id").is_empty(),
        "the charter asset is named: {body}"
    );
    let approval_id = text(output(&body), "approval_id");

    let (status, decided) = approve(&running, &approval_id).await;
    assert_eq!(status, 200, "{decided}");

    let (status, baseline) = running
        .invoke(
            "projects.baseline",
            TOKEN,
            json!({
                "project_id": project,
                "wbs": [{"kind": "phase", "title": "Rework"}]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{baseline}");
    assert_eq!(
        output(&baseline)["wbs_ids"].as_array().map(Vec::len),
        Some(1),
        "{baseline}"
    );

    let (status, refused) = charter(&running, &project).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(error_code(&refused), "charter_approved", "{refused}");
}

/// A closed project with the retrospective verdict reopens once, carrying the governance
/// record; a second reopen is refused.
#[tokio::test(flavor = "multi_thread")]
async fn a_rework_verdict_reopens_a_closed_project_exactly_once() {
    let (pg, running, seeded) = fixture().await;
    let project = insert_project(
        &pg,
        seeded.tenant_id,
        "closed",
        json!({"viability": "rework"}),
    )
    .await;

    let (status, body) = reopen(
        &running,
        &project,
        "the retrospective found the delivery incomplete",
        "DR-2026-11",
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let view = output(&body);
    assert_eq!(view["project"]["status"], "active", "{body}");
    assert_eq!(
        view["project"]["meta"]["reopen_reason"], "the retrospective found the delivery incomplete",
        "{body}"
    );
    assert_eq!(
        view["project"]["meta"]["reopen_decision_ref"], "DR-2026-11",
        "{body}"
    );

    let (status, refused) = reopen(&running, &project, "a second attempt", "DR-2026-12").await;
    assert_eq!(status, 409, "{refused}");
    assert!(
        refused
            .to_string()
            .contains("only a closed project can be reopened"),
        "{refused}"
    );
}

/// Every closed project without the `rework` verdict is refused, naming what it carries.
#[tokio::test(flavor = "multi_thread")]
async fn a_closed_project_without_the_rework_verdict_is_refused() {
    let (pg, running, seeded) = fixture().await;

    let project = insert_project(
        &pg,
        seeded.tenant_id,
        "closed",
        json!({"viability": "retire"}),
    )
    .await;
    let (status, refused) = reopen(&running, &project, "reopen", "DR-1").await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(error_code(&refused), "rework_verdict_missing", "{refused}");
    assert!(refused.to_string().contains("retire"), "{refused}");

    let project = insert_project(&pg, seeded.tenant_id, "closed", json!({})).await;
    let (status, refused) = reopen(&running, &project, "reopen", "DR-2").await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(error_code(&refused), "rework_verdict_missing", "{refused}");
    assert!(refused.to_string().contains("absent"), "{refused}");
}

/// Archiving is terminal: even the rework verdict does not un-archive a project.
#[tokio::test(flavor = "multi_thread")]
async fn an_archived_project_is_not_reopenable() {
    let (pg, running, seeded) = fixture().await;
    let project = insert_project(
        &pg,
        seeded.tenant_id,
        "archived",
        json!({"viability": "rework"}),
    )
    .await;

    let (status, refused) = reopen(&running, &project, "reopen", "DR-3").await;
    assert_eq!(status, 409, "{refused}");
    assert!(
        refused
            .to_string()
            .contains("only a closed project can be reopened"),
        "{refused}"
    );
}

/// The reason and the decision reference are the governance record; neither may be blank.
#[tokio::test(flavor = "multi_thread")]
async fn the_reason_and_decision_reference_are_required() {
    let (pg, running, seeded) = fixture().await;
    let project = insert_project(
        &pg,
        seeded.tenant_id,
        "closed",
        json!({"viability": "rework"}),
    )
    .await;

    let (status, body) = reopen(&running, &project, "   ", "DR-4").await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(error_code(&body), "required", "{body}");

    let (status, body) = reopen(&running, &project, "a reason", "").await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(error_code(&body), "required", "{body}");
}

/// `viability` is programme-owned: `projects.programme_meta` writes it, `projects.update`
/// refuses it, and an unknown key is still refused by the programme writer.
#[tokio::test(flavor = "multi_thread")]
async fn programme_meta_owns_the_viability_verdict() {
    let (_pg, running, _seeded) = fixture().await;
    let project = create_project(&running, "Verdict holder").await;

    let (status, body) = running
        .invoke(
            "projects.programme_meta",
            TOKEN,
            json!({"id": project, "meta": {"viability": "rework"}}),
            // `projects.create` leaves the row at version 1; the action is version-guarded.
            Some("1"),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        output(&body)["project"]["meta"]["viability"],
        "rework",
        "{body}"
    );

    let (status, refused) = running
        .invoke(
            "projects.programme_meta",
            TOKEN,
            json!({"id": project, "meta": {"not_a_programme_key": 1}}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(error_code(&refused), "meta_key_not_programme", "{refused}");

    let (status, refused) = running
        .invoke(
            "projects.update",
            TOKEN,
            json!({"id": project, "meta": {"viability": "rework"}}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(error_code(&refused), "meta_key_protected", "{refused}");
}

// ── A3: `projects.archive` on an active or unstarted non-programme project ──────────────────
//
// The A4 recording-plan gap `surface-archive-active-row`: the three active untranched snapshot
// rows R5 ordered archived have no closure gate, and `projects.archive` accepted only `closed`.
// An open non-programme project now archives through the close gate (`assert_project_can_close`)
// — declared closure outputs published, closure reviews closed, any closure gate approved — while
// a programme project keeps `projects.close` and the `closed` → `archived` path is unchanged.

async fn archive(running: &support::Running, id: &str) -> (u16, Value) {
    running
        .invoke(
            "projects.archive",
            TOKEN,
            json!({"id": id}),
            None,
            None,
            None,
        )
        .await
}

async fn project_status(running: &support::Running, id: &str) -> String {
    let (status, body) = running
        .invoke("projects.get", TOKEN, json!({"id": id}), None, None, None)
        .await;
    assert_eq!(status, 200, "{body}");
    text(&output(&body)["project"], "status")
}

/// @verify=ARCHIVEACT.1 — the gap's shape: an active non-programme project with no closure gate archives.
#[tokio::test(flavor = "multi_thread")]
async fn an_active_non_programme_project_archives_without_a_closure_gate() {
    let (_pg, running, _seeded) = fixture().await;
    let project = create_project(&running, "Active untranched project").await;
    assert_eq!(project_status(&running, &project).await, "active");

    let (status, body) = archive(&running, &project).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["project"]["status"], "archived", "{body}");
    assert_eq!(project_status(&running, &project).await, "archived");

    let (status, refused) = archive(&running, &project).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(error_code(&refused), "conflict", "{refused}");
    assert!(
        refused
            .to_string()
            .contains("only a draft, active, paused or closed project moves to archived"),
        "{refused}"
    );
}

/// @verify=ARCHIVEACT.2 — `draft` and `paused` archive the same way; an archived row refuses.
#[tokio::test(flavor = "multi_thread")]
async fn draft_and_paused_non_programme_projects_archive_and_archived_refuses() {
    let (pg, running, seeded) = fixture().await;
    let draft = insert_project(&pg, seeded.tenant_id, "draft", json!({})).await;
    let paused = create_project(&running, "Paused untranched project").await;
    let (status, body) = running
        .invoke(
            "projects.pause",
            TOKEN,
            json!({"id": paused}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(project_status(&running, &paused).await, "paused");

    for (project, label) in [(&draft, "draft"), (&paused, "paused")] {
        let (status, body) = archive(&running, project).await;
        assert_eq!(status, 200, "{label}: {body}");
        assert_eq!(
            output(&body)["project"]["status"],
            "archived",
            "{label}: {body}"
        );
        assert_eq!(
            project_status(&running, project).await,
            "archived",
            "{label}"
        );

        let (status, refused) = archive(&running, project).await;
        assert_eq!(status, 409, "{label}: {refused}");
        assert_eq!(error_code(&refused), "conflict", "{label}: {refused}");
    }
}

/// @verify=ARCHIVEACT.3 — a programme project closes through the closure gate and archives from closed.
#[tokio::test(flavor = "multi_thread")]
async fn a_programme_project_archive_is_refused_and_it_stays_active() {
    let (pg, running, seeded) = fixture().await;
    let project = support::close::programme_project(&pg, &running, &seeded).await;
    assert_eq!(project_status(&running, &project).await, "active");

    let (status, refused) = archive(&running, &project).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        error_code(&refused),
        "programme_project_archive_requires_close",
        "{refused}"
    );
    assert_eq!(project_status(&running, &project).await, "active");
}

/// @verify=ARCHIVEACT.4 — a declared closure output that is not published refuses; publishing it allows.
#[tokio::test(flavor = "multi_thread")]
async fn an_unpublished_closure_output_refuses_archive_until_it_is_published() {
    let (pg, running, seeded) = fixture().await;
    let project = create_project(&running, "Output-gated untranched project").await;
    let (status, body) = running
        .invoke(
            "projects.programme_meta",
            TOKEN,
            json!({"id": project, "meta": {"closure_outputs": ["evidence"]}}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    let (status, refused) = archive(&running, &project).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(error_code(&refused), "closure_outputs_missing", "{refused}");
    assert!(refused.to_string().contains("evidence"), "{refused}");
    assert_eq!(project_status(&running, &project).await, "active");

    let (status, composed) = running
        .invoke(
            "documents.compose",
            TOKEN,
            json!({
                "title": "Closure evidence of the untranched project",
                "project_id": project,
                "body": "# Evidence\n\nwritten by the archive gate test",
                "category": "evidence",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{composed}");
    let out = output(&composed);
    let document = text(out, "id");
    let version = out["version"].as_i64().expect("a version");
    support::publish_gate(&pg, seeded.tenant, &document).await;
    let (status, published) = running
        .invoke(
            "documents.publish",
            TOKEN,
            json!({"id": document, "publish": true}),
            Some(&format!("\"{version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{published}");

    let (status, body) = archive(&running, &project).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["project"]["status"], "archived", "{body}");
}

/// @verify=ARCHIVEACT.5 — a closure gate on the project that is not yet approved refuses the archive.
#[tokio::test(flavor = "multi_thread")]
async fn a_pending_closure_gate_refuses_archive() {
    let (_pg, running, _seeded) = fixture().await;
    let project = create_project(&running, "Closure-gated untranched project").await;
    let (status, body) = running
        .invoke(
            "approvals.request",
            TOKEN,
            json!({
                "project_id": project,
                "gate": "closure",
                "kind": "gate",
                "description": "pending closure decision",
            }),
            None,
            None,
            None,
        )
        .await;
    assert!(status == 200 || status == 201, "{body}");

    let (status, refused) = archive(&running, &project).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(error_code(&refused), "closure_gate_pending", "{refused}");
    assert_eq!(project_status(&running, &project).await, "active");
}

/// @verify=ARCHIVEACT.6 — the closed path is unchanged: no gate re-run, and archived refuses.
#[tokio::test(flavor = "multi_thread")]
async fn a_closed_project_archives_unchanged_and_archived_refuses() {
    let (pg, running, seeded) = fixture().await;
    let project = insert_project(
        &pg,
        seeded.tenant_id,
        "closed",
        json!({"closure_outputs": ["evidence"]}),
    )
    .await;

    let (status, body) = archive(&running, &project).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["project"]["status"], "archived", "{body}");

    let (status, refused) = archive(&running, &project).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(error_code(&refused), "conflict", "{refused}");
}
