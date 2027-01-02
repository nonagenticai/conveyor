//! S13's default process catalogue (`seed/processes/**`): parse, validate, apply.
//!
//! The properties, each a way this could go wrong silently:
//!
//! 1. **The exemplar parses to its documented shape** — four processes and five SOPs.
//! 2. **Apply is idempotent** — a second run inserts nothing, creates no version 2 and leaves
//!    every id where it was. A loader that re-published would leave `version = 2` behind.
//! 3. **A malformed file is refused with the typed error** naming the file, the process and the
//!    step, before any write.
//!
//! `rbuild -- test -p conveyor-store --test process_seed -- --nocapture`.

use crate::support;

use conveyor_domain::TenantId;
use conveyor_domain::template::{StepOutcome, TemplateCtx, resolve};
use conveyor_store::process_seed::{self, ProcessSeedError, SeedCounts};
use uuid::Uuid;

fn tenant(seed: &support::Seeded) -> TenantId {
    TenantId::from_uuid(seed.tenant).expect("non-nil")
}

/// `(position, kind, actor, action, procedure_id, process_agent_id, capability_id)`.
type StepColumns = (
    i32,
    String,
    String,
    Option<String>,
    Option<Uuid>,
    Option<Uuid>,
    Option<Uuid>,
);

/// `(role, process_key, status, prompt_ref, model_ref, max_iterations, timeout_secs)`.
type AgentColumns = (
    String,
    Option<String>,
    String,
    Option<String>,
    String,
    i32,
    i32,
);

#[test]
fn the_exemplar_type_file_yields_four_processes_and_five_sops() {
    let catalogue = process_seed::catalogue().expect("the embedded catalogue validates");

    let exemplar = catalogue
        .types
        .iter()
        .find(|file| file.card_type == "development_bug_fix")
        .expect("the exemplar type file is embedded");

    assert_eq!(exemplar.processes.len(), 4, "one process per list stage");
    assert_eq!(
        exemplar.sops.len(),
        5,
        "four stage SOPs plus the computed-move SOP"
    );
    assert_eq!(exemplar.agents.len(), 1, "the type's one process agent");
    assert_eq!(exemplar.capability, "development");

    let mut stages: Vec<&str> = exemplar
        .processes
        .iter()
        .map(|process| {
            process
                .list
                .as_deref()
                .expect("a type process names its list stage")
        })
        .collect();
    stages.sort_unstable();
    assert_eq!(stages, ["doing", "done", "qa", "ready"]);

    // Every step resolves inside the file — the validation the loader enforces.
    let agent = &exemplar.agents[0];
    assert_eq!(agent.key, "development_bug_fix");
    assert_eq!(agent.prompt_ref().as_deref(), Some("agent@1"));
    for process in &exemplar.processes {
        for step in &process.steps {
            assert!(
                exemplar.sops.iter().any(|sop| sop.key == step.sop),
                "{} step {} names an undefined SOP {}",
                process.key,
                step.position,
                step.sop
            );
            if let Some(key) = step.process_agent.as_deref() {
                assert!(
                    exemplar.agents.iter().any(|agent| agent.key == key),
                    "{} step {} names an undefined agent {key}",
                    process.key,
                    step.position
                );
            }
        }
    }
}

/// `@verify=AGCTX.3` — each coach step is judged on what it produces: step 1's SOP carries only
/// the triage criterion and step 2's only the remedy criterion. The two structural criteria are
/// engine tests, not judge criteria, and no step points at the retired four-criterion SOP.
#[test]
fn the_coach_steps_carry_their_own_sop() {
    let catalogue = process_seed::catalogue().expect("the embedded catalogue validates");
    let named = catalogue.named.as_ref().expect("named.yaml is embedded");
    let process = named
        .processes
        .iter()
        .find(|process| process.key == "cap.kanban_coach.handle_error.v2")
        .expect("the coach v2 process is embedded");
    let step = |position: i32| {
        process
            .steps
            .iter()
            .find(|step| step.position == position)
            .unwrap_or_else(|| panic!("the coach v2 process has a step {position}"))
    };
    assert_eq!(
        step(1).sop,
        "cap.kanban_coach.handle_error.v2.triage.sop",
        "step 1 is judged on the triage it produces"
    );
    assert_eq!(
        step(2).sop,
        "cap.kanban_coach.handle_error.v2.remedy.sop",
        "step 2 is judged on the remedy it produces"
    );

    let triage_sop = named
        .sops
        .iter()
        .find(|sop| sop.key == step(1).sop)
        .expect("step 1's SOP is embedded");
    let remedy_sop = named
        .sops
        .iter()
        .find(|sop| sop.key == step(2).sop)
        .expect("step 2's SOP is embedded");
    let criteria = |sop: &process_seed::SopSpec| -> Vec<String> {
        sop.acceptance_criteria
            .as_array()
            .expect("the criteria are an array")
            .iter()
            .filter_map(|criterion| criterion["name"].as_str().map(|name| name.to_owned()))
            .collect()
    };
    assert_eq!(
        criteria(triage_sop),
        ["the_triage_names_one_closed_class"],
        "the triage SOP carries only the triage criterion"
    );
    assert_eq!(
        criteria(remedy_sop),
        ["the_remedy_comes_from_the_class"],
        "the remedy SOP carries only the remedy criterion"
    );
    // Both coach steps are engine-enforced: `coach.triage` refuses an out-of-set class, an
    // out-of-range confidence and an empty narrative, and `coach.remedy` computes the class's one
    // remedy. The SOPs therefore carry a deterministic checker — a laya verdict on a one-shot
    // step added noise (measured 0.8796 accept / 0.6093 reject on equivalent triages) and its
    // reject could not rerun the action (coach#1642). The criteria texts stay the contract.
    // The triage must also land its call: an agent that stopped on a refused tool recorded no
    // triage, and `tools_accepted` rejects the step instead of handing the remedy nothing (#4594).
    for (sop, rule) in [(triage_sop, "tools_accepted"), (remedy_sop, "non_empty")] {
        let inspection = &sop.inspection;
        assert_eq!(
            inspection["kind"],
            serde_json::json!("checker"),
            "{inspection}"
        );
        assert_eq!(inspection["rule"], serde_json::json!(rule), "{inspection}");
    }
    // The structural criteria are engine tests: no SOP may carry them as judge criteria.
    // `one_interruption_one_card` is bound to
    // crates/actions/tests/coach.rs::an_interruption_yields_one_coach_card_one_triage_and_one_remedy
    // (with `a_duplicate_remedy_is_refused`, `a_repeat_signature_escalates_instead_of_a_second_card`,
    // `an_escalated_signature_is_not_retried`, `a_failed_coach_run_never_opens_a_coach_card`,
    // `a_nested_coach_run_is_refused`, `the_coach_chain_settles_at_one_card`);
    // `a_systemic_class_opens_one_kata` is bound to
    // crates/actions/tests/coach.rs::a_systemic_class_opens_one_measured_kata (with
    // `a_systemic_class_without_a_pinned_instrument_escalates`, `a_transient_class_opens_no_kata`).
    for sop in &named.sops {
        let names: Vec<&str> = sop
            .acceptance_criteria
            .as_array()
            .map(|criteria| criteria.iter().filter_map(|c| c["name"].as_str()).collect())
            .unwrap_or_default();
        for structural in [
            "one_interruption_one_card",
            "a_systemic_class_opens_one_kata",
        ] {
            assert!(
                !names.contains(&structural),
                "{structural} is an engine test, not a criterion on {}",
                sop.key
            );
        }
    }

    // No step of any named process points at the retired four-criterion SOP.
    for process in &named.processes {
        for step in &process.steps {
            assert_ne!(
                step.sop, "cap.kanban_coach.handle_error.v2.sop",
                "{} step {} still points at the four-criterion SOP",
                process.key, step.position
            );
        }
    }
    assert!(
        named
            .sops
            .iter()
            .all(|sop| sop.key != "cap.kanban_coach.handle_error.v2.sop"),
        "the four-criterion SOP is retired from the file"
    );
}

/// The architecture task's READY process composes the draft artefact from the agent's answer:
/// the live content is seed content too, so the seed must carry the same three steps and the
/// acceptance that names the answer as the document body (#338).
#[test]
fn the_architecture_task_ready_process_composes_the_artefact_from_the_agents_answer() {
    let catalogue = process_seed::catalogue().expect("the embedded catalogue validates");
    let file = catalogue
        .types
        .iter()
        .find(|file| file.card_type == "architecture_task")
        .expect("the architecture_task type file is embedded");

    let ready = file
        .processes
        .iter()
        .find(|process| process.key == "architecture_task.READY")
        .expect("the READY process is embedded");
    let steps: Vec<(&str, &str)> = ready
        .steps
        .iter()
        .map(|step| {
            (
                step.kind.as_deref().unwrap_or("inferred"),
                step.action.as_str(),
            )
        })
        .collect();
    assert_eq!(
        steps,
        [
            ("agent", "agent.run"),
            ("computed", "documents.compose"),
            ("computed", "cards.move"),
        ],
        "the agent's answer is composed into the artefact, then the card moves"
    );

    let sop = file
        .sops
        .iter()
        .find(|sop| sop.key == "architecture_task.ready")
        .expect("the READY SOP is embedded");
    let names: Vec<&str> = sop
        .acceptance_criteria
        .as_array()
        .expect("the criteria are an array")
        .iter()
        .filter_map(|criterion| criterion["name"].as_str())
        .collect();
    assert_eq!(
        names,
        ["outline_within_card_scope", "answer_is_the_document_body"]
    );

    let agent = file
        .agents
        .iter()
        .find(|agent| agent.key == "architecture_task")
        .expect("the agent is embedded");
    assert!(
        agent.allowed_actions.is_empty(),
        "the model writes the answer; the process composes the artefact"
    );
}

/// Seed every capability the embedded catalogue names. `migrate --seed` imports the real 17-row
/// vocabulary; the fixture reads the codes out of the catalogue itself so it survives the
/// catalogue growing file by file.
async fn seed_capabilities(db: &support::TestDb, seed: &support::Seeded) {
    let catalogue = process_seed::catalogue().expect("the embedded catalogue validates");
    let mut codes: Vec<String> = catalogue
        .types
        .iter()
        .map(|file| file.capability.clone())
        .collect();
    for file in &catalogue.types {
        codes.extend(
            file.agents
                .iter()
                .filter_map(|agent| agent.capability.clone()),
        );
        codes.extend(
            file.processes
                .iter()
                .filter_map(|process| process.capability.clone()),
        );
    }
    if let Some(named) = &catalogue.named {
        codes.extend(named.capability.iter().cloned());
        codes.extend(
            named
                .agents
                .iter()
                .filter_map(|agent| agent.capability.clone()),
        );
        codes.extend(
            named
                .processes
                .iter()
                .filter_map(|process| process.capability.clone()),
        );
    }
    codes.sort();
    codes.dedup();
    // ⛔ The fixture must not seed codes the REAL import does not provide. Deriving them from the
    // catalogue alone made this test pass while `seed/capability.json` said `bdd_tdd` and the
    // files said `bddtdd`, and while `kata` existed nowhere — a production `--seed` would refuse
    // the catalogue. Assert against the shipped vocabulary, then insert.
    let shipped: Vec<String> = conveyor_store::seed::capability_export()
        .expect("the embedded capability seed parses")
        .capabilities
        .into_iter()
        .map(|capability| capability.code)
        .collect();
    for code in &codes {
        assert!(
            shipped.contains(code),
            "the process catalogue names capability {code:?}, which seed/capability.json does \
             not import"
        );
    }
    for code in codes {
        sqlx::query(
            "INSERT INTO capability (tenant_id, code, label) VALUES ($1, $2, $2)
             ON CONFLICT (tenant_id, code) DO NOTHING",
        )
        .bind(seed.tenant)
        .bind(&code)
        .execute(&db.super_pool)
        .await
        .expect("seed a catalogue capability");
    }
}

