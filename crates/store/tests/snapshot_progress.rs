//! The snapshot's derived delivery progress (conveyor#1112).
//!
//! One test per issue scenario: the roll-up from the root work packages, the evidence rule for a
//! done lane, the inconsistent parent and the empty level, and the run/test-row exclusions. The
//! fixture is the shared store seed plus a `delivery` card type and the §5.8 spec/evidence the
//! delivery standard stores.
//!
//! `cargo test -p conveyor-store --test snapshot_progress`.

use crate::support;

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
/// The run **pins the card's current spec version**, as `run_create` does: a work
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
    // is a succeeded attempt: the queued run finishes before its evidence is cited.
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

// ── INFLIGHTREADS fixtures (issue #4641) ──────────────────────────────────────────────────

use conveyor_domain::compare::{canonical_json, content_hash};
use conveyor_domain::work_package_spec::spec_sha256;
use conveyor_store::proof::{LinkGrade, NewProof, ProofTrust, certificate_digest};

/// The fixed UUID for fixture row `n` (a valid v4-shaped UUID with a stable suffix).
fn fixed(n: u16) -> Uuid {
    Uuid::parse_str(&format!("00000000-0000-4000-8000-{n:012x}")).expect("a fixed uuid")
}

fn uuid_sql(n: u16) -> String {
    format!("'{}'", fixed(n))
}

fn text_sql(text: &str) -> String {
    format!("'{}'", text.replace('\'', "''"))
}

fn uuid_array_sql(keys: &[&str]) -> String {
    let rendered: Vec<String> = keys.iter().map(|key| text_sql(key)).collect();
    format!("ARRAY[{}]::text[]", rendered.join(", "))
}

const TENANT: u16 = 0x0001;
const PORTFOLIO: u16 = 0x0002;
const USER: u16 = 0x0003;
const PROGRAMME: u16 = 0x0010;
const PROGRAMME_EMPTY: u16 = 0x0011;
const TRANCHE: u16 = 0x0012;
const TRANCHE_EMPTY: u16 = 0x0013;
const PROJECT: u16 = 0x0020;
const PROJECT_FEATURE_ONLY: u16 = 0x0021;
const PROJECT_STANDALONE: u16 = 0x0022;
const PROJECT_EMPTY: u16 = 0x0023;
const BOARD: u16 = 0x0030;
const BOARD_FEATURE_ONLY: u16 = 0x0031;
const BOARD_STANDALONE: u16 = 0x0032;
const BOARD_EMPTY: u16 = 0x0033;
const LIST_ACTIVE: u16 = 0x0040;
const LIST_DONE: u16 = 0x0041;
const LIST_FEATURE_ONLY: u16 = 0x0042;
const LIST_STANDALONE: u16 = 0x0043;
const LIST_EMPTY: u16 = 0x0044;
const TYPE_DELIVERY: u16 = 0x0050;
const TYPE_FEATURE: u16 = 0x0051;

const CARD_COMPLETE: u16 = 0x0101;
const CARD_UNPROVEN_STALE: u16 = 0x0102;
const CARD_PROOF_VALID: u16 = 0x0103;
const CARD_PROOF_INVALID: u16 = 0x0104;
const CARD_INVALID_SPEC: u16 = 0x0105;
const CARD_MISSING_SPEC: u16 = 0x0106;
const CARD_INCONSISTENT_PARENT: u16 = 0x0107;
const CARD_INCONSISTENT_CHILD: u16 = 0x0108;
const CARD_NON_WORK_PACKAGE: u16 = 0x0109;
const CARD_WBS_WORK_PACKAGE: u16 = 0x010a;
const CARD_FEATURE_ONLY: u16 = 0x010b;
const CARD_STANDALONE: u16 = 0x010c;

const SPEC_COMPLETE: u16 = 0x0201;
const SPEC_STALE: u16 = 0x0202;
const SPEC_PROOF: u16 = 0x0203;
const SPEC_PROOF_INVALID: u16 = 0x0204;
const SPEC_INVALID: u16 = 0x0205;
const SPEC_WBS: u16 = 0x0206;

const RUN_COMPLETE: u16 = 0x0301;
const RUN_FOREIGN_OWNER: u16 = 0x0302;
const RUN_STALE: u16 = 0x0303;
const RUN_UNFINISHED: u16 = 0x0304;
const STEP_COMPLETE: u16 = 0x0401;
const STEP_FOREIGN_OWNER: u16 = 0x0402;
const GATE_OLD: u16 = 0x0501;
const GATE_NEW: u16 = 0x0502;
const GATE_PENDING: u16 = 0x0503;
const GATE_STALE_CARD: u16 = 0x0504;
const GATE_PROOF_CARD: u16 = 0x0505;
const GATE_INVALID_PROOF_CARD: u16 = 0x0506;
const WBS_NODE: u16 = 0x0601;
const PROOF_VALID: u16 = 0x0701;
const PROOF_TRACED: u16 = 0x0702;
const PROOF_DIGEST: u16 = 0x0703;
const UNKNOWN_RUN: u16 = 0x0901;

const FEATURE_STALE: &str = "Feature: the stale work package\n\n  @verify=SV\n  Scenario: only scenario\n    Given a card\n    When checked\n    Then it counts\n";
const SCENARIO_ONLY: &str = "only-scenario";

const FEATURE_PROOF: &str = "Feature: the proof work package\n\n  @verify=PF\n  Scenario: proof first\n    Given a card\n    When checked\n    Then it is proven\n\n  @verify=US\n  Scenario: unfinished second\n    Given a card\n    When it runs\n    Then it finishes\n";
const SCENARIO_PROOF_FIRST: &str = "proof-first";
const SCENARIO_UNFINISHED_SECOND: &str = "unfinished-second";

const FEATURE_WBS: &str = "Feature: the wbs work package\n\n  @verify=WV\n  Scenario: wbs only\n    Given a card\n    When checked\n    Then it counts\n";

const FEATURE_INVALID: &str = "Feature: the invalid spec\n\n  Scenario: no verify tag\n    Given a card\n    When checked\n    Then it fails validation\n";

