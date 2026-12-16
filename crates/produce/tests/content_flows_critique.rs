//! M5T U5 (conveyor#2481) — the critique, review and QA stage rows carry their authored
//! criteria and scoring parameters, the six evaluation modules are published rows, and the
//! final gate refuses delivery with a typed code, never a silent pass.
//!
//! The owned rows are the `coverage-register.json` rows whose owner is issue #2481: the ten
//! critique/QA stage rows in `seed/content-stages.json` (app_critique, audiobook_qa, the demo
//! and promo footage critiques, demo_video and showcase final_critique, promo_review,
//! web_design_v2 verify and website_critique). Each row's `params` carries its legacy StageSpec
//! declaration plus its authored criteria, lens, thresholds, findings shape and typed gate code;
//! its stage binding in `seed/content-produce-procedures.json` and the blueprint phases over
//! `analyse.assess` carry the action's caller-input parameters too.
//!
//! @verify=U5.P1.1
//! @verify=U5.P1.2
//! @verify=U5.P3.1

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use conveyor_produce::critique::{self, Critique, CritiqueFinding, GateOutcome};
use conveyor_produce::manifest;
use conveyor_produce::qc;
use serde_json::{Value, json};

const ISSUE: u64 = 2481;

/// The legacy StageSpec declaration fields the snapshot pins and every owned row carries.
const STAGE_SPEC_FIELDS: [&str; 6] = [
    "handler",
    "provider_slots",
    "depends_on",
    "parallel_group",
    "pause_after",
    "timeout_seconds",
];

/// The authored critique keys every owned stage row carries.
const CRITIQUE_KEYS: [&str; 5] = [
    "criteria",
    "lens",
    "thresholds",
    "findings_shape",
    "gate_code",
];

/// The caller-input keys each assessment action accepts.
const ASSESS_KEYS: [&str; 8] = [
    "document_id",
    "url",
    "rubric",
    "brand",
    "claims",
    "intent",
    "include_llm",
    "auth_info",
];
const VIDEO_KEYS: [&str; 6] = ["url", "container", "scenes", "ocr", "audio", "verification"];
const QC_KEYS: [&str; 2] = ["jobs", "requirements"];

/// The blueprint assessment phases that carry the critique parameters.
const CRITIQUE_PHASES: [(&str, &str); 3] = [
    ("app_review", "analyse"),
    ("website_review", "analyse"),
    ("website_review", "critique"),
];

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read_json(path: &Path) -> Value {
    let raw =
        fs::read_to_string(path).unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    serde_json::from_str(&raw).unwrap_or_else(|error| panic!("parse {}: {error}", path.display()))
}

/// The `(id, blueprint, stage)` stage rows the coverage register assigns to #2481.
fn owned_rows() -> Vec<(String, String, String)> {
    let register = read_json(&repo_root().join("docs/plans/merqi/M5T/coverage-register.json"));
    let rows = register["rows"].as_array().expect("the register rows");
    let stages = read_json(&repo_root().join("seed/content-stages.json"));
    let stage_rows = stages["rows"].as_array().expect("content-stages rows");
    let mut owned = Vec::new();
    for row in rows {
        if row["owner"]["issue"].as_u64() != Some(ISSUE) {
            continue;
        }
        let id = row["id"].as_str().expect("a register row id");
        let parts: Vec<&str> = id.split('|').collect();
        if parts.len() != 3 || parts[0] != "stage" {
            // The unit also owns the six QA evaluation rows; the stage rows are tested here.
            continue;
        }
        let blueprint = parts[1].to_owned();
        let stage = parts[2].to_owned();
        let committed = stage_row(stage_rows, &blueprint, &stage);
        let row_id = committed["id"]
            .as_str()
            .unwrap_or_else(|| panic!("{blueprint}/{stage}: committed row has no id"))
            .to_owned();
        owned.push((row_id, blueprint, stage));
    }
    assert_eq!(owned.len(), 10, "the register assigns #2481 ten stage rows");
    owned
}

/// The committed stage row for `(blueprint, stage)`.
fn stage_row(rows: &[Value], blueprint: &str, stage: &str) -> Value {
    rows.iter()
        .find(|row| {
            row["blueprint"].as_str() == Some(blueprint) && row["stage"].as_str() == Some(stage)
        })
        .unwrap_or_else(|| panic!("no committed stage row for {blueprint}/{stage}"))
        .clone()
}