/// The project types that declare phases, read from the SHIPPED catalogue.
///
/// ⛔ Not a hardcoded copy: the map validator resolves a phase against `meta.phases`, so a
/// `seed/catalogue.json` edit that changes a type's phases must move this test (and the loader)
/// with it, never pass against a stale fixture.
fn catalogue_project_types() -> Vec<(String, String, Vec<String>)> {
    let raw = include_str!("../../../seed/catalogue.json");
    let document: serde_json::Value =
        serde_json::from_str(raw).expect("seed/catalogue.json parses");
    document["entries"]
        .as_array()
        .expect("catalogue entries")
        .iter()
        .filter(|entry| entry["kind"] == "project_type")
        .filter_map(|entry| {
            let code = entry["code"].as_str()?.to_owned();
            let label = entry["label"].as_str().unwrap_or(&code).to_owned();
            let phases: Vec<String> = entry["meta"]["phases"]
                .as_array()
                .map(|items| {
                    items
                        .iter()
                        .filter_map(|phase| phase.as_str().map(str::to_owned))
                        .collect()
                })
                .unwrap_or_default();
            (!phases.is_empty()).then_some((code, label, phases))
        })
        .collect()
}

/// Seed the project types `maps.yaml` binds to, with the phases `catalogue.json` declares.
async fn seed_project_types(db: &support::TestDb, seed: &support::Seeded) {
    for (code, label, phases) in catalogue_project_types() {
        sqlx::query(
            "INSERT INTO catalogue_entry (tenant_id, kind, code, label, meta, sort)
             VALUES ($1, 'project_type', $2, $3, $4, 0)",
        )
        .bind(seed.tenant)
        .bind(&code)
        .bind(&label)
        .bind(serde_json::json!({ "phases": phases }))
        .execute(&db.super_pool)
        .await
        .expect("seed a project type");
    }
}

