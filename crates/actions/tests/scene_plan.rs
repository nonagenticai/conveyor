//! #2746 — `produce.scene_plan`: one scene list renders validated scene and action manifests,
//! runnable or specification-only Gherkin features, a readiness matrix and deterministic stored
//! documents.
//!
//! Each acceptance scenario of issue #2746 is one test here, tagged with its literal
//! SPL.n verification id. The action runs through the engine with `Authority::Internal` (the
//! workflow-node door) against a fresh Postgres database and the in-memory object backend, and
//! the stored documents are read back byte-for-byte through `documents::actions::fetch_bytes`.

use crate::support;

use std::collections::{BTreeMap, BTreeSet};

use conveyor_actions::invoke::{Authority, InvokeRequest};
use conveyor_domain::TenantId;
use conveyor_media::common::Config;
use serde_json::{Value, json};
use uuid::Uuid;

const ACTION: &str = "produce.scene_plan";

fn request(seeded: &support::Seeded, action: &str, input: Value) -> InvokeRequest {
    InvokeRequest {
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: seeded.user_id,
        actor_kind: "service".to_owned(),
        role: conveyor_auth::Role::KataExecutor,
        policy: Default::default(),
        authority: Authority::Internal,
        request_id: Some("scene-plan".to_owned()),
        trace_id: None,
        depth: 0,
        app_key: "conveyor".to_owned(),
        usage: None,
        credential_alias: None,
    }
}

async fn call(
    pg: &support::Pg,
    seeded: &support::Seeded,
    input: Value,
) -> Result<Value, conveyor_actions::ActionError> {
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(seeded, ACTION, input),
    )
    .await?;
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    Ok(outcome.body["output"].clone())
}

fn has_error<'a>(
    error: &'a conveyor_actions::ActionError,
    code: &str,
) -> &'a conveyor_actions::FieldError {
    error
        .errors
        .iter()
        .find(|entry| entry.code == code)
        .unwrap_or_else(|| panic!("no {code} refusal in {:?}", error.errors))
}

fn document_id(entry: &Value) -> Uuid {
    entry["document_id"]
        .as_str()
        .expect("a document id")
        .parse()
        .expect("a uuid")
}

fn document_ref<'a>(
    output: &'a Value,
    role: &str,
    persona: Option<&str>,
    format: &str,
) -> &'a Value {
    output["documents"]
        .as_array()
        .expect("documents is an array")
        .iter()
        .find(|entry| {
            let persona_matches = match persona {
                Some(want) => entry["persona"].as_str() == Some(want),
                None => true,
            };
            entry["role"].as_str() == Some(role)
                && entry["format"].as_str() == Some(format)
                && persona_matches
        })
        .unwrap_or_else(|| {
            panic!(
                "no {role}/{format}/{persona:?} document in {}",
                output["documents"]
            )
        })
}

async fn document_bytes(pg: &support::Pg, tenant: TenantId, id: Uuid) -> Vec<u8> {
    let mut tx = conveyor_store::begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the document read");
    let loaded =
        conveyor_actions::documents::actions::fetch_bytes(&mut tx, tenant, id, "scene_plan_test")
            .await
            .expect("fetch the stored document");
    tx.commit().await.expect("commit the document read");
    loaded.bytes
}

async fn document_count(pg: &support::Pg, tenant_id: Uuid) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM document WHERE tenant_id = $1")
        .bind(tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count the documents")
}

/// Run the real `media.run_gherkin` executor far enough to prove its parser accepted or refused
/// the rendered feature: parse and step/selector compile run before the target URL's egress
/// check, so an `egress_denied` error means the feature compiled.
async fn executor_error(feature: &str) -> String {
    let base = std::env::temp_dir().join(format!(
        "conveyor-scene-plan-{}-{}",
        std::process::id(),
        Uuid::now_v7().simple()
    ));
    let work_dir = base.join("work");
    let out_dir = base.join("out");
    std::fs::create_dir_all(&work_dir).expect("create the work directory");
    std::fs::create_dir_all(&out_dir).expect("create the out directory");
    let config = Config {
        service: "conveyor-scene-plan-test".to_owned(),
        work_dir,
        out_dir,
    };
    let params = json!({
        "feature": feature,
        "target_url": "https://app.example/start",
    });
    let error = conveyor_media::browser::gherkin::run(&params, &config)
        .await
        .expect_err("the executor refuses before opening a browser");
    let _ = std::fs::remove_dir_all(&base);
    error.to_string()
}

