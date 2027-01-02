//! What three accepted ARCH-PRELIM packages delivered, run through the product: the governance
//! procedures (conveyor#3153), the RCDA procedures (conveyor#3155) and the agreement between the
//! architecture roles' instructions and their grants (conveyor#3156).
//!
//! `arch_role_grants`, `arch_adm_content` and `arch_package_content` cover other parts.

use std::collections::BTreeSet;

use crate::arch;

use conveyor_actions::registry;
use conveyor_actions::spec::admitted_by;
use conveyor_domain::organisation::{ReleaseAnatomy, parse_release_anatomy};
use serde_json::{Value, json};

/// The `procedures.create` requests the live procedures were made from.
const PROCEDURES: &str = include_str!(
    "../../../docs/evidence/architecture-buildout/live-acts-prepared-2026-12-23/ADM-G-GAP-05-procedures-create-pr-arch-01-14.json"
);
const ORGANISATION: &str = include_str!("../../../seed/organisation.json");
const ROLE_AGENTS: &str = include_str!("../../../seed/role-agents.json");

const ROLES: [&str; 9] = [
    "architect",
    "domain_architect",
    "enterprise_architect",
    "programme_architect",
    "quality_manager",
    "reviewer",
    "solution_architect",
    "strategic_architect",
    "system_architect",
];

fn parse(document: &str) -> Value {
    serde_json::from_str(document).expect("a delivered JSON document")
}

fn rows<'a>(value: &'a Value, field: &str) -> &'a Vec<Value> {
    value[field]
        .as_array()
        .unwrap_or_else(|| panic!("{field} is not a list"))
}

/// Create one delivered procedure, publish it and read it back by its key.
async fn publish_delivered(f: &arch::Fixture, key: &str, title: &str) {
    let package = parse(PROCEDURES);
    let request = rows(&package, "proposed")
        .iter()
        .map(|entry| &entry["request"])
        .find(|request| request["key"] == key)
        .unwrap_or_else(|| panic!("{key} was not delivered"));
    assert_eq!(request["title"], title, "{key}");
    for field in ["acceptance_criteria", "outputs"] {
        assert!(!rows(request, field).is_empty(), "{key} has no {field}");
    }

    let draft = arch::created(&f.running, "procedures.create", request.clone(), None).await;
    assert_eq!(draft["status"], "draft", "{draft}");
    let id = arch::id_of(&draft);
    let (status, hidden) =
        arch::call(&f.running, "procedures.get", json!({ "key": key }), None).await;
    assert_eq!(status, 404, "a draft is served as the procedure: {hidden}");

    let published = arch::ok(
        &f.running,
        "procedures.publish",
        json!({ "procedure_id": id }),
        None,
    )
    .await;
    assert_eq!(published["status"], "published", "{published}");
    let read = arch::ok(&f.running, "procedures.get", json!({ "key": key }), None).await;
    assert_eq!(read["id"], id.as_str(), "{read}");
    for (field, delivered) in request.as_object().expect("a request object") {
        assert_eq!(&read[field], delivered, "{key}: {field} reads back changed");
    }

    let (status, refused) = arch::call(
        &f.running,
        "procedures.update",
        json!({ "procedure_id": id, "title": "Rewritten" }),
        None,
    )
    .await;
    assert_eq!(status, 409, "a published procedure was edited: {refused}");
    assert_eq!(refused["type"], "procedure.not_draft", "{refused}");

    // The same procedure without its acceptance criteria cannot be published.
    let mut unproven = request.clone();
    unproven["key"] = json!(format!("{key}-unproven"));
    unproven["acceptance_criteria"] = json!([]);
    let draft = arch::created(&f.running, "procedures.create", unproven, None).await;
    let (status, refused) = arch::call(
        &f.running,
        "procedures.publish",
        json!({ "procedure_id": arch::id_of(&draft) }),
        None,
    )
    .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["field"], "acceptance_criteria",
        "{refused}"
    );
}

/// @verify=ARCHPK.60
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_four_governance_procedures_publish_with_their_acceptance() {
    let f = arch::fixture().await;
    for (key, title) in [
        ("pr-arch-11", "Compliance review"),
        ("pr-arch-12", "Waiver and PDCA review calendar"),
        ("pr-arch-13", "Phase advance"),
        ("pr-arch-14", "Board lifecycle"),
    ] {
        publish_delivered(&f, key, title).await;
    }
}

/// @verify=ARCHPK.61
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_two_rcda_procedures_publish_with_their_acceptance() {
    let f = arch::fixture().await;
    for (key, title) in [
        ("pr-arch-09", "RCDA decision cycle"),
        ("pr-arch-10", "Architecture runway"),
    ] {
        publish_delivered(&f, key, title).await;
    }
}

/// The seeded active job of a role, parsed as the release a run uses.
fn seeded_release(organisation: &Value, role: &str) -> ReleaseAnatomy {
    let job = rows(organisation, "jobs")
        .iter()
        .find(|job| job["key"] == role && job["status"] == "active")
        .unwrap_or_else(|| panic!("{role} is no active seeded job"));
    parse_release_anatomy(&json!({ "anatomy": job["definition"] }))
        .unwrap_or_else(|error| panic!("the {role} release does not parse: {error:?}"))
}

/// The dotted action names in a piece of role text.
fn actions_in(role_text: &str) -> BTreeSet<&str> {
    role_text
        .split(|c: char| !(c.is_ascii_lowercase() || c == '_' || c == '.'))
        .map(|word| word.trim_matches('.'))
        .filter(|word| word.contains('.'))
        .collect()
}

/// A run may call an action when the release grants it and the ceiling covers its effect, which is
/// the tool broker's rule.
///
/// @verify=ARCHPK.62
#[test]
fn each_architecture_role_holds_exactly_what_its_instructions_name() {
    let organisation = parse(ORGANISATION);
    let role_texts = parse(ROLE_AGENTS)["role_text"].clone();
    for role in ROLES {
        let release = seeded_release(&organisation, role);
        let role_text = role_texts[role]
            .as_str()
            .unwrap_or_else(|| panic!("{role} has no instructions"));
        let (may, must_not) = role_text
            .split_once("You must not call")
            .unwrap_or_else(|| panic!("{role} is told of no limit"));

        let named: BTreeSet<&str> = actions_in(may)
            .into_iter()
            .filter(|action| action.starts_with("architecture."))
            .collect();
        let held: BTreeSet<&str> = registry()
            .iter()
            .filter(|action| action.name.starts_with("architecture."))
            .filter(|action| {
                release
                    .enabled_grant(&action.name)
                    .is_some_and(|grant| admitted_by(action.effect, grant.max_side_effect))
            })
            .map(|action| &*action.name)
            .collect();
        assert_eq!(held, named, "{role}: grants and instructions differ");

        let forbidden = actions_in(must_not);
        assert!(!forbidden.is_empty(), "{role} is told of no limit");
        for action in forbidden {
            assert!(
                release.enabled_grant(action).is_none(),
                "{role} holds {action}, which its instructions forbid"
            );
        }
    }

    // The architect requests a contract and leaves the decision to the board.
    let architect = seeded_release(&organisation, "architect");
    assert!(
        architect
            .enabled_grant("architecture.contracts_request")
            .is_some()
    );
    for decision in [
        "architecture.artifacts_approve",
        "architecture.contracts_approve",
        "architecture.board_decide",
    ] {
        assert!(architect.enabled_grant(decision).is_none(), "{decision}");
    }
}
