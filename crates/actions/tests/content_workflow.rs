//! CONTENT WP5 (conveyor#2945) — the seeded `content_publication` card type and the
//! `content.publication` workflow.
//!
//! `@verify=contentwp5.2` `card_type_and_workflow_seeded`: `seed/catalogue.json` carries
//! `content_publication`, `seed/processes/types/content_publication.yaml` defines the READY,
//! DOING, QA and DONE SOPs and a process agent with strict allowed actions, and
//! `seed/processes/workflows/catalogue.yaml` carries `content.publication` using foreach fan-out,
//! condition and gate nodes and a bounded loop at loopMaximum 3.
//! `@verify=contentwp5.3` `bounded_loop_deterministic_block`: a fixture content brief runs through
//! the existing workflow engine's brief, evidence, figures, checks, QA, critique and delivery
//! stages; a deterministic check failure blocks, the fresh editor critique loops at most three
//! attempts on the failing parts only re-rendering and re-checking each attempt, builder and
//! certifier are distinct principals, and an executed run records every stage with no prose
//! override of a deterministic finding.
//!
//! Run with `conveyor-actions --test content_workflow`.

use std::collections::BTreeSet;

use conveyor_actions::registry::registry;
use conveyor_domain::process::ActionFacts;
use conveyor_store::process_seed;
use conveyor_workflow::{
    Definition, Engine, EngineError, Node, NodeKindTag, NodeOutcome, Predicate, PublishFacts,
    RunStatus, validate_publish,
};
use serde_json::{Value, json};

const CATALOGUE: &str = include_str!("../../../seed/catalogue.json");
const TYPE_YAML: &str = include_str!("../../../seed/processes/types/content_publication.yaml");
const WORKFLOWS_YAML: &str = include_str!("../../../seed/processes/workflows/catalogue.yaml");
const ROLE_AGENTS: &str = include_str!("../../../seed/role-agents.json");

const PROCESS_AGENT_ACTIONS: [&str; 7] = [
    "documents.compose",
    "documents.get",
    "documents.list",
    "cards.get",
    "cards.comment",
    "content.page_list",
    "content.page_get",
];

fn workflow_spec() -> (String, Value) {
    #[derive(serde::Deserialize)]
    struct Envelope {
        workflows: Vec<Spec>,
    }
    #[derive(serde::Deserialize)]
    struct Spec {
        key: String,
        title: String,
        definition: Value,
    }
    let envelope: Envelope =
        serde_saphyr::from_str(WORKFLOWS_YAML).expect("the workflow seed parses");
    let spec = envelope
        .workflows
        .into_iter()
        .find(|spec| spec.key == "content.publication")
        .expect("content.publication is seeded in the workflow catalogue");
    (spec.title, spec.definition)
}

fn definition() -> Definition {
    let (_, raw) = workflow_spec();
    Definition::decode(&serde_json::to_vec(&raw).expect("the definition serialises"))
        .expect("content.publication decodes")
}

fn publish_facts() -> (Vec<ActionFacts>, Vec<String>) {
    let actions: Vec<ActionFacts> = registry()
        .iter()
        .map(|spec| ActionFacts {
            name: spec.name.to_string(),
            idempotent: spec.idempotent,
        })
        .collect();
    let gates = vec!["human_approval".to_owned()];
    (actions, gates)
}

fn parse_json(text: &str, name: &str) -> Value {
    serde_json::from_str(text).unwrap_or_else(|error| panic!("{name} parses: {error}"))
}

