//! Fact-bearing and draft prompt-recipe evaluation.
//!
//! A hillclimb candidate is a `draft` recipe version, so evaluation compiles active OR draft
//! versions (never retired) from explicitly supplied `prompt_facts` — knowledge hits come from the
//! eval case, never a network retrieval. `evals.create` accepts a draft pin as a candidate with
//! the same shape rules and still refuses a retired one.

use crate::support;

use conveyor_actions::prompt::{
    PromptError, compile_for_eval_with_manifest, prompt_facts_from_eval_input,
};
use conveyor_domain::prompt::{PromptFacts, PromptSource};
use conveyor_store::begin_scoped;
use conveyor_store::prompt::{NewPrompt, NewPromptSection, create_prompt_tx, retire_prompt_tx};
use serde_json::json;
use uuid::Uuid;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn compile_for_eval_with_manifest_compiles_a_fact_bearing_draft_recipe() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scoped tx");
    create_prompt_tx(
        &mut tx,
        seeded.tenant,
        &NewPrompt {
            key: "eval_candidate".to_owned(),
            title: "Eval candidate".to_owned(),
            budget_chars: Some(4_000),
            sections: vec![
                NewPromptSection {
                    position: 1,
                    source: PromptSource::System,
                    required: true,
                    template: "Answer from the supplied knowledge.".to_owned(),
                    selector: json!({}),
                    budget_chars: None,
                },
                NewPromptSection {
                    position: 2,
                    source: PromptSource::Knowledge,
                    required: true,
                    template: String::new(),
                    selector: json!({"top_k": 4}),
                    budget_chars: None,
                },
            ],
            prepare: json!({"knowledge_budget_chars": 2_000}),
        },
    )
    .await
    .expect("create the draft candidate recipe");
    tx.commit().await.expect("commit");

    let facts = prompt_facts_from_eval_input(&json!({
        "prompt_facts": {
            "capability": {
                "id": Uuid::nil().to_string(),
                "key": "analysis",
                "title": "Analysis",
                "agent_key": "resolver",
                "model_ref": "model-x",
                "intended_role": "reviewer",
                "allowed_actions": ["cards.get"],
                "max_iterations": 8,
                "timeout_secs": 300
            },
            "knowledge": {
                "packs": ["pack@1"],
                "hits": [{"id": "hit-1", "text": "the pinned passage"}]
            }
        }
    }));

    let compiled =
        compile_for_eval_with_manifest(&pg.runtime, seeded.tenant, "eval_candidate@1", facts)
            .await
            .expect("a draft fact-bearing recipe compiles for evaluation");
    assert_eq!(compiled.prompt.key, "eval_candidate");
    assert_eq!(compiled.prompt.version, "1");
    assert!(
        compiled
            .prompt
            .text
            .contains("## Instructions\nAnswer from the supplied knowledge.")
    );
    assert!(
        compiled
            .prompt
            .text
            .contains("## Knowledge\npacks: pack@1\n- hit-1: the pinned passage")
    );
    assert_eq!(compiled.manifest.policy["prompt_status"], "draft");
    assert_eq!(compiled.manifest.policy["prompt_ref"], "eval_candidate@1");
    let parts = compiled.manifest.budget["parts"]
        .as_array()
        .expect("manifest budget.parts is an array");
    assert!(
        parts.iter().any(|part| part["part"] == "knowledge"),
        "parts records the knowledge part: {parts:?}"
    );
    assert!(
        parts.iter().any(|part| part["part"] == "procedure"),
        "parts records the procedure part: {parts:?}"
    );
    let preparation = &compiled.manifest.budget["preparation"];
    assert!(
        preparation["policy"].is_object(),
        "preparation records the policy: {preparation}"
    );
    assert!(
        preparation["decisions"].is_array(),
        "preparation records the decisions: {preparation}"
    );
    assert!(
        preparation["over_budget"].is_array(),
        "preparation records over_budget: {preparation}"
    );

    // A retired version is still refused: only active or draft may be evaluated.
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scoped tx");
    retire_prompt_tx(&mut tx, seeded.tenant, "eval_candidate", 1)
        .await
        .expect("retire the candidate");
    tx.commit().await.expect("commit");
    let refused = compile_for_eval_with_manifest(
        &pg.runtime,
        seeded.tenant,
        "eval_candidate@1",
        PromptFacts::default(),
    )
    .await
    .expect_err("a retired recipe is refused");
    assert!(
        matches!(
            &refused,
            PromptError::Retired { status, .. } if status == "retired"
        ),
        "retired carries PromptError::Retired with the status: {refused:?}"
    );
}

