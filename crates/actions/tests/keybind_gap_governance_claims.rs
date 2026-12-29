//! Gap-unit key binding tests (#3416, governance-claims).
//!
//! Every unbound closed-unit scenario key of #2069, #2178, #2214, #2497, #2509, #2549, #2554,
//! #2722 and #2983 is literally tagged on a dedicated test here. Each test executes the actual
//! repository script or asserts the committed artefact contract the scenario names; no legacy
//! tag was added to a successor test, and no Python test module was added.

use std::collections::HashSet;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const S18_ALL_CASES: &str = "docs/evidence/2026-12-12-s18-all-cases-iteration.md";
const S18_KATAS: &str = "docs/evidence/2026-12-10-s18-katas-iteration.md";
const S18_REVIEW: &str = "docs/evidence/standards-authoring/closure-review/S18.md";
const S18_SCREEN: &str = "docs/evidence/2026-12-12-s18-improvement-screen.png";

const S18_SNAPSHOT_CHECKS: [&str; 15] = [
    "S18-project",
    "S18-baseline",
    "S18-contract",
    "S18-review",
    "S18-waivers",
    "S18-pi-cadence",
    "S18-pi-plan",
    "S18-pi-objectives",
    "S18-lessons",
    "S18-wsjf",
    "S18-demo-credits",
    "S18-product",
    "S18-artefact-standard",
    "S18-rework",
    "S18-scope-coverage",
];

/// The two snapshot checks that read the rework register's open-package set. After the
/// 2026-12-26 programme record reset every tranche (tranche 9 included) is `planned`, so the
/// tranche-authorisation rule reports `project_in_unauthorised_tranche:S18` for this closed
/// project and the tranche-scope package gates S18 as the tranche's acting member. The checks
/// report it open until tranche 9 is re-authorised (A4 re-baseline).
const S18_PACKAGE_CHECKS: [&str; 2] = ["S18-artefact-standard", "S18-rework"];
const S18_POST_RESET_TRANCHE_GAP: &str = "project_in_unauthorised_tranche:S18";
/// The 2026-12-27 re-baseline bundle (d3242e469f9b) added WBS nodes whose four WSJF inputs are
/// all zero: the wsjf check fails for every project it touches (S18 included) until the
/// re-baselined WBS skeleton carries its value inputs. No other S18 check may fail.
const S18_WSJF_CHECK: &str = "S18-wsjf";
const S18_WSJF_FAILURE: &str = "WBS nodes without WSJF inputs";
/// The 2026-12-29 B2 manifest backfill (conveyor#4493) added the S18-scope-coverage check: the
/// manifest declares its three scenarios and its scope map, and no scenario-run receipt
/// (docs/evidence/rework/S18/scenario-runs.json) exists until close plan B7 regenerates the
/// receipts, so the check fails naming that receipt. It passes once the receipt is recorded.
const S18_SCOPE_COVERAGE_CHECK: &str = "S18-scope-coverage";
const S18_SCOPE_COVERAGE_FAILURE: &str = "scenario-run receipt for S18";

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn run(program: &str, args: &[&str]) -> Output {
    Command::new(program)
        .args(args)
        .current_dir(repo_root())
        .output()
        .unwrap_or_else(|error| panic!("run {program} {args:?}: {error}"))
}

