//! Issue #3140 — the declared T1/T2 rules on their production paths (RULESP1.1–RULESP4.3).
//!
//! The offline verifier is `scripts/ci/tests/t1_t2_declared_rules.sh <id>`; the Rust proofs
//! below run in the PR's CI suite.

use crate::support;

use conveyor_store as store;
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

/// Serialises the tests that bind the process-global `CONVEYOR_EXTERNAL_LAYA_URL`.
static STUBS: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

async fn fixture() -> (support::Pg, support::Seeded, support::Running) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    (pg, seeded, running)
}

async fn full_fixture() -> (support::Pg, support::Seeded, support::Running) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    // The light catalogue carries the dev card types (feature) and standard board template;
    // the full catalogue adds the incident/coach card types, project types and capabilities.
    store::seed::catalogue(&pg.owner)
        .await
        .expect("the light catalogue seed");
    store::seed::seed_catalogue(&pg.owner, Some("dev-a"))
        .await
        .expect("the full catalogue seed");
    conveyor_actions::board::matrix::clear_cache_for(seeded.tenant);
    let running = support::Running::start(&pg).await;
    (pg, seeded, running)
}

async fn project_and_lanes(running: &support::Running) -> (String, String, String, String) {
    let (status, created) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({
                "title": format!("Rules {}", Uuid::now_v7().simple()),
                "project_type_code": "delivery",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project_id = text(output(&created), "id");
    let (status, view) = running
        .invoke(
            "projects.get",
            TOKEN,
            json!({ "id": project_id }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    let board_id = text(&output(&view)["boards"][0], "id");
    let (status, board) = running
        .invoke(
            "boards.get",
            TOKEN,
            json!({ "id": board_id }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{board}");
    let lists = output(&board)["lists"]
        .as_array()
        .expect("the board's lanes");
    let lane = |kind: &str| {
        lists
            .iter()
            .find(|row| row["list"]["kind"] == kind)
            .map(|row| text(&row["list"], "id"))
            .unwrap_or_else(|| panic!("no {kind} lane in {board}"))
    };
    (project_id, board_id, lane("active"), lane("intake"))
}

async fn create_card(
    running: &support::Running,
    board: &str,
    lane: &str,
    card_type: &str,
) -> String {
    let (status, created) = running
        .invoke(
            "cards.create",
            TOKEN,
            json!({
                "board_id": board,
                "list_id": lane,
                "name": format!("Rules card {}", Uuid::now_v7().simple()),
                "card_type_code": card_type,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    text(output(&created), "id")
}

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

const FEATURE: &str = "Feature: the work package\n\n  @verify=V1\n  Scenario: the first part\n    Given a work package\n    When the first part is executed\n    Then the first scenario passes\n";

/// Seal the tenant's canonical `decision_model.token` so `request.classify` reaches its service.
async fn seal_laya_token(pg: &support::Pg, tenant: conveyor_domain::TenantId) {
    let mut tx = begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the decision_model token");
    store::secret::create_secret_tx(
        &mut tx,
        tenant,
        "decision_model.token",
        b"test-laya-token",
        "tenant",
    )
    .await
    .expect("seal the decision_model token");
    tx.commit().await.expect("commit the decision_model token");
}

async fn ensure_delivery_card_type(pg: &support::Pg, seeded: &support::Seeded) {
    sqlx::query(
        "INSERT INTO card_type (tenant_id, code, label)
         VALUES ($1, 'delivery', 'Delivery')
         ON CONFLICT (tenant_id, code) DO NOTHING",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("the delivery card type");
    sqlx::query(
        "UPDATE catalogue_entry
            SET meta = jsonb_set(COALESCE(meta, '{}'::jsonb), '{matrix,delivery}',
                                 '{\"intake\": [\"active\"], \"active\": [\"done\"]}'::jsonb)
          WHERE tenant_id = $1 AND kind = 'project_type' AND code = 'delivery'",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("the delivery matrix");
    conveyor_actions::board::matrix::clear_cache_for(seeded.tenant);
}

async fn approved_requirement(pg: &support::Pg, seeded: &support::Seeded) -> Uuid {
    let tenant = seeded.tenant;
    let mut tx = begin_scoped(&pg.owner, tenant).await.expect("scope");
    let asset = store::governance::insert_asset_tx(
        &mut tx,
        tenant,
        &store::governance::NewAsset::new(
            conveyor_domain::AssetKind::Requirement,
            format!("req-{}", Uuid::now_v7().simple()),
            "Approved requirement",
        ),
    )
    .await
    .expect("insert the requirement");
    store::governance::transition_asset_tx(
        &mut tx,
        tenant,
        asset.id,
        conveyor_domain::AssetStatus::InReview,
        None,
    )
    .await
    .expect("send to review");
    store::governance::transition_asset_tx(
        &mut tx,
        tenant,
        asset.id,
        conveyor_domain::AssetStatus::Approved,
        None,
    )
    .await
    .expect("approve the requirement");
    tx.commit().await.expect("commit the requirement");
    asset.id
}

// ── P1 ───────────────────────────────────────────────────────────────────────────────────

/// RULESP1.2 — project, binding, policy, budget and cadence production reads all resolve the
/// programme `shared_config` inherited by the project (locked keys kept, `values` + `locked`).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn programme_shared_config_is_consumed_on_project_binding_policy_budget_and_cadence_paths() {
    let (pg, seeded, running) = fixture().await;
    let programme_config = json!({
        "values": {
            "pi_length_weeks": 8,
            "wip_limit": 5,
            "project": {"theme": "programme-theme"},
            "binding": {"executor": "programme-executor"},
            "policy": {"required_decisions": 2},
            "budget": {"cost_budget_usd": 3.0},
            "cadence": {"kinds": ["pi"]}
        },
        "locked": ["pi_length_weeks", "budget"]
    });
    let (status, programme) = running
        .invoke(
            "programmes.create",
            TOKEN,
            json!({
                "name": format!("Shared config programme {}", Uuid::now_v7().simple()),
                "shared_config": programme_config,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{programme}");
    let programme_id = text(output(&programme), "id");

    let (project_id, board_id, active, _intake) = project_and_lanes(&running).await;
    let overrides = json!({
        "pi_length_weeks": 2,
        "wip_limit": 9,
        "project": {"theme": "project-theme"},
        "binding": {"executor": "project-executor"},
        "budget": {"cost_budget_usd": 99.0},
        "cadence": {"kinds": ["sprint"]}
    });
    let programme_uuid = Uuid::parse_str(&programme_id).expect("programme id");
    // A programme-bound project starts a run only under an authorised or closed tranche; seed
    // the programme's first tranche closed so the binding read path is reached.
    let tranche_id: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche (tenant_id, programme_id, number, state)
         VALUES ($1, $2, 1, 'closed') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(programme_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed the programme's closed tranche");
    sqlx::query(
        "UPDATE project
            SET programme_id = $3,
                tranche_id = $5,
                meta = jsonb_set(COALESCE(meta, '{}'::jsonb), '{shared_config}', $4)
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&project_id).expect("project id"))
    .bind(programme_uuid)
    .bind(&overrides)
    .bind(tranche_id)
    .execute(&pg.super_pool)
    .await
    .expect("attach the project to the programme with its overrides");

    // Project read path.
    let (status, view) = running
        .invoke(
            "projects.get",
            TOKEN,
            json!({ "id": &project_id }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    let effective = &output(&view)["project"]["meta"]["effective_config"];
    assert_eq!(
        effective["values"]["wip_limit"],
        json!(9),
        "unlocked project override wins: {view}"
    );
    assert_eq!(
        effective["values"]["pi_length_weeks"],
        json!(8),
        "locked programme key is kept: {view}"
    );
    assert_eq!(
        effective["values"]["project"]["theme"],
        json!("project-theme")
    );
    assert_eq!(effective["locked"], json!(["pi_length_weeks", "budget"]));

    // Binding read path: a run on the project's card records the resolved binding config.
    let card_id = create_card(&running, &board_id, &active, "feature").await;
    let (status, run) = running
        .invoke(
            "runs.create",
            TOKEN,
            json!({ "card_id": &card_id }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{run}");
    let run_id = Uuid::parse_str(&text(output(&run), "id")).expect("run id");
    let inputs: Value =
        sqlx::query_scalar("SELECT inputs FROM run WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(run_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("run inputs");
    assert_eq!(
        inputs["effective_config"]["values"]["binding"]["executor"],
        json!("project-executor"),
        "the binding path returns the resolved config, not a raw document: {inputs}"
    );
    assert_eq!(
        inputs["effective_config"]["values"]["pi_length_weeks"],
        json!(8)
    );

    // Policy read path: the resolved approval-policy floor applies to the approval request.
    let (status, approval) = running
        .invoke(
            "approvals.request",
            TOKEN,
            json!({
                "project_id": &project_id,
                "gate": "review",
                "kind": "gate",
                "description": "Shared config floor",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{approval}");
    assert_eq!(
        output(&approval)["required_decisions"],
        json!(2),
        "the policy read path uses the resolved policy setting: {approval}"
    );

    // Budget read path: the production reader returns the resolved budget envelope.
    let budget = {
        let mut tx = begin_scoped(&pg.owner, seeded.tenant).await.expect("scope");
        let resolved = store::portfolio::budget_effective_config_tx(
            &mut tx,
            seeded.tenant,
            Uuid::parse_str(&project_id).expect("project id"),
        )
        .await
        .expect("budget read")
        .expect("the project exists");
        tx.commit().await.expect("commit");
        resolved
    };
    assert_eq!(
        budget["values"]["budget"]["cost_budget_usd"],
        json!(3.0),
        "the locked programme budget wins over the project override"
    );
    assert_eq!(budget["locked"], json!(["pi_length_weeks", "budget"]));

    // Cadence read path.
    let (status, cadence) = running
        .invoke(
            "cadences.create",
            TOKEN,
            json!({
                "programme_id": &programme_id,
                "kind": "retro",
                "period": "R1",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{cadence}");
    let (status, listed) = running
        .invoke(
            "cadences.list",
            TOKEN,
            json!({ "programme_id": &programme_id }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{listed}");
    let item = &output(&listed)["items"][0];
    assert_eq!(
        item["meta"]["effective_config"]["values"]["cadence"]["kinds"],
        json!(["sprint"]),
        "the cadence read returns the resolved cadence setting: {listed}"
    );
    assert_eq!(
        item["meta"]["effective_config"]["locked"],
        json!(["pi_length_weeks", "budget"])
    );
    running.shutdown().await;
}

// ── P2 ───────────────────────────────────────────────────────────────────────────────────

/// RULESP2.2 — an ADM-phase card under a phase WBS node (in a non-architecture project) is
/// refused `409 card_trace_link_required` without a trace link and accepted with one.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_adm_phase_card_is_born_traced_under_a_wbs_phase_node() {
    let (pg, seeded, running) = fixture().await;
    let (project_id, board_id, active, _intake) = project_and_lanes(&running).await;
    let phase_node: Uuid = sqlx::query_scalar(
        "INSERT INTO wbs_node (tenant_id, project_id, kind, title, meta)
         VALUES ($1, $2, 'phase', 'Phase A', '{\"phase_code\": \"a\"}'::jsonb)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&project_id).expect("project id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed the ADM phase WBS node");

    let (status, refused) = running
        .invoke(
            "cards.create",
            TOKEN,
            json!({
                "board_id": &board_id,
                "list_id": &active,
                "name": "Linkless ADM card",
                "card_type_code": "feature",
                "meta": {"wbs_node_id": phase_node.to_string()},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "card_trace_link_required", "{refused}");

    let requirement = approved_requirement(&pg, &seeded).await;
    let (status, created) = running
        .invoke(
            "cards.create",
            TOKEN,
            json!({
                "board_id": &board_id,
                "list_id": &active,
                "name": "Linked ADM card",
                "card_type_code": "feature",
                "meta": {"wbs_node_id": phase_node.to_string()},
                "trace_link": {
                    "to_type": "governed_asset",
                    "to_id": requirement.to_string(),
                },
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let card_id = Uuid::parse_str(&text(output(&created), "id")).expect("card id");
    let edges: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM trace_link
          WHERE tenant_id = $1 AND from_type = 'card' AND from_id = $2
            AND to_type = 'governed_asset' AND to_id = $3",
    )
    .bind(seeded.tenant_id)
    .bind(card_id)
    .bind(requirement)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the birth edge");
    assert_eq!(
        edges, 1,
        "the linked ADM-phase card persists its trace edge"
    );
    running.shutdown().await;
}

// ── P3 ───────────────────────────────────────────────────────────────────────────────────

/// RULESP3.1 — `cards.spec_put` refuses each rule-incomplete criterion with 422 naming it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cards_spec_put_refuses_met_true_criteria_without_rule_evidence() {
    let (pg, _seeded, running) = fixture().await;
    let (_project_id, board_id, active, _intake) = project_and_lanes(&running).await;
    let card_id = create_card(&running, &board_id, &active, "feature").await;

    let defects = [
        (
            "independent",
            json!({"met": true, "evidence": "blocked-by #123 is still open"}),
        ),
        (
            "estimable",
            json!({"met": true, "evidence": "the work looks sizeable"}),
        ),
        (
            "valuable",
            json!({"met": true, "evidence": "this is clearly worthwhile"}),
        ),
    ];
    for (criterion, entry) in defects {
        let mut dor = ready_dor();
        dor[criterion] = entry;
        let (status, body) = running
            .invoke(
                "cards.spec_put",
                TOKEN,
                json!({
                    "card_id": &card_id,
                    "story_persona": "a delivery team",
                    "story_action": "the work package to carry its acceptance",
                    "story_benefit": "done is judged per scenario, not by a checkbox",
                    "feature": FEATURE,
                    "dor": dor,
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 422, "{criterion}: {body}");
        assert_eq!(
            body["type"], "work_package_dor_unmet",
            "{criterion}: {body}"
        );
        let detail = body["detail"].as_str().unwrap_or_default();
        assert!(
            detail.contains(criterion),
            "the refusal names the {criterion} criterion: {body}"
        );
    }
    // No spec row was written by any refused call.
    let (status, _) = running
        .invoke(
            "cards.spec_get",
            TOKEN,
            json!({ "card_id": &card_id }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "a refused spec_put writes no spec");
    let _ = pg;
    running.shutdown().await;
}

/// RULESP3.2 — a run starts only from a spec whose rule evidence is complete.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_run_starts_only_from_a_spec_whose_rule_evidence_is_complete() {
    let (pg, seeded, running) = fixture().await;
    ensure_delivery_card_type(&pg, &seeded).await;
    let (_project_id, board_id, active, _intake) = project_and_lanes(&running).await;

    // The rule-complete card starts a run.
    let good_card = create_card(&running, &board_id, &active, "delivery").await;
    let (status, spec) = running
        .invoke(
            "cards.spec_put",
            TOKEN,
            json!({
                "card_id": &good_card,
                "story_persona": "a delivery team",
                "story_action": "the work package to carry its acceptance",
                "story_benefit": "done is judged per scenario, not by a checkbox",
                "feature": FEATURE,
                "dor": ready_dor(),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{spec}");
    let (status, run) = running
        .invoke(
            "runs.create",
            TOKEN,
            json!({ "card_id": &good_card }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{run}");

    // Rule-incomplete specs stored directly (bypassing the action's refusal) are refused at
    // run start with a 422 naming the criterion whose rule evidence is missing.
    let bad_entries = [
        (
            "independent",
            json!({"met": true, "evidence": "blocked-by #42 is open"}),
        ),
        (
            "estimable",
            json!({"met": true, "evidence": "the work looks sizeable"}),
        ),
        (
            "valuable",
            json!({"met": true, "evidence": "this is clearly worthwhile"}),
        ),
    ];
    for (criterion, entry) in bad_entries {
        let card_id = create_card(&running, &board_id, &active, "delivery").await;
        let mut dor = ready_dor();
        dor[criterion] = entry;
        {
            let mut tx = begin_scoped(&pg.owner, seeded.tenant).await.expect("scope");
            store::work_package_spec::upsert_tx(
                &mut tx,
                seeded.tenant,
                Uuid::parse_str(&card_id).expect("card id"),
                &store::work_package_spec::NewWorkPackageSpec {
                    story_persona: "a delivery team".to_owned(),
                    story_action: "the work package to carry its acceptance".to_owned(),
                    story_benefit: "done is judged per scenario, not by a checkbox".to_owned(),
                    feature: FEATURE.to_owned(),
                    dor,
                },
            )
            .await
            .expect("store the incomplete spec");
            tx.commit().await.expect("commit the incomplete spec");
        }
        let (status, refused) = running
            .invoke(
                "runs.create",
                TOKEN,
                json!({ "card_id": &card_id }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 422, "{criterion}: {refused}");
        assert_eq!(
            refused["type"], "work_package_dor_unmet",
            "{criterion}: {refused}"
        );
        let detail = refused["detail"].as_str().unwrap_or_default();
        assert!(
            detail.contains(criterion),
            "the run-start refusal names the {criterion} criterion: {refused}"
        );
    }
    running.shutdown().await;
}

// ── P4 ───────────────────────────────────────────────────────────────────────────────────

const SEVEN_KINDS: [&str; 8] = [
    "request.classify",
    "project.type",
    "job.route",
    "coach.triage",
    "coach.remedy",
    "ops.incident",
    "gate.precheck",
    "kata.candidate",
];

/// RULESP4.1 — the default §7.3 decision policies exist in the repository seed and in a
/// freshly seeded tenant.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_seeded_default_decision_policies_exist_for_freshly_seeded_tenants() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let export = store::seed_ladder::decision_policies_export().expect("the repo seed parses");
    assert_eq!(
        export.cases.len(),
        7,
        "the repository seed carries the seven §7.3 cases"
    );
    let seeded_kinds: Vec<String> = export
        .cases
        .iter()
        .flat_map(|case| case.policies.iter().map(|policy| policy.kind.clone()))
        .collect();
    for kind in SEVEN_KINDS {
        assert!(
            seeded_kinds.iter().any(|seeded_kind| seeded_kind == kind),
            "the repository seed carries the {kind} policy: {seeded_kinds:?}"
        );
    }

    // A freshly seeded tenant (the provisioning / `--seed` path).
    store::seed::install_tenant_catalogue(&pg.owner, seeded.tenant)
        .await
        .expect("install the tenant catalogue");
    let policies: Vec<(String, String)> = sqlx::query_as(
        "SELECT kind, fail_policy FROM decision_policy
          WHERE tenant_id = $1 AND gate IS NULL ORDER BY kind",
    )
    .bind(seeded.tenant_id)
    .fetch_all(&pg.super_pool)
    .await
    .expect("read the tenant's decision policies");
    for kind in SEVEN_KINDS {
        assert!(
            policies.iter().any(|(stored, _)| stored == kind),
            "the freshly seeded tenant carries the {kind} policy: {policies:?}"
        );
    }
    let option_sets: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM decision_option_set
          WHERE tenant_id = $1 AND origin = 'library' AND status = 'published'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the published option sets");
    assert_eq!(
        option_sets, 8,
        "the seven §7.3 cases seed their published option sets (coach triage + remedy)"
    );
    let laya: i64 =
        sqlx::query_scalar("SELECT count(*) FROM laya_inference_config WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count the laya config");
    assert!(
        laya >= 1,
        "the seeded tenant has a default laya inference config"
    );

    // Re-seeding is idempotent.
    let again = store::seed_ladder::seed_decision_policies(&pg.owner, Some("dev-a"))
        .await
        .expect("re-seed the default policies");
    assert_eq!(
        again,
        vec![("dev-a".to_owned(), 0)],
        "a second seed creates nothing"
    );
}

fn laya_choice(key: &str) -> Value {
    laya_choice_with_confidence(key, 0.9)
}

fn laya_choice_with_confidence(key: &str, confidence: f64) -> Value {
    json!({"answers": {"decision": {
        "choice": key,
        "confidence": confidence,
        "probabilities": {key: confidence},
    }}})
}

async fn decision_row(
    pg: &support::Pg,
    tenant: Uuid,
    kind: &str,
) -> (
    String,
    String,
    String,
    Option<i64>,
    Option<i64>,
    Option<i64>,
    bool,
    Option<i64>,
    bool,
) {
    sqlx::query_as(
        "SELECT rung, COALESCE(answer, ''), COALESCE(outcome, ''), policy_version,
                refinement_version, laya_config_version, option_set_id IS NOT NULL,
                option_set_version, confidence IS NOT NULL
           FROM decision
          WHERE tenant_id = $1 AND kind = $2
          ORDER BY created_at DESC, id DESC
          LIMIT 1",
    )
    .bind(tenant)
    .bind(kind)
    .fetch_one(&pg.super_pool)
    .await
    .unwrap_or_else(|error| panic!("the {kind} decision row: {error}"))
}

async fn assert_laya_decision(pg: &support::Pg, tenant: Uuid, kind: &str, expected_answer: &str) {
    let (
        rung,
        answer,
        outcome,
        policy_version,
        refinement_version,
        laya_config_version,
        has_option_set,
        option_set_version,
        has_confidence,
    ) = decision_row(pg, tenant, kind).await;
    assert_eq!(rung, "laya", "{kind}: recorded on the laya rung");
    assert_eq!(answer, expected_answer, "{kind}: the answered option");
    assert_eq!(outcome, "accepted", "{kind}: accepted outcome");
    assert!(
        policy_version.unwrap_or(0) >= 1,
        "{kind}: policy version pinned"
    );
    assert_eq!(
        refinement_version,
        Some(1),
        "{kind}: refinement version pinned"
    );
    assert!(
        laya_config_version.unwrap_or(0) >= 1,
        "{kind}: laya config version pinned"
    );
    assert!(has_option_set, "{kind}: option set pinned");
    assert!(
        option_set_version.unwrap_or(0) >= 1,
        "{kind}: option set version pinned"
    );
    assert!(has_confidence, "{kind}: confidence recorded");
}

async fn add_refinement(pg: &support::Pg, tenant: conveyor_domain::TenantId, kind: &str) {
    let mut tx = begin_scoped(&pg.owner, tenant).await.expect("scope");
    let policy = store::ladder::effective_policy_tx(&mut tx, tenant, kind, None)
        .await
        .expect("read the policy")
        .unwrap_or_else(|| panic!("the seeded {kind} policy exists"));
    let config_id = policy.laya_config.as_ref().map(|config| config.id);
    store::ladder::publish_refinement_tx(
        &mut tx,
        tenant,
        policy.policy.id,
        &store::ladder::NewRefinement {
            threshold_override: None,
            rule_override: json!({}),
            fail_action: None,
            laya_config_id: config_id,
        },
    )
    .await
    .expect("publish the refinement");
    tx.commit().await.expect("commit the refinement");
}

/// RULESP4.2 — each §7.3 decision goes through laya under its seeded policy, is recorded on
/// the decision ladder with its option set and pinned policy/refinement/laya config versions,
/// and never uses a keyword substring or the caller/agent-supplied class.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn mandatory_decisions_are_made_by_laya_and_recorded_on_the_decision_ladder() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = full_fixture().await;
    store::seed_ladder::seed_decision_policies(&pg.owner, Some("dev-a"))
        .await
        .expect("seed the default decision policies");
    for kind in SEVEN_KINDS {
        add_refinement(&pg, seeded.tenant, kind).await;
    }
    seal_laya_token(&pg, seeded.tenant).await;
    let stub = support::LayaStub::start(laya_choice("bug")).await;
    support::register_service_endpoint(&pg, seeded.tenant, "decision_model", &stub.base, None)
        .await;

    // 1. Request classification.
    stub.set(laya_choice("bug"));
    let (status, request) = running
        .invoke(
            "project_requests.create",
            TOKEN,
            json!({
                "external_ref": format!("rules-{}", Uuid::now_v7().simple()),
                "external_origin": "control-plane",
                "payload": {"title": "A production crash"},
                "objective": "Fix the crash reported by the operator",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{request}");
    assert_laya_decision(&pg, seeded.tenant_id, "request.classify", "bug").await;

    // 2. Project type from free-text intent: the intent names "delivery" and "audiobook", the
    //    laya answer is "architecture" — the answer, never a keyword substring, is the type.
    stub.set(laya_choice("architecture"));
    let (status, created) = running
        .invoke(
            "projects.from_intent",
            TOKEN,
            json!({"intent": "A delivery project for a narratable audiobook of the handbook"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    assert_eq!(
        output(&created)["project_type_code"],
        json!("architecture"),
        "the laya answer decides the project type, not the intent's keywords: {created}"
    );
    assert_laya_decision(&pg, seeded.tenant_id, "project.type", "architecture").await;

    // 3. Job/capability routing.
    let spine = support::kata::spine(&pg, &seeded).await;
    let kata_capability: Uuid =
        sqlx::query_scalar("SELECT id FROM capability WHERE tenant_id = $1 AND code = 'kata'")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the kata capability");
    sqlx::query("UPDATE job_binding SET capability_id = $1 WHERE tenant_id = $2 AND id = $3")
        .bind(kata_capability)
        .bind(seeded.tenant_id)
        .bind(spine.binding_id)
        .execute(&pg.super_pool)
        .await
        .expect("attach the capability to the binding");
    let (_project_id, board_id, active, _intake) = project_and_lanes(&running).await;
    let card_id = create_card(&running, &board_id, &active, "feature").await;
    stub.set(laya_choice("kata"));
    let (status, routed) = running
        .invoke(
            "runs.create",
            TOKEN,
            json!({
                "card_id": &card_id,
                "inputs": {"limits": {"cost_budget_usd": 10}},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{routed}");
    assert_eq!(
        output(&routed)["job_binding_id"],
        json!(spine.binding_id.to_string()),
        "the laya answer routes the run to the matching active binding: {routed}"
    );
    assert_laya_decision(&pg, seeded.tenant_id, "job.route", "kata").await;

    // 4. Coach triage: the caller's supplied class is "transient", the laya answer is
    //    "job_defect" — the stored triage is the decision.
    let run_id = Uuid::parse_str(&text(output(&routed), "id")).expect("routed run id");
    let card_uuid = Uuid::parse_str(&card_id).expect("card id");
    let interruption: Uuid = sqlx::query_scalar(
        "INSERT INTO coach_interruption
             (tenant_id, coach_card_id, interrupted_card_id, failed_run_id, trigger_kind,
              signature, signature_parts, window_ends_at)
         VALUES ($1, $2, $2, $3, 'failed_run', $4, '{}'::jsonb, now() + interval '1 hour')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(card_uuid)
    .bind(run_id)
    .bind(format!("sig-{}", Uuid::now_v7().simple()))
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed the coach interruption");
    stub.set(laya_choice("job_defect"));
    let (status, triaged) = running
        .invoke(
            "coach.triage",
            TOKEN,
            json!({
                "interruption_id": interruption,
                "triage_class": "transient",
                "confidence": 0.1,
                "narrative": "the job failed at its first step",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{triaged}");
    assert_eq!(
        output(&triaged)["triage_class"],
        json!("job_defect"),
        "the laya answer, not the caller's class, is the triage: {triaged}"
    );
    assert_laya_decision(&pg, seeded.tenant_id, "coach.triage", "job_defect").await;

    // The remedy: the caller supplies "retry" (a refused cell for a job_defect), the laya
    // answer is "note" — the decision, not the caller's class, is recorded.
    stub.set(laya_choice("note"));
    let (status, remedied) = running
        .invoke(
            "coach.remedy",
            TOKEN,
            json!({
                "interruption_id": interruption,
                "remedy_class": "retry",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{remedied}");
    assert_eq!(
        output(&remedied)["remedy_class"],
        json!("note"),
        "the laya answer, not the caller's remedy class, is the remedy: {remedied}"
    );
    assert_laya_decision(&pg, seeded.tenant_id, "coach.remedy", "note").await;

    // 5. Incident severity: the caller supplies "sev4", the laya answer is "sev1".
    stub.set(laya_choice("sev1"));
    let (status, incident) = running
        .invoke(
            "ops.incident",
            TOKEN,
            json!({
                "board_id": &board_id,
                "list_id": &active,
                "service": "conveyor",
                "severity": "sev4",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{incident}");
    assert_eq!(
        output(&incident)["severity"],
        json!("sev1"),
        "the laya answer sets the severity, not the caller: {incident}"
    );
    assert_laya_decision(&pg, seeded.tenant_id, "ops.incident", "sev1").await;

    // 6. Kata candidate selection, in the kata tenant.
    let anchor = support::kata::kata_tenant(&pg).await;
    store::seed_ladder::seed_decision_policies(&pg.owner, Some("kata"))
        .await
        .expect("seed the kata tenant's policies");
    add_refinement(&pg, anchor.seeded.tenant, "kata.candidate").await;
    support::register_service_endpoint(
        &pg,
        anchor.seeded.tenant,
        "decision_model",
        &stub.base,
        None,
    )
    .await;
    seal_laya_token(&pg, anchor.seeded.tenant).await;
    let instrument =
        support::kata::instrument(&pg, &anchor.seeded, &[0.5], &[0.0], &[0.5], &[0.0]).await;
    let kata_id = support::kata::open(
        &running,
        &anchor,
        instrument.version_id,
        &format!("rules-{}", Uuid::now_v7().simple()),
        "process:delivery",
        0.1,
    )
    .await;
    stub.set(laya_choice("prompt"));
    support::kata::to_proposed(
        &running,
        &anchor,
        &kata_id,
        instrument.version_id,
        "process:delivery:v2",
    )
    .await;
    assert_laya_decision(&pg, anchor.seeded.tenant_id, "kata.candidate", "prompt").await;

    running.shutdown().await;
}

/// RULESP4.2 — a low-confidence answer and an unavailable laya answer both apply the
/// configured fail policy and leave the decision on the ladder (no silent pass).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_low_confidence_or_unavailable_decision_applies_the_fail_policy() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    store::seed_ladder::seed_decision_policies(&pg.owner, Some("dev-a"))
        .await
        .expect("seed the default decision policies");
    add_refinement(&pg, seeded.tenant, "project.type").await;
    seal_laya_token(&pg, seeded.tenant).await;
    let stub = support::LayaStub::start(laya_choice_with_confidence("delivery", 0.1)).await;
    support::register_service_endpoint(&pg, seeded.tenant, "decision_model", &stub.base, None)
        .await;

    let intent = format!("A project for {}", Uuid::now_v7().simple());
    let (status, refused) = running
        .invoke(
            "projects.from_intent",
            TOKEN,
            json!({"intent": &intent}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 503, "{refused}");
    assert_eq!(refused["type"], "gate_unavailable", "{refused}");
    let detail = refused["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains("fail_policy=closed"),
        "the low-confidence refusal names the closed fail policy: {refused}"
    );
    let (
        rung,
        answer,
        outcome,
        policy_version,
        refinement_version,
        laya_config_version,
        has_set,
    ): (String, String, String, Option<i64>, Option<i64>, Option<i64>, bool) = sqlx::query_as(
        "SELECT rung, COALESCE(answer, ''), COALESCE(outcome, ''), policy_version,
                refinement_version, laya_config_version, option_set_id IS NOT NULL
           FROM decision
          WHERE tenant_id = $1 AND kind = 'project.type' AND answer = 'delivery'
          ORDER BY created_at DESC, id DESC LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the low-confidence decision row");
    assert_eq!(rung, "laya");
    assert_eq!(answer, "delivery");
    assert_eq!(
        outcome, "escalated",
        "the handover action escalates a below-threshold answer"
    );
    assert!(policy_version.unwrap_or(0) >= 1);
    assert_eq!(refinement_version, Some(1));
    assert!(laya_config_version.unwrap_or(0) >= 1);
    assert!(
        has_set,
        "the option set is pinned on the low-confidence decision"
    );

    // The laya answer is unreadable (an outage): the fail policy is applied, and the
    // invocation boundary records the unavailable rule-rung decision.
    stub.set(json!({"answers": {"decision": {"error": "unavailable"}}}));
    let (status, refused) = running
        .invoke(
            "projects.from_intent",
            TOKEN,
            json!({"intent": format!("Another project for {}", Uuid::now_v7().simple())}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 503, "{refused}");
    assert_eq!(refused["type"], "gate_unavailable", "{refused}");
    let (rung, answer, outcome, policy_version, refinement_version, laya_config_version): (
        String,
        String,
        String,
        Option<i64>,
        Option<i64>,
        Option<i64>,
    ) = sqlx::query_as(
        "SELECT rung, COALESCE(answer, ''), COALESCE(outcome, ''), policy_version,
                refinement_version, laya_config_version
           FROM decision
          WHERE tenant_id = $1 AND kind = 'project.type' AND answer = 'unavailable'
          ORDER BY created_at DESC, id DESC LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the unavailable decision row");
    assert_eq!(rung, "rule");
    assert_eq!(answer, "unavailable");
    assert_eq!(
        outcome, "refused",
        "closed fail policy refused the unavailable answer"
    );
    assert!(policy_version.unwrap_or(0) >= 1);
    assert_eq!(refinement_version, Some(1));
    assert!(laya_config_version.unwrap_or(0) >= 1);
    running.shutdown().await;
}

// ── #4593 — an escalated coach decision is handed to a human ─────────────────────────────

/// The shipped processes, the seeded policies, a laya stub answering `answer`, and one open
/// flow interruption on a fresh card.
async fn coach_decision_fixture(
    answer: Value,
) -> (
    support::Pg,
    support::Seeded,
    support::Running,
    support::LayaStub,
    Uuid,
) {
    let (pg, seeded, running) = full_fixture().await;
    store::process_seed::apply_all(&pg.runtime, seeded.tenant)
        .await
        .expect("apply the shipped processes");
    store::seed_ladder::seed_decision_policies(&pg.owner, Some("dev-a"))
        .await
        .expect("seed the default decision policies");
    seal_laya_token(&pg, seeded.tenant).await;
    let stub = support::LayaStub::start(answer).await;
    support::register_service_endpoint(&pg, seeded.tenant, "decision_model", &stub.base, None)
        .await;
    let (_project_id, board_id, active, _intake) = project_and_lanes(&running).await;
    let card = create_card(&running, &board_id, &active, "feature").await;
    let interruption: Uuid = sqlx::query_scalar(
        "INSERT INTO coach_interruption
             (tenant_id, coach_card_id, interrupted_card_id, trigger_kind,
              signature, signature_parts, window_ends_at)
         VALUES ($1, $2, $2, 'board_event', $3, '{}'::jsonb, now() + interval '1 hour')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&card).expect("card id"))
    .bind(format!("sig-{}", Uuid::now_v7().simple()))
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed the coach interruption");
    (pg, seeded, running, stub, interruption)
}

async fn coach_triage(running: &support::Running, interruption: Uuid) -> (u16, Value) {
    running
        .invoke(
            "coach.triage",
            TOKEN,
            json!({
                "interruption_id": interruption,
                "triage_class": "transient",
                "confidence": 0.95,
                "narrative": "the job failed at its first step",
            }),
            None,
            None,
            None,
        )
        .await
}

async fn coach_remedy(running: &support::Running, interruption: Uuid) -> (u16, Value) {
    running
        .invoke(
            "coach.remedy",
            TOKEN,
            json!({ "interruption_id": interruption }),
            None,
            None,
            None,
        )
        .await
}

/// The open asks that name this interruption. It has no failed run, so the owner answers.
async fn open_asks(pg: &support::Pg, tenant: Uuid, interruption: Uuid) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM approval a
           JOIN coach_interruption i ON i.tenant_id = a.tenant_id AND i.approval_id = a.id
          WHERE i.tenant_id = $1 AND i.id = $2
            AND a.gate = 'coach.ask_owner' AND a.status = 'pending'",
    )
    .bind(tenant)
    .bind(interruption)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the ask gate")
}

/// @verify=COACHHO.1 — the triage keeps the decision's class and its real confidence, and the
/// remedy is the human ask without a second model decision.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_escalated_triage_is_handed_to_a_human() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running, stub, interruption) =
        coach_decision_fixture(laya_choice_with_confidence("job_defect", 0.35)).await;

    let (status, triaged) = coach_triage(&running, interruption).await;
    assert_eq!(status, 200, "{triaged}");
    let (class, confidence): (String, f64) = sqlx::query_as(
        "SELECT triage_class, confidence::float8 FROM coach_interruption
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(interruption)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the recorded triage");
    assert_eq!(
        class, "job_defect",
        "the decision's class, not the caller's"
    );
    assert!(
        (confidence - 0.35).abs() < 0.002,
        "the decision's confidence is recorded unraised: {confidence}"
    );
    let row = decision_row(&pg, seeded.tenant_id, "coach.triage").await;
    assert_eq!(row.2, "escalated", "the decision stays escalated");

    let calls = stub.calls();
    let (status, remedied) = coach_remedy(&running, interruption).await;
    assert_eq!(status, 201, "{remedied}");
    assert_eq!(output(&remedied)["remedy_class"], json!("ask"));
    assert_eq!(stub.calls(), calls, "no remedy decision is requested");
    assert_eq!(open_asks(&pg, seeded.tenant_id, interruption).await, 1);
    running.shutdown().await;
}

/// @verify=COACHHO.2 — a confident triage whose remedy decision is escalated asks a human.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_escalated_remedy_is_handed_to_a_human() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running, stub, interruption) =
        coach_decision_fixture(laya_choice("job_defect")).await;
    let (status, triaged) = coach_triage(&running, interruption).await;
    assert_eq!(status, 200, "{triaged}");

    stub.set(laya_choice_with_confidence("repull", 0.3));
    let (status, remedied) = coach_remedy(&running, interruption).await;
    assert_eq!(status, 201, "{remedied}");
    assert_eq!(output(&remedied)["remedy_class"], json!("ask"));
    let row = decision_row(&pg, seeded.tenant_id, "coach.remedy").await;
    assert_eq!(
        row.2, "escalated",
        "the remedy decision was asked and escalated"
    );
    assert_eq!(open_asks(&pg, seeded.tenant_id, interruption).await, 1);
    running.shutdown().await;
}

/// @verify=COACHHO.3 — a policy that blocks still refuses, and records nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_blocked_triage_decision_still_refuses() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running, _stub, interruption) =
        coach_decision_fixture(laya_choice_with_confidence("job_defect", 0.35)).await;
    sqlx::query(
        "UPDATE decision_policy SET action = 'block'
          WHERE tenant_id = $1 AND kind = 'coach.triage'",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("block below the threshold");

    let (status, refused) = coach_triage(&running, interruption).await;
    assert_eq!(status, 503, "{refused}");
    assert_eq!(refused["type"], "gate_unavailable", "{refused}");
    let class: Option<String> = sqlx::query_scalar(
        "SELECT triage_class FROM coach_interruption WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(interruption)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the interruption");
    assert_eq!(class, None, "a refused triage records nothing");
    running.shutdown().await;
}

/// @verify=COACHHO.9 — SPEC_V2 §7.3 gives the remedy decision the open fail policy with `ask` as
/// its action: when that decision cannot be made the coach asks, and the question says so.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unavailable_remedy_decision_asks_and_says_so() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running, stub, interruption) =
        coach_decision_fixture(laya_choice("job_defect")).await;
    let (status, triaged) = coach_triage(&running, interruption).await;
    assert_eq!(status, 200, "{triaged}");

    stub.set(json!({"unexpected": true}));
    let (status, remedied) = coach_remedy(&running, interruption).await;
    assert_eq!(status, 201, "{remedied}");
    assert_eq!(output(&remedied)["remedy_class"], json!("ask"));
    assert_eq!(open_asks(&pg, seeded.tenant_id, interruption).await, 1);
    let why: String = sqlx::query_scalar(
        "SELECT a.meta->>'why' FROM approval a
           JOIN coach_interruption i ON i.tenant_id = a.tenant_id AND i.approval_id = a.id
          WHERE i.tenant_id = $1 AND i.id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(interruption)
    .fetch_one(&pg.super_pool)
    .await
    .expect("why the coach asks");
    assert_eq!(why, "the remedy decision was unavailable");
    running.shutdown().await;
}
