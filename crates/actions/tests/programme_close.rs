//! U4 (#524) — the programme's one close gate.
//!
//! A programme project cannot close on a status edit. The closure is a request (a draft closure
//! asset and a closure gate), a distinct delegate's decision, and then the close gate: an
//! authorised tranche, published declared outputs, an approved closure asset the author did not
//! approve, an approved charter and scope baseline, and — for a delivery project — a live
//! board-approved delivery contract with its Phase-G compliance review.
//!
//! `rbuild -- test -p conveyor-actions --test programme_close`.

use crate::support;

use serde_json::json;
use uuid::Uuid;

use support::close::*;

/// The conformant path: request, distinct decision, then the one gate passes and the project
/// closes.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_programme_project_closes_through_the_one_gate() {
    let (pg, running, seeded) = fixture().await;
    let delegation = support::delegation_ref(&running, TOKEN).await;
    let project = programme_project(&pg, &running, &seeded).await;

    charter(&running, &project).await;
    baseline(&pg, &running, &seeded, &project).await;
    let contract = contract(&pg, &running, &seeded, &project, &delegation).await;
    review(&running, &project, &contract, &delegation).await;
    satisfy_mandatory_set(&pg, &running, &seeded, &project, None).await;
    satisfy_closure_completeness(&pg, &seeded, &project).await;

    let gate = close_request(&running, &project, &delegation).await;
    approve(&running, &gate).await;

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        output(&body)["project"]["status"],
        "closed",
        "the conformant close closes: {body}"
    );
}

/// v1-p83-6 — the plan must be complete: no approved schedule baseline, no close.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn close_refuses_without_a_schedule_baseline() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let project_id: Uuid = project.parse().expect("the project uuid");
    sqlx::query(
        "DELETE FROM project_baseline
          WHERE tenant_id = $1 AND project_id = $2 AND kind = 'schedule'",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .execute(&pg.super_pool)
    .await
    .expect("remove the schedule baseline");

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_schedule_baseline_missing", "{body}");
    assert_eq!(project_status(&running, &project).await, "active");
}

/// v1-p83-6 — no approved cost baseline, no close.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn close_refuses_without_a_cost_baseline() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let project_id: Uuid = project.parse().expect("the project uuid");
    sqlx::query(
        "DELETE FROM project_baseline
          WHERE tenant_id = $1 AND project_id = $2 AND kind = 'cost'",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .execute(&pg.super_pool)
    .await
    .expect("remove the cost baseline");

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_cost_baseline_missing", "{body}");
    assert_eq!(project_status(&running, &project).await, "active");
}

/// v1-p83-6 — a closure with no accepted deliverable is not a delivered project.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn close_refuses_without_an_accepted_deliverable() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let project_id: Uuid = project.parse().expect("the project uuid");
    sqlx::query(
        "UPDATE wbs_node SET status = 'open', version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND project_id = $2 AND kind = 'deliverable'",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .execute(&pg.super_pool)
    .await
    .expect("reopen the deliverable");

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_deliverable_missing", "{body}");
    assert_eq!(project_status(&running, &project).await, "active");
}

/// H10 (anchor #4725) — v1-p83-6 no longer demands a row of every kind: a kind with no live row
/// closes when the closure review states explicitly there were none, and refuses
/// `closure_register_unstated` when it does not; a restored substantive non-open row closes.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn close_refuses_a_register_kind_the_review_does_not_declare_none() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let project_id: Uuid = project.parse().expect("the project uuid");
    for (index, kind) in ["assumption", "dependency"].into_iter().enumerate() {
        sqlx::query(
            "DELETE FROM project_register_item
              WHERE tenant_id = $1 AND project_id = $2 AND kind = $3",
        )
        .bind(seeded.tenant_id)
        .bind(project_id)
        .bind(kind)
        .execute(&pg.super_pool)
        .await
        .expect("remove the register kind");

        let (status, body) = close(&pg, &running, &seeded, &project).await;
        assert_eq!(status, 409, "{kind}: {body}");
        assert_eq!(body["type"], "closure_register_unstated", "{kind}: {body}");
        let detail = body["detail"].as_str().expect("a detail");
        assert!(detail.contains(kind), "the refusal names {kind}: {detail}");

        sqlx::query(
            "INSERT INTO project_register_item
                 (tenant_id, project_id, kind, code, title, body, status)
             VALUES ($1, $2, $3, $4, $5, $6, 'accepted')",
        )
        .bind(seeded.tenant_id)
        .bind(project_id)
        .bind(kind)
        .bind(format!("REG-again-{index}"))
        .bind(format!("A {kind} entry"))
        .bind(format!(
            "The {kind} entry is recorded with its disposition."
        ))
        .execute(&pg.super_pool)
        .await
        .expect("restore the register kind");
    }
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(
        status, 200,
        "the substantive non-open rows close the project: {body}"
    );
}

