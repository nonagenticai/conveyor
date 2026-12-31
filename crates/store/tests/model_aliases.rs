//! Served model-alias drift check (conveyor#3077).
//!
//! `seed/model-aliases.json` mirrors the estate inference-router's providers configmap, whose
//! served aliases are `local-llm`, the tiers `small`, `medium`, `large` and `extra-large`, and the
//! older names `tier-low`, `tier-flash`, `tier-medium` and `tier-high`. The seed mirror and this canonical
//! set move together; a missing or extra alias fails here.

/// @verify=SEEDALIAS.1 — the seed served aliases match the router/configmap served set, including
/// the small/medium/large/extra-large tiers and the retained local-llm/tier-* aliases.
#[test]
fn seed_model_aliases_match_the_router_served_set() {
    let mut served =
        conveyor_store::test_tenant::served_aliases().expect("the served alias policy parses");
    served.sort();
    let mut expected = vec![
        "local-llm",
        "tier-low",
        "tier-flash",
        "tier-medium",
        "tier-high",
        "small",
        "medium",
        "large",
        "extra-large",
    ];
    expected.sort();
    assert_eq!(
        served, expected,
        "seed/model-aliases.json drifted from the router providers configmap served set"
    );
    for alias in ["small", "medium", "large", "extra-large", "local-llm"] {
        assert!(
            served.iter().any(|candidate| candidate == alias),
            "{alias} must remain a served alias"
        );
    }
}
