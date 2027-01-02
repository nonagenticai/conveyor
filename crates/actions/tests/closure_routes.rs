//! The closure decision has one way in: `projects.close_request` opens the gate and, by default, a
//! person's approval decides it through `approvals.decide`. The tenant's setting that gives it to
//! an agent role is `agent_autonomy.rs`'s subject (#4717).
//!
//! Every other action that could open, record, approve or skip a closure is refused, and a refused
//! attempt leaves an approved closure as it was. Preparing and requesting a closure stays open to
//! agents. Who counts as a person is `person_decides.rs`'s subject.

use crate::person_decides::{close_approval, close_with, closure_gate, decision_rows, register};
use crate::support;

use conveyor_store::approval::{
    ApprovalStoreError, CLOSURE_GATES, NewApproval, insert_approval_tx,
};
use serde_json::{Value, json};
use support::close::*;
use uuid::Uuid;

/// Grant the tenant's agents these actions through the `mcp` channel: an account registered as an
/// agent or service acts through that grant set, over HTTP too, and none of these is in the
/// compiled default. An action not named falls back to its compiled default.
async fn grant_agents(pg: &support::Pg, seeded: &support::Seeded, actions: &[&str]) {
    let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the grant");
    let entries: Vec<(&str, bool)> = actions.iter().map(|action| (*action, true)).collect();
    conveyor_store::rbac::set_channel_policy_tx(&mut tx, seeded.tenant, "mcp", &entries)
        .await
        .expect("grant the actions");
    tx.commit().await.expect("commit the grant");
}

async fn call(running: &support::Running, action: &str, input: Value) -> (u16, Value) {
    running.invoke(action, TOKEN, input, None, None, None).await
}

/// Every approval of the tenant that names a closure gate.
async fn closure_gates(pg: &support::Pg, seeded: &support::Seeded) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM approval WHERE tenant_id = $1 AND gate = ANY($2)")
        .bind(seeded.tenant_id)
        .bind(CLOSURE_GATES.map(str::to_owned).to_vec())
        .fetch_one(&pg.super_pool)
        .await
        .expect("count the closure gates")
}

/// Store a closure gate newer than `gate`, with or without its closure asset.
async fn newer_gate(pg: &support::Pg, gate: Uuid, status: &str, with_asset: bool) {
    sqlx::query(
        "INSERT INTO approval (tenant_id, project_id, gate, kind, status, requested_by, meta)
         SELECT tenant_id, project_id, gate, kind, $2, requested_by,
                CASE WHEN $3 THEN meta ELSE meta - 'closure_asset_id' END
           FROM approval WHERE id = $1",
    )
    .bind(gate)
    .bind(status)
    .bind(with_asset)
    .execute(&pg.super_pool)
    .await
    .expect("insert a newer closure gate");
}

async fn set_status(pg: &support::Pg, project: &str, status: &str) {
    sqlx::query("UPDATE project SET status = $2 WHERE id = $1::uuid")
        .bind(project)
        .bind(status)
        .execute(&pg.super_pool)
        .await
        .expect("set the project's status");
}

/// `approvals.request` opens no project closure gate, for a person or a machine, and the closure
/// that a person approved still closes the project.
/// @verify=CLOSUREROUTE.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_general_request_does_not_open_a_closure_gate() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let gate = closure_gate(&pg, &project).await;
    let decided = decision_rows(&pg, gate).await;
    let before = closure_gates(&pg, &seeded).await;

    for kind in ["agent", "service", "human"] {
        register(&pg, TOKEN, kind).await;
        let (status, body) = call(
            &running,
            "approvals.request",
            json!({
                "project_id": project,
                "gate": "closure",
                "kind": "pm",
                "description": "Another closure",
                "evidence_waiver_reason": "the test's subject is the gate",
            }),
        )
        .await;
        assert_eq!(status, 422, "{kind}: {body}");
        assert_eq!(body["type"], "closure_gate_internal", "{kind}: {body}");
        assert_eq!(closure_gates(&pg, &seeded).await, before, "{kind}");
    }

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "the approved closure still closes: {body}");
    assert_eq!(decision_rows(&pg, gate).await, decided);
}

