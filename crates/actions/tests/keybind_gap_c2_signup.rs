//! Gap-unit key binding tests (#3417) — C2 data governance (#2796) and signup / Telegram
//! approval / approval-driven provisioning (#2987).
//!
//! Every unbound closed-unit scenario key of #2796 (RUP-C2.1–RUP-C2.7) and #2987
//! (RUP-SIGNUP.1–RUP-SIGNUP.4) is literally tagged on a dedicated test here. The tests execute
//! the named rollup/check harnesses and assert the committed screen, Playwright spec, route,
//! seed and C2 model-artefact contracts the scenarios name. No existing successor test is
//! tagged or edited (strict owner ruling 2026-12-22).
//!
//! `cargo test -p conveyor-actions --test integration keybind_gap_c2_signup`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{Value, json};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("the repository root")
}

fn read(relative: &str) -> String {
    let path = repo_root().join(relative);
    fs::read_to_string(&path).unwrap_or_else(|error| panic!("read {}: {error}", path.display()))
}

fn read_json(relative: &str) -> Value {
    serde_json::from_str(&read(relative))
        .unwrap_or_else(|error| panic!("parse {relative}: {error}"))
}

fn run(program: &str, args: &[&str]) -> Output {
    Command::new(program)
        .args(args)
        .current_dir(repo_root())
        .output()
        .unwrap_or_else(|error| panic!("run {program} {args:?}: {error}"))
}