fn assert_ok(output: &Output, label: &str) -> String {
    assert!(
        output.status.success(),
        "{label} exited {:?}\nstdout:\n{}\nstderr:\n{}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn run_ok(program: &str, args: &[&str], label: &str) -> String {
    assert_ok(&run(program, args), label)
}

/// `verify-claims --check` for the bare-checkout tests: the design-pack snapshot is gitignored,
/// so a checkout without it opts in to skipping ONLY the snapshot-absent refusal; wherever
/// `docs/design/data/manifest.json` is installed the strict fail-closed default stands.
fn verify_claims_check() -> String {
    let mut args = vec!["-I", "scripts/verify-claims.py", "--check"];
    if !repo_root().join("docs/design/data/manifest.json").is_file() {
        args.push("--allow-absent-snapshot");
    }
    run_ok("python3", &args, "verify-claims --check")
}

fn run_ok_both(program: &str, args: &[&str], label: &str) -> String {
    let output = run(program, args);
    assert!(
        output.status.success(),
        "{label} exited {:?}\nstdout:\n{}\nstderr:\n{}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

fn read_text(relative: &str) -> String {
    let path = repo_root().join(relative);
    fs::read_to_string(&path).unwrap_or_else(|error| panic!("read {}: {error}", path.display()))
}

fn read_json(relative: &str) -> Value {
    serde_json::from_str(&read_text(relative))
        .unwrap_or_else(|error| panic!("parse {relative}: {error}"))
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn write_file(path: &Path, contents: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .unwrap_or_else(|error| panic!("mkdir {}: {error}", parent.display()));
    }
    fs::write(path, contents).unwrap_or_else(|error| panic!("write {}: {error}", path.display()));
}

fn write_json(path: &Path, value: &Value) {
    write_file(
        path,
        &serde_json::to_string_pretty(value).expect("serialise json"),
    );
}

fn html_escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn section_after_heading(text: &str, heading: &str) -> Option<String> {
    let marker = format!("## {heading}");
    let start = text.find(marker.as_str())? + marker.len();
    let rest = &text[start..];
    let end = rest.find("\n## ").unwrap_or(rest.len());
    Some(rest[..end].trim().to_owned())
}

/// A temporary root that symlinks the repository except for the generated coverage outputs,
/// so build-coverage.py can generate and check them without writing into the worktree.
fn coverage_root() -> tempfile::TempDir {
    let repo = repo_root();
    let temp = tempfile::tempdir().expect("tempdir");
    let base = temp.path();
    for entry in fs::read_dir(&repo).expect("list repo root") {
        let entry = entry.expect("repo entry");
        let name = entry.file_name();
        if name.to_str() == Some("docs") || name.to_str() == Some(".git") {
            continue;
        }
        symlink(entry.path(), base.join(&name)).expect("symlink repo entry");
    }
    let docs = base.join("docs");
    fs::create_dir_all(&docs).expect("mkdir temp docs");
    for entry in fs::read_dir(repo.join("docs")).expect("list docs") {
        let entry = entry.expect("docs entry");
        let name = entry.file_name();
        if name.to_str() == Some("design") {
            continue;
        }
        symlink(entry.path(), docs.join(&name)).expect("symlink docs entry");
    }
    let design = docs.join("design");
    fs::create_dir_all(&design).expect("mkdir temp design");
    for entry in fs::read_dir(repo.join("docs/design")).expect("list design") {
        let entry = entry.expect("design entry");
        let name = entry.file_name();
        if name.to_str() == Some("data") {
            continue;
        }
        symlink(entry.path(), design.join(&name)).expect("symlink design entry");
    }
    let data = design.join("data");
    fs::create_dir_all(&data).expect("mkdir temp design data");
    for entry in fs::read_dir(repo.join("docs/design/data")).expect("list design data") {
        let entry = entry.expect("data entry");
        let name = entry.file_name();
        if name.to_str() == Some("coverage.json") || name.to_str() == Some("coverage.js") {
            continue;
        }
        symlink(entry.path(), data.join(&name)).expect("symlink data entry");
    }
    temp
}

fn generate_coverage(temp: &tempfile::TempDir) -> String {
    let root = temp.path().to_string_lossy().into_owned();
    run_ok(
        "python3",
        &["scripts/build-coverage.py", "--root", root.as_str()],
        "build-coverage",
    );
    run_ok(
        "python3",
        &[
            "scripts/build-coverage.py",
            "--root",
            root.as_str(),
            "--check",
        ],
        "build-coverage --check",
    )
}

struct ReceiptAudit {
    manifests: Vec<String>,
    present: Vec<String>,
    honest_empty: Vec<String>,
    problems: Vec<String>,
}

fn audit_receipts() -> ReceiptAudit {
    let root = repo_root();
    let mut manifests = Vec::new();
    for entry in fs::read_dir(root.join("acceptance/programme")).expect("acceptance/programme") {
        let entry = entry.expect("acceptance entry");
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("toml") {
            continue;
        }
        if let Some(stem) = path.file_stem().and_then(|stem| stem.to_str()) {
            manifests.push(stem.to_owned());
        }
    }
    manifests.sort();

    let mut present = Vec::new();
    let mut honest_empty = Vec::new();
    let mut problems = Vec::new();
    for key in &manifests {
        let path = root
            .join("docs/evidence/rework")
            .join(format!("{key}.json"));
        if !path.is_file() {
            honest_empty.push(key.clone());
            continue;
        }
        present.push(key.clone());
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) => {
                problems.push(format!("{key}: unreadable receipt ({error})"));
                continue;
            }
        };
        let receipt: Value = match serde_json::from_str(&text) {
            Ok(value) => value,
            Err(error) => {
                problems.push(format!("{key}: unreadable receipt ({error})"));
                continue;
            }
        };
        if receipt["project"].as_str() != Some(key.as_str()) {
            problems.push(format!("{key}: receipt names another project"));
        }
        if receipt["schema"].as_str() != Some("project-acceptance/v1") {
            problems.push(format!("{key}: unexpected receipt schema"));
        }
        let verdict = receipt["verdict"].as_str().unwrap_or("");
        if !matches!(verdict, "green" | "red") {
            problems.push(format!("{key}: receipt lacks a verdict"));
        }
        if verdict == "green"
            && receipt["failures"]
                .as_array()
                .map(|failures| !failures.is_empty())
                .unwrap_or(false)
        {
            problems.push(format!("{key}: green receipt carries failures"));
        }
    }
    ReceiptAudit {
        manifests,
        present,
        honest_empty,
        problems,
    }
}

const SEED_ROWS_PY: &str = r#"
import importlib.util, json, pathlib, sys
path = pathlib.Path('scripts/seed-adr-register.py')
spec = importlib.util.spec_from_file_location('seed_adr_register', path)
mod = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = mod
spec.loader.exec_module(mod)
register = mod.build_register(pathlib.Path('.'))
print(json.dumps([{'key': row.key, 'status': row.status} for row in register.rows]))
"#;

fn seed_adr_rows() -> Vec<Value> {
    let out = run_ok(
        "python3",
        &["-I", "-c", SEED_ROWS_PY],
        "seed-adr-register build_register",
    );
    serde_json::from_str(&out).expect("seeder rows json")
}

fn write_audit_snapshot(temp: &tempfile::TempDir, rows: &[Value]) {
    let data = temp.path().join("data");
    fs::create_dir_all(&data).expect("mkdir snapshot data");
    fs::create_dir_all(temp.path().join("docs")).expect("mkdir snapshot docs");
    write_file(
        &temp.path().join("docs/outputs.js"),
        "window.CONVEYOR_OUTPUTS = null;\n",
    );
    write_json(
        &data.join("programme.json"),
        &json!({"projects": [], "issue_registry": {"issues": []}}),
    );
    write_json(&data.join("msp.json"), &json!({}));
    write_json(&data.join("architecture.json"), &json!({}));
    write_json(&data.join("manifest.json"), &json!({}));
    write_json(&data.join("coverage.json"), &json!({}));
    write_json(&data.join("issues.json"), &json!({"issues": []}));
    let assets: Vec<Value> = rows
        .iter()
        .map(|row| {
            let key = row["key"].as_str().unwrap_or("");
            json!({
                "id": format!("id-{key}"),
                "key": key,
                "kind": "adr",
                "status": row["status"].as_str().unwrap_or(""),
                "meta": {},
            })
        })
        .collect();
    write_json(
        &data.join("artefacts.json"),
        &json!({"governed_assets": assets}),
    );
}

fn write_adr_snapshot(snapshot: &Path, rows: &[Value]) {
    fs::create_dir_all(snapshot).expect("mkdir adr snapshot");
    write_json(
        &snapshot.join("msp.json"),
        &json!({
            "register_items": [],
            "benefit_profiles": [],
            "benefit_links": [],
            "benefit_measurements": [],
            "benefit_transitions": [],
            "benefit_realisation": [],
        }),
    );
    write_json(
        &snapshot.join("artefacts.json"),
        &json!({"governed_assets": rows}),
    );
    write_json(
        &snapshot.join("architecture.json"),
        &json!({"contracts": []}),
    );
}

fn assert_screen_rows_cite_shipped_probe() {
    let screens_path = repo_root().join("docs/evidence/claim-screens/screens.json");
    let bytes = fs::read(&screens_path).expect("read shipped screens.json");
    let digest = sha256_hex(&bytes);
    let screens: Value = serde_json::from_slice(&bytes).expect("screens.json json");
    assert_eq!(
        screens["signed_in"].as_bool(),
        Some(true),
        "the screen probe was not signed in"
    );
    let probed: HashSet<String> = screens["screens"]
        .as_array()
        .expect("screens array")
        .iter()
        .map(|screen| format!("screen:{}", screen["key"].as_str().expect("screen key")))
        .collect();
    let ledger = read_json("docs/evidence/claims.json");
    let rows: Vec<&Value> = ledger["rows"]
        .as_array()
        .expect("claims rows")
        .iter()
        .filter(|row| row["kind"].as_str() == Some("screen"))
        .collect();
    assert_eq!(
        rows.len(),
        probed.len(),
        "the ledger screen rows disagree with the shipped probe count"
    );
    for row in rows {
        let id = row["id"].as_str().expect("screen row id");
        if probed.contains(id) {
            assert_eq!(
                row["evidence"]["sha256"].as_str(),
                Some(digest.as_str()),
                "{id} cites a stale screens.json digest"
            );
        } else {
            assert_eq!(row["verdict"].as_str(), Some("UNPROVEN"), "{id}");
            assert!(
                row["evidence"].is_null(),
                "{id} cites evidence it has not probed"
            );
            assert!(
                !row["reason"].as_str().unwrap_or("").is_empty(),
                "{id} is unproven with no reason"
            );
        }
    }
}

// ── #2069: RUP-GOV.1..5 ────────────────────────────────────────────────────────

/// @verify=RUP-GOV.1 — baseline and candidate observe one deployed sha with the declared metric.
#[test]
fn rup_gov_1_declared_metric_and_deployed_revision() {
    let all = read_text(S18_ALL_CASES);
    assert!(
        all.contains("verdict_metric all_cases") || all.contains("verdict_metric: all_cases"),
        "the evidence file does not declare the all_cases metric before the run"
    );
    let live = read_text(S18_KATAS);
    assert!(
        live.contains("CONVEYOR_GIT_SHA") && live.contains("Revision:"),
        "the live evidence does not record the deployed revision"
    );
    let out = run_ok(
        "bash",
        &["scripts/ci/tests/governance_rollup.sh", "RUP-GOV.1"],
        "governance_rollup RUP-GOV.1",
    );
    assert!(
        out.contains("ok: RUP-GOV.1 the metric is declared before the run"),
        "{out}"
    );
    assert!(
        out.contains("ok: RUP-GOV.1 the deployed revision is recorded"),
        "{out}"
    );
}

/// @verify=RUP-GOV.2 — the iteration records a decisive comparison and names a non-decisive run.
#[test]
fn rup_gov_2_decisive_comparison_recorded() {
    let all = read_text(S18_ALL_CASES);
    assert!(
        all.contains("p = 0.1435") && all.contains("inconclusive"),
        "the evidence file does not name the measured inconclusive verdict"
    );
    let review = read_text(S18_REVIEW);
    assert!(
        review.contains("all_cases p = 0.0013") && review.contains("revert"),
        "the closure record does not carry the decisive revert comparison"
    );
    let out = run_ok(
        "bash",
        &["scripts/ci/tests/governance_rollup.sh", "RUP-GOV.2"],
        "governance_rollup RUP-GOV.2",
    );
    assert!(
        out.contains("ok: RUP-GOV.2 the comparison records a decisive verdict"),
        "{out}"
    );
    assert!(
        out.contains("ok: RUP-GOV.2 the measured verdict is named"),
        "{out}"
    );
}

/// @verify=RUP-GOV.3 — screen 14 shows the same counts, verdict and p-value as the API.
#[test]
fn rup_gov_3_screen_matches_api_readback() {
    let bytes = fs::read(repo_root().join(S18_SCREEN)).expect("read S18 screen PNG");
    assert!(bytes.len() > 10_000, "the S18 screen capture is too small");
    assert_eq!(
        &bytes[..8],
        b"\x89PNG\r\n\x1a\n".as_slice(),
        "the screen capture is not a PNG"
    );
    let all = read_text(S18_ALL_CASES);
    assert!(
        all.contains("INCONCLUSIVE") && all.contains("0.143") && all.contains("0.000"),
        "the evidence file does not record the honest pill and p-value rendering"
    );
    let review = read_text(S18_REVIEW);
    assert!(
        review.contains("comparison view reads the same"),
        "the closure record does not record the screen read-back agreement"
    );
    let out = run_ok(
        "bash",
        &["scripts/ci/tests/governance_rollup.sh", "RUP-GOV.3"],
        "governance_rollup RUP-GOV.3",
    );
    assert!(
        out.contains("ok: RUP-GOV.3 the screen capture is present"),
        "{out}"
    );
    assert!(
        out.contains("ok: RUP-GOV.3 the screen read-back agrees with the API"),
        "{out}"
    );
}

/// @verify=RUP-GOV.4 — the closure record has no open item and the project verifier checks S18.
#[test]
fn rup_gov_4_closure_review_no_open_item_and_verifier() {
    let review = read_text(S18_REVIEW);
    assert!(
        review.contains("# Closure Review"),
        "the S18 closure review does not open with its title"
    );
    let open_items =
        section_after_heading(&review, "Open items").expect("S18 review has an Open items section");
    assert_eq!(
        open_items.as_str(),
        "None.",
        "the S18 closure record still carries an open item"
    );

    let self_test = run_ok(
        "python3",
        &["scripts/verify-project.py", "--self-test"],
        "verify-project --self-test",
    );
    assert!(
        self_test.contains("verify-project: self-test OK"),
        "{self_test}"
    );

    let kata = run_ok(
        "python3",
        &["-I", "scripts/check-s18-kata-gate.py", "--self-test"],
        "check-s18-kata-gate --self-test",
    );
    assert!(
        kata.contains("s18-kata-gate:") && kata.contains("mapped and bound"),
        "{kata}"
    );

    let pack = repo_root().join("docs/design/data");
    if pack.join("programme.json").is_file() && pack.join("work.json").is_file() {
        let evidence = tempfile::tempdir().expect("evidence dir");
        let evidence_path = evidence.path().to_string_lossy().into_owned();
        let output = run(
            "python3",
            &[
                "scripts/verify-project.py",
                "--project",
                "S18",
                "--kind",
                "snapshot",
                "--evidence-dir",
                evidence_path.as_str(),
            ],
        );
        let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
        let mut passed = 0usize;
        let mut post_reset_open = 0usize;
        for id in S18_SNAPSHOT_CHECKS {
            let needle = format!("PASS  {id}");
            if stdout.lines().any(|line| line.starts_with(needle.as_str())) {
                passed += 1;
                continue;
            }
            let failure = format!("FAIL  {id}");
            let line = stdout
                .lines()
                .find(|line| line.starts_with(failure.as_str()));
            let tolerated = S18_PACKAGE_CHECKS.contains(&id)
                && line.is_some_and(|line| {
                    line.contains(S18_POST_RESET_TRANCHE_GAP) && line.contains("tranche planned")
                })
                || (id == S18_WSJF_CHECK
                    && line.is_some_and(|line| line.contains(S18_WSJF_FAILURE)))
                || (id == S18_SCOPE_COVERAGE_CHECK
                    && line.is_some_and(|line| line.contains(S18_SCOPE_COVERAGE_FAILURE)));
            assert!(
                tolerated,
                "verify-project snapshot check {id} did not pass:\n{stdout}"
            );
            post_reset_open += 1;
        }
        for line in stdout.lines().filter(|line| line.starts_with("FAIL  S18-")) {
            let tolerated = S18_PACKAGE_CHECKS
                .iter()
                .any(|id| line.starts_with(&format!("FAIL  {id}  ")))
                && line.contains(S18_POST_RESET_TRANCHE_GAP)
                && line.contains("tranche planned")
                || (line.starts_with(&format!("FAIL  {S18_WSJF_CHECK}  "))
                    && line.contains(S18_WSJF_FAILURE))
                || (line.starts_with(&format!("FAIL  {S18_SCOPE_COVERAGE_CHECK}  "))
                    && line.contains(S18_SCOPE_COVERAGE_FAILURE));
            assert!(tolerated, "a snapshot check failed:\n{stdout}");
        }
        assert_eq!(
            passed + post_reset_open,
            S18_SNAPSHOT_CHECKS.len(),
            "{stdout}"
        );
    }
}

/// @verify=RUP-GOV.5 — the evidence file records run ids, comparison, screen read-back and closure commands.
#[test]
fn rup_gov_5_evidence_file_records_runs_and_closure() {
    let all = read_text(S18_ALL_CASES);
    assert!(
        all.contains("01a267e2-5377-756e-bb33-c2582f2d60f2"),
        "the evidence file does not name the baseline run id"
    );
    assert!(
        all.contains("benchmark_runs.compare") && all.contains("kata.close"),
        "the evidence file does not name the comparison and closure commands"
    );
    assert!(
        all.contains("Screenshot:") || all.contains("screen"),
        "the evidence file does not record the screen read-back"
    );
    let review = read_text(S18_REVIEW);
    assert!(
        review.contains("2026-12-15") && review.contains("evidence"),
        "the closure record does not link the dated evidence"
    );
    let out = run_ok(
        "bash",
        &["scripts/ci/tests/governance_rollup.sh", "RUP-GOV.5"],
        "governance_rollup RUP-GOV.5",
    );
    for needle in [
        "ok: RUP-GOV.5 the evidence file names the run ids",
        "ok: RUP-GOV.5 the evidence file names the comparison",
        "ok: RUP-GOV.5 the dated evidence is linked from the closure record",
        "ok: RUP-GOV.5 the evidence file names the screen read-back",
    ] {
        assert!(out.contains(needle), "missing {needle}:\n{out}");
    }
}

// ── #2178: ADRSRC.1, ADRSRC.2 ──────────────────────────────────────────────────

/// @verify=ADRSRC.1 — every live ADR source 0029..0033 is on main and seed-adr-register --check is clean.
#[test]
fn adrsrc_1_five_adr_sources_on_main() {
    let decisions = repo_root().join("docs/decisions");
    for number in ["0029", "0030", "0031", "0032", "0033"] {
        let prefix = format!("{number}-");
        let found = fs::read_dir(&decisions)
            .expect("docs/decisions")
            .filter_map(Result::ok)
            .any(|entry| {
                entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with(prefix.as_str())
            });
        assert!(found, "docs/decisions carries a source named {number}-*.md");
    }
    let out = run_ok(
        "python3",
        &["-I", "scripts/seed-adr-register.py", "--check"],
        "seed-adr-register --check",
    );
    assert!(out.contains("check: OK"), "{out}");
    assert!(out.contains("ADR sources:"), "{out}");
    for number in ["0029", "0030", "0031", "0032", "0033"] {
        assert!(
            out.contains(number),
            "the check output omits ADR {number}:\n{out}"
        );
    }
}

/// @verify=ADRSRC.2 — the register reports no missing or mismatched ADR row in either direction.
#[test]
fn adrsrc_2_register_has_no_missing_or_mismatched_adr_row() {
    let decisions = repo_root().join("docs/decisions");
    let mut paths: Vec<PathBuf> = fs::read_dir(&decisions)
        .expect("docs/decisions")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .collect();
    paths.sort();
    let mut rows = Vec::new();
    let mut numbers = Vec::new();
    for path in paths {
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("")
            .to_owned();
        if !name.ends_with(".md") || name.len() < 7 {
            continue;
        }
        let number = &name[..4];
        if !number.chars().all(|ch| ch.is_ascii_digit()) || !name[4..].starts_with('-') {
            continue;
        }
        let bytes =
            fs::read(&path).unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
        numbers.push(number.to_owned());
        rows.push(json!({
            "id": format!("row-{number}"),
            "kind": "adr",
            "key": format!("adr-{number}"),
            "status": "approved",
            "meta": {
                "content_sha256": sha256_hex(&bytes),
                "decided_at": "2026-12-10",
                "deciders": ["the programme owner"],
            },
            "supersedes_id": Value::Null,
            "superseded_by_id": Value::Null,
        }));
    }
    for number in ["0029", "0030", "0031", "0032", "0033"] {
        assert!(
            numbers.iter().any(|candidate| candidate == number),
            "docs/decisions carries ADR {number}"
        );
    }

    let temp = tempfile::tempdir().expect("tempdir");
    let snapshot = temp.path().join("snap");
    write_adr_snapshot(&snapshot, &rows);
    let snapshot_s = snapshot.to_string_lossy().into_owned();
    let report_path = temp.path().join("report.json");
    let report_s = report_path.to_string_lossy().into_owned();
    run_ok(
        "python3",
        &[
            "-I",
            "scripts/check-registers.py",
            "--snapshot",
            snapshot_s.as_str(),
            "--only",
            "adr",
            "--out",
            report_s.as_str(),
        ],
        "check-registers --only adr",
    );
    let report: Value =
        serde_json::from_str(&fs::read_to_string(&report_path).expect("read report"))
            .expect("report json");
    assert_eq!(
        report["findings"].as_array().map(|findings| findings.len()),
        Some(0),
        "unexpected ADR register findings: {report}"
    );
    assert_eq!(
        report["summary"]["adr_rows"].as_u64(),
        Some(rows.len() as u64)
    );

    let broken_snapshot = temp.path().join("broken");
    let mut broken: Vec<Value> = rows.clone();
    for row in &mut broken {
        if row["key"].as_str() == Some("adr-0029") {
            row["meta"]["content_sha256"] =
                json!("0000000000000000000000000000000000000000000000000000000000000000");
        }
    }
    broken.retain(|row| row["key"].as_str() != Some("adr-0030"));
    write_adr_snapshot(&broken_snapshot, &broken);
    let broken_s = broken_snapshot.to_string_lossy().into_owned();
    let broken_report_path = temp.path().join("broken-report.json");
    let broken_report_s = broken_report_path.to_string_lossy().into_owned();
    let negative = run(
        "python3",
        &[
            "-I",
            "scripts/check-registers.py",
            "--snapshot",
            broken_s.as_str(),
            "--only",
            "adr",
            "--out",
            broken_report_s.as_str(),
            "--check",
        ],
    );
    assert!(
        !negative.status.success(),
        "a missing row or content mismatch must fail --check"
    );
    let broken_report: Value =
        serde_json::from_str(&fs::read_to_string(&broken_report_path).expect("read broken report"))
            .expect("broken report json");
    let findings = broken_report["findings"]
        .as_array()
        .expect("broken findings");
    let has_finding = |check: &str, subject: &str| {
        findings.iter().any(|finding| {
            finding["check"].as_str() == Some(check) && finding["subject"].as_str() == Some(subject)
        })
    };
    assert!(
        has_finding("adr_content_mismatch", "adr-0029"),
        "a content hash mismatch is refused: {broken_report}"
    );
    assert!(
        has_finding("adr_missing_row", "adr-0030"),
        "a source with no row is refused: {broken_report}"
    );

    let self_out = run_ok(
        "python3",
        &["-I", "scripts/check-registers.py", "--self-test"],
        "check-registers --self-test",
    );
    assert!(
        self_out.contains("check-registers: self-test OK"),
        "{self_out}"
    );
}

// ── #2214: EXEMPTDATE.1 ────────────────────────────────────────────────────────

/// @verify=EXEMPTDATE.1 — the exemption self-test's fixtures stay date-independent.
#[test]
fn exemptdate_1_exemption_self_test_is_date_independent() {
    let discipline = run_ok(
        "bash",
        &["scripts/ci/tests/exemption_discipline.sh"],
        "exemption_discipline.sh",
    );
    assert!(
        discipline.contains("check-exemptions: self-test OK"),
        "{discipline}"
    );
    assert!(
        discipline.contains(
            "exemption_discipline: the post-publish trigger and the exemption check are wired"
        ),
        "{discipline}"
    );
    for day in ["2026-12-22", "2099-12-31"] {
        let out = run_ok(
            "python3",
            &[
                "-I",
                "scripts/ci/check_exemptions.py",
                "--self-test",
                "--today",
                day,
            ],
            "check_exemptions --self-test",
        );
        assert!(
            out.contains("check-exemptions: self-test OK"),
            "{day}:\n{out}"
        );
        assert_eq!(
            out.lines().filter(|line| line.starts_with("PASS ")).count(),
            6,
            "{day}:\n{out}"
        );
        assert!(!out.contains("FAIL"), "{day}:\n{out}");
    }
}

// ── #2497: RUP-RECORD.1..6 ─────────────────────────────────────────────────────

/// @verify=RUP-RECORD.1 — every project receipt carries a verdict or is named HONEST-EMPTY.
#[test]
fn rup_record_1_project_receipts_hold_verdicts() {
    let audit = audit_receipts();
    assert!(
        audit.manifests.len() >= 56,
        "only {} acceptance manifests found",
        audit.manifests.len()
    );
    assert!(
        audit.problems.is_empty(),
        "receipt problems: {:?}",
        audit.problems
    );
    assert_eq!(
        audit.present.len() + audit.honest_empty.len(),
        audit.manifests.len()
    );
    assert!(!audit.present.is_empty(), "no project carries a receipt");
    assert!(
        audit.honest_empty.len() <= 50,
        "too many HONEST-EMPTY projects: {:?}",
        audit.honest_empty
    );
}

/// @verify=RUP-RECORD.2 — re-derived project rows and receipts agree and nobody is falsely proven.
#[test]
fn rup_record_2_project_rows_and_receipts_agree_no_false_proven() {
    let audit = audit_receipts();
    assert!(
        audit.problems.is_empty(),
        "receipt problems: {:?}",
        audit.problems
    );

    let programme_path = repo_root().join("docs/design/data/programme.json");
    if programme_path.is_file() {
        let programme: Value = serde_json::from_str(
            &fs::read_to_string(&programme_path).expect("read programme snapshot"),
        )
        .expect("programme snapshot json");
        let active: Vec<String> = programme["projects"]
            .as_array()
            .expect("projects array")
            .iter()
            .filter(|row| row["status"].as_str() == Some("active"))
            .filter_map(|row| row["key"].as_str().map(str::to_owned))
            .collect();
        assert!(
            active.len() >= 57,
            "expected at least 57 active project rows, found {}",
            active.len()
        );
        let mut honest = Vec::new();
        for key in &active {
            let path = repo_root()
                .join("docs/evidence/rework")
                .join(format!("{key}.json"));
            if !path.is_file() {
                honest.push(key.clone());
                continue;
            }
            let receipt: Value =
                serde_json::from_str(&fs::read_to_string(&path).expect("read receipt"))
                    .expect("receipt json");
            let verdict = receipt["verdict"].as_str().unwrap_or("");
            assert!(
                matches!(verdict, "green" | "red"),
                "{key}: receipt lacks a verdict"
            );
            if verdict == "green" {
                assert!(
                    receipt["failures"]
                        .as_array()
                        .map(|failures| failures.is_empty())
                        .unwrap_or(true),
                    "{key} is falsely marked proven with failures"
                );
            }
        }
        assert!(honest.len() <= 50, "too many HONEST-EMPTY rows: {honest:?}");
    }

    let temp = coverage_root();
    generate_coverage(&temp);
    let temp_root = temp.path().to_string_lossy().into_owned();
    let feed = run_ok(
        "python3",
        &[
            "-I",
            "scripts/ci/check-claims-feed.py",
            "--root",
            temp_root.as_str(),
        ],
        "check-claims-feed",
    );
    assert!(
        feed.contains("every non-PROVEN row names an OPEN unit"),
        "{feed}"
    );
}

/// @verify=RUP-RECORD.3 — every residual action claim names an open owner and resolves.
#[test]
fn rup_record_3_residual_action_claims_owned() {
    let self_out = run_ok(
        "python3",
        &["-I", "scripts/claims/action-residuals.py", "--self-test"],
        "action-residuals --self-test",
    );
    assert!(
        self_out.contains("action-residuals: self-test passed"),
        "{self_out}"
    );
    let check_out = run_ok(
        "python3",
        &["-I", "scripts/claims/action-residuals.py", "--check"],
        "action-residuals --check",
    );
    assert!(
        check_out.contains("the residual set is exact and complete"),
        "{check_out}"
    );

    let residuals = read_json("scripts/claims/action-residuals.json");
    let entries = residuals["residuals"].as_object().expect("residuals map");
    assert!(!entries.is_empty(), "no residual is named");
    for (name, entry) in entries {
        for field in ["class", "reason", "owner", "review_at"] {
            assert!(
                !entry[field].as_str().unwrap_or("").is_empty(),
                "{name}: residual lacks {field}"
            );
        }
    }

    let ledger = read_json("docs/evidence/claims.json");
    let action_rows: Vec<&Value> = ledger["rows"]
        .as_array()
        .expect("rows")
        .iter()
        .filter(|row| row["kind"].as_str() == Some("action"))
        .collect();
    assert!(!action_rows.is_empty());
    let subjects: HashSet<&str> = action_rows
        .iter()
        .filter_map(|row| row["subject"].as_str())
        .collect();
    for name in entries.keys() {
        assert!(
            subjects.contains(name.as_str()),
            "{name}: residual names no action row"
        );
    }
    for row in action_rows {
        let id = row["id"].as_str().unwrap_or("");
        let verdict = row["verdict"].as_str().unwrap_or("");
        if verdict != "PROVEN" {
            let remediation = row["remediation_issue"].as_str().unwrap_or("");
            assert!(
                remediation.starts_with('#'),
                "{id}: non-PROVEN action row names no owning unit"
            );
        }
    }
}

/// @verify=RUP-RECORD.4 — the governed re-authoring path and its decide/publish suites are green.
#[test]
fn rup_record_4_reauthor_path_suites_green() {
    let shell = run_ok(
        "bash",
        &["scripts/ci/tests/reauthor_outputs.sh"],
        "reauthor_outputs.sh",
    );
    assert!(
        shell.contains(
            "reauthor_outputs: GATE.3, GATE.4 and GATE.6 pass; the publish driver passes"
        ),
        "{shell}"
    );
    for script in [
        "scripts/ci/tests/test_reauthor_outputs.py",
        "scripts/ci/tests/test_decide_gates.py",
        "scripts/ci/tests/test_publish_reauth.py",
    ] {
        let out = run_ok_both("python3", &["-I", script], script);
        assert!(out.contains("OK"), "{script}:\n{out}");
        assert!(!out.contains("FAILED"), "{script}:\n{out}");
    }
}

/// @verify=RUP-RECORD.5 — the claims ledger covers the published output set after rebase.
#[test]
fn rup_record_5_claims_ledger_covers_published_outputs() {
    let out = verify_claims_check();
    assert!(out.contains("every verdict has its evidence"), "{out}");

    let ledger = read_json("docs/evidence/claims.json");
    let rows = ledger["rows"].as_array().expect("rows");
    assert!(
        rows.len() >= 3600,
        "the ledger shrank to {} rows",
        rows.len()
    );
    let allowed = ["PROVEN", "FALSE", "UNPROVEN", "MISSING", "HONEST-EMPTY"];
    let mut ids = HashSet::new();
    let mut outputs = 0usize;
    let mut output_subjects = HashSet::new();
    for row in rows {
        let id = row["id"].as_str().expect("row id");
        assert!(ids.insert(id.to_owned()), "duplicate claim id {id}");
        let verdict = row["verdict"].as_str().expect("verdict");
        assert!(
            allowed.contains(&verdict),
            "{id}: unknown verdict {verdict}"
        );
        assert!(
            !row["reason"].as_str().unwrap_or("").is_empty(),
            "{id}: no reason"
        );
        if row["kind"].as_str() == Some("output") {
            outputs += 1;
            let subject = row["subject"].as_str().expect("output subject").to_owned();
            assert!(
                output_subjects.insert(subject),
                "{id}: duplicate output row"
            );
            if row["evidence"].is_null() {
                assert_eq!(
                    verdict, "UNPROVEN",
                    "{id}: an evidence-free output is not UNPROVEN"
                );
                assert_eq!(
                    row["reason"].as_str(),
                    Some("no probe recorded"),
                    "{id}: an evidence-free output has no await-intake reason"
                );
            }
        }
    }
    assert!(
        outputs >= 2180,
        "the published output claim set shrank to {outputs}"
    );
}

/// @verify=RUP-RECORD.6 — the record surfaces' claims feed stays green after rebase.
#[test]
fn rup_record_6_record_surfaces_feed_green() {
    let temp = coverage_root();
    generate_coverage(&temp);
    let temp_root = temp.path().to_string_lossy().into_owned();
    let feed = run_ok(
        "python3",
        &[
            "-I",
            "scripts/ci/check-claims-feed.py",
            "--root",
            temp_root.as_str(),
        ],
        "check-claims-feed --root",
    );
    assert!(
        feed.contains("every non-PROVEN row names an OPEN unit"),
        "{feed}"
    );
    let self_out = run_ok(
        "python3",
        &["-I", "scripts/ci/check-claims-feed.py", "--self-test"],
        "check-claims-feed --self-test",
    );
    assert!(
        self_out.contains("an OPEN row issue beats its class default"),
        "{self_out}"
    );
    assert!(
        self_out.contains("a CLOSED or absent recorded issue is refused"),
        "{self_out}"
    );
    let suite = run_ok_both(
        "python3",
        &["-I", "scripts/ci/tests/test_claims_feed.py"],
        "test_claims_feed",
    );
    assert!(suite.contains("OK"), "{suite}");
    assert!(!suite.contains("FAILED"), "{suite}");
}

// ── #2509: RESEED.1, RESEED.2 ──────────────────────────────────────────────────

/// @verify=RESEED.1 — the four closed reviews contribute no item and --check passes on the reseed.
#[test]
fn reseed_1_closed_reviews_contribute_no_item_and_check_passes() {
    let check_out = run_ok(
        "python3",
        &[
            "-I",
            "scripts/closure-open-items.py",
            "--check",
            "--seed",
            "docs/evidence/closure-open-items.json",
        ],
        "closure-open-items --check",
    );
    assert!(check_out.contains("0 unclassified"), "{check_out}");

    let temp = tempfile::tempdir().expect("tempdir");
    let pack = temp.path().join("pack");
    let closed = [
        ("output-closed-s05-board", "S05 Board"),
        ("output-closed-s06-control-plane", "S06 Control plane"),
        ("output-closed-s19-eval-builder", "S19 Eval builder"),
        ("output-closed-t18-real-v2-ui", "T18 The real V2 UI"),
    ];
    for (id, title) in closed {
        write_file(
            &pack.join(format!("{id}.html")),
            &format!(
                "<!doctype html><html><body><main class=\"doc-body\" data-provenance-kind=\"closure-review\"><h1>Closure Review — {title}</h1><h2>Open items</h2><p>None.</p></main></body></html>"
            ),
        );
    }
    write_file(
        &pack.join("output-open.html"),
        "<!doctype html><html><body><main class=\"doc-body\" data-provenance-kind=\"closure-review\"><h1>Closure Review — Open</h1><h2>Open items</h2><ol><li>alpha item #1</li></ol></main></body></html>",
    );
    let issues = temp.path().join("issues.json");
    write_json(&issues, &json!([{"number": 1, "state": "OPEN"}]));
    let registry = temp.path().join("registry.json");
    write_json(
        &registry,
        &json!({"issues": [{"number": 1, "state": "OPEN"}]}),
    );
    let ledger_path = temp.path().join("ledger.json");
    let ledger_s = ledger_path.to_string_lossy().into_owned();
    let issues_s = issues.to_string_lossy().into_owned();
    let pack_s = pack.to_string_lossy().into_owned();
    let registry_s = registry.to_string_lossy().into_owned();
    let out = run_ok(
        "python3",
        &[
            "-I",
            "scripts/closure-open-items.py",
            "--seed-out",
            ledger_s.as_str(),
            "--issues",
            issues_s.as_str(),
            "--outputs",
            pack_s.as_str(),
            "--registry",
            registry_s.as_str(),
            "--owners",
            "",
        ],
        "closure-open-items --seed-out",
    );
    assert!(out.contains("5 reviews"), "{out}");
    let seed: Value = serde_json::from_str(&fs::read_to_string(&ledger_path).expect("read ledger"))
        .expect("ledger json");
    let rows = seed["reviews"].as_array().expect("reviews");
    for (id, _title) in closed {
        let row = rows
            .iter()
            .find(|row| row["review"].as_str() == Some(id))
            .unwrap_or_else(|| panic!("{id} has no ledger row"));
        assert!(
            row["items"]
                .as_array()
                .map(|items| items.is_empty())
                .unwrap_or(false),
            "{id} contributed an open item"
        );
    }
    let open = rows
        .iter()
        .find(|row| row["review"].as_str() == Some("output-open"))
        .expect("open review row");
    let items = open["items"].as_array().expect("open items");
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["carrier"].as_str(), Some("issue:1"));
    let check = run_ok(
        "python3",
        &[
            "-I",
            "scripts/closure-open-items.py",
            "--check",
            "--seed",
            ledger_s.as_str(),
            "--outputs",
            pack_s.as_str(),
            "--registry",
            registry_s.as_str(),
            "--owners",
            "",
        ],
        "closure-open-items --check regenerated ledger",
    );
    assert!(
        check.contains("5 seeded reviews, 1 items, 0 unclassified"),
        "{check}"
    );
}