fn valid_plan() -> Value {
    json!({
        "films": [{
            "persona": "planner",
            "role": "Planner",
            "title": "Planner demo",
            "target_seconds": 60,
            "scenes": [
                {
                    "id": "SC-01",
                    "target_seconds": 30,
                    "url": "https://app.example/start",
                    "capability": "planning.orders",
                    "actions": [
                        "I open \"https://app.example/start\"",
                        "I expect to see \"Orders\""
                    ],
                    "selectors": ["start-button"],
                    "expected_state": "Orders visible",
                    "status": "gherkin_ready"
                },
                {
                    "id": "SC-02",
                    "target_seconds": 30,
                    "url": "https://app.example/orders",
                    "capability": "planning.confirm",
                    "actions": [
                        "I click \"#confirm\"",
                        "I expect to see \"Confirmed\""
                    ],
                    "selectors": ["confirm-button"],
                    "expected_state": "Order confirmed",
                    "status": "gherkin_ready"
                }
            ]
        }],
        "selectors": [
            {"id": "start-button", "selector": "#start", "status": "proven"},
            {"id": "confirm-button", "selector": "#confirm", "status": "proven"}
        ]
    })
}

/// SPL.1 — a valid film renders its scenes document and action manifest.
/// @verify=SPL.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn scene_list_renders_scenes_and_action_manifest() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let input = json!({
        "films": [{
            "persona": "planner",
            "role": "Planner",
            "title": "Planner demo",
            "target_seconds": 60,
            "scenes": [
                {
                    "id": "SC-01",
                    "target_seconds": 30,
                    "url": "https://app.example/start",
                    "capability": "planning.orders",
                    "actions": [
                        "I open \"https://app.example/start\"",
                        "I click \"#start\"",
                        "I expect to see \"Orders\""
                    ],
                    "selectors": ["start-button"],
                    "expected_state": "Orders list visible",
                    "status": "gherkin_ready",
                    "session": "planner-session"
                },
                {
                    "id": "SC-02",
                    "target_seconds": 30,
                    "url": "https://app.example/orders",
                    "capability": "planning.confirm",
                    "actions": [
                        "I click \"#confirm\"",
                        "I expect to see \"Confirmed\""
                    ],
                    "selectors": ["confirm-button"],
                    "expected_state": "Order confirmed",
                    "status": "gherkin_ready",
                    "session": "planner-session",
                    "depends_on": "SC-01"
                }
            ]
        }],
        "selectors": [
            {"id": "start-button", "selector": "#start", "status": "proven"},
            {"id": "confirm-button", "selector": "#confirm", "status": "proven"}
        ]
    });

    let output = call(&pg, &seeded, input)
        .await
        .expect("the valid plan runs");

    let timing = output["timing"].as_array().expect("timing is an array");
    assert_eq!(timing.len(), 1);
    assert_eq!(timing[0]["persona"], "planner");
    assert_eq!(timing[0]["target_seconds"], 60);
    assert_eq!(timing[0]["scenes_seconds"], 60);
    assert_eq!(timing[0]["matches"], json!(true));

    let scenes_ref = document_ref(&output, "scenes", None, "scenes_json");
    let scenes_bytes = document_bytes(&pg, seeded.tenant, document_id(scenes_ref)).await;
    let scenes_doc: Value = serde_json::from_slice(&scenes_bytes).expect("scenes document is JSON");
    let film_doc = &scenes_doc["films"][0];
    let scenes = film_doc["scenes"].as_array().expect("two scenes");
    assert_eq!(scenes.len(), 2);
    assert_eq!(scenes[0]["id"], "SC-01");
    assert_eq!(scenes[0]["url"], "https://app.example/start");
    assert_eq!(scenes[0]["actions"][1], "I click \"#start\"");
    assert_eq!(scenes[0]["selectors"][0], "start-button");
    assert_eq!(scenes[0]["status"], "gherkin_ready");
    assert_eq!(scenes[1]["id"], "SC-02");
    assert_eq!(scenes[1]["url"], "https://app.example/orders");
    assert_eq!(scenes[1]["status"], "gherkin_ready");
    assert_eq!(scenes_doc["timing"][0]["scenes_seconds"], 60);

    let action_ref = document_ref(&output, "action", Some("planner"), "action_manifest");
    let action_bytes = document_bytes(&pg, seeded.tenant, document_id(action_ref)).await;
    let manifest: Value = serde_json::from_slice(&action_bytes).expect("manifest is JSON");
    assert_eq!(manifest["request_options"]["viewport"]["width"], 1280);
    assert_eq!(manifest["request_options"]["viewport"]["height"], 720);
    assert_eq!(
        manifest["request_options"]["target_url"],
        "https://app.example/start"
    );
    let manifest_scenes = manifest["scenes"].as_array().expect("manifest scenes");
    let dependent = manifest_scenes
        .iter()
        .find(|scene| scene["id"] == "SC-02")
        .expect("dependent scene");
    let note = dependent["continuation_note"]
        .as_str()
        .expect("the continuation note");
    assert!(note.contains("single scenario"), "{note}");
    assert!(note.contains("SC-01"), "{note}");
    assert!(note.contains("planner-session"), "{note}");

    let feature_ref = document_ref(&output, "feature", Some("planner"), "runnable_feature");
    let feature =
        String::from_utf8(document_bytes(&pg, seeded.tenant, document_id(feature_ref)).await)
            .expect("feature is UTF-8");
    assert!(feature.starts_with("Feature: Planner demo\n"), "{feature}");
    assert_eq!(
        feature
            .lines()
            .filter(|line| line.contains("Scenario:"))
            .count(),
        1,
        "both scenes share one scenario: {feature}"
    );
}

