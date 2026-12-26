//! R17-D of the research capability (conveyor#3423): AHTAPol sign-off grants.
//!
//! @verify=R17.4 every HTA job that holds a `publication.role_authorities` action of the
//! AHTAPol profile carries the `research.output_signoff` request grant (`max_side_effect:
//! write`) in `seed/organisation.json`, and no other HTA job gains it by accident.
//!
//! `cargo test -p conveyor-store --test integration research_r17_org`.

use conveyor_store::seed_organisation::ahtapol_hta_profile_definition;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

const ORGANISATION: &str = include_str!("../../../seed/organisation.json");

fn organisation() -> Value {
    serde_json::from_str(ORGANISATION).expect("seed/organisation.json parses")
}

fn hta_jobs(doc: &Value) -> Vec<&Value> {
    doc["jobs"]
        .as_array()
        .expect("jobs")
        .iter()
        .filter(|job| job["industry"] == "health-technology-assessment")
        .collect()
}

/// R17-D — the role-authority holders of the AHTAPol profile (`hta_analyst`,
/// `health_economist`, `biostatistician`, and `legal_governance_owner` for legal governance)
/// all carry the `research.output_signoff` grant; every HTA job carrying the grant is either a
/// role-authority holder or one of the by-design output roles (`report_author`, `research_lead`).
#[test]
fn ahtapol_role_authority_holders_carry_the_output_signoff_grant() {
    let doc = organisation();
    let profile = ahtapol_hta_profile_definition();
    let authorities = profile["publication"]["role_authorities"]
        .as_object()
        .expect("publication.role_authorities");
    let authority_actions: BTreeSet<&str> = authorities
        .values()
        .map(|action| action.as_str().expect("role authority action"))
        .collect();
    assert_eq!(
        authority_actions,
        BTreeSet::from([
            "research.output_signoff_clinical",
            "research.output_signoff_economic",
            "research.interpretation_accept",
        ]),
        "the AHTAPol profile names its clinical, economic and legal-governance authorities"
    );

    // A role-authority holder is a seeded HTA position whose authority carries one of the
    // profile's role-authority actions.
    let positions = doc["positions"].as_array().expect("positions");
    let mut holders = BTreeSet::new();
    for position in positions {
        if position["industry"] != "health-technology-assessment" {
            continue;
        }
        let holds = position["authority"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .any(|row| {
                row["allowed"].as_bool().unwrap_or(false)
                    && row["action"]
                        .as_str()
                        .is_some_and(|action| authority_actions.contains(action))
            });
        if holds {
            holders.insert(position["job"].as_str().expect("position job").to_owned());
        }
    }
    assert_eq!(
        holders,
        BTreeSet::from([
            "health_economist".to_owned(),
            "hta_analyst".to_owned(),
            "biostatistician".to_owned(),
            "legal_governance_owner".to_owned(),
        ]),
        "the AHTAPol role-authority holders are hta_analyst, health_economist, biostatistician and legal_governance_owner"
    );

    let jobs = hta_jobs(&doc);
    let by_key: BTreeMap<&str, &Value> = jobs
        .iter()
        .map(|job| (job["key"].as_str().expect("job key"), *job))
        .collect();
    for key in &holders {
        let job = by_key
            .get(key.as_str())
            .unwrap_or_else(|| panic!("{key}: role-authority holder is a seeded HTA job"));
        let grant = job["definition"]["grants"]
            .as_array()
            .and_then(|grants| {
                grants
                    .iter()
                    .find(|grant| grant["op"] == "research.output_signoff")
            })
            .unwrap_or_else(|| {
                panic!("{key}: role-authority holder lacks the research.output_signoff grant")
            });
        assert_eq!(
            grant["max_side_effect"], "write",
            "{key}: the sign-off request grant ceiling is write"
        );
        let occurrences = job["definition"]["grants"]
            .as_array()
            .expect("grants")
            .iter()
            .filter(|grant| grant["op"] == "research.output_signoff")
            .count();
        assert_eq!(
            occurrences, 1,
            "{key}: research.output_signoff is granted once"
        );
    }

    // The two output roles carry the grant by design; no other HTA job may carry it.
    let by_design: BTreeSet<&str> = BTreeSet::from(["report_author", "research_lead"]);
    for job in &jobs {
        let key = job["key"].as_str().expect("job key");
        let carries = job["definition"]["grants"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .any(|grant| grant["op"] == "research.output_signoff");
        if carries {
            assert!(
                holders.contains(key) || by_design.contains(key),
                "{key}: an HTA job outside the role-authority rule carries research.output_signoff"
            );
        }
    }
}

/// R17-D — the AHTAPol job set the seed tests expect stays intact: fourteen described HTA jobs.
#[test]
fn ahtapol_seed_keeps_its_fourteen_hta_jobs() {
    let doc = organisation();
    let keys: BTreeSet<String> = hta_jobs(&doc)
        .iter()
        .map(|job| job["key"].as_str().expect("job key").to_owned())
        .collect();
    assert_eq!(
        keys,
        BTreeSet::from([
            "appraiser".to_owned(),
            "biostatistician".to_owned(),
            "data_extractor".to_owned(),
            "guideline_methodologist".to_owned(),
            "health_economist".to_owned(),
            "hta_analyst".to_owned(),
            "information_specialist".to_owned(),
            "legal_analyst".to_owned(),
            "legal_governance_owner".to_owned(),
            "report_author".to_owned(),
            "research_lead".to_owned(),
            "screening_reviewer".to_owned(),
            "systematic_reviewer".to_owned(),
            "terminology_curator".to_owned(),
        ]),
        "the AHTAPol industry keeps its fourteen seeded jobs"
    );
}