#[test]
fn prompt_facts_from_eval_input_parses_supplied_fields_and_defaults() {
    let input = json!({
        "prompt_facts": {
            "process": {
                "key": "review",
                "title": "Review",
                "description": "Review a change",
                "version": 2,
                "steps": [{"position": 1, "action": "cards.get", "gate": "human"}]
            },
            "step": {
                "position": 1,
                "attempt": 2,
                "action": "cards.get",
                "action_text": "do the thing",
                "input": {"id": "c1"},
                "outputs": ["out"],
                "gate": "human",
                "on_result": "fail",
                "node_id": "n1"
            },
            "capability": {
                "id": "00000000-0000-0000-0000-000000000007",
                "key": "analysis",
                "title": "Analysis",
                "agent_key": "resolver",
                "model_ref": "model-x",
                "intended_role": "reviewer",
                "allowed_actions": ["cards.get"],
                "max_iterations": 8,
                "timeout_secs": 300
            },
            "project": {"key": "site", "title": "Website", "description": "desc"},
            "card": {
                "id": "0195",
                "name": "Fix the header",
                "description": "card description",
                "list_name": "In progress"
            },
            "knowledge": {
                "packs": ["pack@1"],
                "hits": [{"id": "hit-1", "text": "the passage"}]
            },
            "prior_steps": [
                {"id": "1.1", "action": "cards.get", "status": "succeeded", "body": "ok"}
            ],
            "memory": [{"id": "ignored", "body": "eval JSON memories are unsupported"}]
        }
    });
    let facts = prompt_facts_from_eval_input(&input);
    let process = facts.process.as_ref().expect("process");
    assert_eq!(process.key, "review");
    assert_eq!(process.version, 2);
    assert_eq!(
        process.steps,
        vec![(1, "cards.get".to_owned(), Some("human".to_owned()))]
    );
    let step = facts.step.as_ref().expect("step");
    assert_eq!(step.position, 1);
    assert_eq!(step.attempt, 2);
    assert_eq!(step.action, "cards.get");
    assert_eq!(step.action_text.as_deref(), Some("do the thing"));
    assert_eq!(step.input, Some(json!({"id": "c1"})));
    assert_eq!(step.outputs, vec!["out".to_owned()]);
    assert_eq!(step.gate.as_deref(), Some("human"));
    assert_eq!(step.on_result.as_deref(), Some("fail"));
    assert_eq!(step.node_id.as_deref(), Some("n1"));
    let capability = facts.capability.as_ref().expect("capability");
    assert_eq!(capability.id, Uuid::from_u128(7));
    assert_eq!(capability.model_ref, "model-x");
    assert_eq!(capability.allowed_actions, vec!["cards.get".to_owned()]);
    assert_eq!(capability.max_iterations, 8);
    assert_eq!(capability.timeout_secs, 300);
    assert_eq!(facts.project.as_ref().map(|p| p.key.as_str()), Some("site"));
    let card = facts.card.as_ref().expect("card");
    assert_eq!(card.id, "0195");
    assert_eq!(card.list_name.as_deref(), Some("In progress"));
    assert_eq!(facts.knowledge.packs, vec!["pack@1".to_owned()]);
    assert_eq!(facts.knowledge.hits.len(), 1);
    assert_eq!(facts.knowledge.hits[0].id, "hit-1");
    assert_eq!(facts.knowledge.hits[0].text, "the passage");
    assert_eq!(facts.prior_steps.len(), 1);
    assert_eq!(facts.prior_steps[0].id, "1.1");
    assert_eq!(facts.prior_steps[0].body, "ok");
    assert!(
        facts.memory.is_empty(),
        "eval JSON memory rows are deliberately unsupported"
    );

    // `context.prompt_facts` is read too.
    let nested = json!({
        "context": {"prompt_facts": {"project": {"key": "p", "title": "P", "description": ""}}}
    });
    let nested_facts = prompt_facts_from_eval_input(&nested);
    assert_eq!(
        nested_facts.project.as_ref().map(|p| p.key.as_str()),
        Some("p")
    );

    // Missing, unknown or wrong-typed members become None/empty defaults, never a panic.
    let empty = prompt_facts_from_eval_input(&json!({}));
    assert_eq!(empty, PromptFacts::default());
    let weird = prompt_facts_from_eval_input(&json!({
        "prompt_facts": {"process": "not-an-object", "unknown": 1, "knowledge": []}
    }));
    assert_eq!(weird.process, None);
    assert_eq!(
        weird.knowledge,
        conveyor_domain::prompt::KnowledgeFacts::default()
    );
}

