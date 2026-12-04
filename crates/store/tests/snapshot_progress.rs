//! The snapshot's derived delivery progress (conveyor#1112).
//!
//! One test per issue scenario: the roll-up from the root work packages, the evidence rule for a
//! done lane, the inconsistent parent and the empty level, and the run/test-row exclusions. The
//! fixture is the shared store seed plus a `delivery` card type and the §5.8 spec/evidence the
//! delivery standard stores.
//!
//! `cargo test -p conveyor-store --test snapshot_progress`.

#[path = "support/mod.rs"]
mod support;

use conveyor_domain::TenantId;
use conveyor_store as store;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

/// The two-scenario feature a work package authors; the evidence names each scenario's key
/// (`the-first-part`/`the-second-part` — the name slug), and the fixture carries the `@verify`
/// tags the standard requires.
const FEATURE: &str = r#"Feature: the work package

  @verify=V1
  Scenario: the first part
    Given a work package
    When the first part is executed
    Then the first scenario passes

  @verify=V2
  Scenario: the second part
    Given a work package
    When the second part is executed
    Then the second scenario passes
"#;

/// The two scenarios' DoD **keys**: the domain's `Scenario::key` is the slug of the scenario
/// name, and that key — not the `@verify` tag id — is what evidence and the `card_done` gate
/// reference. The gate and this read model share the one matcher, so the fixture names the key.
const FIRST_KEY: &str = "the-first-part";
const SECOND_KEY: &str = "the-second-part";

fn ready_dor() -> Value {
    json!({
        "independent": {"met": true, "evidence": "no blocked-by link"},
        "negotiable": {"met": true, "evidence": "outcome fixed; approach settled at delivery"},
        "valuable": {"met": true, "evidence": "the story's so-that names the benefit"},
        "estimable": {"met": true, "evidence": "baseline and every file are named"},
        "small": {"met": true, "evidence": "one work package, one run"},
        "testable": {"met": true, "evidence": "every scenario carries @verify"},
    })
}

async fn snapshot(db: &support::TestDb, tenant: TenantId) -> Value {
    let mut tx = store::begin_scoped(&db.owner, tenant).await.expect("scope");
    let data = store::snapshot::snapshot_tx(&mut tx, tenant)
        .await
        .expect("snapshot");
    tx.rollback().await.expect("rollback");
    data.work["progress"].clone()
}

fn entry<'a>(progress: &'a Value, level: &str, id: Uuid) -> &'a Value {
    &progress[level][id.to_string().as_str()]
}

async fn delivery_type(pool: &PgPool, tenant: Uuid) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO card_type (tenant_id, code, label)
         VALUES ($1, 'delivery', 'Delivery') RETURNING id",
    )
    .bind(tenant)
    .fetch_one(pool)
    .await
    .expect("the delivery card type")
}

async fn lane(pool: &PgPool, tenant: Uuid, board: Uuid, kind: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO list (tenant_id, board_id, name, position, kind)
         VALUES ($1, $2, $3, 2048, $4) RETURNING id",
    )
    .bind(tenant)
    .bind(board)
    .bind(format!("Lane {kind}"))
    .bind(kind)
    .fetch_one(pool)
    .await
    .expect("the lane")
}

async fn work_package(
    pool: &PgPool,
    seeded: &support::Seeded,
    delivery: Uuid,
    lane: Uuid,
    parent: Option<Uuid>,
    name: &str,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO card
             (tenant_id, board_id, list_id, card_type_id, parent_card_id, name, position, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, 1024, $7) RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(seeded.board)
    .bind(lane)
    .bind(delivery)
    .bind(parent)
    .bind(name)
    .bind(seeded.user)
    .fetch_one(pool)
    .await
    .expect("the work package card")
}