#[tokio::test(flavor = "multi_thread")]
/// @verify=AGWIRE.2.1 — the catalogue seam writes the declared role text into
/// `capability_agent.params.role` (ADR 0028's trigger). The compiled `## Role` section is
/// asserted in `crates/actions/tests/process_agent_resolved.rs`.
async fn applying_the_catalogue_twice_inserts_nothing_and_creates_no_version_two() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "s13-process-seed").await;
    let tenant = tenant(&seed);

    // The capabilities the catalogue's agents hang off. `migrate --seed` imports the real 17-row
    // vocabulary; the loader refuses a file whose capability is absent.
    seed_capabilities(&db, &seed).await;
    seed_project_types(&db, &seed).await;

    let first = process_seed::apply_all(&db.runtime, tenant)
        .await
        .expect("the first apply writes the catalogue");
    assert!(first.processes >= 4, "created: {first:?}");
    assert!(first.sops >= 5, "created: {first:?}");
    assert!(first.agents >= 1, "created: {first:?}");
    assert!(first.card_types >= 1, "created: {first:?}");
    assert_eq!(first.maps, 4, "maps.yaml ships four maps: {first:?}");

    let process_ids: Vec<Uuid> =
        sqlx::query_scalar("SELECT id FROM process WHERE tenant_id = $1 ORDER BY id")
            .bind(seed.tenant)
            .fetch_all(&db.super_pool)
            .await
            .expect("read the process ids");
    assert_eq!(
        process_ids.len(),
        first.processes,
        "every created process is one row"
    );
    let sop_rows: i64 = sqlx::query_scalar("SELECT count(*) FROM procedure WHERE tenant_id = $1")
        .bind(seed.tenant)
        .fetch_one(&db.super_pool)
        .await
        .expect("count the SOPs");
    assert_eq!(sop_rows, first.sops as i64, "every created SOP is one row");

    // The created card type took its label from `seed/catalogue.json`, not from the code.
    let label: String =
        sqlx::query_scalar("SELECT label FROM card_type WHERE tenant_id = $1 AND code = $2")
            .bind(seed.tenant)
            .bind("development_bug_fix")
            .fetch_one(&db.super_pool)
            .await
            .expect("the created card type");
    assert_eq!(label, "Development bug fix");

    // The agent row carries the seed's fields, not `create_agent_tx`'s defaults.
    let agent: AgentColumns = sqlx::query_as(
        "SELECT role, process_key, status, prompt_ref, model_ref, max_iterations, timeout_secs
           FROM capability_agent WHERE tenant_id = $1 AND key = 'development_bug_fix'",
    )
    .bind(seed.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("the created agent");
    assert_eq!(agent.0, "process_agent");
    assert_eq!(agent.1.as_deref(), Some("development_bug_fix"));
    assert_eq!(agent.2, "active");
    assert_eq!(agent.3.as_deref(), Some("agent@1"));
    assert_eq!(agent.4, "local-llm");
    assert_eq!(agent.5, 12);
    assert_eq!(agent.6, 300);

    // ADR 0028: the role text travels in `params.role`, which the compiled role section reads.
    let role_agents: serde_json::Value =
        serde_json::from_str(include_str!("../../../seed/role-agents.json"))
            .expect("the embedded role declaration parses");
    let coach_text = role_agents["role_text"]["cap.kanban_coach.handle_error.v2"]
        .as_str()
        .expect("the coach's declared role text");
    let stored_role: Option<String> = sqlx::query_scalar(
        "SELECT params->>'role' FROM capability_agent
          WHERE tenant_id = $1 AND key = 'cap.kanban_coach.handle_error.v2'",
    )
    .bind(seed.tenant)
    .fetch_optional(&db.super_pool)
    .await
    .expect("the coach's role text");
    assert_eq!(
        stored_role.as_deref(),
        Some(coach_text),
        "the seed writes the declared role text into params.role"
    );
    let tools: Vec<String> = sqlx::query_scalar(
        "SELECT allowed_actions FROM capability_agent
          WHERE tenant_id = $1 AND key = 'development_bug_fix'",
    )
    .bind(seed.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("the created agent's tool surface");
    assert_eq!(
        tools,
        vec![
            "documents.compose",
            "documents.get",
            "documents.list",
            "cards.get",
            "cards.comment",
            "verify.command",
            "tools.call"
        ]
    );

    // The READY process resolved its step's SOP, agent and capability to uuids.
    let ready: Uuid = sqlx::query_scalar(
        "SELECT id FROM process
          WHERE tenant_id = $1 AND key = 'development_bug_fix.READY' AND status = 'published'",
    )
    .bind(seed.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("the published READY process");
    let steps: Vec<StepColumns> = sqlx::query_as(
        "SELECT position, kind, actor, action, procedure_id, process_agent_id, capability_id
               FROM process_step WHERE tenant_id = $1 AND process_id = $2 ORDER BY position",
    )
    .bind(seed.tenant)
    .bind(ready)
    .fetch_all(&db.super_pool)
    .await
    .expect("the READY steps");
    assert_eq!(steps.len(), 2, "readying + the computed move");
    let (position, kind, actor, action, procedure_id, process_agent_id, capability_id) =
        steps[0].clone();
    assert_eq!(position, 1);
    assert_eq!(kind, "agent");
    assert_eq!(actor, "process_agent");
    assert_eq!(action.as_deref(), Some("agent.run"));
    assert!(process_agent_id.is_some(), "the agent key is unresolved");
    assert!(capability_id.is_some(), "the capability code is unresolved");
    let procedure_id = procedure_id.expect("the step names a published SOP");
    let procedure_key: String =
        sqlx::query_scalar("SELECT key FROM procedure WHERE tenant_id = $1 AND id = $2")
            .bind(seed.tenant)
            .bind(procedure_id)
            .fetch_one(&db.super_pool)
            .await
            .expect("the step's SOP");
    assert_eq!(procedure_key, "development_bug_fix.ready");

    // ── the process maps ───────────────────────────────────────────────────────────────────
    let maps: Vec<(Uuid, String, Uuid, i64, serde_json::Value)> = sqlx::query_as(
        "SELECT id, key, project_type_id, version, definition FROM process_map
          WHERE tenant_id = $1 AND status = 'published' ORDER BY key",
    )
    .bind(seed.tenant)
    .fetch_all(&db.super_pool)
    .await
    .expect("the published process maps");
    assert_eq!(maps.len(), 4, "maps.yaml ships exactly four maps");

    // The key, its project type and the exact phase sequence, in order — the loader resolved
    // every node against the project type's `meta.phases`, so a silent drift shows here. The
    // catalogue now carries every SPEC project type; only the three the maps bind are expected.
    let map_keys: Vec<&str> = maps.iter().map(|(_, key, _, _, _)| key.as_str()).collect();
    let mut expected: Vec<(String, Vec<String>)> = catalogue_project_types()
        .into_iter()
        .filter(|(code, _, _)| map_keys.contains(&code.as_str()))
        .map(|(code, _, phases)| (code, phases))
        .collect();
    expected.sort();
    let mut map_ids: Vec<Uuid> = Vec::new();
    for ((id, key, project_type_id, version, definition), (expected_key, phases)) in
        maps.iter().zip(expected)
    {
        map_ids.push(*id);
        assert_eq!(key.as_str(), expected_key);
        assert_eq!(*version, 1, "{key} is published as version 1");

        let catalogue_id: Uuid = sqlx::query_scalar(
            "SELECT id FROM catalogue_entry
              WHERE tenant_id = $1 AND kind = 'project_type' AND code = $2",
        )
        .bind(seed.tenant)
        .bind(key)
        .fetch_one(&db.super_pool)
        .await
        .expect("the seeded project type");
        assert_eq!(
            *project_type_id, catalogue_id,
            "{key} is bound to the uuid of its project type"
        );

        let document: conveyor_domain::process_map::MapDoc =
            serde_json::from_value(definition.clone()).expect("the stored definition is a MapDoc");
        assert_eq!(document.schema, "1");
        assert!(
            document
                .nodes
                .iter()
                .all(|node| node.kind == conveyor_domain::process_map::NodeKind::Phase),
            "{key} draws phases only"
        );
        let refs: Vec<&str> = document
            .nodes
            .iter()
            .map(|node| node.reference.as_str())
            .collect();
        assert_eq!(
            refs.as_slice(),
            phases,
            "{key} stores its project type's phases, in order"
        );
        assert_eq!(
            document.edges.len(),
            phases.len() - 1,
            "{key} links consecutive phases"
        );
        for (index, edge) in document.edges.iter().enumerate() {
            assert_eq!(edge.from, phases[index]);
            assert_eq!(edge.to, phases[index + 1]);
        }
    }

    // ── the second run ──────────────────────────────────────────────────────────────────────
    let second = process_seed::apply_all(&db.runtime, tenant)
        .await
        .expect("the second apply is a no-op");
    assert_eq!(
        second,
        SeedCounts::default(),
        "the second run creates nothing"
    );
    assert_eq!(second.maps, 0, "no map is re-created");

    let after: Vec<Uuid> =
        sqlx::query_scalar("SELECT id FROM process WHERE tenant_id = $1 ORDER BY id")
            .bind(seed.tenant)
            .fetch_all(&db.super_pool)
            .await
            .expect("re-read the process ids");
    assert_eq!(after, process_ids, "the second run changes no id");

    let maps_after: Vec<Uuid> =
        sqlx::query_scalar("SELECT id FROM process_map WHERE tenant_id = $1 ORDER BY id")
            .bind(seed.tenant)
            .fetch_all(&db.super_pool)
            .await
            .expect("re-read the map ids");
    assert_eq!(maps_after.len(), 4, "the second run creates no map");
    map_ids.sort_unstable();
    assert_eq!(maps_after, map_ids, "the second run changes no map id");

    // A re-publish is the one write that would not change a count of published rows; the family
    // version is what catches it.
    let versioned: i64 = sqlx::query_scalar(
        "SELECT (SELECT count(*) FROM process WHERE tenant_id = $1 AND version > 1)
              + (SELECT count(*) FROM procedure WHERE tenant_id = $1 AND version > 1)
              + (SELECT count(*) FROM process_map WHERE tenant_id = $1 AND version > 1)",
    )
    .bind(seed.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("count version 2+ rows");
    assert_eq!(
        versioned, 0,
        "a second apply must publish no new version (process, procedure or map)"
    );
}

// ── the reusable workflows catalogue ─────────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread")]
async fn the_workflows_catalogue_loads() {
    let catalogue = process_seed::catalogue().expect("the embedded catalogue validates");
    assert!(
        !catalogue.workflows.is_empty(),
        "seed/processes/workflows/ ships at least one reusable sequence"
    );
    let keys: Vec<&str> = catalogue
        .workflows
        .iter()
        .map(|workflow| workflow.key.as_str())
        .collect();
    for expected in ["flow.card-brief", "flow.card-note", "flow.document-revise"] {
        assert!(
            keys.contains(&expected),
            "{expected} is in the catalogue: {keys:?}"
        );
    }

    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "s13-workflows").await;
    let tenant = tenant(&seed);
    seed_capabilities(&db, &seed).await;
    seed_project_types(&db, &seed).await;

    let first = process_seed::apply_all(&db.runtime, tenant)
        .await
        .expect("the catalogue applies");
    assert_eq!(
        first.workflows,
        catalogue.workflows.len(),
        "every catalogue workflow is one published row: {first:?}"
    );

    // Each key is published with the document the file declares — a loader that inserted a draft
    // and never published would leave a `call` step unable to resolve it.
    for spec in &catalogue.workflows {
        let (status, definition): (String, serde_json::Value) = sqlx::query_as(
            "SELECT status, definition FROM workflow WHERE tenant_id = $1 AND key = $2",
        )
        .bind(seed.tenant)
        .bind(&spec.key)
        .fetch_one(&db.super_pool)
        .await
        .unwrap_or_else(|error| panic!("{} is a workflow row: {error}", spec.key));
        assert_eq!(status, "published", "{} is published", spec.key);
        assert_eq!(
            definition, spec.definition,
            "{} stores its own document",
            spec.key
        );
    }

    // The workflow limb a `call` step reads resolves against exactly these published keys.
    let published: std::collections::BTreeSet<String> = sqlx::query_scalar(
        "SELECT key FROM workflow WHERE tenant_id = $1 AND status = 'published'",
    )
    .bind(seed.tenant)
    .fetch_all(&db.super_pool)
    .await
    .expect("read the published workflow keys")
    .into_iter()
    .collect();
    for spec in &catalogue.workflows {
        assert!(published.contains(&spec.key), "{} is published", spec.key);
    }

    let ids: Vec<Uuid> =
        sqlx::query_scalar("SELECT id FROM workflow WHERE tenant_id = $1 ORDER BY id")
            .bind(seed.tenant)
            .fetch_all(&db.super_pool)
            .await
            .expect("read the workflow ids");

    let second = process_seed::apply_all(&db.runtime, tenant)
        .await
        .expect("the second apply is a no-op");
    assert_eq!(second.workflows, 0, "a second apply publishes no workflow");
    let after: Vec<Uuid> =
        sqlx::query_scalar("SELECT id FROM workflow WHERE tenant_id = $1 ORDER BY id")
            .bind(seed.tenant)
            .fetch_all(&db.super_pool)
            .await
            .expect("re-read the workflow ids");
    assert_eq!(after, ids, "the second run changes no workflow id");
    let versioned: i64 =
        sqlx::query_scalar("SELECT count(*) FROM workflow WHERE tenant_id = $1 AND version > 1")
            .bind(seed.tenant)
            .fetch_one(&db.super_pool)
            .await
            .expect("count version 2+ workflows");
    assert_eq!(versioned, 0, "no workflow is re-published");
}

// ── the malformed-file refusal ───────────────────────────────────────────────────────────────

fn process_yaml(key: &str, stage: &str, sop: &str) -> String {
    format!(
        "  - key: {key}\n    list: {stage}\n    title: {stage}\n    steps:\n      \
         - {{position: 1, kind: computed, actor: system, sop: {sop}}}\n"
    )
}

fn type_file_yaml(processes: &[(String, String, String)]) -> String {
    let mut yaml = String::from(
        "card_type: broken_type\n\
         capability: development\n\
         agent: {key: broken_type, model: local-llm}\n\
         sops:\n  - {key: broken_type.system, title: System}\n\
         processes:\n",
    );
    for (key, stage, sop) in processes {
        yaml.push_str(&process_yaml(key, stage, sop));
    }
    yaml
}

fn four_processes(bad_sop: &str, duplicate_stage: bool) -> String {
    let stages = if duplicate_stage {
        ["ready", "ready", "qa", "done"]
    } else {
        ["ready", "doing", "qa", "done"]
    };
    let processes: Vec<(String, String, String)> = stages
        .iter()
        .enumerate()
        .map(|(index, stage)| {
            let key = format!("broken_type.{stage}{index}");
            (key, (*stage).to_owned(), bad_sop.to_owned())
        })
        .collect();
    type_file_yaml(&processes)
}

#[test]
fn a_missing_sop_reference_is_refused_with_the_file_process_and_step() {
    let yaml = four_processes("broken_type.missing", false);
    let error = process_seed::parse_type_file("types/broken_type.yaml", &yaml)
        .expect_err("a step naming an undefined SOP is refused");

    match &error {
        ProcessSeedError::UnknownSop {
            file,
            process,
            step,
            sop,
        } => {
            assert_eq!(file, "types/broken_type.yaml");
            assert_eq!(process, "broken_type.ready0");
            assert_eq!(*step, 1);
            assert_eq!(sop, "broken_type.missing");
        }
        other => panic!("expected UnknownSop, got {other:?}"),
    }
    assert!(
        error.to_string().contains("broken_type.missing"),
        "the message names the missing SOP: {error}"
    );
}

#[test]
fn a_duplicate_list_stage_is_refused() {
    let yaml = four_processes("broken_type.system", true);
    let error = process_seed::parse_type_file("types/broken_type.yaml", &yaml)
        .expect_err("two processes for one list stage are refused");

    match &error {
        ProcessSeedError::DuplicateList {
            file,
            process,
            list,
        } => {
            assert_eq!(file, "types/broken_type.yaml");
            assert_eq!(process, "broken_type.ready1", "the second process is named");
            assert_eq!(list, "ready");
        }
        other => panic!("expected DuplicateList, got {other:?}"),
    }
}

/// The loader applies the same step-shape rule `validate_publish` applies, so the catalogue can
/// never carry a shape the executor would mis-dispatch (2026-11-10: the seed wrote an action on
/// `agent` steps that publish refused, which made every catalogue process un-republishable).
#[test]
fn a_step_whose_kind_and_fields_disagree_is_refused_at_parse_time() {
    let cases = [
        // A computed step with no action: the executor would invoke the empty string.
        (
            "    steps:\n      - {position: 1, kind: computed, actor: system, \
             sop: broken_type.system}\n",
            "a computed step must name its action",
        ),
        // The agent primitive on a computed step is a second spelling for `agent`.
        (
            "    steps:\n      - {position: 1, kind: computed, actor: tool_agent, \
             action: agent.run, sop: broken_type.system}\n",
            "is the agent step's primitive",
        ),
        // An agent step naming some other action.
        (
            "    steps:\n      - {position: 1, kind: agent, actor: process_agent, \
             action: cards.move, process_agent: broken_type, sop: broken_type.system}\n",
            "an agent step runs `agent.run`",
        ),
        // A gate step with no gate code.
        (
            "    steps:\n      - {position: 1, kind: gate, actor: system, \
             sop: broken_type.system}\n",
            "a gate step must name its gate_kind",
        ),
        // A call step with no child.
        (
            "    steps:\n      - {position: 1, kind: call, actor: system, \
             sop: broken_type.system}\n",
            "a call step must name its child_process_key",
        ),
    ];
    // A type file needs all four list stages, so the malformed one is the first stage and the
    // other three carry a valid computed step — otherwise the stage check fires first.
    fn stage(key: &str, list: &str, steps: &str) -> String {
        format!("  - key: {key}\n    list: {list}\n    title: {list}\n{steps}")
    }
    const VALID: &str = "    steps:\n      - {position: 1, kind: computed, actor: system, \
                         action: cards.move, sop: broken_type.system}\n";
    for (steps, expected) in cases {
        let yaml = format!(
            "card_type: broken_type\n\
             capability: development\n\
             agent: {{key: broken_type, model: local-llm}}\n\
             sops:\n  - {{key: broken_type.system, title: System}}\n\
             processes:\n{}{}{}{}",
            stage("broken_type.READY", "ready", steps),
            stage("broken_type.DOING", "doing", VALID),
            stage("broken_type.QA", "qa", VALID),
            stage("broken_type.DONE", "done", VALID),
        );
        let error = match process_seed::parse_type_file("types/broken_type.yaml", &yaml) {
            Ok(_) => panic!("the case must be refused: {steps:?}"),
            Err(error) => error,
        };
        match &error {
            ProcessSeedError::BadStepShape { detail, step, .. } => {
                assert_eq!(*step, 1);
                assert!(
                    detail.contains(expected),
                    "{detail:?} should mention {expected:?}"
                );
            }
            other => panic!("expected BadStepShape, got {other:?}"),
        }
    }
}

/// The generated `manifest.yaml` is the reviewed index of the catalogue, and the registered
/// test tenant carries the same index as ordinary database rows. A hand-added or hand-deleted
/// entry, or a file renamed without regenerating, would leave the index lying about what the
/// loader will apply and what the test tenant owns.
///
/// @verify=COD-DUP5-MANIFEST — the index includes code_duplication_analysis's four processes
/// exactly and the runtime catalogue counts 82 types × 4 = 328 (74 runtime types plus the
/// eight research phase card types of R12, conveyor#3423).
/// @verify=PLANDEL.3.2 — the manifest index agrees with the test tenant's card-type process rows.
#[tokio::test(flavor = "multi_thread")]
async fn the_manifest_matches_the_type_files_exactly() {
    #[derive(serde::Deserialize)]
    struct Manifest {
        version: i32,
        processes: Vec<Entry>,
    }
    #[derive(serde::Deserialize, PartialEq, Eq, Debug)]
    struct Entry {
        key: String,
        file: String,
        list: String,
    }

    let root = process_seed::catalogue_dir().expect("the runtime catalogue directory resolves");
    let raw = std::fs::read_to_string(root.join("manifest.yaml"))
        .expect("the manifest exists in the runtime catalogue directory");
    let manifest: Manifest = serde_saphyr::from_str(&raw).expect("the manifest parses");
    assert_eq!(manifest.version, 1);

    let catalogue = process_seed::catalogue().expect("the runtime catalogue validates");
    let mut expected: Vec<Entry> = catalogue
        .types
        .iter()
        .flat_map(|file| {
            file.processes.iter().map(|process| Entry {
                key: process.key.clone(),
                file: format!("types/{}.yaml", file.card_type),
                list: process.list.clone().unwrap_or_default(),
            })
        })
        .collect();
    expected.sort_by(|left, right| left.key.cmp(&right.key));

    assert_eq!(
        expected.len(),
        328,
        "four processes for each of the 82 types"
    );
    assert_eq!(manifest.processes, expected, "the manifest is stale");

    // The DB-registered test tenant carries the full catalogue; the manifest index equals its
    // published card-type process rows (not a compile-time seed count).
    let db = support::TestDb::fresh().await;
    let fixture = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/conveyor-test.json");
    let registered = conveyor_store::test_tenant::register_test_tenant(&db.owner, &fixture)
        .await
        .expect("the conveyor-test fixture registers");
    type ProcessRow = (String, String, Option<String>);
    let rows: Vec<ProcessRow> = sqlx::query_as(
        "SELECT p.key, c.code, p.list_kind
           FROM process p
           JOIN card_type c ON c.id = p.card_type_id AND c.tenant_id = p.tenant_id
          WHERE p.tenant_id = $1 AND p.status = 'published'
            AND p.card_type_id IS NOT NULL
          ORDER BY p.key",
    )
    .bind(registered.tenant_id)
    .fetch_all(&db.super_pool)
    .await
    .expect("the test tenant's published card-type processes");
    let mut tenant_entries: Vec<Entry> = rows
        .into_iter()
        .map(|(key, code, list)| Entry {
            key,
            file: format!("types/{code}.yaml"),
            list: list.unwrap_or_default(),
        })
        .collect();
    // Sort in Rust: the database's `ORDER BY p.key` follows the server collation (CI's
    // en_US-like locale places `testing_…` before `test_process_…`), while the manifest is
    // sorted in Rust byte order. The assertion compares against the manifest, so normalise
    // to the manifest's ordering instead of depending on the database locale.
    tenant_entries.sort_by(|left, right| left.key.cmp(&right.key));
    assert_eq!(
        tenant_entries, manifest.processes,
        "the test tenant's published card-type processes match the manifest index"
    );
}

/// @verify=YAMLFIX.2 — the replacement parser reads **every** seed document on disk, not only the
/// exemplar: each `types/*.yaml`, `named.yaml`, `maps.yaml`, `workflows/*.yaml` and the generated
/// `manifest.yaml` parses, and the runtime catalogue builds from the same files.
#[test]
fn every_seed_yaml_parses_and_the_catalogue_builds() {
    #[derive(serde::Deserialize)]
    struct Manifest {
        version: i32,
        processes: Vec<ManifestEntry>,
    }
    #[derive(serde::Deserialize)]
    struct ManifestEntry {
        key: String,
        file: String,
        list: String,
    }

    let root = process_seed::catalogue_dir()
        .expect("the runtime catalogue directory resolves")
        .canonicalize()
        .expect("the catalogue directory exists");
    let files = walk_yaml(&root);
    let mut manifests = 0usize;
    let mut type_files = 0usize;
    let mut workflow_files = 0usize;
    for path in &files {
        let relative = path
            .strip_prefix(&root)
            .expect("the walk stays under the catalogue root")
            .to_string_lossy()
            .replace('\\', "/");
        let yaml = std::fs::read_to_string(path).expect("the seed file is UTF-8");
        match relative.as_str() {
            "manifest.yaml" => {
                let manifest: Manifest =
                    serde_saphyr::from_str(&yaml).expect("the manifest parses");
                assert_eq!(manifest.version, 1);
                for process in &manifest.processes {
                    assert!(!process.key.is_empty(), "a manifest entry has no key");
                    assert!(!process.file.is_empty(), "a manifest entry has no file");
                    assert!(!process.list.is_empty(), "a manifest entry has no list");
                    manifests += 1;
                }
            }
            "named.yaml" => {
                process_seed::parse_named_file(&relative, &yaml)
                    .expect("named.yaml parses and validates");
            }
            "maps.yaml" => {
                process_seed::parse_maps_file(&relative, &yaml)
                    .expect("maps.yaml parses and validates");
            }
            _ if relative.starts_with("types/") => {
                let file = process_seed::parse_type_file(&relative, &yaml)
                    .expect("a type file parses and validates");
                assert_eq!(file.processes.len(), 4, "four stages per type: {relative}");
                type_files += 1;
            }
            _ if relative.starts_with("workflows/") => {
                process_seed::parse_workflows_file(&relative, &yaml)
                    .expect("a workflow file parses and validates");
                workflow_files += 1;
            }
            other => panic!("unexpected YAML under catalogue root: {other}"),
        }
    }
    assert_eq!(
        files.len(),
        3 + type_files + workflow_files,
        "three top-level, the type files and the workflow files"
    );
    assert_eq!(
        manifests,
        type_files * 4,
        "the manifest indexes four per type"
    );

    let catalogue =
        process_seed::catalogue_from(&root).expect("the runtime catalogue builds from disk");
    assert_eq!(catalogue.types.len(), type_files, "one file per card type");
    assert_eq!(
        catalogue
            .types
            .iter()
            .map(|file| file.processes.len())
            .sum::<usize>(),
        manifests,
        "four processes for each type file"
    );
    assert!(
        !catalogue.workflows.is_empty(),
        "the workflow catalogue loads"
    );
}

/// `@verify=PLANDEL.2.1` — `resolve_catalogue_dir` follows the documented candidate order:
/// `CONVEYOR_CATALOGUE_DIR`, `CONVEYOR_RECORD_ROOT/seed/processes`, `./seed/processes`,
/// `/srv/repo/seed/processes`, then the dev/test fallback, and a missing directory is a typed
/// `CatalogueDirMissing` listing every searched path.
#[test]
fn catalogue_dir_resolves_runtime_candidates_in_order() {
    let base = std::env::temp_dir().join(format!("conveyor-catalogue-resolve-{}", Uuid::now_v7()));
    let configured = base.join("configured");
    let record_root = base.join("record");
    let record_candidate = record_root.join("seed").join("processes");
    let working = base.join("working");
    let working_candidate = working.join("seed").join("processes");
    let dev = base.join("dev");
    for dir in [&configured, &record_candidate, &working_candidate, &dev] {
        std::fs::create_dir_all(dir).expect("create candidate directory");
    }

    assert_eq!(
        process_seed::resolve_catalogue_dir(
            Some(&configured),
            Some(&record_root),
            &working,
            Some(&dev)
        )
        .expect("configured wins"),
        configured
    );
    assert_eq!(
        process_seed::resolve_catalogue_dir(None, Some(&record_root), &working, Some(&dev))
            .expect("record root wins over working dir"),
        record_candidate
    );
    assert_eq!(
        process_seed::resolve_catalogue_dir(None, None, &working, Some(&dev))
            .expect("working dir wins over dev fallback"),
        working_candidate
    );

    let candidates = process_seed::catalogue_dir_candidates(
        Some(&configured),
        Some(&record_root),
        &working,
        Some(&dev),
    );
    assert_eq!(candidates[0], configured);
    assert_eq!(candidates[1], record_candidate);
    assert_eq!(candidates[2], working_candidate);
    assert_eq!(
        candidates[3],
        std::path::Path::new(process_seed::IMAGE_RECORD_ROOT)
            .join("seed")
            .join("processes"),
        "the image path is a runtime candidate"
    );
    assert_eq!(candidates[4], dev);

    let empty = base.join("empty");
    std::fs::create_dir_all(&empty).expect("create empty working directory");
    let missing = base.join("absent");
    let error = process_seed::resolve_catalogue_dir(Some(&missing), None, &empty, None)
        .expect_err("no candidate exists");
    match error {
        ProcessSeedError::CatalogueDirMissing { searched } => {
            assert_eq!(searched.first(), Some(&missing));
            assert!(
                searched.contains(&empty.join("seed").join("processes")),
                "the working-directory candidate is reported: {searched:?}"
            );
            assert!(
                searched.contains(
                    &std::path::Path::new(process_seed::IMAGE_RECORD_ROOT)
                        .join("seed")
                        .join("processes")
                ),
                "the image candidate is reported: {searched:?}"
            );
        }
        other => panic!("expected CatalogueDirMissing, got {other:?}"),
    }

    let resolved =
        process_seed::catalogue_dir().expect("the repository catalogue directory resolves");
    assert!(
        resolved.join("types").is_dir(),
        "catalogue_dir() yields a directory with types/: {}",
        resolved.display()
    );
    std::fs::remove_dir_all(&base).ok();
}

/// `@verify=PLANDEL.2.2` — `catalogue_from` reads sorted `types/*.yaml`, optional `named.yaml`
/// and `maps.yaml`, and sorted `workflows/*.yaml` at runtime, and missing/unreadable content
/// returns typed errors naming the file.
#[test]
fn runtime_catalogue_reads_runtime_directory_without_embedding() {
    let repo_root = process_seed::catalogue_dir().expect("catalogue_dir resolves");
    let catalogue = process_seed::catalogue_from(&repo_root)
        .expect("catalogue_from reads the runtime directory");
    assert_eq!(catalogue.types.len(), 82, "82 card-type files");
    assert_eq!(
        catalogue
            .types
            .iter()
            .map(|file| file.processes.len())
            .sum::<usize>(),
        328,
        "four processes per card type"
    );
    assert!(catalogue.named.is_some(), "named.yaml is read when present");
    assert_eq!(catalogue.maps.len(), 4, "maps.yaml carries four maps");
    assert_eq!(
        catalogue.workflows.len(),
        7,
        "workflows/*.yaml carries seven workflows"
    );

    let base = std::env::temp_dir().join(format!("conveyor-catalogue-read-{}", Uuid::now_v7()));
    std::fs::create_dir_all(base.join("types")).expect("create types dir");
    std::fs::create_dir_all(base.join("workflows")).expect("create workflows dir");
    std::fs::copy(
        repo_root.join("types").join("architecture_task.yaml"),
        base.join("types").join("a.yaml"),
    )
    .expect("copy a type file");
    std::fs::copy(
        repo_root.join("types").join("development_bug_fix.yaml"),
        base.join("types").join("z.yaml"),
    )
    .expect("copy a type file");
    std::fs::copy(repo_root.join("named.yaml"), base.join("named.yaml")).expect("copy named.yaml");
    std::fs::copy(repo_root.join("maps.yaml"), base.join("maps.yaml")).expect("copy maps.yaml");
    std::fs::copy(
        repo_root.join("workflows").join("catalogue.yaml"),
        base.join("workflows").join("catalogue.yaml"),
    )
    .expect("copy workflows catalogue");

    let temp = process_seed::catalogue_from(&base).expect("the temp runtime catalogue reads");
    let order: Vec<&str> = temp
        .types
        .iter()
        .map(|file| file.card_type.as_str())
        .collect();
    assert_eq!(
        order,
        vec!["architecture_task", "development_bug_fix"],
        "types are read in sorted file-path order"
    );
    assert!(temp.named.is_some(), "optional named.yaml is read");
    assert_eq!(temp.maps.len(), 4, "optional maps.yaml is read");
    assert_eq!(temp.workflows.len(), 7, "workflows/ is read");

    let missing = process_seed::catalogue_from(&base.join("missing"))
        .expect_err("a missing catalogue directory is refused");
    match missing {
        ProcessSeedError::CatalogueDirMissing { searched } => {
            assert_eq!(searched, vec![base.join("missing")]);
        }
        other => panic!("expected CatalogueDirMissing, got {other:?}"),
    }

    let bad_types = base.join("bad-types");
    std::fs::create_dir_all(&bad_types).expect("create bad-types dir");
    std::fs::write(bad_types.join("types"), b"not a directory").expect("write a file at types");
    match process_seed::catalogue_from(&bad_types).expect_err("types as a file is refused") {
        ProcessSeedError::Read { file, .. } => assert_eq!(file, "types/"),
        other => panic!("expected Read for a non-directory types path, got {other:?}"),
    }

    let bad_utf8 = base.join("bad-utf8");
    std::fs::create_dir_all(bad_utf8.join("types")).expect("create bad-utf8 types");
    std::fs::write(bad_utf8.join("types").join("bad.yaml"), [0xff, 0xfe])
        .expect("write invalid UTF-8");
    match process_seed::catalogue_from(&bad_utf8).expect_err("invalid UTF-8 is refused") {
        ProcessSeedError::NotUtf8 { file } => assert_eq!(file, "types/bad.yaml"),
        other => panic!("expected NotUtf8, got {other:?}"),
    }
    std::fs::remove_dir_all(&base).ok();
}

/// `@verify=PLANDEL.2.3` — no compile-time embedding remains in source or manifests and the
/// CLI help/README name the runtime catalogue directory and its resolution order.
#[test]
fn catalogue_is_not_compiled_in_and_docs_name_the_runtime_directory() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let store_manifest = std::fs::read_to_string(root.join("crates/store/Cargo.toml"))
        .expect("read the store manifest");
    assert!(
        !store_manifest.contains("include_dir"),
        "crates/store/Cargo.toml carries no include_dir dependency"
    );
    let workspace_manifest =
        std::fs::read_to_string(root.join("Cargo.toml")).expect("read the workspace manifest");
    assert!(
        !workspace_manifest.contains("include_dir"),
        "the workspace manifest carries no include_dir dependency"
    );
    let source = std::fs::read_to_string(root.join("crates/store/src/process_seed.rs"))
        .expect("read process_seed.rs");
    assert!(
        !source.contains("include_dir!"),
        "process_seed.rs carries no include_dir! macro"
    );
    assert!(
        !source.contains("use include_dir"),
        "process_seed.rs imports no include_dir crate"
    );
    assert!(
        source.contains("CONVEYOR_CATALOGUE_DIR") && source.contains("CONVEYOR_RECORD_ROOT"),
        "process_seed.rs names the runtime environment variables"
    );
    let main = std::fs::read_to_string(root.join("apps/server/src/main.rs"))
        .expect("read apps/server/src/main.rs");
    for needle in [
        "CONVEYOR_CATALOGUE_DIR",
        "CONVEYOR_RECORD_ROOT",
        "/srv/repo/seed/processes",
    ] {
        assert!(main.contains(needle), "the migrate help names {needle}");
    }
    let readme = std::fs::read_to_string(root.join("seed/processes/README.md"))
        .expect("read seed/processes/README.md");
    for needle in [
        "CONVEYOR_CATALOGUE_DIR",
        "CONVEYOR_RECORD_ROOT",
        "/srv/repo/seed/processes",
    ] {
        assert!(
            readme.contains(needle),
            "seed/processes/README.md names {needle}"
        );
    }
    assert!(
        !readme.contains("Remaining embedded catalogue"),
        "the README no longer describes an embedded catalogue"
    );
    assert!(
        readme.contains("runtime content, not embedded at compile time"),
        "the README states the catalogue is runtime content"
    );
}

/// Every `.yaml` file under `dir`, recursively and in a deterministic order.
fn walk_yaml(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut files = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(current) = stack.pop() {
        let mut entries: Vec<_> = std::fs::read_dir(&current)
            .expect("the seed directory is readable")
            .map(|entry| entry.expect("a readable entry").path())
            .collect();
        entries.sort();
        for path in entries {
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().and_then(|ext| ext.to_str()) == Some("yaml") {
                files.push(path);
            }
        }
    }
    files.sort();
    files
}

/// @verify=YAMLFIX.2 — a malformed document still fails with the seed `file` and the parse
/// problem named: `ProcessSeedError::Parse` renders `seed file {file}: {source}`.
#[test]
fn a_malformed_document_names_the_file_and_the_parse_problem() {
    let error =
        process_seed::parse_type_file("types/broken_type.yaml", "card_type: [unterminated\n")
            .expect_err("invalid YAML is refused");
    match &error {
        ProcessSeedError::Parse { file, source } => {
            assert_eq!(file, "types/broken_type.yaml");
            assert!(
                !source.to_string().is_empty(),
                "the parser names the problem"
            );
        }
        other => panic!("expected Parse, got {other:?}"),
    }
    let rendered = error.to_string();
    assert!(rendered.contains("seed file"), "{rendered}");
    assert!(rendered.contains("types/broken_type.yaml"), "{rendered}");
}

/// @verify=SEEDMODEL.1 — every agent the seed defines names the model the router serves.
/// @verify=SEEDCLEAN.2.1 — the model alias literal is gone from fixtures/tests and the wiring
/// gate validates against `seed/model-aliases.json`.
///
/// conveyor#1704: the router's `claude` provider is disabled, and its registry names `local-llm`
/// "the model-agnostic name every consumer should use". A seed pinned to the retired alias seeded 125
/// unrunnable agents into a fresh tenant (#1661's drill: the coach run failed `404
/// (configuration)`), while the live tenant had been hand-edited to `local-llm`. This pins the
/// alias so the shipped catalogue cannot drift back to a model nothing serves.
#[test]
fn every_seeded_agent_names_the_served_model() {
    let catalogue = process_seed::catalogue().expect("the embedded catalogue validates");

    let mut agents: Vec<(&str, &str)> = Vec::new();
    for file in &catalogue.types {
        for agent in &file.agents {
            agents.push((agent.key.as_str(), agent.model.as_str()));
        }
    }
    if let Some(named) = &catalogue.named {
        for agent in &named.agents {
            agents.push((agent.key.as_str(), agent.model.as_str()));
        }
    }
    assert!(!agents.is_empty(), "the seed defines agents");

    let wrong: Vec<(&str, &str)> = agents
        .iter()
        .copied()
        .filter(|(_, model)| *model != "local-llm")
        .collect();
    assert!(
        wrong.is_empty(),
        "every seeded agent must name the served alias `local-llm`; found: {wrong:?}"
    );
}

/// #2811 follow-up — the shipped `blog_article.article` process threads the research child's
/// dossier bytes into both the review child's `blog.check` article and the publish chain's
/// `blog.contract_check` article, so the live gates run the ledger on the same bytes.
#[test]
fn blog_article_review_and_contract_check_thread_the_dossier() {
    let catalogue = process_seed::catalogue().expect("the embedded catalogue validates");
    let named = catalogue.named.as_ref().expect("named.yaml is embedded");
    let process = named
        .processes
        .iter()
        .find(|process| process.key == "blog_article.article")
        .expect("blog_article.article is embedded");
    let step = |position: i32| {
        process
            .steps
            .iter()
            .find(|step| step.position == position)
            .unwrap_or_else(|| panic!("blog_article.article has a step {position}"))
    };
    let dossier_ref = serde_json::json!("{{steps.2.output.child_output.dossier.toml}}");

    let contract_input = &step(3).input_template;
    assert_eq!(
        contract_input["dossier_toml"], dossier_ref,
        "contract_build receives the merged dossier bytes for evidence/RQ derivation: {contract_input}"
    );

    let review_article = &step(5).input_template["article"];
    assert_eq!(
        review_article["dossier_toml"], dossier_ref,
        "the review child's article carries the dossier bytes: {review_article}"
    );
    assert_eq!(
        review_article["dossier_present"],
        serde_json::json!(true),
        "the review child's article says the dossier exists"
    );

    let contract_article = step(8).input_template["articles"]
        .as_array()
        .and_then(|articles| articles.first())
        .expect("the contract_check step carries one article");
    assert_eq!(
        contract_article["dossier_toml"], dossier_ref,
        "the contract_check article carries the dossier bytes: {contract_article}"
    );
    assert_eq!(
        contract_article["dossier_present"],
        serde_json::json!(true),
        "the contract_check article says the dossier exists"
    );
}

fn blog_article_process() -> &'static process_seed::ProcessSpec {
    static PROCESS: std::sync::OnceLock<process_seed::ProcessSpec> = std::sync::OnceLock::new();
    PROCESS.get_or_init(|| {
        let catalogue = process_seed::catalogue().expect("the embedded catalogue validates");
        let named = catalogue.named.as_ref().expect("named.yaml is embedded");
        named
            .processes
            .iter()
            .find(|process| process.key == "blog_article.article")
            .cloned()
            .expect("blog_article.article is embedded")
    })
}