/// @verify=RESEED.2 — a restaged review reuses committed carriers by item text and refuses a change.
#[test]
fn reseed_2_restaged_review_reuses_carriers_and_refuses_change() {
    let self_out = run_ok(
        "python3",
        &["-I", "scripts/closure-open-items.py", "--self-test"],
        "closure-open-items --self-test",
    );
    assert!(
        self_out.contains("a re-staged review reuses its committed carriers"),
        "{self_out}"
    );
    assert!(
        self_out.contains("a CLOSED or absent carrier is refused"),
        "{self_out}"
    );

    let seed_json = read_json("docs/evidence/closure-open-items.json");
    let reviews = seed_json["reviews"].as_array().expect("reviews");
    let source = reviews
        .iter()
        .find(|row| {
            let items = match row["items"].as_array() {
                Some(items) => items,
                None => return false,
            };
            !items.is_empty()
                && items.iter().all(|item| {
                    item["text"].is_string()
                        && item["carrier"]
                            .as_str()
                            .map(|carrier| carrier.starts_with("issue:"))
                            .unwrap_or(false)
                })
        })
        .expect("a committed ledger row whose items all carry issue carriers");
    let source_items = source["items"].as_array().expect("items");
    let texts: Vec<String> = source_items
        .iter()
        .map(|item| item["text"].as_str().expect("text").to_owned())
        .collect();
    let carriers: Vec<String> = source_items
        .iter()
        .map(|item| item["carrier"].as_str().expect("carrier").to_owned())
        .collect();
    let mut issue_numbers: Vec<u64> = carriers
        .iter()
        .map(|carrier| {
            carrier
                .trim_start_matches("issue:")
                .parse::<u64>()
                .expect("issue number")
        })
        .collect();
    issue_numbers.sort_unstable();
    issue_numbers.dedup();

    let temp = tempfile::tempdir().expect("tempdir");
    let pack = temp.path().join("pack");
    let id = "output-restaged";
    let page = |items: &[String]| -> String {
        let lis = items
            .iter()
            .map(|text| format!("<li>{}</li>", html_escape(text)))
            .collect::<Vec<String>>()
            .join("");
        format!(
            "<!doctype html><html><body><main class=\"doc-body\" data-provenance-kind=\"closure-review\"><h1>Closure Review — Re-staged</h1><h2>Open items</h2><ol>{lis}</ol></main></body></html>"
        )
    };
    write_file(&pack.join(format!("{id}.html")), &page(&texts));
    let issues = temp.path().join("issues.json");
    write_json(&issues, &json!([]));
    let registry = temp.path().join("registry.json");
    let issue_rows: Vec<Value> = issue_numbers
        .iter()
        .map(|number| json!({"number": number, "state": "OPEN"}))
        .collect();
    write_json(&registry, &json!({"issues": issue_rows}));
    let issues_s = issues.to_string_lossy().into_owned();
    let pack_s = pack.to_string_lossy().into_owned();
    let registry_s = registry.to_string_lossy().into_owned();

    let out_path = temp.path().join("restaged.json");
    let out_s = out_path.to_string_lossy().into_owned();
    run_ok(
        "python3",
        &[
            "-I",
            "scripts/closure-open-items.py",
            "--seed-out",
            out_s.as_str(),
            "--issues",
            issues_s.as_str(),
            "--outputs",
            pack_s.as_str(),
            "--registry",
            registry_s.as_str(),
            "--owners",
            "",
        ],
        "closure-open-items --seed-out restaged review",
    );
    let generated: Value =
        serde_json::from_str(&fs::read_to_string(&out_path).expect("read generated ledger"))
            .expect("generated ledger json");
    let row = generated["reviews"]
        .as_array()
        .expect("reviews")
        .iter()
        .find(|row| row["review"].as_str() == Some(id))
        .expect("re-staged row");
    let got: Vec<String> = row["items"]
        .as_array()
        .expect("items")
        .iter()
        .map(|item| item["carrier"].as_str().expect("carrier").to_owned())
        .collect();
    assert_eq!(
        got, carriers,
        "the re-staged review did not reuse its committed carriers per item text"
    );

    let mut changed = texts.clone();
    changed
        .last_mut()
        .expect("at least one item")
        .push_str(" changed");
    write_file(&pack.join(format!("{id}.html")), &page(&changed));
    let refused_path = temp.path().join("refused.json");
    let refused_s = refused_path.to_string_lossy().into_owned();
    let refused = run(
        "python3",
        &[
            "-I",
            "scripts/closure-open-items.py",
            "--seed-out",
            refused_s.as_str(),
            "--issues",
            issues_s.as_str(),
            "--outputs",
            pack_s.as_str(),
            "--registry",
            registry_s.as_str(),
            "--owners",
            "",
        ],
    );
    assert!(
        !refused.status.success(),
        "a text-different re-staged item must refuse"
    );
    let stderr = String::from_utf8_lossy(&refused.stderr).into_owned();
    assert!(
        stderr.contains(format!("UNCARRIED {id}").as_str()),
        "the refusal did not name {id}:\n{stderr}"
    );
    assert!(
        !refused_path.exists(),
        "a refused seed-out must write nothing"
    );
}