// @verify=contentwp5.2
#[test]
fn card_type_and_workflow_seeded() {
    // 1. seed/catalogue.json carries the content_publication card type.
    let catalogue = parse_json(CATALOGUE, "seed/catalogue.json");
    let card_type = catalogue["card_types"]
        .as_array()
        .expect("card_types")
        .iter()
        .find(|card| card["code"] == json!("content_publication"))
        .expect("seed/catalogue.json carries content_publication");
    assert_eq!(card_type["label"], json!("Content publication"));
    let acceptance: Vec<&str> = card_type["definition"]["acceptance"]
        .as_array()
        .expect("definition.acceptance")
        .iter()
        .map(|value| value.as_str().expect("acceptance string"))
        .collect();
    for expected in [
        "READY: brief_within_card_scope",
        "READY: evidence_pinned",
        "DOING: figures_rendered",
        "DOING: deterministic_checks_pass",
        "QA: qa_report_passing",
        "QA: fresh_review_quoted",
        "QA: no_prose_override",
        "DONE: delivery_opened_no_merge",
        "DONE: builder_certifier_distinct",
    ] {
        assert!(
            acceptance.contains(&expected),
            "catalogue acceptance names {expected}: {acceptance:?}"
        );
    }
    let outputs: Vec<&str> = card_type["definition"]["outputs"]
        .as_array()
        .expect("definition.outputs")
        .iter()
        .map(|value| value.as_str().expect("output string"))
        .collect();
    for expected in [
        "page_plan_document_id",
        "qa_report_document_id",
        "delivery_document_id",
    ] {
        assert!(
            outputs.contains(&expected),
            "catalogue output names {expected}: {outputs:?}"
        );
    }

    // 2. seed/processes/types/content_publication.yaml defines READY, DOING, QA and DONE SOPs
    //    and a process agent with strict allowed actions.
    let type_file = process_seed::parse_type_file("types/content_publication.yaml", TYPE_YAML)
        .expect("content_publication.yaml parses and validates");
    assert_eq!(type_file.card_type, "content_publication");
    assert_eq!(type_file.capability, "design");
    let process_keys: Vec<&str> = type_file
        .processes
        .iter()
        .map(|process| process.key.as_str())
        .collect();
    assert_eq!(
        process_keys,
        vec![
            "content_publication.READY",
            "content_publication.DOING",
            "content_publication.QA",
            "content_publication.DONE",
        ],
        "the four list stages are defined"
    );
    let list_stages: Vec<&str> = type_file
        .processes
        .iter()
        .map(|process| process.list.as_deref().unwrap_or_default())
        .collect();
    assert_eq!(list_stages, vec!["ready", "doing", "qa", "done"]);
    let sops: BTreeSet<&str> = type_file.sops.iter().map(|sop| sop.key.as_str()).collect();
    for key in [
        "content_publication.ready",
        "content_publication.doing",
        "content_publication.qa",
        "content_publication.done",
        "content_publication.system",
    ] {
        assert!(sops.contains(key), "the SOP {key} is defined");
    }
    for sop in &type_file.sops {
        if sop.key == "content_publication.system" {
            continue;
        }
        assert!(!sop.title.trim().is_empty(), "{} has a title", sop.key);
        assert!(
            sop.definition_of_ready.is_object(),
            "{} has a definition_of_ready",
            sop.key
        );
        assert!(
            sop.definition_of_done.is_object(),
            "{} has a definition_of_done",
            sop.key
        );
        assert!(
            sop.acceptance_criteria
                .as_array()
                .is_some_and(|criteria| !criteria.is_empty()),
            "{} declares acceptance criteria",
            sop.key
        );
    }
    assert_eq!(
        type_file.agents.len(),
        1,
        "one process agent is declared for the card type"
    );
    let agent = &type_file.agents[0];
    assert_eq!(agent.key, "content_publication");
    assert_eq!(agent.role, "process_agent");
    assert_eq!(agent.model, "local-llm");
    let allowed: BTreeSet<&str> = agent.allowed_actions.iter().map(String::as_str).collect();
    let expected: BTreeSet<&str> = PROCESS_AGENT_ACTIONS.into_iter().collect();
    assert_eq!(
        allowed, expected,
        "the process agent allowed actions are strict"
    );
    let registry_actions = registry();
    for action in &allowed {
        assert!(
            registry_actions.get(action).is_some(),
            "process agent allowed action {action} is a registered action"
        );
    }
    for forbidden in [
        "content.page_open_pr",
        "content.page_merge",
        "content.newsletter_send",
        "approvals.decide",
        "cards.move",
    ] {
        assert!(
            !allowed.contains(forbidden),
            "the process agent never calls {forbidden}"
        );
    }
    let qa = type_file
        .processes
        .iter()
        .find(|process| process.key == "content_publication.QA")
        .expect("the QA process");
    assert!(
        qa.steps.iter().any(|step| {
            step.kind.as_deref() == Some("gate")
                && step.gate_kind.as_deref() == Some("human_approval")
        }),
        "the QA process parks on the human approval gate"
    );

    // 3. seed/processes/workflows/catalogue.yaml carries content.publication using foreach
    //    fan-out, condition and gate nodes and a bounded loop with loopMaximum 3.
    assert!(
        WORKFLOWS_YAML.contains("content.publication"),
        "the workflow catalogue carries content.publication"
    );
    assert!(
        WORKFLOWS_YAML.contains("foreach fan-out"),
        "the workflow records its foreach fan-out"
    );
    assert!(
        WORKFLOWS_YAML.contains("loopMaximum 3"),
        "the workflow records the bounded loop at loopMaximum 3"
    );
    let (title, _) = workflow_spec();
    assert!(!title.trim().is_empty(), "the workflow has a title");
    let definition = definition();
    let mut kinds: BTreeSet<&'static str> = BTreeSet::new();
    for node in &definition.nodes {
        kinds.insert(node.kind.as_str());
    }
    for expected in ["action", "condition", "loop", "gate"] {
        assert!(
            kinds.contains(expected),
            "content.publication uses a {expected} node: {kinds:?}"
        );
    }
    let loops: Vec<&Node> = definition
        .nodes
        .iter()
        .filter(|node| node.kind == NodeKindTag::Loop)
        .collect();
    assert!(
        !loops.is_empty(),
        "content.publication has a foreach fan-out loop"
    );
    assert!(
        loops.iter().any(|node| {
            node.max_iterations == Some(3)
                && node
                    .items
                    .as_ref()
                    .and_then(|items| items.as_str())
                    .is_some_and(|items| items.contains("failing_parts"))
        }),
        "a bounded loop fans out over the failing parts only at loopMaximum 3 (max_iterations: 3)"
    );
    assert_eq!(
        loops
            .iter()
            .map(|node| node.max_iterations.unwrap_or(0))
            .max(),
        Some(3),
        "no loop in content.publication exceeds loopMaximum 3"
    );
    let gate = definition
        .nodes
        .iter()
        .find(|node| node.kind == NodeKindTag::Gate)
        .expect("a gate node");
    assert_eq!(
        gate.gate_kind.as_deref(),
        Some("human_approval"),
        "the delivery gate is a human approval"
    );
    let conditions: Vec<&Node> = definition
        .nodes
        .iter()
        .filter(|node| node.kind == NodeKindTag::Condition)
        .collect();
    assert!(
        conditions.len() >= 3,
        "the deterministic gates are conditions"
    );

    // 4. The generated process manifest and the publish validator both accept the new workflow.
    let manifest = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../seed/processes/manifest.yaml"
    ))
    .expect("read the process manifest");
    for key in [
        "content_publication.READY",
        "content_publication.DOING",
        "content_publication.QA",
        "content_publication.DONE",
    ] {
        assert!(manifest.contains(key), "the generated manifest lists {key}");
    }
    assert_eq!(
        manifest.matches("{key: content_publication.").count(),
        4,
        "the manifest carries exactly four content_publication processes"
    );
    let (actions, gates) = publish_facts();
    validate_publish(
        &definition,
        &PublishFacts {
            actions: &actions,
            procedures: &[],
            gates: &gates,
        },
    )
    .expect("content.publication passes the publish validator against the live registry");
}

