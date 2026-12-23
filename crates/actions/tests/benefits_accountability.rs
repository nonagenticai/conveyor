//! T20 U7 (#1194): `benefits.accountable_seat` — the tenant's configured chain answers who is
//! accountable for a benefit (SPEC_V2 §4.7; `docs/plans/T20-org-charts-and-chain-of-command.md`
//! §5/§6).
//!
//! `cargo test -p conveyor-actions --test benefits_accountability -- --nocapture`.
//!
//! U7.5 the RACI `A` over the governing subject wins (`via: "raci"`), and the programme's `A`
//! serves a project that has none; U7.6 with no `A` the change-chain seat is checked itself and
//! escalated to the lowest ancestor holding `approve` (`via: "chain"`, with depth); U7.7 a
//! one-human tenant resolves and never refuses; U7.8 no holder is `409 no_authority_in_chain`
//! naming the class and the chain's root, and a resolved vacant seat is `409 position_vacant`;
//! several chain roots that disagree are `422 position_ambiguous`.

use crate::support;

use conveyor_auth::Role;
use conveyor_store::begin_scoped;
use conveyor_store::positions::{NewAuthority, position_authority_set_tx};
use serde_json::{Value, json};
use uuid::Uuid;

struct Fixture {
    pg: support::Pg,
    seeded: support::Seeded,
    programme: Uuid,
    project: Uuid,
    /// The seeded tenant admin (`dev:alice`).
    user: Uuid,
    /// `dev:reviewer`, a second member.
    reviewer: Uuid,
}

async fn fixture() -> Fixture {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name, owner_user_id)
         VALUES ($1, 'Accountable-seat programme', $2) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed programme");
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id)
         VALUES ($1, 'ACC', 'Accountable-seat project', $2) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(programme)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed project");
    let reviewer = support::reviewer_id(&pg).await;
    let user = seeded.user_id;
    Fixture {
        pg,
        seeded,
        programme,
        project,
        user,
        reviewer,
    }
}

/// The real action surface, as an admin user. Returns the status and the envelope body.
async fn call_raw(
    fx: &Fixture,
    action: &str,
    input: Value,
) -> Result<(u16, Value), conveyor_actions::ActionError> {
    conveyor_actions::invoke(
        &fx.pg.runtime,
        conveyor_actions::registry(),
        fx.seeded.tenant,
        conveyor_actions::InvokeRequest {
            credential_alias: None,
            action: action.to_owned(),
            input,
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id: fx.seeded.user_id,
            actor_kind: "user".to_owned(),
            role: Role::Admin,
            policy: Default::default(),
            authority: conveyor_actions::Authority::Role,
            request_id: Some(format!("rid-{action}")),
            trace_id: None,
            depth: 0,
            app_key: "conveyor-test".to_owned(),
            usage: None,
        },
    )
    .await
    .map(|outcome| (outcome.status, outcome.body))
}

/// A 200 call's output document, or the refusal.
async fn call(
    fx: &Fixture,
    action: &str,
    input: Value,
) -> Result<Value, conveyor_actions::ActionError> {
    let (status, body) = call_raw(fx, action, input).await?;
    assert_eq!(status, 200, "{action}: {body}");
    Ok(body["output"].clone())
}

/// The expected refusal from one call.
async fn refuse(fx: &Fixture, action: &str, input: Value) -> conveyor_actions::ActionError {
    call_raw(fx, action, input)
        .await
        .expect_err("the call was expected to refuse")
}

