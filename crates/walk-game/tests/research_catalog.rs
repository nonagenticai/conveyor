//! @verify=R10.1 — the research room's catalog (R10, conveyor#3423): the six research
//! destinations parse, every one of the 97 `research.*` actions is named explicitly on a
//! screen's reads or actions, and the room's destination rows match the census.

use walk_game::destinations::screens;

const RESEARCH_PATHS: [&str; 6] = [
    "/research/protocols",
    "/research/corpus",
    "/research/screening",
    "/research/evidence",
    "/research/analysis",
    "/research/outputs",
];

const BUSINESS_PATH: &str = "/research/business";

const RESEARCH_ACTIONS: [&str; 117] = [
    "research.analysis_decide",
    "research.analysis_get",
    "research.analysis_run",
    "research.analysis_spec",
    "research.appraisal_judge",
    "research.appraise_draft",
    "research.artifact_lookup",
    "research.book_query",
    "research.citation_verify",
    "research.claim_accept",
    "research.claim_link_evidence",
    "research.claim_list",
    "research.claim_propose",
    "research.claim_reject",
    "research.claim_supersede",
    "research.claim_trace",
    "research.contradictions",
    "research.corpus_add",
    "research.corpus_create",
    "research.corpus_get",
    "research.corpus_seal",
    "research.dedupe_cluster",
    "research.dedupe_list",
    "research.dedupe_resolve",
    "research.dedupe_run",
    "research.dedupe_runs",
    "research.evidence_capture",
    "research.evidence_get",
    "research.evidence_list",
    "research.evidence_snapshot",
    "research.evidence_snapshot_get",
    "research.evidence_snapshot_list",
    "research.export_verify",
    "research.extraction_accept",
    "research.extract_propose",
    "research.flow",
    "research.guideline_get",
    "research.guideline_register",
    "research.hash_profile_get",
    "research.hash_profile_verify",
    "research.import_create",
    "research.import_get",
    "research.manifest_build",
    "research.locator_resolve",
    "research.mapping_accept",
    "research.mapping_diff",
    "research.mapping_for_term",
    "research.mapping_get",
    "research.mapping_list",
    "research.mapping_propose",
    "research.media_search",
    "research.media_transcript",
    "research.object_add",
    "research.object_create",
    "research.object_get",
    "research.object_list",
    "research.object_revise",
    "research.observation_accept",
    "research.observation_list",
    "research.observation_propose",
    "research.observation_reject",
    "research.observation_supersede",
    "research.output_compile",
    "research.output_export",
    "research.output_export_list",
    "research.output_get",
    "research.output_prepare",
    "research.output_publish",
    "research.output_supersede",
    "research.output_withdraw",
    "research.output_signoff",
    "research.pack_get",
    "research.pack_install",
    "research.pack_list",
    "research.papers_search",
    "research.profile_activate",
    "research.profile_create",
    "research.profile_get",
    "research.profile_pin",
    "research.profile_version",
    "research.protocol_create",
    "research.protocol_get",
    "research.protocol_list",
    "research.protocol_lock",
    "research.protocol_version",
    "research.provenance_get",
    "research.provenance_set",
    "research.quarantine_list",
    "research.reliability_compute",
    "research.rights_check",
    "research.rights_get",
    "research.rights_set",
    "research.repo_capture",
    "research.repo_read",
    "research.repo_snapshot",
    "research.screen_adjudicate",
    "research.screen_assign",
    "research.screen_complete",
    "research.screen_conflicts",
    "research.screen_decide",
    "research.screen_decisions",
    "research.screen_policy_get",
    "research.screen_policy_set",
    "research.screen_queue",
    "research.screen_score",
    "research.screen_stages",
    "research.screen_unblind",
    "research.search_run",
    "research.search_run_get",
    "research.search_runs",
    "research.search_strategy",
    "research.snapshot_verify",
    "research.source_capture",
    "research.source_get",
    "research.source_register",
    "research.source_resolve",
    "research.surveillance_check",
    "research.verification_run",
    "research.web_capture",
];

#[test]
fn the_research_screens_parse_and_cover_every_research_action() {
    let catalog = screens::load();
    let mut named: Vec<String> = Vec::new();
    for path in RESEARCH_PATHS {
        let screen = catalog
            .iter()
            .find(|screen| screen.path == path)
            .unwrap_or_else(|| panic!("the catalog has a {path} screen"));
        assert_eq!(
            screen.level,
            Some(3),
            "{path}: the research room is on T1 (level 3)"
        );
        assert!(!screen.title.is_empty(), "{path}: a title");
        for read in screen.read_specs() {
            assert!(
                read.action.starts_with("research."),
                "{path}: read {} is a research action",
                read.action
            );
            named.push(read.action);
        }
        for action in &screen.actions {
            assert!(
                action.action.starts_with("research."),
                "{path}: screen action {} is a research action",
                action.action
            );
            named.push(action.action.clone());
        }
    }
    named.sort();
    named.dedup();
    let mut expected: Vec<String> = RESEARCH_ACTIONS
        .iter()
        .map(|name| (*name).to_owned())
        .collect();
    expected.sort();
    assert_eq!(
        named, expected,
        "every research.* action in the registry is named explicitly in the research catalog"
    );
}

#[test]
fn the_research_destinations_rows_match_the_census_room() {
    let document: serde_json::Value =
        serde_json::from_str(include_str!("../data/destinations.json"))
            .expect("destinations.json parses");
    let routes = document["routes"].as_array().expect("routes");
    let research: Vec<&serde_json::Value> = routes
        .iter()
        .filter(|row| {
            row["path"]
                .as_str()
                .is_some_and(|path| path.starts_with("/research/"))
        })
        .collect();
    for path in RESEARCH_PATHS {
        assert!(
            research
                .iter()
                .any(|row| row["path"].as_str() == Some(path)),
            "the censused research path {path} has a destination row"
        );
    }
    // R16-C: the business research destination shares the room; it is allowed alongside the
    // six R10 research destinations.
    for row in research {
        assert_eq!(
            row["room"].as_str(),
            Some("research"),
            "the research room row"
        );
        let path = row["path"].as_str().unwrap_or("");
        if path == BUSINESS_PATH {
            continue;
        }
        assert!(
            RESEARCH_PATHS.contains(&path),
            "a censused research path: {path}"
        );
        assert_eq!(
            row["owner"].as_str(),
            Some("R10"),
            "owned by the research slice R10"
        );
    }
    // When the screen catalog carries the business surface, it names strategy consumer actions.
    let catalog = screens::load();
    if let Some(screen) = catalog.iter().find(|screen| screen.path == BUSINESS_PATH) {
        for read in screen.read_specs() {
            assert!(
                read.action.starts_with("strategy."),
                "business read {} is a strategy consumer action",
                read.action
            );
        }
        for action in &screen.actions {
            assert!(
                action.action.starts_with("strategy."),
                "business screen action {} is a strategy consumer action",
                action.action
            );
        }
    }
}