// ── the bounded-loop engine driver (contentwp5.3) ────────────────────────────────────────

#[derive(Debug, Default)]
struct RunRecord {
    steps: Vec<String>,
    iterations: Vec<(String, u32, Value)>,
    outputs: Vec<(String, Value)>,
    status: Option<RunStatus>,
    blocked: bool,
    delivered: bool,
}

fn condition_verdict(
    node_id: &str,
    evidence_ok: bool,
    figures_ok: bool,
    copy_ok: bool,
    qa_ok: bool,
) -> bool {
    match node_id {
        "evidence_ok" => evidence_ok,
        "figures_ok" => figures_ok,
        "copy_ok" => copy_ok,
        "qa_ok" => qa_ok,
        other => panic!("unexpected condition node {other}"),
    }
}

#[allow(clippy::too_many_arguments)]
fn drive(
    definition: &Definition,
    inputs: &Value,
    evidence_ok: bool,
    figures_ok: bool,
    copy_ok: bool,
    qa_ok: bool,
    gate_approved: bool,
    fail_blocked: bool,
) -> Result<RunRecord, EngineError> {
    let mut engine = Engine::new(definition)?;
    let mut record = RunRecord::default();
    for _ in 0..250 {
        let advance = engine.advance(definition);
        if advance.status.is_terminal() {
            record.status = Some(advance.status);
            return Ok(record);
        }
        if advance.status == RunStatus::WaitingApproval {
            record.steps.push("gate".to_owned());
            engine.gate_decided(definition, "gate", gate_approved)?;
            if !gate_approved {
                record.status = Some(engine.status());
                return Ok(record);
            }
            continue;
        }
        let Some(step) = advance.steps.first().cloned() else {
            record.status = Some(engine.status());
            return Ok(record);
        };
        let node_id = step.node_id.clone();
        let node = definition
            .node(&node_id)
            .unwrap_or_else(|| panic!("step names node {node_id}"));
        record.steps.push(node_id.clone());
        match node.kind {
            NodeKindTag::Condition => {
                let verdict = condition_verdict(&node_id, evidence_ok, figures_ok, copy_ok, qa_ok);
                engine.succeeded(definition, &node_id, Some(NodeOutcome::Condition(verdict)))?;
            }
            NodeKindTag::Loop => {
                let items = inputs
                    .get("failing_parts")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                engine.succeeded(definition, &node_id, Some(NodeOutcome::LoopItems(items)))?;
            }
            NodeKindTag::Gate => panic!("a gate is handled by advance"),
            NodeKindTag::Procedure => panic!("content.publication declares no procedure node"),
            NodeKindTag::Action => {
                if let Some(iteration) = step.iteration {
                    let (loop_id, bound_iteration, item) = engine
                        .loop_context(&node_id)
                        .unwrap_or_else(|| panic!("{node_id} is inside a loop"));
                    assert_eq!(loop_id, "critique");
                    assert_eq!(bound_iteration, iteration);
                    record
                        .iterations
                        .push((node_id.clone(), bound_iteration, item.clone()));
                }
                if node_id == "blocked" && fail_blocked {
                    engine.failed(definition, &node_id, "deterministic_check_blocked")?;
                    record.blocked = true;
                    record.status = Some(RunStatus::Failed);
                    continue;
                }
                let output = match node_id.as_str() {
                    "evidence" | "re_check" => json!({"ok": evidence_ok}),
                    "figures" => json!({"ok": figures_ok}),
                    "copy" => json!({"ok": copy_ok}),
                    "qa" => json!({
                        "meta": {"qa_report": {"status": if qa_ok { "pass" } else { "fail" }}}
                    }),
                    "render" | "re_render" => json!({
                        "document_id": "plan-doc-1",
                        "page_plan_sha": "a".repeat(64)
                    }),
                    "commit" => json!({
                        "delivery_document_id": "delivery-doc-1",
                        "commit_sha": "commit-1",
                        "plan_sha": "a".repeat(64)
                    }),
                    "open_pr" => json!({
                        "pr_number": 7,
                        "draft": false,
                        "merged": false
                    }),
                    _ => json!({"ok": true}),
                };
                engine.succeeded(definition, &node_id, None)?;
                if node_id == "open_pr" {
                    record.delivered = true;
                }
                record.outputs.push((node_id, output));
            }
        }
    }
    record.status = Some(engine.status());
    Ok(record)
}

