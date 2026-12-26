//! CONTENT WP5 (conveyor#2945) — the versioned prompt/checklist pack and the fresh-agent roles.
//!
//! `@verify=contentwp5.1` `prompt_pack_and_fresh_roles`: the versioned prompt assets and checklist
//! pack under `seed/prompts/content-production/` install the eight fresh-agent roles through
//! `prompt_recipes.*` and `seed/role-agents.json`; each role declares purpose, input and output
//! schemas, a strict allowed-action list and refusal rules; the pack records a `checklist_version`
//! and deterministic findings carry the same version; deterministic failures are never overridden
//! by model prose, a critique quotes its finding text or screenshot region, and the rewrite loop
//! is at most three attempts on failing parts only.
//!
//! Run with `conveyor-actions --test content_roles`.

use crate::support;

use std::collections::BTreeSet;
use std::path::PathBuf;

use conveyor_actions::content::checks::CHECKLIST_VERSION;
use conveyor_actions::registry::registry;
use serde_json::{Value, json};

const TOKEN: &str = "dev:alice";

const PACK_DIR: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../seed/prompts/content-production"
);
const MANIFEST: &str = include_str!("../../../seed/prompts/content-production/manifest.json");
const CHECKLIST: &str = include_str!("../../../seed/prompts/content-production/checklist.json");
const ROLE_AGENTS: &str = include_str!("../../../seed/role-agents.json");
const CAPABILITIES: &str = include_str!("../../../seed/capability.json");
const MODEL_ALIASES: &str = include_str!("../../../seed/model-aliases.json");

const ROLE_KEYS: [&str; 8] = [
    "content_researcher",
    "grounding_auditor",
    "copy_editor",
    "visual_designer",
    "benchmark_records",
    "writer",
    "visual_qa",
    "verifier",
];

fn parse(text: &str, name: &str) -> Value {
    serde_json::from_str(text).unwrap_or_else(|error| panic!("{name} parses: {error}"))
}

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn prompt_text(prompt_file: &str) -> String {
    let path = PathBuf::from(PACK_DIR).join(prompt_file);
    std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("read {}: {error}", path.display()))
}