fn fixture_card(
    id: u16,
    board: u16,
    list: u16,
    card_type: u16,
    parent: Option<u16>,
    name: &str,
) -> String {
    let parent = match parent {
        Some(parent) => uuid_sql(parent),
        None => "NULL".to_owned(),
    };
    format!(
        "INSERT INTO card (id, tenant_id, board_id, list_id, card_type_id, parent_card_id, name, position, created_by) \
         VALUES ({}, {}, {}, {}, {}, {}, {}, 1024, {});\n",
        uuid_sql(id),
        uuid_sql(TENANT),
        uuid_sql(board),
        uuid_sql(list),
        uuid_sql(card_type),
        parent,
        text_sql(name),
        uuid_sql(USER),
    )
}

fn fixture_spec(id: u16, card: u16, feature: &str, version: i64) -> String {
    format!(
        "INSERT INTO work_package_spec (id, tenant_id, card_id, story_persona, story_action, \
         story_benefit, feature, dor, version) VALUES ({}, {}, {}, 'a delivery team', \
         'the work package to carry its acceptance', 'done is judged per scenario', {}, {}::jsonb, {});\n",
        uuid_sql(id),
        uuid_sql(TENANT),
        uuid_sql(card),
        text_sql(feature),
        text_sql(&ready_dor().to_string()),
        version,
    )
}

fn fixture_run(id: u16, card: u16, status: &str, scenario_keys: &[&str], version: i64) -> String {
    format!(
        "INSERT INTO run (id, tenant_id, card_id, project_id, status, scenario_keys, \
         work_package_spec_version) VALUES ({}, {}, {}, {}, {}, {}, {});\n",
        uuid_sql(id),
        uuid_sql(TENANT),
        uuid_sql(card),
        uuid_sql(PROJECT),
        text_sql(status),
        uuid_array_sql(scenario_keys),
        version,
    )
}

fn fixture_step(id: u16, run: u16, status: &str, scenario_keys: &[&str]) -> String {
    format!(
        "INSERT INTO run_step (id, tenant_id, run_id, position, attempt, action, status, scenario_keys) \
         VALUES ({}, {}, {}, 1, 1, 'test', {}, {});\n",
        uuid_sql(id),
        uuid_sql(TENANT),
        uuid_sql(run),
        text_sql(status),
        uuid_array_sql(scenario_keys),
    )
}

fn fixture_gate(id: u16, card: u16, status: &str, created_at: &str, evidence: Value) -> String {
    let meta = json!({"evidence": evidence});
    format!(
        "INSERT INTO approval (id, tenant_id, card_id, gate, kind, status, meta, created_at) \
         VALUES ({}, {}, {}, 'card_done', 'gate', {}, {}::jsonb, {}::timestamptz);\n",
        uuid_sql(id),
        uuid_sql(TENANT),
        uuid_sql(card),
        text_sql(status),
        text_sql(&meta.to_string()),
        text_sql(created_at),
    )
}

#[allow(clippy::too_many_arguments)]
fn fixture_proof(
    id: u16,
    card: u16,
    pinned: &str,
    scenario_key: &str,
    proven: bool,
    link_grade: LinkGrade,
    digest_override: Option<&str>,
    idempotency_key: &str,
) -> String {
    let facts = json!({
        "kind": "scenario_contract",
        "spec_sha256": pinned,
        "scenarios": [{"key": scenario_key}],
    });
    let facts_canonical = canonical_json(&facts);
    let facts_sha256 = content_hash(&Value::String(facts_canonical.clone()));
    let lean_source = "theorem t : True := by decide";
    let new = NewProof {
        subject_type: "card".to_owned(),
        subject_id: fixed(card),
        spec_name: "the work package".to_owned(),
        spec_sha256: pinned.to_owned(),
        facts_canonical: facts_canonical.clone(),
        facts_sha256: facts_sha256.clone(),
        lean_source: lean_source.to_owned(),
        theorem: "t".to_owned(),
        trust: ProofTrust::Kernel,
        proven,
        computation_time_ms: None,
        prover_identity: json!({"toolchain": "test"}),
        invocation_id: None,
        idempotency_key: idempotency_key.to_owned(),
        link_grade,
        link: json!({}),
    };
    let digest = digest_override
        .map(str::to_owned)
        .unwrap_or_else(|| certificate_digest(&new));
    let verdict = if proven { "proven" } else { "unproven" };
    format!(
        "INSERT INTO proof (id, tenant_id, subject_type, subject_id, spec_name, spec_sha256, \
         facts_canonical, facts_sha256, lean_source, theorem, trust, verdict, prover_identity, \
         idempotency_key, link_grade, link, certificate_sha256) VALUES ({}, {}, 'card', {}, \
         'the work package', {}, {}, {}, {}, 't', 'kernel', {}, {}::jsonb, {}, {}, '{{}}'::jsonb, {});\n",
        uuid_sql(id),
        uuid_sql(TENANT),
        uuid_sql(card),
        text_sql(pinned),
        text_sql(&facts_canonical),
        text_sql(&facts_sha256),
        text_sql(lean_source),
        text_sql(verdict),
        text_sql(&json!({"toolchain": "test"}).to_string()),
        text_sql(idempotency_key),
        text_sql(link_grade.as_str()),
        text_sql(&digest),
    )
}

struct BaselineFixture {
    tenant: TenantId,
    #[allow(dead_code)]
    tenant_id: Uuid,
    #[allow(dead_code)]
    programme: Uuid,
    #[allow(dead_code)]
    programme_empty: Uuid,
    #[allow(dead_code)]
    tranche: Uuid,
    #[allow(dead_code)]
    tranche_empty: Uuid,
    #[allow(dead_code)]
    project: Uuid,
    #[allow(dead_code)]
    project_feature_only: Uuid,
    #[allow(dead_code)]
    project_standalone: Uuid,
    #[allow(dead_code)]
    project_empty: Uuid,
    #[allow(dead_code)]
    card_complete: Uuid,
    #[allow(dead_code)]
    card_unproven_stale: Uuid,
    #[allow(dead_code)]
    card_proof_valid: Uuid,
    #[allow(dead_code)]
    card_proof_invalid: Uuid,
    #[allow(dead_code)]
    card_invalid_spec: Uuid,
    #[allow(dead_code)]
    card_missing_spec: Uuid,
    #[allow(dead_code)]
    card_inconsistent_parent: Uuid,
    #[allow(dead_code)]
    card_inconsistent_child: Uuid,
    #[allow(dead_code)]
    card_non_work_package: Uuid,
    #[allow(dead_code)]
    card_wbs_work_package: Uuid,
    #[allow(dead_code)]
    card_feature_only: Uuid,
    #[allow(dead_code)]
    card_standalone: Uuid,
}