/// The store refuses it too, so a process or workflow step that names the gate opens nothing.
/// @verify=CLOSUREROUTE.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn no_writer_opens_a_closure_gate_without_its_asset() {
    let (pg, _running, seeded) = fixture().await;
    for (kind, meta) in [
        ("process", json!({"position": 1, "attempt": 1})),
        ("workflow", json!({"node_id": "close", "position": 1})),
        ("pm", json!({"closure_asset_id": null})),
        ("pm", json!({"closure_asset_id": "not an id"})),
    ] {
        let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope the transaction");
        let new = NewApproval {
            meta: meta.clone(),
            ..NewApproval::new("closure", kind)
        };
        let refused = insert_approval_tx(&mut tx, seeded.tenant, &new).await;
        assert!(
            matches!(&refused, Err(ApprovalStoreError::ClosureGateReserved { gate }) if gate == "closure"),
            "{kind} {meta}: {refused:?}"
        );
        tx.commit().await.expect("commit");
    }
    assert_eq!(closure_gates(&pg, &seeded).await, 0);
}

/// A review outcome is recorded already decided. None is recorded on a closure gate.
/// @verify=CLOSUREROUTE.3
/// @verify=AUTONOMY.17
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_review_outcome_is_not_a_closure_decision() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let before = closure_gates(&pg, &seeded).await;
    // An agent acts through the tenant's `mcp` grant set; neither review action is in the
    // compiled default.
    grant_agents(&pg, &seeded, &["review.reject", "review.waive"]).await;

    for kind in ["agent", "human"] {
        register(&pg, TOKEN, kind).await;
        for gate in CLOSURE_GATES {
            for (action, input) in [
                (
                    "review.reject",
                    json!({"gate": gate, "project_id": project, "checklist_row": "C1",
                           "reason": "not a closure decision"}),
                ),
                (
                    "review.waive",
                    json!({"gate": gate, "project_id": project, "waived_rule": "C1",
                           "reason": "not a closure decision"}),
                ),
            ] {
                let (status, body) = call(&running, action, input).await;
                assert_eq!(status, 422, "{action} {gate} by {kind}: {body}");
                assert_eq!(body["type"], "closure_gate_internal", "{body}");
            }
        }
    }
    assert_eq!(closure_gates(&pg, &seeded).await, before);

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "the approved closure still closes: {body}");
}

/// An agent composes and submits a closure asset; the approval records its honest decider
/// (agent, service or human), never a person's label for a machine account.
/// @verify=CLOSUREROUTE.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_closure_asset_approval_records_its_decider() {
    let (pg, running, seeded) = fixture().await;
    let project = programme_project(&pg, &running, &seeded).await;
    register(&pg, TOKEN, "agent").await;
    grant_agents(
        &pg,
        &seeded,
        &[
            "governed_assets.compose",
            "governed_assets.submit",
            "governed_assets.approve",
        ],
    )
    .await;
    let reviewer = support::reviewer_id(&pg).await;
    for kind in ["agent", "service", "human"] {
        register(&pg, support::REVIEWER, kind).await;
        let (status, body) = call(
            &running,
            "governed_assets.compose",
            json!({"kind": "closure", "project_id": project, "title": "Closure", "body": "Delivered."}),
        )
        .await;
        assert_eq!(status, 201, "an agent prepares the closure: {body}");
        let asset = text(output(&body), "id");
        let (status, body) = call(&running, "governed_assets.submit", json!({"id": asset})).await;
        assert_eq!(status, 200, "an agent submits the closure: {body}");
        let (status, body) = running
            .invoke(
                "governed_assets.approve",
                support::REVIEWER,
                json!({"id": asset}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "{kind} approves the asset: {body}");
        let (status, approver, decided): (String, Option<String>, Option<String>) = sqlx::query_as(
            "SELECT status, meta->'approval'->>'approver_id',
                    meta->'approval'->>'decided_by_kind'
               FROM governed_asset WHERE id = $1::uuid",
        )
        .bind(&asset)
        .fetch_one(&pg.super_pool)
        .await
        .expect("read the asset");
        assert_eq!(status, "approved", "{kind}: {body}");
        assert_eq!(
            approver.as_deref(),
            Some(reviewer.to_string().as_str()),
            "{kind}"
        );
        assert_eq!(decided.as_deref(), Some(kind), "{kind}");
    }
}