fn expected_vocabulary_template() -> serde_json::Value {
    serde_json::json!({
        "content_ref": "{{steps.1.output.content_ref}}",
        "digests": "{{steps.1.output.digests}}",
        "i18n_basenames": "{{steps.1.output.i18n_basenames}}",
        "roles": "{{steps.1.output.roles}}",
        "rqs": "{{steps.1.output.rqs}}",
        "sources": "{{steps.1.output.sources}}",
        "sources_metadata": "{{steps.1.output.sources_metadata}}",
        "taxonomy": "{{steps.1.output.taxonomy}}"
    })
}

fn expected_contract_template() -> serde_json::Value {
    serde_json::json!({
        "audience": "{{steps.3.output.audience}}",
        "brand_sub": "{{steps.3.output.brand_sub}}",
        "brand_title": "{{steps.3.output.brand_title}}",
        "claim": "{{steps.3.output.claim}}",
        "description": "{{steps.3.output.description}}",
        "evidence": "{{steps.3.output.evidence}}",
        "fonts": "{{steps.3.output.fonts}}",
        "footer": "{{steps.3.output.footer}}",
        "mode": "{{steps.3.output.mode}}",
        "nav": "{{steps.3.output.nav}}",
        "og_slug": "{{steps.3.output.og_slug}}",
        "published": "{{steps.3.output.published}}",
        "research": "{{steps.3.output.research}}",
        "robots": "{{steps.3.output.robots}}",
        "roles": "{{steps.3.output.roles}}",
        "rqs": "{{steps.3.output.rqs}}",
        "scripts": "{{steps.3.output.scripts}}",
        "series": "{{steps.3.output.series}}",
        "share_text": "{{steps.3.output.share_text}}",
        "sources": "{{steps.3.output.sources}}",
        "stylesheets": "{{steps.3.output.stylesheets}}",
        "theme": "{{steps.3.output.theme}}",
        "title": "{{steps.3.output.title}}",
        "topics": "{{steps.3.output.topics}}",
        "updated": "{{steps.3.output.updated}}"
    })
}