// ── #2549: CLM.R2, CLM.R4 ──────────────────────────────────────────────────────

/// @verify=CLM.R2 — every non-PROVEN action row names its owning unit and residuals are exact.
#[test]
fn clm_r2_non_proven_action_rows_name_owner_and_check_exact() {
    let check = run_ok(
        "python3",
        &["-I", "scripts/claims/action-residuals.py", "--check"],
        "action-residuals --check",
    );
    assert!(check.contains("exact and complete"), "{check}");

    let ledger = read_json("docs/evidence/claims.json");
    let actions: Vec<&Value> = ledger["rows"]
        .as_array()
        .expect("rows")
        .iter()
        .filter(|row| row["kind"].as_str() == Some("action"))
        .collect();
    assert!(!actions.is_empty());
    let mut honest = 0usize;
    for row in actions {
        let id = row["id"].as_str().unwrap_or("");
        let verdict = row["verdict"].as_str().unwrap_or("");
        let remediation = row["remediation_issue"].as_str().unwrap_or("");
        if verdict == "HONEST-EMPTY" {
            honest += 1;
            let reason = row["reason"].as_str().unwrap_or("");
            assert!(
                reason.contains("not configured (503"),
                "{id}: honest-empty reason is {reason:?}"
            );
            assert!(
                remediation.starts_with('#'),
                "{id}: honest-empty row names no owning unit"
            );
        } else if verdict != "PROVEN" {
            assert!(
                remediation.starts_with('#'),
                "{id}: non-PROVEN action row names no owning unit"
            );
        }
    }
    assert_eq!(honest, 2, "the typed-503 HONEST-EMPTY action set changed");

    let residuals = read_json("scripts/claims/action-residuals.json");
    let entries = residuals["residuals"].as_object().expect("residuals map");
    assert!(!entries.is_empty());
    for (name, entry) in entries {
        assert!(
            !entry["owner"].as_str().unwrap_or("").is_empty(),
            "{name}: residual has no owner"
        );
        assert!(
            !entry["review_at"].as_str().unwrap_or("").is_empty(),
            "{name}: residual has no review date"
        );
        assert!(
            !entry["reason"].as_str().unwrap_or("").is_empty(),
            "{name}: residual has no reason"
        );
    }
}

