//! Unit 5 — a prompt recipe version is an eval subject.
//!
//! `evals.create` and `evals.update` parse a prompt subject's `<key>@<version>` pin with the
//! catalogue grammar and resolve it in the caller's tenant before any write. A missing, malformed,
//! foreign or non-active pin is a typed 422 on `prompt_ref`, never a constraint failure or a
//! cross-tenant read. A prompt subject's `entry_action` must be `completions.create`.

use crate::support;

use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

async fn prompt_subject(running: &support::Running, prompt_ref: Option<&str>) -> (u16, Value) {
    let mut input = json!({
        "name": "prompt subject",
        "purpose": "measure one pinned recipe",
        "subject_kind": "prompt",
        "entry_action": "completions.create",
    });
    if let Some(prompt_ref) = prompt_ref {
        input["prompt_ref"] = json!(prompt_ref);
    }
    running
        .invoke("evals.create", TOKEN, input, None, None, None)
        .await
}

fn field_codes(body: &Value) -> Vec<(String, String)> {
    body["errors"]
        .as_array()
        .map(|errors| {
            errors
                .iter()
                .map(|error| {
                    (
                        error["field"].as_str().unwrap_or_default().to_owned(),
                        error["code"].as_str().unwrap_or_default().to_owned(),
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

#[tokio::test]
async fn evals_create_and_update_validate_a_prompt_subject_pin() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    // ── create: absent, malformed and unresolved pins are refused on prompt_ref ─────────
    for (label, prompt_ref, code) in [
        ("absent", None, "required"),
        ("malformed", Some("prompt_audit"), "invalid_value"),
        ("uppercase key", Some("Prompt_Audit@1"), "invalid_value"),
        (
            "leading-zero version",
            Some("prompt_audit@01"),
            "invalid_value",
        ),
        ("unresolved", Some("missing_prompt@1"), "prompt_unresolved"),
    ] {
        let (status, body) = prompt_subject(&running, prompt_ref).await;
        assert_eq!(status, 422, "{label}: {body}");
        let errors = field_codes(&body);
        assert!(
            errors
                .iter()
                .any(|(field, got)| field == "prompt_ref" && got == code),
            "{label}: expected prompt_ref/{code}, got {errors:?} in {body}"
        );
    }

    // ── create: a built-in active recipe resolves and is stored canonically ────────────
    let (status, body) = prompt_subject(&running, Some("prompt_audit@1")).await;
    assert_eq!(status, 201, "{body}");
    let eval_id = body["output"]["id"].as_str().expect("eval id").to_owned();
    assert_eq!(body["output"]["subject_kind"], "prompt", "{body}");
    assert_eq!(body["output"]["prompt_ref"], "prompt_audit@1", "{body}");

    // ── update: a prompt subject must keep a valid, resolvable pin ─────────────────────
    for (label, prompt_ref, code) in [
        ("malformed", "prompt_audit", "invalid_value"),
        ("unresolved", "missing_prompt@1", "prompt_unresolved"),
        ("cleared", "", "required"),
    ] {
        let (status, body) = running
            .invoke(
                "evals.update",
                TOKEN,
                json!({ "id": eval_id, "prompt_ref": prompt_ref }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 422, "{label}: {body}");
        let errors = field_codes(&body);
        assert!(
            errors
                .iter()
                .any(|(field, got)| field == "prompt_ref" && got == code),
            "{label}: expected prompt_ref/{code}, got {errors:?} in {body}"
        );
    }

    let (status, body) = running
        .invoke(
            "evals.update",
            TOKEN,
            json!({ "id": eval_id, "prompt_ref": "copilot_system@1" }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["prompt_ref"], "copilot_system@1", "{body}");

    // ── resolution is in-tenant: a recipe that exists only in tenant A is absent to B ──
    let custom_id: Uuid = sqlx::query_scalar(
        "INSERT INTO prompt (tenant_id, key, version, status, title)
         VALUES ($1, 'tenant_a_only', 1, 'active', 'Tenant A only') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert a tenant-A-only recipe");
    assert_ne!(custom_id, Uuid::nil());

    support::seed(&pg, "dev-b", "bob", "Bob").await;
    let (status, body) = running
        .invoke(
            "evals.create",
            "dev:bob",
            json!({
                "name": "foreign prompt",
                "subject_kind": "prompt",
                "entry_action": "completions.create",
                "prompt_ref": "tenant_a_only@1",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    let errors = field_codes(&body);
    assert!(
        errors
            .iter()
            .any(|(field, code)| field == "prompt_ref" && code == "prompt_unresolved"),
        "a pin from another tenant must not resolve: {errors:?} in {body}"
    );

    running.shutdown().await;
}

#[tokio::test]
async fn evals_create_accepts_a_draft_prompt_pin_and_refuses_a_retired_one() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    // A draft version is a hillclimb candidate and may be bound to an eval.
    sqlx::query(
        "UPDATE prompt SET status = 'draft'
          WHERE tenant_id = $1 AND key = 'prompt_audit' AND version = 1",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("set the seeded recipe's status to draft");
    let (status, body) = prompt_subject(&running, Some("prompt_audit@1")).await;
    assert_eq!(status, 201, "a draft candidate pin must resolve: {body}");
    assert_eq!(body["output"]["prompt_ref"], "prompt_audit@1", "{body}");

    // A retired pin is still refused with the typed code, naming the status.
    sqlx::query(
        "UPDATE prompt SET status = 'retired'
          WHERE tenant_id = $1 AND key = 'prompt_audit' AND version = 1",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("set the seeded recipe's status to retired");
    let (status, body) = prompt_subject(&running, Some("prompt_audit@1")).await;
    assert_eq!(status, 422, "retired: {body}");
    let errors = field_codes(&body);
    assert!(
        errors
            .iter()
            .any(|(field, code)| field == "prompt_ref" && code == "prompt_not_active"),
        "retired: expected prompt_ref/prompt_not_active, got {errors:?} in {body}"
    );
    assert!(
        body.to_string().contains("retired"),
        "retired: the refusal names the status: {body}"
    );

    running.shutdown().await;
}

#[tokio::test]
async fn evals_update_accepts_a_draft_pin_and_refuses_a_retired_pin() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (status, body) = prompt_subject(&running, Some("prompt_audit@1")).await;
    assert_eq!(status, 201, "{body}");
    let eval_id = body["output"]["id"].as_str().expect("eval id").to_owned();

    // A draft pin is accepted as a candidate.
    sqlx::query(
        "UPDATE prompt SET status = 'draft'
          WHERE tenant_id = $1 AND key = 'prompt_audit' AND version = 1",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("set the seeded recipe's status to draft");
    let (status, body) = running
        .invoke(
            "evals.update",
            TOKEN,
            json!({ "id": eval_id, "prompt_ref": "prompt_audit@1" }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "a draft candidate pin is accepted: {body}");
    assert_eq!(body["output"]["prompt_ref"], "prompt_audit@1", "{body}");

    // An update that supplies a retired pin is refused with the typed code and names the status.
    sqlx::query(
        "UPDATE prompt SET status = 'retired'
          WHERE tenant_id = $1 AND key = 'prompt_audit' AND version = 1",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("set the seeded recipe's status to retired");
    let (status, body) = running
        .invoke(
            "evals.update",
            TOKEN,
            json!({ "id": eval_id, "prompt_ref": "prompt_audit@1" }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "retired: {body}");
    let errors = field_codes(&body);
    assert!(
        errors
            .iter()
            .any(|(field, code)| field == "prompt_ref" && code == "prompt_not_active"),
        "retired: expected prompt_ref/prompt_not_active, got {errors:?} in {body}"
    );
    assert!(
        body.to_string().contains("retired"),
        "retired: the refusal names the status: {body}"
    );

    // The stored pin is now retired. A name-only update OMITS `prompt_ref` — the payload the web
    // edit form sends when the operator did not change the pin — so the server keeps the stored
    // pin without re-validating it and the unrelated update succeeds.
    let (status, body) = running
        .invoke(
            "evals.update",
            TOKEN,
            json!({ "id": eval_id, "name": "renamed prompt subject" }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["name"], "renamed prompt subject", "{body}");
    assert_eq!(body["output"]["prompt_ref"], "prompt_audit@1", "{body}");

    let stored: Option<String> =
        sqlx::query_scalar("SELECT prompt_ref FROM eval WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(Uuid::parse_str(&eval_id).expect("eval uuid"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the stored prompt_ref");
    assert_eq!(
        stored.as_deref(),
        Some("prompt_audit@1"),
        "the retired stored pin survives an unrelated update"
    );

    running.shutdown().await;
}

#[tokio::test]
async fn evals_create_refuses_a_non_completions_entry_action_for_a_prompt_subject() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    // `evals.create` is a registered action, so the refusal is the prompt-subject rule and not
    // the unknown-action check.
    let (status, body) = running
        .invoke(
            "evals.create",
            TOKEN,
            json!({
                "name": "prompt subject with the wrong entry action",
                "subject_kind": "prompt",
                "entry_action": "evals.create",
                "prompt_ref": "prompt_audit@1",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    let errors = field_codes(&body);
    assert!(
        errors
            .iter()
            .any(|(field, code)| field == "entry_action" && code == "invalid_value"),
        "expected entry_action/invalid_value, got {errors:?} in {body}"
    );
    assert!(
        body.to_string().contains("completions.create"),
        "the refusal names the required entry action: {body}"
    );

    running.shutdown().await;
}

/// A prompt subject's compile produces a manifest on success; a fact-bearing recipe is refused
/// with the typed error before any manifest exists. (The runner records that manifest against the
/// eval run and its `(case, rep, attempt)` slot before the model call; the end-to-end assertion
/// lives in `apps/server/tests/eval_runner.rs`.)
#[tokio::test]
async fn a_prompt_subject_compiles_a_manifest_and_a_fact_bearing_recipe_yields_none() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let compiled = conveyor_actions::prompt::compile_for_audit_with_manifest(
        &pg.runtime,
        seeded.tenant,
        "prompt_audit@1",
    )
    .await
    .expect("a literal prompt subject compiles with its manifest");
    assert_eq!(compiled.manifest.policy["prompt_ref"], "prompt_audit@1");
    assert!(compiled.manifest.reconstructable);
    assert_eq!(
        compiled.manifest.budget["rendered_chars"],
        compiled.prompt.text.chars().count()
    );
    assert!(
        compiled.manifest.budget["blocks"].is_array(),
        "the manifest records the rendered block layout: {}",
        compiled.manifest.budget
    );

    match conveyor_actions::prompt::compile_for_audit_with_manifest(
        &pg.runtime,
        seeded.tenant,
        "agent@1",
    )
    .await
    {
        Err(conveyor_actions::prompt::PromptError::AuditNeedsRunFacts { reference, .. }) => {
            assert_eq!(reference, "agent@1");
        }
        other => panic!("a fact-bearing prompt subject must be refused, got {other:?}"),
    }
}