/// A programme is not created closed, by anyone.
/// @verify=CLOSUREROUTE.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_programme_is_not_created_closed() {
    let (pg, running, seeded) = fixture().await;
    grant_agents(&pg, &seeded, &["programmes.create"]).await;
    for kind in ["agent", "human"] {
        register(&pg, TOKEN, kind).await;
        for closed in ["closed", " closed ", "Closed"] {
            let (status, body) = call(
                &running,
                "programmes.create",
                json!({"name": "Born closed", "status": closed}),
            )
            .await;
            assert_eq!(status, 409, "{closed:?} by {kind}: {body}");
            assert_eq!(body["type"], "programme_closure_asset_missing", "{body}");
        }
    }
    let stored: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM programme WHERE tenant_id = $1 AND name = 'Born closed'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the programmes");
    assert_eq!(stored, 0);

    register(&pg, TOKEN, "agent").await;
    let (status, body) = call(
        &running,
        "programmes.create",
        json!({"name": "Born active", "status": " Active "}),
    )
    .await;
    assert_eq!(status, 201, "an agent creates an open programme: {body}");
    assert_eq!(output(&body)["status"], "active", "{body}");
}

/// Closing a programme meets the closure conditions
/// (`programmes_update_runs_the_closure_gate_before_closing`) for any actor.
/// @verify=CLOSUREROUTE.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_programme_close_meets_the_closure_conditions_until_the_tenant_setting_exists() {
    let (pg, running, seeded) = fixture().await;
    grant_agents(&pg, &seeded, &["programmes.update"]).await;
    let (status, body) = call(&running, "programmes.create", json!({"name": "Open"})).await;
    assert_eq!(status, 201, "{body}");
    let programme = text(output(&body), "id");
    let stored = || {
        sqlx::query_as::<_, (String, i64)>(
            "SELECT status, version FROM programme WHERE id = $1::uuid",
        )
        .bind(&programme)
        .fetch_one(&pg.super_pool)
    };
    let close_as = |closed: &'static str, version: &'static str| {
        running.invoke(
            "programmes.update",
            TOKEN,
            json!({"id": programme, "status": closed}),
            Some(version),
            None,
            None,
        )
    };
    for kind in ["agent", "service", "human"] {
        register(&pg, TOKEN, kind).await;
        for closed in ["closed", "Closed", " closed "] {
            let (status, body) = close_as(closed, "\"1\"").await;
            assert_eq!(status, 409, "{closed:?} by {kind}: {body}");
            assert_eq!(
                body["type"], "programme_closure_asset_missing",
                "{kind}: {body}"
            );
            assert_eq!(
                stored().await.expect("read the programme"),
                ("active".to_owned(), 1),
                "{closed:?} by {kind}"
            );
        }
    }

    let (status, body) = running
        .invoke(
            "programmes.update",
            TOKEN,
            json!({"id": programme, "name": "Renamed"}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "a machine still edits a programme: {body}");

    register(&pg, TOKEN, "human").await;
    for closed in ["closed", "Closed", " closed "] {
        let (status, body) = close_as(closed, "\"2\"").await;
        assert_eq!(status, 409, "the close meets the conditions: {body}");
        assert_eq!(body["type"], "programme_closure_asset_missing", "{body}");
        assert_eq!(
            stored().await.expect("read the programme"),
            ("active".to_owned(), 2),
            "{closed:?}"
        );
    }
}

/// A stored gate without a closure asset does not hide the gate that names one, unless a person
/// rejected it. A rejected or pending request with an asset still stands in front of an older
/// approval, also behind such a stray gate.
/// @verify=CLOSUREROUTE.7
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_newer_closure_gate_stands_before_an_older_approval() {
    for (newer, closes) in [
        (vec![("pending", false)], true),
        (vec![("rejected", false)], false),
        (vec![("rejected", false), ("pending", false)], false),
        (vec![("rejected", true)], false),
        (vec![("rejected", true), ("pending", false)], false),
        (vec![("pending", true), ("approved", false)], false),
    ] {
        let (pg, running, seeded) = fixture().await;
        let project = closable_project(&pg, &running, &seeded).await;
        let gate = closure_gate(&pg, &project).await;
        for (status, with_asset) in &newer {
            newer_gate(&pg, gate, status, *with_asset).await;
        }
        let approval = close_approval(&pg, &running, &seeded, &project).await;
        let (status, body) = close_with(&running, &project, approval).await;
        if closes {
            assert_eq!(status, 200, "{newer:?}: {body}");
            continue;
        }
        assert_eq!(status, 409, "{newer:?}: {body}");
        assert_eq!(body["type"], "closure_gate_pending", "{newer:?}: {body}");
        assert!(
            body["detail"]
                .as_str()
                .unwrap_or_default()
                .contains(newer[0].0),
            "the refusal names the status {newer:?}: {body}"
        );
        assert_eq!(project_status(&running, &project).await, "active");
    }
}

