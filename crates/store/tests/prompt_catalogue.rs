//! SPEC D27 — the prompt catalogue's store.
//!
//! The properties a silent bug would hide:
//!
//! 1. **The seed is idempotent** — a second `prompts_for_tenant` creates nothing and rewrites
//!    nothing; a tenant's row is the truth once it exists.
//! 2. **A pin is exact** — `agent@1` resolves version 1 even after version 2 exists, because an
//!    `inference_call` names the version that produced it.
//! 3. **One active version per key is a database rule**, not an application check — a race cannot
//!    activate two.
//! 4. **The catalogue is tenant-scoped** — a prompt one tenant owns is invisible to another, and
//!    a forged write under another tenant's id is refused by RLS.
//!
//! `rbuild -- test -p conveyor-store --test prompt_catalogue -- --nocapture`.

#[path = "support/mod.rs"]
mod support;

use conveyor_domain::TenantId;
use conveyor_domain::prompt::{MemorySelector, PromptSource};
use conveyor_store::begin_scoped;
use conveyor_store::prompt::{
    NewPrompt, NewPromptSection, PromptStoreError, activate_prompt_tx, create_prompt_tx,
    facts_for_run_tx, get_prompt_tx, retire_prompt_tx,
};
use conveyor_store::seed::prompts_for_tenant;
use serde_json::json;
use uuid::Uuid;