/// The legacy StageSpec snapshot for `(blueprint, stage)`.
fn legacy_stage(legacy: &Value, blueprint: &str, stage: &str) -> Value {
    let project = legacy["project_types"]
        .as_array()
        .expect("legacy project_types")
        .iter()
        .find(|pt| pt["code"].as_str() == Some(blueprint))
        .unwrap_or_else(|| panic!("legacy project type {blueprint}"));
    project["stages"]
        .as_array()
        .expect("legacy stages")
        .iter()
        .find(|s| s["name"].as_str() == Some(stage))
        .unwrap_or_else(|| panic!("legacy stage {blueprint}/{stage}"))
        .clone()
}

/// Assert one stage-row parameter is the caller-input template for its own authored field.
fn assert_row_template(
    row_id: &str,
    params: &serde_json::Map<String, Value>,
    stage: &str,
    key: &str,
) {
    let expected = format!("{{{{ run.inputs.phases.{stage}.{key} }}}}");
    assert_eq!(
        params.get(key).and_then(Value::as_str),
        Some(expected.as_str()),
        "{row_id}: params.{key} must read the caller's authored value"
    );
}

fn action_keys(action: &str) -> &'static [&'static str] {
    match action {
        "analyse.assess" => &ASSESS_KEYS,
        "analyse.video" => &VIDEO_KEYS,
        "produce.qc" => &QC_KEYS,
        other => panic!("unexpected critique action {other}"),
    }
}

