//! R17-A of the research capability (conveyor#3423): profile ⇄ capability-pack method
//! entitlement, the business/AHTAPol/CS/legal profile repairs and the AHTAPol role mappings.
//!
//! `cargo test -p conveyor-store --test integration research_r17_profiles`.
//!
//! @verify=R17.1 every enabled method of every seeded research profile is provided by at least
//! one of its enabled packs; the business profile accepts `uncertain` screening; every
//! `role_mappings` entry resolves to a seeded department and job; every profile accepts
//! `journal_article` and `preprint` sources.

use conveyor_store::research_pack::packs_for_method;
use conveyor_store::research_profile::{check_screening_decision, check_source_kind};
use conveyor_store::seed_organisation::{
    AHTAPOL_HTA_PROFILE_KEY, BUSINESS_RESEARCH_PROFILE_KEY, CS_RESEARCH_PROFILE_KEY,
    LEGAL_RESEARCH_PROFILE_KEY, ahtapol_hta_profile_definition,
    business_research_profile_definition, research_profile_seed_spec,
};
use serde_json::Value;

const ORGANISATION: &str = include_str!("../../../seed/organisation.json");

fn organisation() -> Value {
    serde_json::from_str(ORGANISATION).expect("seed/organisation.json parses")
}

/// The four seeded research profiles, loaded through the seed spec the installer uses.
fn profile_definitions() -> [(&'static str, Value); 4] {
    [
        LEGAL_RESEARCH_PROFILE_KEY,
        BUSINESS_RESEARCH_PROFILE_KEY,
        AHTAPOL_HTA_PROFILE_KEY,
        CS_RESEARCH_PROFILE_KEY,
    ]
    .map(|key| {
        let spec = research_profile_seed_spec(key).unwrap_or_else(|| panic!("{key}: seeded spec"));
        (key, spec.definition)
    })
}

/// R17.1 — every enabled method of every seeded research profile names at least one pack the
/// profile enables (derived from the pack catalogue, not a second hand-kept mapping).
#[test]
fn every_enabled_method_is_provided_by_an_enabled_pack() {
    for (key, definition) in profile_definitions() {
        let packs: Vec<&str> = definition["enabled_packs"]
            .as_array()
            .unwrap_or_else(|| panic!("{key}: enabled_packs array"))
            .iter()
            .map(|pack| {
                pack.as_str()
                    .unwrap_or_else(|| panic!("{key}: enabled pack key string"))
            })
            .collect();
        for method in definition["enabled_methods"]
            .as_array()
            .unwrap_or_else(|| panic!("{key}: enabled_methods array"))
        {
            let method = method
                .as_str()
                .unwrap_or_else(|| panic!("{key}: enabled method string"));
            let providers = packs_for_method(method);
            assert!(
                providers.iter().any(|pack| packs.contains(pack)),
                "{key}: enabled method {method} is provided by {providers:?}, but enabled_packs \
                 is {packs:?}"
            );
        }
    }
}

/// R17.1 — the business profile accepts `uncertain` as a screening decision.
#[test]
fn business_screening_accepts_uncertain() {
    let business = business_research_profile_definition();
    let decisions = business["screening"]["decisions"]
        .as_array()
        .expect("the business profile declares its screening decisions");
    assert!(
        decisions.iter().any(|decision| decision == "uncertain"),
        "the business screening decisions include uncertain: {decisions:?}"
    );
    assert!(
        check_screening_decision(&business, "uncertain").is_ok(),
        "the business profile accepts an uncertain screening decision"
    );
}

/// R17.1 — every `role_mappings` entry in the business and AHTAPol profiles names a department
/// and job the seed organisation actually places in that industry.
#[test]
fn role_mappings_resolve_to_seeded_departments_and_jobs() {
    let doc = organisation();
    let departments = doc["departments"].as_array().expect("departments");
    let jobs = doc["jobs"].as_array().expect("jobs");
    for (key, definition) in [
        (
            BUSINESS_RESEARCH_PROFILE_KEY,
            business_research_profile_definition(),
        ),
        (AHTAPOL_HTA_PROFILE_KEY, ahtapol_hta_profile_definition()),
    ] {
        let mappings = definition["role_mappings"]
            .as_object()
            .unwrap_or_else(|| panic!("{key}: declares role_mappings"));
        assert!(
            !mappings.is_empty(),
            "{key}: role_mappings has at least one entry"
        );
        for (role, mapping) in mappings {
            let industry = mapping["industry"]
                .as_str()
                .unwrap_or_else(|| panic!("{key}/{role}: industry string"));
            let department = mapping["department"]
                .as_str()
                .unwrap_or_else(|| panic!("{key}/{role}: department string"));
            let job = mapping["job"]
                .as_str()
                .unwrap_or_else(|| panic!("{key}/{role}: job string"));
            assert!(
                departments
                    .iter()
                    .any(|row| row["industry"] == industry && row["name"] == department),
                "{key}/{role}: department {department:?} is seeded in industry {industry:?}"
            );
            assert!(
                jobs.iter().any(|row| {
                    row["industry"] == industry
                        && row["key"] == job
                        && row["department"] == department
                }),
                "{key}/{role}: job {job:?} is seeded in {industry:?}/{department:?}"
            );
        }
    }
    let hta_mappings = ahtapol_hta_profile_definition()["role_mappings"]
        .as_object()
        .expect("ahtapol-hta role_mappings")
        .len();
    assert_eq!(hta_mappings, 14, "one mapping per seeded HTA job");
}

/// R17.1 — every seeded research profile accepts the discovery kinds `journal_article` and
/// `preprint` as source kinds.
#[test]
fn every_profile_accepts_journal_article_and_preprint_sources() {
    for (key, definition) in profile_definitions() {
        let kinds = definition["source_kinds"]
            .as_array()
            .unwrap_or_else(|| panic!("{key}: source_kinds array"));
        for kind in ["journal_article", "preprint"] {
            assert!(
                kinds.iter().any(|entry| entry == kind),
                "{key}: source_kinds includes {kind}: {kinds:?}"
            );
            assert!(
                check_source_kind(&definition, kind).is_ok(),
                "{key}: accepts a {kind} source"
            );
        }
    }
}

/// R18-B/R18-C — every seeded profile accepts the source kinds `research.source_resolve`
/// itself emits (web_page for URLs; report, book, book_chapter, dataset, guideline, standard and
/// the article kinds for discovery works), and the CS profile maps every research role into the
/// software tenant's `research_engineering` department.
///
/// @verify=R18.2 every profile accepts `web_page` and the resolver's discovery kinds, so a
/// resolved source can be corpus-added and evidence-captured under the pinned profile.
/// @verify=R18.3 the cs-research profile declares the 15 research role mappings into the
/// seeded software `research_engineering` department.
#[test]
fn r18_profiles_accept_resolver_kinds_and_cs_maps_every_role() {
    let resolver_kinds = [
        "web_page",
        "report",
        "book",
        "book_chapter",
        "dataset",
        "guideline",
        "standard",
    ];
    for (key, definition) in profile_definitions() {
        for kind in resolver_kinds {
            assert!(
                check_source_kind(&definition, kind).is_ok(),
                "{key}: accepts resolver source kind {kind}: {}",
                definition["source_kinds"]
            );
        }
    }
    let cs = conveyor_store::seed_organisation::cs_research_profile_definition();
    let mappings = cs["role_mappings"]
        .as_object()
        .expect("the cs profile declares role_mappings");
    assert_eq!(
        mappings.len(),
        15,
        "every research role is mapped: {mappings:?}"
    );
    let doc = organisation();
    let departments = doc["departments"].as_array().expect("departments");
    let jobs = doc["jobs"].as_array().expect("jobs");
    for (role, mapping) in mappings {
        assert_eq!(mapping["industry"], "software", "{role}");
        assert_eq!(mapping["department"], "research_engineering", "{role}");
        assert!(
            departments
                .iter()
                .any(|row| row["industry"] == "software" && row["name"] == mapping["department"]),
            "{role}: the research_engineering department is seeded: {}",
            mapping["department"]
        );
        assert!(
            jobs.iter()
                .any(|row| row["industry"] == "software" && row["key"] == mapping["job"]),
            "{role}: the mapped software job is seeded: {}",
            mapping["job"]
        );
    }
}
