//! Delivery tool grants (C3) — the seeded delivery release grants the GitHub operations and
//! `verify.command` a delivery run needs, and the relevant agents declare `verify.command`.
//!
//! The delivery release (`backend_engineer`, software) carries the six `github.*` operations a
//! work-package delivery run needs (branch, commit, PR create/read/checks/merge) plus
//! `verify.command`, and the `qa_engineer` release carries `verify.command` for scenario
//! verification. Every granted `github.*` op is a registered action, a tool of the published
//! `github` toolkit and inside the tenant's github write binding for `backend_engineer`.
//!
//! The test is static: it reads the committed seed declarations and asks the compiled action
//! registry which actions exist, so no database or model call is needed.

use std::collections::{BTreeMap, BTreeSet};

use conveyor_actions::registry;
use serde_json::Value;

const ORGANISATION: &str = include_str!("../../../seed/organisation.json");
const ROLE_AGENTS: &str = include_str!("../../../seed/role-agents.json");
const TENANT_BINDINGS: &str = include_str!("../../../seed/tenant-tool-bindings.json");
const GITHUB_TOOLKIT: &str = include_str!("../../../seed/toolkits/github.json");
const CODING_TOOLKIT: &str = include_str!("../../../seed/toolkits/coding.json");

const DEVELOPMENT_PROCESSES: [(&str, &str); 8] = [
    (
        "development_bug_fix",
        include_str!("../../../seed/processes/types/development_bug_fix.yaml"),
    ),
    (
        "development_chore",
        include_str!("../../../seed/processes/types/development_chore.yaml"),
    ),
    (
        "development_feature_new",
        include_str!("../../../seed/processes/types/development_feature_new.yaml"),
    ),
    (
        "development_feature_update",
        include_str!("../../../seed/processes/types/development_feature_update.yaml"),
    ),
    (
        "development_iac_security_patch",
        include_str!("../../../seed/processes/types/development_iac_security_patch.yaml"),
    ),
    (
        "development_poc",
        include_str!("../../../seed/processes/types/development_poc.yaml"),
    ),
    (
        "development_security_patch",
        include_str!("../../../seed/processes/types/development_security_patch.yaml"),
    ),
    (
        "development_source_security_patch",
        include_str!("../../../seed/processes/types/development_source_security_patch.yaml"),
    ),
];

/// The GitHub operations a delivery run needs, with the ceiling the seeded release must grant:
/// branch, commit, PR create/read/checks/merge.
const DELIVERY_GITHUB_OPS: [(&str, &str); 6] = [
    ("github.branches_create", "write"),
    ("github.commits_create_file_changes", "write"),
    ("github.pulls_create", "write"),
    ("github.pulls_get", "read"),
    ("github.pulls_checks", "read"),
    ("github.pulls_merge", "write"),
];

fn parse(text: &str, name: &str) -> Value {
    serde_json::from_str(text).unwrap_or_else(|error| panic!("{name} parses: {error}"))
}

/// The software-industry job for a role key.
fn software_job<'a>(organisation: &'a Value, key: &str) -> &'a Value {
    organisation["jobs"]
        .as_array()
        .expect("jobs is an array")
        .iter()
        .find(|job| job["key"] == key && job["industry"] == "software")
        .unwrap_or_else(|| panic!("software job {key} is declared"))
}

/// Canonical tool name -> the registry action a toolkit dispatches, read from a toolkit seed.
/// A release grant names the broker's tool (`coding.jobs.create`), while the registry holds the
/// handler action (`coding_jobs.create`); both spellings must be accepted here.
fn toolkit_actions(toolkit: &Value, key: &str) -> BTreeMap<String, String> {
    toolkit["tools"]
        .as_array()
        .unwrap_or_else(|| panic!("{key} toolkit tools is an array"))
        .iter()
        .map(|tool| {
            let op = tool["key"]
                .as_str()
                .unwrap_or_else(|| panic!("{key} tool key is a string: {tool}"))
                .replace('_', ".");
            let action = tool["action"]
                .as_str()
                .unwrap_or_else(|| panic!("{key} tool action is a string: {tool}"))
                .to_owned();
            (format!("{key}.{op}"), action)
        })
        .collect()
}

/// The registry action a release grant op names, or the op itself when it is already an action.
fn action_for_grant<'a>(op: &'a str, tools: &'a BTreeMap<String, String>) -> &'a str {
    tools.get(op).map(String::as_str).unwrap_or(op)
}

/// The job's seeded release grants as `op -> max_side_effect`.
fn grants(job: &Value) -> BTreeMap<String, String> {
    job["definition"]["grants"]
        .as_array()
        .unwrap_or_else(|| panic!("job {} declares grants", job["key"]))
        .iter()
        .map(|grant| {
            let op = grant["op"]
                .as_str()
                .unwrap_or_else(|| panic!("grant op is a string: {grant}"))
                .to_owned();
            let ceiling = grant["max_side_effect"]
                .as_str()
                .unwrap_or_else(|| panic!("grant {op} names max_side_effect: {grant}"))
                .to_owned();
            (op, ceiling)
        })
        .collect()
}

fn role_agent<'a>(role_agents: &'a Value, key: &str) -> &'a Value {
    role_agents["agents"]
        .as_array()
        .expect("role-agents agents is an array")
        .iter()
        .find(|agent| agent["key"] == key)
        .unwrap_or_else(|| panic!("role agent {key} is declared"))
}