/// Insert the fixed-id baseline fixture for INFLIGHTREADS.3.
async fn insert_baseline_fixture(pool: &PgPool) -> BaselineFixture {
    let story_persona = "a delivery team";
    let story_action = "the work package to carry its acceptance";
    let story_benefit = "done is judged per scenario";
    let dor = ready_dor();
    let pinned_proof = spec_sha256(
        story_persona,
        story_action,
        story_benefit,
        FEATURE_PROOF,
        &dor,
    );
    let pinned_stale = spec_sha256(
        story_persona,
        story_action,
        story_benefit,
        FEATURE_STALE,
        &dor,
    );

    let mut sql = String::new();
    sql.push_str(&format!(
        "INSERT INTO tenant (id, slug, name) VALUES ({}, 'inflightreads-baseline', 'Inflightreads baseline');\n",
        uuid_sql(TENANT)
    ));
    sql.push_str(&format!(
        "INSERT INTO app_user (id, display_name) VALUES ({}, 'inflightreads fixture user');\n",
        uuid_sql(USER)
    ));
    sql.push_str(&format!(
        "INSERT INTO portfolio (id, tenant_id, key, name, owner_user_id) VALUES ({}, {}, 'default', 'Default portfolio', {});\n",
        uuid_sql(PORTFOLIO),
        uuid_sql(TENANT),
        uuid_sql(USER)
    ));
    sql.push_str(&format!(
        "INSERT INTO card_type (id, tenant_id, code, label) VALUES ({}, {}, 'delivery', 'Delivery'), ({}, {}, 'feature', 'Feature');\n",
        uuid_sql(TYPE_DELIVERY), uuid_sql(TENANT), uuid_sql(TYPE_FEATURE), uuid_sql(TENANT)
    ));
    sql.push_str(&format!(
        "INSERT INTO programme (id, tenant_id, name, status, owner_user_id, portfolio_id) VALUES ({}, {}, 'Programme main', 'active', {}, {}), ({}, {}, 'Programme empty', 'active', {}, {});\n",
        uuid_sql(PROGRAMME), uuid_sql(TENANT), uuid_sql(USER), uuid_sql(PORTFOLIO),
        uuid_sql(PROGRAMME_EMPTY), uuid_sql(TENANT), uuid_sql(USER), uuid_sql(PORTFOLIO)
    ));
    sql.push_str(&format!(
        "INSERT INTO programme_tranche (id, tenant_id, programme_id, number, state) VALUES ({}, {}, {}, 1, 'planned'), ({}, {}, {}, 0, 'planned');\n",
        uuid_sql(TRANCHE), uuid_sql(TENANT), uuid_sql(PROGRAMME),
        uuid_sql(TRANCHE_EMPTY), uuid_sql(TENANT), uuid_sql(PROGRAMME_EMPTY)
    ));
    sql.push_str(&format!(
        "INSERT INTO project (id, tenant_id, key, name, status, programme_id, portfolio_id, owner_user_id, meta) VALUES \
         ({}, {}, 'PRJ-A', 'Project main', 'active', {}, {}, {}, '{{\"tranche\": 1}}'::jsonb), \
         ({}, {}, 'PRJ-B', 'Project features only', 'active', {}, {}, {}, '{{\"tranche\": 1}}'::jsonb), \
         ({}, {}, 'PRJ-C', 'Project standalone', 'active', NULL, {}, {}, '{{}}'::jsonb), \
         ({}, {}, 'PRJ-D', 'Project empty', 'active', {}, {}, {}, '{{\"tranche\": 1}}'::jsonb);\n",
        uuid_sql(PROJECT), uuid_sql(TENANT), uuid_sql(PROGRAMME), uuid_sql(PORTFOLIO), uuid_sql(USER),
        uuid_sql(PROJECT_FEATURE_ONLY), uuid_sql(TENANT), uuid_sql(PROGRAMME), uuid_sql(PORTFOLIO), uuid_sql(USER),
        uuid_sql(PROJECT_STANDALONE), uuid_sql(TENANT), uuid_sql(PORTFOLIO), uuid_sql(USER),
        uuid_sql(PROJECT_EMPTY), uuid_sql(TENANT), uuid_sql(PROGRAMME), uuid_sql(PORTFOLIO), uuid_sql(USER)
    ));
    sql.push_str(&format!(
        "INSERT INTO board (id, tenant_id, project_id, name, position) VALUES \
         ({}, {}, {}, 'Board main', 0), ({}, {}, {}, 'Board features', 0), ({}, {}, {}, 'Board standalone', 0), ({}, {}, {}, 'Board empty', 0);\n",
        uuid_sql(BOARD), uuid_sql(TENANT), uuid_sql(PROJECT),
        uuid_sql(BOARD_FEATURE_ONLY), uuid_sql(TENANT), uuid_sql(PROJECT_FEATURE_ONLY),
        uuid_sql(BOARD_STANDALONE), uuid_sql(TENANT), uuid_sql(PROJECT_STANDALONE),
        uuid_sql(BOARD_EMPTY), uuid_sql(TENANT), uuid_sql(PROJECT_EMPTY)
    ));
    sql.push_str(&format!(
        "INSERT INTO list (id, tenant_id, board_id, name, position, kind) VALUES \
         ({}, {}, {}, 'Active', 1024, 'active'), ({}, {}, {}, 'Done', 2048, 'done'), \
         ({}, {}, {}, 'Active', 1024, 'active'), ({}, {}, {}, 'Active', 1024, 'active'), \
         ({}, {}, {}, 'Active', 1024, 'active');\n",
        uuid_sql(LIST_ACTIVE),
        uuid_sql(TENANT),
        uuid_sql(BOARD),
        uuid_sql(LIST_DONE),
        uuid_sql(TENANT),
        uuid_sql(BOARD),
        uuid_sql(LIST_FEATURE_ONLY),
        uuid_sql(TENANT),
        uuid_sql(BOARD_FEATURE_ONLY),
        uuid_sql(LIST_STANDALONE),
        uuid_sql(TENANT),
        uuid_sql(BOARD_STANDALONE),
        uuid_sql(LIST_EMPTY),
        uuid_sql(TENANT),
        uuid_sql(BOARD_EMPTY)
    ));

    sql.push_str(&fixture_card(
        CARD_COMPLETE,
        BOARD,
        LIST_DONE,
        TYPE_DELIVERY,
        None,
        "Complete",
    ));
    sql.push_str(&fixture_card(
        CARD_UNPROVEN_STALE,
        BOARD,
        LIST_DONE,
        TYPE_DELIVERY,
        None,
        "Unproven stale",
    ));
    sql.push_str(&fixture_card(
        CARD_PROOF_VALID,
        BOARD,
        LIST_ACTIVE,
        TYPE_DELIVERY,
        None,
        "Proof valid",
    ));
    sql.push_str(&fixture_card(
        CARD_PROOF_INVALID,
        BOARD,
        LIST_DONE,
        TYPE_DELIVERY,
        None,
        "Proof invalid",
    ));
    sql.push_str(&fixture_card(
        CARD_INVALID_SPEC,
        BOARD,
        LIST_ACTIVE,
        TYPE_DELIVERY,
        None,
        "Invalid spec",
    ));
    sql.push_str(&fixture_card(
        CARD_MISSING_SPEC,
        BOARD,
        LIST_ACTIVE,
        TYPE_DELIVERY,
        None,
        "Missing spec",
    ));
    sql.push_str(&fixture_card(
        CARD_INCONSISTENT_PARENT,
        BOARD,
        LIST_DONE,
        TYPE_DELIVERY,
        None,
        "Inconsistent parent",
    ));
    sql.push_str(&fixture_card(
        CARD_INCONSISTENT_CHILD,
        BOARD,
        LIST_ACTIVE,
        TYPE_DELIVERY,
        Some(CARD_INCONSISTENT_PARENT),
        "Inconsistent child",
    ));
    sql.push_str(&fixture_card(
        CARD_NON_WORK_PACKAGE,
        BOARD,
        LIST_ACTIVE,
        TYPE_FEATURE,
        None,
        "Not a work package",
    ));
    sql.push_str(&fixture_card(
        CARD_WBS_WORK_PACKAGE,
        BOARD,
        LIST_ACTIVE,
        TYPE_FEATURE,
        None,
        "WBS work package",
    ));
    sql.push_str(&fixture_card(
        CARD_FEATURE_ONLY,
        BOARD_FEATURE_ONLY,
        LIST_FEATURE_ONLY,
        TYPE_FEATURE,
        None,
        "Feature only",
    ));
    sql.push_str(&fixture_card(
        CARD_STANDALONE,
        BOARD_STANDALONE,
        LIST_STANDALONE,
        TYPE_DELIVERY,
        None,
        "Standalone",
    ));

    sql.push_str(&fixture_spec(SPEC_COMPLETE, CARD_COMPLETE, FEATURE, 1));
    sql.push_str(&fixture_spec(
        SPEC_STALE,
        CARD_UNPROVEN_STALE,
        FEATURE_STALE,
        2,
    ));
    sql.push_str(&fixture_spec(
        SPEC_PROOF,
        CARD_PROOF_VALID,
        FEATURE_PROOF,
        1,
    ));
    sql.push_str(&fixture_spec(
        SPEC_PROOF_INVALID,
        CARD_PROOF_INVALID,
        FEATURE_STALE,
        1,
    ));
    sql.push_str(&fixture_spec(
        SPEC_INVALID,
        CARD_INVALID_SPEC,
        FEATURE_INVALID,
        1,
    ));
    sql.push_str(&fixture_spec(
        SPEC_WBS,
        CARD_WBS_WORK_PACKAGE,
        FEATURE_WBS,
        1,
    ));

    sql.push_str(&fixture_run(
        RUN_COMPLETE,
        CARD_COMPLETE,
        "succeeded",
        &[FIRST_KEY, SECOND_KEY],
        1,
    ));
    sql.push_str(&fixture_run(
        RUN_FOREIGN_OWNER,
        CARD_COMPLETE,
        "succeeded",
        &[SCENARIO_ONLY],
        1,
    ));
    sql.push_str(&fixture_run(
        RUN_STALE,
        CARD_UNPROVEN_STALE,
        "succeeded",
        &[SCENARIO_ONLY],
        1,
    ));
    sql.push_str(&fixture_run(
        RUN_UNFINISHED,
        CARD_PROOF_VALID,
        "running",
        &[SCENARIO_UNFINISHED_SECOND],
        1,
    ));

    sql.push_str(&fixture_step(
        STEP_COMPLETE,
        RUN_COMPLETE,
        "succeeded",
        &[FIRST_KEY, SECOND_KEY],
    ));
    sql.push_str(&fixture_step(
        STEP_FOREIGN_OWNER,
        RUN_FOREIGN_OWNER,
        "succeeded",
        &[SCENARIO_ONLY],
    ));

    sql.push_str(&fixture_gate(
        GATE_OLD,
        CARD_COMPLETE,
        "approved",
        "2020-01-01T00:00:00Z",
        json!([]),
    ));
    sql.push_str(&fixture_gate(
        GATE_NEW,
        CARD_COMPLETE,
        "approved",
        "2021-01-01T00:00:00Z",
        json!([
            {"scenario": FIRST_KEY, "step_id": fixed(STEP_COMPLETE).to_string()},
            {"scenario": "V2", "run_id": fixed(RUN_COMPLETE).to_string()},
        ]),
    ));
    sql.push_str(&fixture_gate(
        GATE_PENDING,
        CARD_COMPLETE,
        "pending",
        "2022-01-01T00:00:00Z",
        json!([]),
    ));
    sql.push_str(&fixture_gate(
        GATE_STALE_CARD,
        CARD_UNPROVEN_STALE,
        "approved",
        "2021-01-01T00:00:00Z",
        json!([
            {"scenario": SCENARIO_ONLY, "run_id": fixed(RUN_FOREIGN_OWNER).to_string()},
            {"scenario": SCENARIO_ONLY, "run_id": fixed(RUN_STALE).to_string()},
            {"scenario": SCENARIO_ONLY, "step_id": fixed(STEP_FOREIGN_OWNER).to_string()},
        ]),
    ));
    sql.push_str(&fixture_gate(
        GATE_PROOF_CARD,
        CARD_PROOF_VALID,
        "approved",
        "2021-01-01T00:00:00Z",
        json!([
            {"scenario": "PF", "proof_id": fixed(PROOF_VALID).to_string()},
            {"scenario": SCENARIO_UNFINISHED_SECOND, "run_id": fixed(RUN_UNFINISHED).to_string()},
            {"scenario": SCENARIO_UNFINISHED_SECOND, "run_id": fixed(UNKNOWN_RUN).to_string()},
            {"scenario": SCENARIO_UNFINISHED_SECOND, "proof_id": fixed(PROOF_VALID).to_string(), "run_id": fixed(RUN_COMPLETE).to_string()},
            {"scenario": SCENARIO_UNFINISHED_SECOND, "run_id": 42},
        ]),
    ));
    sql.push_str(&fixture_gate(
        GATE_INVALID_PROOF_CARD,
        CARD_PROOF_INVALID,
        "approved",
        "2021-01-01T00:00:00Z",
        json!([
            {"scenario": SCENARIO_ONLY, "proof_id": fixed(PROOF_TRACED).to_string()},
            {"scenario": SCENARIO_ONLY, "proof_id": fixed(PROOF_DIGEST).to_string()},
        ]),
    ));

    sql.push_str(&format!(
        "INSERT INTO wbs_node (id, tenant_id, project_id, kind, title, card_id) VALUES ({}, {}, {}, 'work_package', 'WBS work package', {});\n",
        uuid_sql(WBS_NODE),
        uuid_sql(TENANT),
        uuid_sql(PROJECT),
        uuid_sql(CARD_WBS_WORK_PACKAGE)
    ));

    sql.push_str(&fixture_proof(
        PROOF_VALID,
        CARD_PROOF_VALID,
        &pinned_proof,
        SCENARIO_PROOF_FIRST,
        true,
        LinkGrade::Assumed,
        None,
        "proof-valid",
    ));
    sql.push_str(&fixture_proof(
        PROOF_TRACED,
        CARD_PROOF_INVALID,
        &pinned_stale,
        SCENARIO_ONLY,
        true,
        LinkGrade::Traced,
        None,
        "proof-traced",
    ));
    sql.push_str(&fixture_proof(
        PROOF_DIGEST,
        CARD_PROOF_INVALID,
        &pinned_stale,
        SCENARIO_ONLY,
        true,
        LinkGrade::Assumed,
        Some(&"0".repeat(64)),
        "proof-digest",
    ));

    sqlx::raw_sql(sqlx::AssertSqlSafe(sql))
        .execute(pool)
        .await
        .expect("insert the INFLIGHTREADS baseline fixture");

    BaselineFixture {
        tenant: TenantId::from_uuid(fixed(TENANT)).expect("non-nil tenant"),
        tenant_id: fixed(TENANT),
        programme: fixed(PROGRAMME),
        programme_empty: fixed(PROGRAMME_EMPTY),
        tranche: fixed(TRANCHE),
        tranche_empty: fixed(TRANCHE_EMPTY),
        project: fixed(PROJECT),
        project_feature_only: fixed(PROJECT_FEATURE_ONLY),
        project_standalone: fixed(PROJECT_STANDALONE),
        project_empty: fixed(PROJECT_EMPTY),
        card_complete: fixed(CARD_COMPLETE),
        card_unproven_stale: fixed(CARD_UNPROVEN_STALE),
        card_proof_valid: fixed(CARD_PROOF_VALID),
        card_proof_invalid: fixed(CARD_PROOF_INVALID),
        card_invalid_spec: fixed(CARD_INVALID_SPEC),
        card_missing_spec: fixed(CARD_MISSING_SPEC),
        card_inconsistent_parent: fixed(CARD_INCONSISTENT_PARENT),
        card_inconsistent_child: fixed(CARD_INCONSISTENT_CHILD),
        card_non_work_package: fixed(CARD_NON_WORK_PACKAGE),
        card_wbs_work_package: fixed(CARD_WBS_WORK_PACKAGE),
        card_feature_only: fixed(CARD_FEATURE_ONLY),
        card_standalone: fixed(CARD_STANDALONE),
    }
}