/// SPL.2 — invalid scene input is refused by field, and nothing is written.
/// @verify=SPL.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn scene_plan_refuses_duplicate_budget_and_selector_ref_errors() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    // Duplicate scene id.
    let mut input = valid_plan();
    input["films"][0]["scenes"][1]["id"] = json!("SC-01");
    let error = call(&pg, &seeded, input)
        .await
        .expect_err("a duplicate scene id is refused");
    assert_eq!(error.status, 422, "{error:?}");
    let entry = has_error(&error, "duplicate_scene_id");
    assert_eq!(entry.field, "films.planner.scenes.SC-01.id");
    assert!(entry.detail.contains("SC-01"), "{}", entry.detail);

    // Wrong duration sum.
    let mut input = valid_plan();
    input["films"][0]["scenes"][1]["target_seconds"] = json!(20);
    let error = call(&pg, &seeded, input)
        .await
        .expect_err("a wrong duration sum is refused");
    assert_eq!(error.status, 422, "{error:?}");
    let entry = has_error(&error, "duration_mismatch");
    assert_eq!(entry.field, "films.planner.target_seconds");
    assert!(entry.detail.contains("planner"), "{}", entry.detail);
    assert!(entry.detail.contains("50"), "{}", entry.detail);
    assert!(entry.detail.contains("60"), "{}", entry.detail);

    // Unknown selector reference.
    let mut input = valid_plan();
    input["films"][0]["scenes"][1]["selectors"] = json!(["ghost-selector"]);
    let error = call(&pg, &seeded, input)
        .await
        .expect_err("an unknown selector reference is refused");
    assert_eq!(error.status, 422, "{error:?}");
    let entry = has_error(&error, "unknown_selector");
    assert_eq!(entry.field, "films.planner.scenes.SC-02.selectors");
    assert!(entry.detail.contains("SC-02"), "{}", entry.detail);
    assert!(entry.detail.contains("ghost-selector"), "{}", entry.detail);

    // A pending selector on a ready scene.
    let mut input = valid_plan();
    input["selectors"][0]["status"] = json!("pending");
    let error = call(&pg, &seeded, input)
        .await
        .expect_err("a pending selector on a ready scene is refused");
    assert_eq!(error.status, 422, "{error:?}");
    let entry = has_error(&error, "pending_selector_on_ready_scene");
    assert_eq!(entry.field, "films.planner.scenes.SC-01.selectors");
    assert!(entry.detail.contains("SC-01"), "{}", entry.detail);
    assert!(entry.detail.contains("start-button"), "{}", entry.detail);

    // An undeclared blocking gap.
    let mut input = valid_plan();
    input["films"][0]["scenes"][1]["status"] = json!("blocked_today");
    input["films"][0]["scenes"][1]["blocking_gap"] = json!("gap-missing");
    let error = call(&pg, &seeded, input)
        .await
        .expect_err("an undeclared blocking gap is refused");
    assert_eq!(error.status, 422, "{error:?}");
    let entry = has_error(&error, "undeclared_gap");
    assert_eq!(entry.field, "films.planner.scenes.SC-02.blocking_gap");
    assert!(entry.detail.contains("SC-02"), "{}", entry.detail);
    assert!(entry.detail.contains("gap-missing"), "{}", entry.detail);

    assert_eq!(
        document_count(&pg, seeded.tenant_id).await,
        0,
        "no scenes or action document is written for a refused plan"
    );
}