fn tenant(seeded: &support::Seeded) -> TenantId {
    TenantId::from_uuid(seeded.tenant).expect("non-nil")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_builtin_catalogue_is_idempotent_and_a_pin_is_exact() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "prompt-a").await;
    prompts_for_tenant(&db.super_pool, seeded.tenant)
        .await
        .expect("first seed");
    prompts_for_tenant(&db.super_pool, seeded.tenant)
        .await
        .expect("second seed is a no-op");

    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM prompt WHERE tenant_id = $1")
        .bind(seeded.tenant)
        .fetch_one(&db.super_pool)
        .await
        .expect("count prompts");
    assert_eq!(count, 3, "copilot_system, prompt_audit and agent");

    let mut tx = begin_scoped(&db.super_pool, tenant(&seeded))
        .await
        .expect("scope");
    let agent = get_prompt_tx(&mut tx, tenant(&seeded), "agent", 1)
        .await
        .expect("read")
        .expect("agent@1 exists");
    assert_eq!(agent.status, "active");
    assert_eq!(agent.definition.title, "Capability agent");
    let kinds: Vec<&str> = agent
        .definition
        .sections
        .iter()
        .map(|section| section.source.as_str())
        .collect();
    assert_eq!(
        kinds,
        [
            "system",
            "process",
            "capability",
            "role",
            "knowledge",
            "memory",
            "project_card"
        ]
    );
    // The system section is the only literal one; the rendered kinds carry no template.
    assert!(!agent.definition.sections[0].template.trim().is_empty());
    assert!(agent.definition.sections[1].template.is_empty());
    assert!(agent.definition.sections[1].required);
    assert!(
        !agent.definition.sections[3].required,
        "role is optional: a binding that declares no role compiles as before"
    );
    assert!(
        !agent.definition.sections[4].required,
        "knowledge is optional"
    );
    assert!(!agent.definition.sections[5].required, "memory is optional");
    assert!(
        !agent.definition.sections[6].required,
        "project/card is optional"
    );

    // A pin is exact: version 2 does not exist yet, and version 1 is not "the active one by
    // accident" — it is the row the pin names.
    assert!(
        get_prompt_tx(&mut tx, tenant(&seeded), "agent", 2)
            .await
            .expect("read")
            .is_none()
    );
    tx.commit().await.expect("commit");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_recipe_budget_round_trips_and_a_zero_budget_is_refused() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "prompt-c").await;

    let prompt_id: Uuid = sqlx::query_scalar(
        "INSERT INTO prompt (tenant_id, key, version, status, title, budget_chars)
         VALUES ($1, 'tight', 1, 'active', 'Tight', 120) RETURNING id",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert tight");
    sqlx::query(
        "INSERT INTO prompt_section
             (tenant_id, prompt_id, position, source_kind, required, template, budget_chars)
         VALUES ($1, $2, 1, 'system', true, 'Do the thing.', 40),
                ($1, $2, 2, 'role', false, '', 20)",
    )
    .bind(seeded.tenant)
    .bind(prompt_id)
    .execute(&db.super_pool)
    .await
    .expect("insert sections");

    let mut tx = begin_scoped(&db.super_pool, tenant(&seeded))
        .await
        .expect("scope");
    let tight = get_prompt_tx(&mut tx, tenant(&seeded), "tight", 1)
        .await
        .expect("read")
        .expect("tight exists");
    assert_eq!(tight.definition.budget_chars, Some(120));
    assert_eq!(tight.definition.sections[0].budget_chars, Some(40));
    assert_eq!(
        tight.definition.sections[1].source,
        conveyor_domain::prompt::PromptSource::Role
    );
    assert_eq!(tight.definition.sections[1].budget_chars, Some(20));
    tx.commit().await.expect("commit");

    // A zero budget is a schema violation, not a silently ignored ceiling.
    let refused =
        sqlx::query("UPDATE prompt SET budget_chars = 0 WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant)
            .bind(prompt_id)
            .execute(&db.super_pool)
            .await
            .expect_err("zero prompt budget");
    let constraint = refused
        .as_database_error()
        .and_then(|error| error.constraint())
        .unwrap_or_default()
        .to_owned();
    assert_eq!(constraint, "prompt_budget_chars_positive", "{refused:?}");

    let refused = sqlx::query(
        "UPDATE prompt_section SET budget_chars = 0 WHERE tenant_id = $1 AND prompt_id = $2",
    )
    .bind(seeded.tenant)
    .bind(prompt_id)
    .execute(&db.super_pool)
    .await
    .expect_err("zero section budget");
    let constraint = refused
        .as_database_error()
        .and_then(|error| error.constraint())
        .unwrap_or_default()
        .to_owned();
    assert_eq!(
        constraint, "prompt_section_budget_chars_positive",
        "{refused:?}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
// @verify=PROMPT-U4
async fn two_concurrent_creates_for_one_key_yield_one_draft_and_one_typed_conflict() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "prompt-concurrent").await;
    let tenant = tenant(&seeded);
    let new_prompt = || NewPrompt {
        key: "agent_race".to_owned(),
        title: "Race".to_owned(),
        budget_chars: None,
        sections: vec![NewPromptSection {
            position: 1,
            source: PromptSource::System,
            required: true,
            template: "Answer briefly.".to_owned(),
            selector: json!({}),
            budget_chars: None,
        }],
    };

    let first = async {
        let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope a");
        let outcome = create_prompt_tx(&mut tx, tenant, &new_prompt()).await;
        match &outcome {
            Ok(_) => tx.commit().await.expect("commit a"),
            Err(_) => tx.rollback().await.expect("rollback a"),
        }
        outcome
    };
    let second = async {
        let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope b");
        let outcome = create_prompt_tx(&mut tx, tenant, &new_prompt()).await;
        match &outcome {
            Ok(_) => tx.commit().await.expect("commit b"),
            Err(_) => tx.rollback().await.expect("rollback b"),
        }
        outcome
    };
    let (first, second) = tokio::join!(first, second);
    let successes = (first.is_ok() as usize) + (second.is_ok() as usize);
    assert_eq!(
        successes, 1,
        "one create wins: first={first:?} second={second:?}"
    );
    let conflicts: Vec<&PromptStoreError> = [&first, &second]
        .into_iter()
        .filter_map(|outcome| outcome.as_ref().err())
        .collect();
    assert_eq!(conflicts.len(), 1, "one create conflicts");
    assert!(
        matches!(
            conflicts[0],
            PromptStoreError::DraftExists { key, version } if key.as_str() == "agent_race" && *version == 1
        ),
        "the conflict is the typed draft_exists naming the draft: {:?}",
        conflicts[0]
    );

    // Sequential create against the same key hits the same `uq_prompt_draft` index.
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope c");
    let sequential = create_prompt_tx(&mut tx, tenant, &new_prompt()).await;
    assert!(
        matches!(
            sequential,
            Err(PromptStoreError::DraftExists { version: 1, .. })
        ),
        "a second create refuses with DraftExists: {sequential:?}"
    );
    tx.rollback().await.expect("rollback c");

    let rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM prompt WHERE tenant_id = $1 AND key = 'agent_race'",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("count rows");
    assert_eq!(rows, 1, "one draft row exists, no lost update");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn one_active_version_per_key_is_a_database_rule() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "prompt-b").await;
    prompts_for_tenant(&db.super_pool, seeded.tenant)
        .await
        .expect("seed");

    // A second ACTIVE version collides with `uq_prompt_active`.
    let conflict = sqlx::query(
        "INSERT INTO prompt (tenant_id, key, version, status, title)
         VALUES ($1, 'agent', 2, 'active', 'Agent v2')",
    )
    .bind(seeded.tenant)
    .execute(&db.super_pool)
    .await
    .expect_err("two active versions");
    let constraint = conflict
        .as_database_error()
        .and_then(|error| error.constraint())
        .unwrap_or_default()
        .to_owned();
    assert_eq!(constraint, "uq_prompt_active", "{conflict:?}");

    // Retiring v1 makes room, and v2 then coexists with the retired row.
    sqlx::query("UPDATE prompt SET status = 'retired' WHERE tenant_id = $1 AND key = 'agent'")
        .bind(seeded.tenant)
        .execute(&db.super_pool)
        .await
        .expect("retire v1");
    sqlx::query(
        "INSERT INTO prompt (tenant_id, key, version, status, title)
         VALUES ($1, 'agent', 2, 'active', 'Agent v2')",
    )
    .bind(seeded.tenant)
    .execute(&db.super_pool)
    .await
    .expect("v2 activates");

    let mut tx = begin_scoped(&db.super_pool, tenant(&seeded))
        .await
        .expect("scope");
    let v1 = get_prompt_tx(&mut tx, tenant(&seeded), "agent", 1)
        .await
        .expect("read")
        .expect("v1 stays readable");
    assert_eq!(v1.status, "retired");
    let v2 = get_prompt_tx(&mut tx, tenant(&seeded), "agent", 2)
        .await
        .expect("read")
        .expect("v2 exists");
    assert_eq!(v2.status, "active");
    tx.commit().await.expect("commit");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_prompt_is_invisible_to_another_tenant() {
    let db = support::TestDb::fresh().await;
    let a = support::seed_tenant(&db.super_pool, "prompt-a").await;
    let b = support::seed_tenant(&db.super_pool, "prompt-b").await;
    prompts_for_tenant(&db.super_pool, a.tenant)
        .await
        .expect("seed a");
    prompts_for_tenant(&db.super_pool, b.tenant)
        .await
        .expect("seed b");

    // A prompt only A has.
    let custom: Uuid = sqlx::query_scalar(
        "INSERT INTO prompt (tenant_id, key, version, status, title)
         VALUES ($1, 'a_only', 1, 'active', 'A only') RETURNING id",
    )
    .bind(a.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert a_only");

    let mut tx = begin_scoped(&db.runtime, tenant(&b))
        .await
        .expect("scope b");
    assert!(
        get_prompt_tx(&mut tx, tenant(&b), "a_only", 1)
            .await
            .expect("read")
            .is_none(),
        "B must not see A's row"
    );
    // B's own built-ins are visible, so the negative above is about the tenant predicate and
    // not about an empty table.
    assert!(
        get_prompt_tx(&mut tx, tenant(&b), "agent", 1)
            .await
            .expect("read")
            .is_some()
    );
    tx.commit().await.expect("commit");

    // A forged write: scoped to B, naming A's tenant id. FORCE RLS refuses it.
    let mut tx = begin_scoped(&db.runtime, tenant(&b))
        .await
        .expect("scope b");
    let forged = sqlx::query(
        "INSERT INTO prompt_section (tenant_id, prompt_id, position, source_kind, required, template)
         VALUES ($1, $2, 2, 'system', true, 'forged')",
    )
    .bind(a.tenant)
    .bind(custom)
    .execute(&mut *tx)
    .await;
    assert!(forged.is_err(), "a forged tenant_id must be refused");
    let _ = tx.rollback().await;
}

/// Insert one attempt of a run's step and return its id.
#[allow(clippy::too_many_arguments)]
async fn insert_step(
    pool: &sqlx::PgPool,
    tenant: Uuid,
    run: Uuid,
    position: i32,
    attempt: i32,
    status: &str,
    output: serde_json::Value,
    error: Option<&str>,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO run_step
             (tenant_id, run_id, position, attempt, action, status, input, output, error)
         VALUES ($1, $2, $3, $4, 'agent.run', $5, '{}'::jsonb, $6, $7)
         RETURNING id",
    )
    .bind(tenant)
    .bind(run)
    .bind(position)
    .bind(attempt)
    .bind(status)
    .bind(output)
    .bind(error)
    .fetch_one(pool)
    .await
    .expect("run_step")
}

