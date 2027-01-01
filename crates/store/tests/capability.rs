//! S15 steps 1–4: the capability aggregate's store.
//!
//! The properties, each a way this could go wrong silently:
//!
//! 1. **The seed is idempotent** — a second import creates nothing and keeps the tenant's text; a
//!    row the document takes out of use bumps `version`, so an If-Match caller sees the change.
//! 2. **Conflicts are typed** — a duplicate code/key is `DuplicateCode`/`DuplicateKey`, never a 500.
//! 3. **The executor spec is version-guarded** — a stale If-Match is `VersionMismatch{current}`.
//! 4. **The bindings resolve** — packs come back pinned and ordered; a card type resolves its
//!    capability through the join.
//! 5. **Five tables isolate four ways** — runtime, owner-without-scope, superuser, forged write.
//!
//! `rbuild -- test -p conveyor-store --test capability -- --nocapture`.

use crate::support;

use std::str::FromStr;

use conveyor_domain::TenantId;
use conveyor_domain::capability::RelationKind;
use conveyor_store::begin_scoped;
use conveyor_store::capability::{
    self, AgentPatch, CapabilityImport, CapabilityPatch, CapabilityRecord, CapabilityStoreError,
    NewAgent, NewCapability, RelationImport,
};
use conveyor_store::run::{NewRun, fail_run_tx, insert_run_tx};
use rust_decimal::Decimal;
use serde_json::json;
use uuid::Uuid;

fn tenant(seed: &support::Seeded) -> TenantId {
    TenantId::from_uuid(seed.tenant).expect("non-nil")
}

fn analysis() -> CapabilityImport {
    CapabilityImport {
        code: "analysis".to_owned(),
        label: "Analysis".to_owned(),
        description: "Card types for analysis.".to_owned(),
        status: "active".to_owned(),
        meta: json!({}),
    }
}

fn architecture() -> CapabilityImport {
    CapabilityImport {
        code: "architecture".to_owned(),
        label: "Architecture".to_owned(),
        description: "Card types for architecture.".to_owned(),
        status: "active".to_owned(),
        meta: json!({}),
    }
}

async fn new_capability(db: &support::TestDb, seed: &support::Seeded, code: &str) -> Uuid {
    let mut tx = begin_scoped(&db.runtime, tenant(seed))
        .await
        .expect("scope");
    let created = capability::create_capability_tx(
        &mut tx,
        tenant(seed),
        &NewCapability {
            portfolio_id: None,
            parent_id: None,
            domain_id: None,
            action_patterns: Vec::new(),
            code: code.to_owned(),
            label: code.to_owned(),
            description: String::new(),
            status: "draft".to_owned(),
            meta: json!({}),
        },
    )
    .await
    .expect("create a capability");
    capability::publish_capability_tx(&mut tx, tenant(seed), created.id, created.version)
        .await
        .expect("publish the capability");
    tx.commit().await.expect("commit");
    created.id
}

#[tokio::test]
async fn the_seed_import_is_idempotent_and_a_change_bumps_the_version() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "s15-import").await;
    let rows = vec![analysis(), architecture()];

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let first = capability::import_capabilities_tx(&mut tx, tenant(&seed), &rows)
        .await
        .expect("first import");
    assert_eq!(
        (first.created, first.updated, first.skipped),
        (2, 0, 0),
        "the first run creates both rows"
    );

    let second = capability::import_capabilities_tx(&mut tx, tenant(&seed), &rows)
        .await
        .expect("second import");
    assert_eq!(
        (second.created, second.updated, second.skipped),
        (0, 0, 2),
        "the second run rewrites nothing"
    );

    let mut changed = rows.clone();
    changed[0].status = "retired".to_owned();
    let third = capability::import_capabilities_tx(&mut tx, tenant(&seed), &changed)
        .await
        .expect("changed import");
    assert_eq!(
        (third.created, third.updated, third.skipped),
        (0, 1, 1),
        "exactly the row the document takes out of use is rewritten"
    );

    let record = capability::get_capability_by_code_tx(&mut tx, tenant(&seed), "analysis")
        .await
        .expect("read back")
        .expect("the row exists");
    assert_eq!(record.status, "retired");
    assert_eq!(record.version, 2, "a seed change is not silent");

    let relations = vec![RelationImport {
        from_code: "analysis".to_owned(),
        to_code: "architecture".to_owned(),
        kind: "requires".to_owned(),
    }];
    let first_relations = capability::import_relations_tx(&mut tx, tenant(&seed), &relations)
        .await
        .expect("import the relation");
    assert_eq!((first_relations.created, first_relations.skipped), (1, 0));
    let again_relations = capability::import_relations_tx(&mut tx, tenant(&seed), &relations)
        .await
        .expect("import the relation twice");
    assert_eq!((again_relations.created, again_relations.skipped), (0, 1));
    tx.commit().await.expect("commit");
}

#[tokio::test]
async fn a_duplicate_code_and_a_duplicate_agent_key_are_typed_conflicts() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "s15-conflict").await;

    // A 23505 aborts the transaction it was raised in, so every expected conflict gets its own
    // transaction: that is also how the action layer will run (one action, one transaction).
    let created = {
        let mut tx = begin_scoped(&db.runtime, tenant(&seed))
            .await
            .expect("scope");
        let created = capability::create_capability_tx(
            &mut tx,
            tenant(&seed),
            &NewCapability {
                portfolio_id: None,
                parent_id: None,
                domain_id: None,
                action_patterns: Vec::new(),
                code: "analysis".to_owned(),
                label: "Analysis".to_owned(),
                description: String::new(),
                status: "draft".to_owned(),
                meta: json!({}),
            },
        )
        .await
        .expect("create");
        tx.commit().await.expect("commit");
        created
    };

    {
        let mut tx = begin_scoped(&db.runtime, tenant(&seed))
            .await
            .expect("scope");
        let duplicate = capability::create_capability_tx(
            &mut tx,
            tenant(&seed),
            &NewCapability {
                portfolio_id: None,
                parent_id: None,
                domain_id: None,
                action_patterns: Vec::new(),
                code: "analysis".to_owned(),
                label: "Analysis again".to_owned(),
                description: String::new(),
                status: "draft".to_owned(),
                meta: json!({}),
            },
        )
        .await;
        assert!(
            matches!(duplicate, Err(CapabilityStoreError::DuplicateCode)),
            "a duplicate code must be a typed conflict, got {duplicate:?}"
        );
        tx.rollback().await.expect("roll back the conflict");
    }

    {
        let mut tx = begin_scoped(&db.runtime, tenant(&seed))
            .await
            .expect("scope");
        let agent = capability::create_agent_tx(
            &mut tx,
            tenant(&seed),
            &NewAgent {
                capability_id: created.id,
                key: "default".to_owned(),
                status: "active".to_owned(),
                model_ref: "model:primary".to_owned(),
                prompt_ref: Some("prompt_audit@1".to_owned()),
                params: json!({"temperature": 0}),
                allowed_actions: vec!["documents.list".to_owned()],
                max_iterations: 20,
                timeout_secs: 300,
            },
        )
        .await
        .expect("create the agent");
        assert_eq!(agent.version, 1);
        tx.commit().await.expect("commit");
    }

    {
        let mut tx = begin_scoped(&db.runtime, tenant(&seed))
            .await
            .expect("scope");
        let duplicate = capability::create_agent_tx(
            &mut tx,
            tenant(&seed),
            &NewAgent {
                capability_id: created.id,
                key: "default".to_owned(),
                status: "active".to_owned(),
                model_ref: "model:secondary".to_owned(),
                prompt_ref: None,
                params: json!({}),
                allowed_actions: vec![],
                max_iterations: 1,
                timeout_secs: 1,
            },
        )
        .await;
        assert!(
            matches!(duplicate, Err(CapabilityStoreError::DuplicateKey)),
            "a duplicate agent key must be a typed conflict, got {duplicate:?}"
        );
        tx.rollback().await.expect("roll back the conflict");
    }
}