#[test]
// @verify=U5.P1.1 conveyor#2481: every critique row has authored criteria, lens, thresholds, findings shape and typed gate code, and its phase carries its params.
fn every_critique_row_carries_authored_criteria_and_params() {
    let stages = read_json(&repo_root().join("seed/content-stages.json"));
    let rows = stages["rows"].as_array().expect("content-stages rows");
    let legacy = read_json(&repo_root().join("docs/plans/merqi/M5T/legacy-source.json"));
    let served = conveyor_actions::registry().names();
    let procs = read_json(&repo_root().join("seed/content-produce-procedures.json"));
    let bindings = procs["stages"]
        .as_array()
        .expect("the procedure seed's stage bindings");
    let published_keys: BTreeSet<&str> = procs["procedures"]
        .as_array()
        .expect("the procedure seed's procedures")
        .iter()
        .filter_map(|row| row["key"].as_str())
        .collect();

    let mut assess = 0;
    let mut video = 0;
    let mut qc_rows = 0;
    for (id, blueprint, stage) in owned_rows() {
        let row = stage_row(rows, &blueprint, &stage);
        assert_eq!(row["id"].as_str(), Some(id.as_str()));
        let params = row["params"]
            .as_object()
            .unwrap_or_else(|| panic!("{id}: params is not an object"));
        assert!(!params.is_empty(), "{id}: params must not be empty");
        let snap = legacy_stage(&legacy, &blueprint, &stage);
        for field in STAGE_SPEC_FIELDS {
            assert_eq!(
                params.get(field),
                snap.get(field),
                "{id} ({blueprint}/{stage}): params.{field} must match the legacy StageSpec"
            );
        }
        for key in CRITIQUE_KEYS {
            assert!(
                params.get(key).is_some(),
                "{id} ({blueprint}/{stage}): params.{key} is missing"
            );
        }
        let criteria = params["criteria"]
            .as_array()
            .unwrap_or_else(|| panic!("{id}: criteria is not an array"));
        assert!(!criteria.is_empty(), "{id}: criteria is empty");
        assert!(
            criteria
                .iter()
                .all(|item| item.as_str().is_some_and(|c| !c.trim().is_empty())),
            "{id}: every criterion must be a non-empty string"
        );
        assert!(
            params["lens"]
                .as_str()
                .is_some_and(|lens| !lens.trim().is_empty()),
            "{id}: lens must be a non-empty string"
        );
        let thresholds = params["thresholds"]
            .as_object()
            .unwrap_or_else(|| panic!("{id}: thresholds is not an object"));
        let min_score = thresholds["min_score"]
            .as_f64()
            .unwrap_or_else(|| panic!("{id}: thresholds.min_score is not a number"));
        assert!(
            (0.0..=1.0).contains(&min_score),
            "{id}: thresholds.min_score {min_score} is outside 0..=1"
        );
        assert_eq!(
            thresholds["fail_on"].as_str(),
            Some("error"),
            "{id}: thresholds.fail_on must name error"
        );
        let shape = params["findings_shape"]
            .as_object()
            .unwrap_or_else(|| panic!("{id}: findings_shape is not an object"));
        let fields: Vec<&str> = shape["fields"]
            .as_array()
            .unwrap_or_else(|| panic!("{id}: findings_shape.fields is not an array"))
            .iter()
            .filter_map(Value::as_str)
            .collect();
        for required in ["code", "severity", "message"] {
            assert!(
                fields.contains(&required),
                "{id}: findings_shape.fields must name {required}"
            );
        }
        assert!(
            shape["codes"]
                .as_array()
                .is_some_and(|codes| !codes.is_empty()),
            "{id}: findings_shape.codes must be non-empty"
        );
        let gate_code = params["gate_code"]
            .as_str()
            .unwrap_or_else(|| panic!("{id}: gate_code is not a string"));
        assert!(
            gate_code.ends_with("_gate_failed") && !gate_code.contains(' '),
            "{id}: gate_code {gate_code:?} is not a typed code"
        );
        let evaluations = params["evaluation_modules"]
            .as_array()
            .unwrap_or_else(|| panic!("{id}: evaluation_modules is not an array"));
        assert!(
            !evaluations.is_empty(),
            "{id}: a QA phase must name its evaluation modules"
        );
        for evaluation in evaluations {
            let key = evaluation
                .as_str()
                .unwrap_or_else(|| panic!("{id}: evaluation module is not a string"));
            assert!(
                published_keys.contains(key),
                "{id}: evaluation module {key} is not a published procedure row"
            );
        }

        let action = row["action"].as_str().expect("a row action");
        assert!(
            served.contains(&action),
            "{id}: action {action} is not served by the registry"
        );
        match action {
            "analyse.assess" => assess += 1,
            "analyse.video" => video += 1,
            "produce.qc" => qc_rows += 1,
            other => panic!("{id}: unexpected critique action {other}"),
        }
        for key in action_keys(action) {
            assert_row_template(&id, params, &stage, key);
        }

        // The row has one executable stage binding calling the row's action with the row's
        // authored threshold and gate code.
        let binding = bindings
            .iter()
            .find(|entry| entry["id"].as_str() == Some(id.as_str()))
            .unwrap_or_else(|| panic!("{id} ({blueprint}/{stage}): no stage binding"));
        assert_eq!(
            binding["action"].as_str(),
            Some(action),
            "{id}: the stage binding calls the row's action"
        );
        let expected_key = format!("merqi.{blueprint}.{stage}");
        assert_eq!(
            binding["key"].as_str(),
            Some(expected_key.as_str()),
            "{id}: the stage binding carries its merqi key"
        );
        let listed: Vec<&str> = binding["evaluations"]
            .as_array()
            .unwrap_or_else(|| panic!("{id}: the stage binding carries its evaluations"))
            .iter()
            .filter_map(Value::as_str)
            .collect();
        let expected_evaluations: Vec<&str> =
            evaluations.iter().filter_map(Value::as_str).collect();
        assert_eq!(
            listed, expected_evaluations,
            "{id}: the stage binding names the row's evaluation modules"
        );
        let steps = binding["steps"].as_array().expect("the binding's steps");
        assert_eq!(steps.len(), 1, "{id}: one executable step");
        assert_eq!(steps[0]["action"].as_str(), Some(action));
        assert_eq!(
            steps[0]["gate_code"].as_str(),
            Some(gate_code),
            "{id}: the step carries the row's typed gate code"
        );
        assert_eq!(
            steps[0]["inspection"]["kind"].as_str(),
            Some("laya"),
            "{id}: the critique step is judged, never auto-accepted"
        );
        assert_eq!(
            steps[0]["inspection"]["threshold"].as_f64(),
            Some(min_score),
            "{id}: the inspection threshold is the row's authored threshold"
        );
        assert!(
            steps[0]["acceptance_criteria"]
                .as_array()
                .is_some_and(|items| !items.is_empty()),
            "{id}: the step carries acceptance criteria"
        );
        assert!(
            steps[0]["input_template"].is_object(),
            "{id}: the step carries an input template"
        );
    }
    assert_eq!(assess, 3, "the three assessment rows");
    assert_eq!(video, 3, "the three video-critique rows");
    assert_eq!(qc_rows, 4, "the four QC/verify rows");

    // The blueprint assessment phases over our tools carry the action's caller-input params too.
    let names = conveyor_actions::registry().names();
    let loaded = manifest::load_all(&names).expect("the committed blueprints load");
    for (blueprint_key, phase_id) in CRITIQUE_PHASES {
        let blueprint = loaded
            .blueprints
            .iter()
            .find(|blueprint| blueprint.key == blueprint_key)
            .unwrap_or_else(|| panic!("{blueprint_key}: committed blueprint"));
        let phase = blueprint
            .phases
            .iter()
            .find(|phase| phase.id == phase_id)
            .unwrap_or_else(|| panic!("{blueprint_key}: no phase {phase_id}"));
        assert_eq!(
            phase.action, "analyse.assess",
            "{blueprint_key}/{phase_id}: the critique phase binds analyse.assess"
        );
        let params = phase
            .params
            .as_object()
            .unwrap_or_else(|| panic!("{blueprint_key}/{phase_id}: params is not an object"));
        assert!(
            !params.is_empty(),
            "{blueprint_key}/{phase_id}: the phase must carry its authored params"
        );
        for key in ASSESS_KEYS {
            let expected = format!("{{{{ run.inputs.phases.{phase_id}.{key} }}}}");
            assert_eq!(
                params.get(key).and_then(Value::as_str),
                Some(expected.as_str()),
                "{blueprint_key}/{phase_id}: params.{key} must read the caller's authored value"
            );
        }
    }
}

