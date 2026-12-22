#![forbid(unsafe_code)]
//! S16 schema: the three ledger/audit tables force RLS, migration 0024 is applied, both S16
//! indexes exist, and the cache invariant is a database CHECK rather than a Rust convention.
//!
//! The read assertions alone would also pass if the policy were missing — PostgreSQL default-denies
//! when `ENABLE` is set and no policy exists — so the positive control (the superuser) is what
//! proves the row exists at all.

#[path = "support/mod.rs"]
mod support;

use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use uuid::Uuid;

/// The three S16 tables.
const S16_TABLES: [&str; 3] = ["inference_call", "prompt_audit", "prompt_audit_finding"];

#[tokio::test]
async fn three_tables_rls_forced_0024_applied_and_cache_check_refuses_a_bad_hit() {
    let db = support::TestDb::fresh().await;

    // ── (a) all three exist with ENABLE + FORCE row level security ──────────────────────
    let flags: Vec<(String, bool, bool)> = sqlx::query_as(
        "SELECT relname, relrowsecurity, relforcerowsecurity
           FROM pg_class
          WHERE relname = ANY($1)
          ORDER BY relname",
    )
    .bind(S16_TABLES)
    .fetch_all(&db.super_pool)
    .await
    .expect("read pg_class row-security flags");
    let found: Vec<String> = flags.iter().map(|(name, _, _)| name.clone()).collect();
    let mut expected: Vec<String> = S16_TABLES.iter().map(|name| (*name).to_owned()).collect();
    expected.sort_unstable();
    assert_eq!(found, expected, "all three S16 tables must exist");
    for (table, enabled, forced) in &flags {
        assert!(enabled, "{table}: ENABLE ROW LEVEL SECURITY is missing");
        assert!(forced, "{table}: FORCE ROW LEVEL SECURITY is missing");
    }

    // ── (b) exactly one tenant_isolation policy on each ─────────────────────────────────
    let policies: Vec<(String, i64)> = sqlx::query_as(
        "SELECT tablename, count(*)
           FROM pg_policies
          WHERE schemaname = 'public' AND policyname = 'tenant_isolation' AND tablename = ANY($1)
          GROUP BY tablename",
    )
    .bind(S16_TABLES)
    .fetch_all(&db.super_pool)
    .await
    .expect("count the tenant_isolation policies");
    assert_eq!(policies.len(), S16_TABLES.len());
    for (table, count) in &policies {
        assert_eq!(*count, 1, "{table} must have exactly one policy");
    }

    // ── (c) migration 24 applied; both S16 indexes exist ────────────────────────────────
    let applied: Option<(i64, bool)> =
        sqlx::query_as("SELECT version, success FROM _sqlx_migrations WHERE version = 24")
            .fetch_optional(&db.super_pool)
            .await
            .expect("read _sqlx_migrations");
    assert_eq!(
        applied,
        Some((24, true)),
        "0024 must be applied and successful"
    );

    let indexes: Vec<(String,)> = sqlx::query_as(
        "SELECT indexname FROM pg_indexes
          WHERE schemaname = 'public' AND indexname = ANY($1)
          ORDER BY indexname",
    )
    .bind(vec![
        "inference_call_audit_count_idx",
        "prompt_audit_auto_live_idx",
    ])
    .fetch_all(&db.super_pool)
    .await
    .expect("read pg_indexes");
    assert_eq!(
        indexes.len(),
        2,
        "the cadence index and the auto-audit race guard must both exist"
    );

    // ── (d) tenant isolation, with the superuser positive control ───────────────────────
    let tenant_a: Uuid =
        sqlx::query_scalar("INSERT INTO tenant (slug, name) VALUES ('s16-a', 'A') RETURNING id")
            .fetch_one(&db.super_pool)
            .await
            .expect("seed tenant A");
    let tenant_b: Uuid =
        sqlx::query_scalar("INSERT INTO tenant (slug, name) VALUES ('s16-b', 'B') RETURNING id")
            .fetch_one(&db.super_pool)
            .await
            .expect("seed tenant B");
    let call_id: Uuid = sqlx::query_scalar(
        "INSERT INTO inference_call (tenant_id, caller_kind, model, cache_status)
         VALUES ($1, 'other', 'm', 'unknown') RETURNING id",
    )
    .bind(tenant_a)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed A's call");

    let tenant_b = TenantId::from_uuid(tenant_b).expect("non-nil");
    let mut tx = begin_scoped(&db.runtime, tenant_b)
        .await
        .expect("scope a transaction to B");
    let visible: i64 = sqlx::query_scalar("SELECT count(*) FROM inference_call WHERE id = $1")
        .bind(call_id)
        .fetch_one(&mut *tx)
        .await
        .expect("scoped read by id");
    assert_eq!(visible, 0, "B must not see A's ledger row");
    tx.rollback().await.expect("roll back");

    let owner_total: i64 = sqlx::query_scalar("SELECT count(*) FROM inference_call")
        .fetch_one(&db.owner)
        .await
        .expect("unscoped owner read");
    assert_eq!(
        owner_total, 0,
        "the schema owner sees nothing without a scope (FORCE)"
    );
    let super_total: i64 = sqlx::query_scalar("SELECT count(*) FROM inference_call")
        .fetch_one(&db.super_pool)
        .await
        .expect("superuser control");
    assert_eq!(super_total, 1, "the superuser control must see A's row");

    // ── (e) the cache CHECK is a database invariant: hit with zero read tokens is refused ─
    let tenant_a = TenantId::from_uuid(tenant_a).expect("non-nil");
    let mut tx = begin_scoped(&db.runtime, tenant_a)
        .await
        .expect("scope a transaction to A");
    let refused = sqlx::query(
        "INSERT INTO inference_call (tenant_id, caller_kind, model, cache_status)
         VALUES ($1, 'other', 'm', 'hit')",
    )
    .bind(tenant_a.as_uuid())
    .execute(&mut *tx)
    .await;
    let error = refused.expect_err("a hit with no read tokens must violate the CHECK");
    let code = match &error {
        sqlx::Error::Database(database) => database.code().map(|code| code.into_owned()),
        _ => None,
    };
    assert_eq!(
        code.as_deref(),
        Some("23514"),
        "expected a check violation, got {error}"
    );
    tx.rollback().await.expect("roll back");
}