/// SPL.3 — ready scenes render a runnable feature, placeholders render from variables and a
/// missing variable is refused by name.
/// @verify=SPL.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ready_scenes_render_a_feature_and_placeholders_render() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let input = json!({
        "films": [{
            "persona": "planner",
            "role": "Planner",
            "title": "Planner demo {{day}}",
            "target_seconds": 90,
            "scenes": [
                {
                    "id": "SC-01",
                    "target_seconds": 30,
                    "url": "https://app.example/{{day}}/{{start}}",
                    "capability": "planning.start",
                    "actions": [
                        "I open \"https://app.example/{{day}}/{{start}}?email={{email}}\"",
                        "I click \"#start\"",
                        "I expect to see \"Welcome {{day}}\""
                    ],
                    "selectors": ["start-button"],
                    "expected_state": "Welcome {{day}}",
                    "status": "gherkin_ready",
                    "session": "shared"
                },
                {
                    "id": "SC-02",
                    "target_seconds": 30,
                    "url": "https://app.example/next",
                    "capability": "planning.next",
                    "actions": [
                        "I click \"#next\"",
                        "I expect to see \"Next step\""
                    ],
                    "selectors": ["next-button"],
                    "expected_state": "Next step",
                    "status": "gherkin_ready",
                    "session": "shared",
                    "depends_on": "SC-01"
                },
                {
                    "id": "SC-03",
                    "target_seconds": 30,
                    "url": "https://app.example/solo",
                    "capability": "planning.solo",
                    "actions": [
                        "I click \"#solo\"",
                        "I expect to see \"Solo\""
                    ],
                    "selectors": ["solo-button"],
                    "expected_state": "Solo",
                    "status": "gherkin_ready"
                }
            ]
        }],
        "selectors": [
            {"id": "start-button", "selector": "#start", "status": "proven"},
            {"id": "next-button", "selector": "#next", "status": "proven"},
            {"id": "solo-button", "selector": "#solo", "status": "proven"}
        ],
        "variables": {
            "day": "2026-12-15",
            "start": "09:00",
            "email": "ops@example.test"
        }
    });

    let output = call(&pg, &seeded, input.clone())
        .await
        .expect("placeholders render from the supplied variables");
    let feature_ref = document_ref(&output, "feature", Some("planner"), "runnable_feature");
    let feature =
        String::from_utf8(document_bytes(&pg, seeded.tenant, document_id(feature_ref)).await)
            .expect("feature is UTF-8");

    assert!(
        feature.contains("Feature: Planner demo 2026-12-15"),
        "{feature}"
    );
    let scenario_count = feature
        .lines()
        .filter(|line| line.trim_start().starts_with("Scenario:"))
        .count();
    assert_eq!(
        scenario_count, 2,
        "one shared scenario plus one solo: {feature}"
    );
    let shared_start = feature
        .find("Scenario: planner session shared")
        .expect("the shared session scenario");
    let shared_rest = &feature[shared_start..];
    let shared_block = match shared_rest.find("\n  Scenario:") {
        Some(end) => &shared_rest[..end],
        None => shared_rest,
    };
    assert!(shared_block.contains("# scene SC-01"), "{feature}");
    assert!(shared_block.contains("# scene SC-02"), "{feature}");
    assert!(shared_block.contains("I click \"#next\""), "{feature}");
    assert!(
        !feature.contains("{{"),
        "no placeholder survives: {feature}"
    );
    assert!(feature.contains("2026-12-15"), "{feature}");
    assert!(feature.contains("09:00"), "{feature}");
    assert!(feature.contains("ops@example.test"), "{feature}");
    for line in feature.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty()
            || trimmed.starts_with('#')
            || trimmed.starts_with('@')
            || trimmed.starts_with("Feature:")
            || trimmed.starts_with("Scenario:")
        {
            continue;
        }
        assert!(
            ["Given ", "When ", "Then ", "And ", "* "]
                .iter()
                .any(|keyword| trimmed.starts_with(keyword)),
            "unkeyworded step line {line:?} in\n{feature}"
        );
    }

    // The executor's own parser accepts the rendered feature: with a network target and no
    // allow_network it refuses at the egress check, which runs after parse and step compile.
    let executor_error = executor_error(&feature).await;
    assert!(
        executor_error.contains("egress_denied"),
        "the executor parsed the rendered feature: {executor_error}"
    );

    // And the media.run_gherkin action's request validation accepts it.
    let run = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            &seeded,
            "media.run_gherkin",
            json!({
                "feature": feature,
                "target_url": "file:///tmp/scene.html"
            }),
        ),
    )
    .await
    .expect("media.run_gherkin accepts the rendered feature");
    assert_eq!(run.status, 200, "{}", run.body);
    assert!(run.body["output"]["job_id"].is_string(), "{}", run.body);

    // A missing placeholder value is refused by name and writes no document.
    let before = document_count(&pg, seeded.tenant_id).await;
    let mut missing = input;
    missing["variables"] = json!({"day": "2026-12-15", "start": "09:00"});
    let error = call(&pg, &seeded, missing)
        .await
        .expect_err("a missing placeholder value is refused");
    assert_eq!(error.status, 422, "{error:?}");
    let entry = has_error(&error, "missing_variable");
    assert_eq!(entry.field, "variables.email");
    assert!(entry.detail.contains("email"), "{}", entry.detail);
    assert_eq!(
        document_count(&pg, seeded.tenant_id).await,
        before,
        "a refused plan writes no document"
    );
}