/// @verify=INFLIGHTREADS.3 — the action's and snapshot's progress documents are byte-identical
/// to the documents recorded from baseline main (`8d5494d8dd`).
#[tokio::test]
async fn the_progress_documents_equal_the_recorded_baseline() {
    let db = support::TestDb::fresh().await;
    let fx = insert_baseline_fixture(&db.super_pool).await;
    let mut tx = store::begin_scoped(&db.runtime, fx.tenant)
        .await
        .expect("scope the action read");
    let action = store::progress::work_progress_tenant_tx(&mut tx, fx.tenant)
        .await
        .expect("the action progress document");
    tx.rollback().await.expect("rollback the action read");
    let mut tx = store::begin_scoped(&db.owner, fx.tenant)
        .await
        .expect("scope the snapshot read");
    let snapshot = store::snapshot::snapshot_tx(&mut tx, fx.tenant)
        .await
        .expect("the snapshot")
        .work["progress"]
        .clone();
    tx.rollback().await.expect("rollback the snapshot read");

    // The fixture exercised every evidence rule the recorded document carries.
    assert_eq!(
        entry(&action, "card", fx.card_complete)["scenarios"],
        json!({"evidenced": 2, "total": 2})
    );
    assert_eq!(
        entry(&action, "card", fx.card_complete)["state"],
        json!("completed")
    );
    assert_eq!(
        entry(&action, "card", fx.card_unproven_stale)["scenarios"],
        json!({"evidenced": 0, "total": 1})
    );
    assert_eq!(
        entry(&action, "card", fx.card_unproven_stale)["unproven"],
        json!(1)
    );
    assert_eq!(
        entry(&action, "card", fx.card_proof_valid)["scenarios"],
        json!({"evidenced": 1, "total": 2})
    );
    assert_eq!(
        entry(&action, "card", fx.card_proof_invalid)["unproven"],
        json!(1)
    );
    assert_eq!(
        entry(&action, "card", fx.card_invalid_spec)["specs"],
        json!({"authored": 0, "total": 1})
    );
    assert_eq!(
        entry(&action, "card", fx.card_missing_spec)["specs"],
        json!({"authored": 0, "total": 1})
    );
    assert_eq!(
        entry(&action, "card", fx.card_inconsistent_parent)["inconsistent"],
        json!(1)
    );
    assert_eq!(
        entry(&action, "card", fx.card_wbs_work_package)["specs"],
        json!({"authored": 1, "total": 1})
    );
    assert_eq!(
        entry(&action, "project", fx.project_empty)["state"],
        json!("empty")
    );
    assert_eq!(
        entry(&action, "programme", fx.programme_empty)["state"],
        json!("empty")
    );

    let expected_action = include_str!("fixtures/inflightreads_action_baseline.json").trim_end();
    let expected_snapshot =
        include_str!("fixtures/inflightreads_snapshot_baseline.json").trim_end();
    assert_eq!(
        serde_json::to_string(&action).expect("serialize the action document"),
        expected_action,
        "the action progress document is byte-identical to the baseline"
    );
    assert_eq!(
        serde_json::to_string(&snapshot).expect("serialize the snapshot document"),
        expected_snapshot,
        "the snapshot progress document is byte-identical to the baseline"
    );
}

