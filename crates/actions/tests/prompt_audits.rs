//! S16 — the prompt-audit actions over real HTTP: start/get/list, the deterministic check, and
//! the person's decision gate.

use crate::support;

use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

async fn fixture() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
}

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

async fn create(running: &support::Running, key: &str, body: &str) -> String {
    let (status, _headers, response) = running
        .invoke_full(
            "processes.create",
            TOKEN,
            json!({
                "key": key,
                "title": format!("Process {key}"),
                "steps": [{
                    "action": "cards.comment",
                    "input_template": {"id": "{{card.id}}", "body": body},
                }],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{response}");
    output(&response)["id"]
        .as_str()
        .expect("process id")
        .to_owned()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn start_queues_one_audit_and_get_and_list_read_it_back() {
    let (pg, running, seeded) = fixture().await;
    let (status, body) = running
        .invoke(
            "prompt_audits.start",
            TOKEN,
            json!({
                "scope": {"surfaces": ["processes"], "process_ids": []},
                "target_model": "audit-model",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let audit = output(&body).clone();
    assert_eq!(audit["status"].as_str(), Some("queued"));
    assert_eq!(audit["target_model"].as_str(), Some("audit-model"));
    assert_eq!(audit["prompt_ref"].as_str(), Some("prompt_audit@1"));
    assert!(
        audit["requested_by"].as_str().is_some(),
        "a person started it"
    );
    let id = audit["id"].as_str().expect("audit id").to_owned();

    let jobs: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM job WHERE kind = 'prompt_audit.run' AND status = 'pending'",
    )
    .fetch_one(&pg.super_pool)
    .await
    .expect("count jobs");
    assert_eq!(jobs, 1, "the audit and its job commit together");

    let (status, body) = running
        .invoke(
            "prompt_audits.get",
            TOKEN,
            json!({"id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["audit"]["id"].as_str(), Some(id.as_str()));
    assert_eq!(output(&body)["findings"].as_array().map(Vec::len), Some(0));

    let (status, body) = running
        .invoke("prompt_audits.list", TOKEN, json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["items"].as_array().map(Vec::len), Some(1));

    // A process id from another tenant must be absent, never silently audited as nothing.
    let (status, _body) = running
        .invoke(
            "prompt_audits.start",
            TOKEN,
            json!({
                "scope": {"surfaces": ["processes"], "process_ids": [Uuid::now_v7()]},
                "target_model": "audit-model",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404);
    let _ = seeded;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_check_is_deterministic_and_only_a_high_finding_blocks() {
    let (_pg, running, _seeded) = fixture().await;
    let dirty = create(&running, "dirty", "Think step by step.").await;
    let clean = create(
        &running,
        "clean",
        "Summarise the ticket for the on-call engineer.",
    )
    .await;

    let (status, first) = running
        .invoke(
            "prompt_audits.check",
            TOKEN,
            json!({"process_id": dirty}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{first}");
    assert_eq!(output(&first)["blocking"].as_bool(), Some(true));
    assert!(
        output(&first)["findings"]
            .as_array()
            .is_some_and(|rows| !rows.is_empty())
    );
    let (status, second) = running
        .invoke(
            "prompt_audits.check",
            TOKEN,
            json!({"process_id": dirty}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{second}");
    assert_eq!(
        output(&first),
        output(&second),
        "the same draft must scan identically"
    );

    let (status, body) = running
        .invoke(
            "prompt_audits.check",
            TOKEN,
            json!({"process_id": clean}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["blocking"].as_bool(), Some(false));
    assert_eq!(output(&body)["findings"].as_array().map(Vec::len), Some(0));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_person_decides_a_finding_once_and_the_same_decision_replays() {
    let (pg, running, seeded) = fixture().await;
    let audit_id: Uuid = sqlx::query_scalar(
        "INSERT INTO prompt_audit (tenant_id, target_model, prompt_ref, status)
         VALUES ($1, 'm', 'prompt_audit@1', 'succeeded') RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed audit");
    let finding_id: Uuid = sqlx::query_scalar(
        "INSERT INTO prompt_audit_finding
             (tenant_id, audit_id, location, evidence, pattern, why_obsolete, confidence, action)
         VALUES ($1, $2, 'copilot:SYSTEM_PROMPT', 'TEXT', '1a', 'why', 'medium', 'flag')
         RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(audit_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed finding");

    let (status, body) = running
        .invoke(
            "prompt_findings.list",
            TOKEN,
            json!({"audit_id": audit_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["items"].as_array().map(Vec::len), Some(1));

    let (status, body) = running
        .invoke(
            "prompt_findings.decide",
            TOKEN,
            json!({"finding_id": finding_id, "decision": "accept"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["status"].as_str(), Some("accepted"));
    assert!(output(&body)["decided_by"].as_str().is_some());

    // The same decision is idempotent; a different one is refused.
    let (status, _body) = running
        .invoke(
            "prompt_findings.decide",
            TOKEN,
            json!({"finding_id": finding_id, "decision": "accept"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200);
    let (status, body) = running
        .invoke(
            "prompt_findings.decide",
            TOKEN,
            json!({"finding_id": finding_id, "decision": "reject"}),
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
            .ends_with("prompt_finding.already_decided"),
        "{body}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_recipe_surface_audit_accepts_scope_and_resolves_named_refs() {
    let (_pg, running, _seeded) = fixture().await;
    let (status, body) = running
        .invoke(
            "prompt_audits.start",
            TOKEN,
            json!({
                "scope": {"surfaces": ["recipe"], "process_ids": [], "prompt_refs": []},
                "target_model": "audit-model",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let audit = output(&body);
    assert_eq!(audit["scope"]["surfaces"], json!(["recipe"]));
    assert_eq!(audit["scope"]["prompt_refs"], json!([]));

    // A named exact pin is resolved in-tenant and recorded.
    let (status, body) = running
        .invoke(
            "prompt_audits.start",
            TOKEN,
            json!({
                "scope": {
                    "surfaces": ["recipe"],
                    "process_ids": [],
                    "prompt_refs": ["agent@1"]
                },
                "target_model": "audit-model",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["scope"]["prompt_refs"], json!(["agent@1"]));

    // A ref outside the tenant's catalogue is absent, not audited as nothing.
    let (status, body) = running
        .invoke(
            "prompt_audits.start",
            TOKEN,
            json!({
                "scope": {
                    "surfaces": ["recipe"],
                    "process_ids": [],
                    "prompt_refs": ["agent@99"]
                },
                "target_model": "audit-model",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{body}");

    // A malformed ref is a scope validation error.
    let (status, body) = running
        .invoke(
            "prompt_audits.start",
            TOKEN,
            json!({
                "scope": {
                    "surfaces": ["recipe"],
                    "process_ids": [],
                    "prompt_refs": ["not-a-pin"]
                },
                "target_model": "audit-model",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
}

async fn recipe_create(running: &support::Running, body: Value) -> Value {
    let (status, response) = running
        .invoke("prompt_recipes.create", TOKEN, body, None, None, None)
        .await;
    assert_eq!(status, 201, "{response}");
    output(&response).clone()
}

async fn recipe_activate(running: &support::Running, key: &str, version: i32) {
    let (status, body) = running
        .invoke(
            "prompt_recipes.activate",
            TOKEN,
            json!({"key": key, "version": version}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
}

#[allow(clippy::too_many_arguments)]
async fn seed_recipe_finding(
    pg: &support::Pg,
    seeded: &support::Seeded,
    key: &str,
    version: i32,
    section_position: i32,
    section_sha256: &str,
    action: &str,
    replacement: Option<&str>,
    status: &str,
) -> Uuid {
    let audit_id: Uuid = sqlx::query_scalar(
        "INSERT INTO prompt_audit (tenant_id, target_model, prompt_ref, status)
         VALUES ($1, 'm', 'prompt_audit@1', 'succeeded') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed audit");
    let decided_by = if status == "open" {
        None
    } else {
        Some(seeded.user_id)
    };
    sqlx::query_scalar(
        "INSERT INTO prompt_audit_finding
             (tenant_id, audit_id, location, evidence, pattern, why_obsolete, confidence, action,
              replacement, prompt_key, prompt_version, section_position, section_sha256,
              status, decided_by, decided_at)
         VALUES ($1, $2, $3, 'OLD TEXT', '1a', 'obsolete', 'high', $4, $5, $6, $7, $8, $9, $10,
                 $11, CASE WHEN $10 = 'open' THEN NULL ELSE now() END)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(audit_id)
    .bind(format!("recipe:{key}@{version}#{section_position}"))
    .bind(action)
    .bind(replacement)
    .bind(key)
    .bind(version)
    .bind(section_position)
    .bind(section_sha256)
    .bind(status)
    .bind(decided_by)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed recipe finding")
}

fn error_code_is(body: &Value, code: &str) -> bool {
    body["type"].as_str().unwrap_or_default().ends_with(code)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
// @verify=PROMPT-U2
async fn apply_moves_accepted_to_applied_and_creates_a_draft_version() {
    let (pg, running, seeded) = fixture().await;
    let key = "apply_rewrite";
    let original = "Summarise the ticket for the on-call engineer.";
    let replacement = "Refer the ticket to the on-call engineer.";
    let created = recipe_create(
        &running,
        json!({
            "key": key,
            "title": "Apply rewrite",
            "sections": [{
                "position": 1,
                "source_kind": "system",
                "required": true,
                "template": original,
            }],
        }),
    )
    .await;
    assert_eq!(created["version"], 1);
    recipe_activate(&running, key, 1).await;

    let sha = conveyor_actions::spec::sha256_hex(original.as_bytes());
    let finding_id = seed_recipe_finding(
        &pg,
        &seeded,
        key,
        1,
        1,
        &sha,
        "rewrite",
        Some(replacement),
        "accepted",
    )
    .await;
    let (status, body) = running
        .invoke(
            "prompt_findings.apply",
            TOKEN,
            json!({"finding_id": finding_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let view = output(&body);
    assert_eq!(view["status"].as_str(), Some("applied"));
    let expected_user = seeded.user_id.to_string();
    assert_eq!(view["applied_by"].as_str(), Some(expected_user.as_str()));
    assert!(view["applied_at"].as_str().is_some());
    assert_eq!(
        view["decided_by"].as_str(),
        Some(expected_user.as_str()),
        "applying the finding does not overwrite decided_by"
    );
    let applied_prompt_id = Uuid::parse_str(
        view["applied_prompt_id"]
            .as_str()
            .expect("applied_prompt_id"),
    )
    .expect("applied prompt uuid");

    let draft: (String, i32, String) =
        sqlx::query_as("SELECT key, version, status FROM prompt WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(applied_prompt_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the applied draft");
    assert_eq!(draft.0, key);
    assert_eq!(draft.1, 2, "the next version is created");
    assert_eq!(draft.2, "draft", "apply never activates the new version");

    let draft_template: String = sqlx::query_scalar(
        "SELECT template FROM prompt_section
          WHERE tenant_id = $1 AND prompt_id = $2 AND position = 1",
    )
    .bind(seeded.tenant_id)
    .bind(applied_prompt_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the draft section");
    assert_eq!(
        draft_template, replacement,
        "the whole section template is replaced, never the evidence excerpt"
    );
    let active_template: String = sqlx::query_scalar(
        "SELECT s.template
           FROM prompt_section s
           JOIN prompt p ON p.id = s.prompt_id
          WHERE p.tenant_id = $1 AND p.key = $2 AND p.version = 1 AND s.position = 1",
    )
    .bind(seeded.tenant_id)
    .bind(key)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the active section");
    assert_eq!(active_template, original, "the active version is untouched");

    type FindingRow = (String, Option<Uuid>, Option<Uuid>);
    let stored: FindingRow = sqlx::query_as(
        "SELECT status, applied_prompt_id, decided_by
           FROM prompt_audit_finding
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(finding_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the applied finding row");
    assert_eq!(stored.0, "applied");
    assert_eq!(stored.1, Some(applied_prompt_id));
    assert_eq!(
        stored.2,
        Some(seeded.user_id),
        "the decider stays who decided"
    );

    let events: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM event
          WHERE tenant_id = $1 AND type = 'prompt_audit_finding.applied'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count applied events");
    assert_eq!(events, 1);
    let invocations: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM action_invocation
          WHERE tenant_id = $1 AND action = 'prompt_findings.apply'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count apply invocations");
    assert_eq!(invocations, 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn apply_refuses_open_rejected_not_applicable_stale_and_existing_draft_with_typed_codes() {
    let (pg, running, seeded) = fixture().await;
    let key = "apply_refusals";
    let original = "Summarise the ticket for the on-call engineer.";
    let sha = conveyor_actions::spec::sha256_hex(original.as_bytes());
    recipe_create(
        &running,
        json!({
            "key": key,
            "title": "Apply refusals",
            "sections": [{
                "position": 1,
                "source_kind": "system",
                "required": true,
                "template": original,
            }],
        }),
    )
    .await;
    recipe_activate(&running, key, 1).await;

    for status_value in ["open", "rejected"] {
        let finding = seed_recipe_finding(
            &pg,
            &seeded,
            key,
            1,
            1,
            &sha,
            "rewrite",
            Some("Refer the ticket to the on-call engineer."),
            status_value,
        )
        .await;
        let (status, body) = running
            .invoke(
                "prompt_findings.apply",
                TOKEN,
                json!({"finding_id": finding}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 409, "{body}");
        assert!(
            error_code_is(&body, "prompt_finding.already_decided"),
            "{status_value}: {body}"
        );
    }

    for action in ["flag", "move", "replace_with_api_feature"] {
        let finding =
            seed_recipe_finding(&pg, &seeded, key, 1, 1, &sha, action, None, "accepted").await;
        let (status, body) = running
            .invoke(
                "prompt_findings.apply",
                TOKEN,
                json!({"finding_id": finding}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 409, "{body}");
        assert!(
            error_code_is(&body, "prompt_finding.not_applicable"),
            "{action}: {body}"
        );
    }

    // A newer active version whose section 1 text changed: the v1 finding is stale.
    let changed = "Triage the ticket with the on-call rota.";
    recipe_create(
        &running,
        json!({
            "key": key,
            "title": "Apply refusals v2",
            "sections": [{
                "position": 1,
                "source_kind": "system",
                "required": true,
                "template": changed,
            }],
        }),
    )
    .await;
    recipe_activate(&running, key, 2).await;
    let stale = seed_recipe_finding(
        &pg,
        &seeded,
        key,
        1,
        1,
        &sha,
        "rewrite",
        Some("Refer the ticket to the on-call engineer."),
        "accepted",
    )
    .await;
    let (status, body) = running
        .invoke(
            "prompt_findings.apply",
            TOKEN,
            json!({"finding_id": stale}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert!(error_code_is(&body, "prompt_finding.stale"), "{body}");

    // `allow_stale` applies against the section that is there now (it still exists at position 1).
    let (status, body) = running
        .invoke(
            "prompt_findings.apply",
            TOKEN,
            json!({"finding_id": stale, "allow_stale": true}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["status"].as_str(), Some("applied"));

    // That application created a draft; a further apply is refused as prompt.draft_exists.
    let changed_sha = conveyor_actions::spec::sha256_hex(changed.as_bytes());
    let blocked = seed_recipe_finding(
        &pg,
        &seeded,
        key,
        2,
        1,
        &changed_sha,
        "rewrite",
        Some("Another rewrite."),
        "accepted",
    )
    .await;
    let (status, body) = running
        .invoke(
            "prompt_findings.apply",
            TOKEN,
            json!({"finding_id": blocked}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert!(error_code_is(&body, "prompt.draft_exists"), "{body}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn apply_add_appends_and_remove_deletes_whole_sections() {
    let (pg, running, seeded) = fixture().await;
    let key = "apply_sections";
    let first = "Summarise the ticket for the on-call engineer.";
    let second = "Answer concisely.";
    recipe_create(
        &running,
        json!({
            "key": key,
            "title": "Apply sections",
            "sections": [
                {
                    "position": 1,
                    "source_kind": "system",
                    "required": true,
                    "template": first,
                },
                {
                    "position": 2,
                    "source_kind": "system",
                    "required": false,
                    "template": second,
                },
            ],
        }),
    )
    .await;
    recipe_activate(&running, key, 1).await;

    let first_sha = conveyor_actions::spec::sha256_hex(first.as_bytes());
    let add = seed_recipe_finding(
        &pg,
        &seeded,
        key,
        1,
        1,
        &first_sha,
        "add",
        Some("Cite the card id."),
        "accepted",
    )
    .await;
    let (status, body) = running
        .invoke(
            "prompt_findings.apply",
            TOKEN,
            json!({"finding_id": add}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let add_prompt_id = Uuid::parse_str(
        output(&body)["applied_prompt_id"]
            .as_str()
            .expect("applied_prompt_id"),
    )
    .expect("applied prompt uuid");
    let added: (i32, String, String) = sqlx::query_as(
        "SELECT position, source_kind, template
           FROM prompt_section
          WHERE tenant_id = $1 AND prompt_id = $2
          ORDER BY position DESC LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .bind(add_prompt_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the appended section");
    assert_eq!(added.0, 3, "appended at max(position) + 1");
    assert_eq!(added.1, "system");
    assert_eq!(added.2, "Cite the card id.");

    // Discard the add draft so the key is free for the remove application; the FK on
    // `applied_prompt_id` is ON DELETE SET NULL, so the applied finding survives the discard.
    // `discard` is destructive, so the call carries an approved gate for this exact version.
    let (status, body) = running
        .invoke_gated(
            &pg,
            seeded.tenant,
            "prompt_recipes.discard",
            TOKEN,
            json!({"key": key, "version": 2}),
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    let surviving: (String, Option<Uuid>) = sqlx::query_as(
        "SELECT status, applied_prompt_id
           FROM prompt_audit_finding
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(add)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the applied finding survives the discard");
    assert_eq!(surviving.0, "applied");
    assert_eq!(
        surviving.1, None,
        "ON DELETE SET NULL clears applied_prompt_id"
    );

    let second_sha = conveyor_actions::spec::sha256_hex(second.as_bytes());
    let remove = seed_recipe_finding(
        &pg,
        &seeded,
        key,
        1,
        2,
        &second_sha,
        "remove",
        None,
        "accepted",
    )
    .await;
    let (status, body) = running
        .invoke(
            "prompt_findings.apply",
            TOKEN,
            json!({"finding_id": remove}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let remove_prompt_id = Uuid::parse_str(
        output(&body)["applied_prompt_id"]
            .as_str()
            .expect("applied_prompt_id"),
    )
    .expect("applied prompt uuid");
    let remaining: Vec<(i32, String)> = sqlx::query_as(
        "SELECT position, template
           FROM prompt_section
          WHERE tenant_id = $1 AND prompt_id = $2
          ORDER BY position",
    )
    .bind(seeded.tenant_id)
    .bind(remove_prompt_id)
    .fetch_all(&pg.super_pool)
    .await
    .expect("the remaining sections");
    assert_eq!(remaining, vec![(1, first.to_owned())]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn apply_refuses_a_finding_with_no_recipe_identity_and_an_unknown_or_foreign_id() {
    let (pg, running, seeded) = fixture().await;
    let audit_id: Uuid = sqlx::query_scalar(
        "INSERT INTO prompt_audit (tenant_id, target_model, prompt_ref, status)
         VALUES ($1, 'm', 'prompt_audit@1', 'succeeded') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed audit");
    // An accepted finding with NULL recipe identity (prompt_key/version/position/sha absent).
    let identityless: Uuid = sqlx::query_scalar(
        "INSERT INTO prompt_audit_finding
             (tenant_id, audit_id, location, evidence, pattern, why_obsolete, confidence, action,
              replacement, status, decided_by, decided_at)
         VALUES ($1, $2, 'process:abc', 'OLD TEXT', '1a', 'obsolete', 'high', 'rewrite',
                 'NEW TEXT', 'accepted', $3, now())
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(audit_id)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed identityless finding");

    let (status, body) = running
        .invoke(
            "prompt_findings.apply",
            TOKEN,
            json!({"finding_id": identityless}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert!(
        error_code_is(&body, "prompt_finding.not_applicable"),
        "{body}"
    );

    // An unknown finding id is a typed 404.
    let (status, body) = running
        .invoke(
            "prompt_findings.apply",
            TOKEN,
            json!({"finding_id": Uuid::now_v7()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{body}");
    assert_eq!(body["type"], "not_found", "{body}");

    // A finding belonging to another tenant is absent from this tenant, never applied.
    let other = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let other_audit: Uuid = sqlx::query_scalar(
        "INSERT INTO prompt_audit (tenant_id, target_model, prompt_ref, status)
         VALUES ($1, 'm', 'prompt_audit@1', 'succeeded') RETURNING id",
    )
    .bind(other.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed other tenant audit");
    let foreign: Uuid = sqlx::query_scalar(
        "INSERT INTO prompt_audit_finding
             (tenant_id, audit_id, location, evidence, pattern, why_obsolete, confidence, action,
              status, decided_by, decided_at)
         VALUES ($1, $2, 'process:def', 'OLD TEXT', '1a', 'obsolete', 'high', 'flag',
                 'accepted', $3, now())
         RETURNING id",
    )
    .bind(other.tenant_id)
    .bind(other_audit)
    .bind(other.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed foreign finding");

    let (status, body) = running
        .invoke(
            "prompt_findings.apply",
            TOKEN,
            json!({"finding_id": foreign}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{body}");
    assert_eq!(body["type"], "not_found", "{body}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn apply_refuses_removing_the_recipes_last_section() {
    let (pg, running, seeded) = fixture().await;
    let key = "remove_last_section";
    let original = "Summarise the ticket for the on-call engineer.";
    let sha = conveyor_actions::spec::sha256_hex(original.as_bytes());
    recipe_create(
        &running,
        json!({
            "key": key,
            "title": "Remove last section",
            "sections": [{
                "position": 1,
                "source_kind": "system",
                "required": true,
                "template": original,
            }],
        }),
    )
    .await;
    recipe_activate(&running, key, 1).await;

    let finding =
        seed_recipe_finding(&pg, &seeded, key, 1, 1, &sha, "remove", None, "accepted").await;
    let (status, body) = running
        .invoke(
            "prompt_findings.apply",
            TOKEN,
            json!({"finding_id": finding}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert!(
        error_code_is(&body, "prompt_finding.not_applicable"),
        "{body}"
    );
    assert!(
        body["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("last section")),
        "{body}"
    );

    // The refusal changed nothing: the finding stays accepted and no draft was created.
    let stored_status: String = sqlx::query_scalar(
        "SELECT status FROM prompt_audit_finding WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(finding)
    .fetch_one(&pg.super_pool)
    .await
    .expect("finding status");
    assert_eq!(stored_status, "accepted");
    let versions: i64 =
        sqlx::query_scalar("SELECT count(*) FROM prompt WHERE tenant_id = $1 AND key = $2")
            .bind(seeded.tenant_id)
            .bind(key)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count prompt versions");
    assert_eq!(
        versions, 1,
        "a refused application creates no draft version"
    );
}
