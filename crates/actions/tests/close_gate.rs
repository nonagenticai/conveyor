//! The close gate's refusals beyond the happy path (SPEC_V2 §8.3; conveyor#1460 CR.1/CR.3/CR.6).
//!
//! The process artefact (`close_gate.bpmn`) records "the owner or SRO decision", dispatches an
//! independent acceptance, and reads the four running registers. These tests prove the gate
//! refuses a delegated rule act, a builder-authored document set and an archived register row.
//!
//! `cargo test -p conveyor-actions --test close_gate`.

use crate::support;

use serde_json::json;
use support::close::*;
use uuid::Uuid;

/// Make the closure gate's decision a delegated rule act (the one writer admits it when it
/// cites a decision document; the close gate must still refuse it).
async fn make_closure_decision_a_rule(pg: &support::Pg, seeded: &support::Seeded, project: &str) {
    let gate: Uuid = sqlx::query_scalar(
        "SELECT id FROM approval
          WHERE tenant_id = $1 AND project_id = $2::uuid AND gate = 'closure'",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the closure gate");
    sqlx::query(
        "UPDATE approval_decision SET decided_by_kind = 'rule'
          WHERE tenant_id = $1 AND approval_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(gate)
    .execute(&pg.super_pool)
    .await
    .expect("turn the decision into a rule act");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_undeclared_delegate_cannot_close() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    make_closure_decision_a_rule(&pg, &seeded, &project).await;

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert!(
        body.to_string().contains("closure_human_decision_required"),
        "a rule act without a human decision cannot close: {body}"
    );
    assert_eq!(project_status(&running, &project).await, "active");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_builder_published_document_does_not_close() {
    let (pg, running, seeded) = fixture().await;
    let delegation = support::delegation_ref(&running, TOKEN).await;
    let project = programme_project(&pg, &running, &seeded).await;
    charter(&running, &project).await;
    baseline(&pg, &running, &seeded, &project).await;
    let contract = contract(&pg, &running, &seeded, &project, &delegation).await;
    review(&running, &project, &contract, &delegation).await;
    // Every required document is authored by the close requester: the set has no independent
    // acceptance, so the closure is refused even though every category is published.
    for category in MANDATORY_DOCUMENTS {
        publish_output(&pg, seeded.tenant, &running, &project, category).await;
    }
    change_register_item(&pg, &seeded, &project).await;
    satisfy_closure_completeness(&pg, &seeded, &project).await;
    let gate = close_request(&running, &project, &delegation).await;
    approve(&running, &gate).await;

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert!(
        body.to_string().contains("closure_acceptance_missing"),
        "a builder-only document set is not an independent acceptance: {body}"
    );
    assert_eq!(project_status(&running, &project).await, "active");
}

/// #1830: a closure gate approved by a delegated rule act carries no human decision. The close
/// guard refuses it (`closure_human_decision_required`) and the decision writer refuses a
/// non-pending gate, so a superseding close request is the one recovery path; a pending gate or a
/// human-approved gate still refuses a second request.
/// @verify=SUPERSEDE.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_rule_only_approved_closure_gate_is_superseded() {
    let (pg, running, seeded) = fixture().await;
    let (project, delegation) = closable_project_with_delegation(&pg, &running, &seeded).await;
    make_closure_decision_a_rule(&pg, &seeded, &project).await;

    let superseding = close_request(&running, &project, &delegation).await;

    let project_id: Uuid = project.parse().expect("the project uuid");
    let latest: (Uuid, String) = sqlx::query_as(
        "SELECT id, status FROM approval
          WHERE tenant_id = $1 AND project_id = $2 AND gate = 'closure'
          ORDER BY created_at DESC, id DESC LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the latest closure gate");
    assert_eq!(
        latest.0.to_string(),
        superseding,
        "the returned gate is the latest"
    );
    assert_eq!(latest.1, "pending", "the superseding gate is pending");

    // The superseding gate must cite a NEW draft closure asset, not the approved asset the
    // superseded gate names — otherwise the close guard would read the old evidence.
    let new_asset: String = sqlx::query_scalar(
        "SELECT meta->>'closure_asset_id' FROM approval WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(latest.0)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the superseding gate cites a closure asset");
    let old_asset: String = sqlx::query_scalar(
        "SELECT meta->>'closure_asset_id' FROM approval
          WHERE tenant_id = $1 AND project_id = $2 AND gate = 'closure' AND id <> $3
          ORDER BY created_at DESC, id DESC LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .bind(latest.0)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the superseded gate cites its own closure asset");
    assert_ne!(
        new_asset, old_asset,
        "the superseding gate cites the new closure asset"
    );
    let new_status: String = sqlx::query_scalar(
        "SELECT status FROM governed_asset WHERE tenant_id = $1 AND id = $2::uuid",
    )
    .bind(seeded.tenant_id)
    .bind(&new_asset)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the new closure asset");
    assert_eq!(
        new_status, "draft",
        "a superseding request writes a new draft closure asset"
    );
}

/// @verify=SUPERSEDE.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_pending_closure_gate_refuses_a_second_request() {
    let (pg, running, seeded) = fixture().await;
    let (project, delegation) = closable_project_with_delegation(&pg, &running, &seeded).await;
    let project_id: Uuid = project.parse().expect("the project uuid");
    sqlx::query(
        "INSERT INTO approval (tenant_id, project_id, gate, kind, status, requested_by, meta)
         VALUES ($1, $2, 'closure', 'pm', 'pending', $3,
                 jsonb_build_object('closure_asset_id', $4::text))",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .bind(seeded.user_id)
    .bind(Uuid::now_v7().to_string())
    .execute(&pg.super_pool)
    .await
    .expect("insert a pending closure gate");

    let (status, body) = running
        .invoke(
            "projects.close_request",
            TOKEN,
            json!({
                "id": project,
                "closure": "A second closure request.",
                "delegation_ref": delegation,
                "evidence": {},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert!(
        body.to_string().contains("closure_already_requested"),
        "a pending gate blocks a second request: {body}"
    );
}

/// @verify=SUPERSEDE.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_human_approved_closure_gate_refuses_a_second_request() {
    let (pg, running, seeded) = fixture().await;
    let (project, delegation) = closable_project_with_delegation(&pg, &running, &seeded).await;

    let (status, body) = running
        .invoke(
            "projects.close_request",
            TOKEN,
            json!({
                "id": project,
                "closure": "A second closure request.",
                "delegation_ref": delegation,
                "evidence": {},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert!(
        body.to_string().contains("closure_already_requested"),
        "a human-approved gate blocks a second request: {body}"
    );
}

/// @verify=SUPERSEDE.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_human_decision_on_the_superseding_gate_closes() {
    let (pg, running, seeded) = fixture().await;
    let (project, delegation) = closable_project_with_delegation(&pg, &running, &seeded).await;
    make_closure_decision_a_rule(&pg, &seeded, &project).await;

    let superseding = close_request(&running, &project, &delegation).await;
    approve(&running, &superseding).await;

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(project_status(&running, &project).await, "closed");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_archived_register_does_not_close() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let project_id: Uuid = project.parse().expect("the project uuid");
    sqlx::query(
        "UPDATE project_register_item SET status = 'archived'
          WHERE tenant_id = $1 AND project_id = $2 AND kind = 'assumption'",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .execute(&pg.super_pool)
    .await
    .expect("archive the assumption row");

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_register_unstated", "{body}");
    assert!(
        body.to_string().contains("assumption"),
        "an archived row does not count as a live assumption, and the review did not state none: {body}"
    );
    assert_eq!(project_status(&running, &project).await, "active");
}

// ── conveyor#4608: an approval decided under an older scope baseline does not close ─────────

/// Take a new scope baseline under an approved change; its own gate is still pending.
/// Returns `(baseline id, baseline gate id)`.
async fn take_new_scope_baseline(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    project: &str,
) -> (String, String) {
    let change: Uuid = sqlx::query_scalar(
        "INSERT INTO project_register_item
             (tenant_id, project_id, kind, title, status, baseline_ref, meta)
         SELECT tenant_id, project_id, 'change', 'Widen the scope', 'approved', id,
                '{\"impact\": {\"scope\": \"the scope widens\"}}'::jsonb
           FROM project_baseline
          WHERE tenant_id = $1 AND project_id = $2::uuid AND kind = 'scope'
            AND approved_by IS NOT NULL
          ORDER BY taken_at DESC, id DESC LIMIT 1
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the change");
    sqlx::query(
        "INSERT INTO approval (tenant_id, project_id, gate, kind, status, requested_by, meta)
         VALUES ($1, $2::uuid, 'change', 'pm', 'approved', $3, $4)",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .bind(seeded.user_id)
    .bind(json!({"change_id": change.to_string()}))
    .execute(&pg.super_pool)
    .await
    .expect("insert the approved change gate");
    let (status, body) = running
        .invoke(
            "projects.baseline",
            TOKEN,
            json!({
                "project_id": project,
                "baseline_kind": "scope",
                "wbs": [],
                "change_id": change,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    (
        text(output(&body), "baseline_id"),
        text(output(&body), "approval_id"),
    )
}

/// [`take_new_scope_baseline`], approved by the reviewer. Returns the baseline id.
async fn rebaseline(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    project: &str,
) -> String {
    let (baseline, gate) = take_new_scope_baseline(pg, running, seeded, project).await;
    approve(running, &gate).await;
    baseline
}

/// An approved baseline row with no gate, written now.
async fn insert_approved_baseline(
    pg: &support::Pg,
    seeded: &support::Seeded,
    project: &str,
    kind: &str,
) {
    sqlx::query(
        "INSERT INTO project_baseline
             (tenant_id, project_id, kind, snapshot, taken_by, approved_by)
         SELECT $1, $2::uuid, $3,
                COALESCE(
                    (SELECT snapshot FROM project_baseline
                      WHERE tenant_id = $1 AND project_id = $2::uuid AND kind = $3
                        AND approved_by IS NOT NULL
                      ORDER BY taken_at DESC, id DESC LIMIT 1),
                    '{\"frozen\": true, \"register\": [], \"wbs\": [
                        {\"id\": \"00000000-0000-7000-8000-000000000001\", \"kind\": \"work_package\", \"title\": \"A work package\", \"status\": \"accepted\"},
                        {\"id\": \"00000000-0000-7000-8000-000000000002\", \"kind\": \"deliverable\", \"title\": \"A deliverable\", \"status\": \"accepted\"}
                     ]}'::jsonb),
                $4, $4",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .bind(kind)
    .bind(seeded.user_id)
    .execute(&pg.super_pool)
    .await
    .expect("insert the approved baseline");
}

async fn latest_closure_gate(
    pg: &support::Pg,
    seeded: &support::Seeded,
    project: &str,
) -> (String, String) {
    sqlx::query_as(
        "SELECT id::text, meta->>'closure_asset_id' FROM approval
          WHERE tenant_id = $1 AND project_id = $2::uuid AND gate = 'closure'
          ORDER BY created_at DESC, id DESC LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the latest closure gate")
}

async fn try_close_request(
    running: &support::Running,
    project: &str,
    delegation: &str,
) -> (u16, serde_json::Value) {
    running
        .invoke(
            "projects.close_request",
            TOKEN,
            json!({
                "id": project,
                "closure": "Another closure request.",
                "delegation_ref": delegation,
                "evidence": {},
            }),
            None,
            None,
            None,
        )
        .await
}

/// Reopen a closed project under a rework verdict. Returns the recorded reopening time.
async fn reopen(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    project: &str,
) -> chrono::DateTime<chrono::Utc> {
    sqlx::query(
        "UPDATE project SET meta = meta || '{\"viability\": \"rework\"}'::jsonb
          WHERE tenant_id = $1 AND id = $2::uuid",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .execute(&pg.super_pool)
    .await
    .expect("record the rework verdict");
    let (status, body) = running
        .invoke(
            "projects.reopen",
            TOKEN,
            json!({
                "id": project,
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
    sqlx::query_scalar(
        "SELECT (meta->>'reopened_at')::timestamptz FROM project
          WHERE tenant_id = $1 AND id = $2::uuid",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the reopening time")
}

/// An approved `projects.close` approval for `project`, decided now.
async fn close_approval(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    project: &str,
) -> Uuid {
    support::approved_gate(
        pg,
        seeded.tenant,
        running,
        TOKEN,
        "projects.close",
        &json!({"id": project}),
    )
    .await
}

async fn close_with(
    running: &support::Running,
    project: &str,
    approval: Uuid,
) -> (u16, serde_json::Value) {
    running
        .invoke_approved(
            "projects.close",
            TOKEN,
            json!({"id": project}),
            None,
            approval,
        )
        .await
}

fn assert_stale_by_reopening(
    status: u16,
    body: &serde_json::Value,
    approval: Uuid,
    reopened_at: chrono::DateTime<chrono::Utc>,
) {
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_approval_stale", "{body}");
    let detail = body["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains(&approval.to_string())
            && detail.contains(&format!("reopened at {}", reopened_at.to_rfc3339()))
            && !detail.contains("baseline"),
        "the refusal names approval {approval} and the reopening at {reopened_at}: {body}"
    );
}

fn assert_no_persons(status: u16, body: &serde_json::Value) {
    assert_eq!(status, 403, "{body}");
    assert_eq!(body["type"], "closure_person_required", "{body}");
}

fn assert_stale(status: u16, body: &serde_json::Value, approval: &str, baseline: &str) {
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_approval_stale", "{body}");
    let detail = body["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains(approval) && detail.contains(baseline),
        "the refusal names approval {approval} and baseline {baseline}: {body}"
    );
}

/// @verify=STALECLOSE.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_closure_approval_older_than_the_scope_baseline_does_not_close() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let (gate, _) = latest_closure_gate(&pg, &seeded, &project).await;
    let baseline = rebaseline(&pg, &running, &seeded, &project).await;

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_stale(status, &body, &gate, &baseline);
    assert_eq!(project_status(&running, &project).await, "active");
}

/// @verify=STALECLOSE.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_close_approval_older_than_the_scope_baseline_does_not_close() {
    let (pg, running, seeded) = fixture().await;
    let (project, delegation) = closable_project_with_delegation(&pg, &running, &seeded).await;
    let input = json!({"id": project});
    let old = support::approved_gate(
        &pg,
        seeded.tenant,
        &running,
        TOKEN,
        "projects.close",
        &input,
    )
    .await;
    let baseline = rebaseline(&pg, &running, &seeded, &project).await;
    let gate = close_request(&running, &project, &delegation).await;
    approve(&running, &gate).await;

    let (status, body) = running
        .invoke_approved("projects.close", TOKEN, input, None, old)
        .await;
    assert_stale(status, &body, &old.to_string(), &baseline);
    assert_eq!(project_status(&running, &project).await, "active");

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "a new projects.close approval closes: {body}");
    assert_eq!(project_status(&running, &project).await, "closed");
}

/// @verify=STALECLOSE.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_baseline_taken_before_but_approved_after_the_closure_decision_makes_it_stale() {
    let (pg, running, seeded) = fixture().await;
    let (project, delegation) = closable_project_with_delegation(&pg, &running, &seeded).await;
    rebaseline(&pg, &running, &seeded, &project).await;
    let closure = close_request(&running, &project, &delegation).await;
    let (baseline, baseline_gate) = take_new_scope_baseline(&pg, &running, &seeded, &project).await;
    approve(&running, &closure).await;
    approve(&running, &baseline_gate).await;

    let taken_first: bool = sqlx::query_scalar(
        "SELECT b.taken_at < d.created_at FROM project_baseline b, approval_decision d
          WHERE b.id = $1::uuid AND d.approval_id = $2::uuid",
    )
    .bind(&baseline)
    .bind(&closure)
    .fetch_one(&pg.super_pool)
    .await
    .expect("compare the two times");
    assert!(taken_first, "the baseline was taken before the decision");

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_stale(status, &body, &closure, &baseline);
    assert_eq!(project_status(&running, &project).await, "active");
}

/// @verify=STALECLOSE.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_stale_closure_gate_is_replaced_and_the_new_decision_closes() {
    let (pg, running, seeded) = fixture().await;
    let (project, delegation) = closable_project_with_delegation(&pg, &running, &seeded).await;
    let (old_gate, old_asset) = latest_closure_gate(&pg, &seeded, &project).await;
    rebaseline(&pg, &running, &seeded, &project).await;

    let requested = close_request(&running, &project, &delegation).await;
    let (new_gate, new_asset) = latest_closure_gate(&pg, &seeded, &project).await;
    assert_eq!(new_gate, requested);
    assert_ne!(new_gate, old_gate);
    assert_ne!(new_asset, old_asset, "the new gate has its own asset");

    approve(&running, &new_gate).await;
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(project_status(&running, &project).await, "closed");
}

/// @verify=STALECLOSE.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_current_or_pending_closure_gate_still_refuses_a_second_request_after_a_rebaseline() {
    let (pg, running, seeded) = fixture().await;
    let (project, delegation) = closable_project_with_delegation(&pg, &running, &seeded).await;
    rebaseline(&pg, &running, &seeded, &project).await;
    let gate = close_request(&running, &project, &delegation).await;

    let (status, body) = try_close_request(&running, &project, &delegation).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_already_requested", "pending: {body}");

    approve(&running, &gate).await;
    let (status, body) = try_close_request(&running, &project, &delegation).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_already_requested", "current: {body}");
    assert_eq!(latest_closure_gate(&pg, &seeded, &project).await.0, gate);
}

/// @verify=STALECLOSE.7
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_closed_project_is_unchanged_by_a_newer_scope_baseline() {
    let (pg, running, seeded) = fixture().await;
    let (project, delegation) = closable_project_with_delegation(&pg, &running, &seeded).await;
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "{body}");
    insert_approved_baseline(&pg, &seeded, &project, "scope").await;

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "conflict", "{body}");
    let (status, body) = try_close_request(&running, &project, &delegation).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "conflict", "{body}");
    assert_eq!(project_status(&running, &project).await, "closed");
}

/// @verify=STALECLOSE.8
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_reopened_project_still_needs_a_new_closure_gate_after_a_rebaseline() {
    let (pg, running, seeded) = fixture().await;
    let (project, delegation) = closable_project_with_delegation(&pg, &running, &seeded).await;
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "{body}");
    reopen(&pg, &running, &seeded, &project).await;
    rebaseline(&pg, &running, &seeded, &project).await;
    publish_closure_review(&pg, seeded.tenant, &running, &project, "None.").await;

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_gate_missing", "{body}");
    let (status, body) = try_close_request(&running, &project, &delegation).await;
    assert_eq!(status, 201, "{body}");
}

/// @verify=STALECLOSE.9
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_archive_without_a_closure_gate_ignores_the_scope_baseline() {
    let (pg, running, seeded) = fixture().await;
    let mut projects = Vec::new();
    for title in ["Plain archive", "Archive with a stale closure"] {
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
        projects.push(text(output(&body), "id"));
    }
    let (plain, gated) = (&projects[0], &projects[1]);
    approve_closure_gate(&pg, &seeded, gated).await;
    for project in &projects {
        insert_approved_baseline(&pg, &seeded, project, "scope").await;
    }

    let archive = async |project: &str| {
        running
            .invoke(
                "projects.archive",
                TOKEN,
                json!({"id": project}),
                None,
                None,
                None,
            )
            .await
    };
    let (status, body) = archive(plain).await;
    assert_eq!(status, 200, "no closure gate, no staleness: {body}");
    assert_eq!(project_status(&running, plain).await, "archived");

    let (status, body) = archive(gated).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_approval_stale", "{body}");
    assert_eq!(project_status(&running, gated).await, "active");
}

/// @verify=STALECLOSE.10
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_newer_schedule_or_cost_baseline_does_not_make_the_approvals_stale() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    for kind in ["schedule", "cost"] {
        insert_approved_baseline(&pg, &seeded, &project, kind).await;
    }
    // Taken but not approved: not the project's scope yet.
    take_new_scope_baseline(&pg, &running, &seeded, &project).await;

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(project_status(&running, &project).await, "closed");
}

/// @verify=STALECLOSE.11
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_later_write_to_the_baseline_row_does_not_make_the_approvals_stale() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let written = sqlx::query(
        "UPDATE project_baseline SET updated_at = now() + interval '1 day'
          WHERE tenant_id = $1 AND project_id = $2::uuid AND kind = 'scope'",
    )
    .bind(seeded.tenant_id)
    .bind(&project)
    .execute(&pg.super_pool)
    .await
    .expect("write the baseline row again")
    .rows_affected();
    assert_eq!(written, 1);

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(project_status(&running, &project).await, "closed");
}

/// @verify=STALECLOSE.12
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_approval_used_before_a_reopening_does_not_close_again() {
    let (pg, running, seeded) = fixture().await;
    let (project, delegation) = closable_project_with_delegation(&pg, &running, &seeded).await;
    let old = close_approval(&pg, &running, &seeded, &project).await;
    let (status, body) = close_with(&running, &project, old).await;
    assert_eq!(status, 200, "a project never reopened closes: {body}");
    let reopened_at = reopen(&pg, &running, &seeded, &project).await;
    publish_closure_review(&pg, seeded.tenant, &running, &project, "None.").await;
    let gate = close_request(&running, &project, &delegation).await;
    approve(&running, &gate).await;

    let (status, body) = close_with(&running, &project, old).await;
    assert_stale_by_reopening(status, &body, old, reopened_at);
    assert_eq!(project_status(&running, &project).await, "active");

    let fresh = close_approval(&pg, &running, &seeded, &project).await;
    let (status, body) = close_with(&running, &project, fresh).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(project_status(&running, &project).await, "closed");
}

/// An approval stored as a rule's or an agent's does not close after a newer scope baseline or a
/// reopening either. By default it is refused as no person's before its age is read (PERSON.3).
/// @verify=STALECLOSE.2
/// @verify=STALECLOSE.12
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_older_approval_by_a_rule_or_an_agent_does_not_close() {
    for kind in ["rule", "agent"] {
        let (pg, running, seeded) = fixture().await;
        let (project, delegation) = closable_project_with_delegation(&pg, &running, &seeded).await;
        let old = close_approval(&pg, &running, &seeded, &project).await;
        let stored =
            sqlx::query("UPDATE approval_decision SET decided_by_kind = $2 WHERE approval_id = $1")
                .bind(old)
                .bind(kind)
                .execute(&pg.super_pool)
                .await
                .expect("store the decision under that kind");
        // `projects.close` asks for two approvals; both are stored under that kind.
        assert_eq!(stored.rows_affected(), 2);

        rebaseline(&pg, &running, &seeded, &project).await;
        let gate = close_request(&running, &project, &delegation).await;
        approve(&running, &gate).await;
        let (status, body) = close_with(&running, &project, old).await;
        assert_no_persons(status, &body);

        let fresh = close_approval(&pg, &running, &seeded, &project).await;
        let (status, body) = close_with(&running, &project, fresh).await;
        assert_eq!(status, 200, "{kind}: {body}");
        reopen(&pg, &running, &seeded, &project).await;
        publish_closure_review(&pg, seeded.tenant, &running, &project, "None.").await;
        let gate = close_request(&running, &project, &delegation).await;
        approve(&running, &gate).await;
        let (status, body) = close_with(&running, &project, old).await;
        assert_no_persons(status, &body);
        assert_eq!(project_status(&running, &project).await, "active");
    }
}

/// @verify=STALECLOSE.13
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_latest_reopening_counts_without_a_scope_baseline() {
    let (pg, running, seeded) = fixture().await;
    let (status, body) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({"title": "Reopened twice", "project_type_code": "delivery"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let project = text(output(&body), "id");
    let baselines: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM project_baseline WHERE tenant_id = $1 AND project_id = $2::uuid",
    )
    .bind(seeded.tenant_id)
    .bind(&project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the baselines");
    assert_eq!(baselines, 0);

    let mut approval = close_approval(&pg, &running, &seeded, &project).await;
    let (status, body) = close_with(&running, &project, approval).await;
    assert_eq!(status, 200, "{body}");
    let mut earlier = None;
    for _ in 0..2 {
        let reopened_at = reopen(&pg, &running, &seeded, &project).await;
        assert!(earlier.is_none_or(|at| at < reopened_at));
        publish_closure_review(&pg, seeded.tenant, &running, &project, "None.").await;
        // The approval of the lifecycle that just ended, decided after any earlier reopening.
        let (status, body) = close_with(&running, &project, approval).await;
        assert_stale_by_reopening(status, &body, approval, reopened_at);
        assert_eq!(project_status(&running, &project).await, "active");

        approval = close_approval(&pg, &running, &seeded, &project).await;
        let (status, body) = close_with(&running, &project, approval).await;
        assert_eq!(status, 200, "{body}");
        earlier = Some(reopened_at);
    }
}

/// @verify=STALECLOSE.14
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_closure_request_after_a_reopening_opens_one_new_gate() {
    let (pg, running, seeded) = fixture().await;
    let (project, delegation) = closable_project_with_delegation(&pg, &running, &seeded).await;
    let (old_gate, old_asset) = latest_closure_gate(&pg, &seeded, &project).await;
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "{body}");
    reopen(&pg, &running, &seeded, &project).await;
    publish_closure_review(&pg, seeded.tenant, &running, &project, "None.").await;

    let requested = close_request(&running, &project, &delegation).await;
    let (gate, asset) = latest_closure_gate(&pg, &seeded, &project).await;
    assert_eq!(gate, requested);
    assert_ne!(gate, old_gate);
    assert_ne!(asset, old_asset);
    approve(&running, &gate).await;
    let (status, body) = try_close_request(&running, &project, &delegation).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_already_requested", "{body}");

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "{body}");
}

/// A standalone project with a closure gate that names no closure asset does not close, whatever
/// the gate's status; without such a gate it closes as before.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_closure_gate_without_an_asset_holds_a_standalone_project() {
    let (pg, running, seeded) = fixture().await;
    for (gate, refusal) in [
        (Some("pending"), Some("closure_gate_pending")),
        (Some("rejected"), Some("closure_gate_pending")),
        (Some("expired"), Some("closure_gate_pending")),
        (Some("voided"), Some("closure_gate_pending")),
        (Some("approved"), Some("closure_asset_missing")),
        (None, None),
    ] {
        let (status, body) = running
            .invoke(
                "projects.create",
                TOKEN,
                json!({"title": format!("Standalone {gate:?}"), "project_type_code": "delivery"}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "{body}");
        let project = body["output"]["id"].as_str().expect("the id").to_owned();
        sqlx::query("UPDATE project SET status = 'active' WHERE id = $1::uuid")
            .bind(&project)
            .execute(&pg.super_pool)
            .await
            .expect("activate the project");
        if let Some(gate) = gate {
            sqlx::query(
                "INSERT INTO approval (tenant_id, project_id, gate, kind, status, requested_by)
                 VALUES ($1, $2::uuid, 'closure', 'gate', $3, $4)",
            )
            .bind(seeded.tenant_id)
            .bind(&project)
            .bind(gate)
            .bind(seeded.user_id)
            .execute(&pg.super_pool)
            .await
            .expect("insert the closure gate");
        }
        let approval = close_approval(&pg, &running, &seeded, &project).await;
        let (status, body) = close_with(&running, &project, approval).await;
        match refusal {
            Some(refusal) => {
                assert_eq!(status, 409, "{gate:?}: {body}");
                assert_eq!(body["type"], refusal, "{gate:?}: {body}");
            }
            None => assert_eq!(status, 200, "{body}"),
        }
    }
}