/// One run row, carrying the §5.8 scenario plan it executes. Since #1099 the plan is not
/// decoration: a run-only evidence citation resolves against `run.scenario_keys`, so a run
/// inserted with none can evidence nothing and its card never counts as done.
///
/// The run **pins the card's current spec version**, as `run_create` does (DG.1): a work
/// package runs its authored spec, and its evidence counts only while that pin is current.
/// The spec must therefore exist before the run; an unpinned run (NULL) can never match.
async fn run_row(
    pool: &PgPool,
    tenant: Uuid,
    project: Uuid,
    card: Uuid,
    status: &str,
    scenario_keys: &[&str],
) -> Uuid {
    let keys: Vec<String> = scenario_keys.iter().map(|key| (*key).to_string()).collect();
    sqlx::query_scalar(
        "INSERT INTO run (tenant_id, card_id, project_id, status, scenario_keys,
                          work_package_spec_version)
         VALUES ($1, $2, $3, $4, $5,
                 (SELECT version FROM work_package_spec WHERE tenant_id = $1 AND card_id = $2))
         RETURNING id",
    )
    .bind(tenant)
    .bind(card)
    .bind(project)
    .bind(status)
    .bind(keys)
    .fetch_one(pool)
    .await
    .expect("the run")
}

async fn spec(pool: &PgPool, tenant: Uuid, card: Uuid) {
    sqlx::query(
        "INSERT INTO work_package_spec
             (tenant_id, card_id, story_persona, story_action, story_benefit, feature, dor)
         VALUES ($1, $2, 'a delivery team', 'the work package to carry its acceptance',
                 'done is judged per scenario', $3, $4)",
    )
    .bind(tenant)
    .bind(card)
    .bind(FEATURE)
    .bind(ready_dor())
    .execute(pool)
    .await
    .expect("the work-package spec");
}

async fn evidence(pool: &PgPool, tenant: Uuid, card: Uuid, run: Uuid, scenarios: &[&str]) {
    let evidence: Vec<Value> = scenarios
        .iter()
        .map(|key| json!({"scenario": key, "run_id": run.to_string()}))
        .collect();
    sqlx::query(
        "INSERT INTO approval (tenant_id, card_id, gate, kind, status, meta)
         VALUES ($1, $2, 'card_done', 'gate', 'approved', $3)",
    )
    .bind(tenant)
    .bind(card)
    .bind(json!({"evidence": evidence}))
    .execute(pool)
    .await
    .expect("the card_done gate");
}

async fn tranche(pool: &PgPool, tenant: Uuid, programme: Uuid) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO programme_tranche (tenant_id, programme_id, number, state)
         VALUES ($1, $2, 0, 'planned') RETURNING id",
    )
    .bind(tenant)
    .bind(programme)
    .fetch_one(pool)
    .await
    .expect("the tranche")
}

async fn second_programme(pool: &PgPool, seeded: &support::Seeded, name: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name, owner_user_id)
         VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(name)
    .bind(seeded.user)
    .fetch_one(pool)
    .await
    .expect("the empty programme")
}

async fn test_row_project(pool: &PgPool, seeded: &support::Seeded, key: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, owner_user_id, meta)
         VALUES ($1, $2, $3, $4, '{\"test_row\": true}'::jsonb) RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(key)
    .bind(format!("Fixture {key}"))
    .bind(seeded.user)
    .fetch_one(pool)
    .await
    .expect("the test-row project")
}

