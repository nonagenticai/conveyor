//! T9 (#81) D2 — the Preliminary capability: the profile, the Board, maturity and skills.
//!
//! `rbuild -- test -p conveyor-api --test architecture_capability`.

use crate::arch;

use serde_json::json;
use uuid::Uuid;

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

/// The committed evidence for `@verify=ART.4`: the 2026-11-25 acceptance record, the 36 rows
/// `seed_standard_tx` writes. The test reads this committed file rather than an embedded copy, so
/// an edited or stale record fails.
const ACCEPTANCE_RECORD: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/evidence/record/evidence/T9-acceptance-record-2026-11-25.json"
);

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
    assert_eq!(out["owner_role"], "architect", "{out}");

    // The command-driven behavioural test: maturity_plan records the dated milestones under
    // the capability project, naming the assessment in each wbs_node, and an unknown
    // assessment is refused without writing a node.
    let assessment_id =
        Uuid::parse_str(out["assessment_id"].as_str().expect("the assessment id")).expect("a uuid");
    let project = arch::project(&f.running, "architecture").await;
    let milestones = [
        (
            "Baseline: the nine dimensions recorded at 2026-11-19",
            "2026-12-19",
        ),
        (
            "Stage 1: the adopted milestone definitions are met and reviewed",
            "2027-01-15",
        ),
    ];
    let planned = arch::created(
        &f.running,
        "architecture.maturity_plan",
        json!({
            "project_id": project,
            "assessment_id": assessment_id,
            "milestones": milestones
                .iter()
                .map(|(title, date)| json!({ "title": title, "target_date": date }))
                .collect::<Vec<_>>(),
        }),
        None,
    )
    .await;
    let node_ids = planned["node_ids"].as_array().expect("node_ids");
    assert_eq!(node_ids.len(), 2, "{planned}");
    let project_id = Uuid::parse_str(&project).expect("the project id");
    let assessment_text = assessment_id.to_string();
    let rows: Vec<(String, String, serde_json::Value)> = sqlx::query_as(
        "SELECT kind, title, meta FROM wbs_node
          WHERE tenant_id = $1 AND project_id = $2
            AND kind = 'milestone' AND meta->>'assessment_id' = $3
          ORDER BY position, created_at, id",
    )
    .bind(f.seeded.tenant_id)
    .bind(project_id)
    .bind(assessment_text.as_str())
    .fetch_all(&f.pg.super_pool)
    .await
    .expect("read the planned wbs_node rows");
    assert_eq!(rows.len(), 2, "{rows:?}");
    for (index, (kind, title, meta)) in rows.iter().enumerate() {
        assert_eq!(kind, "milestone", "{rows:?}");
        assert_eq!(title, milestones[index].0, "{rows:?}");
        assert_eq!(meta["target_date"], milestones[index].1, "{meta}");
        assert_eq!(
            meta["assessment_id"].as_str(),
            Some(assessment_text.as_str()),
            "{meta}"
        );
    }

    let unknown = Uuid::now_v7();
    let (status, refused) = arch::call(
        &f.running,
        "architecture.maturity_plan",
        json!({
            "project_id": project,
            "assessment_id": unknown,
            "milestones": [{ "title": "must not be written", "target_date": "2027-01-15" }],
        }),
        None,
    )
    .await;
    assert_eq!(status, 404, "{refused}");
    let count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM wbs_node
          WHERE tenant_id = $1 AND project_id = $2
            AND kind = 'milestone' AND meta->>'assessment_id' = $3",
    )
    .bind(f.seeded.tenant_id)
    .bind(project_id)
    .bind(assessment_text.as_str())
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("count the project milestones");
    assert_eq!(
        count, 2,
        "an unknown assessment wrote a wbs_node: {refused}"
    );
}

