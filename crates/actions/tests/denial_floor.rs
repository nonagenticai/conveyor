//! The channel admin matrix reports the whole machine-denied floor (#3460).
//!
//! The reporting floor (`denial`, which feeds `matrix` and the `channels.policy_set` refusal)
//! must agree with the runtime floor (`ActionSpec::machine_forbidden`): an action carrying a
//! `MACHINE_DENIED_SCOPES` scope is reported `grantable=false` with its denial reason, so a
//! tenant admin is never told an action is grantable when the runtime will refuse it.

use std::collections::BTreeMap;

use conveyor_actions::channel::connectors;
use conveyor_actions::control::channels::{denial, matrix};

/// @verify=denialfloor.1 — a `lessons:review`-scoped action reports its denial in the matrix.
#[test]
fn a_lessons_review_action_reports_its_denial_in_the_matrix() {
    // Measured 2026-12-22: `lessons.review` and `lessons.promote` declared
    // `scopes = ["lessons:review"]` and the runtime refused them (`machine_forbidden`),
    // yet the admin matrix reported `grantable=true denial=-`. The reporting floor must
    // show the denial the runtime already enforces.
    let overrides = BTreeMap::new();
    let mut rows = 0;
    for connector in connectors::machine_kinds() {
        for group in matrix(connector, &overrides) {
            for action in group.actions {
                if action.action != "lessons.review" {
                    continue;
                }
                rows += 1;
                assert!(
                    !action.grantable,
                    "lessons.review must not be grantable to a machine channel"
                );
                assert!(
                    action.denial.is_some(),
                    "lessons.review must carry its denial reason"
                );
                assert!(!action.allowed, "lessons.review must not be allowed");
            }
        }
    }
    assert!(
        rows > 0,
        "lessons.review is absent from every machine matrix"
    );
}

/// @verify=denialfloor.2 — the reporting floor agrees with the runtime floor for every denied scope.
#[test]
fn every_machine_denied_scope_reports_a_denial_and_is_machine_forbidden() {
    // The reporting floor (`denial`, which feeds the matrix and the `channels.policy_set`
    // refusal) must agree with the runtime floor (`ActionSpec::machine_forbidden`): every
    // registry action carrying a MACHINE_DENIED_SCOPES scope reports a denial. The guard
    // at the end fails the test if the registry ever holds no such action.
    let mut carrying = 0;
    for spec in conveyor_actions::registry().iter() {
        let carries_denied_scope = spec
            .scopes
            .iter()
            .any(|scope| conveyor_actions::channel::is_denied_scope(scope.as_str()));
        if !carries_denied_scope {
            continue;
        }
        carrying += 1;
        let reason = denial(spec).unwrap_or_else(|| {
            panic!(
                "{} carries a machine-denied scope but the matrix reports it grantable",
                spec.name
            )
        });
        assert!(
            spec.machine_forbidden(),
            "the runtime and the reporting floor disagree on {}",
            spec.name
        );
        assert!(
            !reason.is_empty(),
            "{} has an empty denial reason",
            spec.name
        );
    }
    assert!(
        carrying > 0,
        "no registry action carries a machine-denied scope; the test is vacuous"
    );
}
