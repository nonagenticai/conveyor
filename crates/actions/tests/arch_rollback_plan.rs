//! The recorded rollback plan of the `business_capability` drop (conveyor#3165), exactly as
//! delivered, put through the rule that the deploy gate and `development_projects.rollback` use.

use conveyor_domain::development::{RollbackBoundary, Step, validate_evidence};
use conveyor_store::migrate::MIGRATOR;
use serde_json::Value;

const PLAN: &str = include_str!(
    "../../../docs/evidence/architecture-buildout/du4-drop-business-capability/rollback-plan.json"
);

fn plan() -> Value {
    serde_json::from_str(PLAN).expect("the delivered plan")
}

fn generation(release: &Value) -> i64 {
    release["migration_generation"]
        .as_i64()
        .unwrap_or_else(|| panic!("a schema generation: {release}"))
}

fn digest(value: &Value) -> &str {
    let digest = value
        .as_str()
        .unwrap_or_else(|| panic!("an image digest: {value}"));
    let hex = digest.strip_prefix("sha256:").expect("a sha256 digest");
    assert!(
        hex.len() == 64 && hex.chars().all(|digit| digit.is_ascii_hexdigit()),
        "{digest}"
    );
    digest
}

/// The product accepts the file without any addition, and refuses it without a prior digest: the
/// state it was delivered in.
///
/// @verify=ARCHPK.124
#[test]
fn the_delivered_drop_plan_is_a_valid_rollback_step_as_it_stands() {
    let delivered = plan();
    validate_evidence(Step::RollbackPlan, &delivered).expect("the delivered plan is accepted");
    let boundary = RollbackBoundary::decide(
        delivered["backward_compatible"]
            .as_bool()
            .expect("a boundary"),
        delivered["restore_path"].as_str(),
    )
    .expect("a complete boundary");
    assert!(!boundary.application_only(), "{boundary:?}");

    let mut without = plan();
    without
        .as_object_mut()
        .expect("a JSON object")
        .remove("prior_digest");
    let refused = validate_evidence(Step::RollbackPlan, &without)
        .expect_err("a plan without the prior image is refused");
    assert!(refused.to_string().contains("prior_digest"), "{refused}");
}

/// The plan names the migration the product really runs, and two releases on either side of it.
///
/// @verify=ARCHPK.125
#[test]
fn the_drop_plan_names_the_migration_and_the_releases_around_it() {
    let plan = plan();
    let version = plan["migration_version"].as_i64().expect("a version");
    let migration = MIGRATOR
        .iter()
        .find(|migration| migration.version == version)
        .unwrap_or_else(|| panic!("the product has no migration {version}"));
    assert_eq!(
        plan["migration_description"].as_str(),
        Some(&*migration.description)
    );
    let sql = migration.sql.as_str();
    assert!(sql.contains("DROP TABLE business_capability;"), "{version}");

    let (prior, deployed) = (&plan["prior"], &plan["deployed"]);
    assert!(generation(prior) < version && version <= generation(deployed));
    for release in [prior, deployed] {
        let held = generation(release);
        assert!(
            MIGRATOR.iter().any(|migration| migration.version == held),
            "the product has no migration {held}"
        );
    }
    assert_eq!(digest(&plan["prior_digest"]), digest(&prior["digest"]));
    assert_ne!(digest(&prior["digest"]), digest(&deployed["digest"]));
    assert_eq!(plan["deploy_executed"], true);
    assert_eq!(
        plan["tested"], false,
        "no restore of this drop was ever exercised"
    );
}