#[tokio::test]
async fn the_runs_prior_steps_are_selected_and_isolated() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "prompt-prior").await;

    // Position 1 succeeded with text; the current position 2 attempt 2 has an earlier failed
    // attempt; a queued position 3 is future work and must never render.
    insert_step(
        &db.super_pool,
        seeded.tenant,
        seeded.run,
        1,
        1,
        "succeeded",
        json!({"text": "the draft plan"}),
        None,
    )
    .await;
    insert_step(
        &db.super_pool,
        seeded.tenant,
        seeded.run,
        2,
        1,
        "failed",
        json!({}),
        Some("the format was invalid"),
    )
    .await;
    let current = insert_step(
        &db.super_pool,
        seeded.tenant,
        seeded.run,
        2,
        2,
        "running",
        json!({}),
        None,
    )
    .await;
    insert_step(
        &db.super_pool,
        seeded.tenant,
        seeded.run,
        3,
        1,
        "queued",
        json!({}),
        None,
    )
    .await;

    let mut tx = begin_scoped(&db.runtime, tenant(&seeded))
        .await
        .expect("scope");
    let facts = facts_for_run_tx(
        &mut tx,
        tenant(&seeded),
        seeded.run,
        Some(current),
        &MemorySelector::default(),
        None,
    )
    .await
    .expect("facts");
    assert_eq!(facts.prior_steps.len(), 2, "{:?}", facts.prior_steps);
    assert_eq!(facts.prior_steps[0].id, "1.1");
    assert_eq!(facts.prior_steps[0].action, "agent.run");
    assert_eq!(facts.prior_steps[0].status, "succeeded");
    assert_eq!(facts.prior_steps[0].body, "the draft plan");
    assert_eq!(facts.prior_steps[1].id, "2.1");
    assert_eq!(facts.prior_steps[1].status, "failed");
    assert_eq!(facts.prior_steps[1].body, "the format was invalid");

    // The selector can switch the class off entirely.
    let off = MemorySelector {
        include_steps: false,
        ..MemorySelector::default()
    };
    let facts = facts_for_run_tx(
        &mut tx,
        tenant(&seeded),
        seeded.run,
        Some(current),
        &off,
        None,
    )
    .await
    .expect("facts without steps");
    assert!(facts.prior_steps.is_empty());
    tx.commit().await.expect("commit");

    // A child run reads only its own trace: its earlier positions are none, so the parent's
    // position 1 must not leak into the child's prompt.
    let process: Uuid = sqlx::query_scalar(
        "INSERT INTO process (tenant_id, key, title) VALUES ($1, 'prior', 'Prior') RETURNING id",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("process");
    let process_step: Uuid = sqlx::query_scalar(
        "INSERT INTO process_step (tenant_id, process_id, position, kind)
         VALUES ($1, $2, 1, 'call') RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(process)
    .fetch_one(&db.super_pool)
    .await
    .expect("process step");
    let child: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, card_id, project_id, status, parent_run_id, step_id, depth)
         VALUES ($1, $2, $3, 'queued', $4, $5, 1) RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(seeded.card)
    .bind(seeded.project)
    .bind(seeded.run)
    .bind(process_step)
    .fetch_one(&db.super_pool)
    .await
    .expect("child run");
    let child_current = insert_step(
        &db.super_pool,
        seeded.tenant,
        child,
        2,
        1,
        "running",
        json!({}),
        None,
    )
    .await;
    let mut tx = begin_scoped(&db.runtime, tenant(&seeded))
        .await
        .expect("scope");
    let facts = facts_for_run_tx(
        &mut tx,
        tenant(&seeded),
        child,
        Some(child_current),
        &MemorySelector::default(),
        None,
    )
    .await
    .expect("child facts");
    tx.commit().await.expect("commit");
    assert!(
        facts.prior_steps.is_empty(),
        "a child must not read its parent's steps: {:?}",
        facts.prior_steps
    );
}