#[tokio::test]
async fn an_agent_update_is_version_guarded() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "s15-agent").await;
    let capability_id = new_capability(&db, &seed, "analysis").await;

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let agent = capability::create_agent_tx(
        &mut tx,
        tenant(&seed),
        &NewAgent {
            capability_id,
            key: "default".to_owned(),
            status: "draft".to_owned(),
            model_ref: "model:primary".to_owned(),
            prompt_ref: None,
            params: json!({}),
            allowed_actions: vec![],
            max_iterations: 1,
            timeout_secs: 1,
        },
    )
    .await
    .expect("create");

    let patch = AgentPatch {
        status: "active".to_owned(),
        model_ref: "model:secondary".to_owned(),
        prompt_ref: Some("prompt_audit@1".to_owned()),
        params: json!({"temperature": 0}),
        allowed_actions: vec!["documents.list".to_owned()],
        max_iterations: 10,
        timeout_secs: 120,
    };
    let updated = capability::update_agent_tx(&mut tx, tenant(&seed), agent.id, 1, &patch)
        .await
        .expect("update at version 1");
    assert_eq!(updated.version, 2);
    assert_eq!(updated.model_ref, "model:secondary");

    let stale = capability::update_agent_tx(&mut tx, tenant(&seed), agent.id, 1, &patch).await;
    assert!(
        matches!(
            stale,
            Err(CapabilityStoreError::VersionMismatch { current: 2 })
        ),
        "a stale If-Match must name the current version, got {stale:?}"
    );

    let missing =
        capability::update_agent_tx(&mut tx, tenant(&seed), Uuid::now_v7(), 1, &patch).await;
    assert!(
        matches!(missing, Err(CapabilityStoreError::NotFound)),
        "a missing row is NotFound, not a version conflict"
    );
    tx.commit().await.expect("commit");
}

#[tokio::test]
async fn the_packs_and_the_card_type_binding_resolve() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "s15-bind").await;
    let capability_id = new_capability(&db, &seed, "analysis").await;

    // The card type's binding is an admin act; set it as the superuser, then read it through the
    // store's join as the runtime role.
    sqlx::query("UPDATE card_type SET capability_id = $1 WHERE id = $2")
        .bind(capability_id)
        .bind(seed.card_type)
        .execute(&db.super_pool)
        .await
        .expect("bind the card type");

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let resolved = capability::capability_for_card_type_tx(&mut tx, tenant(&seed), seed.card_type)
        .await
        .expect("resolve the card type")
        .expect("the card type is bound");
    assert_eq!(resolved.id, capability_id);

    let unscoped = capability::capability_for_card_type_tx(&mut tx, tenant(&seed), Uuid::now_v7())
        .await
        .expect("an unbound card type is None");
    assert!(unscoped.is_none());

    let first = capability::bind_knowledge_tx(
        &mut tx,
        tenant(&seed),
        capability_id,
        "conveyor",
        1,
        Some(Decimal::from_str("0.75").expect("decimal")),
        true,
    )
    .await
    .expect("bind v1");
    capability::bind_knowledge_tx(
        &mut tx,
        tenant(&seed),
        capability_id,
        "conveyor",
        2,
        None,
        false,
    )
    .await
    .expect("bind v2");

    // Re-binding a pinned version updates it in place; it never adds a second row.
    let rebound = capability::bind_knowledge_tx(
        &mut tx,
        tenant(&seed),
        capability_id,
        "conveyor",
        1,
        None,
        false,
    )
    .await
    .expect("re-bind v1");
    assert_eq!(rebound.id, first.id);
    assert!(!rebound.required);
    assert!(rebound.min_score.is_none());

    let packs = capability::packs_for_capability_tx(&mut tx, tenant(&seed), capability_id)
        .await
        .expect("the packs");
    assert_eq!(packs.len(), 2, "two pinned versions, not three");
    assert_eq!(packs[0].pack_version, 1);
    assert_eq!(packs[1].pack_version, 2);

    let other_id = new_capability(&db, &seed, "architecture").await;
    let relation = capability::upsert_relation_tx(
        &mut tx,
        tenant(&seed),
        capability_id,
        other_id,
        RelationKind::Requires,
    )
    .await
    .expect("upsert the relation");
    assert_eq!(relation.kind, "requires");
    let edges = capability::relations_from_tx(&mut tx, tenant(&seed), capability_id)
        .await
        .expect("the edges");
    assert_eq!(edges.len(), 1);
    tx.commit().await.expect("commit");
}

/// Bad input must be a typed refusal, never a DB CHECK surfacing as a 500 (the S11 lesson).
#[tokio::test]
async fn blank_fields_and_a_bad_pack_version_are_typed_refusals() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "s15-refuse").await;
    let capability_id = new_capability(&db, &seed, "analysis").await;
    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");

    let blank_code = capability::create_capability_tx(
        &mut tx,
        tenant(&seed),
        &NewCapability {
            portfolio_id: None,
            parent_id: None,
            domain_id: None,
            action_patterns: Vec::new(),
            code: "   ".to_owned(),
            label: "Label".to_owned(),
            description: String::new(),
            status: "draft".to_owned(),
            meta: json!({}),
        },
    )
    .await;
    assert!(
        matches!(blank_code, Err(CapabilityStoreError::Blank("code"))),
        "a blank code must be a typed refusal, got {blank_code:?}"
    );

    let bad_status = capability::create_agent_tx(
        &mut tx,
        tenant(&seed),
        &NewAgent {
            capability_id,
            key: "default".to_owned(),
            status: "published".to_owned(),
            model_ref: "model:primary".to_owned(),
            prompt_ref: None,
            params: json!({}),
            allowed_actions: vec![],
            max_iterations: 1,
            timeout_secs: 1,
        },
    )
    .await;
    assert!(
        matches!(bad_status, Err(CapabilityStoreError::UnknownStatus(_))),
        "an agent status outside the vocabulary must be typed, got {bad_status:?}"
    );

    let blank_key = capability::create_agent_tx(
        &mut tx,
        tenant(&seed),
        &NewAgent {
            capability_id,
            key: "  ".to_owned(),
            status: "draft".to_owned(),
            model_ref: "model:primary".to_owned(),
            prompt_ref: None,
            params: json!({}),
            allowed_actions: vec![],
            max_iterations: 1,
            timeout_secs: 1,
        },
    )
    .await;
    assert!(
        matches!(blank_key, Err(CapabilityStoreError::Blank("key"))),
        "a blank agent key must be a typed refusal, got {blank_key:?}"
    );

    let bad_pack = capability::bind_knowledge_tx(
        &mut tx,
        tenant(&seed),
        capability_id,
        "conveyor",
        0,
        None,
        true,
    )
    .await;
    assert!(
        matches!(bad_pack, Err(CapabilityStoreError::BadPackVersion(0))),
        "pack_version 0 must be a typed refusal, got {bad_pack:?}"
    );
    tx.rollback().await.expect("roll back");
}

