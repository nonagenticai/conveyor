//! S16 — `prompt_audit.run`: one bounded `completions.create` over the deterministic inventory,
//! findings persisted, and the audit's state advanced. The model here is a scripted HTTP stub;
//! the live-router rehearsal is documented in the slice evidence.

use crate::common;

use conveyor_domain::TenantId;
use conveyor_server::prompt_audit_run;
use serde_json::json;
use uuid::Uuid;

async fn set_router(db: &common::TestDb, tenant: TenantId, base: &str) {
    // The model call resolves the tenant's canonical `llm_medium` row, never an env fallback.
    common::register_service_endpoint(db, tenant.as_uuid(), "llm_medium", base).await;
}

async fn seed_audit(db: &common::TestDb) -> (TenantId, Uuid) {
    seed_audit_with_scope(db, json!({"surfaces": ["copilot"], "process_ids": []})).await
}

async fn seed_audit_with_scope(db: &common::TestDb, scope: serde_json::Value) -> (TenantId, Uuid) {
    let tenant_id: Uuid = sqlx::query_scalar(
        "INSERT INTO tenant (slug, name) VALUES ('s16-run', 'S16') RETURNING id",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("seed tenant");
    let audit_id: Uuid = sqlx::query_scalar(
        "INSERT INTO prompt_audit (tenant_id, scope, target_model, prompt_ref, status)
         VALUES ($1, $2, 'audit-model', 'prompt_audit@1', 'queued') RETURNING id",
    )
    .bind(tenant_id)
    .bind(scope)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed audit");
    // SPEC D27: the audit's instruction is a catalogue row, so the fixture seeds the built-ins
    // exactly as `seed::dev` does for a real tenant.
    conveyor_store::seed::prompts_for_tenant(&db.super_pool, tenant_id)
        .await
        .expect("seed the prompt catalogue");
    (TenantId::from_uuid(tenant_id).expect("non-nil"), audit_id)
}

async fn stub(answer: String) -> String {
    stub_with_reason(answer, "stop").await
}

/// A stub whose answer carries `finish_reason` — `length` is the truncated shape.
async fn stub_with_reason(answer: String, finish_reason: &'static str) -> String {
    let app = axum::Router::new().route(
        "/api/chat/completions",
        axum::routing::post(move || {
            let answer = answer.clone();
            async move {
                axum::Json(json!({
                    "id": "chatcmpl-audit",
                    "model": "audit-model",
                    "choices": [{
                        "index": 0,
                        "message": {"role": "assistant", "content": answer},
                        "finish_reason": finish_reason
                    }],
                    "usage": {
                        "prompt_tokens": 20,
                        "completion_tokens": 10,
                        "total_tokens": 30,
                        "cache_creation_input_tokens": 0,
                        "cache_read_input_tokens": 0
                    }
                }))
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    base
}

/// A stub that answers 500 on the first model call and the given answer on the next.
async fn stub_transient_failure_then(answer: String) -> String {
    let attempts = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let app = axum::Router::new().route(
        "/api/chat/completions",
        axum::routing::post(move || {
            let answer = answer.clone();
            let attempts = attempts.clone();
            async move {
                let attempt = attempts.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                if attempt == 0 {
                    return (
                        axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                        axum::Json(json!({"error": "transient upstream failure"})),
                    );
                }
                (
                    axum::http::StatusCode::OK,
                    axum::Json(json!({
                        "id": "chatcmpl-audit",
                        "model": "audit-model",
                        "choices": [{
                            "index": 0,
                            "message": {"role": "assistant", "content": answer},
                            "finish_reason": "stop"
                        }],
                        "usage": {
                            "prompt_tokens": 20,
                            "completion_tokens": 10,
                            "total_tokens": 30,
                            "cache_creation_input_tokens": 0,
                            "cache_read_input_tokens": 0
                        }
                    })),
                )
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    base
}

#[tokio::test]
async fn the_run_persists_findings_and_marks_the_audit_succeeded() {
    let db = common::TestDb::fresh().await;
    let (tenant, audit_id) = seed_audit(&db).await;
    let answer = json!({
        "findings": [{
            "location": "copilot:SYSTEM_PROMPT",
            "evidence": "Never invent a tool name",
            "pattern": "1a",
            "why_obsolete": "current models follow the plain instruction",
            "confidence": "medium",
            "action": "flag"
        }]
    })
    .to_string();
    let base = stub(answer).await;
    set_router(&db, tenant, &base).await;

    prompt_audit_run::run(
        &db.runtime,
        tenant,
        "conveyor-test",
        &json!({"audit_id": audit_id}),
    )
    .await
    .expect("the audit run");

    let (status, count): (String, i32) =
        sqlx::query_as("SELECT status, finding_count FROM prompt_audit WHERE id = $1")
            .bind(audit_id)
            .fetch_one(&db.super_pool)
            .await
            .expect("read audit");
    assert_eq!((status.as_str(), count), ("succeeded", 1));
    let findings: i64 =
        sqlx::query_scalar("SELECT count(*) FROM prompt_audit_finding WHERE audit_id = $1")
            .bind(audit_id)
            .fetch_one(&db.super_pool)
            .await
            .expect("read findings");
    assert_eq!(findings, 1);
    let events: i64 =
        sqlx::query_scalar("SELECT count(*) FROM event WHERE type = 'prompt_audit.completed'")
            .fetch_one(&db.super_pool)
            .await
            .expect("count events");
    assert_eq!(events, 1, "the completion is announced");

    // Both compiled prompts are recorded in the audit's context manifest before the model call:
    // the copilot recipe inventoried for the surface and the audit's own instruction.
    let manifests: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM run_context_manifest
          WHERE tenant_id = $1 AND prompt_audit_id = $2 AND run_id IS NULL",
    )
    .bind(tenant.as_uuid())
    .bind(audit_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("count manifest rows");
    assert_eq!(manifests, 1, "one manifest anchored to the prompt audit");
    let manifest_calls: Vec<(String, String, Option<String>, String)> = sqlx::query_as(
        "SELECT c.action, c.prompt_ref, c.model_ref, c.prompt_sha256
           FROM run_context_manifest m
           JOIN run_context_call c
             ON c.manifest_id = m.id AND c.tenant_id = m.tenant_id
          WHERE m.tenant_id = $1 AND m.prompt_audit_id = $2
          ORDER BY c.call_index",
    )
    .bind(tenant.as_uuid())
    .bind(audit_id)
    .fetch_all(&db.super_pool)
    .await
    .expect("read the audit manifest calls");
    assert_eq!(manifest_calls.len(), 2, "{manifest_calls:?}");
    assert_eq!(manifest_calls[0].0, "prompt_audit.copilot");
    assert_eq!(manifest_calls[0].1, "copilot_system@1");
    assert_eq!(
        manifest_calls[0].2, None,
        "inventory compile is not a model call"
    );
    assert_eq!(manifest_calls[1].0, "prompt_audit.run");
    assert_eq!(manifest_calls[1].1, "prompt_audit@1");
    assert_eq!(
        manifest_calls[1].2.as_deref(),
        Some("audit-model"),
        "the instruction call names the audit's target model"
    );
    assert!(
        manifest_calls.iter().all(|(_, _, _, sha)| sha.len() == 64),
        "{manifest_calls:?}"
    );

    // A terminal audit is a no-op on retry.
    prompt_audit_run::run(
        &db.runtime,
        tenant,
        "conveyor-test",
        &json!({"audit_id": audit_id}),
    )
    .await
    .expect("terminal replay");
}

#[tokio::test]
async fn a_malformed_answer_fails_the_audit_with_the_error_recorded() {
    let db = common::TestDb::fresh().await;
    let (tenant, audit_id) = seed_audit(&db).await;
    let base = stub("this is not JSON".to_owned()).await;
    set_router(&db, tenant, &base).await;

    let failure = prompt_audit_run::run(
        &db.runtime,
        tenant,
        "conveyor-test",
        &json!({"audit_id": audit_id}),
    )
    .await
    .expect_err("a malformed answer must fail the audit");
    assert!(failure.permanent, "{failure}");

    let (status, error): (String, Option<String>) =
        sqlx::query_as("SELECT status, error FROM prompt_audit WHERE id = $1")
            .bind(audit_id)
            .fetch_one(&db.super_pool)
            .await
            .expect("read audit");
    assert_eq!(status, "failed");
    assert!(
        error.unwrap_or_default().contains("not JSON"),
        "the parse error is recorded"
    );
}

#[tokio::test]
async fn a_truncated_answer_fails_the_audit_with_the_length_error() {
    let db = common::TestDb::fresh().await;
    let (tenant, audit_id) = seed_audit(&db).await;
    let base = stub_with_reason("{\"findings\": [{\"loc".to_owned(), "length").await;
    set_router(&db, tenant, &base).await;

    let failure = prompt_audit_run::run(
        &db.runtime,
        tenant,
        "conveyor-test",
        &json!({"audit_id": audit_id}),
    )
    .await
    .expect_err("a truncated answer must fail the audit");
    assert!(failure.permanent, "{failure}");

    let (status, error): (String, Option<String>) =
        sqlx::query_as("SELECT status, error FROM prompt_audit WHERE id = $1")
            .bind(audit_id)
            .fetch_one(&db.super_pool)
            .await
            .expect("read audit");
    assert_eq!(status, "failed");
    assert!(
        error.unwrap_or_default().contains("finish_reason=length"),
        "the truncation is recorded"
    );
}

/// The audit's own model call is ledgered with its audit role and instruction pin, and the
/// cadence counter excludes it so a run cannot re-trigger the cadence it is servicing.
#[tokio::test]
async fn the_audit_ledger_row_carries_its_role_and_is_excluded_from_the_cadence() {
    let db = common::TestDb::fresh().await;
    let (tenant, audit_id) = seed_audit(&db).await;
    let base = stub(json!({"findings": []}).to_string()).await;
    set_router(&db, tenant, &base).await;

    prompt_audit_run::run(
        &db.runtime,
        tenant,
        "conveyor-test",
        &json!({"audit_id": audit_id}),
    )
    .await
    .expect("the audit run");

    type AuditCallRow = (Option<String>, Option<String>);
    let rows: Vec<AuditCallRow> =
        sqlx::query_as("SELECT call_role, prompt_ref FROM inference_call WHERE tenant_id = $1")
            .bind(tenant.as_uuid())
            .fetch_all(&db.super_pool)
            .await
            .expect("read the audit's ledger rows");
    assert_eq!(rows.len(), 1, "one bounded model call: {rows:?}");
    assert_eq!(
        rows[0].0.as_deref(),
        Some("audit"),
        "the row carries the audit role: {rows:?}"
    );
    assert_eq!(
        rows[0].1.as_deref(),
        Some("prompt_audit@1"),
        "the row carries the audit instruction pin: {rows:?}"
    );

    let mut tx = conveyor_store::begin_scoped(&db.owner, tenant)
        .await
        .expect("scope");
    let since = conveyor_store::prompt_audit::calls_since_last_audit_tx(&mut tx, tenant)
        .await
        .expect("cadence count");
    tx.commit().await.expect("commit");
    assert_eq!(
        since, 0,
        "the audit's own call must not count toward the next cadence trigger"
    );
}

/// A stub that records each request body, so a test can read the inventory the model was sent.
async fn stub_capturing(
    answer: String,
) -> (
    String,
    std::sync::Arc<std::sync::Mutex<Vec<serde_json::Value>>>,
) {
    let bodies = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = bodies.clone();
    let app = axum::Router::new().route(
        "/api/chat/completions",
        axum::routing::post(move |axum::Json(body): axum::Json<serde_json::Value>| {
            let answer = answer.clone();
            let captured = captured.clone();
            async move {
                captured.lock().expect("capture the request").push(body);
                axum::Json(json!({
                    "id": "chatcmpl-audit",
                    "model": "audit-model",
                    "choices": [{
                        "index": 0,
                        "message": {"role": "assistant", "content": answer},
                        "finish_reason": "stop"
                    }],
                    "usage": {
                        "prompt_tokens": 20,
                        "completion_tokens": 10,
                        "total_tokens": 30,
                        "cache_creation_input_tokens": 0,
                        "cache_read_input_tokens": 0
                    }
                }))
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, bodies)
}

/// P3.1 — the audit inventories the tenant's compiled recipe, not the built-in constant.
#[tokio::test]
async fn the_inventory_carries_the_tenants_copilot_recipe() {
    let db = common::TestDb::fresh().await;
    let (tenant, audit_id) = seed_audit(&db).await;

    let marker = "TENANT-EDITED copilot instruction: never invent a tool name";
    let mut tx = conveyor_store::begin_scoped(&db.owner, tenant)
        .await
        .expect("scope");
    let updated = sqlx::query(
        "UPDATE prompt_section s
            SET template = $1
           FROM prompt p
          WHERE p.id = s.prompt_id AND p.key = 'copilot_system' AND p.version = 1",
    )
    .bind(marker)
    .execute(&mut *tx)
    .await
    .expect("edit the tenant's recipe");
    assert_eq!(updated.rows_affected(), 1, "one system section edited");
    tx.commit().await.expect("commit");

    let answer = json!({
        "findings": [{
            "location": "copilot:SYSTEM_PROMPT",
            "evidence": "the tenant's own sentence",
            "pattern": "1a",
            "why_obsolete": "the audit must read the recipe that executes",
            "confidence": "medium",
            "action": "flag"
        }]
    })
    .to_string();
    let (base, bodies) = stub_capturing(answer).await;
    set_router(&db, tenant, &base).await;

    prompt_audit_run::run(
        &db.runtime,
        tenant,
        "conveyor-test",
        &json!({"audit_id": audit_id}),
    )
    .await
    .expect("the audit run");

    let bodies = bodies.lock().expect("captured requests");
    assert_eq!(bodies.len(), 1, "one bounded model call");
    let sent = bodies[0].to_string();
    assert!(
        sent.contains(marker),
        "the inventory must carry the tenant's compiled recipe text: {sent}"
    );
}

/// measure-truth.3 — the action-description surface is audited or named out of scope.
#[tokio::test]
async fn the_action_description_surface_is_audited_or_named_out_of_scope() {
    let db = common::TestDb::fresh().await;
    let (tenant, audit_id) =
        seed_audit_with_scope(&db, json!({"surfaces": ["actions"], "process_ids": []})).await;

    // No model call: the declared surface carries no authored text (S16 CCR-7), so the
    // inventory is empty and the audit must say WHY, not finish as a clean surface.
    prompt_audit_run::run(
        &db.runtime,
        tenant,
        "conveyor-test",
        &json!({"audit_id": audit_id}),
    )
    .await
    .expect("the audit finishes");

    let (scope, status, findings): (serde_json::Value, String, i32) =
        sqlx::query_as("SELECT scope, status, finding_count FROM prompt_audit WHERE id = $1")
            .bind(audit_id)
            .fetch_one(&db.super_pool)
            .await
            .expect("read the audit");
    assert_eq!(status, "succeeded");
    assert_eq!(findings, 0);
    let reason = scope["not_applicable"]["actions"]
        .as_str()
        .unwrap_or_default();
    assert!(
        reason.contains("S16 CCR-7") && reason.contains("no text to audit"),
        "the typed not-applicable reason is recorded: {scope}"
    );
}

/// Unit 1 — a `recipe` surface audit inventories the recipe's literal system sections and
/// persists the server-computed section identity on the finding (never the model's claim).
#[tokio::test]
async fn a_recipe_surface_audit_inventories_the_recipe_and_persists_section_identity() {
    let db = common::TestDb::fresh().await;
    let (tenant, audit_id) = seed_audit_with_scope(
        &db,
        json!({
            "surfaces": ["recipe"],
            "process_ids": [],
            "prompt_refs": ["recipe_probe@1"]
        }),
    )
    .await;

    let template = "Think step by step and answer.";
    let prompt_id: Uuid = sqlx::query_scalar(
        "INSERT INTO prompt (tenant_id, key, version, status, title)
         VALUES ($1, 'recipe_probe', 1, 'active', 'Recipe probe') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("insert prompt");
    sqlx::query(
        "INSERT INTO prompt_section
             (tenant_id, prompt_id, position, source_kind, required, template)
         VALUES ($1, $2, 1, 'system', true, $3)",
    )
    .bind(tenant.as_uuid())
    .bind(prompt_id)
    .bind(template)
    .execute(&db.super_pool)
    .await
    .expect("insert section");

    let expected_sha = conveyor_actions::spec::sha256_hex(template.as_bytes());
    let answer = json!({
        "findings": [{
            "location": "recipe:recipe_probe@1#1",
            "evidence": "Think step by step",
            "pattern": "1d",
            "why_obsolete": "incantation",
            "confidence": "high",
            "action": "remove",
            // A model's claimed identity is ignored; the server computes it from the recipe.
            "prompt_key": "invented",
            "prompt_version": 99,
            "section_position": 7,
            "section_sha256": "f".repeat(64)
        }]
    })
    .to_string();
    let (base, bodies) = stub_capturing(answer).await;
    set_router(&db, tenant, &base).await;

    prompt_audit_run::run(
        &db.runtime,
        tenant,
        "conveyor-test",
        &json!({"audit_id": audit_id}),
    )
    .await
    .expect("the recipe audit run");

    let sent = {
        let bodies = bodies.lock().expect("captured requests");
        assert_eq!(bodies.len(), 1, "one bounded model call");
        bodies[0].to_string()
    };
    assert!(
        sent.contains(template) && sent.contains("recipe:recipe_probe@1#1"),
        "the inventory carries the recipe section and its location: {sent}"
    );
    assert!(
        sent.contains(&format!("recipe_probe@1 sha256:{expected_sha}")),
        "the inventory carries the section identity: {sent}"
    );

    type FindingRow = (
        String,
        Option<String>,
        Option<i32>,
        Option<i32>,
        Option<String>,
    );
    let row: FindingRow = sqlx::query_as(
        "SELECT location, prompt_key, prompt_version, section_position, section_sha256
           FROM prompt_audit_finding
          WHERE tenant_id = $1 AND audit_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(audit_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("read the persisted finding");
    assert_eq!(row.0, "recipe:recipe_probe@1#1");
    assert_eq!(row.1.as_deref(), Some("recipe_probe"));
    assert_eq!(row.2, Some(1));
    assert_eq!(row.3, Some(1));
    assert_eq!(
        row.4.as_deref(),
        Some(expected_sha.as_str()),
        "the server-computed section sha, not the model's claim"
    );
}

/// Unit 1 — with no `prompt_refs`, the recipe inventory reads each key's active version and its
/// latest draft, bounded, and never a retired version.
#[tokio::test]
async fn the_recipe_inventory_defaults_to_active_and_latest_draft() {
    let db = common::TestDb::fresh().await;
    let (tenant, audit_id) =
        seed_audit_with_scope(&db, json!({"surfaces": ["recipe"], "process_ids": []})).await;

    for (key, status, marker) in [
        ("active_probe", "active", "ACTIVE-PROBE-TEXT"),
        ("draft_probe", "draft", "DRAFT-PROBE-TEXT"),
        ("retired_probe", "retired", "RETIRED-PROBE-TEXT"),
    ] {
        let prompt_id: Uuid = sqlx::query_scalar(
            "INSERT INTO prompt (tenant_id, key, version, status, title)
             VALUES ($1, $2, 1, $3, $2) RETURNING id",
        )
        .bind(tenant.as_uuid())
        .bind(key)
        .bind(status)
        .fetch_one(&db.super_pool)
        .await
        .expect("insert prompt");
        sqlx::query(
            "INSERT INTO prompt_section
                 (tenant_id, prompt_id, position, source_kind, required, template)
             VALUES ($1, $2, 1, 'system', true, $3)",
        )
        .bind(tenant.as_uuid())
        .bind(prompt_id)
        .bind(marker)
        .execute(&db.super_pool)
        .await
        .expect("insert section");
    }

    let answer = json!({"findings": []}).to_string();
    let (base, bodies) = stub_capturing(answer).await;
    set_router(&db, tenant, &base).await;

    prompt_audit_run::run(
        &db.runtime,
        tenant,
        "conveyor-test",
        &json!({"audit_id": audit_id}),
    )
    .await
    .expect("the recipe audit run");

    let bodies = bodies.lock().expect("captured requests");
    let sent = bodies[0].to_string();
    assert!(
        sent.contains("ACTIVE-PROBE-TEXT"),
        "an active recipe is inventoried: {sent}"
    );
    assert!(
        sent.contains("DRAFT-PROBE-TEXT"),
        "the latest draft is inventoried: {sent}"
    );
    assert!(
        !sent.contains("RETIRED-PROBE-TEXT"),
        "a retired recipe is not inventoried: {sent}"
    );
}

/// Insert a `running` prompt audit for `tenant`, with `updated_at` `minutes_old` in the past.
async fn insert_running_audit(db: &common::TestDb, tenant: TenantId, minutes_old: i32) -> Uuid {
    // `requested_by` is non-null so the audit is a manual one: the partial unique index allows
    // only one live cadence-created (`requested_by IS NULL`) audit per tenant.
    sqlx::query_scalar(
        "INSERT INTO prompt_audit
             (tenant_id, scope, target_model, prompt_ref, status, requested_by, updated_at)
         VALUES ($1, $2, 'audit-model', 'prompt_audit@1', 'running', $3,
                 now() - make_interval(mins => $4))
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(json!({"surfaces": ["copilot"], "process_ids": []}))
    .bind(Uuid::now_v7())
    .bind(minutes_old)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert a running prompt audit")
}

async fn audit_status(db: &common::TestDb, audit_id: Uuid) -> (String, Option<String>) {
    sqlx::query_as("SELECT status, error FROM prompt_audit WHERE id = $1")
        .bind(audit_id)
        .fetch_one(&db.super_pool)
        .await
        .expect("read the audit")
}

/// Seed a second tenant with an aged running audit, for isolation tests.
async fn seed_other_tenant_prompt_audit(db: &common::TestDb) -> (TenantId, Uuid) {
    let tenant_id: Uuid =
        sqlx::query_scalar("INSERT INTO tenant (slug, name) VALUES ($1, 'S16 B') RETURNING id")
            .bind(format!("s16-b-{}", Uuid::now_v7()))
            .fetch_one(&db.super_pool)
            .await
            .expect("seed the other tenant");
    let tenant = TenantId::from_uuid(tenant_id).expect("non-nil tenant");
    let audit = insert_running_audit(db, tenant, 10).await;
    (tenant, audit)
}

/// A failure-recording write that refuses is retried boundedly, logged, folded into the returned
/// failure (which keeps the original permanence), and leaves the audit `running`; once the fault
/// is removed the same running audit re-enters and records `failed`.
#[tokio::test]
async fn a_failure_recording_write_failure_is_surfaced_and_retried() {
    let db = common::TestDb::fresh().await;
    let (tenant, audit_id) = seed_audit(&db).await;
    let base = stub("this is not JSON".to_owned()).await;
    set_router(&db, tenant, &base).await;

    let function = common::install_raising_trigger(
        &db.owner,
        "prompt_audit_failed_transition_failure",
        "prompt_audit",
        "UPDATE",
        Some("NEW.status = 'failed'"),
        "forced prompt audit failure write",
    )
    .await;

    let failure = prompt_audit_run::run(
        &db.runtime,
        tenant,
        "conveyor-test",
        &json!({"audit_id": audit_id}),
    )
    .await
    .expect_err("the forced recording failure is surfaced");
    assert!(
        failure.permanent,
        "the original malformed-answer failure stays permanent: {failure:?}"
    );
    assert!(
        failure.message.contains("not JSON"),
        "the original failure is preserved: {}",
        failure.message
    );
    assert!(
        failure.message.contains("recording failed")
            && failure
                .message
                .contains("forced prompt audit failure write"),
        "the recording failure is folded into the returned message: {}",
        failure.message
    );

    let (status, error) = audit_status(&db, audit_id).await;
    assert_eq!(
        status, "running",
        "the blocked failure write leaves the audit running"
    );
    assert!(error.is_none(), "no partial error write landed");
    let events: i64 =
        sqlx::query_scalar("SELECT count(*) FROM event WHERE type = 'prompt_audit.completed'")
            .fetch_one(&db.super_pool)
            .await
            .expect("count events");
    assert_eq!(
        events, 0,
        "the rolled-back failure transaction emitted no completion"
    );

    common::drop_raising_trigger(
        &db.owner,
        "prompt_audit_failed_transition_failure",
        "prompt_audit",
        &function,
    )
    .await;

    // Positive control: the same running audit re-enters (running -> running is a no-op) and
    // now records its malformed-answer failure.
    let failure = prompt_audit_run::run(
        &db.runtime,
        tenant,
        "conveyor-test",
        &json!({"audit_id": audit_id}),
    )
    .await
    .expect_err("the answer is still malformed");
    assert!(failure.permanent, "{failure:?}");
    let (status, error) = audit_status(&db, audit_id).await;
    assert_eq!(status, "failed");
    assert!(
        error.unwrap_or_default().contains("not JSON"),
        "the original error is recorded"
    );
    let events: i64 =
        sqlx::query_scalar("SELECT count(*) FROM event WHERE type = 'prompt_audit.completed'")
            .fetch_one(&db.super_pool)
            .await
            .expect("count events");
    assert_eq!(events, 1, "the failure is announced once the write lands");
}

/// An aged `running` audit with no live owning job is failed with `reconciled: job gone`; an
/// audit with a live job and a fresh orphan are left alone.
#[tokio::test]
async fn orphaned_running_audits_are_reconciled_but_live_and_fresh_ones_are_untouched() {
    let db = common::TestDb::fresh().await;
    let (tenant, _seed) = seed_audit(&db).await;
    let orphan = insert_running_audit(&db, tenant, 10).await;
    let alive = insert_running_audit(&db, tenant, 10).await;
    let fresh = insert_running_audit(&db, tenant, 0).await;
    {
        let mut tx = conveyor_store::begin_scoped(&db.owner, tenant)
            .await
            .expect("scope");
        conveyor_store::jobs::enqueue_tx(
            &mut tx,
            tenant,
            "prompt_audit.run",
            &format!("prompt_audit:{alive}"),
            json!({"audit_id": alive}),
            None,
            3,
        )
        .await
        .expect("enqueue the owning job");
        tx.commit().await.expect("commit");
    }

    conveyor_server::audit_reconciler::reconcile(&db.runtime, tenant)
        .await
        .expect("reconcile");

    let (status, error) = audit_status(&db, orphan).await;
    assert_eq!(status, "failed");
    assert_eq!(error.as_deref(), Some("reconciled: job gone"));
    assert_eq!(
        audit_status(&db, alive).await.0,
        "running",
        "a running audit with a live owning job is left alone"
    );
    assert_eq!(
        audit_status(&db, fresh).await.0,
        "running",
        "a fresh running row is inside the stale window"
    );
    let events: i64 =
        sqlx::query_scalar("SELECT count(*) FROM event WHERE type = 'prompt_audit.completed'")
            .fetch_one(&db.super_pool)
            .await
            .expect("count events");
    assert_eq!(events, 1, "only the reconciled audit is announced");
    let payload: serde_json::Value = sqlx::query_scalar(
        "SELECT payload FROM event WHERE type = 'prompt_audit.completed' AND aggregate_id = $1",
    )
    .bind(orphan)
    .fetch_one(&db.super_pool)
    .await
    .expect("read the event payload");
    assert_eq!(payload["status"], json!("failed"));

    // A dead owning job no longer protects the audit: the next pass reconciles it.
    sqlx::query(
        "UPDATE job SET status = 'dead', lease_until = NULL, lease_token = NULL
          WHERE kind = 'prompt_audit.run' AND dedupe_key = $1",
    )
    .bind(format!("prompt_audit:{alive}"))
    .execute(&db.super_pool)
    .await
    .expect("kill the owning job");
    conveyor_server::audit_reconciler::reconcile(&db.runtime, tenant)
        .await
        .expect("reconcile");
    let (status, error) = audit_status(&db, alive).await;
    assert_eq!(status, "failed");
    assert_eq!(error.as_deref(), Some("reconciled: job gone"));
}

/// A database failure while writing the audit's context manifest is retryable and fails closed:
/// the model is not called, the audit stays `running` with the reason on the returned job
/// failure, the manifest transaction rolls back entirely (no orphan copilot call when the
/// instruction call fails), and the retry records each call once.
#[tokio::test]
async fn a_manifest_write_failure_fails_closed_and_keeps_retry_semantics() {
    let db = common::TestDb::fresh().await;
    let (tenant, audit_id) = seed_audit(&db).await;
    let (base, bodies) = stub_capturing(json!({"findings": []}).to_string()).await;
    set_router(&db, tenant, &base).await;

    // Fail only the second call (the audit instruction) so the test proves the copilot call
    // inserted before it in the same transaction is rolled back too.
    let function = common::install_raising_trigger(
        &db.owner,
        "prompt_audit_manifest_call_failure",
        "run_context_call",
        "INSERT",
        Some("NEW.action = 'prompt_audit.run'"),
        "forced context manifest write failure",
    )
    .await;

    let failure = prompt_audit_run::run(
        &db.runtime,
        tenant,
        "conveyor-test",
        &json!({"audit_id": audit_id}),
    )
    .await
    .expect_err("a manifest write failure must fail the job");
    assert!(
        !failure.permanent,
        "a database manifest failure stays retryable: {failure:?}"
    );
    assert!(
        failure.message.contains("context manifest")
            && failure
                .message
                .contains("forced context manifest write failure"),
        "the database reason is preserved: {}",
        failure.message
    );
    let (status, error) = audit_status(&db, audit_id).await;
    assert_eq!(
        status, "running",
        "a retryable manifest failure leaves the audit for the retry"
    );
    assert!(error.is_none(), "no error is recorded on a running audit");
    assert!(
        bodies.lock().expect("captured requests").is_empty(),
        "the model is not called when the manifest cannot be recorded"
    );
    let manifests: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM run_context_manifest
          WHERE tenant_id = $1 AND prompt_audit_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(audit_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("count manifest rows");
    assert_eq!(
        manifests, 0,
        "the failed manifest transaction rolls back the earlier call too"
    );

    common::drop_raising_trigger(
        &db.owner,
        "prompt_audit_manifest_call_failure",
        "run_context_call",
        &function,
    )
    .await;

    prompt_audit_run::run(
        &db.runtime,
        tenant,
        "conveyor-test",
        &json!({"audit_id": audit_id}),
    )
    .await
    .expect("the retry lands once the write succeeds");

    let (status, error) = audit_status(&db, audit_id).await;
    assert_eq!(status, "succeeded");
    assert!(error.is_none());
    assert_eq!(
        bodies.lock().expect("captured requests").len(),
        1,
        "one model call on the successful retry"
    );
    let calls: Vec<(i32, String)> = sqlx::query_as(
        "SELECT c.call_index, c.action
           FROM run_context_manifest m
           JOIN run_context_call c
             ON c.manifest_id = m.id AND c.tenant_id = m.tenant_id
          WHERE m.tenant_id = $1 AND m.prompt_audit_id = $2
          ORDER BY c.call_index",
    )
    .bind(tenant.as_uuid())
    .bind(audit_id)
    .fetch_all(&db.super_pool)
    .await
    .expect("read the audit manifest calls");
    assert_eq!(
        calls,
        vec![
            (1, "prompt_audit.copilot".to_owned()),
            (2, "prompt_audit.run".to_owned()),
        ],
        "the retry records each compiled prompt once, in order"
    );
}

/// An inventory failure after the copilot recipe compiled must not leave a context-manifest call
/// for a prompt the model never received, and records the audit `failed`.
#[tokio::test]
async fn an_inventory_failure_leaves_no_orphan_manifest_call() {
    let db = common::TestDb::fresh().await;
    let (tenant, audit_id) = seed_audit_with_scope(
        &db,
        json!({"surfaces": ["copilot", "processes"], "process_ids": []}),
    )
    .await;
    let (base, bodies) = stub_capturing(json!({"findings": []}).to_string()).await;
    set_router(&db, tenant, &base).await;

    sqlx::query("REVOKE SELECT ON process FROM conveyor_runtime")
        .execute(&db.super_pool)
        .await
        .expect("revoke the runtime role's process read");

    let failure = prompt_audit_run::run(
        &db.runtime,
        tenant,
        "conveyor-test",
        &json!({"audit_id": audit_id}),
    )
    .await
    .expect_err("the process inventory read fails");
    assert!(failure.permanent, "{failure:?}");

    let (status, error) = audit_status(&db, audit_id).await;
    assert_eq!(status, "failed");
    assert!(
        error.unwrap_or_default().contains("process"),
        "the inventory error is recorded on the audit"
    );
    let manifests: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM run_context_manifest
          WHERE tenant_id = $1 AND prompt_audit_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(audit_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("count manifest rows");
    assert_eq!(
        manifests, 0,
        "an inventory failure leaves no manifest call for a prompt never sent"
    );
    assert!(
        bodies.lock().expect("captured requests").is_empty(),
        "the model is not called when inventory fails"
    );
}

async fn manifest_calls_for_audit(
    db: &common::TestDb,
    tenant: TenantId,
    audit_id: Uuid,
) -> Vec<(i32, String)> {
    sqlx::query_as(
        "SELECT c.call_index, c.action
           FROM run_context_manifest m
           JOIN run_context_call c
             ON c.manifest_id = m.id AND c.tenant_id = m.tenant_id
          WHERE m.tenant_id = $1 AND m.prompt_audit_id = $2
          ORDER BY c.call_index",
    )
    .bind(tenant.as_uuid())
    .bind(audit_id)
    .fetch_all(&db.super_pool)
    .await
    .expect("read the audit manifest calls")
}

/// A retry after a transient upstream model failure re-enters the run with the audit's manifest
/// already recorded; the recorded calls are reused rather than duplicated.
#[tokio::test]
async fn a_retry_after_a_transient_model_failure_does_not_duplicate_manifest_calls() {
    let db = common::TestDb::fresh().await;
    let (tenant, audit_id) = seed_audit(&db).await;
    let base = stub_transient_failure_then(json!({"findings": []}).to_string()).await;
    set_router(&db, tenant, &base).await;

    let failure = prompt_audit_run::run(
        &db.runtime,
        tenant,
        "conveyor-test",
        &json!({"audit_id": audit_id}),
    )
    .await
    .expect_err("the first model call answers 500");
    assert!(
        !failure.permanent,
        "an upstream 5xx stays retryable: {failure:?}"
    );
    let (status, error) = audit_status(&db, audit_id).await;
    assert_eq!(
        status, "running",
        "a transient model failure leaves the audit for the retry"
    );
    assert!(error.is_none(), "no error is recorded on a running audit");

    let expected = vec![
        (1, "prompt_audit.copilot".to_owned()),
        (2, "prompt_audit.run".to_owned()),
    ];
    assert_eq!(
        manifest_calls_for_audit(&db, tenant, audit_id).await,
        expected,
        "the manifest is recorded before the failed model call"
    );

    prompt_audit_run::run(
        &db.runtime,
        tenant,
        "conveyor-test",
        &json!({"audit_id": audit_id}),
    )
    .await
    .expect("the retry succeeds");

    let (status, error) = audit_status(&db, audit_id).await;
    assert_eq!(status, "succeeded");
    assert!(error.is_none());
    assert_eq!(
        manifest_calls_for_audit(&db, tenant, audit_id).await,
        expected,
        "the retry reuses the recorded calls instead of inserting duplicates"
    );
    let manifests: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM run_context_manifest
          WHERE tenant_id = $1 AND prompt_audit_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(audit_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("count manifest rows");
    assert_eq!(manifests, 1, "the retry does not create a second manifest");
}

/// The sweep is tenant-scoped: reconciling tenant A must not touch tenant B's orphan.
#[tokio::test]
async fn the_prompt_audit_reconciler_never_crosses_tenants() {
    let db = common::TestDb::fresh().await;
    let (tenant, _seed) = seed_audit(&db).await;
    let own = insert_running_audit(&db, tenant, 10).await;
    let (other_tenant, other_audit) = seed_other_tenant_prompt_audit(&db).await;

    conveyor_server::audit_reconciler::reconcile(&db.runtime, tenant)
        .await
        .expect("reconcile tenant A");
    assert_eq!(audit_status(&db, own).await.0, "failed");
    assert_eq!(
        audit_status(&db, other_audit).await.0,
        "running",
        "tenant B's audit is outside tenant A's sweep"
    );

    conveyor_server::audit_reconciler::reconcile(&db.runtime, other_tenant)
        .await
        .expect("reconcile tenant B");
    let (status, error) = audit_status(&db, other_audit).await;
    assert_eq!(status, "failed");
    assert_eq!(error.as_deref(), Some("reconciled: job gone"));
}
