//! conveyor#1464 measure-truth.2 — the scan item carries the resolved recipe identity.
//!
//! `copilot:SYSTEM_PROMPT` alone names a surface, not the text that ran. The item now carries
//! `key@version` plus the compiled sha, the same identity the inference ledger records.

use crate::support;

use conveyor_actions::prompt::compile_for_audit;
use conveyor_actions::prompt_audit::scan;
use conveyor_domain::prompt::PromptSource;
use conveyor_domain::prompt_audit::{Confidence, FindingIdentity};
use conveyor_store::begin_scoped;
use conveyor_store::prompt::{NewPrompt, NewPromptSection, create_prompt_tx};
use conveyor_store::prompt_audit::{
    NewPromptAudit, insert_audit_tx, insert_finding_with_identity_tx,
};
use serde_json::json;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_scan_names_the_resolved_prompt_identity() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let compiled = compile_for_audit(&pg.runtime, seeded.tenant, "copilot_system@1")
        .await
        .expect("the seeded literal recipe compiles");
    assert_eq!(compiled.sha256.len(), 64, "a SHA-256, not a body");

    let identity = format!(
        "{}@{} sha256:{}",
        compiled.key, compiled.version, compiled.sha256
    );
    let items = scan::copilot_items(&compiled.text, &identity);
    assert_eq!(items.len(), 1, "one copilot surface item");
    assert_eq!(items[0].location, "copilot:SYSTEM_PROMPT");
    assert_eq!(items[0].text, compiled.text);
    assert_eq!(
        items[0].identity.as_deref(),
        Some(identity.as_str()),
        "the item names the resolved recipe and the compiled sha"
    );
}

