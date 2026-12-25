//! Every role playbook's `allowed-actions` names a real, machine-grantable action.
//!
//! #781: the role playbooks act through `/api/actions/<name>/invocations` with the session
//! bearer. An action name in a playbook is a claim on the registry, and a wrong one fails only
//! live: `404`/`422` for a name the registry does not have, `403 action-forbidden` for one the
//! machine floor closes however the tenant grants it. This test reads the playbooks and checks
//! both, so a failure names the file and the action instead of a live call.
//!
//! The live half (P4.2) is the bearer probe. It needs the tenant's stored grant set:
//!
//! ```bash
//! conveyor auth token --tenant nonagentic
//! TOKEN=$(cat ~/.conveyor/nonagentic.token)
//! for action in development_projects.get documents.get; do
//!   curl -s -o /dev/null -w "%{http_code} $action\n" \
//!     -X POST "$CONVEYOR_URL/api/actions/$action/invocations" \
//!     -H "Authorization: Bearer $TOKEN" -H 'content-type: application/json' \
//!     -d '{"input":{}}'
//! done
//! ```
//!
//! A `403` is a missing grant — one `channels.policy_set` call, which is a person's act (the
//! `channels` resource is closed to every machine) — never a playbook edit. Any other status
//! proves the route and the grant.

use std::fs;
use std::path::{Path, PathBuf};

/// The playbooks that must declare their action set. The `issue-*` skills act through git and
/// `gh`, not the action route, and are deliberately not here.
const ROLE_PLAYBOOKS: [&str; 21] = [
    "benefits-manager",
    "business-analyst",
    "delivery-unit",
    "kanban-coach",
    "kata",
    "operations",
    "pmo-lead",
    "programme-architect",
    "programme-manager",
    "programme-sync",
    "project-manager",
    "quality-manager",
    "release-manager",
    "solution-architect",
    "standards-author",
    "strategy-architect",
    "architecture-maturity",
    "architecture-rcda",
    "architecture-board-operation",
    "artifact-taxonomy",
    "principles-author",
];

fn skills_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(".claude")
        .join("skills")
}

/// The `allowed-actions` list in a skill's YAML frontmatter; empty when the key is absent.
fn allowed_actions(text: &str) -> Result<Vec<String>, String> {
    let rest = text
        .strip_prefix("---\n")
        .ok_or("the file does not start with a `---` frontmatter block")?;
    let (yaml, _) = rest
        .split_once("\n---")
        .ok_or("the frontmatter block is not closed")?;
    // #1769: parsed as a dynamic value. `serde_saphyr` has no `Value` of its own, so the
    // self-describing YAML is read into `serde_json::Value`; the frontmatter keys are strings,
    // which is exactly the shape JSON represents, and the assertions below are unchanged in
    // meaning (key `allowed-actions`, its entries as strings).
    let value: serde_json::Value = serde_saphyr::from_str(yaml)
        .map_err(|error| format!("the frontmatter is not YAML: {error}"))?;
    let mapping = value
        .as_object()
        .ok_or("the frontmatter is not a mapping")?;
    let Some(entries) = mapping.get("allowed-actions") else {
        return Ok(Vec::new());
    };
    let sequence = entries
        .as_array()
        .ok_or("`allowed-actions` is not a list")?;
    sequence
        .iter()
        .map(|entry| {
            entry
                .as_str()
                .map(str::to_owned)
                .ok_or_else(|| "an `allowed-actions` entry is not a string".to_owned())
        })
        .collect()
}

/// The reasons a machine caller cannot honour these names; empty when every one is grantable.
fn violations(actions: &[String]) -> Vec<String> {
    let registry = conveyor_actions::registry::registry();
    let mut found = Vec::new();
    for action in actions {
        match registry.get(action) {
            None => found.push(format!("{action}: not in the action registry")),
            Some(spec) if spec.machine_forbidden() => found.push(format!(
                "{action}: machine-forbidden (the scope/resource floor closes it to every \
                 machine channel)"
            )),
            Some(_) => {}
        }
    }
    found
}

/// @verify=YAMLFIX.4 — every role playbook's frontmatter is read as a dynamic mapping by the
/// replacement parser into `serde_json::Value`, and the `allowed-actions` keys/values are asserted
/// against the registry exactly as before; no test names a `serde_yaml` type.
#[test]
fn every_role_playbook_names_only_machine_grantable_actions() {
    let root = skills_root();
    let mut problems = Vec::new();
    for name in ROLE_PLAYBOOKS {
        let path = root.join(name).join("SKILL.md");
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) => {
                problems.push(format!("{}: {error}", path.display()));
                continue;
            }
        };
        match allowed_actions(&text) {
            Ok(actions) if actions.is_empty() => {
                problems.push(format!("{}: declares no `allowed-actions`", path.display()));
            }
            Ok(actions) => {
                for violation in violations(&actions) {
                    problems.push(format!("{}: {violation}", path.display()));
                }
            }
            Err(error) => problems.push(format!("{}: {error}", path.display())),
        }
    }
    assert!(
        problems.is_empty(),
        "role playbooks must name machine-grantable actions:\n{}",
        problems.join("\n")
    );
}

