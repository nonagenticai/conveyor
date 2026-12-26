//! @verify=R12.1 — the research orchestration of R12 (conveyor#3423): the `research` project
//! type declares one card type per phase, each card type ships a valid four-process type file
//! whose agent actions are registered, the manifest carries all four processes, and the
//! `research` process map repeats the project type's nine phases in order.
//!
//! Pure static reads (no database): the catalogue, the embedded process catalogue files and the
//! action registry source are read from the repository root.

use conveyor_domain::process_map::NodeKind;
use conveyor_store::process_seed;
use serde_json::Value;

/// The eight phase card types R12 adds to the `research` project type, in phase order.
const PHASE_CARD_TYPES: [(&str, &str); 8] = [
    ("research_protocol", "protocol"),
    ("research_corpus_curation", "corpus"),
    ("research_screening", "screening"),
    ("research_extraction", "extraction"),
    ("research_appraisal", "appraisal"),
    ("research_synthesis", "synthesis"),
    ("research_analysis_run", "analysis"),
    ("research_publication", "publication"),
];

const RESEARCH_PHASES: [&str; 9] = [
    "protocol",
    "corpus",
    "screening",
    "extraction",
    "appraisal",
    "synthesis",
    "analysis",
    "publication",
    "close",
];

fn repo_root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repository root")
}

#[test]
fn the_research_project_type_ships_its_phase_card_types_processes_and_map() {
    let root = repo_root();
    let catalogue: Value = serde_json::from_str(
        &std::fs::read_to_string(root.join("seed/catalogue.json"))
            .expect("read seed/catalogue.json"),
    )
    .expect("seed/catalogue.json parses");
    let project = catalogue["entries"]
        .as_array()
        .expect("catalogue entries")
        .iter()
        .find(|entry| entry["kind"] == "project_type" && entry["code"] == "research")
        .expect("the research project type is declared");
    let meta = &project["meta"];

    let phases: Vec<&str> = meta["phases"]
        .as_array()
        .expect("phases is an array")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert_eq!(phases, RESEARCH_PHASES, "the nine research phases");

    let declared: Vec<(&str, &str)> = meta["card_types"]
        .as_array()
        .expect("card_types is an array")
        .iter()
        .filter_map(|row| Some((row["code"].as_str()?, row["phase"].as_str()?)))
        .collect();
    for (code, phase) in PHASE_CARD_TYPES {
        assert!(
            declared.contains(&(code, phase)),
            "the research project type declares the {code} card type in the {phase} phase: {declared:?}"
        );
    }

    let matrix = meta["matrix"].as_object().expect("matrix is an object");
    let card_types: Vec<&str> = meta["card_types"]
        .as_array()
        .expect("card_types is an array")
        .iter()
        .filter_map(|row| row["code"].as_str())
        .collect();
    for code in &card_types {
        assert!(
            matrix.contains_key(*code),
            "the research matrix carries the lane flow for {code}"
        );
    }

    // Every catalogue card type of the project type has a type file, four processes and a
    // manifest entry; the R12 phase types are research-capability agents whose allowed actions
    // are registered actions.
    let registry = std::fs::read_to_string(root.join("crates/actions/tests/registry.rs"))
        .expect("read the action registry test");
    let manifest = std::fs::read_to_string(root.join("seed/processes/manifest.yaml"))
        .expect("read seed/processes/manifest.yaml");
    for code in &card_types {
        let path = format!("seed/processes/types/{code}.yaml");
        let yaml = std::fs::read_to_string(root.join(&path))
            .unwrap_or_else(|error| panic!("{path}: {error}"));
        let file = process_seed::parse_type_file(&format!("types/{code}.yaml"), &yaml)
            .unwrap_or_else(|error| panic!("{path} parses and validates: {error}"));
        assert_eq!(file.card_type, *code, "{path} belongs to its card type");
        assert_eq!(file.processes.len(), 4, "{code} ships four stage processes");
        let is_phase_type = PHASE_CARD_TYPES
            .iter()
            .any(|(phase_code, _)| phase_code == code);
        if is_phase_type {
            assert_eq!(
                file.capability, "research",
                "{code} hangs off the research capability"
            );
            assert!(!file.agents.is_empty(), "{code} declares its process agent");
            for agent in &file.agents {
                assert!(
                    !agent.allowed_actions.is_empty(),
                    "{code} agent {} declares an allowed_actions surface",
                    agent.key
                );
                for action in &agent.allowed_actions {
                    assert!(
                        registry.contains(&format!("\"{action}\"")),
                        "{code} agent {} allowed action {action} is not in the action registry",
                        agent.key
                    );
                }
            }
        }
        for (stage, list) in [
            ("READY", "ready"),
            ("DOING", "doing"),
            ("QA", "qa"),
            ("DONE", "done"),
        ] {
            let needle = format!("key: {code}.{stage}, file: types/{code}.yaml, list: {list}");
            assert!(
                manifest.contains(&needle),
                "the manifest carries {code}.{stage} for {code}"
            );
        }
    }

    // The research map: the project type's nine phases, consecutive edges, nothing else.
    let maps_yaml = std::fs::read_to_string(root.join("seed/processes/maps.yaml"))
        .expect("read seed/processes/maps.yaml");
    let maps = process_seed::parse_maps_file("maps.yaml", &maps_yaml)
        .expect("maps.yaml parses and validates");
    let research = maps
        .iter()
        .find(|map| map.key == "research")
        .expect("the research map is declared");
    assert_eq!(research.project_type, "research");
    let document = &research.definition;
    assert_eq!(document.schema, "1");
    assert!(
        document
            .nodes
            .iter()
            .all(|node| node.kind == NodeKind::Phase),
        "the research map draws phases only"
    );
    let refs: Vec<&str> = document
        .nodes
        .iter()
        .map(|node| node.reference.as_str())
        .collect();
    assert_eq!(
        refs, phases,
        "the research map repeats the project type's phases in order"
    );
    assert_eq!(
        document.edges.len(),
        phases.len() - 1,
        "the research map links consecutive phases"
    );
    for (index, edge) in document.edges.iter().enumerate() {
        assert_eq!(edge.from, phases[index]);
        assert_eq!(edge.to, phases[index + 1]);
    }
}