/// AGEXE.1 — the two capability codes the live role definitions name, `improvement` (the
/// kanban_coach role) and `operations` (the sre role), import into an existing tenant exactly
/// once and leave every pre-existing code untouched.
#[tokio::test]
async fn role_capabilities_import_idempotently() {
    const SLUG: &str = "s1612-role-capabilities";
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, SLUG).await;
    let tenant_id = tenant(&seeded);

    // The tenant as it stands before this unit: every shipped code except the two being added.
    let export =
        conveyor_store::seed::capability_export().expect("the embedded capability seed parses");
    let held: Vec<CapabilityImport> = export
        .capabilities
        .iter()
        .filter(|row| row.code != "improvement" && row.code != "operations")
        .cloned()
        .collect();
    assert!(
        held.iter().any(|row| row.code == "project_management"),
        "the pm role's capability is part of the held vocabulary"
    );

    let mut tx = begin_scoped(&db.runtime, tenant_id).await.expect("scope");
    let pre = capability::import_capabilities_tx(&mut tx, tenant_id, &held)
        .await
        .expect("import the held vocabulary");
    assert_eq!(
        (pre.created, pre.updated, pre.skipped),
        (held.len() as u64, 0, 0),
        "the held rows are the existing tenant"
    );
    tx.commit().await.expect("commit");

    let before: Vec<(String, Uuid, i64)> = sqlx::query_as(
        "SELECT code, id, version FROM capability WHERE tenant_id = $1 ORDER BY code",
    )
    .bind(seeded.tenant)
    .fetch_all(&db.super_pool)
    .await
    .expect("the held rows");
    assert_eq!(before.len(), held.len(), "one row per held code");

    let first = conveyor_store::seed::seed_catalogue(&db.runtime, Some(SLUG))
        .await
        .expect("the first catalogue seed");
    let (slug, first_counts) = first.first().expect("one slug named, one tenant seeded");
    assert_eq!(slug, SLUG);
    assert!(
        first_counts.created >= 2,
        "the first run adds at least the two role capabilities: {first_counts:?}"
    );

    let second = conveyor_store::seed::seed_catalogue(&db.runtime, Some(SLUG))
        .await
        .expect("the second catalogue seed");
    let (_, second_counts) = second.first().expect("one tenant");
    assert_eq!(
        (second_counts.created, second_counts.updated),
        (0, 0),
        "the second run creates and rewrites nothing: {second_counts:?}"
    );

    let rows: Vec<(String, Uuid, i64)> = sqlx::query_as(
        "SELECT code, id, version FROM capability WHERE tenant_id = $1 ORDER BY code",
    )
    .bind(seeded.tenant)
    .fetch_all(&db.super_pool)
    .await
    .expect("the seeded rows");
    assert_eq!(rows.len(), held.len() + 2, "exactly the two added rows");
    for code in ["improvement", "operations"] {
        assert_eq!(
            rows.iter()
                .filter(|(row_code, _, _)| row_code == code)
                .count(),
            1,
            "{code} exists exactly once"
        );
    }
    for (code, id, version) in &before {
        let found = rows
            .iter()
            .find(|(row_code, _, _)| row_code == code)
            .unwrap_or_else(|| panic!("{code} disappeared"));
        assert_eq!(
            (found.1, found.2),
            (*id, *version),
            "{code} is unchanged by the seed"
        );
    }

    // The codes the live role definitions name resolve in the tenant: pm -> project_management,
    // kanban_coach -> improvement, sre -> operations.
    let mut tx = begin_scoped(&db.runtime, tenant_id).await.expect("scope");
    for code in ["project_management", "improvement", "operations"] {
        let row = capability::get_capability_by_code_tx(&mut tx, tenant_id, code)
            .await
            .expect("read the role capability")
            .unwrap_or_else(|| panic!("{code} must resolve for the role definitions"));
        assert_eq!(row.status, "active");
    }
    tx.rollback().await.expect("roll back");
}

/// The four RLS vantages on the five new tables, as `rls_domain.rs` does for S03's fourteen.
#[tokio::test]
async fn the_five_capability_tables_isolate_runtime_owner_and_superuser() {
    let db = support::TestDb::fresh().await;
    let a = support::seed_tenant(&db.super_pool, "s15-rls-a").await;
    let b = support::seed_tenant(&db.super_pool, "s15-rls-b").await;
    let tables = [
        "capability",
        "capability_agent",
        "capability_knowledge",
        "capability_relation",
        "work_package_memory",
    ];

    for seeded in [&a, &b] {
        let first: Uuid = sqlx::query_scalar(
            "INSERT INTO capability (tenant_id, code, label, status)
             VALUES ($1, 'analysis', 'Analysis', 'active') RETURNING id",
        )
        .bind(seeded.tenant)
        .fetch_one(&db.super_pool)
        .await
        .expect("seed capability 1");
        let second: Uuid = sqlx::query_scalar(
            "INSERT INTO capability (tenant_id, code, label, status)
             VALUES ($1, 'architecture', 'Architecture', 'active') RETURNING id",
        )
        .bind(seeded.tenant)
        .fetch_one(&db.super_pool)
        .await
        .expect("seed capability 2");
        sqlx::query(
            "INSERT INTO capability_agent
                 (tenant_id, capability_id, key, role, status, model_ref, max_iterations,
                  timeout_secs)
             VALUES ($1, $2, 'default', 'tool_agent', 'active', 'model:primary', 1, 1)",
        )
        .bind(seeded.tenant)
        .bind(first)
        .execute(&db.super_pool)
        .await
        .expect("seed agent");
        sqlx::query(
            "INSERT INTO capability_knowledge
                 (tenant_id, capability_id, pack_key, pack_version, required)
             VALUES ($1, $2, 'conveyor', 1, true)",
        )
        .bind(seeded.tenant)
        .bind(first)
        .execute(&db.super_pool)
        .await
        .expect("seed knowledge");
        sqlx::query(
            "INSERT INTO capability_relation
                 (tenant_id, from_capability_id, to_capability_id, kind)
             VALUES ($1, $2, $3, 'requires')",
        )
        .bind(seeded.tenant)
        .bind(first)
        .bind(second)
        .execute(&db.super_pool)
        .await
        .expect("seed relation");
        sqlx::query(
            "INSERT INTO work_package_memory
                 (tenant_id, project_id, card_id, run_id, kind, source, body)
             VALUES ($1, $2, $3, $4, 'fact', 'agent', 'seeded')",
        )
        .bind(seeded.tenant)
        .bind(seeded.project)
        .bind(seeded.card)
        .bind(seeded.run)
        .execute(&db.super_pool)
        .await
        .expect("seed memory");
    }

    // 1. superuser: both tenants' rows exist (1 memory, 2 capabilities, 1 each of the rest).
    for table in tables {
        let count: i64 =
            sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT count(*) FROM {table}")))
                .fetch_one(&db.super_pool)
                .await
                .expect("superuser count");
        let expected = if table == "capability" { 4 } else { 2 };
        assert_eq!(count, expected, "superuser sees every {table} row");
    }

    // 2. the schema owner with no scope sees nothing — that is what FORCE buys.
    for table in tables {
        let count: i64 =
            sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT count(*) FROM {table}")))
                .fetch_one(&db.owner)
                .await
                .expect("owner count");
        assert_eq!(
            count, 0,
            "the owner must see 0 rows of {table} without a scope"
        );
    }

    // 3. runtime scoped to A: A's rows only, never B's.
    let tenant_a = TenantId::from_uuid(a.tenant).expect("non-nil");
    let mut tx = begin_scoped(&db.runtime, tenant_a)
        .await
        .expect("scope to A");
    for table in tables {
        let total: i64 =
            sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT count(*) FROM {table}")))
                .fetch_one(&mut *tx)
                .await
                .expect("runtime count");
        let expected = if table == "capability" { 2 } else { 1 };
        assert_eq!(total, expected, "runtime scoped to A sees A's {table} rows");
        let foreign: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT count(*) FROM {table} WHERE tenant_id = $1"
        )))
        .bind(b.tenant)
        .fetch_one(&mut *tx)
        .await
        .expect("foreign count");
        assert_eq!(foreign, 0, "B's {table} rows must be invisible to A");
    }

    // 4. a forged tenant_id = B INSERT under A's scope fails the policy's WITH CHECK.
    let forged = sqlx::query(
        "INSERT INTO capability (tenant_id, code, label, status)
         VALUES ($1, 'forged', 'Forged', 'draft')",
    )
    .bind(b.tenant)
    .execute(&mut *tx)
    .await;
    assert!(
        forged.is_err(),
        "a forged tenant_id must fail the RLS WITH CHECK"
    );
    tx.rollback().await.expect("roll back");
}

/// A draft for the status tests.
fn draft(code: &str) -> NewCapability {
    NewCapability {
        portfolio_id: None,
        parent_id: None,
        domain_id: None,
        action_patterns: Vec::new(),
        code: code.to_owned(),
        label: code.to_owned(),
        description: String::new(),
        status: "draft".to_owned(),
        meta: json!({}),
    }
}