// ── statement counting from the driver's own events ──────────────────────────────────────

use std::cell::RefCell;
use std::collections::BTreeSet;
use tracing::span::{Attributes, Id, Record};
use tracing::{Event, Metadata, Subscriber};

thread_local! {
    static RECORDED_STATEMENTS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

struct StatementRecorder;

#[derive(Default)]
struct StatementSql {
    text: Option<String>,
}

impl tracing::field::Visit for StatementSql {
    fn record_str(&mut self, field: &tracing::field::Field, value: &str) {
        if field.name() == "db.statement" {
            self.text = Some(value.to_owned());
        }
    }

    fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
        if field.name() == "db.statement" && self.text.is_none() {
            self.text = Some(format!("{value:?}"));
        }
    }
}

impl Subscriber for StatementRecorder {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        metadata.target() == "sqlx::query"
    }

    fn new_span(&self, _span: &Attributes<'_>) -> Id {
        Id::from_u64(1)
    }

    fn record(&self, _span: &Id, _values: &Record<'_>) {}

    fn record_follows_from(&self, _span: &Id, _follows: &Id) {}

    fn event(&self, event: &Event<'_>) {
        if event.metadata().target() != "sqlx::query" {
            return;
        }
        let mut visitor = StatementSql::default();
        event.record(&mut visitor);
        RECORDED_STATEMENTS.with(|recorded| {
            recorded.borrow_mut().push(visitor.text.unwrap_or_default());
        });
    }

    fn enter(&self, _span: &Id) {}

    fn exit(&self, _span: &Id) {}
}

