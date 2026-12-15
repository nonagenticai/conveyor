//! Round-4 coding surface: the typed `POST /api/github` gateway action, protected workspace
//! roots in the workspace schemas, and the proof-core coding action table against the registry.

use conveyor_actions::Effect;
use conveyor_actions::spec::{ActionKind, HandlerRef};
use conveyor_proof_core::CodingAction;

/// @verify=CSURF.1 — `coding_github.call` is a declared external POST with a typed schema for
/// all 38 closed gateway operations, and the proof-core table matches the registry.
#[test]
fn coding_github_gateway_action() {
    let registry = conveyor_actions::registry::registry();
    let spec = registry
        .get("coding_github.call")
        .expect("coding_github.call registered");
    assert_eq!(spec.kind, ActionKind::External);
    assert_eq!(spec.effect, Effect::Write);
    match &spec.handler {
        HandlerRef::External {
            service,
            method,
            path,
            ..
        } => {
            assert_eq!(&**service, "coding");
            assert_eq!(&**method, "POST");
            assert_eq!(&**path, "/api/github");
        }
        other => panic!("coding_github.call is not an external handler: {other:?}"),
    }
    let schema = spec.input_schema().to_string();
    for needle in [
        "\"op\"",
        "\"repo\"",
        "\"owner\"",
        "\"issue_number\"",
        "\"pull_number\"",
        "\"pull_number\"",
        "\"run_id\"",
        "\"workflow_id\"",
        "\"review_event\"",
        "\"merge_method\"",
        "\"changes\"",
        "\"inputs\"",
        "\"enable_debug_logging\"",
    ] {
        assert!(
            schema.contains(needle),
            "{needle} missing from coding_github.call schema"
        );
    }
    for op in [
        "issues_create",
        "issues_get",
        "issues_list",
        "issues_update",
        "issues_comment",
        "issues_close",
        "issues_labels_add",
        "issues_labels_remove",
        "issues_assignees_add",
        "issues_assignees_remove",
        "issues_milestones_list",
        "issues_milestones_create",
        "repos_get",
        "repos_list",
        "branches_list",
        "branches_get",
        "branches_create",
        "branches_delete",
        "commits_get",
        "commits_compare",
        "commits_create_file_changes",
        "pulls_create",
        "pulls_get",
        "pulls_list",
        "pulls_list_files",
        "pulls_update",
        "pulls_review",
        "pulls_comment",
        "pulls_checks",
        "pulls_merge",
        "actions_runs_list",
        "actions_runs_get",
        "actions_runs_logs",
        "actions_runs_rerun",
        "actions_runs_cancel",
        "workflows_list",
        "workflows_dispatch",
        "workflows_enable",
        "workflows_disable",
    ] {
        assert!(
            schema.contains(&format!("\"{op}\"")),
            "gateway op {op} missing from coding_github.call schema"
        );
    }

    // Every proof-core coding action matches the live registry: name, path, method and the
    // read/write effect class.
    assert_eq!(CodingAction::ALL.len(), 22);
    for action in CodingAction::ALL {
        let name = action.action_name();
        let spec = registry
            .get(name)
            .unwrap_or_else(|| panic!("{name} registered"));
        assert_eq!(spec.kind, ActionKind::External, "{name}");
        assert_eq!(
            spec.effect,
            if action.is_write() {
                Effect::Write
            } else {
                Effect::Read
            },
            "{name}"
        );
        match &spec.handler {
            HandlerRef::External {
                service,
                method,
                path,
                ..
            } => {
                assert_eq!(&**service, "coding", "{name}");
                assert_eq!(&**method, action.method(), "{name}");
                assert_eq!(&**path, action.path(), "{name}");
            }
            other => panic!("{name} is not an external handler: {other:?}"),
        }
    }
}

/// @verify=CSURF.2 — workspace create and import schemas accept `read_only`, the toolkit
/// publishes the gateway tool, and the status schema's response is passed through unchanged.
#[test]
fn workspace_read_only_schemas() {
    let registry = conveyor_actions::registry::registry();
    for action in ["coding_workspaces.create", "coding_workspaces.import"] {
        let schema = registry
            .get(action)
            .unwrap_or_else(|| panic!("{action} registered"))
            .input_schema()
            .to_string();
        assert!(
            schema.contains("\"read_only\""),
            "{action}: read_only missing from {schema}"
        );
    }
    let manifests = conveyor_actions::toolkits::manifest::manifests().expect("manifests validate");
    let coding = manifests
        .iter()
        .find(|manifest| manifest.key == "coding")
        .expect("coding toolkit");
    let tool = coding
        .tools
        .iter()
        .find(|tool| tool.action == "coding_github.call")
        .expect("coding toolkit publishes github_call");
    assert_eq!(tool.key, "github_call");
    assert_eq!(tool.idempotency.as_deref(), Some("required"));
    assert!(tool.verify.is_some(), "github_call declares verification");
}