/// D23's amendment (S19 §9, migration `0033`): an eval's model calls are attributable.
///
/// The rule is a database invariant, not a Rust convention, so the test asserts all three limbs
/// against the schema: `eval` is a legal kind, it **requires** its join key (CONTRACT §18's
/// "whose call was this" rule), and no other kind may carry one.
#[tokio::test]
async fn the_eval_caller_kind_requires_and_owns_its_join_key() {
    let db = support::TestDb::fresh().await;
    let tenant: Uuid =
        sqlx::query_scalar("INSERT INTO tenant (slug, name) VALUES ('s16-eval', 'E') RETURNING id")
            .fetch_one(&db.super_pool)
            .await
            .expect("seed the tenant");
    let tenant = TenantId::from_uuid(tenant).expect("non-nil");
    let eval_run = Uuid::now_v7();

    // Each limb gets its own transaction: a refused INSERT aborts the transaction it ran in, so a
    // second negative probe on the same one would answer 25P02 instead of exercising the CHECK.
    let sqlstate = |error: &sqlx::Error| match error {
        sqlx::Error::Database(database) => database.code().map(|code| code.into_owned()),
        _ => None,
    };

    // ── (a) `eval` with its join key is accepted ───────────────────────────────────────
    let mut tx = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope a transaction");
    sqlx::query(
        "INSERT INTO inference_call (tenant_id, caller_kind, eval_run_id, model, cache_status)
         VALUES ($1, 'eval', $2, 'm', 'unknown')",
    )
    .bind(tenant.as_uuid())
    .bind(eval_run)
    .execute(&mut *tx)
    .await
    .expect("an eval call with its eval_run_id must be accepted");
    tx.commit().await.expect("commit the accepted row");

    // ── (b) `eval` without one is refused — the join key is not optional ───────────────
    let mut tx = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope a transaction");
    let error = sqlx::query(
        "INSERT INTO inference_call (tenant_id, caller_kind, model, cache_status)
         VALUES ($1, 'eval', 'm', 'unknown')",
    )
    .bind(tenant.as_uuid())
    .execute(&mut *tx)
    .await
    .expect_err("an eval call with no eval_run_id must violate the CHECK");
    assert_eq!(
        sqlstate(&error).as_deref(),
        Some("23514"),
        "expected 23514, got {error}"
    );
    tx.rollback().await.expect("roll back");

    // ── (c) no other kind may carry an eval run ────────────────────────────────────────
    let mut tx = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope a transaction");
    let error = sqlx::query(
        "INSERT INTO inference_call
             (tenant_id, caller_kind, run_id, eval_run_id, model, cache_status)
         VALUES ($1, 'process_step', $2, $3, 'm', 'unknown')",
    )
    .bind(tenant.as_uuid())
    .bind(Uuid::now_v7())
    .bind(eval_run)
    .execute(&mut *tx)
    .await
    .expect_err("a non-eval call must not carry an eval_run_id");
    assert_eq!(
        sqlstate(&error).as_deref(),
        Some("23514"),
        "expected 23514, got {error}"
    );
    tx.rollback().await.expect("roll back");
}