#[tokio::test]
async fn the_progress_rolls_up_from_root_work_packages() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "progress-rollup").await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("non-nil");
    let delivery = delivery_type(&db.super_pool, seeded.tenant).await;
    let done_lane = lane(&db.super_pool, seeded.tenant, seeded.board, "done").await;
    let tranche_id = tranche(&db.super_pool, seeded.tenant, seeded.programme).await;
    sqlx::query(
        "UPDATE project SET meta = COALESCE(meta, '{}'::jsonb) || '{\"tranche\": 0}'::jsonb
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(seeded.project)
    .execute(&db.super_pool)
    .await
    .expect("the project's tranche");

    let mut roots = Vec::new();
    let mut runs = Vec::new();
    for index in 0..3 {
        let lane = if index < 2 { done_lane } else { seeded.list };
        let card = work_package(
            &db.super_pool,
            &seeded,
            delivery,
            lane,
            None,
            &format!("Root work package {index}"),
        )
        .await;
        spec(&db.super_pool, seeded.tenant, card).await;
        let run = run_row(
            &db.super_pool,
            seeded.tenant,
            seeded.project,
            card,
            if index < 2 { "succeeded" } else { "queued" },
            // Every run plans the whole spec: the third root carries the plan with no evidence
            // yet, and this test later completes it by citing that evidence against its run.
            &[FIRST_KEY, SECOND_KEY],
        )
        .await;
        if index < 2 {
            evidence(
                &db.super_pool,
                seeded.tenant,
                card,
                run,
                &[FIRST_KEY, SECOND_KEY],
            )
            .await;
        }
        roots.push(card);
        runs.push(run);
    }

    let progress = snapshot(&db, tenant).await;
    let project = entry(&progress, "project", seeded.project);
    assert_eq!(
        project["done"],
        json!(2),
        "two of the three roots are done: {progress}"
    );
    assert_eq!(
        project["total"],
        json!(3),
        "only the roots are the denominator"
    );
    assert_eq!(project["state"], json!("in_progress"));
    assert_eq!(
        project["specs"],
        json!({"authored": 3, "total": 3}),
        "all three roots carry a spec: {progress}"
    );
    assert_eq!(
        entry(&progress, "programme", seeded.programme)["specs"],
        json!({"authored": 3, "total": 3}),
        "the programme sums the spec measure"
    );
    assert_eq!(
        entry(&progress, "tranche", tranche_id)["specs"],
        json!({"authored": 3, "total": 3}),
        "the tranche sums the spec measure"
    );
    assert_eq!(
        progress["portfolio"]["specs"],
        json!({"authored": 3, "total": 3}),
        "the portfolio sums the spec measure"
    );
    assert_eq!(
        entry(&progress, "card", roots[0])["specs"],
        json!({"authored": 1, "total": 1}),
        "a work package with a spec is authored"
    );
    assert_eq!(
        entry(&progress, "programme", seeded.programme)["done"],
        json!(2),
        "the programme sums its project"
    );
    assert_eq!(
        entry(&progress, "tranche", tranche_id)["done"],
        json!(2),
        "the tranche sums the projects in its number"
    );
    assert_eq!(
        progress["portfolio"]["done"],
        json!(2),
        "the portfolio sums the programme"
    );
    assert_eq!(
        entry(&progress, "card", roots[0])["state"],
        json!("completed"),
        "an evidenced done lane is complete"
    );
    assert_eq!(
        entry(&progress, "card", roots[2])["state"],
        json!("in_progress"),
        "an active lane is in progress"
    );

    // #1112 P2.2: completing the third package moves every ancestor's count in one build — the
    // project, tranche, programme and portfolio all read 3/3 and all say completed. Completion
    // is a succeeded attempt (DG.3): the queued run finishes before its evidence is cited.
    sqlx::query(
        "UPDATE run SET status = 'succeeded', finished_at = now()
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(runs[2])
    .execute(&db.super_pool)
    .await
    .expect("the third root's run completes");
    sqlx::query(
        "UPDATE card SET list_id = $1, list_changed_at = now()
          WHERE tenant_id = $2 AND id = $3",
    )
    .bind(done_lane)
    .bind(seeded.tenant)
    .bind(roots[2])
    .execute(&db.super_pool)
    .await
    .expect("the third root moves to done");
    evidence(
        &db.super_pool,
        seeded.tenant,
        roots[2],
        runs[2],
        &[FIRST_KEY, SECOND_KEY],
    )
    .await;

    let moved = snapshot(&db, tenant).await;
    for (level, id) in [
        ("project", seeded.project),
        ("programme", seeded.programme),
        ("tranche", tranche_id),
    ] {
        let row = entry(&moved, level, id);
        assert_eq!(row["done"], json!(3), "the {level} moves with its leaf");
        assert_eq!(row["total"], json!(3), "the {level} denominator is stable");
        assert_eq!(
            row["state"],
            json!("completed"),
            "a fully evidenced level says completed"
        );
    }
    assert_eq!(
        moved["portfolio"]["done"],
        json!(3),
        "the portfolio sums the completed programme"
    );
    assert_eq!(moved["portfolio"]["state"], json!("completed"));
}

#[tokio::test]
async fn a_done_lane_without_its_evidence_is_not_counted() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "progress-unproven").await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("non-nil");
    let delivery = delivery_type(&db.super_pool, seeded.tenant).await;
    let done_lane = lane(&db.super_pool, seeded.tenant, seeded.board, "done").await;
    let card = work_package(
        &db.super_pool,
        &seeded,
        delivery,
        done_lane,
        None,
        "Unproven",
    )
    .await;
    spec(&db.super_pool, seeded.tenant, card).await;
    let run = run_row(
        &db.super_pool,
        seeded.tenant,
        seeded.project,
        card,
        "succeeded",
        &[FIRST_KEY, SECOND_KEY],
    )
    .await;
    evidence(&db.super_pool, seeded.tenant, card, run, &[FIRST_KEY]).await;

    let progress = snapshot(&db, tenant).await;
    let card_entry = entry(&progress, "card", card);
    assert_eq!(
        card_entry["done"],
        json!(0),
        "one of the two scenarios is unevidenced"
    );
    assert_eq!(card_entry["state"], json!("in_progress"));
    assert_eq!(
        card_entry["specs"],
        json!({"authored": 1, "total": 1}),
        "a work package with a spec is authored even while its DoD is open"
    );
    assert_eq!(card_entry["unproven"], json!(1));
    let project = entry(&progress, "project", seeded.project);
    assert_eq!(project["done"], json!(0), "the done lane is not counted");
    assert_eq!(project["unproven"], json!(1));
}