/// v1-p83-5 — `programmes.update` cannot write `closed` around the programme's closure gate.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn programmes_update_runs_the_closure_gate_before_closing() {
    let (pg, running, seeded) = fixture().await;
    let (status, body) = running
        .invoke(
            "programmes.create",
            TOKEN,
            json!({"name": "Gate"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let programme = text(output(&body), "id");
    let programme_id: Uuid = programme.parse().expect("the programme uuid");
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id)
         VALUES ($1, $2, 'Closure project', $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("PC-{}", Uuid::now_v7().simple()))
    .bind(programme_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the project");

    // No decision record: refused, and the row did not move.
    let (status, refused) = update_programme_closed(&running, &programme).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        refused["type"], "programme_closure_asset_missing",
        "{refused}"
    );
    let (status, read) = running
        .invoke(
            "programmes.get",
            TOKEN,
            json!({"id": programme.as_str()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{read}");
    assert_eq!(
        output(&read)["status"],
        "active",
        "nothing was written: {read}"
    );
    assert_eq!(
        output(&read)["version"],
        1,
        "the version did not move: {read}"
    );

    // The approved closure asset exists; the measurement plan does not.
    sqlx::query(
        "INSERT INTO governed_asset (tenant_id, kind, key, title, project_id, status)
         VALUES ($1, 'closure', $2, 'Closure', $3, 'approved')",
    )
    .bind(seeded.tenant_id)
    .bind(format!("closure-{}", Uuid::now_v7().simple()))
    .bind(project)
    .execute(&pg.super_pool)
    .await
    .expect("insert the closure asset");
    let (status, refused) = update_programme_closed(&running, &programme).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        refused["type"], "programme_realization_plan_missing",
        "{refused}"
    );

    // An approved plan with free text where the owner belongs is not an owner.
    let plan: Uuid = sqlx::query_scalar(
        "INSERT INTO governed_asset
             (tenant_id, kind, key, title, project_id, status, meta)
         VALUES ($1, 'benefits_realization_plan', $2, 'Plan', $3, 'approved',
                 '{\"post_closure_owner\": \"ops lead\"}'::jsonb)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("plan-{}", Uuid::now_v7().simple()))
    .bind(project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the realization plan");
    let (status, refused) = update_programme_closed(&running, &programme).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        refused["type"], "programme_post_closure_owner_missing",
        "{refused}"
    );

    // A UUID that names no job row is not an owner either.
    sqlx::query(
        "UPDATE governed_asset
            SET meta = jsonb_build_object('post_closure_owner', $2)
          WHERE tenant_id = $1 AND id = $3",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::now_v7().to_string())
    .bind(plan)
    .execute(&pg.super_pool)
    .await
    .expect("write a non-job owner");
    let (status, refused) = update_programme_closed(&running, &programme).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        refused["type"], "programme_post_closure_owner_missing",
        "{refused}"
    );

    // A real job id is a measured owner: the same edit now closes the programme.
    let job: Uuid = sqlx::query_scalar(
        "INSERT INTO job (tenant_id, kind, dedupe_key)
         VALUES ($1, 'closure', $2) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("owner-{}", Uuid::now_v7().simple()))
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the post-closure job");
    sqlx::query(
        "UPDATE governed_asset
            SET meta = jsonb_build_object('post_closure_owner', $2)
          WHERE tenant_id = $1 AND id = $3",
    )
    .bind(seeded.tenant_id)
    .bind(job.to_string())
    .bind(plan)
    .execute(&pg.super_pool)
    .await
    .expect("name the job owner");
    let (status, body) = update_programme_closed(&running, &programme).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["status"], "closed", "{body}");
}

/// v1-close-1 — a project cannot close while one mandatory artefact is unpublished.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn close_refuses_a_missing_mandatory_artefact() {
    let (pg, running, seeded) = fixture().await;
    let delegation = support::delegation_ref(&running, TOKEN).await;
    let project = programme_project(&pg, &running, &seeded).await;
    charter(&running, &project).await;
    baseline(&pg, &running, &seeded, &project).await;
    let contract = contract(&pg, &running, &seeded, &project, &delegation).await;
    review(&running, &project, &contract, &delegation).await;
    satisfy_mandatory_set(&pg, &running, &seeded, &project, Some("project-wbs")).await;
    let gate = close_request(&running, &project, &delegation).await;
    approve(&running, &gate).await;

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(
        body["type"], "closure_mandatory_artefacts_missing",
        "{body}"
    );
    let detail = body["detail"].as_str().expect("a detail");
    assert!(
        detail.contains("project-wbs"),
        "the refusal names the missing artefact: {detail}"
    );
    assert_eq!(project_status(&running, &project).await, "active");
}

/// An architecture-track project with every closure fact, except the document `skip` names.
async fn architecture_project(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    skip: Option<&str>,
) -> String {
    let delegation = support::delegation_ref(running, TOKEN).await;
    let project = programme_project(pg, running, seeded).await;
    set_programme_meta(running, &project, json!({"track": "architecture"})).await;
    charter(running, &project).await;
    baseline(pg, running, seeded, &project).await;
    let contract = contract(pg, running, seeded, &project, &delegation).await;
    review(running, &project, &contract, &delegation).await;
    satisfy_mandatory_set(pg, running, seeded, &project, skip).await;
    satisfy_closure_completeness(pg, seeded, &project).await;
    let gate = close_request(running, &project, &delegation).await;
    approve(running, &gate).await;
    project
}

/// @verify=ARCHCLS.1 — an architecture project owes its class documents. `user-stories` is asked
/// for by the class alone: its mandatory template is a `Delivery` one, and the gate applies those
/// only to a project that declares the document itself.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_architecture_project_cannot_close_without_a_class_document() {
    let (pg, running, seeded) = fixture().await;
    let project = architecture_project(&pg, &running, &seeded, Some("user-stories")).await;

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(
        body["type"], "closure_mandatory_artefacts_missing",
        "{body}"
    );
    let detail = body["detail"].as_str().expect("a detail");
    assert!(
        detail.contains("user-stories"),
        "the refusal names the missing document: {detail}"
    );
    assert_eq!(project_status(&running, &project).await, "active");
}

