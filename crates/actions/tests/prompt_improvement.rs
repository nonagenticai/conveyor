//! Prompt improvement closed loop — recipe updates and the activation eval-evidence gate.
//!
//! `prompt_recipes.update` copies a source version (draft, active or retired) into the next
//! draft, replacing only the supplied fields and enforcing `expected_version` when present.
//! `prompt_recipes.activate` verifies supplied eval evidence (a completed prompt eval run pinning
//! exactly this `<key>@<version>`, plus an approved eval sign-off when supplied) and refuses an
//! activation without it when the tenant's `prompt_improvement.require_eval` setting is true.

use crate::support;

use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

async fn fixture() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
}

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

fn error_code_is(body: &Value, code: &str) -> bool {
    body["type"].as_str().unwrap_or_default().ends_with(code)
}

fn recipe(key: &str, title: &str) -> Value {
    json!({
        "key": key,
        "title": title,
        "budget_chars": 4096,
        "prepare": {"mode": "deterministic"},
        "sections": [
            {
                "position": 1,
                "source_kind": "system",
                "required": true,
                "template": "You audit prompts."
            },
            {
                "position": 2,
                "source_kind": "memory",
                "selector": {"limit": 4}
            },
            {
                "position": 3,
                "source_kind": "knowledge",
                "selector": {"query": "the ticket"}
            }
        ]
    })
}

fn clean_recipe(key: &str) -> Value {
    json!({
        "key": key,
        "title": "Evidence gate recipe",
        "sections": [{
            "position": 1,
            "source_kind": "system",
            "required": true,
            "template": "You audit prompts."
        }]
    })
}

async fn create(running: &support::Running, body: Value) -> Value {
    let (status, response) = running
        .invoke("prompt_recipes.create", TOKEN, body, None, None, None)
        .await;
    assert_eq!(status, 201, "{response}");
    output(&response).clone()
}

async fn activate(running: &support::Running, key: &str, version: i32) -> (u16, Value) {
    running
        .invoke(
            "prompt_recipes.activate",
            TOKEN,
            json!({"key": key, "version": version}),
            None,
            None,
            None,
        )
        .await
}

async fn set_require_eval(pg: &support::Pg, tenant_id: Uuid, require: bool) {
    sqlx::query(
        "UPDATE tenant
            SET settings = settings || jsonb_build_object(
                'prompt_improvement',
                jsonb_build_object('require_eval', $2)
            )
          WHERE id = $1",
    )
    .bind(tenant_id)
    .bind(require)
    .execute(&pg.super_pool)
    .await
    .expect("set prompt_improvement.require_eval");
}