/// An edit that names one status and nothing else.
fn status_patch(status: &str) -> CapabilityPatch {
    CapabilityPatch {
        status: Some(status.to_owned()),
        ..CapabilityPatch::default()
    }
}

/// A refused publication status is a typed refusal that names the publication.
fn assert_needs_publication(refused: Result<CapabilityRecord, CapabilityStoreError>, what: &str) {
    match refused {
        Err(error) => assert_eq!(
            error.to_string(),
            "a capability becomes active through its publication",
            "{what}"
        ),
        Ok(record) => panic!("{what}: the row was written as {}", record.status),
    }
}

/// The store itself keeps the rule, whoever calls it: a create and an edit never set `active`.
/// @verify=CAPST.5
#[tokio::test]
async fn a_store_create_or_edit_never_sets_active() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "capst-store").await;
    let tenant = tenant(&seed);
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");

    let refused = capability::create_capability_tx(
        &mut tx,
        tenant,
        &NewCapability {
            status: "active".to_owned(),
            ..draft("created_active")
        },
    )
    .await;
    assert_needs_publication(refused, "a create that names active");
    let written = capability::get_capability_by_code_tx(&mut tx, tenant, "created_active")
        .await
        .expect("read back");
    assert!(written.is_none(), "the refused create wrote no row");

    let row = capability::create_capability_tx(&mut tx, tenant, &draft("status_rule"))
        .await
        .expect("create a draft");
    let refused = capability::update_capability_tx(
        &mut tx,
        tenant,
        row.id,
        row.version,
        &status_patch("active"),
    )
    .await;
    assert_needs_publication(refused, "an edit of a draft");

    // The publication sets it, and an edit may name the status the row already has.
    let published = capability::publish_capability_tx(&mut tx, tenant, row.id, row.version)
        .await
        .expect("publish");
    assert_eq!(published.status, "active");
    let same = capability::update_capability_tx(
        &mut tx,
        tenant,
        row.id,
        published.version,
        &status_patch("active"),
    )
    .await
    .expect("an edit that keeps the status");
    assert_eq!(same.status, "active");

    let retired = capability::retire_capability_tx(&mut tx, tenant, row.id, same.version)
        .await
        .expect("retire");
    let refused = capability::update_capability_tx(
        &mut tx,
        tenant,
        row.id,
        retired.version,
        &status_patch("active"),
    )
    .await;
    assert_needs_publication(refused, "an edit of a retired row");
    tx.commit().await.expect("commit");
}

/// An active row keeps what was approved: each such field changes through a draft. Its place in the
/// catalogue (parent and domain) stays editable, and a repeated value is no change.
/// @verify=CAPST.8
#[tokio::test]
async fn an_active_capability_keeps_its_approved_fields() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "capst-fields").await;
    let tenant = tenant(&seed);
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let parent = capability::create_capability_tx(&mut tx, tenant, &draft("parent"))
        .await
        .expect("create the parent");
    let row = capability::create_capability_tx(
        &mut tx,
        tenant,
        &NewCapability {
            action_patterns: vec!["cards.create".to_owned()],
            ..draft("approved_fields")
        },
    )
    .await
    .expect("create");
    let active = capability::publish_capability_tx(&mut tx, tenant, row.id, row.version)
        .await
        .expect("publish");

    let edits = [
        (
            "label",
            CapabilityPatch {
                label: Some("Another label".to_owned()),
                ..CapabilityPatch::default()
            },
        ),
        (
            "description",
            CapabilityPatch {
                description: Some("Another description".to_owned()),
                ..CapabilityPatch::default()
            },
        ),
        (
            "meta",
            CapabilityPatch {
                meta: Some(json!({"executor_required": false})),
                ..CapabilityPatch::default()
            },
        ),
        (
            "action_patterns",
            CapabilityPatch {
                action_patterns: Some(vec!["cards.*".to_owned()]),
                ..CapabilityPatch::default()
            },
        ),
    ];
    for (field, patch) in &edits {
        // With no status, and with the status the row already has.
        for status in [None, Some("active".to_owned())] {
            let patch = CapabilityPatch {
                status,
                ..patch.clone()
            };
            let refused =
                capability::update_capability_tx(&mut tx, tenant, row.id, active.version, &patch)
                    .await
                    .map(|record| record.version)
                    .map_err(|error| error.to_string());
            assert_eq!(
                refused,
                Err(format!(
                    "{field} of a published capability changes through a draft and a new publication"
                ))
            );
        }
    }

    // Filing the row elsewhere, with every approved value repeated, is allowed.
    let filed = capability::update_capability_tx(
        &mut tx,
        tenant,
        row.id,
        active.version,
        &CapabilityPatch {
            label: Some(active.label.clone()),
            description: Some(active.description.clone()),
            parent_id: Some(parent.id),
            domain_id: active.domain_id,
            status: Some("active".to_owned()),
            meta: Some(active.meta.clone()),
            action_patterns: Some(active.action_patterns.clone()),
        },
    )
    .await
    .expect("a new parent");
    assert_eq!(
        (filed.status.as_str(), filed.parent_id),
        ("active", Some(parent.id))
    );

    // The same edits in one draft.
    let edited = capability::update_capability_tx(
        &mut tx,
        tenant,
        row.id,
        filed.version,
        &CapabilityPatch {
            action_patterns: Some(vec!["cards.*".to_owned()]),
            ..status_patch("draft")
        },
    )
    .await
    .expect("an edit that returns the row to draft");
    assert_eq!(edited.status, "draft");
    assert_eq!(edited.action_patterns, ["cards.*"]);
    tx.commit().await.expect("commit");
}

/// One capability by its code; the row must exist.
async fn by_code(tx: &mut sqlx::PgConnection, tenant: TenantId, code: &str) -> CapabilityRecord {
    capability::get_capability_by_code_tx(tx, tenant, code)
        .await
        .expect("read")
        .expect("the row exists")
}

/// The first seed import installs its rows active; a later one keeps the tenant's own status.
/// @verify=CAPST.6
#[tokio::test]
async fn a_repeated_seed_keeps_the_tenants_status() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "capst-seed").await;
    let tenant = tenant(&seed);
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let rows = vec![analysis(), architecture()];
    capability::import_capabilities_tx(&mut tx, tenant, &rows)
        .await
        .expect("first import");
    let analysis_row = by_code(&mut tx, tenant, "analysis").await;
    assert_eq!(analysis_row.status, "active", "the product installs it");

    // The tenant retires one row and returns the other to draft.
    capability::retire_capability_tx(&mut tx, tenant, analysis_row.id, analysis_row.version)
        .await
        .expect("retire");
    let architecture_row = by_code(&mut tx, tenant, "architecture").await;
    capability::update_capability_tx(
        &mut tx,
        tenant,
        architecture_row.id,
        architecture_row.version,
        &status_patch("draft"),
    )
    .await
    .expect("return to draft");

    let again = capability::import_capabilities_tx(&mut tx, tenant, &rows)
        .await
        .expect("the same document again");
    assert_eq!(
        (again.created, again.updated, again.skipped),
        (0, 0, 2),
        "the same document rewrites nothing"
    );
    assert_eq!(by_code(&mut tx, tenant, "analysis").await.status, "retired");
    assert_eq!(
        by_code(&mut tx, tenant, "architecture").await.status,
        "draft"
    );

    // A changed document changes neither the status nor the text.
    let mut changed = rows.clone();
    for row in &mut changed {
        row.label = format!("{} (renamed)", row.label);
    }
    let third = capability::import_capabilities_tx(&mut tx, tenant, &changed)
        .await
        .expect("a changed document");
    assert_eq!((third.created, third.updated, third.skipped), (0, 0, 2));
    let analysis_row = by_code(&mut tx, tenant, "analysis").await;
    assert_eq!(
        (analysis_row.label.as_str(), analysis_row.status.as_str()),
        ("Analysis", "retired")
    );
    assert_eq!(
        by_code(&mut tx, tenant, "architecture").await.status,
        "draft"
    );
    tx.commit().await.expect("commit");
}