/// SPL.4 — blocked scenes stay specification-only and unsupported steps or selectors are refused
/// with their stable codes before any document is written.
/// @verify=SPL.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn blocked_scenes_stay_specification_only_and_bad_steps_are_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let blocked_input = json!({
        "films": [{
            "persona": "employee",
            "role": "Employee",
            "title": "Employee demo",
            "target_seconds": 20,
            "scenes": [{
                "id": "E-01",
                "target_seconds": 20,
                "url": "https://app.example/leave",
                "capability": "staff.leave",
                "actions": [
                    "I open \"https://app.example/leave\"",
                    "I click \"#request-leave\"",
                    "I expect to see \"Submitted\""
                ],
                "selectors": [],
                "expected_state": "Leave request submitted",
                "status": "blocked_today",
                "session": "employee-session",
                "blocking_gap": "gap-hr"
            }]
        }],
        "gaps": [{"id": "gap-hr", "description": "HR leave API is not deployed"}]
    });
    let output = call(&pg, &seeded, blocked_input)
        .await
        .expect("the blocked film is a valid specification-only plan");
    let documents = output["documents"]
        .as_array()
        .expect("documents is an array");
    assert!(
        !documents.iter().any(|entry| {
            entry["role"].as_str() == Some("feature")
                && entry["format"].as_str() == Some("runnable_feature")
        }),
        "no runnable feature for a blocked film: {output}"
    );
    let pending_ref = document_ref(
        &output,
        "feature",
        Some("employee"),
        "pending_specification",
    );
    let pending =
        String::from_utf8(document_bytes(&pg, seeded.tenant, document_id(pending_ref)).await)
            .expect("pending document is UTF-8");
    assert!(
        pending.lines().all(|line| line.starts_with('#')),
        "a comment-only pending document: {pending}"
    );
    assert!(pending.contains("# scene: E-01"), "{pending}");
    assert!(pending.contains("gap-hr"), "{pending}");
    assert!(
        pending.contains("HR leave API is not deployed"),
        "{pending}"
    );
    assert!(
        pending.contains("I open \"https://app.example/leave\""),
        "{pending}"
    );
    assert!(pending.contains("I click \"#request-leave\""), "{pending}");
    assert!(
        !pending
            .lines()
            .any(|line| line.trim_start().starts_with("Feature:")),
        "not a runnable Feature: {pending}"
    );
    let parse_error = executor_error(&pending).await;
    assert!(
        parse_error.contains("no Feature"),
        "the executor refuses the pending document: {parse_error}"
    );

    let before = document_count(&pg, seeded.tenant_id).await;

    let unsupported_step = json!({
        "films": [{
            "persona": "planner",
            "role": "Planner",
            "title": "Bad step",
            "target_seconds": 10,
            "scenes": [{
                "id": "SC-01",
                "target_seconds": 10,
                "url": "https://app.example/start",
                "capability": "planning.orders",
                "actions": [
                    "I open \"https://app.example/start\"",
                    "I drag \"#card\" onto \"#done\""
                ],
                "selectors": [],
                "status": "gherkin_ready"
            }]
        }]
    });
    let error = call(&pg, &seeded, unsupported_step)
        .await
        .expect_err("an unsupported step is refused");
    assert_eq!(error.status, 422, "{error:?}");
    let entry = has_error(&error, "step_not_supported");
    assert_eq!(entry.field, "films.planner.scenes.SC-01.actions");
    assert!(
        entry.detail.contains("I drag \"#card\" onto \"#done\""),
        "{}",
        entry.detail
    );
    assert_eq!(
        document_count(&pg, seeded.tenant_id).await,
        before,
        "no document is written for a refused step"
    );

    let compound_selector = json!({
        "films": [{
            "persona": "planner",
            "role": "Planner",
            "title": "Bad selector",
            "target_seconds": 10,
            "scenes": [{
                "id": "SC-01",
                "target_seconds": 10,
                "url": "https://app.example/start",
                "capability": "planning.orders",
                "actions": [
                    "I open \"https://app.example/start\"",
                    "I click \"div > p\""
                ],
                "selectors": [],
                "status": "gherkin_ready"
            }]
        }]
    });
    let error = call(&pg, &seeded, compound_selector)
        .await
        .expect_err("a compound selector is refused");
    assert_eq!(error.status, 422, "{error:?}");
    let entry = has_error(&error, "selector_not_supported");
    assert_eq!(entry.field, "films.planner.scenes.SC-01.actions");
    assert!(entry.detail.contains("div > p"), "{}", entry.detail);
    assert_eq!(
        document_count(&pg, seeded.tenant_id).await,
        before,
        "no document is written for a refused selector"
    );
}