/// Insert an `eval` + `eval_version` + `eval_run` directly for the evidence gate tests.
async fn seed_eval_run(
    pg: &support::Pg,
    tenant_id: Uuid,
    subject_kind: &str,
    prompt_ref: Option<&str>,
    run_status: &str,
    environment: Value,
) -> (Uuid, Uuid) {
    let eval_id: Uuid = sqlx::query_scalar(
        "INSERT INTO eval (tenant_id, name, subject_kind, entry_action, prompt_ref)
         VALUES ($1, 'prompt evidence', $2, 'completions.create', $3)
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(subject_kind)
    .bind(prompt_ref)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert eval");
    let version_id: Uuid = sqlx::query_scalar(
        "INSERT INTO eval_version (tenant_id, eval_id, version, digest)
         VALUES ($1, $2, 1, 'evidence-digest')
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(eval_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert eval_version");
    let run_id: Uuid = sqlx::query_scalar(
        "INSERT INTO eval_run (tenant_id, eval_id, version_id, variant, status, environment)
         VALUES ($1, $2, $3, 'baseline', $4, $5)
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(eval_id)
    .bind(version_id)
    .bind(run_status)
    .bind(environment)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert eval_run");
    (eval_id, run_id)
}

/// Insert an eval sign-off row (`approval` carrying `eval_id`).
async fn seed_signoff(
    pg: &support::Pg,
    tenant_id: Uuid,
    eval_id: Uuid,
    gate: &str,
    status: &str,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, eval_id, gate, kind, status)
         VALUES ($1, $2, $3, 'eval', $4)
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(eval_id)
    .bind(gate)
    .bind(status)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert eval sign-off")
}

// ── prompt_recipes.update ─────────────────────────────────────────────────────────────────

/// @verify=PMP.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn update_creates_the_next_draft_from_an_active_source_and_copies_absent_fields() {
    let (_pg, running, _seeded) = fixture().await;
    let key = "update_copy";
    let v1 = create(&running, recipe(key, "Source title")).await;
    assert_eq!(v1["version"], 1);
    let (status, body) = activate(&running, key, 1).await;
    assert_eq!(status, 200, "{body}");

    let (status, body) = running
        .invoke(
            "prompt_recipes.update",
            TOKEN,
            json!({"key": key, "from_version": 1, "expected_version": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let v2 = output(&body);
    assert_eq!(v2["version"], 2);
    assert_eq!(text(v2, "status"), "draft");
    assert_eq!(text(v2, "key"), key);
    assert_eq!(text(v2, "title"), "Source title");
    assert_eq!(v2["budget_chars"], 4096);
    assert_eq!(v2["prepare"]["mode"], "deterministic");
    let sections = v2["sections"].as_array().expect("sections");
    assert_eq!(sections.len(), 3);
    assert_eq!(sections[1]["source_kind"], "memory");
    assert_eq!(sections[1]["selector"], json!({"limit": 4}));
    assert_eq!(sections[2]["selector"], json!({"query": "the ticket"}));

    // The source version is untouched.
    let (status, body) = running
        .invoke(
            "prompt_recipes.get",
            TOKEN,
            json!({"key": key, "version": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(text(output(&body), "status"), "active");
    assert_eq!(text(output(&body), "title"), "Source title");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn update_replaces_only_the_supplied_fields() {
    let (_pg, running, _seeded) = fixture().await;
    let key = "update_override";
    create(&running, recipe(key, "Source title")).await;
    let (status, body) = activate(&running, key, 1).await;
    assert_eq!(status, 200, "{body}");

    let (status, body) = running
        .invoke(
            "prompt_recipes.update",
            TOKEN,
            json!({
                "key": key,
                "from_version": 1,
                "title": "Changed title",
                "budget_chars": 1000,
                "prepare": {"mode": "deterministic", "compact": false},
                "sections": [{
                    "position": 1,
                    "source_kind": "system",
                    "required": true,
                    "template": "You audit prompts."
                }]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let v2 = output(&body);
    assert_eq!(v2["version"], 2);
    assert_eq!(text(v2, "status"), "draft");
    assert_eq!(text(v2, "title"), "Changed title");
    assert_eq!(v2["budget_chars"], 1000);
    assert_eq!(v2["prepare"]["mode"], "deterministic");
    assert_eq!(v2["prepare"]["compact"], false);
    let sections = v2["sections"].as_array().expect("sections");
    assert_eq!(sections.len(), 1);
    assert_eq!(sections[0]["source_kind"], "system");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn update_copies_a_retired_source_and_refuses_an_existing_draft_and_stale_expected_version() {
    let (_pg, running, _seeded) = fixture().await;

    // A retired source version is still a valid base for the next draft.
    let key = "update_retired";
    create(&running, recipe(key, "Retired source")).await;
    let (status, body) = activate(&running, key, 1).await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = running
        .invoke(
            "prompt_recipes.retire",
            TOKEN,
            json!({"key": key, "version": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = running
        .invoke(
            "prompt_recipes.update",
            TOKEN,
            json!({"key": key, "from_version": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(output(&body)["version"], 2);
    assert_eq!(text(output(&body), "status"), "draft");

    // One draft per key: a second update while v2 is a draft refuses prompt.draft_exists.
    let (status, body) = running
        .invoke(
            "prompt_recipes.update",
            TOKEN,
            json!({"key": key, "from_version": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert!(error_code_is(&body, "prompt.draft_exists"), "{body}");
    assert!(
        body["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("version 2"),
        "the conflict names the existing draft: {body}"
    );

    // `expected_version` refuses with `409 prompt.conflict` when the key's latest version moved.
    let key2 = "update_expected";
    create(&running, recipe(key2, "Expected")).await;
    let (status, body) = activate(&running, key2, 1).await;
    assert_eq!(status, 200, "{body}");
    create(&running, recipe(key2, "Expected v2")).await;
    let (status, body) = running
        .invoke(
            "prompt_recipes.update",
            TOKEN,
            json!({"key": key2, "from_version": 1, "expected_version": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert!(error_code_is(&body, "prompt.conflict"), "{body}");
    assert!(
        body["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("latest version 2"),
        "the conflict names the latest version: {body}"
    );
}

// ── activation eval-evidence gate ─────────────────────────────────────────────────────────

/// @verify=PMP.7
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn activation_requires_evidence_when_the_tenant_setting_is_on_and_validates_it() {
    let (pg, running, seeded) = fixture().await;
    let key = "evidence_gate";
    create(&running, clean_recipe(key)).await;
    set_require_eval(&pg, seeded.tenant_id, true).await;

    // No evidence: 422 eval_evidence_required, and the version stays a draft.
    let (status, body) = activate(&running, key, 1).await;
    assert_eq!(status, 422, "{body}");
    assert!(error_code_is(&body, "eval_evidence_required"), "{body}");
    let (status, body) = running
        .invoke(
            "prompt_recipes.get",
            TOKEN,
            json!({"key": key, "version": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(text(output(&body), "status"), "draft");

    // Evidence supplied: it is verified even though the tenant setting is on.
    let (other_eval, non_prompt_run) = seed_eval_run(
        &pg,
        seeded.tenant_id,
        "completions",
        None,
        "complete",
        json!({}),
    )
    .await;
    let (status, body) = running
        .invoke(
            "prompt_recipes.activate",
            TOKEN,
            json!({"key": key, "version": 1, "eval_run_id": non_prompt_run}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert!(error_code_is(&body, "eval_evidence_invalid"), "{body}");

    // A prompt eval pinning another version is refused.
    let (other_prompt_eval, other_prompt_run) = seed_eval_run(
        &pg,
        seeded.tenant_id,
        "prompt",
        Some("evidence_gate@2"),
        "complete",
        json!({"prompt": "evidence_gate@2"}),
    )
    .await;
    let (status, body) = running
        .invoke(
            "prompt_recipes.activate",
            TOKEN,
            json!({"key": key, "version": 1, "eval_run_id": other_prompt_run}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert!(error_code_is(&body, "eval_evidence_invalid"), "{body}");
    assert!(
        body["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("evidence_gate@2"),
        "the refusal names the run's resolved pin: {body}"
    );

    // A run that is not complete is refused.
    let (_incomplete_eval, incomplete_run) = seed_eval_run(
        &pg,
        seeded.tenant_id,
        "prompt",
        Some("evidence_gate@1"),
        "running",
        json!({"prompt": "evidence_gate@1"}),
    )
    .await;
    let (status, body) = running
        .invoke(
            "prompt_recipes.activate",
            TOKEN,
            json!({"key": key, "version": 1, "eval_run_id": incomplete_run}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert!(error_code_is(&body, "eval_evidence_invalid"), "{body}");

    // A completed prompt eval run pinning exactly this version passes the run check.
    let (eval_id, run_id) = seed_eval_run(
        &pg,
        seeded.tenant_id,
        "prompt",
        Some("evidence_gate@1"),
        "complete",
        json!({"prompt": "evidence_gate@1"}),
    )
    .await;

    // A sign-off from another eval is refused.
    let wrong_signoff =
        seed_signoff(&pg, seeded.tenant_id, other_eval, "eval_inputs", "approved").await;
    let (status, body) = running
        .invoke(
            "prompt_recipes.activate",
            TOKEN,
            json!({
                "key": key,
                "version": 1,
                "eval_run_id": run_id,
                "signoff_id": wrong_signoff
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert!(error_code_is(&body, "eval_evidence_invalid"), "{body}");

    // A pending sign-off on the right eval is not approved.
    let pending = seed_signoff(&pg, seeded.tenant_id, eval_id, "eval_inputs", "pending").await;
    let (status, body) = running
        .invoke(
            "prompt_recipes.activate",
            TOKEN,
            json!({
                "key": key,
                "version": 1,
                "eval_run_id": run_id,
                "signoff_id": pending
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert!(error_code_is(&body, "eval_evidence_invalid"), "{body}");
    assert!(
        body["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("not approved"),
        "{body}"
    );

    // A completed prompt run + an approved sign-off for its eval activates, and the verified
    // evidence is recorded on the activation's audit_event.
    let signoff_id = seed_signoff(&pg, seeded.tenant_id, eval_id, "eval_grading", "approved").await;
    let (status, body) = running
        .invoke(
            "prompt_recipes.activate",
            TOKEN,
            json!({
                "key": key,
                "version": 1,
                "eval_run_id": run_id,
                "signoff_id": signoff_id
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(text(output(&body), "status"), "active");

    let prompt_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM prompt WHERE tenant_id = $1 AND key = $2 AND version = 1",
    )
    .bind(seeded.tenant_id)
    .bind(key)
    .fetch_one(&pg.super_pool)
    .await
    .expect("prompt id");
    let (details,): (Value,) = sqlx::query_as(
        "SELECT details FROM audit_event
          WHERE tenant_id = $1 AND action = 'prompt_recipes.activate' AND resource_id = $2
          ORDER BY created_at DESC, id DESC LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .bind(prompt_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("activation audit event");
    assert_eq!(details["key"], json!(key));
    assert_eq!(details["version"], json!(1));
    assert_eq!(details["eval_run_id"], json!(run_id.to_string()));
    assert_eq!(details["signoff_id"], json!(signoff_id.to_string()));
    let _ = other_prompt_eval;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn supplied_evidence_is_validated_even_when_the_tenant_does_not_require_it() {
    let (pg, running, seeded) = fixture().await;
    let key = "evidence_optional";
    create(&running, clean_recipe(key)).await;

    // Absent tenant setting: no evidence needed and an invalid run is still refused.
    let (_eval_id, run_id) = seed_eval_run(
        &pg,
        seeded.tenant_id,
        "completions",
        None,
        "complete",
        json!({}),
    )
    .await;
    let (status, body) = running
        .invoke(
            "prompt_recipes.activate",
            TOKEN,
            json!({"key": key, "version": 1, "eval_run_id": run_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert!(error_code_is(&body, "eval_evidence_invalid"), "{body}");

    // Activation without evidence works under the default setting.
    let (status, body) = activate(&running, key, 1).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(text(output(&body), "status"), "active");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_reverted_climb_round_is_refused_as_activation_evidence_and_a_kept_round_is_accepted() {
    let (pg, running, seeded) = fixture().await;
    let key = "evidence_climb";
    create(&running, clean_recipe(key)).await;

    // A completed prompt run that a climb round reverted cannot evidence activating the recipe.
    let (_reverted_eval, reverted_run) = seed_eval_run(
        &pg,
        seeded.tenant_id,
        "prompt",
        Some("evidence_climb@1"),
        "complete",
        json!({"prompt": "evidence_climb@1"}),
    )
    .await;
    sqlx::query("UPDATE eval_run SET summary = $2 WHERE id = $1")
        .bind(reverted_run)
        .bind(json!({"decision": "revert", "reason": "held_out_flat"}))
        .execute(&pg.super_pool)
        .await
        .expect("mark the climb round reverted");
    let (status, body) = running
        .invoke(
            "prompt_recipes.activate",
            TOKEN,
            json!({"key": key, "version": 1, "eval_run_id": reverted_run}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert!(error_code_is(&body, "eval_evidence_invalid"), "{body}");
    let detail = body["detail"].as_str().unwrap_or_default();
    assert!(detail.contains("reverted climb round"), "{body}");
    assert!(detail.contains("held_out_flat"), "{body}");
    let (status, body) = running
        .invoke(
            "prompt_recipes.get",
            TOKEN,
            json!({"key": key, "version": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(text(output(&body), "status"), "draft");

    // A kept climb round is evidence like any other completed prompt run.
    let (_kept_eval, kept_run) = seed_eval_run(
        &pg,
        seeded.tenant_id,
        "prompt",
        Some("evidence_climb@1"),
        "complete",
        json!({"prompt": "evidence_climb@1"}),
    )
    .await;
    sqlx::query("UPDATE eval_run SET summary = $2 WHERE id = $1")
        .bind(kept_run)
        .bind(json!({"decision": "keep"}))
        .execute(&pg.super_pool)
        .await
        .expect("mark the climb round kept");
    let (status, body) = running
        .invoke(
            "prompt_recipes.activate",
            TOKEN,
            json!({"key": key, "version": 1, "eval_run_id": kept_run}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(text(output(&body), "status"), "active");
}
