//! conveyor#1464 measure-truth.1 — the prompt audit compiles the form the run executes, or
//! refuses typed.
//!
//! The audit is tenant-level and has no conversation. A recipe that renders conversation facts
//! therefore cannot be audited as executed; the compiler refuses with a typed reason instead of
//! auditing default-facts text. A literal recipe compiles identically on both paths.

#[path = "support/mod.rs"]
mod support;

use conveyor_actions::prompt::{PromptError, compile_for_audit, compile_for_copilot};
use conveyor_domain::prompt::PromptSource;
use conveyor_store::begin_scoped;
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
