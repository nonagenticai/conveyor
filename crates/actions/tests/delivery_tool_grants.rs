//! Delivery tool grants (C3) — the seeded delivery release grants the operations a delivery run
//! needs and declares the `delivery` executor kind, and the relevant agents declare
//! `verify.command`.
//!
//! The delivery release (`backend_engineer`, software) is the `delivery` executor release: it
//! declares `executor_kind: delivery` and carries the canonical tool grants the delivery
//! executor's `REQUIRED_GRANTS` checks — `coding.workspace_create`, `coding.jobs_create`,
//! `coding.jobs_get`, `github.pulls_create`, `github.pulls_merge` — plus the other `github.*`
//! operations (branch, commit, PR read/checks) and `verify.command`. The `qa_engineer` release
//! carries `verify.command` for scenario verification.
//!
//! Grant ops are either registered action names (`cards.get`, `verify.command`) or canonical
//! `<toolkit>.<tool_key>` tool names (the broker's `call.tool`, e.g. `coding.jobs_create` ->
//! the registered action `coding_jobs.create`). Every `github.*` op is a registered action, a
//! tool of the published `github` toolkit and inside the tenant's github write binding for
//! `backend_engineer`.
//!
//! The test is static: it reads the committed seed declarations and asks the compiled action
//! registry and embedded toolkit manifests which actions and tools exist, so no database or
//! model call is needed.

use std::collections::{BTreeMap, BTreeSet};

use conveyor_actions::registry;
use serde_json::{Value, json};

const ORGANISATION: &str = include_str!("../../../seed/organisation.json");
const ROLE_AGENTS: &str = include_str!("../../../seed/role-agents.json");
const TENANT_BINDINGS: &str = include_str!("../../../seed/tenant-tool-bindings.json");
const GITHUB_TOOLKIT: &str = include_str!("../../../seed/toolkits/github.json");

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

/// Every tool of a published seed toolkit, keyed by its canonical `<toolkit>.<tool_key>` name
/// (the broker's `call.tool` and the release grant's `op`) and mapped to the registered action
/// the broker dispatches for it.
fn published_toolkit_tools() -> BTreeMap<String, String> {
    let mut tools = BTreeMap::new();
    for manifest in conveyor_actions::toolkits::manifest::manifests()
        .expect("the embedded seed toolkit manifests validate")
    {
        if manifest.status != "published" {
            continue;
        }
        for tool in &manifest.tools {
            tools.insert(
                format!("{}.{}", manifest.key, tool.key),
                tool.action.clone(),
            );
        }
    }
    assert!(
        !tools.is_empty(),
        "the published seed toolkits declare tools"
    );
    tools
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

/// Every `github.*` and `coding.*` op the backend_engineer release grants names a tool of its
/// published toolkit and sits inside the tenant's write binding for that agent; and every
/// enabled grant op on the delivery and QA releases is either a registered action or a canonical
/// `<toolkit>.<tool_key>` tool of a published seed toolkit whose action is registered.
#[test]
fn delivery_github_grants_are_coherent_with_the_toolkit_and_tenant_binding() {
    let organisation = parse(ORGANISATION, "seed/organisation.json");
    let toolkit = parse(GITHUB_TOOLKIT, "seed/toolkits/github.json");
    let bindings = parse(TENANT_BINDINGS, "seed/tenant-tool-bindings.json");
    let action_registry = registry();
    let toolkit_tools = published_toolkit_tools();

    assert_eq!(
        toolkit["status"], "published",
        "the github toolkit is published"
    );
    let toolkit_action_names: BTreeSet<String> = toolkit["tools"]
        .as_array()
        .expect("github toolkit tools is an array")
        .iter()
        .filter_map(|tool| tool["action"].as_str().map(str::to_owned))
        .collect();
    assert!(
        !toolkit_action_names.is_empty(),
        "the github toolkit declares tools"
    );

    let bound_tools_for = |toolkit_key: &str| -> BTreeSet<String> {
        bindings["bindings"]
            .as_array()
            .expect("bindings is an array")
            .iter()
            .filter(|entry| {
                entry["toolkit_key"] == toolkit_key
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
                    .filter_map(|tool| tool.as_str().map(|key| format!("{toolkit_key}.{key}")))
            })
            .collect()
    };
    let bound_tools = bound_tools_for("github");
    assert!(
        !bound_tools.is_empty(),
        "the tenant binds the github write toolkit to backend_engineer"
    );
    let bound_coding_tools = bound_tools_for("coding");
    assert!(
        !bound_coding_tools.is_empty(),
        "the tenant binds the coding write toolkit to backend_engineer"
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
            toolkit_action_names.contains(op),
            "{op} is a tool of the published github toolkit"
        );
        assert!(
            bound_tools.contains(op),
            "{op} is inside the tenant github write binding for backend_engineer"
        );
    }
    for op in backend.keys().filter(|op| op.starts_with("coding.")) {
        assert!(
            toolkit_tools.contains_key(op),
            "{op} is a tool of a published seed toolkit"
        );
        assert!(
            bound_coding_tools.contains(op),
            "{op} is inside the tenant coding write binding for backend_engineer"
        );
    }

    // Every granted op names something real: either a registered action (the conversational and
    // programme actions, e.g. `cards.get`, `verify.command`) or a canonical
    // `<toolkit>.<tool_key>` tool of a published seed toolkit whose action is registered (the
    // broker's `call.tool` resolution, e.g. `coding.jobs_create` -> `coding_jobs.create`). A
    // dotted name that is neither — `coding.jobs.create`, `coding.test_runs.create` — fails here.
    for role in ["backend_engineer", "qa_engineer"] {
        let granted = grants(software_job(&organisation, role));
        for op in granted.keys() {
            if action_registry.get(op).is_some() {
                continue;
            }
            let action = toolkit_tools.get(op).unwrap_or_else(|| {
                panic!(
                    "{role} release grant {op} is neither a registered action nor a tool of a \
                     published seed toolkit"
                )
            });
            assert!(
                action_registry.get(action).is_some(),
                "{role} release grant {op} names toolkit action {action}, which is not registered"
            );
        }
    }
}