/// An agent requests the closure and the close, a person approves both, and the agent carries the
/// close out.
/// @verify=CLOSUREROUTE.8
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_agent_prepares_requests_and_carries_out_a_closure() {
    let (pg, running, seeded) = fixture().await;
    let delegation = support::delegation_ref(&running, TOKEN).await;
    let project = programme_project(&pg, &running, &seeded).await;
    charter(&running, &project).await;
    baseline(&pg, &running, &seeded, &project).await;
    let contract = contract(&pg, &running, &seeded, &project, &delegation).await;
    review(&running, &project, &contract, &delegation).await;
    satisfy_mandatory_set(&pg, &running, &seeded, &project, None).await;
    satisfy_closure_completeness(&pg, &seeded, &project).await;

    register(&pg, TOKEN, "agent").await;
    grant_agents(&pg, &seeded, &["projects.close_request"]).await;
    let gate = close_request(&running, &project, &delegation).await;
    approve(&running, &gate).await;
    let approval = close_approval(&pg, &running, &seeded, &project).await;
    let (status, body) = close_with(&running, &project, approval).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(project_status(&running, &project).await, "closed");

    // The other closure approvals are requested through `approvals.request`. One of a tranche review
    // names its action and input, so that the person deciding reads the outcome and the commit.
    for (name, expected) in [("pm.close", 200), ("tranches.review", 422)] {
        let (status, body) = call(
            &running,
            "approvals.request",
            json!({
                "project_id": project,
                "gate": name,
                "kind": "action",
                "description": "Prepared by an agent",
                "evidence_waiver_reason": "the test's subject is the request",
            }),
        )
        .await;
        assert_eq!(status, expected, "{name}: {body}");
        if expected == 200 {
            assert_eq!(output(&body)["status"], "pending", "{name}: {body}");
        } else {
            assert!(
                body.to_string()
                    .contains("names the outcome and the commit"),
                "{name}: {body}"
            );
        }
    }
}

/// A closure gate that is pending, rejected, expired or voided keeps a standalone project from
/// being archived, a draft too, also when the gate names no closure asset; an approved one that
/// names no closure asset does so as well.
/// @verify=CLOSUREROUTE.9
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_undecided_or_rejected_closure_keeps_a_standalone_project() {
    let (pg, running, seeded) = fixture().await;
    grant_agents(&pg, &seeded, &["projects.archive"]).await;
    let (status, body) = call(
        &running,
        "projects.create",
        json!({"title": "Standalone", "project_type_code": "delivery"}),
    )
    .await;
    assert_eq!(status, 201, "{body}");
    let project = text(output(&body), "id");
    let gate: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, project_id, gate, kind, status, requested_by)
         VALUES ($1, $2::uuid, 'closure', 'gate', 'pending', $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(&project)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the closure gate");

    for (decided, meta) in [
        ("pending", json!({})),
        ("rejected", json!({})),
        ("pending", json!({"closure_asset_id": Uuid::now_v7()})),
        ("rejected", json!({"closure_asset_id": Uuid::now_v7()})),
        ("expired", json!({})),
        ("voided", json!({})),
        ("approved", json!({})),
    ] {
        let refusal = if decided == "approved" {
            "closure_asset_missing"
        } else {
            "closure_gate_pending"
        };
        sqlx::query("UPDATE approval SET status = $2, meta = $3 WHERE id = $1")
            .bind(gate)
            .bind(decided)
            .bind(&meta)
            .execute(&pg.super_pool)
            .await
            .expect("set the closure gate");
        for (kind, open) in [
            ("agent", "draft"),
            ("human", "draft"),
            ("agent", "active"),
            ("human", "active"),
            ("human", "paused"),
        ] {
            register(&pg, TOKEN, kind).await;
            set_status(&pg, &project, open).await;
            let (status, body) = call(&running, "projects.archive", json!({"id": project})).await;
            assert_eq!(status, 409, "{decided} {meta}, {open} by {kind}: {body}");
            assert_eq!(body["type"], refusal, "{body}");
            assert_eq!(project_status(&running, &project).await, open);
        }
    }
}