/// Unit 1 — a recipe finding names `(prompt_key, prompt_version, section_position,
/// section_sha256)`, with the sha computed by the server from the section template.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_recipe_finding_persists_the_sections_server_computed_identity() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let template = "Think step by step and answer.";
    let expected_sha = conveyor_actions::spec::sha256_hex(template.as_bytes());

    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let record = create_prompt_tx(
        &mut tx,
        seeded.tenant,
        &NewPrompt {
            key: "identity_recipe".to_owned(),
            title: "Identity recipe".to_owned(),
            budget_chars: None,
            sections: vec![NewPromptSection {
                position: 1,
                source: PromptSource::System,
                required: true,
                template: template.to_owned(),
                selector: json!({}),
                budget_chars: None,
            }],
            prepare: json!({}),
        },
    )
    .await
    .expect("create the recipe");

    let items = scan::recipe_items(&record);
    assert_eq!(items.len(), 1, "one system section is a scan item");
    assert_eq!(items[0].location, "recipe:identity_recipe@1#1");
    assert_eq!(items[0].text, template);
    let identity_text = items[0].identity.as_deref().expect("section identity");
    assert_eq!(
        identity_text,
        format!("identity_recipe@1 sha256:{expected_sha}")
    );

    let findings = scan::query_items(&items);
    assert_eq!(
        findings.len(),
        1,
        "the incantation is a deterministic finding"
    );
    let identity = FindingIdentity {
        prompt_key: "identity_recipe".to_owned(),
        prompt_version: 1,
        section_position: 1,
        section_sha256: expected_sha.clone(),
    };
    let audit_id = insert_audit_tx(
        &mut tx,
        seeded.tenant,
        &NewPromptAudit {
            scope: json!({
                "surfaces": ["recipe"],
                "process_ids": [],
                "prompt_refs": ["identity_recipe@1"],
            }),
            target_model: "audit-model".to_owned(),
            prompt_ref: conveyor_store::prompt_audit::PROMPT_REF_V1.to_owned(),
            requested_by: None,
        },
    )
    .await
    .expect("audit row");
    insert_finding_with_identity_tx(
        &mut tx,
        seeded.tenant,
        audit_id,
        &findings[0],
        Some(&identity),
    )
    .await
    .expect("insert the recipe finding");
    tx.commit().await.expect("commit");

    let row: (
        String,
        Option<String>,
        Option<i32>,
        Option<i32>,
        Option<String>,
    ) = sqlx::query_as(
        "SELECT location, prompt_key, prompt_version, section_position, section_sha256
           FROM prompt_audit_finding
          WHERE tenant_id = $1 AND audit_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(audit_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the persisted finding");
    assert_eq!(row.0, "recipe:identity_recipe@1#1");
    assert_eq!(row.1.as_deref(), Some("identity_recipe"));
    assert_eq!(row.2, Some(1));
    assert_eq!(row.3, Some(1));
    assert_eq!(
        row.4.as_deref(),
        Some(expected_sha.as_str()),
        "the section sha is the server's sha256 of the template"
    );
}

/// @verify=PMP.5
///
/// The deterministic recipe audit inventories every section kind — a knowledge section and the
/// non-System procedure/context sections — under `recipe:<key>@<version>#<position>` with a
/// stable descriptor identity, and a selector above the selection cap is a medium finding.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn recipe_audit_inventories_parts_and_flags_a_large_selection_medium() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let record = create_prompt_tx(
        &mut tx,
        seeded.tenant,
        &NewPrompt {
            key: "pmp5_recipe".to_owned(),
            title: "PMP5 recipe".to_owned(),
            budget_chars: None,
            sections: vec![
                NewPromptSection {
                    position: 1,
                    source: PromptSource::System,
                    required: true,
                    template: "Answer from the selected knowledge.".to_owned(),
                    selector: json!({}),
                    budget_chars: None,
                },
                NewPromptSection {
                    position: 2,
                    source: PromptSource::Knowledge,
                    required: false,
                    template: String::new(),
                    selector: json!({"top_k": 32}),
                    budget_chars: None,
                },
                NewPromptSection {
                    position: 3,
                    source: PromptSource::Process,
                    required: false,
                    template: String::new(),
                    selector: json!({}),
                    budget_chars: Some(400),
                },
                NewPromptSection {
                    position: 4,
                    source: PromptSource::Memory,
                    required: false,
                    template: String::new(),
                    selector: json!({"limit": 20, "step_limit": 4}),
                    budget_chars: None,
                },
            ],
            prepare: json!({}),
        },
    )
    .await
    .expect("create the recipe");
    tx.commit().await.expect("commit");

    let items = scan::recipe_items(&record);
    let locations: Vec<&str> = items.iter().map(|item| item.location.as_str()).collect();
    assert_eq!(
        locations,
        [
            "recipe:pmp5_recipe@1#1",
            "recipe:pmp5_recipe@1#2",
            "recipe:pmp5_recipe@1#3",
            "recipe:pmp5_recipe@1#4"
        ],
        "every knowledge, procedure and context section is inventoried: {items:?}"
    );
    assert!(!items[0].descriptor, "the System section is literal text");
    for item in items.iter().skip(1) {
        assert!(
            item.descriptor,
            "non-System sections are descriptors: {item:?}"
        );
        let descriptor: serde_json::Value =
            serde_json::from_str(&item.text).expect("descriptor JSON");
        assert!(descriptor.get("source_kind").is_some(), "{descriptor}");
        let sha = conveyor_actions::spec::sha256_hex(item.text.as_bytes());
        assert_eq!(
            item.identity.as_deref(),
            Some(format!("pmp5_recipe@1 sha256:{sha}").as_str())
        );
    }
    let again = scan::recipe_items(&record);
    assert_eq!(again, items, "the inventory is deterministic");

    let findings = scan::query_items(&items);
    let large: Vec<_> = findings
        .iter()
        .filter(|finding| {
            finding
                .evidence
                .contains("large selection may exceed prompt budget")
        })
        .collect();
    assert!(!large.is_empty(), "{findings:?}");
    assert!(
        large
            .iter()
            .all(|finding| finding.confidence == Confidence::Medium),
        "a large selector is a medium, non-blocking signal: {large:?}"
    );
    assert!(
        large
            .iter()
            .any(|finding| finding.location == "recipe:pmp5_recipe@1#2"),
        "{large:?}"
    );
}
