//! SPEC_V2 §7.7 — the recipe-level preparation policy in the prompt catalogue.
//!
//! Migration 0273 adds `prompt.prepare` with the empty-object default (the `auto` policy); the
//! store parses it strictly on read and on create, and the seeded catalogue carries
//! `prompt_compact@1` as an active system-only recipe.

use crate::support;

use conveyor_domain::TenantId;
use conveyor_domain::prompt::{PrepareMode, PreparePolicy, PromptFacts, PromptSource};
use conveyor_store::begin_scoped;
use conveyor_store::prompt::{
    NewPrompt, NewPromptSection, PromptStoreError, create_prompt_tx, get_prompt_tx,
};
use conveyor_store::seed::prompts_for_tenant;
use serde_json::{Value, json};

fn tenant(seeded: &support::Seeded) -> TenantId {
    TenantId::from_uuid(seeded.tenant).expect("non-nil")
}

fn one_section_recipe(key: &str, prepare: Value) -> NewPrompt {
    NewPrompt {
        key: key.to_owned(),
        title: "Prepared recipe".to_owned(),
        budget_chars: None,
        sections: vec![NewPromptSection {
            position: 1,
            source: PromptSource::System,
            required: true,
            template: "Answer carefully.".to_owned(),
            selector: json!({}),
            budget_chars: None,
        }],
        prepare,
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn migration_0273_adds_the_prepare_column_with_an_empty_object_default() {
    let db = support::TestDb::fresh().await;

    let migration: Option<i64> =
        sqlx::query_scalar("SELECT version FROM _sqlx_migrations WHERE version = 273")
            .fetch_optional(&db.super_pool)
            .await
            .expect("read the migration ledger");
    assert_eq!(migration, Some(273), "migration 0273 is applied");

    let column: Option<(String, Option<String>, String)> = sqlx::query_as(
        "SELECT column_name, column_default, is_nullable
           FROM information_schema.columns
          WHERE table_schema = 'public' AND table_name = 'prompt' AND column_name = 'prepare'",
    )
    .fetch_optional(&db.super_pool)
    .await
    .expect("read the prompt.prepare column");
    let (name, default, nullable) = column.expect("prompt.prepare exists");
    assert_eq!(name, "prepare");
    assert_eq!(nullable, "NO", "prepare is NOT NULL");
    let default = default.expect("prepare carries a column default");
    assert!(
        default.contains("'{}'"),
        "the default is the empty object policy: {default}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn seeded_recipes_default_to_auto_and_prompt_compact_compiles() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "prompt-prepare-seed").await;
    let tenant = tenant(&seeded);
    prompts_for_tenant(&db.super_pool, seeded.tenant)
        .await
        .expect("seed the built-in prompt catalogue");

    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM prompt WHERE tenant_id = $1")
        .bind(seeded.tenant)
        .fetch_one(&db.super_pool)
        .await
        .expect("count prompts");
    assert_eq!(
        count, 5,
        "copilot_system@1, prompt_audit@1, prompt_compact@1, agent@1 and the agent@2 draft"
    );

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let agent = get_prompt_tx(&mut tx, tenant, "agent", 1)
        .await
        .expect("read agent@1")
        .expect("agent@1 exists");
    let compact = get_prompt_tx(&mut tx, tenant, "prompt_compact", 1)
        .await
        .expect("read prompt_compact@1")
        .expect("prompt_compact@1 is seeded");
    tx.commit().await.expect("commit");

    assert_eq!(
        agent.prepare,
        PreparePolicy::default(),
        "a seeded row with the column default reads as the auto policy"
    );
    assert_eq!(compact.prepare, PreparePolicy::default());
    assert_eq!(compact.status, "active");
    assert_eq!(compact.definition.key, "prompt_compact");
    assert_eq!(compact.definition.version, 1);
    assert_eq!(
        compact.definition.sections.len(),
        1,
        "prompt_compact@1 is system-only"
    );
    let section = &compact.definition.sections[0];
    assert_eq!(section.position, 1);
    assert_eq!(section.source, PromptSource::System);
    assert!(section.required);
    assert_eq!(
        section.template,
        conveyor_store::prompts::PROMPT_COMPACT_V1,
        "the seeded template is the checked-in prompt_compact_v1.md"
    );

    let compiled = conveyor_domain::prompt::compile(&compact.definition, &PromptFacts::default())
        .expect("prompt_compact@1 compiles with no run facts");
    assert!(!compiled.text.trim().is_empty());
    assert!(compiled.text.contains("You compact one part of a prompt"));
    assert_eq!(compiled.key, "prompt_compact");
    assert_eq!(compiled.version, "1");
    assert_eq!(compiled.sha256.len(), 64);
}

/// @verify=PMP.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn create_prompt_round_trips_an_explicit_prepare_policy() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "prompt-prepare-create").await;
    let tenant = tenant(&seeded);

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let created = create_prompt_tx(
        &mut tx,
        tenant,
        &one_section_recipe(
            "prepared",
            json!({"mode": "deterministic", "compact": false, "max_compactions": 0}),
        ),
    )
    .await
    .expect("create the recipe");
    let expected = PreparePolicy {
        mode: PrepareMode::Deterministic,
        compact: false,
        laya: true,
        max_compactions: 0,
        knowledge_budget_chars: None,
        procedure_budget_chars: None,
        context_budget_chars: None,
    };
    assert_eq!(created.prepare, expected);
    assert_eq!(created.definition.version, 1);

    let read = get_prompt_tx(&mut tx, tenant, "prepared", 1)
        .await
        .expect("read the created recipe")
        .expect("the recipe exists");
    assert_eq!(read.prepare, expected);

    let budgeted = create_prompt_tx(
        &mut tx,
        tenant,
        &one_section_recipe(
            "budgeted",
            json!({
                "laya": false,
                "knowledge_budget_chars": 120,
                "procedure_budget_chars": 300,
                "context_budget_chars": 400,
            }),
        ),
    )
    .await
    .expect("create a budgeted recipe");
    let expected_budgeted = PreparePolicy {
        mode: PrepareMode::Auto,
        compact: true,
        laya: false,
        max_compactions: 2,
        knowledge_budget_chars: Some(120),
        procedure_budget_chars: Some(300),
        context_budget_chars: Some(400),
    };
    assert_eq!(budgeted.prepare, expected_budgeted);
    tx.commit().await.expect("commit");

    // The stored jsonb is the policy object the caller wrote.
    let stored: Value = sqlx::query_scalar(
        "SELECT prepare FROM prompt
          WHERE tenant_id = $1 AND key = 'prepared' AND version = 1",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("read the stored prepare jsonb");
    assert_eq!(stored["mode"], "deterministic");
    assert_eq!(stored["compact"], false);
    assert_eq!(stored["max_compactions"], 0);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn invalid_prepare_policy_is_refused_typed_and_writes_nothing() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "prompt-prepare-invalid").await;
    let tenant = tenant(&seeded);

    for (prepare, needle) in [
        (json!({"mode": "bogus"}), "deterministic or auto"),
        (json!({"unknown": 1}), "unknown prepare policy member"),
        (json!({"max_compactions": 9}), "max_compactions must be 0–4"),
        (
            json!({"knowledge_budget_chars": 0}),
            "knowledge_budget_chars must be a positive integer",
        ),
    ] {
        let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
        let refused = create_prompt_tx(
            &mut tx,
            tenant,
            &one_section_recipe("bad_prepare", prepare.clone()),
        )
        .await;
        match refused {
            Err(PromptStoreError::Selector(error)) => {
                assert_eq!(error.section_index, None, "{prepare}");
                assert!(
                    error.message.contains(needle),
                    "error for {prepare} should name {needle:?}: {error}"
                );
            }
            other => panic!("expected PromptStoreError::Selector for {prepare}, got {other:?}"),
        }
        tx.rollback().await.expect("rollback");
    }

    let count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM prompt WHERE tenant_id = $1 AND key = 'bad_prepare'",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("count refused rows");
    assert_eq!(count, 0, "a refused prepare policy writes no prompt row");
}