fn reset_statements() {
    RECORDED_STATEMENTS.with(|recorded| recorded.borrow_mut().clear());
}

fn recorded_statements() -> Vec<String> {
    RECORDED_STATEMENTS.with(|recorded| recorded.borrow().clone())
}

async fn progress_as(db: &support::TestDb, tenant: TenantId) -> Value {
    let mut tx = store::begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope the progress read");
    let progress = store::progress::work_progress_tenant_tx(&mut tx, tenant)
        .await
        .expect("the progress document");
    tx.rollback().await.expect("rollback the progress read");
    progress
}

async fn insert_many_work_packages(
    pool: &PgPool,
    seeded: &support::Seeded,
    delivery: Uuid,
    done: Uuid,
) {
    sqlx::query(
        "INSERT INTO card (id, tenant_id, board_id, list_id, card_type_id, name, position, created_by) \
         SELECT md5('many-card-' || i)::uuid, $1, $2, $3, $4, 'Many ' || i, 1024, $5 \
           FROM generate_series(1, 1001) i",
    )
    .bind(seeded.tenant)
    .bind(seeded.board)
    .bind(done)
    .bind(delivery)
    .bind(seeded.user)
    .execute(pool)
    .await
    .expect("the 1,001 work-package cards");
    sqlx::query(
        "INSERT INTO work_package_spec (id, tenant_id, card_id, story_persona, story_action, \
         story_benefit, feature, dor) \
         SELECT md5('many-spec-' || i)::uuid, $1, md5('many-card-' || i)::uuid, \
                'a delivery team', 'the work package to carry its acceptance', \
                'done is judged per scenario', $2, $3::jsonb \
           FROM generate_series(1, 1001) i",
    )
    .bind(seeded.tenant)
    .bind(FEATURE)
    .bind(ready_dor().to_string())
    .execute(pool)
    .await
    .expect("the 1,001 work-package specs");
    sqlx::query(
        "INSERT INTO run (id, tenant_id, card_id, project_id, status, scenario_keys, \
         work_package_spec_version) \
         SELECT md5('many-run-' || i)::uuid, $1, md5('many-card-' || i)::uuid, $2, 'succeeded', \
                ARRAY[$3, $4]::text[], 1 \
           FROM generate_series(1, 1001) i",
    )
    .bind(seeded.tenant)
    .bind(seeded.project)
    .bind(FIRST_KEY)
    .bind(SECOND_KEY)
    .execute(pool)
    .await
    .expect("the 1,001 succeeded runs");
    sqlx::query(
        "INSERT INTO run_step (id, tenant_id, run_id, position, attempt, action, status, scenario_keys) \
         SELECT md5('many-step-' || i)::uuid, $1, md5('many-run-' || i)::uuid, 1, 1, 'test', \
                'succeeded', ARRAY[$2, $3]::text[] \
           FROM generate_series(1, 1001) i",
    )
    .bind(seeded.tenant)
    .bind(FIRST_KEY)
    .bind(SECOND_KEY)
    .execute(pool)
    .await
    .expect("the 1,001 succeeded steps");
    sqlx::query(
        "INSERT INTO proof (id, tenant_id, subject_type, subject_id, spec_name, spec_sha256, \
         facts_canonical, facts_sha256, lean_source, theorem, trust, verdict, prover_identity, \
         idempotency_key, link_grade, link, certificate_sha256) \
         SELECT md5('many-proof-' || i)::uuid, $1, 'card', md5('many-card-' || i)::uuid, 'many', \
                repeat('a', 64), '{}', repeat('b', 64), 'theorem t : True := by decide', 't', \
                'kernel', 'proven', '{}'::jsonb, 'many-proof-' || i, 'assumed', '{}'::jsonb, \
                md5('many-cert-a-' || i) || md5('many-cert-b-' || i) \
           FROM generate_series(1, 1001) i",
    )
    .bind(seeded.tenant)
    .execute(pool)
    .await
    .expect("the 1,001 cited certificates");
    sqlx::query(
        "INSERT INTO approval (id, tenant_id, card_id, gate, kind, status, meta) \
         SELECT md5('many-gate-' || i)::uuid, $1, md5('many-card-' || i)::uuid, 'card_done', \
                'gate', 'approved', \
                jsonb_build_object('evidence', jsonb_build_array( \
                    jsonb_build_object('scenario', $2, 'step_id', (md5('many-step-' || i)::uuid)::text), \
                    jsonb_build_object('scenario', $3, 'run_id', (md5('many-run-' || i)::uuid)::text), \
                    jsonb_build_object('scenario', $4, 'run_id', (md5('many-run-' || i)::uuid)::text), \
                    jsonb_build_object('scenario', $2, 'proof_id', (md5('many-proof-' || i)::uuid)::text) \
                )) \
           FROM generate_series(1, 1001) i",
    )
    .bind(seeded.tenant)
    .bind(FIRST_KEY)
    .bind(SECOND_KEY)
    .bind("V2")
    .execute(pool)
    .await
    .expect("the 1,001 approved card_done gates");
    sqlx::query(
        "INSERT INTO card (id, tenant_id, board_id, list_id, card_type_id, name, position, created_by) \
         SELECT md5('many-other-' || i)::uuid, $1, $2, $3, $4, 'Other ' || i, 2048, $5 \
           FROM generate_series(1, 50) i",
    )
    .bind(seeded.tenant)
    .bind(seeded.board)
    .bind(seeded.list)
    .bind(seeded.card_type)
    .bind(seeded.user)
    .execute(pool)
    .await
    .expect("the non-work-package cards");
}

