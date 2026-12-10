//! T9 (#81) D2 — the Preliminary capability: the profile, the Board, maturity and skills.
//!
//! `rbuild -- test -p conveyor-api --test architecture_capability`.

#[path = "architecture_support/mod.rs"]
mod arch;
#[path = "../../actions/tests/support/mod.rs"]
mod support;

use serde_json::json;

const DIMENSIONS: [&str; 9] = [
    "architecture_process",
    "architecture_development",
    "business_linkage",
    "senior_management",
    "operating_unit_participation",
    "architecture_communication",
    "it_security",
    "architecture_governance",
    "investment_strategy",
];

const SKILLS: [&str; 7] = [
    "general",
    "business",
    "architecture",
    "programme_management",
    "it_knowledge",
    "technical",
    "legal",
];

#[tokio::test]
async fn the_profile_names_the_mandatory_set() {
    let f = arch::fixture().await;
    arch::tailor(
        &f,
        json!({ "a": { "psa": ["stakeholder_map"] } }),
        json!({ "a": "statement_of_architecture_work" }),
    )
    .await;

    let board = arch::open_board(&f.running).await;
    let board_id = arch::id_of(&board);
    let read = arch::ok(
        &f.running,
        "architecture.board_get",
        json!({ "key": "architecture-board" }),
        None,
    )
    .await;
    assert_eq!(read["id"], board_id, "{read}");
    assert_eq!(read["kind"], "architecture_board", "{read}");
    assert!(
        read["charter"]
            .as_str()
            .unwrap_or_default()
            .contains("PF-1"),
        "the board charter is not the row's: {read}"
    );
    assert_eq!(
        read["commissioning_authority"], "P0 programme board",
        "{read}"
    );

    let profile = arch::ok(&f.running, "architecture.profile_get", json!({}), None).await;
    assert_eq!(
        profile["profile"]["artifact_requirements"]["a"]["psa"][0], "stakeholder_map",
        "{profile}"
    );
    assert_eq!(
        profile["profile"]["contract_kinds"]["a"], "statement_of_architecture_work",
        "{profile}"
    );
    let standard = profile["standard"].as_array().expect("the standard");
    let map = standard
        .iter()
        .find(|row| row["key"] == "stakeholder_map")
        .expect("the seeded standard carries stakeholder_map");
    assert_eq!(map["mandatory"], true, "{map}");
    assert_eq!(map["phase_code"], "a", "{map}");
    assert_eq!(map["plateau"], "psa", "{map}");

    let decision = arch::created(
        &f.running,
        "architecture.board_decide",
        json!({
            "body_id": board_id,
            "decision": "approved",
            "evidence": { "charter": "PF-1" },
        }),
        None,
    )
    .await;
    assert!(decision["approval_id"].is_string(), "{decision}");
}

#[tokio::test]
async fn a_maturity_assessment_needs_every_dimension() {
    let f = arch::fixture().await;
    let eight: Vec<_> = DIMENSIONS[..8]
        .iter()
        .map(|key| json!({ "key": key, "score": 2 }))
        .collect();
    let (status, refused) = arch::call(
        &f.running,
        "architecture.maturity_assess",
        json!({ "stage": "baseline", "scores": eight }),
        None,
    )
    .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"], "assessment_incomplete",
        "{refused}"
    );

    let all: Vec<_> = DIMENSIONS
        .iter()
        .map(|key| json!({ "key": key, "score": 3 }))
        .collect();
    let out = arch::created(
        &f.running,
        "architecture.maturity_assess",
        json!({ "stage": "baseline", "scores": all }),
        None,
    )
    .await;
    assert_eq!(
        out["dimensions"].as_array().expect("dimensions").len(),
        9,
        "{out}"
    );
}

#[tokio::test]
async fn a_skills_assessment_names_its_role() {
    let f = arch::fixture().await;
    let six: Vec<_> = SKILLS[..6]
        .iter()
        .map(|key| json!({ "key": key, "score": 3 }))
        .collect();
    let (status, refused) = arch::call(
        &f.running,
        "architecture.skills_assess",
        json!({ "role": "solution_architect", "job_key": "architect", "scores": six }),
        None,
    )
    .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"], "assessment_incomplete",
        "{refused}"
    );

    let all: Vec<_> = SKILLS
        .iter()
        .map(|key| json!({ "key": key, "score": 4 }))
        .collect();
    let out = arch::created(
        &f.running,
        "architecture.skills_assess",
        json!({ "role": "solution_architect", "job_key": "architect", "scores": all }),
        None,
    )
    .await;
    assert_eq!(out["role"], "solution_architect", "{out}");
    assert_eq!(
        out["categories"].as_array().expect("categories").len(),
        7,
        "{out}"
    );
}

