//! Work-package role declarations (conveyor#2679).
//!
//! The six role agents that bound work-package delivery — project_manager, product_owner,
//! architect, backend_engineer, qa_engineer and reviewer — are declared in
//! `seed/role-agents.json` with role text, a capability that exists in `seed/capability.json`,
//! a served model and only registered `allowed_actions`. Their organisation jobs are active
//! definitions — `backend_engineer` is the `delivery` executor release (C1/C3), the other five
//! are internal-agent definitions — and the work-package project manager is distinct from the
//! procedure-backed `pm` job that runs `proc-pm`.
//!
//! The test is static: it reads the committed seed declarations and asks the compiled action
//! registry which actions exist, so no database or model call is needed.

use std::collections::BTreeSet;

use conveyor_actions::registry;
use serde_json::Value;

const ROLE_AGENTS: &str = include_str!("../../../seed/role-agents.json");
const CAPABILITIES: &str = include_str!("../../../seed/capability.json");
const ORGANISATION: &str = include_str!("../../../seed/organisation.json");
const DISPOSITIONS: &str = include_str!("../../../seed/role-dispositions.json");
const MODEL_ALIASES: &str = include_str!("../../../seed/model-aliases.json");

const SIX_ROLES: [&str; 6] = [
    "project_manager",
    "product_owner",
    "architect",
    "backend_engineer",
    "qa_engineer",
    "reviewer",
];

fn parse(text: &str, name: &str) -> Value {
    serde_json::from_str(text).unwrap_or_else(|error| panic!("{name} parses: {error}"))
}

/// The software-industry job for a role key. `reviewer` has a second row for the media tenant;
/// this selects the delivery/software one.
fn software_job<'a>(organisation: &'a Value, key: &str) -> &'a Value {
    organisation["jobs"]
        .as_array()
        .expect("jobs is an array")
        .iter()
        .find(|job| job["key"] == key && job["industry"] == "software")
        .unwrap_or_else(|| panic!("software job {key} is declared"))
}

