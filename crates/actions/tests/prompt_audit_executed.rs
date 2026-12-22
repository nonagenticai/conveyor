//! conveyor#1464 measure-truth.1 — the prompt audit compiles the form the run executes, or
//! refuses typed.
//!
//! The audit is tenant-level and has no conversation. A recipe that renders conversation facts
//! therefore cannot be audited as executed; the compiler refuses with a typed reason instead of
//! auditing default-facts text. A literal recipe compiles identically on both paths.

use crate::support;

use conveyor_actions::prompt::{
    PromptError, compile_for_audit, compile_for_audit_with_manifest, compile_for_copilot,
    compile_for_copilot_with_manifest,
};
use conveyor_domain::prompt::PromptSource;
use conveyor_store::begin_scoped;
use serde_json::json;
use uuid::Uuid;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_fact_bearing_recipe_is_audited_as_executed() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    // A tenant recipe with a project-card section: the copilot would render the conversation's
    // project, and the audit has no conversation to supply it.
    let prompt_id: Uuid = sqlx::query_scalar(
        "INSERT INTO prompt (tenant_id, key, version, status, title)
         VALUES ($1, 'audited_facts', 1, 'active', 'Audited facts') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert prompt");
    for (position, source, required, template) in [
        (1_i32, "system", true, "You are a careful assistant."),
        (2, "project_card", false, ""),
    ] {
        sqlx::query(
            "INSERT INTO prompt_section (tenant_id, prompt_id, position, source_kind, required, template)
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(seeded.tenant_id)
        .bind(prompt_id)
        .bind(position)
        .bind(source)
        .bind(required)
        .bind(template)
        .execute(&pg.super_pool)
        .await
        .expect("insert section");
    }

    match compile_for_audit(&pg.runtime, seeded.tenant, "audited_facts@1")
        .await
        .expect_err("a fact-bearing recipe cannot be audited without a conversation")
    {
        PromptError::AuditNeedsRunFacts { reference, kind } => {
            assert_eq!(reference, "audited_facts@1");
            assert_eq!(kind, PromptSource::ProjectCard);
        }
        other => panic!("expected AuditNeedsRunFacts, got {other:?}"),
    }

    // A literal recipe compiles on both paths: the audit's text is the executed text.
    let conversation: Uuid = {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope");
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO conversation (tenant_id, user_id, project_id)
             VALUES ($1, $2, NULL) RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(seeded.user_id)
        .fetch_one(&mut *tx)
        .await
        .expect("conversation");
        tx.commit().await.expect("commit");
        id
    };
    let audited = compile_for_audit(&pg.runtime, seeded.tenant, "copilot_system@1")
        .await
        .expect("a literal recipe compiles");
    let executed =
        compile_for_copilot(&pg.runtime, seeded.tenant, conversation, "copilot_system@1")
            .await
            .expect("the copilot compiles the same recipe");
    assert_eq!(
        audited.text, executed.text,
        "the audit reads the text the copilot executes"
    );
    assert_eq!(audited.sha256, executed.sha256);
}

/// The audit and copilot callers compile through the one compiler and return the closed
/// manifest vocabulary (SPEC_V2 §7.7) deterministically; a fact-bearing recipe still refuses
/// before returning a manifest.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_audit_and_copilot_compilers_return_a_deterministic_closed_manifest() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let audit = compile_for_audit_with_manifest(&pg.runtime, seeded.tenant, "prompt_audit@1")
        .await
        .expect("the literal audit recipe compiles with a manifest");
    let plain = compile_for_audit(&pg.runtime, seeded.tenant, "prompt_audit@1")
        .await
        .expect("the plain audit compile");
    assert_eq!(audit.prompt.text, plain.text);
    assert_eq!(audit.prompt.sha256, plain.sha256);
    assert!(audit.manifest.reconstructable);
    assert_eq!(audit.manifest.missing, Vec::<String>::new());
    assert_eq!(audit.manifest.eligible_sources, json!([]));
    assert_eq!(audit.manifest.eligible_memory, json!([]));
    assert_eq!(audit.manifest.entries, json!([]));
    for (key, value) in [
        ("prompt_key", "prompt_audit"),
        ("prompt_ref", "prompt_audit@1"),
        ("prompt_version", "1"),
        ("prompt_status", "active"),
    ] {
        assert_eq!(
            audit.manifest.policy[key], value,
            "closed policy key {key} is recorded: {}",
            audit.manifest.policy
        );
    }
    let budget = &audit.manifest.budget;
    for key in [
        "prompt_budget_chars",
        "sections",
        "memory_limit",
        "memory_step_limit",
        "memory_steps_selected",
        "knowledge_top_k",
        "knowledge_query_truncated",
        "rendered_chars",
        "blocks",
        "cache_hostile",
    ] {
        assert!(
            budget.get(key).is_some(),
            "closed budget key {key} is missing from {budget}"
        );
    }
    assert!(budget["memory_limit"].is_null(), "{budget}");
    assert!(budget["memory_step_limit"].is_null(), "{budget}");
    assert_eq!(budget["memory_steps_selected"], 0, "{budget}");
    assert_eq!(
        budget["rendered_chars"],
        audit.prompt.text.chars().count(),
        "rendered_chars is the compiled text length: {budget}"
    );
    let again = compile_for_audit_with_manifest(&pg.runtime, seeded.tenant, "prompt_audit@1")
        .await
        .expect("deterministic recompile");
    assert_eq!(again.prompt.sha256, audit.prompt.sha256);
    assert_eq!(again.manifest.budget["blocks"], budget["blocks"]);
    assert_eq!(again.manifest.policy, audit.manifest.policy);

    // Copilot (seat-less) compiles through the same tail and returns its manifest.
    let conversation: Uuid = {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope");
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO conversation (tenant_id, user_id, project_id)
             VALUES ($1, $2, NULL) RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(seeded.user_id)
        .fetch_one(&mut *tx)
        .await
        .expect("conversation");
        tx.commit().await.expect("commit");
        id
    };
    let copilot = compile_for_copilot_with_manifest(
        &pg.runtime,
        seeded.tenant,
        conversation,
        "copilot_system@1",
    )
    .await
    .expect("the copilot compiles with a manifest");
    let copilot_plain =
        compile_for_copilot(&pg.runtime, seeded.tenant, conversation, "copilot_system@1")
            .await
            .expect("the plain copilot compile");
    assert_eq!(copilot.prompt.text, copilot_plain.text);
    assert_eq!(copilot.prompt.sha256, copilot_plain.sha256);
    assert_eq!(copilot.manifest.policy["prompt_ref"], "copilot_system@1");
    assert_eq!(copilot.manifest.policy["prompt_key"], "copilot_system");
    assert!(copilot.manifest.reconstructable);
    for key in [
        "prompt_budget_chars",
        "memory_steps_selected",
        "rendered_chars",
        "blocks",
        "cache_hostile",
    ] {
        assert!(
            copilot.manifest.budget.get(key).is_some(),
            "copilot manifest budget lacks {key}: {}",
            copilot.manifest.budget
        );
    }

    // A fact-bearing recipe refuses with the typed error and yields no manifest.
    let prompt_id: Uuid = sqlx::query_scalar(
        "INSERT INTO prompt (tenant_id, key, version, status, title)
         VALUES ($1, 'audited_facts_manifest', 1, 'active', 'Audited facts manifest') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert prompt");
    for (position, source, required, template) in [
        (1_i32, "system", true, "You are a careful assistant."),
        (2, "project_card", false, ""),
    ] {
        sqlx::query(
            "INSERT INTO prompt_section (tenant_id, prompt_id, position, source_kind, required, template)
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(seeded.tenant_id)
        .bind(prompt_id)
        .bind(position)
        .bind(source)
        .bind(required)
        .bind(template)
        .execute(&pg.super_pool)
        .await
        .expect("insert section");
    }
    match compile_for_audit_with_manifest(&pg.runtime, seeded.tenant, "audited_facts_manifest@1")
        .await
    {
        Err(PromptError::AuditNeedsRunFacts { reference, .. }) => {
            assert_eq!(reference, "audited_facts_manifest@1");
        }
        other => panic!("expected AuditNeedsRunFacts with no manifest, got {other:?}"),
    }
}
// @verify=PMF.3