fn readiness_input(dynamic_selector_status: &str) -> Value {
    json!({
        "films": [{
            "persona": "planner",
            "role": "Planner",
            "title": "Readiness demo",
            "target_seconds": 50,
            "scenes": [
                {
                    "id": "S-READY",
                    "target_seconds": 10,
                    "url": "https://app.example/ready",
                    "capability": "planning.ready",
                    "actions": [
                        "I open \"https://app.example/ready\"",
                        "I expect to see \"Ready\""
                    ],
                    "selectors": ["sel-ready"],
                    "expected_state": "Ready",
                    "status": "gherkin_ready",
                    "session": "s-ready"
                },
                {
                    "id": "S-DYN",
                    "target_seconds": 10,
                    "url": "https://app.example/dyn",
                    "capability": "planning.dynamic",
                    "actions": [
                        "I open \"https://app.example/dyn\"",
                        "I expect to see \"Dynamic\""
                    ],
                    "selectors": ["sel-dyn"],
                    "expected_state": "Dynamic",
                    "status": "gherkin_ready_dynamic",
                    "session": "s-dyn"
                },
                {
                    "id": "S-SYS",
                    "target_seconds": 10,
                    "url": "https://app.example/sys",
                    "capability": "system.report",
                    "actions": ["I expect to see \"System\""],
                    "selectors": [],
                    "expected_state": "System view",
                    "status": "system",
                    "session": "s-sys",
                    "blocking_gap": "gap-system"
                },
                {
                    "id": "S-MAN",
                    "target_seconds": 10,
                    "url": "https://app.example/manual",
                    "capability": "manual.check",
                    "actions": ["I expect to see \"Manual\""],
                    "selectors": [],
                    "expected_state": "Manual",
                    "status": "manual_only",
                    "session": "s-man",
                    "blocking_gap": "gap-manual"
                },
                {
                    "id": "S-BLOCK",
                    "target_seconds": 10,
                    "url": "https://app.example/blocked",
                    "capability": "planning.blocked",
                    "actions": [
                        "I open \"https://app.example/blocked\"",
                        "I expect to see \"Blocked\""
                    ],
                    "selectors": [],
                    "expected_state": "Blocked",
                    "status": "blocked_today",
                    "session": "s-block",
                    "blocking_gap": "gap-blocked"
                }
            ]
        }],
        "selectors": [
            {"id": "sel-ready", "selector": "#ready", "status": "proven"},
            {"id": "sel-dyn", "selector": "#dyn", "status": dynamic_selector_status}
        ],
        "gaps": [
            {"id": "gap-system", "description": "Report export runs as a system job"},
            {"id": "gap-manual", "description": "Manual check by the operator"},
            {"id": "gap-blocked", "description": "Blocked by the missing API"}
        ]
    })
}

