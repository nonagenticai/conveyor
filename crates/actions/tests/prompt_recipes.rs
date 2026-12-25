//! S21 step 3 (#15) — the tenant recipe lifecycle over real HTTP.
//!
//! A version is created as a `draft`, activated (the previous active version is retired in the
//! same transaction), or retired. A new run resolves only an active pin. Every mutation is a
//! `prompts:write` action and leaves its ordinary `action_invocation` audit row; `discard` is
//! destructive and requires an approved gate for its exact `prompt/{key}/{version}` target. The
//! second activation of a version refuses, so two racing activations cannot both win.

use crate::support;

use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

use conveyor_actions::prompt::{PromptError, compile_for_audit};

const TOKEN: &str = "dev:alice";
const MEMBER: &str = "dev:member";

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

fn recipe(key: &str, title: &str) -> Value {
    json!({
        "key": key,
        "title": title,
        "sections": [
            {
                "position": 1,
                "source_kind": "system",
                "required": true,
                "template": "You are the tenant's agent."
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

async fn create(running: &support::Running, body: Value) -> Value {
    let (status, response) = running
        .invoke("prompt_recipes.create", TOKEN, body, None, None, None)
        .await;
    assert_eq!(status, 201, "{response}");
    output(&response).clone()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_version_is_a_draft_until_activated_and_activation_retires_the_previous_one() {
    let (pg, running, seeded) = fixture().await;
    let v1 = create(&running, recipe("agent_custom", "Tenant agent")).await;
    assert_eq!(text(&v1, "status"), "draft");
    assert_eq!(v1["version"], 1);
    assert_eq!(text(&v1, "key"), "agent_custom");

    // A draft is not what a run means by the key.
    let (status, body) = running
        .invoke(
            "prompt_recipes.get",
            TOKEN,
            json!({"key": "agent_custom"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{body}");

    let (status, body) = running
        .invoke(
            "prompt_recipes.activate",
            TOKEN,
            json!({"key": "agent_custom", "version": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(text(output(&body), "status"), "active");

    let (status, body) = running
        .invoke(
            "prompt_recipes.get",
            TOKEN,
            json!({"key": "agent_custom"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["version"], 1);

    // A second version is a new draft; the active version does not move until it is activated.
    let v2 = create(&running, recipe("agent_custom", "Tenant agent v2")).await;
    assert_eq!(text(&v2, "status"), "draft");
    assert_eq!(v2["version"], 2);
    let (_, body) = running
        .invoke(
            "prompt_recipes.get",
            TOKEN,
            json!({"key": "agent_custom"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(output(&body)["version"], 1, "v1 is still active: {body}");

    let (status, body) = running
        .invoke(
            "prompt_recipes.activate",
            TOKEN,
            json!({"key": "agent_custom", "version": 2}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(text(output(&body), "status"), "active");
    let (status, body) = running
        .invoke(
            "prompt_recipes.get",
            TOKEN,
            json!({"key": "agent_custom", "version": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(text(output(&body), "status"), "retired");

    let (status, body) = running
        .invoke(
            "prompt_recipes.retire",
            TOKEN,
            json!({"key": "agent_custom", "version": 2}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(text(output(&body), "status"), "retired");
    let (status, body) = running
        .invoke(
            "prompt_recipes.get",
            TOKEN,
            json!({"key": "agent_custom"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{body}");

    // A retired pin refuses before a model call, through the same resolver `agent.run` uses.
    match compile_for_audit(&pg.runtime, seeded.tenant, "agent_custom@1")
        .await
        .expect_err("a retired pin")
    {
        PromptError::Retired { reference, status } => {
            assert_eq!(reference, "agent_custom@1");
            assert_eq!(status, "retired");
        }
        other => panic!("expected Retired, got {other:?}"),
    }

    // Every mutation is in the ordinary audit ledger.
    for action in [
        "prompt_recipes.create",
        "prompt_recipes.activate",
        "prompt_recipes.retire",
    ] {
        let count: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM action_invocation
              WHERE tenant_id = $1 AND action = $2 AND outcome = 'ok'",
        )
        .bind(seeded.tenant_id)
        .bind(action)
        .fetch_one(&pg.super_pool)
        .await
        .expect("audit count");
        assert!(count >= 1, "{action} left no audit row");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn two_activations_of_one_version_race_to_one_win_and_one_refusal() {
    let (_pg, running, _seeded) = fixture().await;
    create(&running, recipe("agent_race", "Race")).await;
    let (status, body) = running
        .invoke(
            "prompt_recipes.activate",
            TOKEN,
            json!({"key": "agent_race", "version": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    create(&running, recipe("agent_race", "Race v2")).await;

    // Two activations of the SAME draft: the first wins, the second sees `active` and refuses.
    let first = running.invoke(
        "prompt_recipes.activate",
        TOKEN,
        json!({"key": "agent_race", "version": 2}),
        None,
        None,
        None,
    );
    let second = running.invoke(
        "prompt_recipes.activate",
        TOKEN,
        json!({"key": "agent_race", "version": 2}),
        None,
        None,
        None,
    );
    let ((first_status, first_body), (second_status, second_body)) = tokio::join!(first, second);
    let mut statuses = [first_status, second_status];
    statuses.sort_unstable();
    assert_eq!(
        statuses,
        [200, 409],
        "first={first_body} second={second_body}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_write_scope_is_admin_only_and_another_tenant_cannot_read_the_recipe() {
    let (pg, running, seeded) = fixture().await;
    let other = support::seed(&pg, "dev-b", "bob", "Bob").await;
    create(&running, recipe("agent_custom", "Tenant agent")).await;
    let (status, body) = running
        .invoke(
            "prompt_recipes.activate",
            TOKEN,
            json!({"key": "agent_custom", "version": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    // A member can read, but not author, the tenant's operator instructions.
    let mut tx = begin_scoped(&pg.owner, seeded.tenant).await.expect("scope");
    let member_id: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, email, display_name)
         VALUES ($1, 'member@dev.invalid', 'Member')
         ON CONFLICT (oidc_subject) WHERE oidc_subject IS NOT NULL
         DO UPDATE SET display_name = excluded.display_name
         RETURNING id",
    )
    .bind(MEMBER)
    .fetch_one(&mut *tx)
    .await
    .expect("insert member");
    sqlx::query(
        "INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'member')
         ON CONFLICT (tenant_id, user_id) DO NOTHING",
    )
    .bind(seeded.tenant_id)
    .bind(member_id)
    .execute(&mut *tx)
    .await
    .expect("member membership");
    tx.commit().await.expect("commit");

    let (status, body) = running
        .invoke(
            "prompt_recipes.create",
            MEMBER,
            recipe("agent_member", "Member attempt"),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 403, "{body}");
    let (status, body) = running
        .invoke(
            "prompt_recipes.get",
            MEMBER,
            json!({"key": "agent_custom"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "a read is open: {body}");

    // Another tenant's catalogue does not contain the key.
    let (status, body) = running
        .invoke(
            "prompt_recipes.get",
            "dev:bob",
            json!({"key": "agent_custom"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "tenant b sees nothing: {body}");
    assert_ne!(other.tenant_id, seeded.tenant_id);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn whole_prompt_budget_round_trips() {
    let (_pg, running, _seeded) = fixture().await;

    let mut body = recipe("agent_budget", "Budgeted agent");
    body["budget_chars"] = json!(4096);
    let created = create(&running, body).await;
    assert_eq!(created["budget_chars"], 4096, "{created}");

    let (status, response) = running
        .invoke(
            "prompt_recipes.get",
            TOKEN,
            json!({"key": "agent_budget", "version": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{response}");
    assert_eq!(output(&response)["budget_chars"], 4096, "{response}");

    // One draft per key: the v1 draft must be active before v2 can be created.
    let (status, response) = running
        .invoke(
            "prompt_recipes.activate",
            TOKEN,
            json!({"key": "agent_budget", "version": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{response}");

    // A version is immutable: changing the ceiling is the next version, not an edit in place.
    let mut body = recipe("agent_budget", "Budgeted agent v2");
    body["budget_chars"] = json!(1024);
    let updated = create(&running, body).await;
    assert_eq!(updated["version"], 2);
    assert_eq!(updated["budget_chars"], 1024, "{updated}");
    let (status, response) = running
        .invoke(
            "prompt_recipes.get",
            TOKEN,
            json!({"key": "agent_budget", "version": 2}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{response}");
    assert_eq!(output(&response)["budget_chars"], 1024, "{response}");

    // A ceiling of zero is a client fault, not a stored unbounded recipe.
    let mut body = recipe("agent_budget_zero", "Zero budget");
    body["budget_chars"] = json!(0);
    let (status, response) = running
        .invoke("prompt_recipes.create", TOKEN, body, None, None, None)
        .await;
    assert_eq!(status, 422, "{response}");
    assert!(
        response["errors"].as_array().is_some_and(|rows| rows
            .iter()
            .any(|row| row["field"] == "budget_chars" && row["code"] == "invalid_value")),
        "{response}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_selector_is_validated_for_its_source_and_unknown_members_are_refused() {
    let (_pg, running, _seeded) = fixture().await;
    let mut body = recipe("agent_selector", "Selector");
    body["sections"][1]["selector"] = json!({"limit": 0});
    let (status, response) = running
        .invoke("prompt_recipes.create", TOKEN, body, None, None, None)
        .await;
    assert_eq!(status, 422, "{response}");
    assert!(
        response["errors"].as_array().is_some_and(|rows| rows
            .iter()
            .any(|row| row["field"] == "sections[1].selector")),
        "{response}"
    );

    let mut body = recipe("agent_selector", "Selector");
    body["sections"][2]["selector"] = json!({"query": "x", "unknown": true});
    let (status, response) = running
        .invoke("prompt_recipes.create", TOKEN, body, None, None, None)
        .await;
    assert_eq!(status, 422, "{response}");

    let mut body = recipe("agent_selector", "Selector");
    body["sections"][0]["selector"] = json!({"query": "not for system"});
    let (status, response) = running
        .invoke("prompt_recipes.create", TOKEN, body, None, None, None)
        .await;
    assert_eq!(status, 422, "{response}");

    let mut body = recipe("agent_selector", "Selector");
    body["sections"][0]["selector"] = json!("not an object");
    let (status, response) = running
        .invoke("prompt_recipes.create", TOKEN, body, None, None, None)
        .await;
    assert_eq!(status, 422, "{response}");
    assert!(
        response["errors"]
            .as_array()
            .is_some_and(|rows| rows.iter().any(|row| {
                row["field"] == "sections[0].selector"
                    && row["detail"]
                        .as_str()
                        .is_some_and(|detail| detail.contains("must be an object"))
            })),
        "{response}"
    );
}

// ── S21 step 11 (issue #697): the recipe's character ceiling is authored, not raw SQL ──────

/// One literal-only recipe body with a whole-prompt ceiling.
fn budget_recipe(key: &str, budget: Option<i64>) -> Value {
    let mut body = json!({
        "key": key,
        "title": "Budgeted recipe",
        "sections": [{
            "position": 1,
            "source_kind": "system",
            "required": true,
            "template": "You audit prompts."
        }]
    });
    if let Some(budget) = budget {
        body["budget_chars"] = json!(budget);
    }
    body
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_recipe_budget_is_written_and_refuses_measured() {
    let (pg, running, seeded) = fixture().await;

    let created = create(&running, budget_recipe("p3_tight", Some(5))).await;
    assert_eq!(
        output(&created)["budget_chars"],
        json!(5),
        "the ceiling is on the created version: {created}"
    );
    let (status, body) = running
        .invoke(
            "prompt_recipes.activate",
            TOKEN,
            json!({"key": "p3_tight", "version": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    let refused = compile_for_audit(&pg.runtime, seeded.tenant, "p3_tight@1")
        .await
        .expect_err("the authored ceiling refuses with the measured size");
    match refused {
        PromptError::BudgetExceeded {
            limit, measured, ..
        } => {
            assert_eq!(limit, 5);
            assert!(
                measured > limit,
                "measured {measured} over a ceiling of {limit}"
            );
        }
        other => panic!("expected BudgetExceeded, got {other:?}"),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_new_version_changes_the_ceiling() {
    let (pg, running, seeded) = fixture().await;
    let created = create(&running, budget_recipe("p3_raise", Some(5))).await;
    assert_eq!(output(&created)["budget_chars"], json!(5));
    // One draft per key (migration 0062): the tight version is activated before the next is
    // authored, and the new version then replaces it on activation.
    let (status, body) = running
        .invoke(
            "prompt_recipes.activate",
            TOKEN,
            json!({"key": "p3_raise", "version": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let created = create(&running, budget_recipe("p3_raise", Some(10_000))).await;
    assert_eq!(
        output(&created)["version"],
        json!(2),
        "a create is the next version: {created}"
    );
    let (status, body) = running
        .invoke(
            "prompt_recipes.activate",
            TOKEN,
            json!({"key": "p3_raise", "version": 2}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let compiled = compile_for_audit(&pg.runtime, seeded.tenant, "p3_raise@2")
        .await
        .expect("the raised ceiling compiles");
    assert!(compiled.text.contains("You audit prompts."));
    assert_eq!(
        compiled.sha256.len(),
        64,
        "the compiled identity is a sha256"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_zero_budget_is_refused() {
    let (_pg, running, _seeded) = fixture().await;
    let recipe = budget_recipe("p3_zero", Some(0));
    let (status, body) = running
        .invoke("prompt_recipes.create", TOKEN, recipe, None, None, None)
        .await;
    assert_eq!(status, 422, "a ceiling of 0 is not a ceiling: {body}");
}

// ── Unit 1: activation gate, diff, discard, draft conflict ────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
// @verify=PROMPT-U1
async fn activating_a_draft_with_a_high_finding_refuses_until_acknowledged() {
    let (pg, running, seeded) = fixture().await;
    let template = "Think step by step and answer.";
    let created = create(
        &running,
        json!({
            "key": "gate_recipe",
            "title": "Gated recipe",
            "sections": [{
                "position": 1,
                "source_kind": "system",
                "required": true,
                "template": template
            }]
        }),
    )
    .await;
    assert_eq!(created["version"], 1);

    // Without acknowledgement the high-confidence finding refuses with 422 and names the section.
    let (status, body) = running
        .invoke(
            "prompt_recipes.activate",
            TOKEN,
            json!({"key": "gate_recipe", "version": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert!(
        body["type"]
            .as_str()
            .unwrap_or_default()
            .ends_with("prompt_audit_findings"),
        "{body}"
    );
    assert!(
        body["errors"].as_array().is_some_and(|rows| rows
            .iter()
            .any(|row| { row["field"] == "sections[0]" && row["code"] == "1d" })),
        "the error names the section field and the pattern code: {body}"
    );
    let status_after_refusal: String = sqlx::query_scalar(
        "SELECT status FROM prompt WHERE tenant_id = $1 AND key = 'gate_recipe' AND version = 1",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read status");
    assert_eq!(status_after_refusal, "draft", "a refusal activates nothing");

    // Acknowledging activates and records the overridden findings in audit_event.
    let (status, body) = running
        .invoke(
            "prompt_recipes.activate",
            TOKEN,
            json!({"key": "gate_recipe", "version": 1, "acknowledge_findings": true}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(text(output(&body), "status"), "active");

    let prompt_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM prompt WHERE tenant_id = $1 AND key = 'gate_recipe' AND version = 1",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("prompt id");
    let (resource_type, details): (Option<String>, Value) = sqlx::query_as(
        "SELECT resource_type, details FROM audit_event
          WHERE tenant_id = $1 AND action = 'prompt_recipes.activate' AND resource_id = $2
          ORDER BY created_at DESC, id DESC LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .bind(prompt_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("acknowledgement audit event");
    assert_eq!(resource_type.as_deref(), Some("prompt"));
    assert_eq!(details["key"], "gate_recipe");
    assert_eq!(details["version"], 1);
    let findings = details["findings"].as_array().expect("findings array");
    assert_eq!(findings.len(), 1, "{details}");
    assert_eq!(findings[0]["location"], "recipe:gate_recipe@1#1");
    assert_eq!(findings[0]["pattern"], "1d");
    assert_eq!(findings[0]["confidence"], "high");
    assert_eq!(
        findings[0]["section_sha256"],
        json!(conveyor_actions::spec::sha256_hex(template.as_bytes()))
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_clean_activation_writes_no_acknowledgement_audit_event() {
    let (pg, running, seeded) = fixture().await;
    create(&running, budget_recipe("clean_activation", None)).await;

    let (status, body) = running
        .invoke(
            "prompt_recipes.activate",
            TOKEN,
            json!({"key": "clean_activation", "version": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(text(output(&body), "status"), "active");

    let ack_events: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM audit_event
          WHERE tenant_id = $1 AND action = 'prompt_recipes.activate'
            AND resource_type = 'prompt'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count ack events");
    assert_eq!(
        ack_events, 0,
        "an activation with no blocking findings acknowledges nothing"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn reactivating_a_retired_version_runs_the_same_gate_only_when_blocking() {
    let (pg, running, seeded) = fixture().await;

    // Blocking recipe: activate with acknowledgement, retire, then re-activate.
    let template = "Think step by step and answer.";
    create(
        &running,
        json!({
            "key": "retired_gate",
            "title": "Retired gate",
            "sections": [{
                "position": 1,
                "source_kind": "system",
                "required": true,
                "template": template
            }]
        }),
    )
    .await;
    let (status, body) = running
        .invoke(
            "prompt_recipes.activate",
            TOKEN,
            json!({"key": "retired_gate", "version": 1, "acknowledge_findings": true}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = running
        .invoke(
            "prompt_recipes.retire",
            TOKEN,
            json!({"key": "retired_gate", "version": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(text(output(&body), "status"), "retired");

    // A retired version with a blocking finding is refused without acknowledgement.
    let (status, body) = running
        .invoke(
            "prompt_recipes.activate",
            TOKEN,
            json!({"key": "retired_gate", "version": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert!(
        body["type"]
            .as_str()
            .unwrap_or_default()
            .ends_with("prompt_audit_findings"),
        "{body}"
    );
    let prompt_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM prompt WHERE tenant_id = $1 AND key = 'retired_gate' AND version = 1",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("prompt id");
    let status_after_refusal: String =
        sqlx::query_scalar("SELECT status FROM prompt WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(prompt_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("read status");
    assert_eq!(
        status_after_refusal, "retired",
        "a refusal activates nothing"
    );

    // Acknowledging re-activates it and records a second acknowledgement event.
    let (status, body) = running
        .invoke(
            "prompt_recipes.activate",
            TOKEN,
            json!({"key": "retired_gate", "version": 1, "acknowledge_findings": true}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(text(output(&body), "status"), "active");
    let ack_events: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM audit_event
          WHERE tenant_id = $1 AND action = 'prompt_recipes.activate' AND resource_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(prompt_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count ack events");
    assert_eq!(ack_events, 2, "both acknowledged activations are recorded");

    // A clean recipe re-activates from retired with no acknowledgement and no ack event.
    create(&running, budget_recipe("retired_clean", None)).await;
    for (action, label, expected) in [
        ("prompt_recipes.activate", "activate", 200_u16),
        ("prompt_recipes.retire", "retire", 200_u16),
        ("prompt_recipes.activate", "re-activate", 200_u16),
    ] {
        let (status, body) = running
            .invoke(
                action,
                TOKEN,
                json!({"key": "retired_clean", "version": 1}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, expected, "{label}: {body}");
    }
    let clean_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM prompt WHERE tenant_id = $1 AND key = 'retired_clean' AND version = 1",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("clean prompt id");
    let clean_events: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM audit_event
          WHERE tenant_id = $1 AND action = 'prompt_recipes.activate' AND resource_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(clean_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count clean ack events");
    assert_eq!(
        clean_events, 0,
        "a clean retired→active activation acknowledges nothing"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn acknowledging_many_findings_caps_the_audit_event_details() {
    let (pg, running, seeded) = fixture().await;
    let sections: Vec<Value> = (1..=60)
        .map(|position| {
            json!({
                "position": position,
                "source_kind": "system",
                "required": false,
                "template": "Think step by step."
            })
        })
        .collect();
    create(
        &running,
        json!({
            "key": "many_findings",
            "title": "Many findings",
            "sections": sections
        }),
    )
    .await;

    let (status, body) = running
        .invoke(
            "prompt_recipes.activate",
            TOKEN,
            json!({"key": "many_findings", "version": 1, "acknowledge_findings": true}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 200,
        "60 blocking findings are acknowledged without overflowing the audit details: {body}"
    );
    assert_eq!(text(output(&body), "status"), "active");

    let prompt_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM prompt WHERE tenant_id = $1 AND key = 'many_findings' AND version = 1",
    )
    .bind(seeded.tenant_id)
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
    .expect("acknowledgement audit event");
    let findings = details["findings"].as_array().expect("findings array");
    assert_eq!(
        findings.len(),
        20,
        "the persisted list is capped: {details}"
    );
    assert_eq!(details["findings_total"], 60);
    assert_eq!(details["findings_omitted"], 40);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn diff_reports_exactly_the_changed_added_removed_and_unchanged_sections() {
    let (_pg, running, _seeded) = fixture().await;
    let v1 = json!({
        "key": "diff_recipe",
        "title": "Diff recipe",
        "budget_chars": 1000,
        "sections": [
            {"position": 1, "source_kind": "system", "required": true, "template": "line one"},
            {"position": 2, "source_kind": "memory", "selector": {"limit": 4}},
            {"position": 3, "source_kind": "role"},
            {"position": 4, "source_kind": "system", "template": "old section"}
        ]
    });
    create(&running, v1).await;
    let (status, body) = running
        .invoke(
            "prompt_recipes.activate",
            TOKEN,
            json!({"key": "diff_recipe", "version": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    let v2 = json!({
        "key": "diff_recipe",
        "title": "Diff recipe v2",
        "budget_chars": 2000,
        "sections": [
            {"position": 1, "source_kind": "system", "required": true, "template": "line two"},
            {"position": 2, "source_kind": "memory", "selector": {"limit": 4}},
            {"position": 3, "source_kind": "knowledge", "selector": {"query": "x"}},
            {"position": 5, "source_kind": "system", "template": "new section"}
        ]
    });
    create(&running, v2).await;

    let (status, body) = running
        .invoke(
            "prompt_recipes.diff",
            TOKEN,
            json!({"key": "diff_recipe", "from_version": 1, "to_version": 2}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let diff = output(&body);
    assert_eq!(diff["from_version"], 1);
    assert_eq!(diff["to_version"], 2);
    assert_eq!(diff["changes"], json!(["title", "budget_chars"]));
    let sections = diff["sections"].as_array().expect("sections array");
    let at = |position: i32| {
        sections
            .iter()
            .find(|section| section["position"] == position)
            .unwrap_or_else(|| panic!("position {position} missing in {diff}"))
    };
    assert_eq!(at(1)["status"], "changed");
    assert_eq!(at(1)["changes"], json!(["template"]));
    assert_eq!(at(2)["status"], "unchanged");
    assert_eq!(at(2)["changes"], json!([]));
    assert_eq!(at(3)["status"], "changed");
    assert_eq!(at(3)["changes"], json!(["source_kind", "selector"]));
    assert_eq!(at(4)["status"], "removed");
    assert_eq!(at(5)["status"], "added");

    // Either missing version is a 404.
    let (status, body) = running
        .invoke(
            "prompt_recipes.diff",
            TOKEN,
            json!({"key": "diff_recipe", "from_version": 1, "to_version": 99}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{body}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn discard_removes_only_a_draft_and_refuses_active_or_retired() {
    let (pg, running, seeded) = fixture().await;
    create(&running, budget_recipe("discard_recipe", None)).await;

    let (status, body) = running
        .invoke_gated(
            &pg,
            seeded.tenant,
            "prompt_recipes.discard",
            TOKEN,
            json!({"key": "discard_recipe", "version": 1}),
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = running
        .invoke(
            "prompt_recipes.get",
            TOKEN,
            json!({"key": "discard_recipe", "version": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "the draft is gone: {body}");

    // The key is free again: a new create starts at version 1.
    let recreated = create(&running, budget_recipe("discard_recipe", None)).await;
    assert_eq!(recreated["version"], 1);
    let (status, body) = running
        .invoke(
            "prompt_recipes.activate",
            TOKEN,
            json!({"key": "discard_recipe", "version": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    // An active version cannot be discarded.
    let (status, body) = running
        .invoke_gated(
            &pg,
            seeded.tenant,
            "prompt_recipes.discard",
            TOKEN,
            json!({"key": "discard_recipe", "version": 1}),
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert!(
        body["type"]
            .as_str()
            .unwrap_or_default()
            .ends_with("prompt.not_draft"),
        "{body}"
    );

    // A retired version cannot be discarded either.
    let (status, body) = running
        .invoke(
            "prompt_recipes.retire",
            TOKEN,
            json!({"key": "discard_recipe", "version": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = running
        .invoke_gated(
            &pg,
            seeded.tenant,
            "prompt_recipes.discard",
            TOKEN,
            json!({"key": "discard_recipe", "version": 1}),
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_second_create_for_a_key_is_the_typed_draft_exists_conflict() {
    let (_pg, running, _seeded) = fixture().await;
    create(&running, budget_recipe("conflict_recipe", None)).await;
    let (status, body) = running
        .invoke(
            "prompt_recipes.create",
            TOKEN,
            budget_recipe("conflict_recipe", None),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert!(
        body["type"]
            .as_str()
            .unwrap_or_default()
            .ends_with("prompt.draft_exists"),
        "{body}"
    );
    assert!(
        body["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("version 1")),
        "the conflict names the existing draft: {body}"
    );
}

// ── Unit 4: catalogue hardening (budget bound, duplicate sections) ─────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_budget_over_i32_max_is_a_typed_422_not_a_500() {
    let (_pg, running, _seeded) = fixture().await;

    // u32 is wider than the stored `int` column: the action refuses before Postgres `22003`
    // can turn it into a 500.
    let mut body = budget_recipe("p3_too_big", None);
    body["budget_chars"] = json!(2_147_483_648_u64);
    let (status, response) = running
        .invoke("prompt_recipes.create", TOKEN, body, None, None, None)
        .await;
    assert_eq!(status, 422, "{response}");
    assert!(
        response["errors"].as_array().is_some_and(|rows| rows
            .iter()
            .any(|row| row["field"] == "budget_chars" && row["code"] == "invalid_value")),
        "{response}"
    );

    // The section ceiling carries the same bound and names its section.
    let mut body = budget_recipe("p3_section_too_big", None);
    body["sections"][0]["budget_chars"] = json!(2_147_483_648_u64);
    let (status, response) = running
        .invoke("prompt_recipes.create", TOKEN, body, None, None, None)
        .await;
    assert_eq!(status, 422, "{response}");
    assert!(
        response["errors"]
            .as_array()
            .is_some_and(|rows| rows
                .iter()
                .any(|row| row["field"] == "sections[0].budget_chars"
                    && row["code"] == "invalid_value")),
        "{response}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_duplicate_memory_or_knowledge_section_is_refused() {
    let (_pg, running, _seeded) = fixture().await;

    for (key, source_kind, selector) in [
        ("agent_dup_memory", "memory", json!({"limit": 2})),
        (
            "agent_dup_knowledge",
            "knowledge",
            json!({"query": "another"}),
        ),
    ] {
        let mut body = recipe(key, "Duplicate section");
        body["sections"]
            .as_array_mut()
            .expect("sections")
            .push(json!({
                "position": 4,
                "source_kind": source_kind,
                "selector": selector
            }));
        let (status, response) = running
            .invoke("prompt_recipes.create", TOKEN, body, None, None, None)
            .await;
        assert_eq!(status, 422, "{response}");
        assert!(
            response["errors"].as_array().is_some_and(|rows| rows
                .iter()
                .any(|row| row["field"] == "sections" && row["code"] == "duplicate")),
            "{response}"
        );
    }
}

// ── Unit 5: list keyset pagination, lineage note on activation ─────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn list_pages_by_keyset_and_returns_a_cursor_only_when_more_rows_exist() {
    let (pg, running, seeded) = fixture().await;
    // Clear the fixture's built-in prompts for this tenant so the keyset fixture below is the
    // whole catalogue: the seeded keys (agent, copilot_system, prompt_audit) would otherwise
    // precede and interleave with the list_* keys. prompt_section cascades on prompt delete.
    sqlx::query("DELETE FROM prompt WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .execute(&pg.super_pool)
        .await
        .expect("clear the seeded prompt catalogue");
    // key ASC, version DESC: [list_alpha@2, list_alpha@1, list_beta@1, list_gamma@1].
    create(&running, budget_recipe("list_alpha", None)).await;
    let (status, body) = running
        .invoke(
            "prompt_recipes.activate",
            TOKEN,
            json!({"key": "list_alpha", "version": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    create(&running, budget_recipe("list_alpha", None)).await;
    create(&running, budget_recipe("list_beta", None)).await;
    create(&running, budget_recipe("list_gamma", None)).await;

    let pairs = |page: &Value| {
        page["items"]
            .as_array()
            .expect("items")
            .iter()
            .map(|item| {
                (
                    text(item, "key"),
                    item["version"].as_i64().expect("version"),
                )
            })
            .collect::<Vec<_>>()
    };

    let (status, body) = running
        .invoke(
            "prompt_recipes.list",
            TOKEN,
            json!({"limit": 2}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let first = output(&body);
    assert_eq!(
        pairs(first),
        vec![("list_alpha".to_owned(), 2), ("list_alpha".to_owned(), 1)]
    );
    let cursor = text(first, "next_cursor");

    let (status, body) = running
        .invoke(
            "prompt_recipes.list",
            TOKEN,
            json!({"limit": 2, "cursor": cursor}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let second = output(&body);
    assert_eq!(
        pairs(second),
        vec![("list_beta".to_owned(), 1), ("list_gamma".to_owned(), 1)]
    );
    assert!(
        second.get("next_cursor").is_none(),
        "the last page carries no cursor: {second}"
    );

    // Filters stay consistent with the keyset order.
    let (status, body) = running
        .invoke(
            "prompt_recipes.list",
            TOKEN,
            json!({"key": "list_alpha"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        pairs(output(&body)),
        vec![("list_alpha".to_owned(), 2), ("list_alpha".to_owned(), 1)]
    );
    let (status, body) = running
        .invoke(
            "prompt_recipes.list",
            TOKEN,
            json!({"key": "list_alpha", "status": "draft"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        pairs(output(&body)),
        vec![("list_alpha".to_owned(), 2)],
        "the status filter applies with the key filter"
    );

    // A malformed cursor is a typed 422 invalid_input on the cursor field.
    let (status, body) = running
        .invoke(
            "prompt_recipes.list",
            TOKEN,
            json!({"cursor": "not-a-cursor"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert!(
        body["type"]
            .as_str()
            .is_some_and(|kind| kind.ends_with("invalid-input")),
        "{body}"
    );
    assert!(
        body["errors"].as_array().is_some_and(|rows| rows
            .iter()
            .any(|row| row["field"] == "cursor" && row["code"] == "invalid_cursor")),
        "{body}"
    );
    for malformed in ["[\"list_alpha\", 0]", "[\"\", 1]", "[]"] {
        let (status, body) = running
            .invoke(
                "prompt_recipes.list",
                TOKEN,
                json!({"cursor": malformed}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 422, "{malformed}: {body}");
        assert!(
            body["errors"].as_array().is_some_and(|rows| rows
                .iter()
                .any(|row| row["field"] == "cursor" && row["code"] == "invalid_cursor")),
            "{malformed}: {body}"
        );
    }

    // Activating the newer version retires v1 with lineage and a deprecation note; the catalogue
    // summaries in `prompt_recipes.list` expose both fields, not only `prompt_recipes.get`.
    let v2_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM prompt
          WHERE tenant_id = $1 AND key = 'list_alpha' AND version = 2",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("list_alpha v2 id");
    let (status, body) = running
        .invoke(
            "prompt_recipes.activate",
            TOKEN,
            json!({
                "key": "list_alpha",
                "version": 2,
                "deprecation_note": "  replaced by the v2 layout  "
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = running
        .invoke(
            "prompt_recipes.list",
            TOKEN,
            json!({"key": "list_alpha"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let listed = output(&body);
    let items = listed["items"].as_array().expect("items");
    assert_eq!(items.len(), 2, "{listed}");
    let active = &items[0];
    assert_eq!(active["version"], json!(2), "{active}");
    assert_eq!(text(active, "status"), "active");
    assert!(
        active.get("superseded_by").is_none(),
        "the active summary carries no successor: {active}"
    );
    assert!(
        active.get("deprecation_note").is_none(),
        "the active summary carries no note: {active}"
    );
    let retired = &items[1];
    assert_eq!(retired["version"], json!(1), "{retired}");
    assert_eq!(text(retired, "status"), "retired");
    assert_eq!(
        retired["superseded_by"],
        json!(v2_id.to_string()),
        "the retired summary names its successor: {retired}"
    );
    assert_eq!(
        retired["deprecation_note"], "replaced by the v2 layout",
        "the retired summary carries the trimmed deprecation note: {retired}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn activation_records_deprecation_note_and_superseded_by_and_clears_on_reactivation() {
    let (pg, running, seeded) = fixture().await;
    let key = "noted_recipe";
    create(&running, budget_recipe(key, None)).await;
    let (status, body) = running
        .invoke(
            "prompt_recipes.activate",
            TOKEN,
            json!({"key": key, "version": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    create(&running, budget_recipe(key, None)).await;

    let (status, body) = running
        .invoke(
            "prompt_recipes.activate",
            TOKEN,
            json!({
                "key": key,
                "version": 2,
                "deprecation_note": "  replaced by the v2 layout  "
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let active = output(&body);
    assert_eq!(text(active, "status"), "active");
    assert!(
        active.get("superseded_by").is_none(),
        "the active row carries no successor: {active}"
    );
    assert!(
        active.get("deprecation_note").is_none(),
        "the active row carries no note: {active}"
    );

    let v1_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM prompt
          WHERE tenant_id = $1 AND key = $2 AND version = 1",
    )
    .bind(seeded.tenant_id)
    .bind(key)
    .fetch_one(&pg.super_pool)
    .await
    .expect("v1 id");
    let v2_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM prompt
          WHERE tenant_id = $1 AND key = $2 AND version = 2",
    )
    .bind(seeded.tenant_id)
    .bind(key)
    .fetch_one(&pg.super_pool)
    .await
    .expect("v2 id");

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
    let retired = output(&body);
    assert_eq!(text(retired, "status"), "retired");
    assert_eq!(
        retired["superseded_by"],
        json!(v2_id.to_string()),
        "{retired}"
    );
    assert_eq!(
        retired["deprecation_note"], "replaced by the v2 layout",
        "{retired}"
    );

    // Re-activating the retired v1 clears its stale lineage and note, and records the lineage on
    // the version it retires (v2), which had no note passed.
    let (status, body) = running
        .invoke(
            "prompt_recipes.activate",
            TOKEN,
            json!({"key": key, "version": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let reactivated = output(&body);
    assert_eq!(text(reactivated, "status"), "active");
    assert!(reactivated.get("superseded_by").is_none(), "{reactivated}");
    assert!(
        reactivated.get("deprecation_note").is_none(),
        "reactivation clears the stale deprecation note: {reactivated}"
    );
    let (status, body) = running
        .invoke(
            "prompt_recipes.get",
            TOKEN,
            json!({"key": key, "version": 2}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let v2_retired = output(&body);
    assert_eq!(text(v2_retired, "status"), "retired");
    assert_eq!(
        v2_retired["superseded_by"],
        json!(v1_id.to_string()),
        "{v2_retired}"
    );
    assert!(v2_retired.get("deprecation_note").is_none(), "{v2_retired}");

    // A standalone retire records neither field.
    let standalone = "standalone_note_recipe";
    create(&running, budget_recipe(standalone, None)).await;
    let (status, body) = running
        .invoke(
            "prompt_recipes.activate",
            TOKEN,
            json!({"key": standalone, "version": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = running
        .invoke(
            "prompt_recipes.retire",
            TOKEN,
            json!({"key": standalone, "version": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let retired = output(&body);
    assert_eq!(text(retired, "status"), "retired");
    assert!(retired.get("superseded_by").is_none(), "{retired}");
    assert!(retired.get("deprecation_note").is_none(), "{retired}");
    let stored: (Option<Uuid>, Option<String>) = sqlx::query_as(
        "SELECT superseded_by, deprecation_note FROM prompt
          WHERE tenant_id = $1 AND key = $2 AND version = 1",
    )
    .bind(seeded.tenant_id)
    .bind(standalone)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read standalone lineage columns");
    assert_eq!(stored, (None, None));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn activation_refuses_an_over_cap_deprecation_note_without_creating_an_activation() {
    const CAP: usize = 2_000;
    let (_pg, running, _seeded) = fixture().await;
    let key = "note_cap_recipe";
    create(&running, budget_recipe(key, None)).await;
    let (status, body) = running
        .invoke(
            "prompt_recipes.activate",
            TOKEN,
            json!({"key": key, "version": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    create(&running, budget_recipe(key, None)).await;

    // One character past the cap is a typed 422 action-invalid-input on `deprecation_note`.
    let (status, body) = running
        .invoke(
            "prompt_recipes.activate",
            TOKEN,
            json!({
                "key": key,
                "version": 2,
                "deprecation_note": "x".repeat(CAP + 1)
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert!(
        body["type"]
            .as_str()
            .unwrap_or_default()
            .ends_with("invalid-input"),
        "{body}"
    );
    assert!(
        body["errors"].as_array().is_some_and(|rows| rows
            .iter()
            .any(|row| { row["field"] == "deprecation_note" && row["code"] == "too_long" })),
        "{body}"
    );

    // No activation happened: v1 is still active without lineage, v2 is still a draft.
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
    let v1 = output(&body);
    assert_eq!(text(v1, "status"), "active");
    assert!(v1.get("superseded_by").is_none(), "{v1}");
    assert!(v1.get("deprecation_note").is_none(), "{v1}");
    let (status, body) = running
        .invoke(
            "prompt_recipes.get",
            TOKEN,
            json!({"key": key, "version": 2}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(text(output(&body), "status"), "draft");

    // A note exactly at the cap succeeds; counted in characters, not UTF-8 bytes, so a
    // 2,000-character multi-byte note (4,000 bytes) is accepted.
    let at_cap = "é".repeat(CAP);
    let (status, body) = running
        .invoke(
            "prompt_recipes.activate",
            TOKEN,
            json!({"key": key, "version": 2, "deprecation_note": at_cap}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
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
    let retired = output(&body);
    assert_eq!(text(retired, "status"), "retired");
    assert_eq!(retired["deprecation_note"], json!(at_cap), "{retired}");

    // The cap is applied after trimming: a whitespace-only note longer than the cap is absent,
    // not `too_long`.
    let (status, body) = running
        .invoke(
            "prompt_recipes.activate",
            TOKEN,
            json!({"key": key, "version": 1, "deprecation_note": " ".repeat(CAP + 1)}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = running
        .invoke(
            "prompt_recipes.get",
            TOKEN,
            json!({"key": key, "version": 2}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let v2_retired = output(&body);
    assert_eq!(text(v2_retired, "status"), "retired");
    assert!(
        v2_retired.get("deprecation_note").is_none(),
        "a whitespace-only note is stored as absent: {v2_retired}"
    );
}

// ── discard: destructive approval gate (SPEC_V2 §11.4) ─────────────────────────────────────

const REVIEWER: &str = "dev:reviewer";
const REVIEWER_TWO: &str = "dev:reviewer2";

fn error_code_is(body: &Value, code: &str) -> bool {
    body["type"].as_str().unwrap_or_default().ends_with(code)
}

async fn request_discard_gate(
    running: &support::Running,
    input: &Value,
    waiver_reason: Option<&str>,
) -> (u16, Value) {
    let mut request = json!({
        "gate": "prompt_recipes.discard",
        "kind": "action",
        "action": "prompt_recipes.discard",
        "input": input,
        "proposed_input": input,
        "description": "test fixture: discard one draft recipe version",
    });
    if let Some(reason) = waiver_reason {
        request["evidence_waiver_reason"] = json!(reason);
    }
    running
        .invoke("approvals.request", TOKEN, request, None, None, None)
        .await
}

async fn decide_gate(
    running: &support::Running,
    token: &str,
    approval_id: &str,
    decision: &str,
) -> (u16, Value) {
    running
        .invoke(
            "approvals.decide",
            token,
            json!({"approval_id": approval_id, "decision": decision}),
            None,
            None,
            None,
        )
        .await
}

/// `prompt_recipes.discard` is a destructive action with a target over `key`/`version`.
#[test]
fn discard_is_a_destructive_action_with_a_declared_target() {
    let spec = conveyor_actions::registry()
        .get("prompt_recipes.discard")
        .expect("prompt_recipes.discard is registered");
    assert_eq!(spec.effect, conveyor_actions::Effect::Destructive);
    let target = spec.approval_target.expect("a declared approval target");
    assert_eq!(target.name, "target_prompt_recipes_discard");
    assert_eq!(
        (target.compute)(&json!({"key": "agent_custom", "version": 3}))
            .expect("the sample input yields a target"),
        "prompt/agent_custom/3"
    );
    // The version and the key are both part of the identity: another version is another gate.
    assert_ne!(
        (target.compute)(&json!({"key": "agent_custom", "version": 4}))
            .expect("a different version yields a target"),
        "prompt/agent_custom/3"
    );
    assert_ne!(
        (target.compute)(&json!({"key": "other_recipe", "version": 3}))
            .expect("a different key yields a target"),
        "prompt/agent_custom/3"
    );
}

/// An unapproved `prompt_recipes.discard` is refused at the engine boundary before the handler.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn discard_requires_an_approved_approval_before_any_handler_runs() {
    let (pg, running, seeded) = fixture().await;
    create(&running, budget_recipe("discard_gate", None)).await;
    let input = json!({"key": "discard_gate", "version": 1});

    let (status, body) = running
        .invoke(
            "prompt_recipes.discard",
            TOKEN,
            input.clone(),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 403, "{body}");
    assert!(error_code_is(&body, "approval_required"), "{body}");

    // The refusal happened at the gate: the draft was not deleted.
    let (status, body) = running
        .invoke("prompt_recipes.get", TOKEN, input, None, None, None)
        .await;
    assert_eq!(
        status, 200,
        "the draft survives the refused discard: {body}"
    );

    // No approval was written by the refused call.
    let approvals: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval WHERE tenant_id = $1 AND gate = 'prompt_recipes.discard'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count approvals");
    assert_eq!(approvals, 0);
}

/// The gate requires evidence (or an audited waiver) and authorises only its exact target.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn discard_gate_requires_evidence_and_binds_the_key_and_version() {
    let (pg, running, seeded) = fixture().await;
    create(&running, budget_recipe("discard_target", None)).await;
    let input = json!({"key": "discard_target", "version": 1});

    // A destructive gate always names typed evidence or an explicit audited waiver reason.
    let (status, body) = request_discard_gate(&running, &input, None).await;
    assert_eq!(status, 422, "{body}");
    assert!(error_code_is(&body, "gate_evidence_missing"), "{body}");

    let reason = "test fixture: the draft is the gate's subject";
    let (status, body) = request_discard_gate(&running, &input, Some(reason)).await;
    assert_eq!(status, 200, "{body}");
    let gate = output(&body);
    assert_eq!(gate["target"], json!("prompt/discard_target/1"), "{gate}");
    assert_eq!(gate["gate"], json!("prompt_recipes.discard"), "{gate}");
    assert_eq!(
        gate["required_decisions"],
        json!(1),
        "the default policy floor is one decision: {gate}"
    );
    assert_eq!(
        gate["requested_by"],
        json!(seeded.user_id.to_string()),
        "{gate}"
    );
    assert_eq!(gate["requested_by_label"], json!("Alice"), "{gate}");
    let approval_id = text(gate, "id");

    // The waiver reason and computed target are stored on the row the governance audit reads.
    let meta: Value =
        sqlx::query_scalar("SELECT meta FROM approval WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(Uuid::parse_str(&approval_id).expect("approval uuid"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("read gate meta");
    assert_eq!(meta["evidence_waiver"], json!(reason), "{meta}");
    assert_eq!(meta["target"], json!("prompt/discard_target/1"), "{meta}");

    // A distinct approver decides the gate; the requester cannot.
    let (status, body) = decide_gate(&running, REVIEWER, &approval_id, "approve").await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["status"], json!("approved"), "{body}");

    // A gate approved for one version authorises no other version.
    let approval_uuid = Uuid::parse_str(&approval_id).expect("approval uuid");
    let (status, body) = running
        .invoke_approved(
            "prompt_recipes.discard",
            TOKEN,
            json!({"key": "discard_target", "version": 2}),
            None,
            approval_uuid,
        )
        .await;
    assert_eq!(status, 403, "{body}");
    assert!(error_code_is(&body, "approval_wrong_target"), "{body}");

    // Another recipe key is a different object too.
    let (status, body) = running
        .invoke_approved(
            "prompt_recipes.discard",
            TOKEN,
            json!({"key": "other_recipe", "version": 1}),
            None,
            approval_uuid,
        )
        .await;
    assert_eq!(status, 403, "{body}");
    assert!(error_code_is(&body, "approval_wrong_target"), "{body}");

    // The draft the gate did not name survives both refusals.
    let (status, body) = running
        .invoke("prompt_recipes.get", TOKEN, input.clone(), None, None, None)
        .await;
    assert_eq!(status, 200, "{body}");

    // The call the approval was opened for completes and deletes exactly that draft.
    let (status, body) = running
        .invoke_approved("prompt_recipes.discard", TOKEN, input, None, approval_uuid)
        .await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = running
        .invoke(
            "prompt_recipes.get",
            TOKEN,
            json!({"key": "discard_target", "version": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "the draft is gone: {body}");
}

/// Self-approval is refused by the store, and a two-decision policy needs two distinct humans.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn discard_gate_refuses_self_approval_and_enforces_two_distinct_approvers() {
    let (_pg, running, _seeded) = fixture().await;
    create(&running, budget_recipe("discard_dual", None)).await;
    let input = json!({"key": "discard_dual", "version": 1});

    // Tenant policy: dual control — two distinct human approvals resolve the gate.
    let (status, body) = running
        .invoke(
            "approval_policies.set",
            TOKEN,
            json!({
                "action": "prompt_recipes.discard",
                "approval": "required",
                "self_approval": "forbidden",
                "required_decisions": 2,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["required_decisions"], json!(2), "{body}");

    let (status, body) = request_discard_gate(
        &running,
        &input,
        Some("test fixture: dual-control gate for one draft"),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let gate = output(&body);
    assert_eq!(
        gate["required_decisions"],
        json!(2),
        "the policy floor binds the gate: {gate}"
    );
    assert_eq!(gate["status"], json!("pending"), "{gate}");
    assert_eq!(gate["target"], json!("prompt/discard_dual/1"), "{gate}");
    let approval_id = text(gate, "id");

    // §5.4: the requester cannot decide the gate that judges their own work.
    let (status, body) = decide_gate(&running, TOKEN, &approval_id, "approve").await;
    assert_eq!(status, 409, "{body}");
    assert!(error_code_is(&body, "conflict"), "{body}");
    assert!(
        body["detail"].as_str().unwrap_or_default().contains("own"),
        "the refusal names the self-decision rule: {body}"
    );

    // One distinct approver is not a quorum of two; the gate stays pending.
    let (status, body) = decide_gate(&running, REVIEWER, &approval_id, "approve").await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["status"], json!("pending"), "{body}");
    assert_eq!(output(&body)["approvals"], json!(1), "{body}");

    // The same approver cannot satisfy the second slot.
    let (status, body) = decide_gate(&running, REVIEWER, &approval_id, "approve").await;
    assert_eq!(status, 409, "{body}");
    assert!(error_code_is(&body, "conflict"), "{body}");

    // A pending gate authorises nothing, even with one approval recorded.
    let approval_uuid = Uuid::parse_str(&approval_id).expect("approval uuid");
    let (status, body) = running
        .invoke_approved(
            "prompt_recipes.discard",
            TOKEN,
            input.clone(),
            None,
            approval_uuid,
        )
        .await;
    assert_eq!(status, 403, "{body}");
    assert!(error_code_is(&body, "approval_not_approved"), "{body}");

    // The second DISTINCT human resolves the gate.
    let (status, body) = decide_gate(&running, REVIEWER_TWO, &approval_id, "approve").await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["status"], json!("approved"), "{body}");
    assert_eq!(output(&body)["approvals"], json!(2), "{body}");

    let (status, body) = running
        .invoke_approved("prompt_recipes.discard", TOKEN, input, None, approval_uuid)
        .await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = running
        .invoke(
            "prompt_recipes.get",
            TOKEN,
            json!({"key": "discard_dual", "version": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "the draft is gone: {body}");
}

/// SPEC_V2 §5.4 / TOGAF AP-03: the actor invoking a destructive action cannot be an approver of
/// the gate that authorises it. An approver who decided the gate may not execute it; a distinct
/// non-approver executor is still admitted by the same approval.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn discard_refuses_execution_by_its_own_approver_and_admits_a_non_approver() {
    let (_pg, running, _seeded) = fixture().await;
    create(&running, budget_recipe("discard_executor_sep", None)).await;
    let input = json!({"key": "discard_executor_sep", "version": 1});

    let (status, body) = request_discard_gate(
        &running,
        &input,
        Some("test fixture: the approver must not execute the gate"),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let approval_id = text(output(&body), "id");

    // The requester cannot decide its own gate (covered above); a distinct approver decides it.
    let (status, body) = decide_gate(&running, REVIEWER, &approval_id, "approve").await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["status"], json!("approved"), "{body}");
    let approval_uuid = Uuid::parse_str(&approval_id).expect("approval uuid");

    // The approver who decided the gate cannot now invoke the action it authorised.
    let (status, body) = running
        .invoke_approved(
            "prompt_recipes.discard",
            REVIEWER,
            input.clone(),
            None,
            approval_uuid,
        )
        .await;
    assert_eq!(status, 403, "{body}");
    assert!(error_code_is(&body, "approver_cannot_execute"), "{body}");
    assert!(
        body["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("approved"),
        "the refusal names the approver-executor rule: {body}"
    );
    // The refusal reached no handler: the draft survives.
    let (status, body) = running
        .invoke("prompt_recipes.get", TOKEN, input.clone(), None, None, None)
        .await;
    assert_eq!(
        status, 200,
        "the draft survives the approver's refusal: {body}"
    );

    // The same approval still authorises a distinct non-approver executor.
    let (status, body) = running
        .invoke_approved(
            "prompt_recipes.discard",
            REVIEWER_TWO,
            input.clone(),
            None,
            approval_uuid,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = running
        .invoke("prompt_recipes.get", TOKEN, input, None, None, None)
        .await;
    assert_eq!(
        status, 404,
        "the non-approver executor discarded the draft: {body}"
    );
}

/// `required_decisions = 2`: two distinct approvers still resolve the gate, neither of those
/// approvers may execute it, and a non-approver executor still completes the discard.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn dual_quorum_discard_refuses_both_approvers_as_executor() {
    let (_pg, running, _seeded) = fixture().await;
    create(&running, budget_recipe("discard_dual_exec", None)).await;
    let input = json!({"key": "discard_dual_exec", "version": 1});

    let (status, body) = running
        .invoke(
            "approval_policies.set",
            TOKEN,
            json!({
                "action": "prompt_recipes.discard",
                "approval": "required",
                "self_approval": "forbidden",
                "required_decisions": 2,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["required_decisions"], json!(2), "{body}");

    let (status, body) = request_discard_gate(
        &running,
        &input,
        Some("test fixture: dual-control gate for the separation check"),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["required_decisions"], json!(2), "{body}");
    let approval_id = text(output(&body), "id");
    let approval_uuid = Uuid::parse_str(&approval_id).expect("approval uuid");

    // Two distinct approvers resolve the gate.
    let (status, body) = decide_gate(&running, REVIEWER, &approval_id, "approve").await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["status"], json!("pending"), "{body}");
    let (status, body) = decide_gate(&running, REVIEWER_TWO, &approval_id, "approve").await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["status"], json!("approved"), "{body}");
    assert_eq!(output(&body)["approvals"], json!(2), "{body}");

    // Neither approver may execute the gate it helped approve.
    for approver in [REVIEWER, REVIEWER_TWO] {
        let (status, body) = running
            .invoke_approved(
                "prompt_recipes.discard",
                approver,
                input.clone(),
                None,
                approval_uuid,
            )
            .await;
        assert_eq!(status, 403, "{approver}: {body}");
        assert!(
            error_code_is(&body, "approver_cannot_execute"),
            "{approver}: {body}"
        );
    }
    let (status, body) = running
        .invoke("prompt_recipes.get", TOKEN, input.clone(), None, None, None)
        .await;
    assert_eq!(status, 200, "the draft survives both refusals: {body}");

    // A non-approver executor completes the discard under the dual-control gate.
    let (status, body) = running
        .invoke_approved(
            "prompt_recipes.discard",
            TOKEN,
            input.clone(),
            None,
            approval_uuid,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = running
        .invoke("prompt_recipes.get", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 404, "the draft is gone: {body}");
}
// @verify=PMF.6
// @verify=PMF.9
