#![forbid(unsafe_code)]
//! Migration 0238: context manifests anchored to a turn, an eval run or a prompt audit beside
//! the run anchor, with tenant-composite anchor FKs, one-anchor/mutual-exclusion CHECKs, partial
//! unique indexes, forced RLS, and the eval slot attribution constraints on the call rows.
//!
//! `cargo test -p conveyor-store --test context_manifest_schema -- --nocapture`.

#[path = "support/mod.rs"]
mod support;

use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use conveyor_store::context_manifest::{
    ContextAnchor, ContextManifestError, NewContextCall, record_anchor_call_tx,
};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

fn sqlstate(error: &sqlx::Error) -> Option<String> {
    match error {
        sqlx::Error::Database(database) => database.code().map(|code| code.into_owned()),
        _ => None,
    }
}

fn call() -> NewContextCall<'static> {
    NewContextCall {
        run_step_id: None,
        action: "agent.run",
        prompt_ref: "agent@1",
        prompt_version: "1",
        prompt_sha256: "0000000000000000000000000000000000000000000000000000000000000000",
        model_ref: Some("router/medium"),
        eligible_sources: json!([]),
        eligible_memory: json!([]),
        entries: json!([]),
        policy: json!({}),
        budget: json!({}),
        reconstructable: true,
        missing: Vec::new(),
        eval_case_id: None,
        eval_rep: None,
        eval_attempt: None,
    }
}

/// One tenant plus a conversation turn, an eval run, its case and a prompt audit to anchor to.
struct Anchors {
    tenant: Uuid,
    run: Uuid,
    turn: Uuid,
    eval_run: Uuid,
    case_id: Uuid,
    audit: Uuid,
}