/// The control for ARCHCLS.1: with the full set the same project closes.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_architecture_project_with_the_full_set_closes() {
    let (pg, running, seeded) = fixture().await;
    let project = architecture_project(&pg, &running, &seeded, None).await;

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["project"]["status"], "closed");
}

/// v1-close-1 — an open P0 REWORK CARD refuses the close even when every document and typed
/// row exists.
///
/// The close gate reads two sources: the committed ledger (proved on constructed findings in
/// `conveyor-domain` — the ledger currently carries no open P0, and a test that pinned one
/// turned red the day it was resolved) and the materialised rework cards. This test proves the
/// card half through the product's own create action.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn close_refuses_an_open_p0_rework_card() {
    let (pg, running, seeded) = fixture().await;
    let delegation = support::delegation_ref(&running, TOKEN).await;
    let project = programme_project_keyed(&pg, &running, &seeded, "S14").await;
    charter(&running, &project).await;
    baseline(&pg, &running, &seeded, &project).await;
    let contract = contract(&pg, &running, &seeded, &project, &delegation).await;
    review(&running, &project, &contract, &delegation).await;
    satisfy_mandatory_set(&pg, &running, &seeded, &project, None).await;
    satisfy_closure_completeness(&pg, &seeded, &project).await;

    let project_id: Uuid = project.parse().expect("the project uuid");
    sqlx::query(
        "INSERT INTO card_type (tenant_id, code, label) VALUES ($1, 'rework', 'Rework')
         ON CONFLICT DO NOTHING",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("seed the rework card type");
    let (board, lane): (Uuid, Uuid) = sqlx::query_as(
        "SELECT b.id, l.id
           FROM board b
           JOIN list l ON l.tenant_id = b.tenant_id AND l.board_id = b.id
          WHERE b.tenant_id = $1 AND b.project_id = $2
            AND l.kind NOT IN ('done', 'archive')
          ORDER BY l.position
          LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the project's board and a live lane");
    let (status, body) = running
        .invoke(
            "cards.create",
            TOKEN,
            json!({
                "board_id": board,
                "list_id": lane,
                "name": "Open P0 rework",
                "card_type_code": "rework",
                "meta": {
                    "rework_key": "v1-test-p0",
                    "severity": "P0",
                    "owner_project": "S14"
                }
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");

    let gate = close_request(&running, &project, &delegation).await;
    approve(&running, &gate).await;

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_open_p0", "{body}");
    let detail = body["detail"].as_str().expect("a detail");
    assert!(
        detail.contains("v1-test-p0"),
        "the refusal names the open card: {detail}"
    );
    assert_eq!(project_status(&running, &project).await, "active");
}

/// v1-close-1 — `S14`'s P0 is suppressed by its owner-accepted waiver (expires 2027-02-18 in
/// the committed ledger) while the waiver is in date; once it expires the finding refuses the
/// same close.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unexpired_waiver_suppresses_an_open_p0_finding() {
    let (pg, running, seeded) = fixture().await;
    let delegation = support::delegation_ref(&running, TOKEN).await;
    let project = programme_project_keyed(&pg, &running, &seeded, "S14").await;
    charter(&running, &project).await;
    baseline(&pg, &running, &seeded, &project).await;
    let contract = contract(&pg, &running, &seeded, &project, &delegation).await;
    review(&running, &project, &contract, &delegation).await;
    satisfy_mandatory_set(&pg, &running, &seeded, &project, None).await;
    satisfy_closure_completeness(&pg, &seeded, &project).await;
    let gate = close_request(&running, &project, &delegation).await;
    approve(&running, &gate).await;

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    let reassessment = chrono::NaiveDate::from_ymd_opt(2027, 2, 18).expect("the waiver's date");
    if chrono::Utc::now().date_naive() < reassessment {
        assert_eq!(status, 200, "{body}");
        assert_eq!(output(&body)["project"]["status"], "closed");
    } else {
        // The ledger's only waiver has expired, so the same close is now refused by the finding
        // it used to suppress. The domain module's unit test covers both sides deterministically.
        assert_eq!(status, 409, "{body}");
        assert_eq!(body["type"], "closure_open_p0", "{body}");
    }
}

/// v1-close-1 — a standalone project with a closure gate owes its mandatory set: refused while
/// the PMP rows are missing, and green once they exist. A bare standalone project (no closure
/// gate) keeps the gate's first early return, covered by `closure_gate.rs`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_standalone_project_with_a_closure_gate_is_held_to_its_mandatory_set() {
    let (pg, running, seeded) = fixture().await;
    let (status, created) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({"title": "Standalone", "project_type_code": "delivery"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project = text(output(&created), "id");
    charter(&running, &project).await;
    baseline(&pg, &running, &seeded, &project).await;
    approve_closure_gate(&pg, &seeded, &project).await;

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(
        body["type"], "closure_mandatory_artefacts_missing",
        "{body}"
    );
    assert_eq!(project_status(&running, &project).await, "active");

    satisfy_mandatory_set(&pg, &running, &seeded, &project, None).await;
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["project"]["status"], "closed");
}

/// v1-close-1 — an archived measurement is history, not an artefact gap.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_archived_project_is_not_held_to_the_mandatory_set() {
    let (pg, running, seeded) = fixture().await;
    let delegation = support::delegation_ref(&running, TOKEN).await;
    let project = programme_project(&pg, &running, &seeded).await;
    set_programme_meta(&running, &project, json!({"measured_status": "archived"})).await;
    charter(&running, &project).await;
    baseline(&pg, &running, &seeded, &project).await;
    let contract = contract(&pg, &running, &seeded, &project, &delegation).await;
    review(&running, &project, &contract, &delegation).await;
    let gate = close_request(&running, &project, &delegation).await;
    approve(&running, &gate).await;

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["project"]["status"], "closed");
}

/// v1-close-1 — a project the retrospectives folded or closed by decision is exempt from the
/// mandatory set (the verdict is the programme's, written only by `projects.programme_meta`).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_viability_fold_is_not_held_to_the_mandatory_set() {
    let (pg, running, seeded) = fixture().await;
    let delegation = support::delegation_ref(&running, TOKEN).await;
    let project = programme_project(&pg, &running, &seeded).await;
    set_programme_meta(&running, &project, json!({"viability": "fold"})).await;
    charter(&running, &project).await;
    baseline(&pg, &running, &seeded, &project).await;
    let contract = contract(&pg, &running, &seeded, &project, &delegation).await;
    review(&running, &project, &contract, &delegation).await;
    let gate = close_request(&running, &project, &delegation).await;
    approve(&running, &gate).await;

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["project"]["status"], "closed");
}