/// @verify=CLM.R4 — every probed screen cites the shipped probe file and unvisited stays UNPROVEN.
#[test]
fn clm_r4_probed_screens_cite_shipped_probe_file() {
    assert_screen_rows_cite_shipped_probe();
    let combined = run_ok_both(
        "python3",
        &[
            "-I",
            "scripts/ci/tests/test_verify_claims.py",
            "Claims.test_a_signed_in_screen_is_observed",
            "Claims.test_a_record_only_replay_never_cites_an_unprobed_screen",
        ],
        "test_verify_claims screen tests",
    );
    assert!(combined.contains("OK"), "{combined}");
    assert!(!combined.contains("FAILED"), "{combined}");
}

// ── #2554: CONSIST.1 ───────────────────────────────────────────────────────────

/// @verify=CONSIST.1 — ledger screen rows match the committed probe and coverage regenerates clean.
#[test]
fn consist_1_screen_rows_and_coverage_consistent() {
    assert_screen_rows_cite_shipped_probe();
    let check = verify_claims_check();
    assert!(check.contains("every verdict has its evidence"), "{check}");
    let combined = run_ok_both(
        "python3",
        &[
            "-I",
            "scripts/ci/tests/test_verify_claims.py",
            "Claims.test_a_signed_in_screen_is_observed",
            "Claims.test_a_record_only_replay_never_cites_an_unprobed_screen",
        ],
        "test_verify_claims screen tests",
    );
    assert!(combined.contains("OK"), "{combined}");
    assert!(!combined.contains("FAILED"), "{combined}");

    let temp = coverage_root();
    let out = generate_coverage(&temp);
    assert!(out.contains("coverage.json is current"), "{out}");
    assert!(out.contains("coverage.js is current"), "{out}");
    let generated: Value = serde_json::from_str(
        &fs::read_to_string(temp.path().join("docs/design/data/coverage.json"))
            .expect("read generated coverage"),
    )
    .expect("generated coverage json");
    let screens = generated["screens"].as_array().expect("screens");
    let ledger = read_json("docs/evidence/claims.json");
    let row_count = ledger["rows"]
        .as_array()
        .expect("rows")
        .iter()
        .filter(|row| row["kind"].as_str() == Some("screen"))
        .count();
    assert_eq!(
        screens.len(),
        row_count,
        "coverage screens disagree with ledger rows"
    );
    for screen in screens {
        if screen["status"].as_str() == Some("live") {
            let proof = screen["proof"].as_str().unwrap_or("");
            assert!(
                matches!(proof, "PROVEN" | "REAL-APP"),
                "{} is live without proof: {proof}",
                screen["key"]
            );
        }
    }
}