#[test]
// @verify=U5.P1.2 conveyor#2481: a rendered artefact below the row's threshold fails the gate with the row's typed code and names its findings.
fn a_critique_below_its_threshold_is_a_typed_gate_failure() {
    let stages = read_json(&repo_root().join("seed/content-stages.json"));
    let rows = stages["rows"].as_array().expect("content-stages rows");

    for (id, blueprint, stage) in owned_rows() {
        let row = stage_row(rows, &blueprint, &stage);
        let params = &row["params"];
        let thresholds = critique::thresholds_from_params(params)
            .unwrap_or_else(|| panic!("{id}: readable thresholds"));
        let gate_code = critique::gate_code_from_params(params)
            .unwrap_or_else(|| panic!("{id}: readable gate_code"));
        let finding_code = params["findings_shape"]["codes"][0]
            .as_str()
            .unwrap_or_else(|| panic!("{id}: a finding code"))
            .to_owned();
        let below = Critique {
            verdict: "fail".to_owned(),
            score: (thresholds.min_score - 0.25).max(0.0),
            findings: vec![CritiqueFinding {
                code: finding_code.clone(),
                severity: "error".to_owned(),
                message: format!("the rendered artefact is below the {stage} threshold"),
            }],
        };
        let outcome = critique::evaluate_gate(params, &below);
        assert_eq!(
            outcome.run_status(),
            "failed",
            "{id}: a below-threshold critique fails the run"
        );
        let refusal = outcome
            .refusal()
            .unwrap_or_else(|| panic!("{id}: a below-threshold critique is refused"));
        assert_eq!(refusal.code, gate_code, "{id}: the row's typed code");
        assert_eq!(
            refusal.finding_codes,
            vec![finding_code.clone()],
            "{id}: the refusal names the findings"
        );
        assert!(
            refusal.detail.contains(&finding_code),
            "{id}: the refusal message names the finding: {}",
            refusal.detail
        );
        assert!(
            refusal.detail.contains("threshold"),
            "{id}: the refusal names the threshold: {}",
            refusal.detail
        );

        // A critique at or above the threshold with no blocking finding passes the gate.
        let above = Critique {
            verdict: "pass".to_owned(),
            score: (thresholds.min_score + 0.1).min(1.0),
            findings: Vec::new(),
        };
        assert_eq!(
            critique::evaluate_gate(params, &above),
            GateOutcome::Pass,
            "{id}: an above-threshold critique passes"
        );
    }

    // The real QC path: a 12.5 s render below a 20 s requirement produces a fail report, which
    // crosses the final_critique row's gate as a typed refusal naming the duration finding.
    let report = qc::evaluate(
        &[qc::Evidence {
            job_id: "job-short".to_owned(),
            kind: "media.probe_video".to_owned(),
            duration_s: Some(12.5),
            width: Some(1920),
            height: Some(1080),
            has_audio: Some(true),
        }],
        &qc::Requirements {
            min_duration_s: Some(20.0),
            ..qc::Requirements::default()
        },
    );
    assert_eq!(report.verdict, qc::Verdict::Fail);
    let row = stage_row(rows, "demo_video", "final_critique");
    let outcome = critique::evaluate_gate(&row["params"], &Critique::from_qc(&report));
    let refusal = outcome
        .refusal()
        .expect("a failing QC report is refused by the critique gate");
    assert_eq!(refusal.code, "demo_video_final_critique_gate_failed");
    assert_eq!(refusal.finding_codes, vec!["duration_below_min".to_owned()]);
    assert!(
        refusal.detail.contains("duration_below_min"),
        "{}",
        refusal.detail
    );
}