/// The six role keys resolve as declared role agents with role text, capability, served model,
/// registered allowed actions, bound disposition and a complete active organisation definition.
#[test]
// @verify=WPROLES.1
fn six_role_agents_are_declared_with_role_text_capability_model_and_actions() {
    let role_agents = parse(ROLE_AGENTS, "seed/role-agents.json");
    let capabilities = parse(CAPABILITIES, "seed/capability.json");
    let organisation = parse(ORGANISATION, "seed/organisation.json");
    let dispositions = parse(DISPOSITIONS, "seed/role-dispositions.json");

    let capability_codes: BTreeSet<&str> = capabilities["capabilities"]
        .as_array()
        .expect("capabilities is an array")
        .iter()
        .filter_map(|capability| capability["code"].as_str())
        .collect();
    assert!(
        !capability_codes.is_empty(),
        "the capability seed names codes"
    );

    // The served aliases come from the repository data policy `seed/model-aliases.json`; the
    // wiring check and the test-tenant loader read the same document, so no model alias is
    // hardcoded here.
    let alias_policy = parse(MODEL_ALIASES, "seed/model-aliases.json");
    let served_models: BTreeSet<&str> = alias_policy["served"]
        .as_array()
        .expect("served model aliases are an array")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert!(
        !served_models.is_empty(),
        "the served alias policy names models"
    );

    let declared = role_agents["agents"]
        .as_array()
        .expect("role-agents agents is an array");
    let action_registry = registry();

    for role in SIX_ROLES {
        let role_text = role_agents["role_text"][role]
            .as_str()
            .unwrap_or_else(|| panic!("role_text for {role} is declared"));
        assert!(
            !role_text.trim().is_empty(),
            "role_text for {role} is not empty"
        );

        let agent = declared
            .iter()
            .find(|agent| agent["key"] == role)
            .unwrap_or_else(|| panic!("agents[] declares {role}"));

        let capability = agent["capability"]
            .as_str()
            .unwrap_or_else(|| panic!("{role} names a capability"));
        assert!(
            capability_codes.contains(capability),
            "{role} capability {capability:?} exists in seed/capability.json"
        );

        let model = agent["model_ref"]
            .as_str()
            .unwrap_or_else(|| panic!("{role} names a model_ref"));
        assert!(!model.trim().is_empty(), "{role} model_ref is not blank");
        assert!(
            served_models.contains(model),
            "{role} model_ref {model:?} is a served alias in seed/model-aliases.json"
        );

        assert_eq!(agent["prompt_ref"], "agent@1", "{role} prompt_ref");
        assert!(
            agent["max_iterations"]
                .as_i64()
                .is_some_and(|value| value > 0),
            "{role} declares max_iterations"
        );
        assert!(
            agent["timeout_secs"]
                .as_i64()
                .is_some_and(|value| value > 0),
            "{role} declares timeout_secs"
        );

        let actions = agent["allowed_actions"]
            .as_array()
            .unwrap_or_else(|| panic!("{role} declares allowed_actions"));
        assert!(!actions.is_empty(), "{role} declares allowed_actions");
        let broker_role = matches!(role, "backend_engineer" | "qa_engineer" | "reviewer");
        let mut seen = BTreeSet::new();
        for action in actions {
            let action = action
                .as_str()
                .unwrap_or_else(|| panic!("{role} allowed_actions entries are strings"));
            assert!(seen.insert(action), "{role} lists {action} once");
            assert!(
                action_registry.get(action).is_some(),
                "{role} declares unregistered action {action}"
            );
        }
        assert_eq!(
            seen.contains("tools.call"),
            broker_role,
            "{role} declares tools.call exactly on the toolkit-bound delivery roles"
        );

        assert_eq!(
            dispositions["roles"][role]["disposition"], "bound",
            "{role} is a bound disposition"
        );
        let bound = dispositions["bound_roles"][role]
            .as_array()
            .unwrap_or_else(|| panic!("{role} has a bound_roles entry"));
        assert!(
            bound
                .iter()
                .any(|agent_key| agent_key.as_str() == Some(role)),
            "{role} bound_roles names its role agent: {bound:?}"
        );

        let job = software_job(&organisation, role);
        assert_eq!(job["status"], "active", "{role} organisation job is active");
        let definition = &job["definition"];
        assert!(
            definition["charter"]
                .as_str()
                .is_some_and(|charter| !charter.trim().is_empty()),
            "{role} job declares a charter"
        );
        let job_capabilities = definition["capabilities"]
            .as_array()
            .unwrap_or_else(|| panic!("{role} job declares capabilities"));
        assert!(!job_capabilities.is_empty(), "{role} job capabilities");
        for job_capability in job_capabilities {
            let code = job_capability
                .as_str()
                .unwrap_or_else(|| panic!("{role} job capability is a string"));
            assert!(
                capability_codes.contains(code),
                "{role} job capability {code:?} exists in seed/capability.json"
            );
        }
        // `backend_engineer` is the delivery executor's release: a delivery run binds it, so
        // its anatomy must declare `delivery` or `job_bindings.create`/`run.execute` refuse
        // the binding. The other five roles run the internal-agent loop.
        let expected_kind = if role == "backend_engineer" {
            "delivery"
        } else {
            "internal_agent"
        };
        assert_eq!(
            definition["executor_kind"], expected_kind,
            "{role} job executor_kind"
        );
        let job_model = definition["model_ref"]
            .as_str()
            .unwrap_or_else(|| panic!("{role} job names a model_ref"));
        assert!(
            served_models.contains(job_model),
            "{role} job model_ref {job_model:?} is served"
        );
        assert_eq!(
            definition["prompt_recipe"], "agent@1",
            "{role} prompt_recipe"
        );
        let limits = definition["limits"]
            .as_object()
            .unwrap_or_else(|| panic!("{role} job declares limits"));
        for field in ["max_iterations", "timeout_secs", "cost_budget_usd"] {
            assert!(limits.contains_key(field), "{role} limits names {field}");
        }
        assert!(
            definition["gates"]
                .as_str()
                .is_some_and(|gates| !gates.trim().is_empty()),
            "{role} job declares gates"
        );
        assert!(
            definition["authority"]
                .as_str()
                .is_some_and(|authority| !authority.trim().is_empty()),
            "{role} job declares authority"
        );
    }
}