/// @verify=INFLIGHTREADS.2 — the progress read stays within 14 statements for 1,001 packages.
#[tokio::test]
async fn progress_reads_stay_fixed_for_a_tenant_with_many_cards() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "progress-many").await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("non-nil");
    let delivery = delivery_type(&db.super_pool, seeded.tenant).await;
    let done = lane(&db.super_pool, seeded.tenant, seeded.board, "done").await;
    insert_many_work_packages(&db.super_pool, &seeded, delivery, done).await;
    let wp_count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM card c \
           JOIN card_type t ON t.tenant_id = c.tenant_id AND t.id = c.card_type_id \
          WHERE c.tenant_id = $1 AND t.code = 'delivery'",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("the work package count");
    assert_eq!(
        wp_count, 1001,
        "the tenant carries more than 1,000 work packages"
    );

    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(1)
        .min_connections(0)
        .connect(&db.runtime_url)
        .await
        .expect("the counting pool");
    sqlx::query_scalar::<_, i32>("SELECT 1")
        .fetch_one(&pool)
        .await
        .expect("warm the counting pool");
    let mut tx = store::begin_scoped(&pool, tenant)
        .await
        .expect("scope the progress read");
    reset_statements();
    let guard = tracing::subscriber::set_default(StatementRecorder);
    let progress = store::progress::work_progress_tenant_tx(&mut tx, tenant)
        .await
        .expect("the progress document");
    let statements = recorded_statements();
    drop(guard);
    tx.rollback().await.expect("rollback the progress read");
    assert!(
        statements.len() <= 14,
        "the progress read sent {} statements",
        statements.len()
    );
    let unique: BTreeSet<&str> = statements.iter().map(String::as_str).collect();
    eprintln!(
        "INFLIGHTREADS.2 statements={} unique={} work_packages={wp_count}",
        statements.len(),
        unique.len()
    );
    assert_eq!(
        unique.len(),
        statements.len(),
        "a statement was repeated for a further group of ids: {statements:#?}"
    );
    assert_eq!(
        progress["portfolio"]["total"],
        json!(1001),
        "the many-card portfolio counts its roots: {progress}"
    );
    assert_eq!(
        progress["portfolio"]["done"],
        json!(1001),
        "every evidenced work package counts done: {progress}"
    );
}