/// One active seat (the chain read only walks active seats).
async fn active_seat(
    fx: &Fixture,
    chain: &str,
    scope_kind: &str,
    scope_id: Option<Uuid>,
    holder: Option<Uuid>,
    parent: Option<Uuid>,
) -> Uuid {
    let mut input = json!({
        "chain": chain,
        "scope_kind": scope_kind,
        "title": format!("{scope_kind} seat")
    });
    if let Some(scope_id) = scope_id {
        input["scope_id"] = json!(scope_id);
    }
    if let Some(holder) = holder {
        input["holder_user_id"] = json!(holder);
    }
    if let Some(parent) = parent {
        input["parent_position_id"] = json!(parent);
    }
    let created = call(fx, "positions.create", input)
        .await
        .expect("positions.create");
    let id: Uuid = serde_json::from_value(created["id"].clone()).expect("seat id");
    let detail = call(fx, "positions.get", json!({"id": id}))
        .await
        .expect("positions.get");
    let version = detail["version"].as_i64().expect("version");
    call(
        fx,
        "positions.update",
        json!({"id": id, "version": version, "status": "active"}),
    )
    .await
    .expect("positions.update activates");
    id
}

/// A grant of the `approve` class on one seat (the setup half of a scenario).
async fn approve_grant(fx: &Fixture, seat: Uuid) {
    let mut tx = begin_scoped(&fx.pg.runtime, fx.seeded.tenant)
        .await
        .expect("scope the authority fixture");
    position_authority_set_tx(
        &mut tx,
        fx.seeded.tenant,
        &NewAuthority {
            position_id: seat,
            action: "projects.baseline".to_owned(),
            decision_class: "approve".to_owned(),
            allowed: true,
            max_effect: None,
        },
        fx.seeded.user_id,
    )
    .await
    .expect("the approve grant");
    tx.commit().await.expect("commit the grant");
}

/// One benefit profile. The completeness fields are not this read's subject, so the row is
/// seeded directly (the positive control) rather than through `benefits.create`.
async fn benefit(fx: &Fixture, project: Option<Uuid>, reference: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO benefit_profile (tenant_id, programme_id, project_id, reference)
         VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(fx.seeded.tenant_id)
    .bind(fx.programme)
    .bind(project)
    .bind(reference)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("seed the benefit profile")
}

async fn assign(
    fx: &Fixture,
    subject_kind: &str,
    subject_id: Uuid,
    letter: &str,
    position_id: Uuid,
) -> Value {
    call(
        fx,
        "raci.assign",
        json!({
            "subject_kind": subject_kind,
            "subject_id": subject_id,
            "letter": letter,
            "position_id": position_id
        }),
    )
    .await
    .expect("raci.assign")
}

/// Narrow the tenant to exactly one active human member.
async fn only_human(fx: &Fixture) {
    sqlx::query("DELETE FROM membership WHERE tenant_id = $1 AND user_id <> $2")
        .bind(fx.seeded.tenant_id)
        .bind(fx.user)
        .execute(&fx.pg.super_pool)
        .await
        .expect("leave exactly one human member");
}

/// U7.5 — the RACI accountable wins when the subject has one.
#[tokio::test]
async fn the_raci_accountable_wins() {
    let fx = fixture().await;
    let programme_seat = active_seat(
        &fx,
        "change",
        "programme",
        Some(fx.programme),
        Some(fx.user),
        None,
    )
    .await;
    let project_seat = active_seat(
        &fx,
        "change",
        "project",
        Some(fx.project),
        Some(fx.user),
        Some(programme_seat),
    )
    .await;
    // Both subjects carry an A; the benefit's own project wins.
    assign(&fx, "project", fx.project, "A", project_seat).await;
    assign(&fx, "programme", fx.programme, "A", programme_seat).await;

    let benefit_id = benefit(&fx, Some(fx.project), "BEN-RACI-PROJECT").await;
    let out = call(&fx, "benefits.accountable_seat", json!({"id": benefit_id}))
        .await
        .expect("benefits.accountable_seat");
    assert_eq!(out["position_id"], project_seat.to_string(), "{out}");
    assert_eq!(out["holder_user_id"], fx.user.to_string(), "{out}");
    assert_eq!(out["scope_kind"], "project", "{out}");
    assert_eq!(out["scope_id"], fx.project.to_string(), "{out}");
    assert_eq!(out["via"], "raci", "{out}");
    assert!(out.get("depth").is_none(), "raci carries no depth: {out}");
}

