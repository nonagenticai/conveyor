//! Gap-unit key binding tests (#3418) — spec statements, architecture rework and evidence receipts.
//!
//! Every unbound key of the nine reopened closed issues (#1994, #2104, #2221, #2227, #2235,
//! #2240, #2241, #2244, #2565) is literally tagged on a dedicated test below. The tests either
//! exercise the real Rust type (`ProjectDefinition` / `definition_export`) or run/read the
//! checked-in artefact, script or receipt contract the scenario names. No existing successor test
//! is tagged or edited.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::OnceLock;

use conveyor_actions::proof::programme::SPEC_V2_SHA256;
use conveyor_actions::proof::render::sha256_hex;
use conveyor_store::seed_programme::{ProjectDefinition, definition_export};
use serde_json::{Value, json};

/// The fixture snapshot's provenance SHA; a temporary snapshot outside the repository is
/// labelled `retained-snapshot/<git_sha>` by `verify-project.py`.
const FIXTURE_GIT_SHA: &str = "ffffffffffffffffffffffffffffffffffffffff";

/// Write a minimal committed-shape snapshot fixture under `snapshot` (with the sibling
/// `docs/outputs.js` index `verify-project.py` reads) so verifier scenarios run in a clean
/// checkout without the generated `docs/design/data` build output.
fn write_snapshot_fixture(snapshot: &Path, programme: Value, msp: Value) {
    fs::create_dir_all(snapshot).expect("create temporary snapshot data directory");
    let docs = snapshot
        .parent()
        .expect("the snapshot has a parent directory")
        .join("docs");
    fs::create_dir_all(&docs).expect("create temporary docs directory");
    fs::write(
        docs.join("outputs.js"),
        "window.CONVEYOR_OUTPUTS = {\"outputs\": []};\n",
    )
    .expect("write the snapshot outputs index");
    let write = |name: &str, value: Value| {
        fs::write(
            snapshot.join(name),
            serde_json::to_string(&value).expect("serialise the snapshot fixture"),
        )
        .unwrap_or_else(|error| panic!("write {name}: {error}"));
    };
    write("programme.json", programme);
    write("msp.json", msp);
    write(
        "work.json",
        json!({"cards": [], "approvals": [], "approval_decisions": [], "wbs_nodes": []}),
    );
    write(
        "architecture.json",
        json!({
            "artifacts": [],
            "contracts": [],
            "profiles": [],
            "links": [],
            "compliance_reviews": [],
            "waivers": [],
        }),
    );
    write(
        "artefacts.json",
        json!({"documents": [], "governed_assets": []}),
    );
    write("config.json", json!({}));
    write(
        "manifest.json",
        json!({
            "schema": "fixture-snapshot/v1",
            "generated_at": "2026-11-20T00:00:00+00:00",
            "git_sha": FIXTURE_GIT_SHA,
        }),
    );
}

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

fn run_python(args: &[&str]) -> Output {
    Command::new("python3")
        .args(args)
        .current_dir(repo_root())
        .output()
        .expect("run python3")
}