#[tokio::test]
async fn a_duplicate_maturity_group_is_removed_against_its_identical_twin() {
    let f = arch::fixture().await;
    let stage = "under development (baseline 2026-11-19)";
    let scores: Vec<_> = DIMENSIONS
        .iter()
        .enumerate()
        .map(|(index, key)| json!({ "key": key, "score": (index % 4) as i32 }))
        .collect();
    let duplicate = Uuid::now_v7();
    let retained = Uuid::now_v7();
    for id in [duplicate, retained] {
        arch::created(
            &f.running,
            "architecture.maturity_assess",
            json!({ "assessment_id": id, "stage": stage, "scores": scores }),
            None,
        )
        .await;
    }
    // A different group is not a duplicate of anything, so its removal is refused.
    let unique = Uuid::now_v7();
    let different: Vec<_> = DIMENSIONS
        .iter()
        .map(|key| json!({ "key": key, "score": 1 }))
        .collect();
    arch::created(
        &f.running,
        "architecture.maturity_assess",
        json!({ "assessment_id": unique, "stage": "baseline (other)", "scores": different }),
        None,
    )
    .await;
    let (status, refused) = f
        .running
        .invoke_gated(
            &f.pg,
            f.seeded.tenant,
            "architecture.assessments_remove",
            "dev:alice",
            json!({ "assessment_id": unique, "reason": "not duplicated" }),
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        arch::output(&refused)["type"],
        "architecture_assessment_not_duplicate",
        "{refused}"
    );

    let (status, body) = f
        .running
        .invoke_gated(
            &f.pg,
            f.seeded.tenant,
            "architecture.assessments_remove",
            "dev:alice",
            json!({ "assessment_id": duplicate, "reason": "ART.16 duplicate group" }),
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let removed = arch::output(&body);
    assert_eq!(removed["removed"], duplicate.to_string(), "{removed}");
    assert_eq!(removed["retained"], retained.to_string(), "{removed}");

    let listed = arch::ok(
        &f.running,
        "architecture.maturity_list",
        json!({ "stage": stage }),
        None,
    )
    .await;
    let items = listed["items"].as_array().expect("items");
    assert_eq!(
        items.len(),
        1,
        "the duplicate baseline group survived: {listed}"
    );
    assert_eq!(items[0]["assessment_id"], retained.to_string(), "{listed}");
    let gone = arch::ok(
        &f.running,
        "architecture.maturity_list",
        json!({ "assessment_id": duplicate }),
        None,
    )
    .await;
    assert!(
        gone["items"].as_array().expect("items").is_empty(),
        "the duplicate group was not removed: {gone}"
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
        json!({ "role": "Architect", "job_key": "architect", "scores": six }),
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
    // The stored and echoed role is trimmed (no whitespace echo in the output).
    let out = arch::created(
        &f.running,
        "architecture.skills_assess",
        json!({ "role": "  Architect  ", "job_key": "architect", "scores": all }),
        None,
    )
    .await;
    assert_eq!(out["role"], "Architect", "{out}");
    assert_eq!(out["job_key"], "architect", "{out}");
    assert_eq!(out["owner_role"], "architect", "{out}");
    assert_eq!(
        out["categories"].as_array().expect("categories").len(),
        7,
        "{out}"
    );
}

#[tokio::test]
async fn a_skills_assessment_links_its_role_and_job_key_to_the_catalogue() {
    let f = arch::fixture().await;
    let all: Vec<_> = SKILLS
        .iter()
        .map(|key| json!({ "key": key, "score": 3 }))
        .collect();

    // Unknown job_key.
    let (status, refused) = arch::call(
        &f.running,
        "architecture.skills_assess",
        json!({ "role": "Architect", "job_key": "no_such_job", "scores": all }),
        None,
    )
    .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(refused["errors"][0]["field"], "job_key", "{refused}");
    assert_eq!(
        refused["errors"][0]["code"], "job_key_not_found",
        "{refused}"
    );

    // Empty job_key is required in practice.
    let (status, refused) = arch::call(
        &f.running,
        "architecture.skills_assess",
        json!({ "role": "Architect", "job_key": "  ", "scores": all }),
        None,
    )
    .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(refused["errors"][0]["field"], "job_key", "{refused}");
    assert_eq!(
        refused["errors"][0]["code"], "job_key_required",
        "{refused}"
    );

    // A role that matches neither the catalogue job_key nor its title is refused.
    let (status, refused) = arch::call(
        &f.running,
        "architecture.skills_assess",
        json!({ "role": "solution_architect", "job_key": "architect", "scores": all }),
        None,
    )
    .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(refused["errors"][0]["field"], "role", "{refused}");
    assert_eq!(
        refused["errors"][0]["code"], "role_job_mismatch",
        "{refused}"
    );

    // The job_key and title comparisons are case-insensitive and the response/stored role is
    // trimmed. Seed a second catalogue position whose job_key and title differ in shape.
    arch::seed_job(
        &f.pg,
        f.seeded.tenant_id,
        "solution_architect",
        "Solution architect",
    )
    .await;
    // Role equals the catalogue job_key ignoring case.
    let by_job_key = arch::created(
        &f.running,
        "architecture.skills_assess",
        json!({
            "role": "SOLUTION_ARCHITECT",
            "job_key": "solution_architect",
            "scores": all,
        }),
        None,
    )
    .await;
    assert_eq!(by_job_key["role"], "SOLUTION_ARCHITECT", "{by_job_key}");
    assert_eq!(by_job_key["job_key"], "solution_architect", "{by_job_key}");

    // Role equals the catalogue title ignoring case; whitespace is trimmed in the output and
    // the stored row.
    let by_title = arch::created(
        &f.running,
        "architecture.skills_assess",
        json!({
            "role": "  solution architect  ",
            "job_key": "solution_architect",
            "scores": all,
        }),
        None,
    )
    .await;
    assert_eq!(by_title["role"], "solution architect", "{by_title}");
    assert_eq!(by_title["job_key"], "solution_architect", "{by_title}");
    let stored_group = Uuid::parse_str(
        by_title["assessment_id"]
            .as_str()
            .expect("the skills assessment id"),
    )
    .expect("a uuid");
    let stored_role: String = sqlx::query_scalar(
        "SELECT role FROM architecture_skill_assessment
          WHERE tenant_id = $1 AND assessment_id = $2
          ORDER BY category LIMIT 1",
    )
    .bind(f.seeded.tenant_id)
    .bind(stored_group)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("read the stored trimmed role");
    assert_eq!(stored_role, "solution architect");

    // A legacy free-text role row (recorded before the link) remains readable and carries the
    // owner_role default `architect` without a backfill.
    let legacy_group = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO architecture_skill_assessment
             (tenant_id, assessment_id, role, job_key, category, proficiency)
         VALUES ($1, $2, 'legacy free-text role', 'architect', 'general', 2)",
    )
    .bind(f.seeded.tenant_id)
    .bind(legacy_group)
    .execute(&f.pg.super_pool)
    .await
    .expect("insert a legacy free-text skills row");
    let listed = arch::ok(
        &f.running,
        "architecture.skills_list",
        json!({ "assessment_id": legacy_group }),
        None,
    )
    .await;
    let items = listed["items"].as_array().expect("items");
    assert_eq!(items.len(), 1, "{listed}");
    assert_eq!(items[0]["role"], "legacy free-text role", "{listed}");
    assert_eq!(items[0]["job_key"], "architect", "{listed}");
    assert_eq!(items[0]["owner_role"], "architect", "{listed}");

    // A valid catalogue job_key links and records the runtime owner.
    let out = arch::created(
        &f.running,
        "architecture.skills_assess",
        json!({ "role": "Architect", "job_key": "architect", "scores": all }),
        None,
    )
    .await;
    assert_eq!(out["role"], "Architect", "{out}");
    assert_eq!(out["job_key"], "architect", "{out}");
    assert_eq!(out["owner_role"], "architect", "{out}");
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
    arch::seed_job(
        &f.pg,
        f.seeded.tenant_id,
        "solution_architect",
        "Solution architect",
    )
    .await;
    let group = "018f0000-0000-7000-8000-000000000385";
    let all: Vec<_> = SKILLS
        .iter()
        .map(|key| json!({ "key": key, "score": 4 }))
        .collect();
    for (role, job_key) in [
        ("Architect", "architect"),
        ("Solution architect", "solution_architect"),
    ] {
        arch::created(
            &f.running,
            "architecture.skills_assess",
            json!({
                "assessment_id": group,
                "role": role,
                "job_key": job_key,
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
        assert_eq!(item["owner_role"], "architect", "{listed}");
        assert_eq!(
            item["categories"].as_array().expect("categories").len(),
            7,
            "{listed}"
        );
    }

    let one = arch::ok(
        &f.running,
        "architecture.skills_list",
        json!({ "role": "Solution architect" }),
        None,
    )
    .await;
    let items = one["items"].as_array().expect("items");
    assert_eq!(items.len(), 1, "{one}");
    assert_eq!(items[0]["role"], "Solution architect", "{one}");
    assert_eq!(items[0]["job_key"], "solution_architect", "{one}");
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

// @verify=ART.2 — the mandatory pack covers the eight E–H artefacts and the four Phase-E
// category documents, each resolving to a live type.
#[tokio::test]
async fn the_mandatory_pack_covers_phases_e_to_h() {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let read = arch::ok(&f.running, "architecture.profile_get", json!({}), None).await;
    let standard = read["standard"].as_array().expect("the standard");
    let phase_e = [
        "gap_analysis",
        "candidate_solutions",
        "project_context_diagram",
        "benefits_diagram",
    ];
    let rest = [
        "implementation_migration_plan",
        "compliance_review",
        "architecture_change_request",
        "architecture_requirement",
    ];
    for key in phase_e.iter().chain(rest.iter()) {
        let row = standard
            .iter()
            .find(|row| row["key"].as_str() == Some(*key))
            .unwrap_or_else(|| panic!("the mandatory pack is missing {key}: {read}"));
        assert_eq!(row["mandatory"], true, "{row}");
        let phase = row["phase_code"].as_str().unwrap_or_default();
        assert!(
            ["e", "f", "g", "h"].contains(&phase),
            "{key} is outside E–H: {row}"
        );
    }
    let e_count = standard
        .iter()
        .filter(|row| row["phase_code"] == "e" && row["mandatory"] == true)
        .count();
    assert!(
        e_count >= 4,
        "the Phase-E category document set is incomplete ({e_count}): {read}"
    );
}

// @verify=ART.3 — the served Phase-E requirement set is non-empty and the pack check cannot be
// satisfied by an empty set.
#[tokio::test]
async fn the_phase_e_requirement_set_is_not_empty() {
    let f = arch::fixture().await;
    // An empty Phase-E tailoring still serves the standard's mandatory set: the pack check
    // joins `artifact_type.mandatory`, so an empty request cannot pass the gate.
    arch::tailor(&f, json!({ "e": [] }), json!({})).await;
    let read = arch::ok(&f.running, "architecture.profile_get", json!({}), None).await;
    let requirements = &read["profile"]["artifact_requirements"]["e"];
    let mut keys: Vec<String> = Vec::new();
    match requirements {
        serde_json::Value::Array(items) => keys.extend(
            items
                .iter()
                .filter_map(|value| value.as_str().map(str::to_owned)),
        ),
        serde_json::Value::Object(plateaus) => {
            for set in plateaus.values() {
                if let serde_json::Value::Array(items) = set {
                    keys.extend(
                        items
                            .iter()
                            .filter_map(|value| value.as_str().map(str::to_owned)),
                    );
                }
            }
        }
        other => panic!("the Phase-E requirements are not a set: {other}"),
    }
    assert!(
        !keys.is_empty(),
        "the served Phase-E requirement set is empty: {read}"
    );
    let standard = read["standard"].as_array().expect("the standard");
    let mandatory_e: Vec<_> = standard
        .iter()
        .filter(|row| row["phase_code"] == "e" && row["mandatory"] == true)
        .collect();
    assert!(
        !mandatory_e.is_empty(),
        "the mandatory pack carries no Phase-E row: {read}"
    );
    for key in &keys {
        assert!(
            mandatory_e
                .iter()
                .any(|row| row["key"].as_str() == Some(key.as_str())),
            "{key} is not a mandatory Phase-E type: {read}"
        );
    }
}

// @verify=ART.5 — a board leaves draft through its transition action, and an unknown target
// state is refused.
#[tokio::test]
async fn a_board_transitions_out_of_draft() {
    let f = arch::fixture().await;
    let board = arch::created(
        &f.running,
        "architecture.board_open",
        json!({
            "kind": "architecture_board",
            "key": "transition-board",
            "name": "Transition board",
            "charter": "commission the board",
            "commissioning_authority": "P0 programme board",
            "decision_limits": { "approval": "transitions" },
            "members": [{ "role": "chief architect" }],
        }),
        None,
    )
    .await;
    assert_eq!(board["status"], "draft", "{board}");
    let id = arch::id_of(&board);
    arch::created(
        &f.running,
        "architecture.board_decide",
        json!({
            "body_id": id,
            "decision": "approved",
            "evidence": { "charter": "commission the board" },
            "subject_kind": "board",
        }),
        None,
    )
    .await;
    let read = arch::ok(
        &f.running,
        "architecture.board_get",
        json!({ "id": id }),
        None,
    )
    .await;
    assert_eq!(
        read["status"], "active",
        "the board did not leave draft: {read}"
    );

    // An unknown target state is not a transition.
    let (status, refused) = arch::call(
        &f.running,
        "architecture.board_decide",
        json!({ "body_id": id, "decision": "activated", "subject_kind": "board" }),
        None,
    )
    .await;
    assert_eq!(
        status, 409,
        "an unknown target state was accepted: {refused}"
    );
}

// @verify=ART.10 — a profile adoption citing an unknown board decision is refused, so v1-w2a-3
// no longer reproduces.
#[tokio::test]
async fn profile_adoption_refuses_an_unknown_board_decision() {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let read = arch::ok(&f.running, "architecture.profile_get", json!({}), None).await;
    let standard = read["standard"].as_array().expect("the standard").to_vec();
    let input = json!({
        "key": "adm",
        "name": "Tailored ADM",
        "phase_set": ["preliminary", "a", "b", "c", "d", "e", "f", "g", "h"],
        "artifact_requirements": arch::with_mandatory(&standard, json!({})),
        "contract_kinds": {},
        "adopt_with_decision_id": Uuid::now_v7(),
    });
    let (status, refused) =
        arch::call(&f.running, "architecture.profile_tailor", input, None).await;
    assert_eq!(
        status, 409,
        "an unknown board decision adopted a profile: {refused}"
    );
    assert_eq!(
        refused["type"], "architecture_profile_decision_required",
        "{refused}"
    );
}

// @verify=ART.4 — applying the content pack regenerates the 2026-11-25 acceptance record
// exactly; the served rows equal the committed evidence file, so a stale or edited copy fails,
// and a second application is a no-op, so the record is derived from the pack.
#[tokio::test]
async fn the_2026_11_25_acceptance_record_is_regenerated() {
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
    let committed = std::fs::read_to_string(ACCEPTANCE_RECORD).unwrap_or_else(|error| {
        panic!("the committed acceptance record {ACCEPTANCE_RECORD} is unreadable: {error}")
    });
    let document: serde_json::Value = serde_json::from_str(&committed)
        .unwrap_or_else(|error| panic!("the committed acceptance record is not JSON: {error}"));
    let mut record: Vec<(String, String, String, String, bool)> = document["rows"]
        .as_array()
        .expect("the committed acceptance record names its rows")
        .iter()
        .map(|row| {
            (
                row["key"].as_str().expect("a committed key").to_owned(),
                row["artifact_kind"]
                    .as_str()
                    .expect("a committed kind")
                    .to_owned(),
                row["phase_code"]
                    .as_str()
                    .expect("a committed phase")
                    .to_owned(),
                row["plateau"]
                    .as_str()
                    .expect("a committed plateau")
                    .to_owned(),
                row["mandatory"]
                    .as_bool()
                    .expect("a committed mandatory flag"),
            )
        })
        .collect();
    record.sort();
    assert_eq!(
        served, record,
        "the served pack differs from the committed acceptance record at {ACCEPTANCE_RECORD}"
    );

    // The record regenerates: re-applying the pack inserts nothing and changes nothing.
    arch::seed_standard(&f).await;
    let second = arch::ok(&f.running, "architecture.profile_get", json!({}), None).await;
    assert_eq!(
        second["standard"], first["standard"],
        "a second application changed the record"
    );
}

/// The milestones of an assessment's plan: `(id, title, target date)`.
async fn plan_rows(f: &arch::Fixture, assessment: &str) -> Vec<(Uuid, String, Option<String>)> {
    sqlx::query_as(
        "SELECT id, title, meta->>'target_date' FROM wbs_node
          WHERE tenant_id = $1 AND kind = 'milestone' AND meta->>'assessment_id' = $2
          ORDER BY position, created_at, id",
    )
    .bind(f.seeded.tenant_id)
    .bind(assessment)
    .fetch_all(&f.pg.super_pool)
    .await
    .expect("read the planned milestones")
}

/// #3154: the date of a target plan is a field. A milestone recorded before the field existed is
/// dated in place when the plan is recorded again.
///
/// @verify=ARCHPK.132
#[tokio::test]
async fn a_maturity_milestone_is_refused_without_a_date_and_dated_in_place() {
    let f = arch::fixture().await;
    let scores: Vec<_> = DIMENSIONS
        .iter()
        .map(|key| json!({ "key": key, "score": 2 }))
        .collect();
    let assessed = arch::created(
        &f.running,
        "architecture.maturity_assess",
        json!({ "stage": "baseline", "scores": scores }),
        None,
    )
    .await;
    let assessment = assessed["assessment_id"]
        .as_str()
        .expect("the assessment id")
        .to_owned();
    let project = arch::project(&f.running, "architecture").await;
    let plan = |milestone: serde_json::Value| json!({ "project_id": project, "assessment_id": assessment, "milestones": [milestone] });

    for undated in [
        json!({ "title": "2027-01-15 — Stage 1 reviewed" }),
        json!({ "title": "Stage 1 reviewed", "target_date": "next month" }),
        json!("2027-01-15 — Stage 1 reviewed"),
    ] {
        let (status, refused) = arch::call(
            &f.running,
            "architecture.maturity_plan",
            plan(undated.clone()),
            None,
        )
        .await;
        assert_eq!(status, 422, "{undated} was accepted: {refused}");
    }
    assert!(plan_rows(&f, &assessment).await.is_empty());

    // A row as the earlier version wrote it: the date is only text in the title.
    let title = "2027-01-15 — Stage 1 target reviewed";
    let old: Uuid = sqlx::query_scalar(
        "INSERT INTO wbs_node (tenant_id, project_id, position, kind, title, status, meta)
         VALUES ($1, $2, 0, 'milestone', $3, 'open', $4) RETURNING id",
    )
    .bind(f.seeded.tenant_id)
    .bind(Uuid::parse_str(&project).expect("the project id"))
    .bind(title)
    .bind(json!({ "assessment_id": assessment }))
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("insert the undated milestone");
    for _ in 0..2 {
        let planned = arch::created(
            &f.running,
            "architecture.maturity_plan",
            plan(json!({ "title": title, "target_date": "2027-01-15" })),
            None,
        )
        .await;
        assert_eq!(planned["node_ids"], json!([old]), "{planned}");
        assert_eq!(
            plan_rows(&f, &assessment).await,
            [(old, title.to_owned(), Some("2027-01-15".to_owned()))]
        );
    }
    let (status, refused) = arch::call(
        &f.running,
        "architecture.maturity_plan",
        plan(json!({ "title": title, "target_date": "2027-02-15" })),
        None,
    )
    .await;
    assert_eq!(status, 409, "a recorded date was moved: {refused}");
    assert_eq!(
        plan_rows(&f, &assessment).await[0].2.as_deref(),
        Some("2027-01-15")
    );
}

/// #3137: an assessment cannot rest on a phase the gate refuses, and a recorded one is reported
/// as evidenced only while the gate accepts that phase.
///
/// @verify=ARCHPK.133
#[tokio::test]
async fn a_maturity_claim_stands_only_while_the_gate_accepts_its_phase() {
    let f = arch::fixture().await;
    arch::tailor(&f, json!({}), json!({})).await;
    let project = arch::project(&f.running, "architecture").await;
    let scores: Vec<_> = DIMENSIONS
        .iter()
        .map(|key| json!({ "key": key, "score": 3 }))
        .collect();
    let assess = |evidence: serde_json::Value| json!({ "stage": "Stage 1", "scores": scores, "evidence": evidence });
    let claim = json!({ "rests_on": [{ "project_id": project, "phase_code": "preliminary" }] });
    let action = "architecture.maturity_assess";

    // The gate refuses the phase: its artefacts are missing.
    let (status, refused) = arch::call(&f.running, action, assess(claim.clone()), None).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        refused["type"], "architecture_maturity_claim_refused",
        "{refused}"
    );
    assert!(refused.to_string().contains("principles"), "{refused}");
    for broken in [
        json!({ "rests_on": "preliminary" }),
        json!({ "rests_on": [{ "project_id": project, "phase_code": "z" }] }),
        json!({ "rests_on": [{ "phase_code": "preliminary" }] }),
    ] {
        let (status, refused) = arch::call(&f.running, action, assess(broken), None).await;
        assert_eq!(status, 422, "{refused}");
    }

    // The artefacts are approved, but the phase itself is not accepted yet.
    for (key, kind) in [
        ("principles_catalog", "principles_catalog"),
        ("principle_derivation", "diagram"),
        ("principle_realization", "diagram"),
    ] {
        let type_id = arch::type_id(&f.running, key).await;
        let extra = arch::artifact_extra(&f, &project, key, kind, type_id).await;
        let created = arch::artifact(&f.running, "preliminary", "psa", kind, key, extra).await;
        arch::approve_artifact(&f, &arch::id_of(&created)).await;
    }
    let (status, refused) = arch::call(&f.running, action, assess(claim.clone()), None).await;
    assert_eq!(status, 409, "{refused}");
    assert!(refused.to_string().contains("node is open"), "{refused}");
    let recorded: i64 =
        sqlx::query_scalar("SELECT count(*) FROM architecture_maturity WHERE tenant_id = $1")
            .bind(f.seeded.tenant_id)
            .fetch_one(&f.pg.super_pool)
            .await
            .expect("count the maturity rows");
    assert_eq!(recorded, 0, "a refused assessment left rows");

    let (status, advanced) = arch::advance(&f, &project, "preliminary").await;
    assert_eq!(status, 200, "{advanced}");
    let accepted = arch::created(&f.running, action, assess(claim), None).await;
    assert_eq!(accepted["state"], "evidenced", "{accepted}");
    assert!(accepted["refusal"].is_null(), "{accepted}");

    // An assessment that names no phase is stored, and claims nothing.
    let unbased = arch::created(
        &f.running,
        action,
        assess(json!({ "method": "a review judgement" })),
        None,
    )
    .await;
    assert_eq!(unbased["state"], "not-evidenced", "{unbased}");
    assert_eq!(
        unbased["refusal"], "architecture_maturity_basis_missing",
        "{unbased}"
    );

    // The phase is opened again: the recorded claim falls with it, its scores stay.
    sqlx::query(
        "UPDATE wbs_node SET status = 'open'
          WHERE tenant_id = $1 AND project_id = $2 AND kind = 'phase'
            AND meta->>'phase_code' = 'preliminary'",
    )
    .bind(f.seeded.tenant_id)
    .bind(Uuid::parse_str(&project).expect("the project id"))
    .execute(&f.pg.super_pool)
    .await
    .expect("reopen the phase");
    let listed = arch::ok(
        &f.running,
        "architecture.maturity_list",
        json!({ "assessment_id": accepted["assessment_id"] }),
        None,
    )
    .await;
    let item = &listed["items"][0];
    assert_eq!(item["state"], "not-evidenced", "{listed}");
    assert_eq!(
        item["refusal"], "architecture_maturity_claim_refused",
        "{listed}"
    );
    assert_eq!(
        item["dimensions"].as_array().map(Vec::len),
        Some(DIMENSIONS.len()),
        "{listed}"
    );
}