/// U7.5 — the programme's A serves a project that has none, and a programme benefit.
#[tokio::test]
async fn the_programmes_accountable_serves_a_project_with_none() {
    let fx = fixture().await;
    let programme_seat = active_seat(
        &fx,
        "change",
        "programme",
        Some(fx.programme),
        Some(fx.user),
        None,
    )
    .await;
    assign(&fx, "programme", fx.programme, "A", programme_seat).await;

    let project_benefit = benefit(&fx, Some(fx.project), "BEN-RACI-PROGRAMME").await;
    let out = call(
        &fx,
        "benefits.accountable_seat",
        json!({"id": project_benefit}),
    )
    .await
    .expect("a project with no A resolves through its programme");
    assert_eq!(out["position_id"], programme_seat.to_string(), "{out}");
    assert_eq!(out["scope_kind"], "programme", "{out}");
    assert_eq!(out["scope_id"], fx.programme.to_string(), "{out}");
    assert_eq!(out["via"], "raci", "{out}");

    let programme_benefit = benefit(&fx, None, "BEN-RACI-PROGRAMME-ONLY").await;
    let out = call(
        &fx,
        "benefits.accountable_seat",
        json!({"id": programme_benefit}),
    )
    .await
    .expect("a programme benefit resolves through its own A");
    assert_eq!(out["position_id"], programme_seat.to_string(), "{out}");
    assert_eq!(out["via"], "raci", "{out}");
}

/// U7.6 — with no RACI letter the chain resolves the lowest ancestor holding `approve`.
#[tokio::test]
async fn the_chain_escalates_to_the_lowest_ancestor_holding_approve() {
    let fx = fixture().await;
    let programme_seat = active_seat(
        &fx,
        "change",
        "programme",
        Some(fx.programme),
        Some(fx.user),
        None,
    )
    .await;
    let _project_seat = active_seat(
        &fx,
        "change",
        "project",
        Some(fx.project),
        Some(fx.user),
        Some(programme_seat),
    )
    .await;
    approve_grant(&fx, programme_seat).await;

    let benefit_id = benefit(&fx, Some(fx.project), "BEN-CHAIN").await;
    let out = call(&fx, "benefits.accountable_seat", json!({"id": benefit_id}))
        .await
        .expect("benefits.accountable_seat");
    assert_eq!(out["position_id"], programme_seat.to_string(), "{out}");
    assert_eq!(out["holder_user_id"], fx.user.to_string(), "{out}");
    assert_eq!(out["scope_kind"], "programme", "{out}");
    assert_eq!(out["via"], "chain", "{out}");
    assert_eq!(out["depth"], 1, "{out}");
}

/// U7.6 — the governing subject's own seat is checked before it escalates.
#[tokio::test]
async fn the_change_chain_seat_itself_answers_when_it_holds_approve() {
    let fx = fixture().await;
    let project_seat = active_seat(
        &fx,
        "change",
        "project",
        Some(fx.project),
        Some(fx.user),
        None,
    )
    .await;
    approve_grant(&fx, project_seat).await;

    let benefit_id = benefit(&fx, Some(fx.project), "BEN-SELF").await;
    let out = call(&fx, "benefits.accountable_seat", json!({"id": benefit_id}))
        .await
        .expect("benefits.accountable_seat");
    assert_eq!(out["position_id"], project_seat.to_string(), "{out}");
    assert_eq!(out["via"], "chain", "{out}");
    assert_eq!(out["depth"], 0, "{out}");
}

/// U7.7 — a one-human tenant resolves through two seats the member holds, never refuses.
#[tokio::test]
async fn a_one_human_tenant_resolves_and_never_refuses() {
    let fx = fixture().await;
    let programme_seat = active_seat(
        &fx,
        "change",
        "programme",
        Some(fx.programme),
        Some(fx.user),
        None,
    )
    .await;
    let _project_seat = active_seat(
        &fx,
        "change",
        "project",
        Some(fx.project),
        Some(fx.user),
        Some(programme_seat),
    )
    .await;
    only_human(&fx).await;
    approve_grant(&fx, programme_seat).await;

    let benefit_id = benefit(&fx, Some(fx.project), "BEN-SOLE").await;
    let out = call(&fx, "benefits.accountable_seat", json!({"id": benefit_id}))
        .await
        .expect("the sole member's two seats resolve; the assignment boundary is not a refusal");
    assert_eq!(out["position_id"], programme_seat.to_string(), "{out}");
    assert_eq!(out["holder_user_id"], fx.user.to_string(), "{out}");
    assert_eq!(out["via"], "chain", "{out}");
    assert_eq!(out["depth"], 1, "{out}");
}