/// The backend_engineer release grants the six delivery `github.*` ops at the ceiling their
/// registered action effect requires, plus `verify.command` at write; every github op is a
/// registered action and a tool of the published github toolkit.
#[test]
fn delivery_release_grants_the_github_ops_and_verify_command() {
    let organisation = parse(ORGANISATION, "seed/organisation.json");
    let job = software_job(&organisation, "backend_engineer");
    let granted = grants(job);
    let action_registry = registry();

    for (op, expected_ceiling) in DELIVERY_GITHUB_OPS {
        let ceiling = granted
            .get(op)
            .unwrap_or_else(|| panic!("backend_engineer release grants {op}"));
        assert_eq!(
            ceiling.as_str(),
            expected_ceiling,
            "backend_engineer release ceiling for {op}"
        );
        let spec = action_registry
            .get(op)
            .unwrap_or_else(|| panic!("{op} is a registered action"));
        assert_eq!(
            spec.effect.as_str(),
            ceiling.as_str(),
            "{op} grant ceiling matches its registered effect"
        );
    }
    assert_eq!(
        granted.get("verify.command").map(String::as_str),
        Some("write"),
        "backend_engineer release grants verify.command at write"
    );
    assert!(
        action_registry.get("verify.command").is_some(),
        "verify.command is a registered action"
    );
}

/// Every `github.*` op the backend_engineer release grants names a tool of the published
/// `github` toolkit and sits inside the tenant's github write binding for that agent; and every
/// enabled grant op on the delivery and QA releases is a registered action.
#[test]
fn delivery_github_grants_are_coherent_with_the_toolkit_and_tenant_binding() {
    let organisation = parse(ORGANISATION, "seed/organisation.json");
    let toolkit = parse(GITHUB_TOOLKIT, "seed/toolkits/github.json");
    let bindings = parse(TENANT_BINDINGS, "seed/tenant-tool-bindings.json");
    let action_registry = registry();

    assert_eq!(
        toolkit["status"], "published",
        "the github toolkit is published"
    );
    let github_toolkit_actions: BTreeSet<String> = toolkit["tools"]
        .as_array()
        .expect("github toolkit tools is an array")
        .iter()
        .filter_map(|tool| tool["action"].as_str().map(str::to_owned))
        .collect();
    assert!(
        !github_toolkit_actions.is_empty(),
        "the github toolkit declares tools"
    );

    let bound_tools: BTreeSet<String> = bindings["bindings"]
        .as_array()
        .expect("bindings is an array")
        .iter()
        .filter(|entry| {
            entry["toolkit_key"] == "github"
                && entry["effect_ceiling"] == "write"
                && entry["agent_keys"]
                    .as_array()
                    .is_some_and(|keys| keys.iter().any(|key| key == "backend_engineer"))
        })
        .flat_map(|entry| {
            entry["expected_tools"]
                .as_array()
                .expect("expected_tools is an array")
                .iter()
                .filter_map(|tool| tool.as_str().map(|key| format!("github.{key}")))
        })
        .collect();
    assert!(
        !bound_tools.is_empty(),
        "the tenant binds the github write toolkit to backend_engineer"
    );

    let backend = grants(software_job(&organisation, "backend_engineer"));
    let github_ops: Vec<&String> = backend
        .keys()
        .filter(|op| op.starts_with("github."))
        .collect();
    assert!(
        github_ops.len() >= DELIVERY_GITHUB_OPS.len(),
        "backend_engineer grants the delivery github ops: {github_ops:?}"
    );
    for op in github_ops {
        assert!(
            github_toolkit_actions.contains(op),
            "{op} is a tool of the published github toolkit"
        );
        assert!(
            bound_tools.contains(op),
            "{op} is inside the tenant github write binding for backend_engineer"
        );
    }

    let coding_tools = toolkit_actions(
        &parse(CODING_TOOLKIT, "seed/toolkits/coding.json"),
        "coding",
    );
    for role in ["backend_engineer", "qa_engineer"] {
        let granted = grants(software_job(&organisation, role));
        for op in granted.keys() {
            let action = action_for_grant(op, &coding_tools);
            assert!(
                action_registry.get(action).is_some(),
                "{role} release grant {op} is a registered action (or toolkit tool backed by {action})"
            );
        }
    }
}

/// The role agents that run verification declare `verify.command` and their seeded releases
/// grant it; every `development_*` process agent declares it in `allowed_actions`.
#[test]
fn verify_command_is_declared_by_the_delivery_and_verification_agents() {
    let organisation = parse(ORGANISATION, "seed/organisation.json");
    let role_agents = parse(ROLE_AGENTS, "seed/role-agents.json");

    for role in ["backend_engineer", "qa_engineer"] {
        let agent = role_agent(&role_agents, role);
        let actions: Vec<&str> = agent["allowed_actions"]
            .as_array()
            .unwrap_or_else(|| panic!("{role} declares allowed_actions"))
            .iter()
            .filter_map(Value::as_str)
            .collect();
        assert!(
            actions.contains(&"verify.command"),
            "{role} allowed_actions declares verify.command: {actions:?}"
        );
        let granted = grants(software_job(&organisation, role));
        assert_eq!(
            granted.get("verify.command").map(String::as_str),
            Some("write"),
            "{role} release grants verify.command at write"
        );
    }

    for (key, yaml) in DEVELOPMENT_PROCESSES {
        let document: Value = serde_saphyr::from_str(yaml)
            .unwrap_or_else(|error| panic!("seed/processes/types/{key}.yaml parses: {error}"));
        let actions: Vec<&str> = document["agent"]["allowed_actions"]
            .as_array()
            .unwrap_or_else(|| panic!("{key} agent declares allowed_actions"))
            .iter()
            .filter_map(Value::as_str)
            .collect();
        assert!(
            actions.contains(&"verify.command"),
            "{key} agent allowed_actions declares verify.command: {actions:?}"
        );
        assert!(
            actions.contains(&"tools.call"),
            "{key} agent allowed_actions keeps tools.call: {actions:?}"
        );
    }
}