/// The delivery release declares the `delivery` executor kind — so a delivery binding created on
/// its release passes the release/binding kind agreement (`job_bindings.create` and
/// `run.execute`) — and grants every operation the delivery executor's `REQUIRED_GRANTS` names
/// at a ceiling admitting the action's effect.
#[test]
fn the_delivery_release_declares_the_delivery_executor_kind_and_grants_the_chain() {
    use conveyor_actions::executor::delivery::REQUIRED_GRANTS;
    use conveyor_actions::spec::admitted_by;
    use conveyor_domain::executor::{BindingConfig, ExecutorKind, Registry};
    use conveyor_domain::organisation::parse_release_anatomy;

    let organisation = parse(ORGANISATION, "seed/organisation.json");
    let job = software_job(&organisation, "backend_engineer");
    assert_eq!(
        job["definition"]["executor_kind"], "delivery",
        "the delivery release declares the delivery executor kind"
    );

    // The release anatomy compiled from the job definition declares the same kind; a binding
    // naming another kind is refused `binding_kind_mismatch` / `job_binding_stale`.
    let snapshot = json!({"anatomy": job["definition"]});
    let anatomy = parse_release_anatomy(&snapshot).expect("the delivery release anatomy parses");
    assert_eq!(
        anatomy.executor_kind.as_ref().map(|kind| kind.as_str()),
        Some("delivery"),
        "the parsed release anatomy declares the delivery executor kind"
    );

    let action_registry = registry();
    let toolkit_tools = published_toolkit_tools();
    for required in REQUIRED_GRANTS {
        let grant = anatomy.enabled_grant(required.op).unwrap_or_else(|| {
            panic!(
                "the seeded delivery release grants {} (enabled); without it a delivery run on \
                 the seed is refused delivery_grant_missing",
                required.op
            )
        });
        assert!(
            admitted_by(required.effect, grant.max_side_effect),
            "the grant for {} admits {}",
            required.op,
            required.effect.as_str()
        );
        let action = toolkit_tools
            .get(required.op)
            .unwrap_or_else(|| panic!("{} is a tool of a published seed toolkit", required.op));
        let spec = action_registry
            .get(action.as_str())
            .unwrap_or_else(|| panic!("{} dispatches registered action {action}", required.op));
        assert!(
            admitted_by(spec.effect, grant.max_side_effect),
            "the grant ceiling {} for {} admits the action's effect {}",
            grant.max_side_effect.as_str(),
            required.op,
            spec.effect.as_str()
        );
    }

    // A delivery binding validates on the built-in registry when it names a capability agent and
    // is refused without one.
    let registry = Registry::builtin();
    let with_agent = BindingConfig {
        executor_kind: ExecutorKind::delivery(),
        process_id: None,
        capability_agent_id: Some(uuid::Uuid::nil()),
    };
    assert!(
        registry.validate(&with_agent).is_ok(),
        "a delivery binding with a capability agent validates"
    );
    let without_agent = BindingConfig {
        executor_kind: ExecutorKind::delivery(),
        process_id: Some(uuid::Uuid::nil()),
        capability_agent_id: None,
    };
    assert!(
        registry.validate(&without_agent).is_err(),
        "a delivery binding without a capability agent is refused"
    );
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