#[tokio::test]
async fn maturity_list_returns_every_assessment_dimension() {
    let f = arch::fixture().await;
    let all: Vec<_> = DIMENSIONS
        .iter()
        .map(|key| json!({ "key": key, "score": 3 }))
        .collect();
    let assessed = arch::created(
        &f.running,
        "architecture.maturity_assess",
        json!({ "stage": "baseline", "scores": all }),
        None,
    )
    .await;
    let group = assessed["assessment_id"]
        .as_str()
        .expect("group")
        .to_owned();

    let listed = arch::ok(&f.running, "architecture.maturity_list", json!({}), None).await;
    let items = listed["items"].as_array().expect("items");
    assert_eq!(items.len(), 1, "{listed}");
    assert_eq!(items[0]["assessment_id"], group, "{listed}");
    assert_eq!(items[0]["stage"], "baseline", "{listed}");
    assert_eq!(
        items[0]["dimensions"].as_array().expect("dimensions").len(),
        9,
        "{listed}"
    );

    let filtered = arch::ok(
        &f.running,
        "architecture.maturity_list",
        json!({ "assessment_id": group, "stage": "other" }),
        None,
    )
    .await;
    assert!(
        filtered["items"].as_array().expect("items").is_empty(),
        "the stage filter did not apply: {filtered}"
    );
}

#[tokio::test]
async fn skills_list_returns_one_entry_per_role() {
    let f = arch::fixture().await;
    let group = "018f0000-0000-7000-8000-000000000385";
    let all: Vec<_> = SKILLS
        .iter()
        .map(|key| json!({ "key": key, "score": 4 }))
        .collect();
    for role in ["solution_architect", "delivery_lead"] {
        arch::created(
            &f.running,
            "architecture.skills_assess",
            json!({
                "assessment_id": group,
                "role": role,
                "job_key": "architect",
                "scores": all,
            }),
            None,
        )
        .await;
    }

    let listed = arch::ok(&f.running, "architecture.skills_list", json!({}), None).await;
    let items = listed["items"].as_array().expect("items");
    assert_eq!(items.len(), 2, "{listed}");
    for item in items {
        assert_eq!(item["assessment_id"], group, "{listed}");
        assert_eq!(
            item["categories"].as_array().expect("categories").len(),
            7,
            "{listed}"
        );
    }

    let one = arch::ok(
        &f.running,
        "architecture.skills_list",
        json!({ "role": "delivery_lead" }),
        None,
    )
    .await;
    let items = one["items"].as_array().expect("items");
    assert_eq!(items.len(), 1, "{one}");
    assert_eq!(items[0]["role"], "delivery_lead", "{one}");
}

#[tokio::test]
async fn board_list_returns_the_opened_body() {
    let f = arch::fixture().await;
    let opened = arch::open_board(&f.running).await;
    let id = arch::id_of(&opened);

    let listed = arch::ok(
        &f.running,
        "architecture.board_list",
        json!({ "kind": "architecture_board" }),
        None,
    )
    .await;
    let items = listed["items"].as_array().expect("items");
    assert_eq!(items.len(), 1, "{listed}");
    assert_eq!(items[0]["id"], id, "{listed}");
    assert_eq!(items[0]["key"], "architecture-board", "{listed}");
}

