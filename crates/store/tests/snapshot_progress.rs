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
    let parent = parent
        .map(|parent| uuid_sql(parent))
        .unwrap_or_else(|| "NULL".to_owned());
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

/// Temporary baseline capture: runs the INFLIGHTREADS.3 fixture against the pre-change code
/// and prints the action and snapshot progress documents for recording as expected fixtures.
#[tokio::test]
async fn capture_baseline_progress_documents() {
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
    eprintln!("INFLIGHTREADS_ACTION_BEGIN");
    eprintln!(
        "{}",
        serde_json::to_string(&action).expect("serialize action")
    );
    eprintln!("INFLIGHTREADS_ACTION_END");
    eprintln!("INFLIGHTREADS_SNAPSHOT_BEGIN");
    eprintln!(
        "{}",
        serde_json::to_string(&snapshot).expect("serialize snapshot")
    );
    eprintln!("INFLIGHTREADS_SNAPSHOT_END");
    panic!("baseline documents captured");
}