/// `@verify=BRO.10` — the shipped `blog_article.article` process fetches the pinned vocabulary
/// before research and passes it into the `blog.research` child so the outline planner receives
/// exact allowed taxonomy/evidence/role ids.
#[test]
fn blog_article_process_fetches_vocabulary_before_research() {
    let process = blog_article_process();
    let step = |position: i32| {
        process
            .steps
            .iter()
            .find(|step| step.position == position)
            .unwrap_or_else(|| panic!("blog_article.article has a step {position}"))
    };
    assert_eq!(
        step(1).action.as_str(),
        "blog.vocabulary_fetch",
        "step 1 fetches the pinned vocabulary before research"
    );
    assert_eq!(
        step(2).child_process_key.as_deref(),
        Some("blog.research"),
        "step 2 starts the research child"
    );
    assert_eq!(
        step(2).input_template["vocabulary"],
        expected_vocabulary_template(),
        "the research child receives the fetched vocabulary by its declared fields"
    );
    assert_eq!(
        step(3).input_template["vocabulary"],
        expected_vocabulary_template(),
        "contract build reuses the same fetched vocabulary by its declared fields"
    );
    assert_eq!(
        step(3).input_template["manifest"],
        serde_json::json!("{{steps.2.output.child_output.manifest}}"),
        "contract build reads the research child's manifest"
    );
}