#[tokio::test]
async fn an_inconsistent_parent_and_an_empty_level_are_named() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "progress-inconsistent").await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("non-nil");
    let delivery = delivery_type(&db.super_pool, seeded.tenant).await;
    let done_lane = lane(&db.super_pool, seeded.tenant, seeded.board, "done").await;
    let parent = work_package(&db.super_pool, &seeded, delivery, done_lane, None, "Parent").await;
    let _child = work_package(
        &db.super_pool,
        &seeded,
        delivery,
        seeded.list,
        Some(parent),
        "Child",
    )
    .await;
    let empty = second_programme(&db.super_pool, &seeded, "No projects").await;

    let progress = snapshot(&db, tenant).await;
    let parent_entry = entry(&progress, "card", parent);
    assert_eq!(parent_entry["inconsistent"], json!(1));
    assert_eq!(parent_entry["state"], json!("in_progress"));
    let project = entry(&progress, "project", seeded.project);
    assert_eq!(
        project["total"],
        json!(1),
        "the parent is the root; the child is not"
    );
    assert_eq!(project["done"], json!(0));
    assert_eq!(project["inconsistent"], json!(1));
    assert_eq!(
        project["specs"],
        json!({"authored": 0, "total": 2}),
        "the parent and the child are both work packages with no spec"
    );
    assert_eq!(
        parent_entry["specs"],
        json!({"authored": 0, "total": 1}),
        "a work package with no spec is not authored"
    );
    let empty_entry = entry(&progress, "programme", empty);
    assert_eq!(empty_entry["state"], json!("empty"));
    assert_eq!(empty_entry["done"], json!(0));
    assert_eq!(empty_entry["total"], json!(0));
}

#[tokio::test]
async fn execution_is_counted_and_the_test_project_is_excluded() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "progress-runs").await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("non-nil");
    let delivery = delivery_type(&db.super_pool, seeded.tenant).await;
    let card = work_package(&db.super_pool, &seeded, delivery, seeded.list, None, "Runs").await;
    for status in ["succeeded", "succeeded", "failed"] {
        run_row(
            &db.super_pool,
            seeded.tenant,
            seeded.project,
            card,
            status,
            &[],
        )
        .await;
    }
    let fixture = test_row_project(
        &db.super_pool,
        &seeded,
        "AAA UI proof #285 2026-11-19T07:36 1795073796184",
    )
    .await;

    let progress = snapshot(&db, tenant).await;
    let card_entry = entry(&progress, "card", card);
    assert_eq!(card_entry["execution"]["succeeded"], json!(2));
    assert_eq!(card_entry["execution"]["failed"], json!(1));
    assert_eq!(
        card_entry["done"],
        json!(0),
        "a succeeded run closes nothing"
    );
    assert_eq!(
        card_entry["specs"],
        json!({"authored": 0, "total": 1}),
        "a work package with no spec is not authored"
    );
    assert_eq!(
        entry(&progress, "project", seeded.project)["execution"]["succeeded"],
        json!(2)
    );
    assert!(
        progress["project"]
            .get(fixture.to_string().as_str())
            .is_none(),
        "the test-row project is not a portfolio row"
    );

    let again = snapshot(&db, tenant).await;
    assert_eq!(
        progress, again,
        "two builds of the same tenant are identical"
    );
}