fn run_ok(program: &str, args: &[&str], label: &str) -> String {
    let output = run(program, args);
    assert!(
        output.status.success(),
        "{label} exited {:?}\nstdout:\n{}\nstderr:\n{}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn assert_line_starts(stdout: &str, prefix: &str, label: &str) {
    assert!(
        stdout.lines().any(|line| line.starts_with(prefix)),
        "{label}: stdout lacks a line starting with {prefix:?}:\n{stdout}"
    );
}

fn assert_contains(haystack: &str, needle: &str, label: &str) {
    assert!(
        haystack.contains(needle),
        "{label}: expected to find {needle:?}"
    );
}

// ── #2796 C2-DATA chunk: data governance capability and destination ─────────────────────────

/// @verify=RUP-C2.1
#[test]
fn rup_c2_1_governance_rows_pass_or_are_refused_by_name() {
    let stdout = run_ok(
        "bash",
        &["scripts/ci/tests/c2_data_rollup.sh", "RUP-C2.1"],
        "c2_data_rollup.sh RUP-C2.1",
    );
    for line in [
        "ok: DATA-GOV.1",
        "ok: DATA-GOV.2",
        "ok: DATA-GOV.5",
        "ok: RUP-C2.1",
    ] {
        assert_line_starts(&stdout, line, "RUP-C2.1");
    }
    assert_line_starts(&stdout, "c2_data_rollup: OK", "RUP-C2.1");
}

/// @verify=RUP-C2.2
#[test]
fn rup_c2_2_quality_rules_measure_read_time_and_incidents_record_breaches() {
    let stdout = run_ok(
        "bash",
        &["scripts/ci/tests/c2_data_rollup.sh", "RUP-C2.2"],
        "c2_data_rollup.sh RUP-C2.2",
    );
    for line in ["ok: DATA-GOV.3", "ok: DATA-GOV.4", "ok: RUP-C2.2"] {
        assert_line_starts(&stdout, line, "RUP-C2.2");
    }
    assert_line_starts(&stdout, "c2_data_rollup: OK", "RUP-C2.2");
}

/// @verify=RUP-C2.3
#[test]
fn rup_c2_3_lineage_provenance_query_traces_evidence_and_names_gaps() {
    let stdout = run_ok(
        "bash",
        &["scripts/ci/tests/c2_data_rollup.sh", "RUP-C2.3"],
        "c2_data_rollup.sh RUP-C2.3",
    );
    for line in [
        "ok: DATA-LIN.1",
        "ok: DATA-LIN.2",
        "ok: DATA-LIN.3",
        "ok: DATA-LIN.4",
        "ok: DATA-LIN.5",
        "ok: RUP-C2.3",
    ] {
        assert_line_starts(&stdout, line, "RUP-C2.3");
    }
    assert_line_starts(&stdout, "c2_data_rollup: OK", "RUP-C2.3");
}

/// @verify=RUP-C2.4
#[test]
fn rup_c2_4_master_entities_and_identity_crosswalk_hold_one_canonical_key() {
    let stdout = run_ok(
        "bash",
        &["scripts/ci/tests/c2_data_rollup.sh", "RUP-C2.4"],
        "c2_data_rollup.sh RUP-C2.4",
    );
    for line in [
        "ok: DATA-MDM.1",
        "ok: DATA-MDM.2",
        "ok: DATA-MDM.3",
        "ok: DATA-MDM.4",
        "ok: DATA-MDM.5",
        "ok: RUP-C2.4",
    ] {
        assert_line_starts(&stdout, line, "RUP-C2.4");
    }
    assert_line_starts(&stdout, "c2_data_rollup: OK", "RUP-C2.4");
}

/// @verify=RUP-C2.5
#[test]
fn rup_c2_5_c2_registration_documents_and_seed_count_gates_are_coherent() {
    let stdout = run_ok(
        "bash",
        &["scripts/ci/tests/c2_data_rollup.sh", "RUP-C2.5"],
        "c2_data_rollup.sh RUP-C2.5",
    );
    assert_line_starts(&stdout, "ok: RUP-C2.5", "RUP-C2.5");
    assert_line_starts(&stdout, "c2_data_rollup: OK", "RUP-C2.5");

    let seed = read_json("seed/programme.json");
    let c2 = seed["projects"]
        .as_array()
        .expect("seed projects array")
        .iter()
        .find(|project| project["key"].as_str() == Some("C2"))
        .expect("seed/programme.json registers C2");
    assert_eq!(
        c2["meta"]["tranche"].as_i64(),
        Some(15),
        "C2 is registered at tranche 15"
    );
    assert_eq!(
        c2["meta"]["track"], "maturity",
        "C2 is on the maturity track"
    );
    let plan = c2["meta"]["plan"].as_str().expect("C2 plan path");
    assert!(
        repo_root().join(plan).is_file(),
        "C2 plan artefact {plan} exists"
    );
    for doc in [
        "docs/plans/inception/C2/00-project-brief.md",
        "docs/plans/inception/C2/01-inception-analysis.md",
        "docs/plans/inception/C2/02-architecture-design.md",
    ] {
        assert!(
            repo_root().join(doc).is_file(),
            "C2 registration artefact {doc} exists"
        );
    }

    let definition = read_json("seed/programme-definition.json");
    assert_eq!(
        definition["projects"]["C2"],
        json!({"adm_phase": "G", "programme_stage": "capability"}),
        "C2 definition row"
    );

    let issues = read_json("docs/design/data/issues.json");
    let rows = issues["issues"]
        .as_array()
        .or_else(|| issues.as_array())
        .expect("issues snapshot rows");
    for number in [2781, 2782, 2783, 2784, 2796] {
        let row = rows
            .iter()
            .find(|row| row["number"].as_i64() == Some(number))
            .unwrap_or_else(|| panic!("issues snapshot lacks C2 unit #{number}"));
        let labels: Vec<&str> = row["labels"]
            .as_array()
            .expect("issue labels array")
            .iter()
            .filter_map(|label| label["name"].as_str())
            .collect();
        assert!(
            labels.contains(&"C2"),
            "C2 unit #{number} carries the C2 label: {labels:?}"
        );
    }
}

/// @verify=RUP-C2.6
#[test]
fn rup_c2_6_served_data_surface_exposes_the_read_actions_through_the_registry() {
    let stdout = run_ok(
        "bash",
        &["scripts/ci/tests/c2_data_rollup.sh", "RUP-C2.6"],
        "c2_data_rollup.sh RUP-C2.6",
    );
    for line in [
        "ok: DATA-APP.1",
        "ok: DATA-APP.2",
        "ok: DATA-APP.3",
        "ok: DATA-APP.4",
        "ok: DATA-APP.5",
        "ok: RUP-C2.6",
    ] {
        assert_line_starts(&stdout, line, "RUP-C2.6");
    }
    assert_line_starts(&stdout, "c2_data_rollup: OK", "RUP-C2.6");

    let actions_doc = read_json("docs/design/data/actions.json");
    let action_names: Vec<&str> = actions_doc["actions"]
        .as_array()
        .expect("actions array")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    let lock = read_json("served-spec.lock.json");
    let operations = lock["operations"]
        .as_object()
        .expect("served-spec lock operations object");
    for name in [
        "data.catalog_list",
        "data.catalog_get",
        "data.glossary_list",
        "data.glossary_get",
        "data.lineage_query",
        "data.master_list",
        "data.crosswalk_get",
        "data.ownership_list",
        "data.classification_list",
        "data.retention_list",
        "data.quality_rule_list",
        "data.quality_rule_measure",
        "data.incident_list",
    ] {
        assert!(
            action_names.contains(&name),
            "docs/design/data/actions.json lacks the C2 read action {name}"
        );
        let operation = format!("POST /api/actions/{name}/invocations");
        assert!(
            operations.contains_key(&operation),
            "served-spec.lock.json lacks {operation}"
        );
    }
    for name in action_names.iter().filter(|name| name.starts_with("data.")) {
        let operation = format!("POST /api/actions/{name}/invocations");
        assert!(
            operations.contains_key(&operation),
            "data.* action {name} in actions.json is absent from served-spec.lock.json"
        );
    }
}

/// @verify=RUP-C2.7
#[test]
fn c2_destination_views_render_and_relate() {
    // The destination spec names all four states (empty, error, happy, refusal).
    let four_state = run_ok(
        "bash",
        &[
            "scripts/ci/tests/web_four_state.sh",
            "apps/web/e2e/data-governance.spec.ts",
        ],
        "web_four_state.sh data-governance.spec.ts",
    );
    assert_line_starts(&four_state, "web_four_state: OK", "RUP-C2.7");

    // The destination surface harness: screen shape, BDD spec, refusal and artefact relation.
    let surface = run_ok(
        "bash",
        &["scripts/ci/tests/data_app_surface.sh"],
        "data_app_surface.sh",
    );
    for line in ["ok: DATA-APP.2", "ok: DATA-APP.3", "ok: DATA-APP.4"] {
        assert_line_starts(&surface, line, "RUP-C2.7");
    }

    // The C2 typed architecture record passes its own offline model check.
    let model = run_ok(
        "python3",
        &["scripts/model-artefacts.py", "--check", "--project", "C2"],
        "model-artefacts --check --project C2",
    );
    assert_contains(&model, "check C2: ok", "RUP-C2.7 model check");

    // Screen: the four views, their test ids, states and architecture relation.
    let screen = read("apps/web/src/screens/data_governance.rs");
    for token in [
        "pub fn DataGovernanceScreen",
        "CatalogueView",
        "GovernanceView",
        "LineageView",
        "MasterDataView",
        "\"Catalogue\"",
        "\"Governance\"",
        "\"Lineage\"",
        "\"Master data\"",
        "data-testid=\"data-catalogue\"",
        "data-testid=\"data-governance-view\"",
        "data-testid=\"data-lineage\"",
        "data-testid=\"data-master-data\"",
        "data-testid=\"data-artefacts\"",
        "ErrorPanel",
        "<Empty",
        "has_action(",
        "docs/design/architecture/data-entities.json",
        "docs/design/architecture/data-architecture.md",
        "docs/design/architecture/diagrams/bpmn-delivery.mmd",
    ] {
        assert_contains(&screen, token, "data_governance screen");
    }
    for issue in ["#2781", "#2782", "#2783", "#2784"] {
        assert_contains(&screen, issue, "data_governance screen artefact relation");
    }

    // Playwright spec: populated, empty, error and refusal states cover the four views and
    // relate the destination to the C2 architecture record.
    let spec = read("apps/web/e2e/data-governance.spec.ts");
    for state in [
        "[four-state][empty]",
        "[four-state][error]",
        "[four-state][happy]",
        "[four-state][refusal]",
    ] {
        assert_contains(&spec, state, "data-governance spec states");
    }
    assert_contains(
        &spec,
        "page.goto(\"/data\")",
        "data-governance spec destination route",
    );
    for token in [
        "data-catalogue",
        "data-governance-view",
        "data-lineage",
        "data-master-data",
        "No catalogued table matches these filters.",
        "No catalogued table to measure governance coverage over.",
        "No ancestry edge returned for this subject.",
        "No master entity is registered.",
        "That did not load",
        "Try again",
        "application/problem+json",
        "not_found",
        "no such lineage subject in this tenant",
        "p.notice[role=alert]",
        "data-artefacts",
        "data-entities.json",
        "data-architecture.md",
        "bpmn-delivery.mmd",
        "\"/architecture\"",
    ] {
        assert_contains(&spec, token, "data-governance spec contract");
    }
    for issue in ["#2781", "#2782", "#2783", "#2784"] {
        assert_contains(&spec, issue, "data-governance spec artefact relation");
    }

    // Route and UI map relation.
    let app = read("apps/web/src/app.rs");
    assert_contains(
        &app,
        "<Route path=path!(\"/data\") view=DataGovernanceScreen/>",
        "app.rs /data route",
    );
    assert_contains(
        &app,
        "(\"/data\", \"Data governance\")",
        "app.rs destination label",
    );
    let ui_map = read("apps/web/src/screens/system_architecture.rs");
    assert_contains(
        &ui_map,
        "(\"Data governance\", \"/data\", \"data.*\")",
        "UI map /data row",
    );

    // The C2 model manifest names the architecture record sources and authored artefacts.
    let manifest = read_json("docs/architecture/c2/manifest.json");
    assert_eq!(manifest["project_key"].as_str(), Some("C2"));
    let sources = manifest["sources"]
        .as_array()
        .expect("C2 manifest sources array");
    let sources_text = sources
        .iter()
        .filter_map(Value::as_str)
        .collect::<Vec<_>>()
        .join("\n");
    for token in [
        "data-entities.json",
        "data-architecture.md",
        "bpmn-delivery.mmd",
        "SPEC_V2.md §12 C2",
    ] {
        assert_contains(&sources_text, token, "C2 manifest sources");
    }
    assert!(
        !manifest["models"]
            .as_array()
            .expect("C2 manifest models array")
            .is_empty(),
        "C2 manifest models"
    );
    assert!(
        !manifest["artefacts"]
            .as_array()
            .expect("C2 manifest artefacts array")
            .is_empty(),
        "C2 manifest artefacts"
    );
}

// ── #2987 signup: intake, Telegram approval decision, approval-driven provisioning ──────────

fn run_signup_rollup(id: &str) -> String {
    let stdout = run_ok(
        "bash",
        &["scripts/ci/tests/signup_rollup.sh", id],
        &format!("signup_rollup.sh {id}"),
    );
    let mut passes = 0usize;
    for line in stdout.lines().filter(|line| !line.trim().is_empty()) {
        assert!(
            !line.starts_with("FAIL"),
            "signup_rollup.sh {id} reported a failure: {line}"
        );
        assert!(
            line.starts_with(&format!("PASS {id} ")),
            "signup_rollup.sh {id} printed an unexpected line: {line}"
        );
        passes += 1;
    }
    assert!(
        passes >= 4,
        "signup_rollup.sh {id} ran only {passes} check(s):\n{stdout}"
    );
    stdout
}

fn assert_signup_passes(stdout: &str, id: &str, descriptions: &[&str]) {
    for description in descriptions {
        let expected = format!("PASS {id} {description}");
        assert!(
            stdout.lines().any(|line| line == expected),
            "signup_rollup.sh {id} lacks {expected:?}:\n{stdout}"
        );
    }
}

/// @verify=RUP-SIGNUP.1
#[test]
fn rup_signup_1_intake_queues_pending_and_announces_on_telegram() {
    let stdout = run_signup_rollup("RUP-SIGNUP.1");
    assert_signup_passes(
        &stdout,
        "RUP-SIGNUP.1",
        &[
            "migration 0214 exists",
            "signup_approvals table",
            "intake handler",
            "intake route registered",
            "intake path declared",
            "Telegram Approve/Reject callback keys",
            "Telegram chat/thread config",
            "payload/button unit test",
        ],
    );

    let migration = read("migrations/0214_signup_approvals.sql");
    for token in [
        "CREATE TABLE signup_approvals",
        "DEFAULT 'pending'",
        "CREATE UNIQUE INDEX signup_approvals_pending_email",
        "WHERE status = 'pending'",
    ] {
        assert_contains(&migration, token, "migration 0214");
    }

    let routes = read("crates/api/src/routes/signup.rs");
    for token in [
        "pub async fn intake",
        "SignupDoor::Intake",
        "/api/signup-approvals/intake",
        "\"already_pending\"",
        "\"queued\"",
        "notify_new_signup(&state, &row, pending + 1)",
        "const SIGNUP_APP_KEY: &str = \"fr\"",
        "format!(\"ea1:{SIGNUP_APP_KEY}:{suffix}:{id}\")",
        "\"text\": \"Approve\"",
        "\"text\": \"Reject\"",
        "\"message_thread_id\": cfg.thread_id",
    ] {
        assert_contains(&routes, token, "signup routes intake");
    }
    assert_contains(
        &read("crates/api/src/config.rs"),
        "\"CONVEYOR_SIGNUP_TELEGRAM_THREAD_ID\"",
        "signup config telegram thread",
    );
    assert_contains(
        &read("crates/api/src/lib.rs"),
        "routes::signup::intake",
        "signup route registration",
    );
}

/// @verify=RUP-SIGNUP.2
#[test]
fn rup_signup_2_only_the_bound_telegram_approver_can_decide() {
    let stdout = run_signup_rollup("RUP-SIGNUP.2");
    assert_signup_passes(
        &stdout,
        "RUP-SIGNUP.2",
        &[
            "service-token verifier (azp/aud/role)",
            "intake door client",
            "decider door client",
            "telegram-decision handler",
            "decision route registered",
            "decision path declared",
            "approver binding check",
            "approver test or refusal",
        ],
    );

    let verifier = read("crates/auth/src/service_token.rs");
    for token in ["azp", "aud", "role"] {
        assert_contains(&verifier, token, "service token verifier");
    }

    let routes = read("crates/api/src/routes/signup.rs");
    for token in [
        "pub async fn telegram_decision",
        "SignupDoor::Decider",
        "/api/signup-approvals/{id}/telegram-decision",
        "\"signup_approver_required\"",
        "signup_approver_ids",
        "this Telegram user is not a configured signup approver",
        "format!(\"telegram:{telegram_user_id}\")",
        "\"already_decided\"",
    ] {
        assert_contains(&routes, token, "signup routes telegram decision");
    }

    let config = read("crates/api/src/config.rs");
    assert_contains(&config, "\"fr-signup-intake\"", "intake door client");
    assert_contains(
        &config,
        "\"chat-bridge-signup-decider-fr\"",
        "decider door client",
    );
    assert_contains(
        &read("crates/api/src/lib.rs"),
        "routes::signup::telegram_decision",
        "decision route registration",
    );
}

/// @verify=RUP-SIGNUP.3
#[test]
fn rup_signup_3_approval_provisions_tenant_user_and_one_time_licence() {
    let stdout = run_signup_rollup("RUP-SIGNUP.3");
    assert_signup_passes(
        &stdout,
        "RUP-SIGNUP.3",
        &[
            "shared provisioning sequence",
            "signup approve uses provisioning",
            "one-time licence token sealed",
            "licence token secret name",
            "approve handler",
            "idempotent approve/retry core",
        ],
    );

    let provisioning = read("crates/api/src/provisioning.rs");
    for token in [
        "pub(crate) async fn provision_tenant",
        "seal_licence_token",
        "\"licence.token\"",
        "exists_named_tx",
        "send_email",
    ] {
        assert_contains(&provisioning, token, "shared provisioning sequence");
    }

    let routes = read("crates/api/src/routes/signup.rs");
    for token in [
        "pub async fn approve",
        "approve_signup_core",
        "approve_claimed",
        "provision_tenant(",
        "send_email: true",
        "signup::mark_approved",
        "\"approval_in_progress\"",
        "\"approval_not_pending\"",
    ] {
        assert_contains(&routes, token, "signup approve provisioning");
    }
    assert_contains(
        &read("crates/api/src/lib.rs"),
        "routes::signup::approve",
        "approve route registration",
    );
}

/// @verify=RUP-SIGNUP.4
#[test]
fn rup_signup_4_reject_records_decision_without_creating_a_tenant() {
    let stdout = run_signup_rollup("RUP-SIGNUP.4");
    assert_signup_passes(
        &stdout,
        "RUP-SIGNUP.4",
        &[
            "reject handler",
            "reject decision core",
            "store reject update",
            "reject route registered",
        ],
    );

    let routes = read("crates/api/src/routes/signup.rs");
    for token in [
        "pub async fn reject",
        "reject_signup_core",
        "signup::RejectDecision",
        "signup::mark_rejected",
        "notify_signup_decision",
    ] {
        assert_contains(&routes, token, "signup reject route");
    }

    let core_start = routes
        .find("async fn reject_signup_core(")
        .expect("reject_signup_core definition");
    let core_rest = &routes[core_start..];
    let core_end = core_rest
        .find("\nasync fn retry_signup_core(")
        .or_else(|| core_rest.find("\npub async fn retry("))
        .unwrap_or(core_rest.len());
    let core = &core_rest[..core_end];
    assert!(
        !core.contains("provision_tenant"),
        "the reject core must not provision a tenant:\n{core}"
    );
    assert_contains(core, "signup::mark_rejected", "reject core");

    let store = read("crates/store/src/signup.rs");
    for token in [
        "pub async fn mark_rejected",
        "SET status = 'rejected'",
        "decided_at = now()",
        "decided_by = $2",
        "AND status = 'pending'",
    ] {
        assert_contains(&store, token, "signup store reject update");
    }
    assert_contains(
        &read("crates/api/src/lib.rs"),
        "routes::signup::reject",
        "reject route registration",
    );
}