/// `@verify=SEEDPLAN.1` — the shipped `blog_article.article` seed matches the publish-valid live
/// v6 shape: every whole-output consumer carries the expanded vocabulary/contract map and the
/// producer steps declare the outputs their consumers read, so no whole-output reference remains.
#[test]
fn blog_article_seed_declares_expanded_publish_valid_shape() {
    let process = blog_article_process();
    let step = |position: i32| {
        process
            .steps
            .iter()
            .find(|step| step.position == position)
            .unwrap_or_else(|| panic!("blog_article.article has a step {position}"))
    };
    let vocabulary = expected_vocabulary_template();
    let contract = expected_contract_template();
    assert_eq!(
        vocabulary.as_object().map(|map| map.len()),
        Some(8),
        "the vocabulary map names all eight Vocabulary fields"
    );
    assert_eq!(
        contract.as_object().map(|map| map.len()),
        Some(25),
        "the contract map names all 25 RenderContract fields"
    );
    for position in [2, 3, 5, 8] {
        assert_eq!(
            step(position).input_template["vocabulary"],
            vocabulary,
            "step {position} names the vocabulary fields instead of `{{{{steps.1.output}}}}`"
        );
    }
    for position in [4, 5] {
        assert_eq!(
            step(position).input_template["contract"],
            contract,
            "step {position} names the contract fields instead of `{{{{steps.3.output}}}}`"
        );
    }
    assert_eq!(
        step(1).outputs,
        vec![
            "content_ref",
            "digests",
            "i18n_basenames",
            "roles",
            "rqs",
            "sources",
            "sources_metadata",
            "taxonomy"
        ]
        .into_iter()
        .map(str::to_owned)
        .collect::<Vec<_>>(),
        "step 1 declares the vocabulary fields it exposes"
    );
    assert_eq!(
        step(2).outputs,
        vec![
            "child_output.manifest",
            "child_output.outline",
            "child_output.beat_slices",
            "child_output.dossier.toml",
            "child_output.dossier.document_id",
            "child_output.captures",
            "child_output.latest_evidence_date"
        ]
        .into_iter()
        .map(str::to_owned)
        .collect::<Vec<_>>(),
        "step 2 declares the research hand-off paths its consumers read"
    );
    assert_eq!(
        step(3).outputs,
        vec![
            "audience",
            "brand_sub",
            "brand_title",
            "claim",
            "description",
            "evidence",
            "fonts",
            "footer",
            "mode",
            "nav",
            "og_slug",
            "published",
            "research",
            "robots",
            "roles",
            "rqs",
            "scripts",
            "series",
            "share_text",
            "sources",
            "stylesheets",
            "theme",
            "title",
            "topics",
            "updated"
        ]
        .into_iter()
        .map(str::to_owned)
        .collect::<Vec<_>>(),
        "step 3 declares all 25 RenderContract fields"
    );
    assert_eq!(
        step(4).outputs,
        vec![
            "child_output.body",
            "child_output.html",
            "child_output.questions",
            "child_output.sections",
            "child_run_id"
        ]
        .into_iter()
        .map(str::to_owned)
        .collect::<Vec<_>>(),
        "step 4 declares the authoring hand-off paths its consumers read"
    );
    assert_eq!(
        step(5).outputs,
        vec!["child_output.html", "child_output.document_id"]
            .into_iter()
            .map(str::to_owned)
            .collect::<Vec<_>>(),
        "step 5 declares the reviewed article paths the publish chain reads"
    );
    assert_eq!(
        step(7).outputs,
        vec!["document_id".to_owned()],
        "step 7 declares the OG document id step 8 consumes"
    );
    let templates = serde_json::to_string(
        &process
            .steps
            .iter()
            .map(|step| &step.input_template)
            .collect::<Vec<_>>(),
    )
    .expect("the input templates serialize");
    for position in 1..=9 {
        let whole = format!("{{{{steps.{position}.output}}}}");
        assert!(
            !templates.contains(&whole),
            "no step keeps the whole-output reference {whole}: {templates}"
        );
    }
}

/// `@verify=SEEDPLAN.2` — the expanded vocabulary and contract maps resolve through the one
/// template resolver to the complete producer output objects: every declared field is present
/// with its producer value, so the seed change preserves runtime template semantics.
#[test]
fn blog_article_expanded_templates_resolve_to_the_whole_outputs() {
    let process = blog_article_process();
    let step = |position: i32| {
        process
            .steps
            .iter()
            .find(|step| step.position == position)
            .unwrap_or_else(|| panic!("blog_article.article has a step {position}"))
    };
    let vocabulary = serde_json::json!({
        "content_ref": "abc123",
        "digests": {"taxonomy.json": "aa"},
        "i18n_basenames": ["blog"],
        "roles": ["editor"],
        "rqs": {"RQ-1": "open"},
        "sources": ["goldratt-goal"],
        "sources_metadata": {"goldratt-goal": {"kind": "secondary"}},
        "taxonomy": {"beats": {"order": ["claim"]}}
    });
    let contract = serde_json::json!({
        "audience": "leader",
        "brand_sub": "sub",
        "brand_title": "title",
        "claim": "claim",
        "description": "description",
        "evidence": "demonstrated",
        "fonts": "fonts",
        "footer": "footer",
        "mode": "light",
        "nav": "nav",
        "og_slug": "blog-article",
        "published": "2026-12-23",
        "research": "research/article.toml",
        "robots": "index",
        "roles": "editor",
        "rqs": "RQ-1:supports",
        "scripts": "scripts",
        "series": "research",
        "share_text": "share",
        "sources": "goldratt-goal",
        "stylesheets": "site",
        "theme": "paper",
        "title": "Title",
        "topics": "throughput",
        "updated": "2026-12-23"
    });
    let resolve_at =
        |template: &serde_json::Value, position: i32, outputs: Vec<serde_json::Value>| {
            let ctx = TemplateCtx {
                run: serde_json::json!({}),
                steps: outputs
                    .into_iter()
                    .map(|output| StepOutcome { output })
                    .collect(),
                card: serde_json::json!({}),
                board: serde_json::json!({}),
                process: serde_json::json!({}),
                loops: serde_json::json!({}),
                nodes: serde_json::json!({}),
                position: usize::try_from(position).expect("a positive step position"),
            };
            resolve(template, &ctx).expect("the seed template resolves")
        };
    for position in [2, 3, 5, 8] {
        let resolved = resolve_at(
            &step(position).input_template["vocabulary"],
            position,
            vec![vocabulary.clone()],
        );
        assert_eq!(
            resolved, vocabulary,
            "step {position}'s expanded vocabulary resolves to the whole Vocabulary output"
        );
    }
    for position in [4, 5] {
        let resolved = resolve_at(
            &step(position).input_template["contract"],
            position,
            vec![vocabulary.clone(), serde_json::json!({}), contract.clone()],
        );
        assert_eq!(
            resolved, contract,
            "step {position}'s expanded contract resolves to the whole RenderContract output"
        );
    }
}

