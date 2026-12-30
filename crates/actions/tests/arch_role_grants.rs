//! Each of 17 preliminary architecture actions is held by exactly the seeded roles that own it
//! (conveyor#3156). The other `architecture.*` actions are not judged here.
//!
//! The seeded job definitions are run through the release parser, and each action is judged by the
//! rule the tool broker applies to a run: the release grants the operation, and the grant's
//! ceiling covers the effect the action is registered with.

use std::collections::BTreeSet;

use conveyor_actions::registry;
use conveyor_actions::spec::admitted_by;
use conveyor_domain::organisation::{ReleaseAnatomy, parse_release_anatomy};
use serde_json::{Value, json};

const ORGANISATION: &str = include_str!("../../../seed/organisation.json");

const DESIGNERS: [&str; 2] = ["architect", "enterprise_architect"];
const BOARD_READERS: [&str; 8] = [
    "architect",
    "domain_architect",
    "enterprise_architect",
    "programme_architect",
    "quality_manager",
    "reviewer",
    "solution_architect",
    "system_architect",
];
const PROFILE_READERS: [&str; 7] = [
    "architect",
    "domain_architect",
    "enterprise_architect",
    "programme_architect",
    "solution_architect",
    "strategic_architect",
    "system_architect",
];
const WAIVER_READERS: [&str; 7] = [
    "architect",
    "domain_architect",
    "enterprise_architect",
    "programme_architect",
    "quality_manager",
    "solution_architect",
    "system_architect",
];
const ASSESSMENT_READERS: [&str; 3] = ["architect", "enterprise_architect", "quality_manager"];

/// Each preliminary architecture action and the only roles that may use it.
const OWNERS: [(&str, &[&str]); 17] = [
    ("architecture.profile_get", &PROFILE_READERS),
    ("architecture.profile_tailor", &DESIGNERS),
    ("architecture.maturity_assess", &DESIGNERS),
    ("architecture.maturity_plan", &DESIGNERS),
    ("architecture.maturity_list", &ASSESSMENT_READERS),
    ("architecture.skills_assess", &DESIGNERS),
    ("architecture.skills_list", &ASSESSMENT_READERS),
    ("architecture.types_create", &DESIGNERS),
    ("architecture.board_open", &DESIGNERS),
    ("architecture.board_sit_open", &DESIGNERS),
    ("architecture.board_get", &BOARD_READERS),
    ("architecture.board_list", &BOARD_READERS),
    ("architecture.board_decide", &["reviewer"]),
    ("architecture.board_sit_decide", &["reviewer"]),
    ("architecture.waivers_list", &WAIVER_READERS),
    ("architecture.waivers_renew", &["quality_manager"]),
    ("architecture.waivers_close", &["quality_manager"]),
];

/// Every active seeded job an agent runs, with its definition parsed as a release.
fn seeded_releases() -> Vec<(String, ReleaseAnatomy)> {
    let organisation: Value = serde_json::from_str(ORGANISATION).expect("the seeded organisation");
    organisation["jobs"]
        .as_array()
        .expect("the seeded jobs")
        .iter()
        .filter(|job| {
            job["status"] == "active" && job["definition"]["executor_kind"] == "internal_agent"
        })
        .map(|job| {
            let key = job["key"].as_str().expect("a job key").to_owned();
            let release = parse_release_anatomy(&json!({ "anatomy": job["definition"] }))
                .unwrap_or_else(|error| panic!("the {key} release does not parse: {error:?}"));
            (key, release)
        })
        .collect()
}

/// Whether a run of this release may call the action: the broker's grant and ceiling rule.
fn may_call(release: &ReleaseAnatomy, action: &str) -> bool {
    let effect = registry()
        .get(action)
        .unwrap_or_else(|| panic!("{action} is not a registered action"))
        .effect;
    release
        .enabled_grant(action)
        .is_some_and(|grant| admitted_by(effect, grant.max_side_effect))
}

/// @verify=ARCHPK.1
#[test]
fn the_seeded_architecture_roles_hold_only_their_own_actions() {
    let releases = seeded_releases();
    for (action, owners) in OWNERS {
        let holders: BTreeSet<&str> = releases
            .iter()
            .filter(|(_, release)| may_call(release, action))
            .map(|(key, _)| key.as_str())
            .collect();
        let expected: BTreeSet<&str> = owners.iter().copied().collect();
        assert_eq!(holders, expected, "the roles that may call {action}");
    }
}