// ── #2722: ADRR.1, ADRR.2 ──────────────────────────────────────────────────────

/// @verify=ADRR.1 — the seeder carries spec-d80..spec-d86 approved and a second apply is idempotent.
#[test]
fn adrr_1_spec_d80_d86_rows_approved_and_check_ok() {
    let self_out = run_ok(
        "python3",
        &["-I", "scripts/seed-adr-register.py", "--self-test"],
        "seed-adr-register --self-test",
    );
    assert!(
        self_out.contains("self-test: 17 checks passed"),
        "the seeder self-test did not prove its second-pass idempotency:\n{self_out}"
    );
    let check = run_ok(
        "python3",
        &["-I", "scripts/seed-adr-register.py", "--check"],
        "seed-adr-register --check",
    );
    assert!(check.contains("check: OK"), "{check}");
    let spec = read_text("docs/SPEC_V2.md");
    for number in 80..=86 {
        let marker = format!("| **D{number}** |");
        assert!(
            spec.contains(marker.as_str()),
            "docs/SPEC_V2.md carries the literal decision row {marker}"
        );
    }
    let rows = seed_adr_rows();
    for number in 80..=86 {
        let key = format!("spec-d{number}");
        let row = rows
            .iter()
            .find(|row| row["key"].as_str() == Some(key.as_str()))
            .unwrap_or_else(|| panic!("the seed register has no row for {key}"));
        assert_eq!(
            row["status"].as_str(),
            Some("approved"),
            "{key} is not approved"
        );
    }
}