/// `@verify=BLOGDATE.4` — the shipped `blog_article.article` process threads the research
/// hand-off's latest evidence date into `blog.contract_build` so a stale copied planned date is
/// advanced to the evidence the run recorded.
#[test]
fn blog_article_process_threads_latest_evidence_date() {
    let catalogue = process_seed::catalogue().expect("the embedded catalogue validates");
    let named = catalogue.named.as_ref().expect("named.yaml is embedded");
    let process = named
        .processes
        .iter()
        .find(|process| process.key == "blog_article.article")
        .expect("blog_article.article is embedded");
    let step = process
        .steps
        .iter()
        .find(|step| step.position == 3)
        .expect("blog_article.article has a step 3");
    assert_eq!(
        step.input_template["latest_evidence_date"],
        serde_json::json!("{{steps.2.output.child_output.latest_evidence_date}}"),
        "contract build receives the research hand-off's latest evidence date: {}",
        step.input_template
    );
}

/// @verify=SEEDCLEAN.4.1 — explicit reconciliation rewrites only the named tenant's unserved
/// agent model refs to the served alias, leaves another tenant untouched, and is idempotent.
#[tokio::test]
async fn reconcile_agent_models_is_tenant_scoped_and_idempotent() {
    let db = support::TestDb::fresh().await;
    let tenant_a = support::seed_tenant(&db.super_pool, "reconcile-a").await;
    let tenant_b = support::seed_tenant(&db.super_pool, "reconcile-b").await;
    for seed in [&tenant_a, &tenant_b] {
        let capability: Uuid = sqlx::query_scalar(
            "INSERT INTO capability (tenant_id, code, label, status)
             VALUES ($1, 'reconcile_cap', 'Reconcile', 'active')
             RETURNING id",
        )
        .bind(seed.tenant)
        .fetch_one(&db.super_pool)
        .await
        .expect("capability");
        sqlx::query(
            "INSERT INTO capability_agent
                 (tenant_id, capability_id, key, status, model_ref, role)
             VALUES ($1, $2, 'reconcile_agent', 'active', 'unserved-alias', 'tool_agent')",
        )
        .bind(seed.tenant)
        .bind(capability)
        .execute(&db.super_pool)
        .await
        .expect("agent");
    }
    let served = conveyor_store::test_tenant::served_aliases().expect("served aliases");
    let tenant_a_id = TenantId::from_uuid(tenant_a.tenant).expect("tenant id");

    let updated =
        process_seed::reconcile_agent_models(&db.owner, tenant_a_id, &served, "local-llm")
            .await
            .expect("reconcile tenant a");
    assert_eq!(updated, 1, "one unserved agent is rewritten");

    let model_a: String = sqlx::query_scalar(
        "SELECT model_ref FROM capability_agent
          WHERE tenant_id = $1 AND key = 'reconcile_agent'",
    )
    .bind(tenant_a.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("tenant a model");
    assert_eq!(model_a, "local-llm");

    let model_b: String = sqlx::query_scalar(
        "SELECT model_ref FROM capability_agent
          WHERE tenant_id = $1 AND key = 'reconcile_agent'",
    )
    .bind(tenant_b.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("tenant b model");
    assert_eq!(model_b, "unserved-alias", "another tenant is untouched");

    let again = process_seed::reconcile_agent_models(&db.owner, tenant_a_id, &served, "local-llm")
        .await
        .expect("second reconcile");
    assert_eq!(again, 0, "a second run changes no row");
}

/// Install the embedded catalogue into a fresh tenant and return the tenant seed + id.
async fn install_catalogue(db: &support::TestDb, slug: &str) -> (support::Seeded, TenantId) {
    let seed = support::seed_tenant(&db.super_pool, slug).await;
    seed_capabilities(db, &seed).await;
    seed_project_types(db, &seed).await;
    let id = tenant(&seed);
    process_seed::apply_all(&db.runtime, id)
        .await
        .expect("the catalogue applies");
    (seed, id)
}

/// @verify=SEEDRECON.1 — an unchanged seed creates no new version, and non-semantic workflow edge
/// ordering does not count as a change; a second reconcile run is also a no-op.
#[tokio::test(flavor = "multi_thread")]
async fn reconcile_unchanged_seed_and_edge_order_publishes_nothing() {
    let db = support::TestDb::fresh().await;
    let (seed, tenant) = install_catalogue(&db, "reconcile-unchanged").await;

    let workflows: Vec<(String, serde_json::Value)> = sqlx::query_as(
        "SELECT key, definition FROM workflow
          WHERE tenant_id = $1 AND status = 'published' ORDER BY key",
    )
    .bind(seed.tenant)
    .fetch_all(&db.super_pool)
    .await
    .expect("published workflows");
    let (key, mut definition) = workflows
        .into_iter()
        .find(|(_, definition)| {
            definition["edges"]
                .as_array()
                .is_some_and(|edges| edges.len() >= 2)
        })
        .expect("a catalogue workflow with at least two edges");
    definition["edges"]
        .as_array_mut()
        .expect("edges array")
        .reverse();
    sqlx::query(
        "UPDATE workflow SET definition = $3
          WHERE tenant_id = $1 AND key = $2 AND status = 'published'",
    )
    .bind(seed.tenant)
    .bind(&key)
    .bind(&definition)
    .execute(&db.super_pool)
    .await
    .expect("reverse the stored workflow edge order");

    let counts = process_seed::reconcile_all(&db.runtime, tenant)
        .await
        .expect("reconcile unchanged seed");
    assert_eq!(
        counts,
        SeedCounts::default(),
        "unchanged seed (with reordered edges) publishes nothing"
    );
    let again = process_seed::reconcile_all(&db.runtime, tenant)
        .await
        .expect("second reconcile");
    assert_eq!(again, SeedCounts::default(), "second reconcile is a no-op");
    let versioned: i64 = sqlx::query_scalar(
        "SELECT (SELECT count(*) FROM workflow WHERE tenant_id = $1 AND version > 1)
              + (SELECT count(*) FROM process WHERE tenant_id = $1 AND version > 1)",
    )
    .bind(seed.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("count version 2+ rows");
    assert_eq!(versioned, 0, "no workflow or process version is created");
}

/// @verify=SEEDRECON.2 — a changed workflow seed publishes exactly one new version with the seed
/// definition, retires the prior version, and a second run creates no further version.
#[tokio::test(flavor = "multi_thread")]
async fn reconcile_changed_workflow_publishes_one_new_version_and_retires_prior() {
    let db = support::TestDb::fresh().await;
    let (seed, tenant) = install_catalogue(&db, "reconcile-workflow").await;
    let catalogue = process_seed::catalogue().expect("the embedded catalogue validates");
    let spec = catalogue
        .workflows
        .iter()
        .find(|workflow| workflow.key == "flow.card-brief")
        .expect("flow.card-brief is embedded");
    let stale = serde_json::json!({
        "schema": 1,
        "nodes": [{"id": "stale", "kind": "action", "action": "cards.get"}],
        "edges": [],
    });
    sqlx::query(
        "UPDATE workflow SET title = 'Stale workflow', definition = $3
          WHERE tenant_id = $1 AND key = $2 AND status = 'published'",
    )
    .bind(seed.tenant)
    .bind(&spec.key)
    .bind(&stale)
    .execute(&db.super_pool)
    .await
    .expect("make the published workflow stale");

    let counts = process_seed::reconcile_all(&db.runtime, tenant)
        .await
        .expect("reconcile changed workflow");
    assert_eq!(counts.workflows, 1, "one workflow version published");
    assert_eq!(counts.processes, 0, "unchanged processes untouched");

    let rows: Vec<(i64, String, String, serde_json::Value)> = sqlx::query_as(
        "SELECT version, status, title, definition FROM workflow
          WHERE tenant_id = $1 AND key = $2 ORDER BY version",
    )
    .bind(seed.tenant)
    .bind(&spec.key)
    .fetch_all(&db.super_pool)
    .await
    .expect("workflow versions");
    assert_eq!(rows.len(), 2, "exactly one new version");
    assert_eq!(rows[0].0, 1);
    assert_eq!(rows[0].1, "retired", "the prior version is retired");
    assert_eq!(rows[0].2, "Stale workflow");
    assert_eq!(rows[0].3, stale);
    assert_eq!(rows[1].0, 2);
    assert_eq!(rows[1].1, "published");
    assert_eq!(rows[1].2, spec.title.trim());
    assert_eq!(
        rows[1].3, spec.definition,
        "the new version carries the seed definition"
    );

    let again = process_seed::reconcile_all(&db.runtime, tenant)
        .await
        .expect("second reconcile");
    assert_eq!(
        again,
        SeedCounts::default(),
        "second reconcile creates no further version"
    );
    let versions: i64 =
        sqlx::query_scalar("SELECT count(*) FROM workflow WHERE tenant_id = $1 AND key = $2")
            .bind(seed.tenant)
            .bind(&spec.key)
            .fetch_one(&db.super_pool)
            .await
            .expect("count workflow versions");
    assert_eq!(versions, 2);
}

/// @verify=SEEDRECON.3 — a changed process seed publishes one new version for the named tenant
/// only, retiring the prior version, and a second reconcile creates no further version.
#[tokio::test(flavor = "multi_thread")]
async fn reconcile_changed_process_is_tenant_scoped_and_idempotent() {
    let db = support::TestDb::fresh().await;
    let (seed_a, tenant_a) = install_catalogue(&db, "reconcile-process-a").await;
    let (seed_b, _tenant_b) = install_catalogue(&db, "reconcile-process-b").await;
    let catalogue = process_seed::catalogue().expect("the embedded catalogue validates");
    let file = catalogue
        .types
        .iter()
        .find(|file| file.card_type == "development_bug_fix")
        .expect("development_bug_fix is embedded");
    let spec = file
        .processes
        .iter()
        .find(|process| process.key == "development_bug_fix.READY")
        .expect("development_bug_fix.READY is embedded");
    let mut specs = spec.steps.clone();
    specs.sort_by_key(|step| step.position);

    let stale_title = "Stale process title";
    let stale_description = "stale description";
    let stale_outputs = serde_json::json!(["stale_output"]);
    let stale_input = serde_json::json!({"stale": true});
    sqlx::query(
        "UPDATE process
            SET title = $3, description = $4, outputs = $5
          WHERE tenant_id = $1 AND key = $2 AND status = 'published'",
    )
    .bind(seed_a.tenant)
    .bind(&spec.key)
    .bind(stale_title)
    .bind(stale_description)
    .bind(&stale_outputs)
    .execute(&db.super_pool)
    .await
    .expect("make tenant A's published process stale");
    sqlx::query(
        "UPDATE process_step SET input_template = $3
          WHERE tenant_id = $1
            AND process_id = (SELECT id FROM process
                               WHERE tenant_id = $1 AND key = $2
                                 AND status = 'published')
            AND position = 1",
    )
    .bind(seed_a.tenant)
    .bind(&spec.key)
    .bind(&stale_input)
    .execute(&db.super_pool)
    .await
    .expect("make tenant A's first step stale");

    let counts = process_seed::reconcile_all(&db.runtime, tenant_a)
        .await
        .expect("reconcile changed process");
    assert_eq!(counts.processes, 1, "one process version published");
    assert_eq!(counts.workflows, 0, "unchanged workflows untouched");

    let rows_a: Vec<(i64, String, String, String, serde_json::Value)> = sqlx::query_as(
        "SELECT version, status, title, description, outputs FROM process
          WHERE tenant_id = $1 AND key = $2 ORDER BY version",
    )
    .bind(seed_a.tenant)
    .bind(&spec.key)
    .fetch_all(&db.super_pool)
    .await
    .expect("tenant A process versions");
    assert_eq!(rows_a.len(), 2, "exactly one new version");
    assert_eq!(rows_a[0].0, 1);
    assert_eq!(rows_a[0].1, "retired", "the prior version is retired");
    assert_eq!(rows_a[0].2, stale_title);
    assert_eq!(rows_a[0].3, stale_description);
    assert_eq!(rows_a[0].4, stale_outputs);
    assert_eq!(rows_a[1].0, 2);
    assert_eq!(rows_a[1].1, "published");
    assert_eq!(rows_a[1].2, spec.title);
    assert_eq!(rows_a[1].3, spec.description);
    assert_eq!(rows_a[1].4, serde_json::json!(spec.outputs));

    let (published_a,): (Uuid,) = sqlx::query_as(
        "SELECT id FROM process
          WHERE tenant_id = $1 AND key = $2 AND status = 'published'",
    )
    .bind(seed_a.tenant)
    .bind(&spec.key)
    .fetch_one(&db.super_pool)
    .await
    .expect("tenant A published process");
    let steps_a: Vec<(i32, serde_json::Value)> = sqlx::query_as(
        "SELECT position, input_template FROM process_step
          WHERE tenant_id = $1 AND process_id = $2 ORDER BY position",
    )
    .bind(seed_a.tenant)
    .bind(published_a)
    .fetch_all(&db.super_pool)
    .await
    .expect("tenant A published steps");
    assert_eq!(
        steps_a.len(),
        specs.len(),
        "the new version carries seed steps"
    );
    for (index, step) in specs.iter().enumerate() {
        assert_eq!(steps_a[index].0, step.position);
        assert_eq!(steps_a[index].1, step.input_template);
    }

    let rows_b: Vec<(i64, String, String, serde_json::Value)> = sqlx::query_as(
        "SELECT version, status, title, outputs FROM process
          WHERE tenant_id = $1 AND key = $2 ORDER BY version",
    )
    .bind(seed_b.tenant)
    .bind(&spec.key)
    .fetch_all(&db.super_pool)
    .await
    .expect("tenant B process versions");
    assert_eq!(rows_b.len(), 1, "the other tenant is untouched");
    assert_eq!(rows_b[0].0, 1);
    assert_eq!(rows_b[0].1, "published");
    assert_eq!(rows_b[0].2, spec.title);
    assert_eq!(rows_b[0].3, serde_json::json!(spec.outputs));
    let input_b: serde_json::Value = sqlx::query_scalar(
        "SELECT input_template FROM process_step
          WHERE tenant_id = $1
            AND process_id = (SELECT id FROM process
                               WHERE tenant_id = $1 AND key = $2
                                 AND status = 'published')
            AND position = 1",
    )
    .bind(seed_b.tenant)
    .bind(&spec.key)
    .fetch_one(&db.super_pool)
    .await
    .expect("tenant B first step");
    assert_eq!(input_b, specs[0].input_template);

    let again = process_seed::reconcile_all(&db.runtime, tenant_a)
        .await
        .expect("second reconcile");
    assert_eq!(again, SeedCounts::default(), "second reconcile is a no-op");
    let versions_a: i64 =
        sqlx::query_scalar("SELECT count(*) FROM process WHERE tenant_id = $1 AND key = $2")
            .bind(seed_a.tenant)
            .bind(&spec.key)
            .fetch_one(&db.super_pool)
            .await
            .expect("count tenant A process versions");
    assert_eq!(versions_a, 2);
}

/// @verify=SEEDRECON.4 — a changed published definition with an unpublished draft in the way is
/// refused; neither the draft nor the published version is altered.
#[tokio::test(flavor = "multi_thread")]
async fn reconcile_refuses_when_an_unpublished_draft_is_in_the_way() {
    let db = support::TestDb::fresh().await;
    let (seed, tenant) = install_catalogue(&db, "reconcile-draft").await;
    let stale = serde_json::json!({
        "schema": 1,
        "nodes": [{"id": "stale", "kind": "action", "action": "cards.get"}],
        "edges": [],
    });
    let draft = serde_json::json!({
        "schema": 1,
        "nodes": [{"id": "draft", "kind": "action", "action": "cards.get"}],
        "edges": [],
    });
    let key = "flow.card-brief";
    sqlx::query(
        "UPDATE workflow SET definition = $3
          WHERE tenant_id = $1 AND key = $2 AND status = 'published'",
    )
    .bind(seed.tenant)
    .bind(key)
    .bind(&stale)
    .execute(&db.super_pool)
    .await
    .expect("make the published workflow stale");
    sqlx::query(
        "INSERT INTO workflow (tenant_id, key, title, version, definition)
         VALUES ($1, $2, 'Draft workflow', 2, $3)",
    )
    .bind(seed.tenant)
    .bind(key)
    .bind(&draft)
    .execute(&db.super_pool)
    .await
    .expect("insert an unpublished draft");

    let error = process_seed::reconcile_all(&db.runtime, tenant)
        .await
        .expect_err("an unpublished draft refuses reconcile");
    match &error {
        ProcessSeedError::DraftInWay {
            kind, key: refused, ..
        } => {
            assert_eq!(kind, "workflow");
            assert_eq!(refused, key);
        }
        other => panic!("expected DraftInWay, got {other:?}"),
    }
    assert!(
        error.to_string().contains("unpublished draft"),
        "the refusal names the draft: {error}"
    );

    let rows: Vec<(i64, String, serde_json::Value)> = sqlx::query_as(
        "SELECT version, status, definition FROM workflow
          WHERE tenant_id = $1 AND key = $2 ORDER BY version",
    )
    .bind(seed.tenant)
    .bind(key)
    .fetch_all(&db.super_pool)
    .await
    .expect("workflow versions after refusal");
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0], (1, "published".to_owned(), stale.clone()));
    assert_eq!(rows[1], (2, "draft".to_owned(), draft.clone()));

    // A process draft in the way is refused too, leaving the published process and draft intact.
    let catalogue = process_seed::catalogue().expect("the embedded catalogue validates");
    let flow = catalogue
        .workflows
        .iter()
        .find(|workflow| workflow.key == key)
        .expect("flow.card-brief is embedded");
    sqlx::query("DELETE FROM workflow WHERE tenant_id = $1 AND key = $2 AND status = 'draft'")
        .bind(seed.tenant)
        .bind(key)
        .execute(&db.super_pool)
        .await
        .expect("remove the workflow draft");
    sqlx::query(
        "UPDATE workflow SET definition = $3
          WHERE tenant_id = $1 AND key = $2 AND status = 'published'",
    )
    .bind(seed.tenant)
    .bind(key)
    .bind(&flow.definition)
    .execute(&db.super_pool)
    .await
    .expect("restore the published workflow");

    let process_key = "development_bug_fix.READY";
    let stale_input = serde_json::json!({"stale": true});
    sqlx::query(
        "UPDATE process_step SET input_template = $3
          WHERE tenant_id = $1
            AND process_id = (SELECT id FROM process
                               WHERE tenant_id = $1 AND key = $2
                                 AND status = 'published')
            AND position = 1",
    )
    .bind(seed.tenant)
    .bind(process_key)
    .bind(&stale_input)
    .execute(&db.super_pool)
    .await
    .expect("make the published process stale");
    sqlx::query(
        "INSERT INTO process (tenant_id, key, title, version)
         VALUES ($1, $2, 'Draft process', 2)",
    )
    .bind(seed.tenant)
    .bind(process_key)
    .execute(&db.super_pool)
    .await
    .expect("insert a process draft");

    let process_error = process_seed::reconcile_all(&db.runtime, tenant)
        .await
        .expect_err("a process draft refuses reconcile");
    match &process_error {
        ProcessSeedError::DraftInWay {
            kind, key: refused, ..
        } => {
            assert_eq!(kind, "process");
            assert_eq!(refused, process_key);
        }
        other => panic!("expected DraftInWay, got {other:?}"),
    }
    let process_rows: Vec<(i64, String)> = sqlx::query_as(
        "SELECT version, status FROM process
          WHERE tenant_id = $1 AND key = $2 ORDER BY version",
    )
    .bind(seed.tenant)
    .bind(process_key)
    .fetch_all(&db.super_pool)
    .await
    .expect("process versions after refusal");
    assert_eq!(
        process_rows,
        vec![(1, "published".to_owned()), (2, "draft".to_owned())]
    );
    let published_input: serde_json::Value = sqlx::query_scalar(
        "SELECT input_template FROM process_step
          WHERE tenant_id = $1
            AND process_id = (SELECT id FROM process
                               WHERE tenant_id = $1 AND key = $2
                                 AND status = 'published')
            AND position = 1",
    )
    .bind(seed.tenant)
    .bind(process_key)
    .fetch_one(&db.super_pool)
    .await
    .expect("published process input after refusal");
    assert_eq!(published_input, stale_input);

    // A never-published workflow key with an existing draft is refused rather than given a second
    // draft and published over the tenant's draft.
    let unpublished_key = "flow.card-note";
    sqlx::query("DELETE FROM workflow WHERE tenant_id = $1 AND key = $2")
        .bind(seed.tenant)
        .bind(unpublished_key)
        .execute(&db.super_pool)
        .await
        .expect("remove the published workflow to model a never-published key");
    sqlx::query(
        "INSERT INTO workflow (tenant_id, key, title, version, definition)
         VALUES ($1, $2, 'Draft only', 1, $3)",
    )
    .bind(seed.tenant)
    .bind(unpublished_key)
    .bind(&draft)
    .execute(&db.super_pool)
    .await
    .expect("insert a draft for a never-published workflow key");
    let never_error = process_seed::reconcile_all(&db.runtime, tenant)
        .await
        .expect_err("a never-published draft refuses reconcile");
    match &never_error {
        ProcessSeedError::DraftInWay {
            kind, key: refused, ..
        } => {
            assert_eq!(kind, "workflow");
            assert_eq!(refused, unpublished_key);
        }
        other => panic!("expected DraftInWay, got {other:?}"),
    }
    let untouched: (i64, String) = sqlx::query_as(
        "SELECT version, status FROM workflow
          WHERE tenant_id = $1 AND key = $2",
    )
    .bind(seed.tenant)
    .bind(unpublished_key)
    .fetch_one(&db.super_pool)
    .await
    .expect("the never-published draft remains");
    assert_eq!(untouched, (1, "draft".to_owned()));
}