/// A new tenant's starter set is installed active and marked as such; provisioning the tenant
/// again keeps the status the tenant gave a starter.
/// @verify=CAPST.7
#[tokio::test]
async fn provisioning_installs_the_marked_starter_set_once() {
    use conveyor_store::provisioning::{STARTER_CAPABILITIES, TenantProvision, provision};

    let db = support::TestDb::fresh().await;
    let spec = TenantProvision {
        slug: "capst-provision",
        name: "Provisioned",
        site_slug: "capst-provision",
        admin_email: "admin@capst.invalid",
        admin_name: "Admin",
        tenant_id: None,
        licence_token: None,
        request_id: None,
    };
    let first = provision(&db.runtime, &spec, "conveyor-test")
        .await
        .expect("provision a tenant");
    assert_eq!(first.created_capabilities, STARTER_CAPABILITIES.len());
    let marked: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM capability
          WHERE tenant_id = $1 AND status = 'active' AND meta @> '{\"starter\": true}'::jsonb",
    )
    .bind(first.tenant_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("count the starters");
    assert_eq!(
        usize::try_from(marked).expect("a count"),
        STARTER_CAPABILITIES.len(),
        "every starter is active and names itself as one"
    );

    let tenant = TenantId::from_uuid(first.tenant_id).expect("non-nil");
    let code = STARTER_CAPABILITIES[0].code;
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let row = capability::get_capability_by_code_tx(&mut tx, tenant, code)
        .await
        .expect("read")
        .expect("the starter exists");
    capability::retire_capability_tx(&mut tx, tenant, row.id, row.version)
        .await
        .expect("retire a starter");
    tx.commit().await.expect("commit");

    let second = provision(&db.runtime, &spec, "conveyor-test")
        .await
        .expect("provision again");
    assert_eq!(second.created_capabilities, 0);
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let row = capability::get_capability_by_code_tx(&mut tx, tenant, code)
        .await
        .expect("read")
        .expect("the starter exists");
    assert_eq!(row.status, "retired", "the tenant's decision stands");
}

/// What an edit or an import could change on a row.
fn content(
    row: &CapabilityRecord,
) -> (String, String, serde_json::Value, Vec<String>, String, i64) {
    (
        row.label.clone(),
        row.description.clone(),
        row.meta.clone(),
        row.action_patterns.clone(),
        row.status.clone(),
        row.version,
    )
}

// ── a capability is retired only after it was published (#4774) ─────────────────────────────

/// The refusal a draft gets, whichever writer is asked to retire it.
const NOT_PUBLISHED: &str = "a capability is retired only after it was published";

/// Create a capability with text and coverage, and publish it.
async fn published(tx: &mut sqlx::PgConnection, tenant: TenantId, code: &str) -> CapabilityRecord {
    let row = capability::create_capability_tx(
        tx,
        tenant,
        &NewCapability {
            description: "The published text".to_owned(),
            meta: json!({"published": true}),
            action_patterns: vec!["cards.create".to_owned()],
            ..draft(code)
        },
    )
    .await
    .expect("create");
    capability::publish_capability_tx(tx, tenant, row.id, row.version)
        .await
        .expect("publish")
}

/// One edit per field that the publication approved.
fn text_edits() -> [(&'static str, CapabilityPatch); 4] {
    [
        (
            "label",
            CapabilityPatch {
                label: Some("Another label".to_owned()),
                ..CapabilityPatch::default()
            },
        ),
        (
            "description",
            CapabilityPatch {
                description: Some("Another description".to_owned()),
                ..CapabilityPatch::default()
            },
        ),
        (
            "meta",
            CapabilityPatch {
                meta: Some(json!({"published": false})),
                ..CapabilityPatch::default()
            },
        ),
        (
            "action_patterns",
            CapabilityPatch {
                action_patterns: Some(vec!["cards.*".to_owned()]),
                ..CapabilityPatch::default()
            },
        ),
    ]
}

/// The message of a refused write; a write that went through fails the test.
fn refusal(result: Result<CapabilityRecord, CapabilityStoreError>, what: &str) -> String {
    match result {
        Err(error) => error.to_string(),
        Ok(record) => panic!("{what}: the row was written as {}", record.status),
    }
}

/// @verify=CAPRET.1
#[tokio::test]
async fn a_draft_is_not_retired() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "capret-draft").await;
    let tenant = tenant(&seed);
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let row = capability::create_capability_tx(&mut tx, tenant, &draft("never_published"))
        .await
        .expect("create");

    let refused = capability::retire_capability_tx(&mut tx, tenant, row.id, row.version).await;
    assert_eq!(refusal(refused, "a draft"), NOT_PUBLISHED);
    let after = by_code(&mut tx, tenant, "never_published").await;
    assert_eq!(content(&after), content(&row), "the row is unchanged");
}

/// @verify=CAPRET.2
#[tokio::test]
async fn a_published_capability_is_retired() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "capret-active").await;
    let tenant = tenant(&seed);
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");

    let row = published(&mut tx, tenant, "by_the_verb").await;
    let retired = capability::retire_capability_tx(&mut tx, tenant, row.id, row.version)
        .await
        .expect("retire");
    assert_eq!(
        (retired.status.as_str(), retired.version),
        ("retired", row.version + 1)
    );

    let row = published(&mut tx, tenant, "by_an_edit").await;
    let retired = capability::update_capability_tx(
        &mut tx,
        tenant,
        row.id,
        row.version,
        &status_patch("retired"),
    )
    .await
    .expect("an edit that retires");
    assert_eq!(
        (retired.status.as_str(), retired.version),
        ("retired", row.version + 1)
    );
}

/// @verify=CAPRET.3
#[tokio::test]
async fn a_repeated_retirement_returns_the_same_row() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "capret-repeat").await;
    let tenant = tenant(&seed);
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let row = published(&mut tx, tenant, "repeated").await;
    let retired = capability::retire_capability_tx(&mut tx, tenant, row.id, row.version)
        .await
        .expect("retire");

    // Under the version the first call named, and under the current one.
    for version in [row.version, retired.version] {
        let again = capability::retire_capability_tx(&mut tx, tenant, row.id, version)
            .await
            .expect("retire again");
        assert_eq!(again.id, retired.id);
        assert_eq!(content(&again), content(&retired));
    }
    let after = by_code(&mut tx, tenant, "repeated").await;
    assert_eq!(content(&after), content(&retired), "nothing was written");
}

/// @verify=CAPRET.4
#[tokio::test]
async fn an_edit_does_not_retire_a_draft() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "capret-edit").await;
    let tenant = tenant(&seed);
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let row = capability::create_capability_tx(&mut tx, tenant, &draft("edited_draft"))
        .await
        .expect("create");

    // The status alone, and together with new text.
    let with_text = CapabilityPatch {
        label: Some("Another label".to_owned()),
        ..status_patch("retired")
    };
    for patch in [status_patch("retired"), with_text] {
        let refused =
            capability::update_capability_tx(&mut tx, tenant, row.id, row.version, &patch).await;
        assert_eq!(refusal(refused, "an edit of a draft"), NOT_PUBLISHED);
    }
    let after = by_code(&mut tx, tenant, "edited_draft").await;
    assert_eq!(content(&after), content(&row), "the row is unchanged");
}

/// @verify=CAPRET.5
#[tokio::test]
async fn a_capability_is_not_created_as_retired() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "capret-create").await;
    let tenant = tenant(&seed);
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");

    let refused = capability::create_capability_tx(
        &mut tx,
        tenant,
        &NewCapability {
            status: "retired".to_owned(),
            ..draft("created_retired")
        },
    )
    .await;
    assert_eq!(
        refusal(refused, "a create that names retired"),
        NOT_PUBLISHED
    );
    let written = capability::get_capability_by_code_tx(&mut tx, tenant, "created_retired")
        .await
        .expect("read back");
    assert!(written.is_none(), "the refused create wrote no row");
}