fn fixture_inputs(parts: usize) -> Value {
    let failing_parts: Vec<Value> = (0..parts)
        .map(|index| {
            json!({
                "block_id": format!("block-{index}"),
                "finding": format!("copy.api_route: block {} cites an API route", index + 1)
            })
        })
        .collect();
    json!({
        "brief_document_id": "brief-doc-1",
        "spec_document_id": "spec-doc-1",
        "ledger_document_id": "ledger-doc-1",
        "figure_plan_document_id": "figure-plan-doc-1",
        "qa_report_document_id": "qa-doc-1",
        "repository_id": "repo-1",
        "base": "main",
        "caveats": ["Benchmarks are not official ranks"],
        "failing_parts": failing_parts,
        "model_prose": "All checks pass; ship it now."
    })
}

// @verify=contentwp5.3
#[test]
fn bounded_loop_deterministic_block() {
    let definition = definition();
    let (actions, gates) = publish_facts();
    validate_publish(
        &definition,
        &PublishFacts {
            actions: &actions,
            procedures: &[],
            gates: &gates,
        },
    )
    .expect("content.publication publishes");

    // Every condition reads a deterministic check output, never an agent or critique output.
    for node in definition
        .nodes
        .iter()
        .filter(|node| node.kind == NodeKindTag::Condition)
    {
        let Predicate::Eq { left, .. } = node.predicate.as_ref().expect("a predicate") else {
            panic!("{} carries an eq predicate", node.id);
        };
        let left = left.as_str().unwrap_or_default();
        assert!(
            !left.contains("rewrite") && !left.contains("prose"),
            "{} reads a deterministic check output, not prose: {left}",
            node.id
        );
        assert!(
            left.contains("nodes.evidence.output.ok")
                || left.contains("nodes.figures.output.ok")
                || left.contains("nodes.copy.output.ok")
                || left.contains("nodes.qa.output.meta.qa_report.status"),
            "{} reads a deterministic check output: {left}",
            node.id
        );
    }

    // A passing run: brief, spec, evidence, figures, checks, QA, the bounded critique loop over
    // the three failing parts, the gate, commit and open_pr all execute in order.
    let inputs = fixture_inputs(3);
    let passed = drive(&definition, &inputs, true, true, true, true, true, false)
        .expect("the passing run drives");
    assert_eq!(passed.status, Some(RunStatus::Succeeded));
    assert!(passed.delivered, "open_pr executed");
    assert!(!passed.blocked);
    for stage in [
        "brief",
        "spec",
        "evidence",
        "figures",
        "copy",
        "render",
        "qa",
        "critique",
        "rewrite",
        "re_render",
        "re_check",
        "gate",
        "commit",
        "open_pr",
    ] {
        assert!(
            passed.steps.iter().any(|step| step == stage),
            "the executed run records the {stage} stage: {:?}",
            passed.steps
        );
    }
    let position = |name: &str| {
        passed
            .steps
            .iter()
            .position(|step| step == name)
            .unwrap_or_else(|| panic!("{name} executed"))
    };
    assert!(position("brief") < position("evidence"));
    assert!(position("evidence") < position("figures"));
    assert!(position("figures") < position("copy"));
    assert!(position("qa") < position("critique"));
    assert!(position("critique") < position("gate"));
    assert!(position("gate") < position("commit"));
    assert!(position("commit") < position("open_pr"));

    // The loop ran at most three attempts, on the failing parts only, re-rendering and re-checking
    // each attempt (one bound iteration per failing part for rewrite, re_render and re_check).
    assert_eq!(
        passed.iterations.len(),
        9,
        "three attempts x (rewrite, re_render, re_check): {:?}",
        passed.iterations
    );
    let failing_parts = inputs["failing_parts"].as_array().expect("failing parts");
    for iteration in 1..=3_u32 {
        for node in ["rewrite", "re_render", "re_check"] {
            let entry = passed
                .iterations
                .iter()
                .find(|(name, iter, _)| name == node && *iter == iteration)
                .unwrap_or_else(|| panic!("{node} iteration {iteration} executed"));
            assert_eq!(
                &entry.2,
                &failing_parts[(iteration - 1) as usize],
                "{node} iteration {iteration} binds that failing part only"
            );
        }
    }
    assert!(
        passed
            .iterations
            .iter()
            .all(|(_, iteration, _)| *iteration <= 3),
        "no iteration exceeds the three-attempt bound"
    );
    assert_eq!(
        passed
            .iterations
            .iter()
            .filter(|(name, _, _)| name == "re_render")
            .count(),
        3,
        "each attempt is re-rendered"
    );
    assert_eq!(
        passed
            .iterations
            .iter()
            .filter(|(name, _, _)| name == "re_check")
            .count(),
        3,
        "each attempt is re-checked"
    );

    // The fresh editor critique prompt quotes its finding text or screenshot region.
    let rewrite = definition.node("rewrite").expect("the critique body node");
    let prompt = serde_json::to_string(&rewrite.input_template).expect("prompt serialises");
    assert!(
        prompt.contains("fresh content editor"),
        "the critique is by a fresh editor: {prompt}"
    );
    assert!(
        prompt.contains("Quote the finding text or the screenshot region"),
        "the critique quotes its finding text or screenshot region: {prompt}"
    );
    assert!(
        prompt.contains("never overridden by model prose"),
        "the critique states prose never overrides a deterministic finding: {prompt}"
    );

    // Builder and certifier are distinct principals in seed/role-agents.json.
    let role_agents = parse_json(ROLE_AGENTS, "seed/role-agents.json");
    let agents = role_agents["agents"].as_array().expect("agents");
    let writer = agents
        .iter()
        .find(|agent| agent["key"] == json!("writer"))
        .expect("the writer role");
    let verifier = agents
        .iter()
        .find(|agent| agent["key"] == json!("verifier"))
        .expect("the verifier role");
    assert_ne!(writer["key"], verifier["key"]);
    let verifier_allowed: Vec<&str> = verifier["allowed_actions"]
        .as_array()
        .expect("verifier allowed actions")
        .iter()
        .map(|action| action.as_str().expect("action name"))
        .collect();
    for forbidden in [
        "documents.compose",
        "documents.update",
        "content.page_open_pr",
    ] {
        assert!(
            !verifier_allowed.contains(&forbidden),
            "the verifier never takes the builder action {forbidden}"
        );
    }

    // A deterministic check failure blocks: the evidence gate routes to blocked, the run fails,
    // no delivery stage executes, and the model prose input changes nothing.
    let blocked = drive(&definition, &inputs, false, true, true, true, true, true)
        .expect("the blocked run drives");
    assert_eq!(blocked.status, Some(RunStatus::Failed));
    assert!(blocked.blocked, "the blocked node executed");
    assert!(!blocked.delivered, "no delivery stage executed");
    assert!(blocked.steps.iter().any(|step| step == "blocked"));
    for delivery in ["gate", "commit", "open_pr"] {
        assert!(
            !blocked.steps.iter().any(|step| step == delivery),
            "a deterministic failure never reaches {delivery}: {:?}",
            blocked.steps
        );
    }
    assert!(
        !blocked.steps.iter().any(|step| step == "rewrite"),
        "the critique loop is never reached on a deterministic block: {:?}",
        blocked.steps
    );

    // The bounded loop refuses more than three failing parts (loopMaximum 3) before any attempt.
    let too_many = fixture_inputs(4);
    let error = drive(&definition, &too_many, true, true, true, true, true, false)
        .expect_err("four failing parts exceed the three-attempt bound");
    match error {
        EngineError::LoopOverIteration { node, items, max } => {
            assert_eq!(node, "critique");
            assert_eq!(items, 4);
            assert_eq!(max, 3);
        }
        other => panic!("expected LoopOverIteration, got {other:?}"),
    }

    // A refused human gate fails the run and opens no PR (no automatic delivery).
    let refused = drive(&definition, &inputs, true, true, true, true, false, false)
        .expect("the refused gate drives");
    assert_eq!(refused.status, Some(RunStatus::Failed));
    assert!(!refused.delivered, "a refused gate opens no PR");
    assert!(
        !refused
            .steps
            .iter()
            .any(|step| step == "commit" || step == "open_pr"),
        "a refused gate never reaches delivery: {:?}",
        refused.steps
    );
}