async fn seed_anchors(pool: &PgPool, slug: &str) -> Anchors {
    let seeded = support::seed_tenant(pool, slug).await;
    let conversation: Uuid = sqlx::query_scalar(
        "INSERT INTO conversation (tenant_id, user_id, project_id)
         VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(seeded.user)
    .bind(seeded.project)
    .fetch_one(pool)
    .await
    .expect("insert conversation");
    let turn: Uuid = sqlx::query_scalar(
        "INSERT INTO conversation_turn (tenant_id, conversation_id, seq, role, body)
         VALUES ($1, $2, 1, 'assistant', '') RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(conversation)
    .fetch_one(pool)
    .await
    .expect("insert conversation turn");
    let eval_id: Uuid = sqlx::query_scalar(
        "INSERT INTO eval (tenant_id, name, subject_kind, entry_action)
         VALUES ($1, 'anchor schema eval', 'completions', 'completions.create') RETURNING id",
    )
    .bind(seeded.tenant)
    .fetch_one(pool)
    .await
    .expect("insert eval");
    let version_id: Uuid = sqlx::query_scalar(
        "INSERT INTO eval_version (tenant_id, eval_id, version, digest)
         VALUES ($1, $2, 1, 'schema-digest') RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(eval_id)
    .fetch_one(pool)
    .await
    .expect("insert eval version");
    let eval_run: Uuid = sqlx::query_scalar(
        "INSERT INTO eval_run (tenant_id, eval_id, version_id, variant)
         VALUES ($1, $2, $3, 'baseline') RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(eval_id)
    .bind(version_id)
    .fetch_one(pool)
    .await
    .expect("insert eval run");
    let case_id: Uuid = sqlx::query_scalar(
        "INSERT INTO eval_case (tenant_id, version_id, ordinal, input)
         VALUES ($1, $2, 0, '{}') RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(version_id)
    .fetch_one(pool)
    .await
    .expect("insert eval case");
    let audit: Uuid = sqlx::query_scalar(
        "INSERT INTO prompt_audit (tenant_id, scope, target_model, prompt_ref, status)
         VALUES ($1, '{}'::jsonb, 'schema-model', 'prompt_audit@1', 'queued') RETURNING id",
    )
    .bind(seeded.tenant)
    .fetch_one(pool)
    .await
    .expect("insert prompt audit");
    Anchors {
        tenant: seeded.tenant,
        run: seeded.run,
        turn,
        eval_run,
        case_id,
        audit,
    }
}

async fn insert_manifest(
    pool: &PgPool,
    tenant: Uuid,
    column: &str,
    anchor: Uuid,
) -> Result<Uuid, sqlx::Error> {
    let sql = format!(
        "INSERT INTO run_context_manifest (tenant_id, {column}) VALUES ($1, $2) RETURNING id"
    );
    sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(tenant)
        .bind(anchor)
        .fetch_one(pool)
        .await
}

#[allow(clippy::too_many_arguments)]
async fn insert_call(
    pool: &PgPool,
    tenant: Uuid,
    manifest: Uuid,
    call_index: i32,
    sha: &str,
    case_id: Option<Uuid>,
    rep: Option<i32>,
    attempt: Option<i32>,
) -> Result<sqlx::postgres::PgQueryResult, sqlx::Error> {
    sqlx::query(
        "INSERT INTO run_context_call
             (tenant_id, manifest_id, call_index, action, prompt_ref, prompt_version,
              prompt_sha256, eval_case_id, eval_rep, eval_attempt)
         VALUES ($1, $2, $3, 'eval.prompt_subject', 'agent@1', '1', $4, $5, $6, $7)",
    )
    .bind(tenant)
    .bind(manifest)
    .bind(call_index)
    .bind(sha)
    .bind(case_id)
    .bind(rep)
    .bind(attempt)
    .execute(pool)
    .await
}

// @verify=PMC.1
#[tokio::test]
async fn migration_238_applies_and_rls_is_forced_on_both_manifest_tables() {
    let db = support::TestDb::fresh().await;
    let applied: Option<(i64, bool)> =
        sqlx::query_as("SELECT version, success FROM _sqlx_migrations WHERE version = 238")
            .fetch_optional(&db.super_pool)
            .await
            .expect("read _sqlx_migrations");
    assert_eq!(
        applied,
        Some((238, true)),
        "0238 must be applied and successful"
    );

    let tables = ["run_context_manifest", "run_context_call"];
    let flags: Vec<(String, bool, bool)> = sqlx::query_as(
        "SELECT relname, relrowsecurity, relforcerowsecurity
           FROM pg_class
          WHERE relname = ANY($1)
          ORDER BY relname",
    )
    .bind(tables)
    .fetch_all(&db.super_pool)
    .await
    .expect("read pg_class row-security flags");
    assert_eq!(flags.len(), 2);
    for (table, enabled, forced) in &flags {
        assert!(enabled, "{table}: ENABLE ROW LEVEL SECURITY is missing");
        assert!(forced, "{table}: FORCE ROW LEVEL SECURITY is missing");
    }

    // The anchor columns are nullable and the eval-slot columns exist on the call table.
    let nullables: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT table_name, column_name, is_nullable
           FROM information_schema.columns
          WHERE table_schema = 'public'
            AND ((table_name = 'run_context_manifest'
                  AND column_name IN ('run_id', 'conversation_turn_id', 'eval_run_id',
                                      'prompt_audit_id'))
              OR (table_name = 'run_context_call'
                  AND column_name IN ('eval_case_id', 'eval_rep', 'eval_attempt')))
          ORDER BY table_name, column_name",
    )
    .fetch_all(&db.super_pool)
    .await
    .expect("read information_schema.columns");
    assert_eq!(nullables.len(), 7, "{nullables:?}");
    assert!(
        nullables.iter().all(|(_, _, nullable)| nullable == "YES"),
        "all anchor and eval-slot columns are nullable for expand-only: {nullables:?}"
    );

    // Cross-tenant read is refused by RLS, owner unscoped sees nothing (FORCE), superuser
    // positive control sees the row.
    let a = seed_anchors(&db.super_pool, "schema-rls-a").await;
    let b = seed_anchors(&db.super_pool, "schema-rls-b").await;
    let manifest = insert_manifest(&db.super_pool, a.tenant, "conversation_turn_id", a.turn)
        .await
        .expect("insert tenant A manifest");
    let tenant_b = TenantId::from_uuid(b.tenant).expect("non-nil");
    let mut tx = begin_scoped(&db.runtime, tenant_b).await.expect("scope B");
    let visible: i64 =
        sqlx::query_scalar("SELECT count(*) FROM run_context_manifest WHERE id = $1")
            .bind(manifest)
            .fetch_one(&mut *tx)
            .await
            .expect("scoped read");
    assert_eq!(visible, 0, "tenant B must not see tenant A's manifest");
    tx.rollback().await.expect("roll back");
    let owner_total: i64 = sqlx::query_scalar("SELECT count(*) FROM run_context_manifest")
        .fetch_one(&db.owner)
        .await
        .expect("owner unscoped read");
    assert_eq!(
        owner_total, 0,
        "the schema owner sees nothing without a scope (FORCE)"
    );
    let super_total: i64 = sqlx::query_scalar("SELECT count(*) FROM run_context_manifest")
        .fetch_one(&db.super_pool)
        .await
        .expect("superuser read");
    assert_eq!(super_total, 1, "the superuser control sees A's row");
}

#[tokio::test]
async fn one_anchor_check_rejects_zero_or_two_anchors_and_accepts_each_anchor() {
    let db = support::TestDb::fresh().await;
    let a = seed_anchors(&db.super_pool, "schema-anchors-a").await;

    // 0 anchors -> CHECK violation.
    let zero = sqlx::query("INSERT INTO run_context_manifest (tenant_id) VALUES ($1)")
        .bind(a.tenant)
        .execute(&db.super_pool)
        .await
        .expect_err("an unanchored manifest must be refused");
    assert_eq!(
        sqlstate(&zero).as_deref(),
        Some("23514"),
        "expected 23514, got {zero}"
    );

    // 2 anchors -> CHECK violation.
    let two = sqlx::query(
        "INSERT INTO run_context_manifest (tenant_id, run_id, conversation_turn_id)
         VALUES ($1, $2, $3)",
    )
    .bind(a.tenant)
    .bind(a.run)
    .bind(a.turn)
    .execute(&db.super_pool)
    .await
    .expect_err("a doubly-anchored manifest must be refused");
    assert_eq!(
        sqlstate(&two).as_deref(),
        Some("23514"),
        "expected 23514, got {two}"
    );

    // Each single anchor is accepted, and a second manifest on the same non-run anchor is
    // refused by the partial unique index.
    for (column, anchor) in [
        ("run_id", a.run),
        ("conversation_turn_id", a.turn),
        ("eval_run_id", a.eval_run),
        ("prompt_audit_id", a.audit),
    ] {
        insert_manifest(&db.super_pool, a.tenant, column, anchor)
            .await
            .unwrap_or_else(|error| panic!("single {column} anchor must be accepted: {error}"));
        let duplicate = insert_manifest(&db.super_pool, a.tenant, column, anchor)
            .await
            .expect_err("a second manifest on the same anchor must be refused");
        assert_eq!(
            sqlstate(&duplicate).as_deref(),
            Some("23505"),
            "{column}: expected unique violation, got {duplicate}"
        );
    }
}

#[tokio::test]
async fn cross_tenant_anchor_fk_is_refused_and_the_old_run_upsert_still_works() {
    let db = support::TestDb::fresh().await;
    let a = seed_anchors(&db.super_pool, "schema-fk-a").await;
    let b = seed_anchors(&db.super_pool, "schema-fk-b").await;

    // Every anchor is a tenant-composite FK: tenant A cannot anchor to tenant B's row.
    for (column, foreign) in [
        ("run_id", b.run),
        ("conversation_turn_id", b.turn),
        ("eval_run_id", b.eval_run),
        ("prompt_audit_id", b.audit),
    ] {
        let refused = insert_manifest(&db.super_pool, a.tenant, column, foreign)
            .await
            .expect_err("a cross-tenant anchor must violate the composite foreign key");
        assert_eq!(
            sqlstate(&refused).as_deref(),
            Some("23503"),
            "{column}: expected foreign-key violation, got {refused}"
        );
    }

    // The prior release's statement: INSERT on (tenant_id, run_id) with
    // ON CONFLICT (tenant_id, run_id), unchanged by 0238.
    let first: Uuid = sqlx::query_scalar(
        "INSERT INTO run_context_manifest (tenant_id, run_id)
         VALUES ($1, $2)
         ON CONFLICT (tenant_id, run_id)
         DO UPDATE SET updated_at = now()
         RETURNING id",
    )
    .bind(a.tenant)
    .bind(a.run)
    .fetch_one(&db.super_pool)
    .await
    .expect("prior-release run manifest insert");
    let second: Uuid = sqlx::query_scalar(
        "INSERT INTO run_context_manifest (tenant_id, run_id)
         VALUES ($1, $2)
         ON CONFLICT (tenant_id, run_id)
         DO UPDATE SET updated_at = now()
         RETURNING id",
    )
    .bind(a.tenant)
    .bind(a.run)
    .fetch_one(&db.super_pool)
    .await
    .expect("prior-release run manifest upsert");
    assert_eq!(
        first, second,
        "ON CONFLICT (tenant_id, run_id) updates in place"
    );
    let count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM run_context_manifest WHERE tenant_id = $1 AND run_id = $2",
    )
    .bind(a.tenant)
    .bind(a.run)
    .fetch_one(&db.super_pool)
    .await
    .expect("count manifests");
    assert_eq!(count, 1);

    // The prior release's call insert names neither the anchor nor eval-slot columns.
    sqlx::query(
        "INSERT INTO run_context_call
             (tenant_id, manifest_id, call_index, run_step_id, action, prompt_ref,
              prompt_version, prompt_sha256, model_ref, eligible_sources, eligible_memory,
              entries, policy, budget, reconstructable, missing)
         VALUES ($1, $2, 1, NULL, 'agent.run', 'agent@1', '1', $3, 'm', '[]'::jsonb,
                 '[]'::jsonb, '[]'::jsonb, '{}'::jsonb, '{}'::jsonb, true, '[]'::jsonb)",
    )
    .bind(a.tenant)
    .bind(first)
    .bind("a".repeat(64))
    .execute(&db.super_pool)
    .await
    .expect("prior-release run_context_call insert");
}

#[tokio::test]
async fn eval_slot_constraints_and_anchor_extensions_are_enforced() {
    let db = support::TestDb::fresh().await;
    let a = seed_anchors(&db.super_pool, "schema-slots-a").await;
    let b = seed_anchors(&db.super_pool, "schema-slots-b").await;

    let eval_manifest = insert_manifest(&db.super_pool, a.tenant, "eval_run_id", a.eval_run)
        .await
        .expect("eval manifest");
    let turn_manifest = insert_manifest(&db.super_pool, a.tenant, "conversation_turn_id", a.turn)
        .await
        .expect("turn manifest");
    let sha = "b".repeat(64);

    // Partial slot attribution is refused.
    let partial = insert_call(
        &db.super_pool,
        a.tenant,
        eval_manifest,
        1,
        &sha,
        Some(a.case_id),
        None,
        None,
    )
    .await;
    assert_eq!(
        sqlstate(&partial.expect_err("partial eval slot")).as_deref(),
        Some("23514")
    );
    // Range checks mirror eval_attempt_error/eval_case_result.
    let bad_rep = insert_call(
        &db.super_pool,
        a.tenant,
        eval_manifest,
        2,
        &sha,
        Some(a.case_id),
        Some(-1),
        Some(1),
    )
    .await;
    assert_eq!(
        sqlstate(&bad_rep.expect_err("negative eval rep")).as_deref(),
        Some("23514")
    );
    let bad_attempt = insert_call(
        &db.super_pool,
        a.tenant,
        eval_manifest,
        3,
        &sha,
        Some(a.case_id),
        Some(0),
        Some(0),
    )
    .await;
    assert_eq!(
        sqlstate(&bad_attempt.expect_err("zero eval attempt")).as_deref(),
        Some("23514")
    );

    // A complete slot is accepted once per (manifest, case, rep, attempt).
    let case_id = a.case_id;
    insert_call(
        &db.super_pool,
        a.tenant,
        eval_manifest,
        4,
        &sha,
        Some(case_id),
        Some(0),
        Some(1),
    )
    .await
    .expect("complete eval slot");
    let duplicate = insert_call(
        &db.super_pool,
        a.tenant,
        eval_manifest,
        5,
        &sha,
        Some(case_id),
        Some(0),
        Some(1),
    )
    .await;
    assert_eq!(
        sqlstate(&duplicate.expect_err("duplicate eval slot")).as_deref(),
        Some("23505")
    );
    // NULL slots on another manifest remain unconstrained.
    insert_call(
        &db.super_pool,
        a.tenant,
        turn_manifest,
        1,
        &sha,
        None,
        None,
        None,
    )
    .await
    .expect("null eval slot on a turn manifest");
    insert_call(
        &db.super_pool,
        a.tenant,
        turn_manifest,
        2,
        &sha,
        None,
        None,
        None,
    )
    .await
    .expect("a second null-slot call");

    // Store-level validation: eval slots need an eval-run anchor, run steps need a run anchor,
    // and a foreign anchor is refused before any write.
    let tenant = TenantId::from_uuid(a.tenant).expect("non-nil");
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let mut slot_call = call();
    slot_call.action = "eval.prompt_subject";
    slot_call.eval_case_id = Some(case_id);
    slot_call.eval_rep = Some(0);
    slot_call.eval_attempt = Some(1);
    assert!(matches!(
        record_anchor_call_tx(
            &mut tx,
            tenant,
            ContextAnchor::ConversationTurn(a.turn),
            &slot_call
        )
        .await,
        Err(ContextManifestError::EvalSlotRequiresEvalRun)
    ));
    let mut step_call = call();
    step_call.run_step_id = Some(Uuid::now_v7());
    assert!(matches!(
        record_anchor_call_tx(
            &mut tx,
            tenant,
            ContextAnchor::ConversationTurn(a.turn),
            &step_call
        )
        .await,
        Err(ContextManifestError::RunStepRequiresRun)
    ));
    assert!(matches!(
        record_anchor_call_tx(
            &mut tx,
            tenant,
            ContextAnchor::ConversationTurn(b.turn),
            &call()
        )
        .await,
        Err(ContextManifestError::AnchorNotFound { .. })
    ));
    tx.rollback().await.expect("roll back");
}

#[tokio::test]
async fn eval_slot_requires_eval_run_anchor_and_eval_case_in_same_tenant() {
    let db = support::TestDb::fresh().await;
    let a = seed_anchors(&db.super_pool, "schema-slot-anchor-a").await;
    let b = seed_anchors(&db.super_pool, "schema-slot-anchor-b").await;
    let sha = "c".repeat(64);
    let eval_manifest = insert_manifest(&db.super_pool, a.tenant, "eval_run_id", a.eval_run)
        .await
        .expect("eval manifest");
    let turn_manifest = insert_manifest(&db.super_pool, a.tenant, "conversation_turn_id", a.turn)
        .await
        .expect("turn manifest");
    let audit_manifest = insert_manifest(&db.super_pool, a.tenant, "prompt_audit_id", a.audit)
        .await
        .expect("audit manifest");

    // A complete eval slot on a non-eval anchor is refused structurally by the trigger, not
    // only by the store's Rust validation.
    for (label, manifest) in [("turn", turn_manifest), ("audit", audit_manifest)] {
        let refused = insert_call(
            &db.super_pool,
            a.tenant,
            manifest,
            1,
            &sha,
            Some(a.case_id),
            Some(0),
            Some(1),
        )
        .await;
        let error = refused.expect_err("an eval slot on a non-eval anchor must be refused");
        assert_eq!(
            sqlstate(&error).as_deref(),
            Some("23514"),
            "{label}: expected check violation, got {error}"
        );
        assert!(
            error.to_string().contains("eval_run-anchored"),
            "{label}: the refusal names the required anchor: {error}"
        );
    }

    // Tenant A's eval manifest cannot attribute tenant B's eval case (tenant-composite FK).
    let foreign = insert_call(
        &db.super_pool,
        a.tenant,
        eval_manifest,
        1,
        &sha,
        Some(b.case_id),
        Some(0),
        Some(1),
    )
    .await;
    let error = foreign.expect_err("a cross-tenant eval case must violate the composite FK");
    assert_eq!(
        sqlstate(&error).as_deref(),
        Some("23503"),
        "expected foreign-key violation, got {error}"
    );

    // A complete slot naming this tenant's case on the eval-run manifest is accepted.
    insert_call(
        &db.super_pool,
        a.tenant,
        eval_manifest,
        1,
        &sha,
        Some(a.case_id),
        Some(0),
        Some(1),
    )
    .await
    .expect("a complete eval slot on the eval-run manifest");

    // Deleting the eval case cascades its slot-attributed call away (FK ON DELETE CASCADE).
    sqlx::query("DELETE FROM eval_case WHERE tenant_id = $1 AND id = $2")
        .bind(a.tenant)
        .bind(a.case_id)
        .execute(&db.super_pool)
        .await
        .expect("delete the eval case");
    let remaining: i64 =
        sqlx::query_scalar("SELECT count(*) FROM run_context_call WHERE manifest_id = $1")
            .bind(eval_manifest)
            .fetch_one(&db.super_pool)
            .await
            .expect("count the manifest calls");
    assert_eq!(
        remaining, 0,
        "deleting the eval case removes its slot-attributed call row"
    );
}
// @verify=PMF.1
// @verify=PMF.10