/// An agent archives a draft outside a programme. An active or paused one that never started is
/// archived by a person.
/// @verify=CLOSUREROUTE.13
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_person_archives_an_active_or_paused_project() {
    let (pg, running, seeded) = fixture().await;
    grant_agents(&pg, &seeded, &["projects.archive"]).await;
    for (open, agent_may) in [("draft", true), ("active", false), ("paused", false)] {
        let (status, body) = call(
            &running,
            "projects.create",
            json!({"title": format!("Unstarted {open}"), "project_type_code": "delivery"}),
        )
        .await;
        assert_eq!(status, 201, "{body}");
        let project = text(output(&body), "id");
        set_status(&pg, &project, open).await;
        if !agent_may {
            for kind in ["agent", "service"] {
                register(&pg, TOKEN, kind).await;
                let (status, body) =
                    call(&running, "projects.archive", json!({"id": project})).await;
                assert_eq!(status, 403, "{open} by {kind}: {body}");
                assert_eq!(body["type"], "closure_person_required", "{body}");
                assert_eq!(project_status(&running, &project).await, open, "{kind}");
            }
        }
        register(&pg, TOKEN, if agent_may { "agent" } else { "human" }).await;
        let (status, body) = call(&running, "projects.archive", json!({"id": project})).await;
        assert_eq!(status, 200, "{open}: {body}");
        assert_eq!(project_status(&running, &project).await, "archived");
        register(&pg, TOKEN, "human").await;
    }
}

/// The closure gate authorises a closure asset of its own project, and no other gate approves one.
/// @verify=CLOSUREROUTE.10
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_closure_gate_authorises_the_closure_of_its_project() {
    let (pg, running, seeded) = fixture().await;
    let project = closable_project(&pg, &running, &seeded).await;
    let (status, body) = call(
        &running,
        "projects.create",
        json!({"title": "Another project", "project_type_code": "delivery"}),
    )
    .await;
    assert_eq!(status, 201, "{body}");
    let other = text(output(&body), "id");
    let gate = closure_gate(&pg, &project).await;
    let named: String =
        sqlx::query_scalar("SELECT meta->>'closure_asset_id' FROM approval WHERE id = $1")
            .bind(gate)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the closure asset");
    let point_at = async |asset: &str| {
        sqlx::query(
            "UPDATE approval SET meta = meta || jsonb_build_object('closure_asset_id', $2::text)
              WHERE id = $1",
        )
        .bind(gate)
        .bind(asset)
        .execute(&pg.super_pool)
        .await
        .expect("point the gate at an asset");
    };
    let insert_asset = async |kind: &str, project: &str, status: &str| -> Uuid {
        sqlx::query_scalar(
            "INSERT INTO governed_asset
                 (tenant_id, kind, key, title, body, status, project_id, owner_user_id)
             VALUES ($1, $2, $3, 'Asset', 'Text.', $4, $5::uuid, $6) RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(kind)
        .bind(format!("{kind}-{}", Uuid::now_v7().simple()))
        .bind(status)
        .bind(project)
        .bind(seeded.user_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("insert the asset")
    };
    let approval = close_approval(&pg, &running, &seeded, &project).await;
    for (kind, owner) in [("charter", &project), ("closure", &other)] {
        let asset = insert_asset(kind, owner, "approved").await;
        point_at(&asset.to_string()).await;
        let (status, body) = close_with(&running, &project, approval).await;
        assert_eq!(status, 409, "{kind}: {body}");
        assert_eq!(body["type"], "closure_asset_missing", "{kind}: {body}");
        assert_eq!(project_status(&running, &project).await, "active");
    }

    let draft = insert_asset("closure", &other, "draft").await;
    let design: String = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, project_id, gate, kind, status, requested_by, meta)
         VALUES ($1, $2::uuid, 'design', 'pm', 'pending', $3,
                 jsonb_build_object('closure_asset_id', $4::text)) RETURNING id::text",
    )
    .bind(seeded.tenant_id)
    .bind(&other)
    .bind(seeded.user_id)
    .bind(draft.to_string())
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the design gate");
    approve(&running, &design).await;
    let status: String = sqlx::query_scalar("SELECT status FROM governed_asset WHERE id = $1")
        .bind(draft)
        .fetch_one(&pg.super_pool)
        .await
        .expect("read the asset");
    assert_eq!(status, "draft", "a design gate approves no closure");

    point_at(&named).await;
    let (status, body) = close_with(&running, &project, approval).await;
    assert_eq!(status, 200, "the project's own closure closes it: {body}");
}