/// SPL.5 — the readiness matrix and per-film status counts derive from scenes and selectors.
/// @verify=SPL.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn readiness_matrix_and_counts_derive_from_scenes_and_selectors() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let output = call(&pg, &seeded, readiness_input("proven"))
        .await
        .expect("the readiness matrix derives");
    let readiness_ref = document_ref(&output, "readiness", None, "readiness_json");
    let readiness_bytes = document_bytes(&pg, seeded.tenant, document_id(readiness_ref)).await;
    let readiness: Value =
        serde_json::from_slice(&readiness_bytes).expect("the readiness document is JSON");
    let matrix = readiness["matrix"].as_array().expect("matrix rows");
    assert_eq!(matrix.len(), 5);
    for row in matrix {
        assert_eq!(row["film"], "planner");
        assert!(
            row["capability"]
                .as_str()
                .is_some_and(|value| !value.is_empty()),
            "{row}"
        );
        assert!(
            row.as_object()
                .expect("a matrix row")
                .contains_key("blocking_gap"),
            "{row}"
        );
    }
    let blocked_row = matrix
        .iter()
        .find(|row| row["scene"] == "S-BLOCK")
        .expect("the blocked row");
    assert_eq!(blocked_row["blocking_gap"], "gap-blocked");
    assert_eq!(blocked_row["capability"], "planning.blocked");
    let system_row = matrix
        .iter()
        .find(|row| row["scene"] == "S-SYS")
        .expect("the system row");
    assert_eq!(system_row["blocking_gap"], "gap-system");
    let manual_row = matrix
        .iter()
        .find(|row| row["scene"] == "S-MAN")
        .expect("the manual row");
    assert_eq!(manual_row["blocking_gap"], "gap-manual");
    let ready_row = matrix
        .iter()
        .find(|row| row["scene"] == "S-READY")
        .expect("the ready row");
    assert!(ready_row["blocking_gap"].is_null());

    let film_counts = &readiness["films"][0]["counts"];
    assert_eq!(film_counts["gherkin_ready"], 1);
    assert_eq!(film_counts["gherkin_ready_dynamic"], 1);
    assert_eq!(film_counts["system"], 1);
    assert_eq!(film_counts["manual_only"], 1);
    assert_eq!(film_counts["blocked_today"], 1);
    assert_eq!(readiness["films"][0]["selectors"]["proven"], 2);
    assert_eq!(readiness["films"][0]["selectors"]["pending"], 0);
    assert_eq!(output["counts"][0]["counts"]["gherkin_ready_dynamic"], 1);

    // Turning the dynamic scene's referenced selector pending recomputes the matrix and counts.
    let changed = call(&pg, &seeded, readiness_input("pending"))
        .await
        .expect("the pending selector recomputes the matrix");
    let changed_ref = document_ref(&changed, "readiness", None, "readiness_json");
    let changed_bytes = document_bytes(&pg, seeded.tenant, document_id(changed_ref)).await;
    let readiness_after: Value =
        serde_json::from_slice(&changed_bytes).expect("the recomputed readiness document is JSON");
    let counts_after = &readiness_after["films"][0]["counts"];
    assert_eq!(counts_after["gherkin_ready"], 1);
    assert_eq!(counts_after["gherkin_ready_dynamic"], 0);
    assert_eq!(counts_after["blocked_today"], 2);
    assert_eq!(readiness_after["films"][0]["selectors"]["proven"], 1);
    assert_eq!(readiness_after["films"][0]["selectors"]["pending"], 1);
    assert_ne!(counts_after, film_counts);
    let dynamic_row = readiness_after["matrix"]
        .as_array()
        .expect("matrix rows")
        .iter()
        .find(|row| row["scene"] == "S-DYN")
        .expect("the dynamic row");
    assert_eq!(dynamic_row["declared_status"], "gherkin_ready_dynamic");
    assert_eq!(dynamic_row["status"], "blocked_today");
    assert!(
        dynamic_row["gaps"]
            .as_array()
            .expect("gaps")
            .iter()
            .any(|gap| gap.as_str().is_some_and(|text| text.contains("sel-dyn"))),
        "{dynamic_row}"
    );
    assert!(
        dynamic_row["blocking_gap"]
            .as_str()
            .is_some_and(|gap| gap.contains("sel-dyn")),
        "{dynamic_row}"
    );

    // A supplied summary that disagrees with the derived counts is refused by name.
    let before = document_count(&pg, seeded.tenant_id).await;
    let mut mismatched = readiness_input("proven");
    mismatched["summary"] = json!([{
        "persona": "planner",
        "counts": {
            "gherkin_ready": 1,
            "gherkin_ready_dynamic": 1,
            "system": 1,
            "manual_only": 1,
            "blocked_today": 0
        }
    }]);
    let error = call(&pg, &seeded, mismatched)
        .await
        .expect_err("a disagreeing summary is refused");
    assert_eq!(error.status, 422, "{error:?}");
    let entry = has_error(&error, "summary_mismatch");
    assert_eq!(entry.field, "summary.planner.counts.blocked_today");
    assert!(entry.detail.contains("planner"), "{}", entry.detail);
    assert_eq!(
        document_count(&pg, seeded.tenant_id).await,
        before,
        "a refused summary writes no document"
    );

    let mut matched = readiness_input("proven");
    matched["summary"] = json!([{
        "persona": "planner",
        "counts": {
            "gherkin_ready": 1,
            "gherkin_ready_dynamic": 1,
            "system": 1,
            "manual_only": 1,
            "blocked_today": 1
        }
    }]);
    call(&pg, &seeded, matched)
        .await
        .expect("a matching summary is accepted");
}

fn deterministic_input() -> Value {
    json!({
        "films": [{
            "persona": "planner",
            "role": "Planner",
            "title": "Deterministic demo",
            "target_seconds": 50,
            "scenes": [
                {
                    "id": "SC-01",
                    "target_seconds": 20,
                    "url": "https://app.example/start",
                    "capability": "planning.orders",
                    "actions": [
                        "I open \"https://app.example/start\"",
                        "I click \"#start\"",
                        "I expect to see \"Orders\""
                    ],
                    "selectors": ["start-button"],
                    "expected_state": "Orders visible",
                    "status": "gherkin_ready",
                    "session": "s"
                },
                {
                    "id": "SC-02",
                    "target_seconds": 20,
                    "url": "https://app.example/orders",
                    "capability": "planning.confirm",
                    "actions": [
                        "I click \"#confirm\"",
                        "I expect to see \"Confirmed\""
                    ],
                    "selectors": ["confirm-button"],
                    "expected_state": "Confirmed",
                    "status": "gherkin_ready",
                    "session": "s",
                    "depends_on": "SC-01"
                },
                {
                    "id": "SC-03",
                    "target_seconds": 10,
                    "url": "https://app.example/blocked",
                    "capability": "planning.blocked",
                    "actions": [
                        "I open \"https://app.example/blocked\"",
                        "I expect to see \"Blocked\""
                    ],
                    "selectors": [],
                    "expected_state": "Blocked",
                    "status": "blocked_today",
                    "session": "s-block",
                    "blocking_gap": "gap-api"
                }
            ]
        }],
        "selectors": [
            {"id": "start-button", "selector": "#start", "status": "proven"},
            {"id": "confirm-button", "selector": "#confirm", "status": "proven"}
        ],
        "gaps": [{"id": "gap-api", "description": "API endpoint is not deployed"}]
    })
}