/// @verify=PMP.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn evals_create_accepts_a_draft_prompt_ref_and_refuses_a_retired_one() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let prompt_id: Uuid = sqlx::query_scalar(
        "INSERT INTO prompt (tenant_id, key, version, status, title)
         VALUES ($1, 'candidate_recipe', 1, 'draft', 'Candidate recipe')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert a draft candidate recipe");
    sqlx::query(
        "INSERT INTO prompt_section
             (tenant_id, prompt_id, position, source_kind, required, template, selector)
         VALUES ($1, $2, 1, 'system', true, 'Answer briefly to the prompt.', '{}'::jsonb)",
    )
    .bind(seeded.tenant_id)
    .bind(prompt_id)
    .execute(&pg.super_pool)
    .await
    .expect("insert the candidate section");

    let (status, body) = running
        .invoke(
            "evals.create",
            "dev:alice",
            json!({
                "name": "draft prompt candidate",
                "subject_kind": "prompt",
                "entry_action": "completions.create",
                "prompt_ref": "candidate_recipe@1",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "a draft candidate pin is accepted: {body}");
    assert_eq!(body["output"]["prompt_ref"], "candidate_recipe@1", "{body}");

    sqlx::query("UPDATE prompt SET status = 'retired' WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(prompt_id)
        .execute(&pg.super_pool)
        .await
        .expect("retire the candidate");
    let (status, body) = running
        .invoke(
            "evals.create",
            "dev:alice",
            json!({
                "name": "retired prompt candidate",
                "subject_kind": "prompt",
                "entry_action": "completions.create",
                "prompt_ref": "candidate_recipe@1",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "a retired pin is refused: {body}");
    let errors: Vec<(&str, &str)> = body["errors"]
        .as_array()
        .map(|rows| {
            rows.iter()
                .map(|error| {
                    (
                        error["field"].as_str().unwrap_or_default(),
                        error["code"].as_str().unwrap_or_default(),
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    assert!(
        errors
            .iter()
            .any(|(field, code)| *field == "prompt_ref" && *code == "prompt_not_active"),
        "retired is refused on prompt_ref with prompt_not_active: {errors:?} in {body}"
    );

    running.shutdown().await;
}

/// A case input that only carries the prompt request (no `prompt_facts`) leaves the fact-bearing
/// refusal typed, keeping the existing eval runner contract.
#[test]
fn an_input_without_prompt_facts_is_the_default_facts() {
    let input = json!({"messages": [{"role": "user", "content": "classify"}]});
    assert_eq!(prompt_facts_from_eval_input(&input), PromptFacts::default());
}