/// @verify=CAPRET.6
#[tokio::test]
async fn a_capability_back_in_draft_is_published_again_first() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "capret-back").await;
    let tenant = tenant(&seed);
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let row = published(&mut tx, tenant, "back_in_draft").await;
    let returned = capability::update_capability_tx(
        &mut tx,
        tenant,
        row.id,
        row.version,
        &status_patch("draft"),
    )
    .await
    .expect("return to draft");

    let refused = capability::retire_capability_tx(&mut tx, tenant, row.id, returned.version).await;
    assert_eq!(refusal(refused, "a draft published before"), NOT_PUBLISHED);
    let after = by_code(&mut tx, tenant, "back_in_draft").await;
    assert_eq!(content(&after), content(&returned), "the row is unchanged");

    let again = capability::publish_capability_tx(&mut tx, tenant, row.id, returned.version)
        .await
        .expect("publish again");
    let retired = capability::retire_capability_tx(&mut tx, tenant, row.id, again.version)
        .await
        .expect("retire after the new publication");
    assert_eq!(retired.status, "retired");
}

/// The version is read before the status, for a draft as for a published row.
/// @verify=CAPRET.7
#[tokio::test]
async fn a_retirement_under_a_stale_version_is_a_mismatch() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "capret-stale").await;
    let tenant = tenant(&seed);
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let active = published(&mut tx, tenant, "stale_active").await;
    let unpublished = capability::create_capability_tx(&mut tx, tenant, &draft("stale_draft"))
        .await
        .expect("create");

    for row in [active, unpublished] {
        let stale = row.version - 1;
        let by_verb = capability::retire_capability_tx(&mut tx, tenant, row.id, stale).await;
        let by_edit = capability::update_capability_tx(
            &mut tx,
            tenant,
            row.id,
            stale,
            &status_patch("retired"),
        )
        .await;
        for refused in [by_verb, by_edit] {
            assert!(
                matches!(
                    refused,
                    Err(CapabilityStoreError::VersionMismatch { current }) if current == row.version
                ),
                "{}: {refused:?}",
                row.code
            );
        }
        let after = by_code(&mut tx, tenant, &row.code).await;
        assert_eq!(content(&after), content(&row), "the row is unchanged");
    }
}

/// @verify=CAPRET.9
#[tokio::test]
async fn a_retirement_changes_no_text() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "capret-with-text").await;
    let tenant = tenant(&seed);
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let row = published(&mut tx, tenant, "retired_with_text").await;

    for (field, patch) in text_edits() {
        let patch = CapabilityPatch {
            status: Some("retired".to_owned()),
            ..patch
        };
        let refused =
            capability::update_capability_tx(&mut tx, tenant, row.id, row.version, &patch).await;
        assert_eq!(
            refusal(refused, field),
            format!(
                "{field} of a published capability changes through a draft and a new publication"
            )
        );
    }
    let after = by_code(&mut tx, tenant, "retired_with_text").await;
    assert_eq!(content(&after), content(&row), "the row is unchanged");

    // The published values repeated are no change, so this edit only retires.
    let retired = capability::update_capability_tx(
        &mut tx,
        tenant,
        row.id,
        row.version,
        &CapabilityPatch {
            label: Some(row.label.clone()),
            description: Some(row.description.clone()),
            meta: Some(row.meta.clone()),
            action_patterns: Some(row.action_patterns.clone()),
            ..status_patch("retired")
        },
    )
    .await
    .expect("a retirement that repeats the text");
    assert_eq!(retired.status, "retired");
}

/// @verify=CAPRET.10
#[tokio::test]
async fn a_retired_capability_keeps_the_text_that_was_published() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "capret-text").await;
    let tenant = tenant(&seed);
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let row = published(&mut tx, tenant, "retired_text").await;
    let retired = capability::retire_capability_tx(&mut tx, tenant, row.id, row.version)
        .await
        .expect("retire");

    for (field, patch) in text_edits() {
        // With no status, and with the status the row already has.
        for status in [None, Some("retired".to_owned())] {
            let patch = CapabilityPatch {
                status,
                ..patch.clone()
            };
            let refused =
                capability::update_capability_tx(&mut tx, tenant, row.id, retired.version, &patch)
                    .await;
            assert_eq!(
                refusal(refused, field),
                format!(
                    "{field} of a published capability changes through a draft and a new publication"
                )
            );
        }
    }
    let after = by_code(&mut tx, tenant, "retired_text").await;
    assert_eq!(content(&after), content(&retired), "the row is unchanged");
}

/// @verify=CAPRET.11
#[tokio::test]
async fn a_retired_capability_can_still_be_filed_elsewhere() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "capret-filed").await;
    let tenant = tenant(&seed);
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let parent = capability::create_capability_tx(&mut tx, tenant, &draft("filed_parent"))
        .await
        .expect("create the parent");
    let row = published(&mut tx, tenant, "filed").await;
    let retired = capability::retire_capability_tx(&mut tx, tenant, row.id, row.version)
        .await
        .expect("retire");
    let domain: Uuid = sqlx::query_scalar(
        "SELECT id FROM capability_domain
          WHERE tenant_id = $1 AND id IS DISTINCT FROM $2
          ORDER BY id LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(retired.domain_id)
    .fetch_one(&mut *tx)
    .await
    .expect("another domain");

    let filed = capability::update_capability_tx(
        &mut tx,
        tenant,
        row.id,
        retired.version,
        &CapabilityPatch {
            label: Some(retired.label.clone()),
            description: Some(retired.description.clone()),
            parent_id: Some(parent.id),
            domain_id: Some(domain),
            status: None,
            meta: Some(retired.meta.clone()),
            action_patterns: Some(retired.action_patterns.clone()),
        },
    )
    .await
    .expect("another parent and domain");
    assert_eq!(
        (filed.status.as_str(), filed.parent_id, filed.domain_id),
        ("retired", Some(parent.id), Some(domain))
    );
}

/// @verify=CAPRET.12
#[tokio::test]
async fn a_retired_capability_is_edited_as_a_draft_and_published_again() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "capret-return").await;
    let tenant = tenant(&seed);
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let row = published(&mut tx, tenant, "returned").await;
    let retired = capability::retire_capability_tx(&mut tx, tenant, row.id, row.version)
        .await
        .expect("retire");

    let edited = capability::update_capability_tx(
        &mut tx,
        tenant,
        row.id,
        retired.version,
        &CapabilityPatch {
            label: Some("Another label".to_owned()),
            ..status_patch("draft")
        },
    )
    .await
    .expect("new text in a draft");
    assert_eq!(
        (edited.status.as_str(), edited.label.as_str()),
        ("draft", "Another label")
    );

    let by_verb = capability::retire_capability_tx(&mut tx, tenant, row.id, edited.version).await;
    assert_eq!(refusal(by_verb, "the retire verb"), NOT_PUBLISHED);
    let by_edit = capability::update_capability_tx(
        &mut tx,
        tenant,
        row.id,
        edited.version,
        &status_patch("retired"),
    )
    .await;
    assert_eq!(refusal(by_edit, "an edit"), NOT_PUBLISHED);

    let again = capability::publish_capability_tx(&mut tx, tenant, row.id, edited.version)
        .await
        .expect("publish again");
    let retired = capability::retire_capability_tx(&mut tx, tenant, row.id, again.version)
        .await
        .expect("retire after the new publication");
    assert_eq!(
        (retired.status.as_str(), retired.label.as_str()),
        ("retired", "Another label")
    );
}

/// One more project, so that several unfinished runs without a card can exist side by side.
async fn project(db: &support::TestDb, seed: &support::Seeded, key: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id, project_type_code, owner_user_id)
         VALUES ($1, $2, $2, $3, 'delivery', $4) RETURNING id",
    )
    .bind(seed.tenant)
    .bind(key)
    .bind(seed.programme)
    .bind(seed.user)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert a project")
}

/// Start a run that names a capability, an agent, or neither, in its own transaction.
async fn start(
    db: &support::TestDb,
    tenant: TenantId,
    project: Uuid,
    capability: Option<Uuid>,
    agent: Option<Uuid>,
) -> Result<Uuid, String> {
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let mut input = NewRun::new(project, None);
    input.capability_id = capability;
    input.capability_agent_id = agent;
    match insert_run_tx(&mut tx, tenant, &input).await {
        Ok(run) => {
            tx.commit().await.expect("commit the run");
            Ok(run.id)
        }
        Err(error) => Err(error.to_string()),
    }
}