/// The acceptance record the seeded content pack reproduces (2026-11-25): every row the
/// standard serves, keyed by its key, with its kind, phase, plateau and mandatory flag.
///
/// A change to the pack is a change to this record; the test fails rather than letting the
/// served standard drift away from the artefact that accepted it.
const PACK: [(&str, &str, &str, &str, bool); 36] = [
    (
        "principles_catalog",
        "principles_catalog",
        "preliminary",
        "psa",
        true,
    ),
    (
        "principle_derivation",
        "diagram",
        "preliminary",
        "psa",
        true,
    ),
    (
        "principle_realization",
        "diagram",
        "preliminary",
        "psa",
        true,
    ),
    ("stakeholder_map", "matrix", "a", "psa", true),
    ("driver_goal_objective", "catalog", "a", "psa", true),
    ("requirements_catalog", "catalog", "a", "psa", true),
    ("solution_concept", "diagram", "a", "psa", true),
    ("business_capability_map", "diagram", "b", "hld", true),
    ("data_entity_catalog", "catalog", "c", "hld", true),
    ("technology_standards", "catalog", "d", "hld", true),
    ("gap_analysis", "matrix", "e", "hld", true),
    ("candidate_solutions", "catalog", "e", "hld", true),
    ("project_context_diagram", "diagram", "e", "hld", true),
    ("benefits_diagram", "diagram", "e", "hld", true),
    ("implementation_migration_plan", "catalog", "f", "hld", true),
    ("compliance_review", "catalog", "g", "hld", true),
    ("architecture_change_request", "catalog", "h", "hld", true),
    ("architecture_requirement", "catalog", "h", "hld", true),
    ("data_entity_business_function", "matrix", "c", "hld", false),
    ("application_data", "matrix", "c", "hld", false),
    ("conceptual_data", "diagram", "c", "hld", false),
    ("logical_data", "diagram", "c", "hld", false),
    ("data_dissemination", "diagram", "c", "hld", false),
    ("application_portfolio", "catalog", "c", "hld", false),
    ("interface_catalog", "catalog", "c", "hld", false),
    ("application_organization", "matrix", "c", "hld", false),
    ("role_application", "matrix", "c", "hld", false),
    ("application_function", "matrix", "c", "hld", false),
    ("application_interaction", "matrix", "c", "hld", false),
    ("application_communication", "diagram", "c", "hld", false),
    ("application_use_case", "diagram", "c", "hld", false),
    (
        "process_application_realization",
        "diagram",
        "c",
        "hld",
        false,
    ),
    ("application_migration", "diagram", "c", "hld", false),
    ("software_distribution", "diagram", "c", "hld", false),
    ("business_use_case", "diagram", "b", "hld", false),
    ("process_flow", "diagram", "b", "hld", false),
];

// @verify=ART.2
#[tokio::test]
async fn the_mandatory_pack_covers_phases_e_to_h() {
    // #2089 ART.2: the eight E–H artefacts and the four Phase-E documents each resolve to a
    // live `artifact_type` row. The pack is read from the service, not asserted from the seed.
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let read = arch::ok(&f.running, "architecture.profile_get", json!({}), None).await;
    let standard = read["standard"].as_array().expect("the standard");
    let expected = [
        ("gap_analysis", "e"),
        ("candidate_solutions", "e"),
        ("project_context_diagram", "e"),
        ("benefits_diagram", "e"),
        ("implementation_migration_plan", "f"),
        ("compliance_review", "g"),
        ("architecture_change_request", "h"),
        ("architecture_requirement", "h"),
    ];
    for (key, phase) in expected {
        let row = standard
            .iter()
            .find(|row| row["key"] == key)
            .unwrap_or_else(|| panic!("{key} is absent from the mandatory pack"));
        assert_eq!(row["mandatory"], true, "{row}");
        assert_eq!(row["phase_code"], phase, "{row}");
        assert!(
            row["id"].as_str().is_some_and(|id| !id.is_empty()),
            "the pack row resolves to a live type: {row}"
        );
    }
    let mut phase_e: Vec<&str> = standard
        .iter()
        .filter(|row| row["phase_code"] == "e" && row["mandatory"] == true)
        .map(|row| row["key"].as_str().unwrap_or_default())
        .collect();
    phase_e.sort_unstable();
    assert_eq!(
        phase_e,
        [
            "benefits_diagram",
            "candidate_solutions",
            "gap_analysis",
            "project_context_diagram"
        ],
        "the four Phase-E category documents"
    );
}