async fn stored_document_bytes(
    pg: &support::Pg,
    seeded: &support::Seeded,
    entry: &Value,
) -> Vec<u8> {
    let id = document_id(entry);
    let content_hash = entry["content_hash"]
        .as_str()
        .expect("the output names a content hash");
    assert_eq!(content_hash.len(), 64, "{content_hash}");
    let fetched = document_bytes(pg, seeded.tenant, id).await;
    assert_eq!(
        conveyor_actions::spec::sha256_hex(&fetched),
        content_hash,
        "the hash is over the stored bytes"
    );
    let (kind, status, stored_hash, category): (String, String, Option<String>, Option<String>) =
        sqlx::query_as(
            "SELECT kind, status, content_hash, category FROM document WHERE tenant_id = $1 AND id = $2",
        )
        .bind(seeded.tenant_id)
        .bind(id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the stored document row");
    assert_eq!(kind, "export");
    assert_eq!(status, "active");
    assert_eq!(stored_hash.as_deref(), Some(content_hash));
    assert_eq!(category.as_deref(), Some("evidence"));
    assert_eq!(
        entry["size_bytes"].as_u64(),
        Some(fetched.len() as u64),
        "the output reports the stored byte length"
    );
    fetched
}

/// SPL.6 — emitted documents are stored with hashes and are deterministic across runs.
/// @verify=SPL.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn scene_plan_documents_are_stored_and_deterministic() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let first = call(&pg, &seeded, deterministic_input())
        .await
        .expect("the first run");
    let second = call(&pg, &seeded, deterministic_input())
        .await
        .expect("the second run");

    let first_docs = first["documents"].as_array().expect("documents");
    let second_docs = second["documents"].as_array().expect("documents");
    assert_eq!(first_docs.len(), second_docs.len());
    let roles: BTreeSet<&str> = first_docs
        .iter()
        .filter_map(|entry| entry["role"].as_str())
        .collect();
    for expected in ["scenes", "action", "feature", "readiness"] {
        assert!(
            roles.contains(expected),
            "role {expected} is stored: {roles:?}"
        );
    }
    let formats: BTreeSet<&str> = first_docs
        .iter()
        .filter_map(|entry| entry["format"].as_str())
        .collect();
    assert!(formats.contains("runnable_feature"));
    assert!(formats.contains("pending_specification"));

    type DocumentKey = (String, Option<String>, String);
    let key = |entry: &Value| -> DocumentKey {
        (
            entry["role"].as_str().unwrap_or_default().to_owned(),
            entry["persona"].as_str().map(str::to_owned),
            entry["format"].as_str().unwrap_or_default().to_owned(),
        )
    };
    let first_map: BTreeMap<DocumentKey, &Value> =
        first_docs.iter().map(|entry| (key(entry), entry)).collect();
    let second_map: BTreeMap<DocumentKey, &Value> = second_docs
        .iter()
        .map(|entry| (key(entry), entry))
        .collect();
    assert_eq!(
        first_map.len(),
        first_docs.len(),
        "document keys are unique"
    );
    assert_eq!(
        first_map.keys().collect::<Vec<_>>(),
        second_map.keys().collect::<Vec<_>>(),
        "both runs emit the same document set"
    );

    for (document_key, first_entry) in &first_map {
        let first_entry: &Value = first_entry;
        let second_entry: &Value = second_map
            .get(document_key)
            .expect("the same document in the second run");
        assert_ne!(
            document_id(first_entry),
            document_id(second_entry),
            "each run stores its own document row"
        );
        let first_bytes = stored_document_bytes(&pg, &seeded, first_entry).await;
        let second_bytes = stored_document_bytes(&pg, &seeded, second_entry).await;
        assert_eq!(
            first_bytes, second_bytes,
            "both runs produce byte-identical {document_key:?} documents"
        );
        assert_eq!(
            first_entry["content_hash"], second_entry["content_hash"],
            "both runs hash {document_key:?} identically"
        );
    }
}