/// A run starts while its capability is active, not before its publication and not after its
/// retirement, and the same holds for the capability its agent belongs to.
/// @verify=CAPRUN.2
#[tokio::test]
async fn a_run_starts_on_a_published_capability() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "caprun-start").await;
    let tenant = tenant(&seed);
    let published = new_capability(&db, &seed, "published").await;
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let unpublished = capability::create_capability_tx(&mut tx, tenant, &draft("unpublished"))
        .await
        .expect("create a draft");
    let agent = capability::create_agent_tx(
        &mut tx,
        tenant,
        &NewAgent {
            capability_id: unpublished.id,
            key: "unpublished-agent".to_owned(),
            status: "active".to_owned(),
            model_ref: "local-llm".to_owned(),
            prompt_ref: None,
            params: json!({}),
            allowed_actions: Vec::new(),
            max_iterations: 1,
            timeout_secs: 60,
        },
    )
    .await
    .expect("create its agent");
    tx.commit().await.expect("commit");

    let first = project(&db, &seed, "caprun-a").await;
    for (capability, agent, what) in [
        (Some(unpublished.id), None, "a run that names the draft"),
        (None, Some(agent.id), "a run that names the draft's agent"),
        (
            Some(published),
            Some(agent.id),
            "a run that names an active capability and the draft's agent",
        ),
    ] {
        let refused = start(&db, tenant, first, capability, agent)
            .await
            .expect_err(what);
        assert!(
            refused.contains("is draft, not active"),
            "{what}: {refused}"
        );
    }

    start(&db, tenant, first, Some(published), None)
        .await
        .expect("a run on the published capability");
    // An unpublished capability in the tenant does not touch a run that names none.
    let second = project(&db, &seed, "caprun-b").await;
    start(&db, tenant, second, None, None)
        .await
        .expect("a run without a capability");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let row = by_code(&mut tx, tenant, "published").await;
    capability::retire_capability_tx(&mut tx, tenant, row.id, row.version)
        .await
        .expect("retire");
    tx.commit().await.expect("commit");
    let third = project(&db, &seed, "caprun-c").await;
    let refused = start(&db, tenant, third, Some(published), None)
        .await
        .expect_err("a run on the retired capability");
    assert!(refused.contains("is retired, not active"), "{refused}");
}

/// The action patterns of a capability change only while no unfinished run names it.
/// @verify=CAPRUN.5
#[tokio::test]
async fn the_patterns_stay_fixed_during_a_run() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "caprun-patterns").await;
    let tenant = tenant(&seed);
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let row = capability::create_capability_tx(
        &mut tx,
        tenant,
        &NewCapability {
            action_patterns: vec!["cards.get".to_owned()],
            ..draft("covered")
        },
    )
    .await
    .expect("create");
    capability::publish_capability_tx(&mut tx, tenant, row.id, row.version)
        .await
        .expect("publish");
    tx.commit().await.expect("commit");
    let project = project(&db, &seed, "caprun-patterns").await;
    let run = start(&db, tenant, project, Some(row.id), None)
        .await
        .expect("a run on the capability");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let current = by_code(&mut tx, tenant, "covered").await;
    for (patterns, what) in [
        (Vec::new(), "an empty list"),
        (vec!["*".to_owned()], "a wider list"),
    ] {
        let refused = capability::update_capability_tx(
            &mut tx,
            tenant,
            row.id,
            current.version,
            &CapabilityPatch {
                action_patterns: Some(patterns),
                ..status_patch("draft")
            },
        )
        .await
        .expect_err(what);
        assert!(
            refused.to_string().contains("1 unfinished run(s)"),
            "{what}: {refused}"
        );
    }
    assert_eq!(
        content(&by_code(&mut tx, tenant, "covered").await),
        content(&current),
        "the refused edits write nothing"
    );

    // Returning it to draft alone changes no pattern; the list still waits for the run.
    let returned = capability::update_capability_tx(
        &mut tx,
        tenant,
        row.id,
        current.version,
        &status_patch("draft"),
    )
    .await
    .expect("return to draft");
    let emptied = CapabilityPatch {
        action_patterns: Some(Vec::new()),
        ..CapabilityPatch::default()
    };
    let refused =
        capability::update_capability_tx(&mut tx, tenant, row.id, returned.version, &emptied)
            .await
            .expect_err("an edit of the draft");
    assert!(
        refused.to_string().contains("1 unfinished run(s)"),
        "{refused}"
    );

    fail_run_tx(&mut tx, tenant, run, Some("test"), Some("finished"))
        .await
        .expect("finish the run");
    let edited =
        capability::update_capability_tx(&mut tx, tenant, row.id, returned.version, &emptied)
            .await
            .expect("the edit after the run");
    assert!(edited.action_patterns.is_empty());
    tx.commit().await.expect("commit");
}

/// The seed installs a capability once; the text the tenant gives it afterwards stands.
/// @verify=CAPRUN.9
#[tokio::test]
async fn a_repeated_seed_keeps_the_tenants_text() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "caprun-seed").await;
    let tenant = tenant(&seed);
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let rows = vec![analysis()];
    capability::import_capabilities_tx(&mut tx, tenant, &rows)
        .await
        .expect("first import");
    let installed = by_code(&mut tx, tenant, "analysis").await;
    let edited = capability::update_capability_tx(
        &mut tx,
        tenant,
        installed.id,
        installed.version,
        &CapabilityPatch {
            label: Some("The tenant's analysis".to_owned()),
            description: Some("The tenant's own words.".to_owned()),
            meta: Some(json!({"executor_required": false})),
            ..status_patch("draft")
        },
    )
    .await
    .expect("the tenant's edit");
    let published =
        capability::publish_capability_tx(&mut tx, tenant, installed.id, edited.version)
            .await
            .expect("publish");

    let again = capability::import_capabilities_tx(&mut tx, tenant, &rows)
        .await
        .expect("the same document again");
    let kept = by_code(&mut tx, tenant, "analysis").await;
    assert_eq!(content(&kept), content(&published));
    assert_eq!((again.created, again.updated, again.skipped), (0, 0, 1));
    tx.commit().await.expect("commit");
}

/// An active capability that covers one action, and an agent of it.
async fn covered_with_agent(
    db: &support::TestDb,
    tenant: TenantId,
    code: &str,
) -> (CapabilityRecord, Uuid) {
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let row = capability::create_capability_tx(
        &mut tx,
        tenant,
        &NewCapability {
            action_patterns: vec!["cards.get".to_owned()],
            ..draft(code)
        },
    )
    .await
    .expect("create");
    capability::publish_capability_tx(&mut tx, tenant, row.id, row.version)
        .await
        .expect("publish");
    let agent = capability::create_agent_tx(
        &mut tx,
        tenant,
        &NewAgent {
            capability_id: row.id,
            key: format!("{code}-agent"),
            status: "active".to_owned(),
            model_ref: "local-llm".to_owned(),
            prompt_ref: None,
            params: json!({}),
            allowed_actions: Vec::new(),
            max_iterations: 1,
            timeout_secs: 60,
        },
    )
    .await
    .expect("create its agent");
    let row = by_code(&mut tx, tenant, code).await;
    tx.commit().await.expect("commit");
    (row, agent.id)
}

/// Return the capability to draft with other action patterns.
async fn edit_patterns(
    pool: &sqlx::PgPool,
    tenant: TenantId,
    row: &CapabilityRecord,
) -> Result<(), String> {
    let mut tx = begin_scoped(pool, tenant).await.expect("scope");
    let patch = CapabilityPatch {
        action_patterns: Some(vec!["cards.list".to_owned()]),
        ..status_patch("draft")
    };
    match capability::update_capability_tx(&mut tx, tenant, row.id, row.version, &patch).await {
        Ok(_) => {
            tx.commit().await.expect("commit the edit");
            Ok(())
        }
        Err(error) => Err(error.to_string()),
    }
}