/// S21 step 8: only a process-driven step declares a Request. Its resolved input and the frozen
/// process step's declaration are read; a synthetic run-level step's input is the executor
/// envelope and must never become a request.
#[tokio::test]
async fn only_a_process_step_declares_a_request() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "prompt-request").await;

    let process: Uuid = sqlx::query_scalar(
        "INSERT INTO process (tenant_id, key, title) VALUES ($1, 'request', 'Request') RETURNING id",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("process");
    let process_step: Uuid = sqlx::query_scalar(
        "INSERT INTO process_step
             (tenant_id, process_id, position, kind, actor, action, input_template, gate_kind,
              on_result, outputs, action_text)
         VALUES ($1, $2, 2, 'agent', 'process_agent', 'agent.run', '{}'::jsonb, 'gate.precheck',
                 'retry', '[\"output\",\"turns\"]'::jsonb, 'draft the summary of the card')
         RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(process)
    .fetch_one(&db.super_pool)
    .await
    .expect("process step");

    // A process-driven step: its resolved input was persisted at claim.
    let declared: Uuid = sqlx::query_scalar(
        "INSERT INTO run_step
             (tenant_id, run_id, process_step_id, position, attempt, action, status, input)
         VALUES ($1, $2, $3, 2, 1, 'agent.run', 'running',
                 '{\"messages\":[{\"role\":\"user\",\"content\":\"go\"}]}'::jsonb)
         RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(seeded.run)
    .bind(process_step)
    .fetch_one(&db.super_pool)
    .await
    .expect("declared run step");
    // A synthetic run-level step: its input is the executor envelope, never a request.
    let synthetic: Uuid = sqlx::query_scalar(
        "INSERT INTO run_step
             (tenant_id, run_id, position, attempt, action, status, input)
         VALUES ($1, $2, 1, 1, 'agent.run', 'running',
                 '{\"job_binding_id\":\"00000000-0000-0000-0000-000000000001\",\"budget_usd\":2}'::jsonb)
         RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(seeded.run)
    .fetch_one(&db.super_pool)
    .await
    .expect("synthetic run step");

    let mut tx = begin_scoped(&db.runtime, tenant(&seeded))
        .await
        .expect("scope");
    let facts = facts_for_run_tx(
        &mut tx,
        tenant(&seeded),
        seeded.run,
        Some(declared),
        &MemorySelector::default(),
        None,
    )
    .await
    .expect("declared facts");
    tx.commit().await.expect("commit");
    let step = facts.step.expect("the current step");
    assert_eq!(
        step.input,
        Some(json!({"messages": [{"role": "user", "content": "go"}]}))
    );
    assert_eq!(step.outputs, vec!["output".to_owned(), "turns".to_owned()]);
    assert_eq!(
        step.action_text.as_deref(),
        Some("draft the summary of the card")
    );
    assert_eq!(step.gate.as_deref(), Some("gate.precheck"));
    assert_eq!(step.on_result.as_deref(), Some("retry"));
    let request = step.request().expect("a declared request");
    assert_eq!(
        request["input"],
        json!({"messages": [{"role": "user", "content": "go"}]})
    );
    assert_eq!(request["outputs"], json!(["output", "turns"]));

    let mut tx = begin_scoped(&db.runtime, tenant(&seeded))
        .await
        .expect("scope");
    let facts = facts_for_run_tx(
        &mut tx,
        tenant(&seeded),
        seeded.run,
        Some(synthetic),
        &MemorySelector::default(),
        None,
    )
    .await
    .expect("synthetic facts");
    tx.commit().await.expect("commit");
    let step = facts.step.expect("the synthetic step");
    assert!(step.input.is_none(), "{:?}", step.input);
    assert!(step.outputs.is_empty());
    assert!(step.action_text.is_none());
    assert!(step.gate.is_none());
    assert!(step.on_result.is_none());
    assert!(
        step.request().is_none(),
        "the executor envelope is never a request"
    );
}

#[tokio::test]
async fn a_handoff_note_is_a_hot_memory_row_the_facts_select() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "prompt-handoff").await;

    // The row `cards.assign` writes (S21 step 9): a handoff fact from a person, carrying the
    // run it was handed with. It is an ordinary hot row, not a special class.
    sqlx::query(
        "INSERT INTO work_package_memory
             (tenant_id, project_id, card_id, run_id, kind, source, body)
         VALUES ($1, $2, $3, $4, 'fact', 'human', $5)",
    )
    .bind(seeded.tenant)
    .bind(seeded.project)
    .bind(seeded.card)
    .bind(seeded.run)
    .bind("the brief is in document 42; split it before drafting")
    .execute(&db.super_pool)
    .await
    .expect("handoff memory row");

    let mut tx = begin_scoped(&db.runtime, tenant(&seeded))
        .await
        .expect("scope");
    let facts = facts_for_run_tx(
        &mut tx,
        tenant(&seeded),
        seeded.run,
        None,
        &MemorySelector::default(),
        None,
    )
    .await
    .expect("facts");
    tx.commit().await.expect("commit");

    let line = facts
        .memory
        .iter()
        .find(|line| line.body == "the brief is in document 42; split it before drafting")
        .unwrap_or_else(|| panic!("the handoff note is not selected: {:?}", facts.memory));
    assert_eq!(line.kind, conveyor_domain::memory::MemoryKind::Fact);
    assert_eq!(line.source, conveyor_domain::memory::MemorySource::Human);
}

// ── Unit 4: catalogue hardening (migration 0220, budget bound, selectors, duplicates, lineage) ──

/// A one-section literal recipe for the catalogue-hardening tests.
fn literal_recipe(key: &str) -> NewPrompt {
    NewPrompt {
        key: key.to_owned(),
        title: "Catalogue hardening".to_owned(),
        budget_chars: None,
        sections: vec![NewPromptSection {
            position: 1,
            source: PromptSource::System,
            required: true,
            template: "Answer briefly.".to_owned(),
            selector: json!({}),
            budget_chars: None,
        }],
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_budget_over_i32_max_is_refused_typed_not_silently_unbounded() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "prompt-big-budget").await;
    let tenant = tenant(&seeded);

    // A whole-prompt ceiling wider than the stored `int` column is a typed refusal, not a 500
    // from Postgres `22003`.
    let mut prompt = literal_recipe("big_budget");
    prompt.budget_chars = Some(u32::MAX);
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let refused = create_prompt_tx(&mut tx, tenant, &prompt).await;
    assert!(
        matches!(
            refused,
            Err(PromptStoreError::BudgetOutOfRange { value }) if value == i64::from(u32::MAX)
        ),
        "an over-i32::MAX prompt budget is refused typed: {refused:?}"
    );
    tx.rollback().await.expect("rollback");

    // The same bound applies to a section's own ceiling.
    let mut prompt = literal_recipe("big_section_budget");
    prompt.sections[0].budget_chars = Some(i32::MAX as u32 + 1);
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let refused = create_prompt_tx(&mut tx, tenant, &prompt).await;
    assert!(
        matches!(refused, Err(PromptStoreError::BudgetOutOfRange { .. })),
        "an over-i32::MAX section budget is refused typed: {refused:?}"
    );
    tx.rollback().await.expect("rollback");

    // The largest representable budget still stores and round-trips.
    let mut prompt = literal_recipe("max_budget");
    prompt.budget_chars = Some(i32::MAX as u32);
    prompt.sections[0].budget_chars = Some(i32::MAX as u32);
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let created = create_prompt_tx(&mut tx, tenant, &prompt)
        .await
        .expect("i32::MAX fits the int column");
    tx.commit().await.expect("commit");
    assert_eq!(created.definition.budget_chars, Some(i32::MAX as u32));
    assert_eq!(
        created.definition.sections[0].budget_chars,
        Some(i32::MAX as u32)
    );

    let rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM prompt WHERE tenant_id = $1 AND key IN ('big_budget', 'big_section_budget')",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("count refused rows");
    assert_eq!(rows, 0, "a refused create writes no prompt row");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_zero_budget_is_refused_typed_not_by_a_database_check() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "prompt-zero-budget").await;
    let tenant = tenant(&seeded);

    // A zero whole-prompt ceiling would hit `prompt_budget_chars_positive` (23514) in Postgres
    // and surface as a raw Db error (500). The store refuses it typed, before any write.
    let mut prompt = literal_recipe("zero_budget");
    prompt.budget_chars = Some(0);
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let refused = create_prompt_tx(&mut tx, tenant, &prompt).await;
    assert!(
        matches!(
            refused,
            Err(PromptStoreError::BudgetOutOfRange { value: 0 })
        ),
        "a zero prompt budget is refused typed, not Db: {refused:?}"
    );
    tx.rollback().await.expect("rollback");

    // The same rule applies to a section's own ceiling.
    let mut prompt = literal_recipe("zero_section_budget");
    prompt.sections[0].budget_chars = Some(0);
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let refused = create_prompt_tx(&mut tx, tenant, &prompt).await;
    assert!(
        matches!(
            refused,
            Err(PromptStoreError::BudgetOutOfRange { value: 0 })
        ),
        "a zero section budget is refused typed, not Db: {refused:?}"
    );
    tx.rollback().await.expect("rollback");

    let rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM prompt
          WHERE tenant_id = $1 AND key IN ('zero_budget', 'zero_section_budget')",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("count refused rows");
    assert_eq!(rows, 0, "a refused zero-budget create writes no prompt row");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn duplicate_memory_or_knowledge_sections_and_bad_selectors_are_refused_at_create() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "prompt-duplicate").await;
    let tenant = tenant(&seeded);

    let duplicate = |source: PromptSource| NewPrompt {
        key: "duplicate".to_owned(),
        title: "Duplicate".to_owned(),
        budget_chars: None,
        sections: vec![
            NewPromptSection {
                position: 1,
                source: PromptSource::System,
                required: true,
                template: "Answer briefly.".to_owned(),
                selector: json!({}),
                budget_chars: None,
            },
            NewPromptSection {
                position: 2,
                source,
                required: false,
                template: String::new(),
                selector: json!({}),
                budget_chars: None,
            },
            NewPromptSection {
                position: 3,
                source,
                required: false,
                template: String::new(),
                selector: json!({}),
                budget_chars: None,
            },
        ],
    };

    for (source, kind) in [
        (PromptSource::Memory, "memory"),
        (PromptSource::Knowledge, "knowledge"),
    ] {
        let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
        let refused = create_prompt_tx(&mut tx, tenant, &duplicate(source)).await;
        assert!(
            matches!(
                &refused,
                Err(PromptStoreError::DuplicateSection { kind: seen, position: 3 }) if *seen == kind
            ),
            "a repeated {kind} section is refused typed: {refused:?}"
        );
        tx.rollback().await.expect("rollback");
    }

    // A bad selector is refused by the store itself, not only by the action layer.
    let mut prompt = literal_recipe("bad_memory_selector");
    prompt.sections[0].source = PromptSource::Memory;
    prompt.sections[0].template = String::new();
    prompt.sections[0].selector = json!({"limit": 0});
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let refused = create_prompt_tx(&mut tx, tenant, &prompt).await;
    assert!(
        matches!(refused, Err(PromptStoreError::Selector(_))),
        "an invalid memory selector is refused typed: {refused:?}"
    );
    tx.rollback().await.expect("rollback");

    let mut prompt = literal_recipe("bad_knowledge_selector");
    prompt.sections[0].source = PromptSource::Knowledge;
    prompt.sections[0].template = String::new();
    prompt.sections[0].selector = json!({"query": "x", "unknown": true});
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let refused = create_prompt_tx(&mut tx, tenant, &prompt).await;
    assert!(
        matches!(refused, Err(PromptStoreError::Selector(_))),
        "an unknown knowledge selector member is refused typed: {refused:?}"
    );
    tx.rollback().await.expect("rollback");

    // A non-knowledge/memory section carrying a selector is refused too.
    let mut prompt = literal_recipe("unexpected_selector");
    prompt.sections[0].selector = json!({"query": "not for system"});
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let refused = create_prompt_tx(&mut tx, tenant, &prompt).await;
    assert!(
        matches!(refused, Err(PromptStoreError::Selector(_))),
        "a selector on a system section is refused typed: {refused:?}"
    );
    tx.rollback().await.expect("rollback");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn activation_records_lineage_and_standalone_retire_does_not() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "prompt-lineage").await;
    let tenant = tenant(&seeded);

    // Activate v1, then create and activate v2: v1 is retired with `superseded_by = v2.id`.
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    create_prompt_tx(&mut tx, tenant, &literal_recipe("lineage"))
        .await
        .expect("create v1");
    activate_prompt_tx(&mut tx, tenant, "lineage", 1)
        .await
        .expect("activate v1");
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let v2 = create_prompt_tx(&mut tx, tenant, &literal_recipe("lineage"))
        .await
        .expect("create v2");
    activate_prompt_tx(&mut tx, tenant, "lineage", 2)
        .await
        .expect("activate v2");
    tx.commit().await.expect("commit");

    let retired_link: Option<Uuid> = sqlx::query_scalar(
        "SELECT superseded_by FROM prompt
          WHERE tenant_id = $1 AND key = 'lineage' AND version = 1",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("read v1 lineage");
    assert_eq!(
        retired_link,
        Some(v2.id),
        "the retired version names the version that replaced it"
    );
    let active_link: Option<Uuid> = sqlx::query_scalar(
        "SELECT superseded_by FROM prompt
          WHERE tenant_id = $1 AND key = 'lineage' AND version = 2",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("read v2 lineage");
    assert_eq!(active_link, None, "the active version carries no successor");

    // Standalone retire records no successor.
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    create_prompt_tx(&mut tx, tenant, &literal_recipe("standalone"))
        .await
        .expect("create standalone");
    activate_prompt_tx(&mut tx, tenant, "standalone", 1)
        .await
        .expect("activate standalone");
    tx.commit().await.expect("commit");
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    retire_prompt_tx(&mut tx, tenant, "standalone", 1)
        .await
        .expect("retire standalone");
    tx.commit().await.expect("commit");
    let standalone_link: Option<Uuid> = sqlx::query_scalar(
        "SELECT superseded_by FROM prompt
          WHERE tenant_id = $1 AND key = 'standalone' AND version = 1",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("read standalone lineage");
    assert_eq!(
        standalone_link, None,
        "a standalone retire leaves superseded_by NULL"
    );

    // The self-succession CHECK refuses a row naming itself.
    let refused = sqlx::query(
        "UPDATE prompt SET superseded_by = id
          WHERE tenant_id = $1 AND key = 'lineage' AND version = 2",
    )
    .bind(seeded.tenant)
    .execute(&db.super_pool)
    .await
    .expect_err("a prompt cannot supersede itself");
    let constraint = refused
        .as_database_error()
        .and_then(|error| error.constraint())
        .unwrap_or_default()
        .to_owned();
    assert_eq!(constraint, "prompt_superseded_by_not_self", "{refused:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn reactivating_a_retired_version_clears_its_superseded_by_lineage() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "prompt-reactivate").await;
    let tenant = tenant(&seeded);

    // Activate v1, then create and activate v2: v1 is retired with `superseded_by = v2.id`.
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let v1 = create_prompt_tx(&mut tx, tenant, &literal_recipe("reactivate"))
        .await
        .expect("create v1");
    activate_prompt_tx(&mut tx, tenant, "reactivate", 1)
        .await
        .expect("activate v1");
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let v2 = create_prompt_tx(&mut tx, tenant, &literal_recipe("reactivate"))
        .await
        .expect("create v2");
    activate_prompt_tx(&mut tx, tenant, "reactivate", 2)
        .await
        .expect("activate v2");
    tx.commit().await.expect("commit");

    // Re-activating the retired v1 must clear v1's stale `superseded_by` (otherwise v1 points at
    // v2 while v2 points back at v1 — a cycle).
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    activate_prompt_tx(&mut tx, tenant, "reactivate", 1)
        .await
        .expect("re-activate v1");
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let read_v1 = get_prompt_tx(&mut tx, tenant, "reactivate", 1)
        .await
        .expect("read v1")
        .expect("v1 exists");
    let read_v2 = get_prompt_tx(&mut tx, tenant, "reactivate", 2)
        .await
        .expect("read v2")
        .expect("v2 exists");
    tx.commit().await.expect("commit");
    assert_eq!(read_v1.status, "active");
    assert_eq!(read_v2.status, "retired");

    let v1_link: Option<Uuid> = sqlx::query_scalar(
        "SELECT superseded_by FROM prompt
          WHERE tenant_id = $1 AND key = 'reactivate' AND version = 1",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("read v1 lineage");
    assert_eq!(
        v1_link, None,
        "the re-activated version carries no successor"
    );
    let v2_link: Option<Uuid> = sqlx::query_scalar(
        "SELECT superseded_by FROM prompt
          WHERE tenant_id = $1 AND key = 'reactivate' AND version = 2",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("read v2 lineage");
    assert_eq!(
        v2_link,
        Some(v1.id),
        "the version retired by the re-activation names the version that replaced it"
    );
    assert_eq!(
        (v1_link, v2_link),
        (None, Some(v1.id)),
        "the lineage has no cycle: v1 -> none, v2 -> v1"
    );
    assert_ne!(v2_link, Some(v2.id), "a row never names itself");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_catalogue_listing_index_and_lineage_columns_are_present() {
    let db = support::TestDb::fresh().await;
    let definition: Option<String> = sqlx::query_scalar(
        "SELECT indexdef FROM pg_indexes
          WHERE schemaname = current_schema()
            AND tablename = 'prompt'
            AND indexname = 'prompt_tenant_key_version_idx'",
    )
    .fetch_optional(&db.super_pool)
    .await
    .expect("read the listing index");
    let definition = definition.expect("prompt_tenant_key_version_idx exists");
    assert!(
        definition.contains("(tenant_id, key, version DESC)"),
        "the listing index matches list_prompts_tx's ORDER BY: {definition}"
    );

    let columns: Vec<String> = sqlx::query_scalar(
        "SELECT column_name FROM information_schema.columns
          WHERE table_schema = current_schema()
            AND table_name = 'prompt'
            AND column_name IN ('superseded_by', 'deprecation_note')
          ORDER BY column_name",
    )
    .fetch_all(&db.super_pool)
    .await
    .expect("read lineage columns");
    assert_eq!(columns, vec!["deprecation_note", "superseded_by"]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_seeded_agent_recipe_carries_explicit_selectors_and_a_budget() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "prompt-seed-config").await;
    prompts_for_tenant(&db.super_pool, seeded.tenant)
        .await
        .expect("seed");

    let mut tx = begin_scoped(&db.runtime, tenant(&seeded))
        .await
        .expect("scope");
    let agent = get_prompt_tx(&mut tx, tenant(&seeded), "agent", 1)
        .await
        .expect("read")
        .expect("agent@1 exists");
    tx.commit().await.expect("commit");

    assert_eq!(agent.definition.budget_chars, Some(60_000));
    let knowledge = agent
        .definition
        .sections
        .iter()
        .find(|section| section.source == PromptSource::Knowledge)
        .expect("knowledge section");
    assert_eq!(knowledge.selector, json!({"top_k": 8}));
    conveyor_domain::prompt::KnowledgeSelector::parse(&knowledge.selector)
        .expect("the seeded knowledge selector parses");
    let memory = agent
        .definition
        .sections
        .iter()
        .find(|section| section.source == PromptSource::Memory)
        .expect("memory section");
    assert_eq!(
        memory.selector,
        json!({
            "kinds": [],
            "limit": 8,
            "include_digest": true,
            "include_steps": true,
            "step_limit": 8,
        })
    );
    MemorySelector::parse(&memory.selector).expect("the seeded memory selector parses");
    let system = agent
        .definition
        .sections
        .iter()
        .find(|section| section.source == PromptSource::System)
        .expect("system section");
    assert_eq!(system.selector, json!({}));
}