// @verify=contentwp5.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn prompt_pack_and_fresh_roles() {
    let manifest = parse(MANIFEST, "seed/prompts/content-production/manifest.json");
    let checklist = parse(CHECKLIST, "seed/prompts/content-production/checklist.json");
    let role_agents = parse(ROLE_AGENTS, "seed/role-agents.json");
    let capabilities = parse(CAPABILITIES, "seed/capability.json");
    let model_aliases = parse(MODEL_ALIASES, "seed/model-aliases.json");

    // The pack is versioned and pinned by the checklist version the deterministic checks emit.
    assert_eq!(manifest["schema"], json!("content.prompt_pack/1"));
    assert_eq!(manifest["version"], json!(1));
    assert_eq!(
        manifest["checklist_version"],
        json!(CHECKLIST_VERSION),
        "the pack pins the content checklist version"
    );
    assert_eq!(
        checklist["checklist_version"],
        json!(CHECKLIST_VERSION),
        "the checklist pack pins the same checklist version"
    );
    assert_eq!(checklist["deterministic"], json!(true));
    let must_carry: Vec<&str> = checklist["findings_must_carry"]
        .as_array()
        .expect("findings_must_carry")
        .iter()
        .map(|value| value.as_str().expect("string"))
        .collect();
    for key in ["rule", "block_id", "severity", "checklist_version"] {
        assert!(
            must_carry.contains(&key),
            "every deterministic finding carries {key}: {must_carry:?}"
        );
    }
    for rule in checklist["rules"].as_array().expect("checklist rules") {
        assert!(
            rule["id"].as_str().is_some_and(|value| !value.is_empty()),
            "rule has an id: {rule}"
        );
        assert!(
            rule["check"]
                .as_str()
                .is_some_and(|value| !value.is_empty()),
            "rule names its check: {rule}"
        );
        let severity = rule["severity"].as_str().unwrap_or_default();
        assert!(
            matches!(severity, "error" | "warning"),
            "rule severity is error or warning: {rule}"
        );
        assert_eq!(
            rule["blocks"].as_bool(),
            Some(severity == "error"),
            "error findings block and warnings do not: {rule}"
        );
    }

    // The protocol pins deterministic gating, quoted critique and the bounded rewrite loop.
    let protocol = &manifest["protocol"];
    assert_eq!(protocol["deterministic_failures_block"], json!(true));
    assert_eq!(
        protocol["model_prose_never_overrides_deterministic_findings"],
        json!(true)
    );
    let quotes: Vec<&str> = protocol["critique_must_quote"]
        .as_array()
        .expect("critique_must_quote")
        .iter()
        .map(|value| value.as_str().expect("string"))
        .collect();
    assert!(quotes.contains(&"finding_text"), "{quotes:?}");
    assert!(quotes.contains(&"screenshot_region"), "{quotes:?}");
    let rewrite = &protocol["rewrite_loop"];
    assert_eq!(
        rewrite["max_attempts"],
        json!(3),
        "the rewrite loop runs at most three attempts"
    );
    assert_eq!(rewrite["scope"], json!("failing_parts_only"));
    assert_eq!(rewrite["re_render"], json!(true));
    assert_eq!(rewrite["re_check"], json!(true));
    assert_eq!(protocol["builder_certifier_distinct"], json!(true));
    assert_eq!(protocol["no_self_approval"], json!(true));
    assert_eq!(protocol["no_auto_merge"], json!(true));
    assert_eq!(protocol["no_auto_send"], json!(true));

    let action_registry = registry();
    let capability_codes: BTreeSet<String> = capabilities["capabilities"]
        .as_array()
        .expect("capabilities")
        .iter()
        .filter_map(|capability| capability["code"].as_str().map(str::to_owned))
        .collect();
    let served_models: BTreeSet<String> = model_aliases["served"]
        .as_array()
        .expect("served aliases")
        .iter()
        .filter_map(|alias| alias.as_str().map(str::to_owned))
        .collect();

    let roles = manifest["roles"].as_array().expect("manifest roles");
    let manifest_keys: BTreeSet<String> = roles
        .iter()
        .map(|role| role["key"].as_str().expect("role key").to_owned())
        .collect();
    let expected_keys: BTreeSet<String> = ROLE_KEYS.iter().map(|key| (*key).to_owned()).collect();
    assert_eq!(
        manifest_keys, expected_keys,
        "the pack declares the eight fresh-agent roles"
    );

    let declared_agents = role_agents["agents"]
        .as_array()
        .expect("role-agents agents");
    for key in ROLE_KEYS {
        let role = roles
            .iter()
            .find(|role| role["key"] == json!(key))
            .unwrap_or_else(|| panic!("manifest role {key}"));
        for field in ["purpose", "input_schema", "output_schema"] {
            assert!(
                role[field]
                    .as_str()
                    .is_some_and(|value| !value.trim().is_empty()),
                "{key} declares {field}: {role}"
            );
        }
        let allowed: Vec<&str> = role["allowed_actions"]
            .as_array()
            .unwrap_or_else(|| panic!("{key} allowed_actions is an array"))
            .iter()
            .map(|action| action.as_str().expect("action name"))
            .collect();
        assert!(
            !allowed.is_empty(),
            "{key} declares a strict allowed-action list"
        );
        for action in &allowed {
            assert!(
                action_registry.get(action).is_some(),
                "{key} allowed action {action} is a registered action"
            );
        }
        let refusals = role["refusal_rules"]
            .as_array()
            .unwrap_or_else(|| panic!("{key} refusal_rules is an array"));
        assert!(!refusals.is_empty(), "{key} declares refusal rules");

        // The prompt file is versioned beside the manifest and carries the protocol lines.
        let prompt_file = role["prompt_file"]
            .as_str()
            .unwrap_or_else(|| panic!("{key} prompt_file"));
        let prompt = prompt_text(prompt_file);
        assert!(!prompt.trim().is_empty(), "{key} prompt is not empty");
        let lower = prompt.to_lowercase();
        assert!(
            lower.contains("deterministic"),
            "{key} prompt states the deterministic gate"
        );
        assert!(
            lower.contains("never override")
                || lower.contains("never overridden")
                || lower.contains("always blocks")
                || lower.contains("never overrides"),
            "{key} prompt states model prose never overrides a deterministic finding"
        );
        assert_eq!(
            role["prompt_recipe"],
            json!(format!("{key}@1")),
            "{key} prompt recipe pin"
        );

        // The role agent in seed/role-agents.json installs the role text and the recipe pin.
        let role_text = role_agents["role_text"][key]
            .as_str()
            .unwrap_or_else(|| panic!("role_text for {key} is declared"));
        assert!(
            !role_text.trim().is_empty(),
            "role_text for {key} is not empty"
        );
        let agent = declared_agents
            .iter()
            .find(|agent| agent["key"] == json!(key))
            .unwrap_or_else(|| panic!("agents[] declares {key}"));
        let capability = agent["capability"]
            .as_str()
            .unwrap_or_else(|| panic!("{key} names a capability"));
        assert!(
            capability_codes.contains(capability),
            "{key} capability {capability} exists in seed/capability.json"
        );
        let model = agent["model_ref"]
            .as_str()
            .unwrap_or_else(|| panic!("{key} names a model_ref"));
        assert!(
            served_models.contains(model),
            "{key} model_ref {model} is a served alias"
        );
        assert_eq!(
            agent["prompt_ref"],
            json!(format!("{key}@1")),
            "{key} agent prompt_ref names its versioned prompt recipe"
        );
        let agent_allowed: BTreeSet<&str> = agent["allowed_actions"]
            .as_array()
            .unwrap_or_else(|| panic!("{key} agent allowed_actions"))
            .iter()
            .map(|action| action.as_str().expect("action name"))
            .collect();
        for action in &allowed {
            assert!(
                agent_allowed.contains(action),
                "{key} agent allowed_actions stays within the role declaration ({action})"
            );
        }
        assert!(
            !agent_allowed.contains("tools.call"),
            "{key} role declares no tools.call grant"
        );
    }

    // Critique roles quote their finding text or screenshot region and loop at most three times.
    for key in ["copy_editor", "writer", "visual_qa", "verifier"] {
        let role = roles
            .iter()
            .find(|role| role["key"] == json!(key))
            .expect("role");
        let prompt = prompt_text(role["prompt_file"].as_str().expect("prompt_file")).to_lowercase();
        assert!(
            prompt.contains("quote")
                && (prompt.contains("screenshot") || prompt.contains("finding text")),
            "{key} prompt requires a quoted finding text or screenshot region"
        );
        assert!(
            prompt.contains("three") || prompt.contains("3"),
            "{key} prompt states the at-most-three-attempt rewrite loop"
        );
    }

    // Separation of duties is enforced by the strict allowed-action lists.
    let allowed_for = |key: &str| -> BTreeSet<String> {
        roles
            .iter()
            .find(|role| role["key"] == json!(key))
            .expect("role")["allowed_actions"]
            .as_array()
            .expect("allowed_actions")
            .iter()
            .map(|action| action.as_str().expect("action name").to_owned())
            .collect()
    };
    let writer_actions = allowed_for("writer");
    for forbidden in [
        "approvals.decide",
        "approvals.request",
        "content.page_open_pr",
        "content.page_merge",
        "content.newsletter_send",
    ] {
        assert!(
            !writer_actions.contains(forbidden),
            "the writer never calls {forbidden}"
        );
    }
    let verifier_actions = allowed_for("verifier");
    for forbidden in [
        "documents.compose",
        "documents.update",
        "content.page_merge",
        "content.page_open_pr",
        "content.newsletter_send",
    ] {
        assert!(
            !verifier_actions.contains(forbidden),
            "the verifier never calls {forbidden}"
        );
    }
    let visual_qa_actions = allowed_for("visual_qa");
    for forbidden in [
        "documents.compose",
        "documents.update",
        "approvals.request",
        "content.page_open_pr",
    ] {
        assert!(
            !visual_qa_actions.contains(forbidden),
            "visual QA never calls {forbidden}"
        );
    }

    // Install each role prompt through prompt_recipes.create + activate, proving the pack's
    // recipe pins resolve to active tenant prompts.
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    for key in ROLE_KEYS {
        let role = roles
            .iter()
            .find(|role| role["key"] == json!(key))
            .expect("role");
        let prompt = prompt_text(role["prompt_file"].as_str().expect("prompt_file"));
        let title = role["title"].as_str().unwrap_or(key);
        let (status, created) = running
            .invoke(
                "prompt_recipes.create",
                TOKEN,
                json!({
                    "key": key,
                    "title": title,
                    "sections": [{
                        "position": 1,
                        "source_kind": "system",
                        "required": true,
                        "template": prompt
                    }]
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "prompt_recipes.create {key}: {created}");
        assert_eq!(output(&created)["version"], json!(1));
        assert_eq!(output(&created)["status"], json!("draft"));
        let (status, activated) = running
            .invoke(
                "prompt_recipes.activate",
                TOKEN,
                json!({"key": key, "version": 1}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "prompt_recipes.activate {key}: {activated}");
        assert_eq!(output(&activated)["status"], json!("active"));
        let (status, got) = running
            .invoke(
                "prompt_recipes.get",
                TOKEN,
                json!({"key": key}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "prompt_recipes.get {key}: {got}");
        assert_eq!(output(&got)["status"], json!("active"));
        assert_eq!(output(&got)["version"], json!(1));
        assert_eq!(
            output(&got)["sections"][0]["template"],
            json!(prompt),
            "{key} active prompt carries the pack text"
        );
    }

    // A deterministic finding carries the same pinned checklist_version.
    let (status, checked) = running
        .invoke(
            "content.copy_check",
            TOKEN,
            json!({"content_plan": {
                "schema": "content.rendered_plan/1",
                "title": "Unsafe draft",
                "blocks": [
                    {"id": "api", "kind": "prose", "body": "Call /api/actions/list for details."}
                ]
            }}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "content.copy_check: {checked}");
    let out = output(&checked);
    assert_eq!(
        out["ok"],
        json!(false),
        "a deterministic failure blocks: {out}"
    );
    assert_eq!(
        out["checklist_version"],
        json!(CHECKLIST_VERSION),
        "the check reports the pack checklist version"
    );
    let findings = out["findings"].as_array().expect("findings");
    assert!(!findings.is_empty());
    for finding in findings {
        assert_eq!(
            finding["checklist_version"],
            json!(CHECKLIST_VERSION),
            "finding carries the checklist version: {finding}"
        );
    }

    running.shutdown().await;
}