/// A close without a closure request is refused before anything is written.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn close_refuses_without_a_closure_gate() {
    let (pg, running, seeded) = fixture().await;
    let delegation = support::delegation_ref(&running, TOKEN).await;
    let project = programme_project(&pg, &running, &seeded).await;
    charter(&running, &project).await;
    baseline(&pg, &running, &seeded, &project).await;
    let contract = contract(&pg, &running, &seeded, &project, &delegation).await;
    review(&running, &project, &contract, &delegation).await;

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_gate_missing", "{body}");
    assert_eq!(
        project_status(&running, &project).await,
        "active",
        "the refused close must not close"
    );
}

/// A pending closure decision is not a close.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn close_refuses_a_pending_closure() {
    let (pg, running, seeded) = fixture().await;
    let delegation = support::delegation_ref(&running, TOKEN).await;
    let project = programme_project(&pg, &running, &seeded).await;
    charter(&running, &project).await;
    baseline(&pg, &running, &seeded, &project).await;
    let contract = contract(&pg, &running, &seeded, &project, &delegation).await;
    review(&running, &project, &contract, &delegation).await;
    close_request(&running, &project, &delegation).await;

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_gate_pending", "{body}");
}

/// The scope baseline is an MSP prerequisite, not an optional record.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn close_refuses_without_a_baseline() {
    let (pg, running, seeded) = fixture().await;
    let delegation = support::delegation_ref(&running, TOKEN).await;
    let project = programme_project(&pg, &running, &seeded).await;
    charter(&running, &project).await;
    let contract = contract(&pg, &running, &seeded, &project, &delegation).await;
    review(&running, &project, &contract, &delegation).await;
    let gate = close_request(&running, &project, &delegation).await;
    approve(&running, &gate).await;

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_baseline_missing", "{body}");
}