/// The negative controls: an unknown name and a machine-forbidden one are both caught, so the
/// test above is known to be able to fail.
#[test]
fn an_unknown_action_and_a_forbidden_action_are_both_caught() {
    let unknown = violations(&["development_projects.not_an_action".to_owned()]);
    assert_eq!(unknown.len(), 1, "{unknown:?}");
    assert!(
        unknown[0].contains("not in the action registry"),
        "{unknown:?}"
    );

    let forbidden = violations(&["lessons.review".to_owned()]);
    assert_eq!(forbidden.len(), 1, "{forbidden:?}");
    assert!(forbidden[0].contains("machine-forbidden"), "{forbidden:?}");
}

/// #849: the Python recorder is retired from every role playbook. A playbook that names it shows
/// the session a route the machine principal does not have (no bearer, no grant) and hides the
/// action that actually exists, so the guard is a test rather than a sentence.
#[test]
fn no_role_playbook_names_the_python_record_tool() {
    let root = skills_root();
    let mut problems = Vec::new();
    for name in ROLE_PLAYBOOKS {
        let path = root.join(name).join("SKILL.md");
        match fs::read_to_string(&path) {
            Ok(text) if text.contains("scripts/programme-record.py") => problems.push(format!(
                "{}: names the retired Python act; use /api/actions with the session bearer",
                path.display()
            )),
            Ok(_) => {}
            Err(error) => problems.push(format!("{}: {error}", path.display())),
        }
    }
    assert!(
        problems.is_empty(),
        "no role playbook may name the Python recorder:\n{}",
        problems.join("\n")
    );
}

/// C-U7 (#3162): the `strategy-architect` allowlist families — authoring and link actions only.
const STRATEGY_ARCHITECT_PREFIXES: [&str; 6] = [
    "models.",
    "architecture.artifacts_",
    "strategy.",
    "trace_links.",
    "capabilities.",
    "value_streams.",
];
const STRATEGY_ARCHITECT_EXACT: [&str; 5] = [
    "model_elements.create",
    "model_relationships.create",
    "campaign.create",
    "benefits.trace",
    "trace_links.view",
];

/// Whether an action name carries an approve/decide verb in any dot segment — the acts this
/// role must never hold (`architecture.board_decide`, `architecture.artifacts_approve`,
/// `strategy.claim.approve`, …).
fn is_approval_or_decision(action: &str) -> bool {
    action
        .split('.')
        .any(|segment| segment.contains("approv") || segment.contains("decid"))
}

/// Violations for the strategy-architect allowlist: unknown or machine-forbidden names, names
/// outside the declared action families, and any approve/decide action. Each failure names the
/// action.
fn strategy_architect_violations(actions: &[String]) -> Vec<String> {
    let mut found = violations(actions);
    for action in actions {
        let in_family = STRATEGY_ARCHITECT_EXACT.contains(&action.as_str())
            || STRATEGY_ARCHITECT_PREFIXES
                .iter()
                .any(|prefix| action.starts_with(prefix));
        if !in_family {
            found.push(format!(
                "{action}: outside the strategy-architect action families"
            ));
        }
        if is_approval_or_decision(action) {
            found.push(format!(
                "{action}: forbidden approve/decide action in the strategy-architect allowlist"
            ));
        }
    }
    found
}

/// @verify=CU7.1 — the skill allowlist admits the declared authoring/link families and no
/// approve/decide action.
#[test]
fn cu6_strategy_architect_allowlist() {
    let path = skills_root().join("strategy-architect").join("SKILL.md");
    let text =
        fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    let actions =
        allowed_actions(&text).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    assert!(
        !actions.is_empty(),
        "strategy-architect declares no `allowed-actions`"
    );
    let problems = strategy_architect_violations(&actions);
    assert!(
        problems.is_empty(),
        "strategy-architect allowlist must name only machine-grantable authoring/link actions:\n{}",
        problems.join("\n")
    );

    let required_families: [&str; 10] = [
        "models.",
        "model_elements.create",
        "model_relationships.create",
        "architecture.artifacts_",
        "strategy.",
        "campaign.create",
        "trace_links.",
        "benefits.trace",
        "capabilities.",
        "value_streams.",
    ];
    for family in required_families {
        let present = actions
            .iter()
            .any(|action| action == family || action.starts_with(family));
        assert!(
            present,
            "strategy-architect allowlist names no action from the required family `{family}`"
        );
    }
    assert!(
        !actions.iter().any(|action| is_approval_or_decision(action)),
        "strategy-architect allowlist must hold no approve/decide action"
    );
}

/// @verify=CU7.2 — a temporary allowlist carrying an approval/decision action fails naming it.
#[test]
fn cu6_forbidden_approval_rejected() {
    let temp = vec![
        "models.get".to_owned(),
        "architecture.board_decide".to_owned(),
        "strategy.claim.approve".to_owned(),
    ];
    let problems = strategy_architect_violations(&temp);
    let joined = problems.join("\n");
    assert!(
        joined.contains("architecture.board_decide"),
        "the refusal must name architecture.board_decide: {joined}"
    );
    assert!(
        joined.contains("strategy.claim.approve"),
        "the refusal must name strategy.claim.approve: {joined}"
    );
    assert!(
        joined.contains("forbidden approve/decide action"),
        "the refusal must state the approve/decide rule: {joined}"
    );

    let clean = vec![
        "models.get".to_owned(),
        "model_elements.create".to_owned(),
        "campaign.create".to_owned(),
        "benefits.trace".to_owned(),
    ];
    assert!(
        strategy_architect_violations(&clean).is_empty(),
        "a clean allowlist from the declared families must pass"
    );
}
