//! R20-R of the research capability (conveyor#3423): the released canonical JSON/hash profile.
//!
//! `conveyor-store` integration suite `research_hash_profile`.
//!
//! @verify=R20.18 the canonical-hash profile id and version are pinned in the snapshot,
//! analysis-manifest and output-manifest hashes and its conformance fixtures pass.

use conveyor_domain::TenantId;
use conveyor_store::research_analysis::{ManifestParts, ResearchAnalysisSpecRow, build_manifest};
use conveyor_store::research_hash_profile::{
    PROFILE_ID, PROFILE_VERSION, fixtures, hash_value, pin, profile_hash, run_conformance_fixtures,
    verify, verify_profile,
};
use serde_json::json;
use uuid::Uuid;

#[test]
fn the_conformance_fixtures_pass_and_the_profile_is_pinned() {
    let checked = run_conformance_fixtures().expect("every conformance fixture passes");
    assert_eq!(checked, fixtures().len());
    assert_eq!(fixtures().len(), 6);
    assert_eq!(PROFILE_ID, "conveyor.research.canonical_hash");
    assert_eq!(PROFILE_VERSION, 1);
    assert_eq!(
        pin(),
        json!({"id": PROFILE_ID, "version": PROFILE_VERSION}),
        "the pin names the id and version"
    );
    assert!(verify_profile(PROFILE_ID, PROFILE_VERSION));
    assert!(!verify_profile(PROFILE_ID, PROFILE_VERSION + 1));
    assert!(!verify_profile("other.profile", PROFILE_VERSION));
    assert_eq!(profile_hash().len(), 64);
    assert_eq!(
        profile_hash(),
        profile_hash(),
        "the profile hash is deterministic"
    );
}

#[test]
fn hashes_are_canonical_and_verification_detects_a_mismatch_or_unknown_profile() {
    let left = json!({"b": 2, "a": 1});
    let right = json!({"a": 1, "b": 2});
    assert_eq!(hash_value(&left).sha256, hash_value(&right).sha256);
    assert_eq!(hash_value(&left).canonical_bytes, "{\"a\":1,\"b\":2}".len());
    assert_ne!(
        hash_value(&json!([3, 1, 2])).sha256,
        hash_value(&json!([1, 2, 3])).sha256
    );

    let expected = hash_value(&left).sha256;
    let verified = verify(&left, PROFILE_ID, PROFILE_VERSION, Some(&expected))
        .expect("a known profile verifies");
    assert!(verified.verified);
    assert!(verified.matches);
    assert_eq!(verified.conformance_fixtures, 6);

    let drifted = verify(&left, PROFILE_ID, PROFILE_VERSION, Some(&"0".repeat(64)))
        .expect("the profile still verifies the fixtures");
    assert!(!drifted.verified);
    assert!(!drifted.matches);

    let unknown = verify(&left, "other.profile", 1, Some(&expected));
    assert!(unknown.is_err(), "an unknown profile is refused");
    let old_version = verify(&left, PROFILE_ID, PROFILE_VERSION + 1, Some(&expected));
    assert!(
        old_version.is_err(),
        "an unknown profile version is refused"
    );
}

#[test]
fn the_analysis_manifest_pins_the_hash_profile() {
    let spec = ResearchAnalysisSpecRow {
        id: Uuid::from_u128(1),
        project_id: Uuid::from_u128(2),
        protocol_version_id: None,
        method: "meta_analysis".to_owned(),
        use_mode: "exploratory".to_owned(),
        estimand: "pooled effect".to_owned(),
        parameters: json!({"studies": []}),
        inputs: json!([]),
        tolerance: json!({"relative": 1e-9, "absolute": 1e-12}),
        canonical_hash: "a".repeat(64),
        created_by: None,
        created_at: chrono::Utc::now(),
    };
    let manifest = build_manifest(&spec, &ManifestParts::default());
    assert_eq!(manifest["hash_profile"], pin());
    let _ = TenantId::from_uuid(Uuid::from_u128(3)).expect("tenant type reachable");
}