/// U7.8 — an empty chain is `409 no_authority_in_chain` naming the class and the root.
#[tokio::test]
async fn an_empty_chain_names_the_class_and_its_root() {
    let fx = fixture().await;
    let root = active_seat(
        &fx,
        "change",
        "programme",
        Some(fx.programme),
        Some(fx.user),
        None,
    )
    .await;
    let _project_seat = active_seat(
        &fx,
        "change",
        "project",
        Some(fx.project),
        Some(fx.user),
        Some(root),
    )
    .await;

    let benefit_id = benefit(&fx, Some(fx.project), "BEN-NONE").await;
    let refused = refuse(&fx, "benefits.accountable_seat", json!({"id": benefit_id})).await;
    assert_eq!(refused.status, 409, "{}", refused.detail);
    assert_eq!(refused.code, "no_authority_in_chain");
    assert!(
        refused.detail.contains("approve"),
        "the refusal names the class: {}",
        refused.detail
    );
    assert!(
        refused.detail.contains(&root.to_string()),
        "the refusal names the chain's root: {}",
        refused.detail
    );
}

/// U7.8 — a resolved vacant seat is `409 position_vacant` (the RACI path).
#[tokio::test]
async fn a_resolved_vacant_accountable_seat_is_refused() {
    let fx = fixture().await;
    let vacant_project_seat =
        active_seat(&fx, "change", "project", Some(fx.project), None, None).await;
    // A vacant seat may carry the A; the accountable-seat read refuses it.
    assign(&fx, "project", fx.project, "A", vacant_project_seat).await;

    let benefit_id = benefit(&fx, Some(fx.project), "BEN-VACANT-RACI").await;
    let refused = refuse(&fx, "benefits.accountable_seat", json!({"id": benefit_id})).await;
    assert_eq!(refused.status, 409, "{}", refused.detail);
    assert_eq!(refused.code, "position_vacant");
}

/// U7.8 — a resolved vacant seat is `409 position_vacant` (the chain path).
#[tokio::test]
async fn a_resolved_vacant_chain_seat_is_refused() {
    let fx = fixture().await;
    let vacant_root = active_seat(&fx, "change", "programme", Some(fx.programme), None, None).await;
    let _project_seat = active_seat(
        &fx,
        "change",
        "project",
        Some(fx.project),
        Some(fx.user),
        Some(vacant_root),
    )
    .await;
    approve_grant(&fx, vacant_root).await;

    let benefit_id = benefit(&fx, Some(fx.project), "BEN-VACANT-CHAIN").await;
    let refused = refuse(&fx, "benefits.accountable_seat", json!({"id": benefit_id})).await;
    assert_eq!(refused.status, 409, "{}", refused.detail);
    assert_eq!(refused.code, "position_vacant");
}

/// The issue's default: several chain roots that resolve differently are `422 position_ambiguous`.
#[tokio::test]
async fn several_chain_roots_that_disagree_are_ambiguous() {
    let fx = fixture().await;
    // Two programme seats at the same scope need different parents (the unique index includes
    // the parent), so the second is parented to the first.
    let root_a = active_seat(
        &fx,
        "change",
        "programme",
        Some(fx.programme),
        Some(fx.user),
        None,
    )
    .await;
    let root_b = active_seat(
        &fx,
        "change",
        "programme",
        Some(fx.programme),
        Some(fx.reviewer),
        Some(root_a),
    )
    .await;
    let _project_a = active_seat(
        &fx,
        "change",
        "project",
        Some(fx.project),
        Some(fx.user),
        Some(root_a),
    )
    .await;
    let _project_b = active_seat(
        &fx,
        "change",
        "project",
        Some(fx.project),
        Some(fx.reviewer),
        Some(root_b),
    )
    .await;
    approve_grant(&fx, root_a).await;
    approve_grant(&fx, root_b).await;

    let benefit_id = benefit(&fx, Some(fx.project), "BEN-AMBIGUOUS").await;
    let refused = refuse(&fx, "benefits.accountable_seat", json!({"id": benefit_id})).await;
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "position_ambiguous");
}