#[test]
// @verify=U5.P3.1 conveyor#2481: a failing final critique stops the run before delivery with the typed gate code, and the run status records the failure.
fn a_failing_final_critique_blocks_delivery() {
    let procs = read_json(&repo_root().join("seed/content-produce-procedures.json"));
    let procedures = procs["procedures"].as_array().expect("procedures");
    let gate = procedures
        .iter()
        .find(|row| row["key"] == "merqi.produce.final_critique_gate")
        .expect("merqi.produce.final_critique_gate is committed");
    let gate_code = gate["gate_code"]
        .as_str()
        .unwrap_or_else(|| panic!("the final gate carries its typed gate_code: {gate}"));
    assert_eq!(gate_code, "final_critique_gate_failed");

    // Every family's critique/QA stage row is covered by the one gate procedure.
    let serves: BTreeSet<&str> = gate["serves"]
        .as_array()
        .expect("the gate's serves list")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    for (id, _, _) in owned_rows() {
        assert!(
            serves.contains(id.as_str()),
            "the final gate procedure must cover {id}"
        );
    }
    for delivery in ["PR-P72", "PR-P140"] {
        assert!(
            serves.contains(delivery),
            "the final gate keeps its delivery row {delivery}"
        );
    }

    // The gate judges the final critique and only then reaches delivery; its judge is never an
    // auto-accept checker.
    let steps = gate["steps"].as_array().expect("the gate's steps");
    let qc_index = steps
        .iter()
        .position(|step| step["action"] == "produce.qc")
        .expect("the gate runs produce.qc");
    let deliver_index = steps
        .iter()
        .position(|step| step["action"] == "produce.deliver")
        .expect("the gate ends at produce.deliver");
    assert!(
        qc_index < deliver_index,
        "the final critique runs before delivery"
    );
    let qc_step = &steps[qc_index];
    assert_eq!(qc_step["inspection"]["kind"].as_str(), Some("laya"));
    assert!(
        qc_step["inspection"]["threshold"]
            .as_f64()
            .is_some_and(|threshold| threshold > 0.0),
        "the gate carries a positive threshold"
    );
    assert!(
        qc_step["acceptance_criteria"]
            .as_array()
            .is_some_and(|criteria| !criteria.is_empty()),
        "the gate's finder carries acceptance criteria"
    );
    assert_eq!(
        qc_step["gate_code"].as_str(),
        Some(gate_code),
        "the qc step records the typed gate code"
    );

    // A run whose final critique fails stops with the typed code and the failed status.
    let stages = read_json(&repo_root().join("seed/content-stages.json"));
    let rows = stages["rows"].as_array().expect("content-stages rows");
    let final_row = stage_row(rows, "demo_video", "final_critique");
    let mut params = final_row["params"].clone();
    params["gate_code"] = json!(gate_code);
    let failing_report = qc::evaluate(
        &[qc::Evidence {
            job_id: "job-short".to_owned(),
            kind: "media.probe_video".to_owned(),
            duration_s: Some(12.5),
            width: Some(1920),
            height: Some(1080),
            has_audio: Some(true),
        }],
        &qc::Requirements {
            min_duration_s: Some(20.0),
            ..qc::Requirements::default()
        },
    );
    let outcome = critique::evaluate_gate(&params, &Critique::from_qc(&failing_report));
    assert_eq!(
        outcome.run_status(),
        "failed",
        "the run records the failure"
    );
    let refusal = outcome
        .refusal()
        .expect("a failing final critique is refused before delivery");
    assert_eq!(
        refusal.code, gate_code,
        "the refusal carries the typed code"
    );
    assert!(
        refusal
            .finding_codes
            .iter()
            .any(|code| code == "duration_below_min"),
        "the refusal names the findings: {:?}",
        refusal.finding_codes
    );
    assert!(
        refusal.detail.contains("duration_below_min"),
        "the refusal detail names the finding: {}",
        refusal.detail
    );

    // The same evidence against a passing requirement clears the gate.
    let passing_report = qc::evaluate(
        &[qc::Evidence {
            job_id: "job-long".to_owned(),
            kind: "media.probe_video".to_owned(),
            duration_s: Some(12.5),
            width: Some(1920),
            height: Some(1080),
            has_audio: Some(true),
        }],
        &qc::Requirements {
            min_duration_s: Some(10.0),
            ..qc::Requirements::default()
        },
    );
    let passing = critique::evaluate_gate(&params, &Critique::from_qc(&passing_report));
    assert_eq!(passing, GateOutcome::Pass);
    assert_eq!(passing.run_status(), "succeeded");
}