/// @verify=INFLIGHTREADS.4 — another tenant's rows never count in the progress document.
#[tokio::test]
async fn another_tenants_rows_never_count_in_the_progress() {
    let db = support::TestDb::fresh().await;
    let a = support::seed_tenant(&db.super_pool, "cross-tenant-a").await;
    let b = support::seed_tenant(&db.super_pool, "cross-tenant-b").await;
    let tenant_a = TenantId::from_uuid(a.tenant).expect("non-nil A");
    let tenant_b = TenantId::from_uuid(b.tenant).expect("non-nil B");
    let delivery_a = delivery_type(&db.super_pool, a.tenant).await;
    let delivery_b = delivery_type(&db.super_pool, b.tenant).await;
    let done_a = lane(&db.super_pool, a.tenant, a.board, "done").await;
    let done_b = lane(&db.super_pool, b.tenant, b.board, "done").await;
    let card_a = work_package(&db.super_pool, &a, delivery_a, done_a, None, "Tenant A WP").await;
    spec(&db.super_pool, a.tenant, card_a).await;
    let card_b = work_package(&db.super_pool, &b, delivery_b, done_b, None, "Tenant B WP").await;
    spec(&db.super_pool, b.tenant, card_b).await;

    // Tenant B has its own valid evidence so its document counts completed work.
    let run_b = run_row(
        &db.super_pool,
        b.tenant,
        b.project,
        card_b,
        "succeeded",
        &[FIRST_KEY, SECOND_KEY],
    )
    .await;
    evidence(
        &db.super_pool,
        b.tenant,
        card_b,
        run_b,
        &[FIRST_KEY, SECOND_KEY],
    )
    .await;

    // Cross-tenant rows owned by B, naming A's card, A's spec digest and A's scenario.
    let run_cross: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, card_id, project_id, status, scenario_keys, \
         work_package_spec_version) \
         VALUES ($1, $2, $3, 'succeeded', ARRAY[$4]::text[], 1) RETURNING id",
    )
    .bind(b.tenant)
    .bind(card_a)
    .bind(b.project)
    .bind(FIRST_KEY)
    .fetch_one(&db.super_pool)
    .await
    .expect("the foreign-tenant run");
    let step_cross: Uuid = sqlx::query_scalar(
        "INSERT INTO run_step (tenant_id, run_id, position, attempt, action, status, scenario_keys) \
         VALUES ($1, $2, 1, 1, 'test', 'succeeded', ARRAY[$3]::text[]) RETURNING id",
    )
    .bind(b.tenant)
    .bind(run_cross)
    .bind(FIRST_KEY)
    .fetch_one(&db.super_pool)
    .await
    .expect("the foreign-tenant step");

    let pinned = spec_sha256(
        "a delivery team",
        "the work package to carry its acceptance",
        "done is judged per scenario",
        FEATURE,
        &ready_dor(),
    );
    let facts = json!({
        "kind": "scenario_contract",
        "spec_sha256": pinned,
        "scenarios": [{"key": FIRST_KEY}],
    });
    let facts_canonical = canonical_json(&facts);
    let facts_sha256 = content_hash(&Value::String(facts_canonical.clone()));
    let new_proof = NewProof {
        subject_type: "card".to_owned(),
        subject_id: card_a,
        spec_name: "the work package".to_owned(),
        spec_sha256: pinned.clone(),
        facts_canonical: facts_canonical.clone(),
        facts_sha256: facts_sha256.clone(),
        lean_source: "theorem t : True := by decide".to_owned(),
        theorem: "t".to_owned(),
        trust: ProofTrust::Kernel,
        proven: true,
        computation_time_ms: None,
        prover_identity: json!({"toolchain": "test"}),
        invocation_id: None,
        idempotency_key: "cross-tenant-proof".to_owned(),
        link_grade: LinkGrade::Assumed,
        link: json!({}),
    };
    let mut conn = db
        .super_pool
        .acquire()
        .await
        .expect("a superuser connection for the foreign certificate");
    let proof_cross = conveyor_store::proof::insert_tx(&mut conn, tenant_b, &new_proof)
        .await
        .expect("the foreign-tenant certificate");
    drop(conn);

    let evidence_a = json!([
        {"scenario": FIRST_KEY, "run_id": run_cross.to_string()},
        {"scenario": FIRST_KEY, "step_id": step_cross.to_string()},
        {"scenario": FIRST_KEY, "proof_id": proof_cross.id.to_string()},
    ]);
    sqlx::query(
        "INSERT INTO approval (tenant_id, card_id, gate, kind, status, meta) \
         VALUES ($1, $2, 'card_done', 'gate', 'approved', $3)",
    )
    .bind(a.tenant)
    .bind(card_a)
    .bind(json!({"evidence": evidence_a}))
    .execute(&db.super_pool)
    .await
    .expect("the cross-tenant gate");

    let doc_a = progress_as(&db, tenant_a).await;
    let doc_b = progress_as(&db, tenant_b).await;

    assert_eq!(
        entry(&doc_a, "card", card_a)["scenarios"],
        json!({"evidenced": 0, "total": 2}),
        "the foreign tenant's run, step and certificate verify no scenario: {doc_a}"
    );
    assert_eq!(entry(&doc_a, "card", card_a)["unproven"], json!(1));
    assert_eq!(entry(&doc_a, "card", card_a)["done"], json!(0));
    assert_eq!(
        entry(&doc_b, "card", card_b)["scenarios"],
        json!({"evidenced": 2, "total": 2}),
        "tenant B's own evidence verifies its own scenarios: {doc_b}"
    );
    assert_eq!(entry(&doc_b, "card", card_b)["done"], json!(1));
    assert_eq!(entry(&doc_b, "card", card_b)["state"], json!("completed"));

    assert_only_own_rows(
        &doc_a,
        card_a,
        card_b,
        a.project,
        b.project,
        a.programme,
        b.programme,
    );
    assert_only_own_rows(
        &doc_b,
        card_b,
        card_a,
        b.project,
        a.project,
        b.programme,
        a.programme,
    );
}

fn assert_only_own_rows(
    doc: &Value,
    own_card: Uuid,
    foreign_card: Uuid,
    own_project: Uuid,
    foreign_project: Uuid,
    own_programme: Uuid,
    foreign_programme: Uuid,
) {
    assert_eq!(
        doc["card"].as_object().map(|map| map.len()),
        Some(1),
        "only this tenant's work packages are named"
    );
    assert!(doc["card"].get(own_card.to_string()).is_some());
    assert!(doc["card"].get(foreign_card.to_string()).is_none());
    assert_eq!(
        doc["project"].as_object().map(|map| map.len()),
        Some(1),
        "only this tenant's project is named"
    );
    assert!(doc["project"].get(own_project.to_string()).is_some());
    assert!(doc["project"].get(foreign_project.to_string()).is_none());
    assert_eq!(
        doc["programme"].as_object().map(|map| map.len()),
        Some(1),
        "only this tenant's programme is named"
    );
    assert!(doc["programme"].get(own_programme.to_string()).is_some());
    assert!(
        doc["programme"]
            .get(foreign_programme.to_string())
            .is_none()
    );
}