// @verify=ART.3
#[tokio::test]
async fn the_phase_e_requirement_set_is_not_empty() {
    // #2089 ART.3: the served Phase-E set is non-empty, and the pack check refuses an empty set
    // by name rather than treating it as satisfied.
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let read = arch::ok(&f.running, "architecture.profile_get", json!({}), None).await;
    let standard = read["standard"].as_array().expect("the standard");
    let count = standard
        .iter()
        .filter(|row| row["phase_code"] == "e" && row["mandatory"] == true)
        .count();
    assert!(count >= 1, "the Phase-E requirement set is empty: {read}");

    let (status, body) = f
        .running
        .invoke(
            "architecture.profile_tailor",
            arch::TOKEN,
            json!({
                "key": "empty-e",
                "name": "Empty Phase E",
                "phase_set": ["e"],
                "artifact_requirements": { "e": { "hld": [] } },
                "contract_kinds": {},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "an empty Phase-E set is refused: {body}");
    assert!(
        body.to_string().contains("names no artefact requirements"),
        "the refusal names the empty set: {body}"
    );
}

// @verify=ART.4
#[tokio::test]
async fn the_2026_11_25_acceptance_record_is_regenerated() {
    // #2089 ART.4: applying the content pack regenerates the acceptance record exactly, and a
    // second application is a no-op — the record is derived from the pack, not hand-maintained.
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let first = arch::ok(&f.running, "architecture.profile_get", json!({}), None).await;
    let mut served: Vec<(String, String, String, String, bool)> = first["standard"]
        .as_array()
        .expect("the standard")
        .iter()
        .map(|row| {
            (
                row["key"].as_str().expect("a key").to_owned(),
                row["artifact_kind"].as_str().expect("a kind").to_owned(),
                row["phase_code"].as_str().expect("a phase").to_owned(),
                row["plateau"].as_str().expect("a plateau").to_owned(),
                row["mandatory"].as_bool().expect("a mandatory flag"),
            )
        })
        .collect();
    served.sort();
    let mut record: Vec<(String, String, String, String, bool)> = PACK
        .iter()
        .map(|(key, kind, phase, plateau, mandatory)| {
            (
                (*key).to_owned(),
                (*kind).to_owned(),
                (*phase).to_owned(),
                (*plateau).to_owned(),
                *mandatory,
            )
        })
        .collect();
    record.sort();
    assert_eq!(
        served, record,
        "the served pack differs from the acceptance record"
    );

    // The record regenerates: re-applying the pack inserts nothing and changes nothing.
    arch::seed_standard(&f).await;
    let second = arch::ok(&f.running, "architecture.profile_get", json!({}), None).await;
    assert_eq!(
        second["standard"], first["standard"],
        "a second application changed the record"
    );
}

// @verify=ART.5
#[tokio::test]
async fn a_board_transitions_out_of_draft() {
    // #2089 ART.5: the board's own approved decision moves it out of draft and records the
    // transition; a target state the vocabulary does not carry is refused by name.
    let f = arch::fixture().await;
    let board = arch::open_board(&f.running).await;
    assert_eq!(board["status"], "draft", "{board}");
    let id = arch::id_of(&board);
    let key = board["key"].as_str().expect("a board key").to_owned();

    let decision = arch::created(
        &f.running,
        "architecture.board_decide",
        json!({
            "body_id": id,
            "decision": "approved",
            "evidence": { "charter": "the board convenes to govern" },
            "subject_kind": "board",
        }),
        None,
    )
    .await;
    assert!(decision["approval_id"].is_string(), "{decision}");

    let read = arch::ok(
        &f.running,
        "architecture.board_get",
        json!({ "key": key }),
        None,
    )
    .await;
    assert_eq!(read["status"], "active", "{read}");

    let (status, body) = f
        .running
        .invoke(
            "architecture.board_decide",
            arch::TOKEN,
            json!({
                "body_id": id,
                "decision": "in_review",
                "subject_kind": "board",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "an unknown target state is refused: {body}");
    assert!(
        body.to_string().contains("approved or rejected"),
        "the refusal names the vocabulary: {body}"
    );
}

// @verify=ART.10
#[tokio::test]
async fn profile_adoption_refuses_an_unknown_board_decision() {
    // #2089 ART.10 / v1-w2a-3: adoption cites an approved architecture-board decision about
    // this profile. A random UUID is not one, and the adoption is refused by name.
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let read = arch::ok(&f.running, "architecture.profile_get", json!({}), None).await;
    let standard = read["standard"].as_array().expect("the standard");
    let mut requirements = serde_json::Map::new();
    for row in standard.iter().filter(|row| row["mandatory"] == true) {
        let phase = row["phase_code"].as_str().expect("a phase").to_owned();
        let plateau = row["plateau"].as_str().expect("a plateau").to_owned();
        let key = row["key"].as_str().expect("a key").to_owned();
        let phases = requirements
            .entry(phase)
            .or_insert_with(|| json!({}))
            .as_object_mut()
            .expect("a plateau map");
        phases
            .entry(plateau)
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .expect("a key array")
            .push(json!(key));
    }

    let unknown = uuid::Uuid::now_v7();
    let (status, body) = f
        .running
        .invoke(
            "architecture.profile_tailor",
            arch::TOKEN,
            json!({
                "key": "adm",
                "name": "Tailored ADM",
                "phase_set": ["preliminary", "a", "b", "c", "d", "e", "f", "g", "h"],
                "artifact_requirements": serde_json::Value::Object(requirements),
                "contract_kinds": {},
                "adopt_with_decision_id": unknown,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 409,
        "an unknown board decision adopted a profile: {body}"
    );
    assert_eq!(
        body["type"], "architecture_profile_decision_required",
        "the refusal names the missing decision: {body}"
    );
}