/// @verify=ADRR.2 — the conformance audit reports no adr_rows_complete gap for the programme.
#[test]
fn adrr_2_conformance_audit_no_adr_rows_complete_gap() {
    let rows = seed_adr_rows();
    assert!(!rows.is_empty(), "the seeder register is empty");
    let temp = tempfile::tempdir().expect("tempdir");
    write_audit_snapshot(&temp, &rows);
    let snapshot_s = temp.path().join("data").to_string_lossy().into_owned();
    let rework_path = temp.path().join("rework.json");
    let rework_s = rework_path.to_string_lossy().into_owned();
    let findings = "docs/evidence/v1-conformance-findings.json";
    let deep = "docs/evidence/record-w3/deep-review-findings.json";
    run_ok(
        "python3",
        &[
            "scripts/audit-programme-conformance.py",
            "--snapshot",
            snapshot_s.as_str(),
            "--findings",
            findings,
            "--deep-review",
            deep,
            "--rework-out",
            rework_s.as_str(),
        ],
        "audit-programme-conformance --rework-out",
    );
    let register: Value =
        serde_json::from_str(&fs::read_to_string(&rework_path).expect("read rework register"))
            .expect("rework register json");
    for package in register["packages"].as_array().expect("packages") {
        let key = package["key"].as_str().unwrap_or("");
        assert!(
            !key.starts_with("adr_rows_complete"),
            "the audit reports an adr_rows_complete gap: {key}"
        );
    }
    let positive = run(
        "python3",
        &[
            "scripts/audit-programme-conformance.py",
            "--snapshot",
            snapshot_s.as_str(),
            "--findings",
            findings,
            "--deep-review",
            deep,
            "--rework-check",
            "adr_rows_complete:programme",
        ],
    );
    let combined = format!(
        "{}{}",
        String::from_utf8_lossy(&positive.stdout),
        String::from_utf8_lossy(&positive.stderr)
    );
    assert!(
        !combined.contains("is still open"),
        "the cleared package is reported open:\n{combined}"
    );

    let incomplete: Vec<Value> = rows
        .iter()
        .filter(|row| row["key"].as_str() != Some("spec-d80"))
        .cloned()
        .collect();
    assert!(
        incomplete.len() < rows.len(),
        "spec-d80 is not in the seeder register"
    );
    let bad_temp = tempfile::tempdir().expect("tempdir");
    write_audit_snapshot(&bad_temp, &incomplete);
    let bad_snapshot_s = bad_temp.path().join("data").to_string_lossy().into_owned();
    let negative = run(
        "python3",
        &[
            "scripts/audit-programme-conformance.py",
            "--snapshot",
            bad_snapshot_s.as_str(),
            "--findings",
            findings,
            "--deep-review",
            deep,
            "--rework-check",
            "adr_rows_complete:programme",
        ],
    );
    assert!(
        !negative.status.success(),
        "a missing spec row must keep adr_rows_complete:programme open"
    );
    let negative_err = String::from_utf8_lossy(&negative.stderr).into_owned();
    assert!(
        negative_err.contains("adr_rows_complete:programme is still open"),
        "{negative_err}"
    );
}