/// One `inference_call` insert for the prompt-ref shape probes, in its own tenant-scoped
/// transaction so a refused INSERT cannot poison the next probe.
async fn insert_prompt_ref(
    db: &support::TestDb,
    tenant: TenantId,
    prompt_ref: Option<&str>,
    call_role: Option<&str>,
) -> Result<(), sqlx::Error> {
    let mut tx = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope a transaction to the tenant");
    let result = sqlx::query(
        "INSERT INTO inference_call
             (tenant_id, caller_kind, model, cache_status, prompt_ref, call_role)
         VALUES ($1, 'other', 'm', 'unknown', $2, $3)",
    )
    .bind(tenant.as_uuid())
    .bind(prompt_ref)
    .bind(call_role)
    .execute(&mut *tx)
    .await;
    match &result {
        Ok(_) => tx.commit().await.expect("commit an accepted row"),
        Err(_) => tx.rollback().await.expect("roll back a refused row"),
    }
    result.map(|_| ())
}

fn check_sqlstate(error: &sqlx::Error) -> Option<String> {
    match error {
        sqlx::Error::Database(database) => database.code().map(|code| code.into_owned()),
        _ => None,
    }
}

/// Migration `0237_inference_call_prompt_ref_shape`: the deferred S16 pin-shape CHECK.
///
/// The CHECK is NOT VALID, so historical rows stay schema-valid. It accepts NULL and pinned
/// `<key>@<version>` rows, plus two transitional allowances: any subject row (origin/main's
/// explicit `agent.run` path wrote an unvalidated caller-supplied `prompt_ref` with
/// `call_role = 'subject'`, so an application-only rollback must still append those rows) and
/// the documented pre-0219 legacy shapes while `call_role IS NULL`. Other roles (`audit`,
/// `judge`, `attempt`) and non-legacy `call_role IS NULL` rows must pin their ref.
// @verify=PMC.2
#[tokio::test]
async fn the_prompt_ref_shape_check_refuses_malformed_new_rows_and_keeps_legacy_forms() {
    let db = support::TestDb::fresh().await;
    let tenant: Uuid =
        sqlx::query_scalar("INSERT INTO tenant (slug, name) VALUES ('s16-pin', 'P') RETURNING id")
            .fetch_one(&db.super_pool)
            .await
            .expect("seed tenant");
    let tenant = TenantId::from_uuid(tenant).expect("non-nil");

    // ── migration 0237 applied; the constraint exists and is deliberately NOT VALID ─────
    let applied: Option<(i64, bool)> =
        sqlx::query_as("SELECT version, success FROM _sqlx_migrations WHERE version = 237")
            .fetch_optional(&db.super_pool)
            .await
            .expect("read _sqlx_migrations");
    assert_eq!(
        applied,
        Some((237, true)),
        "0237 must be applied and successful"
    );
    let constraint: Option<(String, bool)> = sqlx::query_as(
        "SELECT pg_get_constraintdef(oid), convalidated
           FROM pg_constraint
          WHERE conname = 'inference_call_prompt_ref_shape'",
    )
    .fetch_optional(&db.super_pool)
    .await
    .expect("read the prompt-ref constraint");
    let (definition, validated) = constraint.expect("inference_call_prompt_ref_shape must exist");
    assert!(
        definition.contains("prompt_ref") && definition.contains('@'),
        "the pin CHECK names prompt_ref and its shape: {definition}"
    );
    assert!(
        !validated,
        "0237 is expand-only: historical rows are audited/backfilled by the staged contract step"
    );

    // ── accepted: NULL, pinned refs, prior-release subject rows, and call_role-NULL
    //    legacy shapes ──────────────────────────────────────────────────────────────────
    let accepted: Vec<(Option<&str>, Option<&str>)> = vec![
        (None, None),
        (None, Some("subject")),
        (Some("copilot_system@1"), Some("subject")),
        (Some("copilot_system@1"), None),
        (Some("prompt_audit@1"), Some("audit")),
        // origin/main's explicit agent.run path wrote any caller-supplied prompt_ref with
        // call_role='subject': bare keys and arbitrary labels must stay accepted for rollback.
        (Some("agent"), Some("subject")),
        (Some("classifier"), Some("subject")),
        (Some("custom label with spaces"), Some("subject")),
        (Some("not-a-pin@0"), Some("subject")),
        (Some(""), Some("subject")),
        // bare prompt keys written before 0219 (prompt_audit, copilot key, eval_judge)
        (Some("prompt_audit"), None),
        (Some("copilot_system"), None),
        (Some("agent"), None),
        (Some("eval_judge"), None),
        // synthetic eval/process/workflow labels written before 0219
        (Some("eval:completions.create"), None),
        (Some("eval_audit:quality"), None),
        (
            Some("eval_audit:tier3:0195f4a0-0000-7000-8000-000000000001"),
            None,
        ),
        (Some("process:review"), None),
        (Some("workflow:cap.agent"), None),
    ];
    for (prompt_ref, call_role) in accepted {
        insert_prompt_ref(&db, tenant, prompt_ref, call_role)
            .await
            .unwrap_or_else(|error| {
                panic!(
                    "prompt_ref {prompt_ref:?} with call_role {call_role:?} must be accepted: \
                     {error}"
                )
            });
    }

    // ── refused: malformed shapes, and unpinned refs on non-legacy roles ─────────────────
    let refused: Vec<(Option<&str>, Option<&str>)> = vec![
        (Some("prompt_audit"), Some("audit")),
        (Some("classifier"), Some("audit")),
        (Some("eval_judge"), Some("judge")),
        (Some("custom label"), Some("judge")),
        (Some("process:review"), Some("attempt")),
        (Some("classifier"), Some("attempt")),
        (Some("classifier@0"), None),
        (Some("classifier@01"), None),
        (Some("Classifier@1"), None),
        (Some("classifier@1@2"), None),
        (Some("@1"), None),
        (Some("classifier@"), None),
        (Some("not a pin"), None),
        (Some("unknown:label"), None),
        (Some(""), None),
    ];
    for (prompt_ref, call_role) in refused {
        let error = match insert_prompt_ref(&db, tenant, prompt_ref, call_role).await {
            Ok(()) => panic!(
                "malformed prompt_ref {prompt_ref:?} with call_role {call_role:?} was accepted"
            ),
            Err(error) => error,
        };
        assert_eq!(
            check_sqlstate(&error).as_deref(),
            Some("23514"),
            "prompt_ref {prompt_ref:?} with call_role {call_role:?}: expected 23514, got {error}"
        );
    }
}
// @verify=PMF.4