/// A unique resolution wins even when several roots are walked.
#[tokio::test]
async fn several_roots_that_agree_resolve_once() {
    let fx = fixture().await;
    // `root` holds the class; `branch` is a second programme seat beneath it.
    let root = active_seat(
        &fx,
        "change",
        "programme",
        Some(fx.programme),
        Some(fx.user),
        None,
    )
    .await;
    let branch = active_seat(
        &fx,
        "change",
        "programme",
        Some(fx.programme),
        Some(fx.user),
        Some(root),
    )
    .await;
    let _project_a = active_seat(
        &fx,
        "change",
        "project",
        Some(fx.project),
        Some(fx.user),
        Some(root),
    )
    .await;
    let _project_b = active_seat(
        &fx,
        "change",
        "project",
        Some(fx.project),
        Some(fx.reviewer),
        Some(branch),
    )
    .await;
    approve_grant(&fx, root).await;

    let benefit_id = benefit(&fx, Some(fx.project), "BEN-UNIQUE").await;
    let out = call(&fx, "benefits.accountable_seat", json!({"id": benefit_id}))
        .await
        .expect("one seat resolves from both roots");
    assert_eq!(out["position_id"], root.to_string(), "{out}");
    assert_eq!(out["via"], "chain", "{out}");
    assert_eq!(out["depth"], 1, "the shallowest route wins: {out}");
}