// ── #2983: GOV.5 ───────────────────────────────────────────────────────────────

/// @verify=GOV.5 — the /governance route is in the walk census, game data and parity check.
#[test]
fn gov_5_governance_route_in_walk_game_and_parity_check() {
    let out = run_ok(
        "python3",
        &["scripts/build-walk-coverage.py", "--check", "--game"],
        "build-walk-coverage --check --game",
    );
    assert!(out.contains("gaps 0"), "{out}");
    assert!(out.contains("routes "), "{out}");

    let destinations = read_json("crates/walk-game/data/destinations.json");
    let route = destinations["routes"]
        .as_array()
        .expect("destinations routes")
        .iter()
        .find(|row| row["path"].as_str() == Some("/governance"))
        .expect("the game destinations carry /governance");
    assert_eq!(route["view"].as_str(), Some("GovernanceScreen"));
    assert_eq!(route["room"].as_str(), Some("governance"));
    assert_eq!(route["owner"].as_str(), Some("T9"));

    let screens = read_json("crates/walk-game/data/screens.json");
    let screen = screens["screens"]
        .as_array()
        .expect("game screens")
        .iter()
        .find(|row| row["path"].as_str() == Some("/governance"))
        .expect("the game screens carry /governance");
    assert!(
        screen["title"]
            .as_str()
            .unwrap_or("")
            .contains("Governance"),
        "{screen}"
    );
    assert!(
        screen["note"]
            .as_str()
            .unwrap_or("")
            .contains("conveyor#2983"),
        "the /governance screen note names the unit: {screen}"
    );

    let census = read_json("docs/evidence/walk-census.json");
    let census_route = census["routes"]
        .as_array()
        .expect("census routes")
        .iter()
        .find(|row| row["walk"].as_str() == Some("/governance"))
        .expect("the walk census carries /governance");
    assert_eq!(census_route["view"].as_str(), Some("GovernanceScreen"));
    assert_eq!(census_route["room"].as_str(), Some("governance"));
    assert_eq!(census_route["owner"].as_str(), Some("T9"));
}