/// A delivery project without a live board-approved contract does not close.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn close_refuses_without_a_contract() {
    let (pg, running, seeded) = fixture().await;
    let delegation = support::delegation_ref(&running, TOKEN).await;
    let project = programme_project(&pg, &running, &seeded).await;
    charter(&running, &project).await;
    baseline(&pg, &running, &seeded, &project).await;
    let gate = close_request(&running, &project, &delegation).await;
    approve(&running, &gate).await;

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_contract_missing", "{body}");
}

/// A project in a tranche the programme never authorised does not close, even with every record.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn close_refuses_an_unauthorised_tranche() {
    let (pg, running, seeded) = fixture().await;
    let delegation = support::delegation_ref(&running, TOKEN).await;
    let project = programme_project(&pg, &running, &seeded).await;
    charter(&running, &project).await;
    baseline(&pg, &running, &seeded, &project).await;
    let contract = contract(&pg, &running, &seeded, &project, &delegation).await;
    review(&running, &project, &contract, &delegation).await;
    let gate = close_request(&running, &project, &delegation).await;
    approve(&running, &gate).await;
    sqlx::query("UPDATE programme_tranche SET state = 'retired' WHERE number = 1")
        .execute(&pg.super_pool)
        .await
        .expect("retire the tranche");

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_tranche_not_authorised", "{body}");
}