/// Start `input`, a run that does not record the capability itself; the patterns wait for it.
async fn assert_patterns_wait_for(
    db: &support::TestDb,
    tenant: TenantId,
    row: &CapabilityRecord,
    input: &NewRun,
) {
    assert_eq!(input.capability_id, None, "the run records no capability");
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let run = insert_run_tx(&mut tx, tenant, input)
        .await
        .expect("start the run");
    tx.commit().await.expect("commit the run");
    let refused = edit_patterns(&db.runtime, tenant, row)
        .await
        .expect_err("an edit during the run");
    assert!(refused.contains("1 unfinished run(s)"), "{refused}");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    fail_run_tx(&mut tx, tenant, run.id, Some("test"), Some("finished"))
        .await
        .expect("finish the run");
    tx.commit().await.expect("commit");
    edit_patterns(&db.runtime, tenant, row)
        .await
        .expect("the edit after the run");
}

/// @verify=CAPRUN.10
#[tokio::test]
async fn the_patterns_wait_for_a_run_of_the_capabilitys_agent() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "caprun-agent").await;
    let tenant = tenant(&seed);
    let (row, agent) = covered_with_agent(&db, tenant, "by-agent").await;
    let mut input = NewRun::new(project(&db, &seed, "caprun-agent").await, None);
    input.capability_agent_id = Some(agent);
    assert_patterns_wait_for(&db, tenant, &row, &input).await;
}

/// The binding names the capability itself, or only its agent.
/// @verify=CAPRUN.11
#[tokio::test]
async fn the_patterns_wait_for_a_run_on_a_job_binding() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "caprun-binding").await;
    let tenant = tenant(&seed);
    let industry: Uuid = sqlx::query_scalar(
        "INSERT INTO industry (tenant_id, key, name) VALUES ($1, 'caprun', 'Caprun') RETURNING id",
    )
    .bind(seed.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed industry");
    for (code, names_capability) in [("by-binding", true), ("by-binding-agent", false)] {
        let (row, agent) = covered_with_agent(&db, tenant, code).await;
        let job: Uuid = sqlx::query_scalar(
            "INSERT INTO job_catalogue (tenant_id, job_key, industry_id, family, title, status)
             VALUES ($1, $2, $3, 'delivery', $2, 'active') RETURNING id",
        )
        .bind(seed.tenant)
        .bind(code.replace('-', "_"))
        .bind(industry)
        .fetch_one(&db.super_pool)
        .await
        .expect("seed job");
        let release_hash = "c".repeat(64);
        let release: Uuid = sqlx::query_scalar(
            "INSERT INTO job_release (tenant_id, job_id, release_hash, release_snapshot)
             VALUES ($1, $2, $3, '{}'::jsonb) RETURNING id",
        )
        .bind(seed.tenant)
        .bind(job)
        .bind(&release_hash)
        .fetch_one(&db.super_pool)
        .await
        .expect("seed release");
        let binding: Uuid = sqlx::query_scalar(
            "INSERT INTO job_binding
                 (tenant_id, job_id, release_id, release_hash, release_snapshot,
                  capability_id, capability_agent_id, executor_kind, status)
             VALUES ($1, $2, $3, $4, '{}'::jsonb, $5, $6, 'internal_agent', 'active')
             RETURNING id",
        )
        .bind(seed.tenant)
        .bind(job)
        .bind(release)
        .bind(&release_hash)
        .bind(names_capability.then_some(row.id))
        .bind(agent)
        .fetch_one(&db.super_pool)
        .await
        .expect("seed binding");
        let mut input = NewRun::new(project(&db, &seed, code).await, None);
        input.job_binding_id = Some(binding);
        input.release_hash = Some(release_hash);
        assert_patterns_wait_for(&db, tenant, &row, &input).await;
    }
}

/// The process names no capability; one of its steps names an agent, or the capability itself.
/// @verify=CAPRUN.12
#[tokio::test]
async fn the_patterns_wait_for_a_run_of_a_process_whose_step_names_the_capability() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "caprun-step").await;
    let tenant = tenant(&seed);
    for (code, names_agent) in [("by-step-agent", true), ("by-step", false)] {
        let (row, agent) = covered_with_agent(&db, tenant, code).await;
        let process: Uuid = sqlx::query_scalar(
            "INSERT INTO process (tenant_id, key, title) VALUES ($1, $2, $2) RETURNING id",
        )
        .bind(seed.tenant)
        .bind(code)
        .fetch_one(&db.super_pool)
        .await
        .expect("seed process");
        sqlx::query(
            "INSERT INTO process_step
                 (tenant_id, process_id, position, kind, actor, action, action_text,
                  process_agent_id, capability_id)
             VALUES ($1, $2, 1, 'agent', 'process_agent', 'agent.run', 'summarise the card',
                     $3, $4)",
        )
        .bind(seed.tenant)
        .bind(process)
        .bind(names_agent.then_some(agent))
        .bind((!names_agent).then_some(row.id))
        .execute(&db.super_pool)
        .await
        .expect("seed step");
        let mut input = NewRun::new(project(&db, &seed, code).await, None);
        input.process_id = Some(process);
        assert_patterns_wait_for(&db, tenant, &row, &input).await;
    }
}

/// Wait until a statement in this test's database waits for a lock, or until `task` ends.
async fn waits_for_a_lock<T>(db: &support::TestDb, task: &tokio::task::JoinHandle<T>) -> bool {
    for _ in 0..200 {
        let waiting: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM pg_stat_activity
                             WHERE datname = current_database() AND wait_event_type = 'Lock')",
        )
        .fetch_one(&db.super_pool)
        .await
        .expect("read the activity");
        if waiting {
            return true;
        }
        if task.is_finished() {
            return false;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    false
}

/// A start and an edit that overlap run one after the other, in either order.
/// @verify=CAPRUN.13
#[tokio::test]
async fn a_start_and_an_edit_of_the_patterns_take_turns() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "caprun-turns").await;
    let tenant = tenant(&seed);

    // The start is first: the edit waits for it, and then counts the run.
    let (row, _) = covered_with_agent(&db, tenant, "start-first").await;
    let mut input = NewRun::new(project(&db, &seed, "caprun-start-first").await, None);
    input.capability_id = Some(row.id);
    let mut starting = begin_scoped(&db.runtime, tenant).await.expect("scope");
    insert_run_tx(&mut starting, tenant, &input)
        .await
        .expect("start the run");
    let pool = db.runtime.clone();
    let edit = tokio::spawn(async move { edit_patterns(&pool, tenant, &row).await });
    assert!(waits_for_a_lock(&db, &edit).await, "the edit waits");
    starting.commit().await.expect("commit the run");
    let refused = edit.await.expect("join").expect_err("the edit");
    assert!(refused.contains("1 unfinished run(s)"), "{refused}");

    // The edit is first: the start waits for it, and then sees the draft.
    let (row, _) = covered_with_agent(&db, tenant, "edit-first").await;
    let mut input = NewRun::new(project(&db, &seed, "caprun-edit-first").await, None);
    input.capability_id = Some(row.id);
    let mut editing = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let patch = CapabilityPatch {
        action_patterns: Some(vec!["cards.list".to_owned()]),
        ..status_patch("draft")
    };
    capability::update_capability_tx(&mut editing, tenant, row.id, row.version, &patch)
        .await
        .expect("edit the patterns");
    let pool = db.runtime.clone();
    let start = tokio::spawn(async move {
        let mut tx = begin_scoped(&pool, tenant).await.expect("scope");
        insert_run_tx(&mut tx, tenant, &input)
            .await
            .map(|_| ())
            .map_err(|error| error.to_string())
    });
    assert!(waits_for_a_lock(&db, &start).await, "the start waits");
    editing.commit().await.expect("commit the edit");
    let refused = start.await.expect("join").expect_err("the start");
    assert!(refused.contains("is draft, not active"), "{refused}");
}