/// The work-package project manager is a new internal-agent role, distinct from the active
/// procedure-backed `pm` job (`proc-pm`) and its `cap.project_management.select_type` role text.
#[test]
// @verify=WPROLES.2
fn work_package_pm_is_distinct_from_proc_pm() {
    let role_agents = parse(ROLE_AGENTS, "seed/role-agents.json");
    let organisation = parse(ORGANISATION, "seed/organisation.json");
    let dispositions = parse(DISPOSITIONS, "seed/role-dispositions.json");

    let pm = software_job(&organisation, "pm");
    assert_eq!(pm["status"], "active", "the existing pm job stays active");
    assert_eq!(pm["definition"]["procedure_ref"], "proc-pm");
    assert_eq!(pm["definition"]["executor_kind"], "procedure");

    let work_package_pm = software_job(&organisation, "project_manager");
    assert_eq!(work_package_pm["status"], "active");
    assert_eq!(
        work_package_pm["definition"]["executor_kind"],
        "internal_agent"
    );
    assert_ne!(
        work_package_pm["definition"]
            .get("procedure_ref")
            .and_then(Value::as_str),
        Some("proc-pm"),
        "the work-package project manager does not run the pm procedure"
    );

    let pm_text = role_agents["role_text"]["cap.project_management.select_type"]
        .as_str()
        .expect("the procedure pm role text stays declared");
    let work_package_text = role_agents["role_text"]["project_manager"]
        .as_str()
        .expect("the work-package project manager role text is declared");
    assert!(!work_package_text.trim().is_empty());
    assert_ne!(
        pm_text, work_package_text,
        "the two project-manager role texts are distinct"
    );

    let pm_bound = dispositions["bound_roles"]["pm"]
        .as_array()
        .expect("pm bound_roles");
    assert!(
        pm_bound
            .iter()
            .any(|agent_key| agent_key.as_str() == Some("cap.project_management.select_type")),
        "pm remains bound to its procedure agent: {pm_bound:?}"
    );
    let work_package_bound = dispositions["bound_roles"]["project_manager"]
        .as_array()
        .expect("project_manager bound_roles");
    assert!(
        work_package_bound
            .iter()
            .any(|agent_key| agent_key.as_str() == Some("project_manager")),
        "project_manager is bound to its own role agent: {work_package_bound:?}"
    );
    assert!(
        !work_package_bound
            .iter()
            .any(|agent_key| agent_key.as_str() == Some("cap.project_management.select_type")),
        "project_manager does not reuse the procedure pm's role text key"
    );

    let declared = role_agents["agents"]
        .as_array()
        .expect("role-agents agents is an array");
    assert!(
        declared
            .iter()
            .any(|agent| agent["key"] == "project_manager"),
        "the project_manager role agent is declared"
    );
    assert!(
        !declared.iter().any(|agent| agent["key"] == "pm"),
        "the work-package role agent does not shadow the pm job key"
    );
}

/// `@verify=PLANDEL.4.1` — served model checks are data-driven from `seed/model-aliases.json`
/// and the retired model alias literal is gone from the role-agent test and README.
#[test]
fn served_models_are_read_from_the_model_alias_policy() {
    let policy = parse(MODEL_ALIASES, "seed/model-aliases.json");
    let served: BTreeSet<&str> = policy["served"]
        .as_array()
        .expect("served model aliases are an array")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert!(!served.is_empty(), "the served alias policy names models");

    let role_agents = parse(ROLE_AGENTS, "seed/role-agents.json");
    let organisation = parse(ORGANISATION, "seed/organisation.json");
    for agent in role_agents["agents"]
        .as_array()
        .expect("role-agents agents is an array")
    {
        let model = agent["model_ref"]
            .as_str()
            .unwrap_or_else(|| panic!("role agent {} names a model_ref", agent["key"]));
        assert!(
            served.contains(model),
            "role agent {} model_ref {model:?} is a served alias",
            agent["key"]
        );
    }
    for role in SIX_ROLES {
        let job = software_job(&organisation, role);
        let model = job["definition"]["model_ref"]
            .as_str()
            .unwrap_or_else(|| panic!("{role} job names a model_ref"));
        assert!(
            served.contains(model),
            "{role} job model_ref {model:?} is a served alias"
        );
    }

    // The retired alias literal must not reappear in the test source or the README. Build the
    // string so this assertion itself carries no literal occurrence.
    let retired = ["claude", "sonnet", "5", "5"].join("-");
    let own = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/work_package_roles.rs"
    ))
    .expect("read this test source");
    let readme = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../seed/processes/README.md"
    ))
    .expect("read seed/processes/README.md");
    assert!(
        !own.contains(&retired),
        "the role-agent test carries no retired model alias literal"
    );
    assert!(
        !readme.contains(&retired),
        "seed/processes/README.md carries no retired model alias literal"
    );
}