fn run_python_ok(args: &[&str]) -> String {
    let output = run_python(args);
    assert!(
        output.status.success(),
        "python3 {args:?} failed ({:?}): {}\n{}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

/// Assert the receipt contract shared by every `scripts/verify-project.py` receipt: the project
/// and manifest agree, every check has a result, the failures are exactly the failing checks
/// named by id and severity, the verdict follows the failures, and the snapshot provenance is
/// recorded.
fn assert_receipt(receipt: &Value, key: &str) {
    let root = repo_root();
    assert_eq!(
        receipt["project"].as_str(),
        Some(key),
        "{key}: receipt project"
    );
    let manifest = receipt["manifest"].as_str().expect("manifest path");
    assert_eq!(manifest, format!("acceptance/programme/{key}.toml"));
    assert!(
        root.join(manifest).is_file(),
        "{key}: manifest {manifest} exists"
    );

    let checks = receipt["checks"].as_array().expect("checks array");
    assert!(!checks.is_empty(), "{key}: checks measured");
    let failures = receipt["failures"].as_array().expect("failures array");

    let mut failed_prefixes = Vec::new();
    for check in checks {
        let id = check["id"].as_str().expect("check id");
        let severity = check["severity"].as_str().expect("check severity");
        let result = check["result"].as_str().expect("check result");
        assert!(
            result == "pass" || result == "fail",
            "{key}: check {id} carries result {result:?}"
        );
        if result == "fail" {
            failed_prefixes.push(format!("{id} ({severity}):"));
        }
    }
    assert_eq!(
        failures.len(),
        failed_prefixes.len(),
        "{key}: failure list names every failing check and nothing else"
    );
    for prefix in &failed_prefixes {
        assert!(
            failures.iter().any(|failure| failure
                .as_str()
                .is_some_and(|text| text.starts_with(prefix))),
            "{key}: failure entry for {prefix}"
        );
    }

    let verdict = receipt["verdict"].as_str().expect("verdict");
    let expected_verdict = if failures.is_empty() { "green" } else { "red" };
    assert_eq!(verdict, expected_verdict, "{key}: verdict follows failures");

    let gate = checks
        .iter()
        .find(|check| check["id"].as_str() == Some("gate"))
        .unwrap_or_else(|| panic!("{key}: gate check present"));
    let other_failed = checks.iter().any(|check| {
        check["id"].as_str() != Some("gate") && check["result"].as_str() == Some("fail")
    });
    let expected_gate = if other_failed { "fail" } else { "pass" };
    assert_eq!(
        gate["result"].as_str(),
        Some(expected_gate),
        "{key}: gate result"
    );

    let snapshot = &receipt["snapshot"];
    for field in ["generated_at", "git_sha", "path"] {
        assert!(
            snapshot[field]
                .as_str()
                .is_some_and(|text| !text.is_empty()),
            "{key}: snapshot.{field} recorded"
        );
    }
}

fn run_verifier_snapshot(project: &str, programme: Value, msp: Value) -> Value {
    let dir = tempfile::tempdir().expect("temporary snapshot directory");
    let snapshot = dir.path().join("data");
    write_snapshot_fixture(&snapshot, programme, msp);
    let evidence = dir.path().join("evidence");
    fs::create_dir_all(&evidence).expect("create temporary evidence directory");
    let output = Command::new("python3")
        .args([
            "-I",
            "scripts/verify-project.py",
            "--project",
            project,
            "--kind",
            "snapshot",
            "--snapshot",
        ])
        .arg(&snapshot)
        .arg("--evidence-dir")
        .arg(&evidence)
        .current_dir(repo_root())
        .output()
        .expect("run verify-project.py");
    assert!(
        matches!(output.status.code(), Some(0) | Some(1)),
        "verify-project.py crashed: {}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let path = evidence.join(format!("{project}.json"));
    let text = fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    serde_json::from_str(&text).expect("receipt JSON")
}

struct VerifierRun {
    receipt: Value,
    files: Vec<String>,
    stdout: String,
}

fn cached_verifier_snapshot() -> &'static VerifierRun {
    static RUN: OnceLock<VerifierRun> = OnceLock::new();
    RUN.get_or_init(|| {
        let dir = tempfile::tempdir().expect("temporary snapshot directory");
        let snapshot = dir.path().join("data");
        let programme = json!({
            "programme": [{
                "id": "prog-1",
                "key": "PROG",
                "name": "Fixture programme",
            }],
            "projects": [{
                "id": "proj-1",
                "key": "S00",
                "name": "Fixture S00",
                "programme_id": "prog-1",
                "status": "active",
                "meta": {"tranche": 0, "expected_outputs": [], "depends_on": []},
            }],
        });
        let msp = json!({
            "benefit_profiles": [],
            "tranches": [],
            "cadences": [],
            "benefit_measurements": [],
            "wbs_nodes": [],
        });
        write_snapshot_fixture(&snapshot, programme, msp);
        let evidence = dir.path().join("evidence");
        fs::create_dir_all(&evidence).expect("create temporary evidence directory");
        let output = Command::new("python3")
            .args([
                "-I",
                "scripts/verify-project.py",
                "--project",
                "S00",
                "--kind",
                "snapshot",
                "--snapshot",
            ])
            .arg(&snapshot)
            .arg("--evidence-dir")
            .arg(&evidence)
            .current_dir(repo_root())
            .output()
            .expect("run verify-project.py");
        assert!(
            matches!(output.status.code(), Some(0) | Some(1)),
            "verify-project.py crashed: {}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        let path = evidence.join("S00.json");
        let text = fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
        let receipt: Value = serde_json::from_str(&text).expect("receipt JSON");
        let mut files: Vec<String> = fs::read_dir(&evidence)
            .expect("read temp evidence dir")
            .map(|entry| {
                entry
                    .expect("dir entry")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        files.sort();
        VerifierRun {
            receipt,
            files,
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        }
    })
}

fn cached_verifier_self_test() -> &'static str {
    static RUN: OnceLock<String> = OnceLock::new();
    RUN.get_or_init(|| {
        let output = run_python(&["-I", "scripts/verify-project.py", "--self-test"]);
        assert!(
            output.status.success(),
            "verify-project.py --self-test failed: {}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
    })
}

const REWORK_RECEIPTS: [&str; 7] = [
    "S00",
    "S01",
    "S02",
    "S03",
    "DESIGN-PUBLISH",
    "P0",
    "SPEC-V2",
];

/// @verify=SPEC.10.4.1
#[test]
fn spec_10_4_1_table_and_pin_agree_with_analysis_verbs() {
    let spec = read("docs/SPEC_V2.md");
    let row = spec
        .lines()
        .find(|line| line.starts_with("| analysis |"))
        .expect("§10.4 capability table carries the analysis row");
    for verb in [
        "analyse.site",
        "analyse.app",
        "analyse.video",
        "analyse.brand",
        "analyse.content",
        "analyse.report",
        "analyse.assess",
        "analyse.extract_frames",
    ] {
        assert!(
            row.contains(&format!("`{verb}`")),
            "the analysis row names {verb}: {row}"
        );
    }

    let digest = sha256_hex(&fs::read(repo_root().join("docs/SPEC_V2.md")).expect("read spec"));
    assert_eq!(
        digest, SPEC_V2_SHA256,
        "SPEC_V2_SHA256 pins docs/SPEC_V2.md"
    );
}

/// @verify=M2.6
#[test]
fn m2_6_coverage_has_one_owner_and_destination() {
    let stdout = run_python_ok(&["-I", "scripts/ci/check-m2-coverage.py"]);
    assert!(
        stdout.contains("PASS: every row has exactly one family owner and one destination kind"),
        "the M2 coverage checker passes the partition: {stdout}"
    );
    assert!(
        stdout.contains("rows: 17 project types + 140 stages + 5 presets + 21 templates = 183"),
        "the checker counts the 183 inventory rows including the 26 authoring rows: {stdout}"
    );
}

/// @verify=M2.7
#[test]
fn m2_7_orchestration_design_maps_run_and_providers() {
    let doc = read("docs/plans/merqi/M2/orchestration-design.md");
    for needle in [
        "| cancel | `runs.cancel`",
        "| pause and resume |",
        "| checkpoints and restart plan |",
        "| regenerate a stage |",
        "| regenerate-clip / renarrate-clip / reorder / apply-edits |",
        "| events / SSE |",
        "`studio.timeline.*`",
    ] {
        assert!(doc.contains(needle), "the lifecycle table names {needle}");
    }

    for service in [
        "inference",
        "tts",
        "asr",
        "image_gen",
        "video_gen",
        "vlm",
        "ocr",
        "laya",
    ] {
        assert!(
            doc.contains(&format!("`{service}`")),
            "the provider model names the {service} slot"
        );
    }
    let flat = doc.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        flat.contains("https://api.nonagentic.ai/<service>"),
        "the owner's API host is the default BYO registration"
    );
    assert!(
        flat.contains("no second scheduler, run store or provider store"),
        "no second scheduler, run store or provider store is proposed"
    );
    assert!(
        flat.contains("no second run table"),
        "the design declares no second run store"
    );
}

/// @verify=SPEC.10.6.1
#[test]
fn spec_10_6_1_redis_bus_is_nudge_never_record() {
    let spec = read("docs/SPEC_V2.md");
    let section = spec
        .split("### 10.6 Deployment and scale")
        .nth(1)
        .and_then(|rest| rest.split("## 11.").next())
        .expect("§10.6 Deployment and scale section");
    assert!(
        section.contains("The Redis bus from V1 §5.6 is adopted for the event bus"),
        "§10.6 states the adopted Redis bus"
    );
    assert!(
        section.contains("a nudge, never the record — Postgres remains the only system of record"),
        "§10.6 states the bus is a nudge and Postgres the only system of record"
    );
    assert!(
        !section.contains("No Redis"),
        "§10.6 no longer claims there is no Redis"
    );

    let digest = sha256_hex(&fs::read(repo_root().join("docs/SPEC_V2.md")).expect("read spec"));
    assert_eq!(
        digest, SPEC_V2_SHA256,
        "SPEC_V2_SHA256 pins docs/SPEC_V2.md"
    );
}

/// @verify=RWG.1
#[test]
fn rwg_1_t0_t1_t2_t11_receipts_and_duplicates_retired() {
    let root = repo_root();
    // At the 2026-12-29 record (snapshot 8098254717) each of these receipts re-run at the
    // snapshot is honestly red: T1, T2 and T11 sit in planned tranches and their
    // artefact-standard detail names project_in_unauthorised_tranche:<KEY>; their rework detail
    // leads with the open std-delivery-work-package-spec-*:<KEY> packages (the list is truncated
    // after the first entries). T0's tranche 0 was authorised on 2026-12-29, so its
    // artefact-standard names the open std-togaf-architecture-artifact-instance-*:T0 packages
    // and its rework names the std-delivery-work-package-spec-*:T0 packages and
    // work_package_dor_unmet:T0. The gate aggregates them. T2's manifest also pins closed
    // against the reopened active row.
    const POST_RESET_SHA: &str = "8098254717528539a201b79e0de1bae95d448602";
    for key in ["T0", "T1", "T2", "T11"] {
        let receipt = read_json(&format!("docs/evidence/rework/{key}.json"));
        assert_receipt(&receipt, key);
        let checks = receipt["checks"].as_array().expect("checks");
        let artefact_standard_id = format!("{key}-artefact-standard");
        let artefact_standard = checks
            .iter()
            .find(|check| check["id"].as_str() == Some(artefact_standard_id.as_str()))
            .unwrap_or_else(|| panic!("{key}: artefact-standard check present"));
        let rework_id = format!("{key}-rework");
        let rework = checks
            .iter()
            .find(|check| check["id"].as_str() == Some(rework_id.as_str()))
            .unwrap_or_else(|| panic!("{key}: rework check present"));
        let (artefact_gap, rework_gap) = if key == "T0" {
            (
                "std-togaf-architecture-artifact-instance-".to_string(),
                "work_package_dor_unmet:T0".to_string(),
            )
        } else {
            (
                format!("project_in_unauthorised_tranche:{key}"),
                "std-delivery-work-package-spec-".to_string(),
            )
        };
        assert_eq!(
            receipt["snapshot"]["git_sha"].as_str(),
            Some(POST_RESET_SHA),
            "{key}: receipt measured at the post-reset snapshot"
        );
        assert_eq!(
            receipt["verdict"].as_str(),
            Some("red"),
            "{key}: receipt is honestly red after the reset"
        );
        assert!(
            receipt["failures"]
                .as_array()
                .is_some_and(|failures| !failures.is_empty()),
            "{key}: receipt records its post-reset failures"
        );
        assert_eq!(
            artefact_standard["result"].as_str(),
            Some("fail"),
            "{key}: artefact-standard check fails on the post-reset tranche gap"
        );
        assert!(
            artefact_standard["detail"]
                .as_str()
                .is_some_and(|detail| detail.contains(artefact_gap.as_str())),
            "{key}: artefact-standard detail names {artefact_gap}"
        );
        assert_eq!(
            rework["result"].as_str(),
            Some("fail"),
            "{key}: rework check fails on the post-reset tranche gap"
        );
        assert!(
            rework["detail"]
                .as_str()
                .is_some_and(|detail| detail.contains(rework_gap.as_str())),
            "{key}: rework detail names {rework_gap}"
        );
        assert!(
            root.join(format!("acceptance/programme/{key}.toml"))
                .is_file()
        );
    }
}

/// @verify=RCPT.1
#[test]
fn rcpt_1_seven_receipts_written_at_materialised_pack() {
    let root = repo_root();
    for key in REWORK_RECEIPTS {
        let receipt = read_json(&format!("docs/evidence/rework/{key}.json"));
        assert_receipt(&receipt, key);
        assert_eq!(receipt["kind"].as_str(), Some("all"), "{key}: --kind all");
        assert!(
            root.join(format!("acceptance/programme/{key}.toml"))
                .is_file(),
            "{key}: manifest exists"
        );
        let snapshot_path = receipt["snapshot"]["path"]
            .as_str()
            .unwrap_or_else(|| panic!("{key}: snapshot names the materialised pack"));
        assert!(
            snapshot_path == "docs/design/data" || snapshot_path.starts_with("retained-snapshot/"),
            "{key}: snapshot path names the materialised pack or a retained snapshot: {snapshot_path:?}"
        );
    }

    let run = cached_verifier_snapshot();
    assert_receipt(&run.receipt, "S00");
    let verdict = run.receipt["verdict"].as_str().expect("verdict");
    assert!(
        run.stdout.contains(&format!("S00: {verdict}")),
        "the verifier printed the measured verdict: {}",
        run.stdout
    );
    let expected_label = format!("retained-snapshot/{FIXTURE_GIT_SHA}");
    assert_eq!(
        run.receipt["snapshot"]["path"].as_str(),
        Some(expected_label.as_str()),
        "a fresh receipt names the snapshot it measured"
    );
}

/// @verify=RCPT.2
#[test]
fn rcpt_2_genuine_failure_recorded_never_edited_away() {
    let self_test = cached_verifier_self_test();
    assert!(
        self_test.contains("verify-project: self-test OK"),
        "the verifier self-test exercises its refusal fixtures: {self_test}"
    );

    let receipt = read_json("docs/evidence/rework/P0.json");
    assert_receipt(&receipt, "P0");
    let checks = receipt["checks"].as_array().expect("checks");
    // P0 is red: the genuine failures the receipt records are whatever checks fail in the
    // snapshot it was generated from. Whatever they are, the failure list records every failing
    // check and its detail unchanged, and names no check that passed — the receipt is never
    // edited to hide a failure.
    let failing: Vec<&Value> = checks
        .iter()
        .filter(|check| check["result"].as_str() == Some("fail"))
        .collect();
    assert!(!failing.is_empty(), "P0 records its genuine failures");
    let mut expected: Vec<String> = failing
        .iter()
        .map(|check| {
            format!(
                "{} ({}): {}",
                check["id"].as_str().expect("id"),
                check["severity"].as_str().expect("severity"),
                check["detail"].as_str().expect("detail")
            )
        })
        .collect();
    expected.sort();
    let mut recorded: Vec<String> = receipt["failures"]
        .as_array()
        .expect("failures")
        .iter()
        .map(|failure| failure.as_str().expect("failure text").to_owned())
        .collect();
    recorded.sort();
    assert_eq!(
        recorded, expected,
        "the failure list records every failing check and its detail unchanged, and nothing else"
    );
    assert_eq!(receipt["verdict"].as_str(), Some("red"));
    let passing = checks
        .iter()
        .find(|check| check["id"].as_str() == Some("P0-project"))
        .expect("P0-project check present");
    assert_eq!(passing["result"].as_str(), Some("pass"));
}

/// @verify=RCPT.3
#[test]
fn rcpt_3_only_receipt_files_are_written() {
    let run = cached_verifier_snapshot();
    assert_eq!(
        run.files,
        vec!["S00.json".to_owned()],
        "a verifier run writes only the project's receipt file in its evidence directory"
    );
    for key in REWORK_RECEIPTS {
        let path = repo_root().join(format!("docs/evidence/rework/{key}.json"));
        assert!(path.is_file(), "receipt path {key}");
        let receipt = read_json(&format!("docs/evidence/rework/{key}.json"));
        assert_receipt(&receipt, key);
    }
}

/// @verify=RCPT.4
#[test]
fn rcpt_4_verdict_table_names_every_failing_check() {
    let mut red = 0usize;
    for key in REWORK_RECEIPTS {
        let receipt = read_json(&format!("docs/evidence/rework/{key}.json"));
        assert_receipt(&receipt, key);
        let checks = receipt["checks"].as_array().expect("checks");
        let failures = receipt["failures"].as_array().expect("failures");
        if receipt["verdict"].as_str() == Some("red") {
            red += 1;
            assert!(
                !failures.is_empty(),
                "{key}: a red project names its failing checks"
            );
        }
        for check in checks
            .iter()
            .filter(|check| check["result"].as_str() == Some("fail"))
        {
            let id = check["id"].as_str().expect("check id");
            let severity = check["severity"].as_str().expect("check severity");
            let prefix = format!("{id} ({severity}):");
            assert!(
                failures.iter().any(|failure| failure
                    .as_str()
                    .is_some_and(|text| text.starts_with(&prefix))),
                "{key}: the verdict record names failing check {prefix}"
            );
        }
    }
    assert!(
        red >= 1,
        "the seven-project verdict record names a genuinely red project"
    );
}

/// @verify=RCPT.5
#[test]
fn rcpt_5_spec_v2_receipt_records_measured_verdict() {
    let receipt = read_json("docs/evidence/rework/SPEC-V2.json");
    assert_receipt(&receipt, "SPEC-V2");
    let verdict = receipt["verdict"].as_str().expect("verdict");
    assert!(
        verdict == "green" || verdict == "red",
        "the receipt carries a measured verdict, not a refusal: {verdict}"
    );
    assert!(
        receipt["checks"]
            .as_array()
            .is_some_and(|checks| !checks.is_empty()),
        "the receipt records the checks it measured"
    );
    assert!(
        receipt["snapshot"]["git_sha"]
            .as_str()
            .is_some_and(|sha| sha.len() == 40),
        "the receipt carries its measured snapshot provenance"
    );
}

/// @verify=RWG2.1
#[test]
fn rwg2_1_eighteen_artifact_instance_packages_closed() {
    // The design pack is a build output (`docs/design/data` carries only the tracked
    // `actions.json` and `issues.json` in a clean checkout), so the committed measurement from
    // the same nine owners — measured against the live record and the published pack — is the
    // static record of the standard audit's post-repair result.
    let measure = read_json("docs/evidence/architecture-links/2026-12-12-links.measure.json");
    assert_eq!(
        measure["schema"].as_str(),
        Some("architecture-links-measurement/v1"),
        "the committed architecture-links measurement schema"
    );
    let owners: Vec<&str> = measure["owners"]
        .as_array()
        .expect("the measured owner set")
        .iter()
        .map(|owner| owner.as_str().expect("an owner key"))
        .collect();
    let affected = ["S02", "DESIGN-PUBLISH", "P0", "SPEC-V2"];
    for owner in affected {
        assert!(
            owners.contains(&owner),
            "the measurement covers owner {owner}: {owners:?}"
        );
    }
    let ref_pre = measure["ref_pre"]["open_togaf_by_owner"]
        .as_object()
        .expect("the pre-fix per-owner package map");
    let mut eighteen: Vec<String> = Vec::new();
    for owner in affected {
        let open = ref_pre
            .get(owner)
            .and_then(Value::as_array)
            .unwrap_or_else(|| panic!("the pre-fix map records the open packages for {owner}"));
        for key in open {
            let key = key
                .as_str()
                .unwrap_or_else(|| panic!("{owner}: a package key string: {key}"));
            assert!(
                key.starts_with("std-togaf-architecture-artifact-instance"),
                "{owner}: the pre-fix package is an artefact-instance package: {key}"
            );
            eighteen.push(key.to_owned());
        }
    }
    assert_eq!(
        eighteen.len(),
        18,
        "the measurement names the eighteen open TOGAF artefact-instance packages: {eighteen:?}"
    );

    // Both post-repair halves report no open TOGAF artefact-instance package for any owner:
    // the live standard audit's recorded "no finding for any of the eighteen".
    for half in ["live_post", "ref_post"] {
        let open = measure[half]["open_togaf_by_owner"]
            .as_object()
            .unwrap_or_else(|| panic!("{half} carries the per-owner open package map"));
        assert!(
            open.is_empty(),
            "{half} still reports open TOGAF artefact-instance packages: {open:?}"
        );
    }
    assert_eq!(
        measure["ref_post"]["togaf_subject_verdict_agrees"].as_bool(),
        Some(true),
        "the pack's TOGAF subject verdict agrees with the live audit"
    );
    assert_eq!(
        measure["link_rows"]["all_present_in_post_snapshot"].as_bool(),
        Some(true),
        "every recorded link row is present in the post-fix snapshot"
    );
    assert!(
        measure["link_rows"]["written_2026_12_11"]
            .as_array()
            .is_some_and(|rows| !rows.is_empty()),
        "the committed measurement records the link rows"
    );

    // The committed re-issue receipt records the superseded duplicate row and its replacement
    // link, and the post-fix live snapshot reporting zero open artefact-instance packages.
    let reissue = read_json("docs/evidence/architecture-links/2026-12-12-reissue.measure.json");
    assert_eq!(
        reissue["v3"]["status"].as_str(),
        Some("superseded"),
        "the retired duplicate row is superseded"
    );
    let replacement = reissue["v3"]["superseded_by_id"]
        .as_str()
        .expect("the superseded row names its replacement");
    assert!(!replacement.is_empty(), "the replacement id is named");
    assert_eq!(
        reissue["v4"]["id"].as_str(),
        Some(replacement),
        "the replacement row is the project-scoped re-issue"
    );
    assert_eq!(
        reissue["link"]["kind"].as_str(),
        Some("derivation"),
        "the re-issue link records its kind"
    );
    assert!(
        reissue["link"]["id"]
            .as_str()
            .is_some_and(|id| !id.is_empty()),
        "the re-issue link records its id"
    );
    assert!(
        reissue["post"]["open_togaf_packages"]
            .as_array()
            .is_some_and(|rows| rows.is_empty()),
        "the post-fix live snapshot reports no open artefact-instance package"
    );

    let packages = read("docs/evidence/architecture-links/2026-12-12-packages.md");
    assert!(
        packages.contains("The nine owners' togaf counts are all zero."),
        "the committed receipt records every owner's TOGAF count at zero"
    );
    assert!(
        packages.contains("| live record, after the re-issue | **0** |"),
        "the committed receipt records the post-repair measurement of zero"
    );
}

/// @verify=RWG2.2
#[test]
fn rwg2_2_benefit_baseline_carries_evidence() {
    // The generated `docs/design/data/msp.json` pack is not committed; assemble the verifier
    // snapshot from the committed B1–B7 baseline inputs the rework recorded.
    let mut profiles = Vec::new();
    for index in 1..=7 {
        let input = read_json(&format!(
            "docs/evidence/record-w4/inputs/benefit-baseline-B{index}.json"
        ));
        profiles.push(json!({
            "id": input["id"].clone(),
            "baseline": input["baseline"].clone(),
        }));
    }
    let programme = json!({
        "programme": [{
            "id": "prog-1",
            "key": "PROG",
            "name": "Fixture programme",
        }],
        "projects": [{
            "id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
            "key": "P0",
            "name": "Programme definition",
            "programme_id": "prog-1",
            "status": "active",
            "meta": {"tranche": 0, "expected_outputs": [], "depends_on": []},
        }],
    });
    let msp = json!({
        "benefit_profiles": profiles,
        "tranches": [],
        "cadences": [],
        "benefit_measurements": [],
        "wbs_nodes": [],
    });
    let receipt = run_verifier_snapshot("P0", programme, msp);
    assert_receipt(&receipt, "P0");
    let checks = receipt["checks"].as_array().expect("checks");
    let baseline_check = checks
        .iter()
        .find(|check| check["id"].as_str() == Some("P0-benefit-baseline"))
        .expect("P0-benefit-baseline check present");
    assert_eq!(
        baseline_check["result"].as_str(),
        Some("pass"),
        "P0-benefit-baseline passes at the snapshot: {baseline_check}"
    );

    let benefit_id = "01a1e9de-4e4f-757e-a8c8-bf3522e5adcf";
    let baseline_input = read_json("docs/evidence/record-w4/inputs/benefit-baseline-B1.json");
    assert_eq!(baseline_input["id"].as_str(), Some(benefit_id));
    let baseline = &baseline_input["baseline"];
    assert_eq!(baseline["value"].as_f64(), Some(0.15861));
    assert_eq!(baseline["unit"].as_str(), Some("decisions per run"));
    for field in ["measured_at", "method", "evidence"] {
        assert!(
            !baseline[field].is_null(),
            "the profile baseline carries {field}"
        );
    }

    let readback = read_json("docs/evidence/benefits/u6-live-readback-2026-12-10.json");
    let reading = readback["measurements"]
        .as_array()
        .expect("the committed benefit measurements")
        .iter()
        .find(|measurement| {
            measurement["id"]
                .as_str()
                .is_some_and(|id| id.starts_with("01a2220c"))
                && measurement["benefit_id"].as_str() == Some(benefit_id)
                && measurement["kind"].as_str() == Some("baseline")
        })
        .expect("the recorded 01a2220c baseline measurement");
    assert_eq!(baseline["value"], reading["actual_value"]);
    assert_eq!(baseline["unit"], reading["unit"]);
    assert_eq!(baseline["method"], reading["method"]);
    assert_eq!(baseline["evidence"], reading["evidence"]);
    let measured_at = baseline["measured_at"].as_str().expect("measured_at");
    let reading_at = reading["measured_at"].as_str().expect("measured_at");
    assert!(
        reading_at.starts_with(measured_at),
        "the recorded measurement falls on the baseline date: {measured_at} vs {reading_at}"
    );
}

/// @verify=RWG2.3
#[test]
fn rwg2_3_four_receipts_measured_honestly() {
    for key in ["S02", "DESIGN-PUBLISH", "P0", "SPEC-V2"] {
        let receipt = read_json(&format!("docs/evidence/rework/{key}.json"));
        assert_receipt(&receipt, key);
        let checks = receipt["checks"].as_array().expect("checks");
        for suffix in ["artefact-standard", "rework"] {
            let id = format!("{key}-{suffix}");
            assert!(
                checks
                    .iter()
                    .any(|check| check["id"].as_str() == Some(id.as_str())),
                "{key}: receipt carries the {suffix} check"
            );
        }
    }
}

/// @verify=S13.PLAN.1
#[test]
fn s13_plan_1_items_13_and_14_measured_state() {
    let plan = read("docs/plans/slices/S13-n8n-engine.md");
    assert!(
        !plan.contains("Not blocked, not shipped"),
        "the old item-13 placeholder claim is gone"
    );
    let build_order = plan
        .split("## 6. Build order")
        .nth(1)
        .and_then(|rest| rest.split("## 7. Gate").next())
        .expect("§6 build order section");
    let lines: Vec<&str> = build_order.lines().collect();
    let pos13 = lines
        .iter()
        .position(|line| line.starts_with("13. "))
        .expect("item 13 present");
    let pos14 = lines
        .iter()
        .position(|line| line.starts_with("14. "))
        .expect("item 14 present");
    let end14 = lines[pos14 + 1..]
        .iter()
        .position(|line| line.trim().is_empty() || !line.starts_with(' '))
        .map_or(lines.len(), |offset| pos14 + 1 + offset);
    let item13 = lines[pos13..pos14].join("\n");
    let item14 = lines[pos14..end14].join("\n");
    for flow in [
        "flow.card-brief",
        "flow.card-note",
        "flow.document-revise",
        "blog.divergent_authoring",
    ] {
        assert!(
            item13.contains(flow),
            "item 13 names the shipped flow {flow}"
        );
    }
    assert!(
        item14.contains("retired at the 2026-11-12 public flip"),
        "item 14 records the recordings retired at the 2026-11-12 flip"
    );
    assert!(
        item13.contains("2026-11-10") || item14.contains("2026-11-10"),
        "the items cite the owner's 2026-11-10 decision"
    );
    assert!(
        item14.contains("docs/evidence/2026-11-10-plan-audit.md` line 17"),
        "the plan cites the owner's decision at the audit's line 17"
    );

    let audit = read("docs/evidence/2026-11-10-plan-audit.md");
    let line17 = audit.lines().nth(16).expect("audit line 17");
    assert!(
        line17.contains("Reauthoring all 348 old flows")
            && line17.contains("comparing old/new execution traces"),
        "line 17 is the owner's decision removing re-authoring and trace comparison: {line17}"
    );

    let catalogue = read("seed/processes/workflows/catalogue.yaml");
    for flow in [
        "flow.card-brief",
        "flow.card-note",
        "flow.document-revise",
        "blog.divergent_authoring",
    ] {
        assert!(
            catalogue.contains(&format!("key: {flow}")),
            "the workflow catalogue ships {flow}"
        );
    }
}

/// @verify=S13.SPEC.1
#[test]
fn s13_spec_1_spec_row_states_measured_engine() {
    let spec = read("docs/SPEC.md");
    let row = spec
        .lines()
        .find(|line| line.starts_with("| S13 |"))
        .expect("the S13 row in SPEC.md");
    assert!(
        !row.to_lowercase().contains("outstanding"),
        "the S13 row no longer claims delivered work is outstanding"
    );
    for needle in [
        "four typed flows",
        "flow.card-brief",
        "flow.card-note",
        "flow.document-revise",
        "blog.divergent_authoring",
        "trace_expect",
        "348",
        "parity/flow-dispositions.tsv",
        "2026-11-10",
        "2026-11-12",
    ] {
        assert!(row.contains(needle), "the S13 row names {needle}");
    }
    assert!(
        repo_root().join("crates/workflow/src/expect.rs").is_file(),
        "the trace-expect harness exists"
    );
    let ledger = read("parity/flow-dispositions.tsv");
    assert_eq!(
        ledger.lines().count(),
        348,
        "the disposition ledger carries the 348 rows"
    );
}

/// @verify=T12E.1
#[test]
fn t12e_1_unsupported_baseline_withdrawn_post_recorded() {
    let evidence = read("docs/plans/T12/evidence.md");
    assert!(
        evidence.contains("withdrawn as evidence"),
        "the correction withdraws the unsupported B-LOOP baseline"
    );
    assert!(
        evidence.contains("none contains a 10.0 h B-LOOP baseline"),
        "the document records that no committed blob carried the 10.0 h baseline"
    );
    for needle in [
        "01a24254-aa61-79ae-83fe-5e9671069ca9",
        "01a249be-43e0-7fd6-b9b7-e87836dadb71",
        "01a249be-4bfd-74b8-8bc5-4aaa434d58d6",
        "01a24255-5f16-77b0-babe-502652edd438",
        "34.51 h",
    ] {
        assert!(evidence.contains(needle), "the correction records {needle}");
    }
}

/// @verify=T12E.2
#[test]
fn t12e_2_sound_deltas_b8_b7_recorded() {
    let evidence = read("docs/plans/T12/evidence.md");
    for needle in [
        "B8",
        "01a21af9-cfcd-73ab-8eff-39cab33f7525",
        "0.0 → 59.0",
        "target 52",
        "01a23f7d-9cb6-7cc8-83c5-d039e092f6ac",
        "47209893212",
        "54f68ade537e5cd3fc63015c4e54ef6b94cfc706",
        "B7",
        "01a20c80-c0c3-7788-9cc2-bb18a102a2f7",
        "0.0 → 1.0",
        "01a2426b-4fcb-7bfc-ac2c-7378bf1e14c2",
        "01a24269-efc6-7a65-b3f4-99f093d53f90",
    ] {
        assert!(evidence.contains(needle), "the correction records {needle}");
    }
}

/// @verify=T12E.3
#[test]
fn t12e_3_build_docs_index_pin_and_check() {
    let script = r#"
import hashlib
import importlib.util
import json
import tempfile
from pathlib import Path

spec = importlib.util.spec_from_file_location("build_docs", "docs/design/scripts/build-docs.py")
bd = importlib.util.module_from_spec(spec)
spec.loader.exec_module(bd)
source = "docs/plans/T12/evidence.md"
published = {source: bd.output_rel(source)}
with tempfile.TemporaryDirectory() as td:
    root = Path(td)
    bd.PACK = root
    bd.OUT = root / "docs"
    bd.OUT.mkdir(parents=True)
    payload = bd.index([source], published)
    doc = payload["documents"][0]
    actual = hashlib.sha256((bd.ROOT / source).read_bytes()).hexdigest()
    assert doc["sha256"] == actual, "index pin does not carry the source sha"
    assert doc["path"] == "docs/plans/T12/evidence.html", doc["path"]
    bd.write_index(payload, bd.OUT)
    target = bd.PACK / doc["path"]
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text("<html>ok</html>", encoding="utf-8")
    assert bd.check([source], published) == 0, "check passes after regenerate"
    payload["documents"][0]["sha256"] = "0" * 64
    (bd.OUT / "documents.json").write_text(json.dumps(payload), encoding="utf-8")
    assert bd.check([source], published) == 1, "check fails on a stale pin"
print("T12E.3 ok")
"#;
    let stdout = run_python_ok(&["-I", "-c", script]);
    assert!(
        stdout.contains("check-docs: 1 sources, 0 failure(s)"),
        "the build-docs check passes the regenerated index: {stdout}"
    );
    assert!(stdout.contains("T12E.3 ok"), "{stdout}");
}

/// @verify=seed-def-adm-phase-optional
#[test]
fn seed_def_adm_phase_optional() {
    let deferred: ProjectDefinition =
        serde_json::from_str(r#"{"programme_stage":"delivery"}"#).expect("a deferred phase parses");
    assert_eq!(deferred.adm_phase, None);
    assert_eq!(deferred.programme_stage, "delivery");
}

/// @verify=seed-def-adm-phase-present
#[test]
fn seed_def_adm_phase_present() {
    let assigned: ProjectDefinition =
        serde_json::from_str(r#"{"adm_phase":"G","programme_stage":"capability"}"#)
            .expect("an assigned phase parses");
    assert_eq!(assigned.adm_phase.as_deref(), Some("G"));
    assert_eq!(assigned.programme_stage, "capability");
}

/// @verify=seed-def-embedded-parses
#[test]
fn seed_def_embedded_parses() {
    let definition = definition_export().expect("the embedded definition parses");
    assert_eq!(definition.version, 1);
    assert_eq!(definition.projects.len(), 86);
    let blog = definition
        .projects
        .get("BLOG-PROGRAMME")
        .expect("BLOG-PROGRAMME is a definition project");
    assert_eq!(blog.adm_phase, None);
    assert!(
        definition
            .projects
            .values()
            .any(|project| project.adm_phase.as_deref() == Some("G")),
        "the definition also carries an assigned ADM phase"
    );

    let committed = read_json("seed/programme-definition.json");
    assert_eq!(committed["version"].as_u64(), Some(1));
    assert_eq!(
        committed["projects"]
            .as_object()
            .map(|projects| projects.len()),
        Some(86)
    );
}