/// @verify=LIFE.3 — a benefit's BCM/owner is a typed `job_catalogue` principal (free text is
/// refused), and a tranche's baseline is refused until it carries an approval.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_owner_is_typed_and_a_tranche_baseline_is_approved() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    let alice = "dev:alice";
    let reviewer = "dev:reviewer";

    // The BCM/owner is a `job_catalogue` row, never free text.
    let industry: Uuid = sqlx::query_scalar(
        "INSERT INTO industry (tenant_id, key, name) VALUES ($1, 'software', 'Software')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("industry");
    let job: Uuid = sqlx::query_scalar(
        "INSERT INTO job_catalogue (tenant_id, job_key, industry_id, title)
         VALUES ($1, 'bcm', $2, 'Benefit owner') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(industry)
    .fetch_one(&pg.super_pool)
    .await
    .expect("job");

    let (status, body) = running
        .invoke(
            "programmes.create",
            alice,
            json!({"name": "Lifecycle programme"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let programme = body["output"]["id"]
        .as_str()
        .expect("a programme id")
        .to_owned();

    // Free text where a typed principal is required is refused.
    let (status, body) = running
        .invoke(
            "benefits.create",
            alice,
            json!({
                "programme_id": programme,
                "reference": "BEN-FREE",
                "description": "free-text owner",
                "baseline": {"value": 14},
                "target": {"value": 8},
                "measurement_method": "monthly",
                "benefit_owner_job_id": "the BCM",
                "capabilities": ["delivery"],
                "operational_area": "delivery",
            }),
            None,
            None,
            None,
        )
        .await;
    assert!(
        status == 400 || status == 422,
        "a free-text owner is not a typed principal: {status} {body}"
    );

    // The typed principal is accepted and returned as the job's id.
    let (status, body) = running
        .invoke(
            "benefits.create",
            alice,
            json!({
                "programme_id": programme,
                "reference": "BEN-TYPED",
                "description": "typed owner",
                "category": "delivery",
                "objectives": ["deliver the measured improvement"],
                "observable_outcome": "the measured outcome improves",
                "kpis": ["cycle time"],
                "baseline": {"value": 14},
                "target": {"value": 8},
                "measurement_method": "monthly",
                "cost": {"realization": "the existing delivery loop"},
                "capabilities": ["delivery"],
                "preconditions": ["the delivery loop keeps running"],
                "risks": ["the measurement stops"],
                "owner_job_id": job,
                "benefit_owner_job_id": job,
                "operational_area": "delivery",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "a typed BCM owner is accepted: {body}");
    assert_eq!(
        body["output"]["benefit_owner_job_id"],
        json!(job),
        "the owner resolves to the typed principal: {body}"
    );

    // A tranche's baseline must be approved before the tranche can cite it.
    let (status, body) = running
        .invoke(
            "tranches.create",
            alice,
            json!({"programme_id": programme, "number": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let tranche = body["output"]["id"]
        .as_str()
        .expect("a tranche id")
        .to_owned();
    let tranche_version: i64 =
        sqlx::query_scalar("SELECT version FROM programme_tranche WHERE id = $1::uuid")
            .bind(&tranche)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the tranche version");

    let (status, body) = running
        .invoke(
            "programmes.baseline",
            alice,
            json!({"programme_id": programme, "kind": "management"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let baseline = body["output"]["id"]
        .as_str()
        .expect("a baseline id")
        .to_owned();

    let etag = format!("\"{tranche_version}\"");
    let (status, body) = running
        .invoke(
            "tranches.update",
            alice,
            json!({"id": tranche, "baseline_ref": baseline}),
            Some(etag.as_str()),
            None,
            None,
        )
        .await;
    assert!(
        status == 409 || status == 422,
        "an unapproved baseline cannot be cited: {status} {body}"
    );

    // A distinct approver approves the baseline; the same citation now succeeds.
    let (status, body) = running
        .invoke(
            "programmes.baseline_approve",
            reviewer,
            json!({"baseline_id": baseline}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 200,
        "a distinct approver approves the baseline: {body}"
    );

    // A baseline change cites an approved change request, never a bare edit (SPEC §8.3).
    let (status, body) = running
        .invoke(
            "projects.create",
            alice,
            json!({
                "title": "Baseline change project",
                "project_type_code": "delivery",
                "programme_id": programme
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let project = body["output"]["id"]
        .as_str()
        .expect("a project id")
        .to_owned();
    let (status, body) = running
        .invoke(
            "baselines.take",
            alice,
            json!({"project_id": project, "kind": "scope"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let scope_baseline = body["output"]["id"]
        .as_str()
        .expect("a scope baseline")
        .to_owned();
    let change: Uuid = sqlx::query_scalar(
        "INSERT INTO project_register_item
            (tenant_id, project_id, kind, title, impact, baseline_ref, meta)
         VALUES ($1, $2::uuid, 'change', 'Change the tranche baseline', 3, $3::uuid,
                 '{\"impact\": {\"cost\": 3}}'::jsonb)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(&project)
    .bind(&scope_baseline)
    .fetch_one(&pg.super_pool)
    .await
    .expect("change row");
    let approval: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, project_id, gate, kind, required_decisions, meta)
         VALUES ($1, $2::uuid, 'change', 'pm', 1, $3)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(&project)
    .bind(json!({"change_id": change.to_string(), "description": "Approve the change"}))
    .fetch_one(&pg.super_pool)
    .await
    .expect("approval row");
    let (status, body) = running
        .invoke(
            "approvals.decide",
            reviewer,
            json!({"approval_id": approval, "decision": "approve", "note": "the tranche baseline change is approved"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    let (status, body) = running
        .invoke(
            "tranches.update",
            alice,
            json!({"id": tranche, "baseline_ref": baseline, "change_ref": change}),
            Some(etag.as_str()),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "the approved baseline is cited: {body}");
    let cited: Option<Uuid> =
        sqlx::query_scalar("SELECT baseline_ref FROM programme_tranche WHERE id = $1::uuid")
            .bind(&tranche)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the tranche's baseline");
    assert_eq!(
        cited,
        Some(Uuid::parse_str(&baseline).expect("a baseline uuid")),
        "the tranche names the approved baseline"
    );
}