/// The closure request refuses a delegation that is not the published P0 decision.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn close_request_refuses_an_unknown_delegation() {
    let (pg, running, seeded) = fixture().await;
    let project = programme_project(&pg, &running, &seeded).await;
    let (status, body) = running
        .invoke(
            "projects.close_request",
            TOKEN,
            json!({
                "id": project,
                "closure": "A closure.",
                "delegation_ref": Uuid::now_v7().to_string(),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "delegation_ref_invalid", "{body}");
}

/// A standalone project has no tranche, charter or delivery contract to close against; it
/// closes through the older output gate, not this one.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn close_request_refuses_a_standalone_project() {
    let (_pg, running, _seeded) = fixture().await;
    let (status, created) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({"title": "Standalone", "project_type_code": "delivery"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project = text(output(&created), "id");
    let delegation = support::delegation_ref(&running, TOKEN).await;
    let (status, body) = running
        .invoke(
            "projects.close_request",
            TOKEN,
            json!({
                "id": project,
                "closure": "A closure.",
                "delegation_ref": delegation,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "not_a_programme_project", "{body}");
}

/// A delegated act without the reference is refused at the boundary, before the handler.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn close_request_requires_a_delegation_ref() {
    let (pg, running, seeded) = fixture().await;
    let project = programme_project(&pg, &running, &seeded).await;
    let (status, body) = running
        .invoke(
            "projects.close_request",
            TOKEN,
            json!({"id": project, "closure": "A closure."}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
}

/// A decision output under another project is not the standing delegation.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn close_request_refuses_a_decision_from_another_project() {
    let (pg, running, seeded) = fixture().await;
    let project = programme_project(&pg, &running, &seeded).await;
    let (status, created) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({"title": "Not P0"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let other = text(output(&created), "id");
    let decision_body = conveyor_domain::output_standard::template("decision")
        .map(|template| template.skeleton)
        .unwrap_or_else(|| {
            "# Decision record\n\n## Context\n\nA context.\n\n## Decision\n\nA decision.\n\n## Consequences\n\nThe consequences.\n\n## Evidence\n\nThe evidence.\n".to_owned()
        });
    let (status, body) = running
        .invoke(
            "documents.compose",
            TOKEN,
            json!({
                "title": "Another decision",
                "project_id": other,
                "body": decision_body,
                "category": "decision",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let document = text(output(&body), "id");
    let version = output(&body)["version"].as_i64().expect("a version");
    // #2083: creation is never publication; this decision publishes to prove the delegation's
    // PROJECT, not its existence, under its approving gate.
    support::publish_gate(&pg, seeded.tenant, &document).await;
    let (status, body) = running
        .invoke(
            "documents.publish",
            TOKEN,
            json!({"id": document, "publish": true}),
            Some(&format!("\"{version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    let (status, body) = running
        .invoke(
            "projects.close_request",
            TOKEN,
            json!({
                "id": project,
                "closure": "A closure.",
                "delegation_ref": document,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "delegation_wrong_project", "{body}");
}

/// The contract's requester cannot record the compliance review of their own contract.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn reviews_record_refuses_the_contract_requester() {
    let (pg, running, seeded) = fixture().await;
    let delegation = support::delegation_ref(&running, TOKEN).await;
    let project = programme_project(&pg, &running, &seeded).await;
    charter(&running, &project).await;
    baseline(&pg, &running, &seeded, &project).await;
    let contract = contract(&pg, &running, &seeded, &project, &delegation).await;

    let (status, body) = running
        .invoke(
            "architecture.reviews_record",
            TOKEN,
            json!({
                "project_id": project,
                "contract_id": contract,
                "level": "compliant",
                "findings": [],
                "evidence": {"delegation_ref": delegation},
                "delegation_ref": delegation,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "requester_is_reviewer", "{body}");
}

/// The Phase-G review reads back with its authority (#526 P1b).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn reviews_get_reads_the_review_with_its_delegation() {
    let (pg, running, seeded) = fixture().await;
    let delegation = support::delegation_ref(&running, TOKEN).await;
    let project = programme_project(&pg, &running, &seeded).await;
    charter(&running, &project).await;
    baseline(&pg, &running, &seeded, &project).await;
    let contract = contract(&pg, &running, &seeded, &project, &delegation).await;
    let review_id = review(&running, &project, &contract, &delegation).await;

    let (status, body) = running
        .invoke(
            "architecture.reviews_get",
            TOKEN,
            json!({"id": review_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let read = output(&body);
    assert_eq!(text(read, "id"), review_id);
    assert_eq!(text(read, "project_id"), project);
    let evidence = read["evidence"]
        .as_object()
        .expect("the review carries its evidence");
    assert_eq!(
        evidence["delegation_ref"],
        json!(delegation),
        "the review reads back with the delegation it was recorded under"
    );

    let (status, body) = running
        .invoke(
            "architecture.reviews_get",
            TOKEN,
            json!({"id": Uuid::now_v7()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{body}");
    assert_eq!(body["type"], "not_found", "{body}");
}

/// @verify=OPEN.1 — the owner ruling (2026-12-11): a closure review carrying ANY open item is not
/// a closure. A published review with one blocks the close even though every other gate is met.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn close_refuses_open_item() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    publish_closure_review(
        &pg,
        seeded.tenant,
        &running,
        &project,
        "1. the sandbox proof has no receipt",
    )
    .await;

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_open_items_present", "{body}");
    assert_eq!(project_status(&running, &project).await, "active");
}

/// @verify=OPEN.2 — the closed set passes: an explicit "No open items." beside the fixture's own
/// "None." review refuses nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn closure_review_with_no_open_items_passes() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    publish_closure_review(&pg, seeded.tenant, &running, &project, "No open items.").await;

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["project"]["status"], "closed", "{body}");
}

/// @verify=OPEN.3 — fail fast: the closure request refuses while the review carries an open item,
/// and it writes nothing (no closure gate, no draft closure asset).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn close_request_refuses_open_item() {
    let (pg, running, seeded) = fixture().await;
    let delegation = support::delegation_ref(&running, TOKEN).await;
    let project = programme_project(&pg, &running, &seeded).await;
    charter(&running, &project).await;
    baseline(&pg, &running, &seeded, &project).await;
    let contract = contract(&pg, &running, &seeded, &project, &delegation).await;
    review(&running, &project, &contract, &delegation).await;
    satisfy_mandatory_set(&pg, &running, &seeded, &project, Some("closure-review")).await;
    satisfy_closure_completeness(&pg, &seeded, &project).await;
    publish_closure_review(
        &pg,
        seeded.tenant,
        &running,
        &project,
        "1. the seed row is stale",
    )
    .await;

    let (status, body) = running
        .invoke(
            "projects.close_request",
            TOKEN,
            json!({
                "id": project,
                "closure": "The project delivered its scope; the closure evidence is published.",
                "delegation_ref": delegation,
                "evidence": {"manifest": "acceptance/programme/T.toml"},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_open_items_present", "{body}");

    let project_id: Uuid = project.parse().expect("the project uuid");
    let gates: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval
          WHERE tenant_id = $1 AND project_id = $2 AND kind = 'closure'",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the closure gates");
    assert_eq!(gates, 0, "a refused request opens no closure gate");
}

/// CLO.3 — the closure gate gets past the open-items assertion once the item is delivered: the
/// published review body is updated to `## Open items\n\nNone.` as admin, and the close then
/// succeeds with the project status `closed`. The fixture's own clean review sits beside the
/// edited one, so this proves the gate reads every active published closure-review row.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn closure_open_item_delivered_by_clean_review_closes_project() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let (document, version) = publish_closure_review_document(
        &pg,
        seeded.tenant,
        &running,
        &project,
        "1. the sandbox proof has no receipt",
    )
    .await;

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_open_items_present", "{body}");
    assert_eq!(project_status(&running, &project).await, "active");

    let clean = "# Closure review\n\n## Outcome vs acceptance\n\nMet.\n\n## Evidence\n\n\
                 The fixture.\n\n## Open items\n\nNone.\n\n## Decision\n\nClose.\n";
    let (status, body) = running
        .invoke(
            "documents.update",
            TOKEN,
            json!({"id": document, "body": clean}),
            Some(&format!("\"{version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "documents.update: {body}");

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["project"]["status"], "closed", "{body}");
}

/// @verify=OPEN.4 — this gate is about open items only: a project with no published closure review
/// is not refused by it (the existing published-output and artefact checks still decide).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn close_without_closure_review_is_unaffected() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let project_id: Uuid = project.parse().expect("the project uuid");
    sqlx::query(
        "DELETE FROM document
          WHERE tenant_id = $1 AND project_id = $2 AND category = 'closure-review'",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .execute(&pg.super_pool)
    .await
    .expect("remove the closure reviews");

    let (_status, body) = close(&pg, &running, &seeded, &project).await;
    assert_ne!(
        body["type"], "closure_open_items_present",
        "no review means no open-items refusal: {body}"
    );
}

/// @verify=B6B.1 — G6 closure truth (conveyor#4295): an open card on the project's board refuses
/// the close with `409 closure_open_cards` naming the card; once the card is in the board's
/// `done` lane the same close succeeds. The card is created through `cards.create`; the
/// project's own start card (in intake) is excluded — see
/// `a_project_whose_only_open_card_is_its_start_card_closes`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn close_refuses_an_open_card_and_allows_it_once_the_card_is_done() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let project_id: Uuid = project.parse().expect("the project uuid");
    let (board, lane): (Uuid, Uuid) = sqlx::query_as(
        "SELECT b.id, l.id
           FROM board b
           JOIN list l ON l.tenant_id = b.tenant_id AND l.board_id = b.id
          WHERE b.tenant_id = $1 AND b.project_id = $2
            AND l.kind NOT IN ('done', 'archive')
          ORDER BY l.position
          LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the project's board and a live lane");
    let (status, created) = running
        .invoke(
            "cards.create",
            TOKEN,
            json!({
                "board_id": board,
                "list_id": lane,
                "name": "Open delivery card",
                "card_type_code": "feature"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let card_id = text(output(&created), "id");

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_open_cards", "{body}");
    let detail = body["detail"].as_str().expect("a detail");
    assert!(
        detail.contains("Open delivery card") && detail.contains(&card_id),
        "the refusal names the open card: {detail}"
    );
    assert_eq!(project_status(&running, &project).await, "active");

    let done: Uuid = sqlx::query_scalar(
        "SELECT id FROM list
          WHERE tenant_id = $1 AND board_id = $2 AND kind = 'done'
          ORDER BY position
          LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .bind(board)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the board's done lane");
    sqlx::query(
        "UPDATE card SET list_id = $3, prev_list_id = list_id, list_changed_at = now()
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&card_id).expect("the card uuid"))
    .bind(done)
    .execute(&pg.super_pool)
    .await
    .expect("move the card to the done lane");

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(project_status(&running, &project).await, "closed");
}

/// @verify=B6B.2 — G6 closure truth (conveyor#4295): a live run of the project refuses the close
/// with `409 closure_open_runs` naming the run and its status; once the run is terminal the same
/// close succeeds.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn close_refuses_a_live_run_and_allows_it_once_the_run_finishes() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let project_id: Uuid = project.parse().expect("the project uuid");
    let run_id: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, status) VALUES ($1, $2, 'running') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert a live run");

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_open_runs", "{body}");
    let detail = body["detail"].as_str().expect("a detail");
    assert!(
        detail.contains(&run_id.to_string()) && detail.contains("running"),
        "the refusal names the live run and its status: {detail}"
    );
    assert_eq!(project_status(&running, &project).await, "active");

    sqlx::query("UPDATE run SET status = 'succeeded' WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(run_id)
        .execute(&pg.super_pool)
        .await
        .expect("finish the run");

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(project_status(&running, &project).await, "closed");
}

/// @verify=B6B.3 — the project's own start card in intake does not block closure: `projects.create`
/// creates it and the fixture publishes no start process, so it stays in intake with no run; the
/// open-card rule excludes it (see `assert_no_open_work` in `crates/actions/src/programme.rs`). A
/// clean project closes.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_project_whose_only_open_card_is_its_start_card_closes() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let project_id: Uuid = project.parse().expect("the project uuid");
    let (open_cards, start_cards): (i64, i64) = sqlx::query_as(
        "SELECT count(*), count(*) FILTER (WHERE t.code = 'project_start_request_analysis')
           FROM card c
           JOIN list l ON l.tenant_id = c.tenant_id AND l.id = c.list_id
           JOIN board b ON b.tenant_id = c.tenant_id AND b.id = c.board_id
           JOIN card_type t ON t.tenant_id = c.tenant_id AND t.id = c.card_type_id
          WHERE c.tenant_id = $1 AND b.project_id = $2
            AND c.archived_at IS NULL AND l.kind NOT IN ('done', 'archive')",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the project's open cards");
    assert_eq!(
        open_cards, 1,
        "the fixture leaves exactly the start card open"
    );
    assert_eq!(start_cards, 1, "the one open card is the start card");
    let live_runs: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM run
          WHERE tenant_id = $1 AND project_id = $2
            AND status IN ('queued', 'running', 'waiting_approval')",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the project's live runs");
    assert_eq!(live_runs, 0, "the fixture leaves no live run");

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(project_status(&running, &project).await, "closed");
}

/// @verify=UNLOCK.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn g8_prerequisite_must_be_fully_done_in_the_engine() {
    let (pg, running, seeded) = fixture().await;

    async fn make_project(running: &support::Running, label: &str) -> String {
        let (status, body) = running
            .invoke(
                "projects.create",
                TOKEN,
                json!({
                    "title": format!("G8 {label} {}", Uuid::now_v7().simple()),
                    "key": format!("G8-{}-{}", label, &Uuid::now_v7().simple().to_string()[..8]),
                    "project_type_code": "delivery",
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "create {label}: {body}");
        output(&body)["id"].as_str().expect("project id").to_owned()
    }

    async fn block(pg: &support::Pg, tenant: Uuid, blocker: &str, dependent: &str) {
        sqlx::query(
            "INSERT INTO project_dependency (tenant_id, from_project, to_project, kind)
             VALUES ($1, $2, $3, 'blocks')",
        )
        .bind(tenant)
        .bind(Uuid::parse_str(blocker).expect("blocker uuid"))
        .bind(Uuid::parse_str(dependent).expect("dependent uuid"))
        .execute(&pg.super_pool)
        .await
        .expect("insert the dependency edge");
    }

    async fn execute(running: &support::Running, project: &str) -> (u16, serde_json::Value) {
        running
            .invoke(
                "projects.execute",
                TOKEN,
                json!({"project_id": project}),
                None,
                None,
                None,
            )
            .await
    }

    async fn publish_start(running: &support::Running) {
        let sop = support::publish_sop(
            running,
            &format!("g8-start-sop-{}", Uuid::now_v7().simple()),
        )
        .await;
        let steps = json!([
            {
                "action": "cards.comment",
                "procedure_id": &sop,
                "input_template": {"id": "{{card.id}}", "body": "start step one"}
            }
        ]);
        let (status, body) = running
            .invoke(
                "processes.create",
                TOKEN,
                json!({
                    "key": "project_start_request_analysis.READY",
                    "title": "Project start request analysis",
                    "card_type_code": "project_start_request_analysis",
                    "steps": steps,
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "processes.create start process: {body}");
        let id = output(&body)["id"].as_str().expect("process id").to_owned();
        let (status, body) = running
            .invoke(
                "processes.publish",
                TOKEN,
                json!({"process_id": id}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "processes.publish start process: {body}");
    }

    publish_start(&running).await;

    // 1. A closed prerequisite with no clean published closure review is not FULLY DONE.
    let closed = make_project(&running, "closed").await;
    let closed_dependent = make_project(&running, "closed-dep").await;
    block(&pg, seeded.tenant_id, &closed, &closed_dependent).await;
    sqlx::query("UPDATE project SET status = 'closed' WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(Uuid::parse_str(&closed).expect("closed uuid"))
        .execute(&pg.super_pool)
        .await
        .expect("close the prerequisite");
    let (status, body) = execute(&running, &closed_dependent).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "blocked_by", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("not FULLY DONE"),
        "the refusal names the FULLY DONE rule: {body}"
    );

    // 2. An archived prerequisite is never FULLY DONE.
    let archived = make_project(&running, "archived").await;
    let archived_dependent = make_project(&running, "archived-dep").await;
    block(&pg, seeded.tenant_id, &archived, &archived_dependent).await;
    sqlx::query("UPDATE project SET status = 'archived' WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(Uuid::parse_str(&archived).expect("archived uuid"))
        .execute(&pg.super_pool)
        .await
        .expect("archive the prerequisite");
    let (status, body) = execute(&running, &archived_dependent).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "blocked_by", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("not FULLY DONE"),
        "the refusal names the FULLY DONE rule: {body}"
    );

    // 3. A closed prerequisite with a clean published closure review is FULLY DONE.
    let done = make_project(&running, "done").await;
    let done_dependent = make_project(&running, "done-dep").await;
    block(&pg, seeded.tenant_id, &done, &done_dependent).await;
    sqlx::query("UPDATE project SET status = 'closed' WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(Uuid::parse_str(&done).expect("done uuid"))
        .execute(&pg.super_pool)
        .await
        .expect("close the done prerequisite");
    publish_closure_review(&pg, seeded.tenant, &running, &done, "None.").await;
    let (status, body) = execute(&running, &done_dependent).await;
    assert_eq!(status, 200, "{body}");
    assert!(
        body.get("type").and_then(serde_json::Value::as_str) != Some("blocked_by"),
        "the FULLY DONE prerequisite unblocks the start: {body}"
    );
}
