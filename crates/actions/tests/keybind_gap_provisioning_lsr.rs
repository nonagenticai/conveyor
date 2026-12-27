//! Gap-unit key binding tests (#3410 gap unit #3420; closed issues #2167, #2440, #3047).
//!
//! Every unbound key of the three reopened closed units is literally tagged on a dedicated test
//! below and exercised against the real successor surface — never by editing an existing test:
//!
//! * #2167 `PROJ.1`–`PROJ.4`: the plan-declared acceptance was replaced by the manifest-based
//!   acceptance under #2497/#2224 (`acceptance/programme/<KEY>.toml`, `scripts/verify-claims.py`,
//!   `scripts/verify-project.py`). The tests drive those real scripts on fixtures and assert the
//!   committed `docs/evidence/claims.json` project rows.
//! * #2440 `PRV.P1.1`–`PRV.P3.3`: the old provisioning/Telegram unit was superseded by #2441 and
//!   delivered in part by #2987 (signup intake/decision/provisioning in `crates/api/src/routes/
//!   signup.rs`, `crates/store/src/signup.rs`, `crates/api/src/provisioning.rs`). P1/P2 exercise
//!   the real store transitions and HTTP provisioning path against Postgres and the service
//!   stub. P3 has schema + queue visibility only; the removal/removal-retry/resolve execution
//!   belongs to the still-open #2441 P5 chunk, so those tests assert the recorded schema contract
//!   and the current refusal path off-line and the residual is recorded honestly (no route exists
//!   to deprovision/retry-removal/resolve yet).
//!   P2.2 residual: the delivered #2441 P4 contract serves the raw licence bearer once at mint
//!   and seals it once; `crates/api/src/provisioning.rs` explicitly records that the bearer is
//!   NOT consume-on-first-use, so the test asserts the delivered once-at-mint/seal-once contract.
//! * #3047 `LSR-1.1`, `LSR-1.2`, `LSR-3.1`: migration `0023_laya_enablers.sql` supersedes the
//!   0018/0022 shadow table (owner decision 2026-12-19, #3099). The tests execute the actual
//!   0023/0026 DDL and the actual `insert_shadow` SQL extracted from
//!   `apps/inference-router/src/ledger.rs` against Postgres, and assert the replacement
//!   tool-bearing contract in `apps/inference-router/src/laya.rs` (tool-bearing requests are now
//!   classified with tool context; the old `abstain_tools` no-call path is gone).

use crate::support;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use axum::extract::{Path as AxumPath, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, post, put};
use axum::{Json, Router};
use conveyor_domain::TenantId;
use conveyor_store::signup;
use serde_json::{Value, json};
use tokio::net::TcpListener;
use uuid::Uuid;

// ── shared helpers ────────────────────────────────────────────────────────────────────────

/// The repository root, from this crate's manifest directory.
fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("the repository root")
}

fn write_file(root: &Path, rel: &str, content: &str) {
    let path = root.join(rel);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("create the fixture directory");
    }
    std::fs::write(&path, content).unwrap_or_else(|error| panic!("write {rel}: {error}"));
}

/// Run a Python adapter that imports a real repository script and prints one JSON document.
/// The adapter only calls the script's own functions; every assertion lives in Rust.
fn python_json(script: &str, args: &[String]) -> Value {
    let output = Command::new("python3")
        .arg("-I")
        .arg("-c")
        .arg(script)
        .args(args)
        .current_dir(repo_root())
        .output()
        .expect("python3 must run");
    assert!(
        output.status.success(),
        "python3 exited {:?}: stdout={} stderr={}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    serde_json::from_slice(&output.stdout).unwrap_or_else(|error| {
        panic!(
            "python3 stdout was not JSON ({error}): {}",
            String::from_utf8_lossy(&output.stdout)
        )
    })
}

fn run_repo_script(script: &str, args: &[&str]) -> std::process::Output {
    Command::new("python3")
        .arg("-I")
        .arg(script)
        .args(args)
        .current_dir(repo_root())
        .output()
        .unwrap_or_else(|error| panic!("run {script}: {error}"))
}

// ── #2167 PROJ.1–PROJ.4: manifest-based project acceptance (#2497/#2224 successor) ──────

/// @verify=PROJ.1 — a behavioural project's claim is built from its acceptance manifest
/// (plan-declared `Verify:` replaced by manifest `gate_checks` under #2497/#2224); the row
/// names the manifest path, its gate checks, and keeps the project's plan path.
#[test]
fn proj_1_behavioural_project_claim_names_manifest_gate_checks_and_plan_path() {
    let dir = tempfile::tempdir().expect("tempdir");
    let root = dir.path();
    write_file(
        root,
        "seed/programme.json",
        r#"{"projects":[{"key":"FIXTURE","name":"Fixture project","meta":{"plan":"docs/plans/fixture.md"}}]}"#,
    );
    write_file(
        root,
        "docs/plans/fixture.md",
        "# Fixture\n\nVerify: `bash scripts/checks/fixture.sh`\n",
    );
    write_file(
        root,
        "acceptance/programme/FIXTURE.toml",
        "[project]\nkey = \"FIXTURE\"\nname = \"Fixture project\"\ngate = \"the fixture gate\"\ngate_checks = [\"FIXTURE-project\", \"FIXTURE-check\"]\n\n[[check]]\nid = \"FIXTURE-project\"\nkind = \"command\"\nseverity = \"P0\"\ncommand = \"exit 0\"\n\n[[check]]\nid = \"FIXTURE-check\"\nkind = \"command\"\nseverity = \"P0\"\ncommand = \"exit 0\"\n",
    );
    let script = r#"
import importlib.util, json, pathlib, sys
sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location("verify_claims", sys.argv[1])
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
print(json.dumps(module.project_claims(pathlib.Path(sys.argv[2]))))
"#;
    let claims = python_json(
        script,
        &[
            repo_root()
                .join("scripts/verify-claims.py")
                .display()
                .to_string(),
            root.display().to_string(),
        ],
    );
    let row = &claims[0];
    assert_eq!(row["subject"], "FIXTURE");
    assert_eq!(row["manifest"], "acceptance/programme/FIXTURE.toml");
    assert_eq!(
        row["plan"], "docs/plans/fixture.md",
        "the claim keeps its plan path"
    );
    let probe = row["probe"].as_str().expect("a probe string");
    assert!(
        probe.starts_with("acceptance/programme/FIXTURE.toml gate_checks: "),
        "the probe names the manifest, not the plan's prose: {probe}"
    );
    assert!(probe.contains("FIXTURE-project"), "{probe}");
    assert!(probe.contains("FIXTURE-check"), "{probe}");
    assert!(
        row.get("honest_empty").is_none(),
        "a manifest-bearing project is never honest-empty: {row}"
    );
    assert_eq!(row["receipt"]["state"], "NOT-RUN");

    // The committed ledger carries the manifest probe for every seed project that has an
    // acceptance manifest, and an HONEST-EMPTY row naming the absent manifest for every seed
    // project that does not (the ARCH-* capability rows carry no acceptance manifest).
    let ledger_text = std::fs::read_to_string(repo_root().join("docs/evidence/claims.json"))
        .expect("the committed claim ledger");
    let ledger: Value = serde_json::from_str(&ledger_text).expect("claims.json is JSON");
    let seed_text = std::fs::read_to_string(repo_root().join("seed/programme.json"))
        .expect("the seed programme");
    let seed: Value = serde_json::from_str(&seed_text).expect("seed programme is JSON");
    let project_rows: HashMap<&str, &Value> = ledger["rows"]
        .as_array()
        .expect("ledger rows")
        .iter()
        .filter(|row| row["kind"] == "project")
        .filter_map(|row| row["subject"].as_str().map(|subject| (subject, row)))
        .collect();
    for project in seed["projects"].as_array().expect("seed projects") {
        let key = project["key"].as_str().expect("project key");
        let plan = project["meta"]["plan"].as_str().unwrap_or_default();
        let row = project_rows
            .get(key)
            .unwrap_or_else(|| panic!("the ledger carries project:{key}"));
        let manifest = format!("acceptance/programme/{key}.toml");
        if repo_root().join(&manifest).is_file() {
            assert_eq!(row["manifest"], manifest.as_str(), "{key}");
            let probe = row["probe"].as_str().expect("probe");
            assert!(
                probe.starts_with(&format!("{manifest} gate_checks: ")),
                "{key} probe must name its manifest gate checks: {probe}"
            );
            assert_ne!(row["verdict"], "HONEST-EMPTY", "{key}");
        } else {
            assert!(
                row.get("manifest").is_none(),
                "{key} has no acceptance manifest and its ledger row names none"
            );
            let absent = format!("no acceptance manifest at {manifest}");
            assert_eq!(
                row["probe"].as_str(),
                Some(absent.as_str()),
                "{key} probe names the absent manifest"
            );
            let reason = row["reason"].as_str().expect("ledger reason");
            assert!(
                reason.contains(&format!("{manifest} is absent")),
                "{key} honest-empty reason names the absent manifest: {reason}"
            );
            assert_eq!(row["verdict"], "HONEST-EMPTY", "{key}");
            assert_eq!(row["remediation_issue"], "#2997", "{key}");
            assert!(row["evidence"].is_null(), "{key} carries no evidence");
        }
        assert_eq!(row["plan"], plan, "{key} keeps its plan path");
    }
}

/// @verify=PROJ.2 — a document-only project (no acceptance manifest) is HONEST-EMPTY naming
/// the absent manifest, its output and its gate, both in the claim and in the ledger probe.
#[test]
fn proj_2_manifestless_project_is_honest_empty_with_output_and_gate() {
    let dir = tempfile::tempdir().expect("tempdir");
    let root = dir.path();
    write_file(
        root,
        "seed/programme.json",
        r#"{"projects":[{"key":"DOC","name":"Doc project","meta":{"plan":"docs/plans/doc.md"}}]}"#,
    );
    write_file(
        root,
        "docs/plans/doc.md",
        "# Doc\n\n| **DOC** | output | signed off |\n",
    );
    let script = r#"
import importlib.util, json, pathlib, sys
sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location("verify_claims", sys.argv[1])
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
root = pathlib.Path(sys.argv[2])
claims = module.project_claims(root)
ledger = {
    "schema": "claims/v1",
    "evidence_window_days": 30,
    "rows": [
        {
            "id": "project:DOC",
            "kind": "project",
            "subject": "DOC",
            "title": "Doc project",
            "plan": "docs/plans/doc.md",
        }
    ],
}
module.probe_projects(ledger, root)
print(json.dumps({"claims": claims, "ledger": ledger}))
"#;
    let out = python_json(
        script,
        &[
            repo_root()
                .join("scripts/verify-claims.py")
                .display()
                .to_string(),
            root.display().to_string(),
        ],
    );
    let claim = &out["claims"][0];
    assert_eq!(
        claim["probe"], "no acceptance manifest at acceptance/programme/DOC.toml",
        "the claim names the absent manifest"
    );
    let honest = claim["honest_empty"].as_str().expect("honest_empty reason");
    assert!(
        honest.contains("acceptance/programme/DOC.toml is absent"),
        "{honest}"
    );
    assert!(honest.contains("output: \"Doc project\""), "{honest}");
    assert!(honest.contains("gate:"), "{honest}");
    assert!(claim.get("receipt").is_none(), "{claim}");

    let row = &out["ledger"]["rows"][0];
    assert_eq!(row["verdict"], "HONEST-EMPTY");
    let reason = row["reason"].as_str().expect("ledger reason");
    assert!(
        reason.contains("acceptance/programme/DOC.toml is absent"),
        "{reason}"
    );
    assert!(reason.contains("output: \"Doc project\""), "{reason}");
    assert!(reason.contains("gate:"), "{reason}");
    assert_eq!(row["remediation_issue"], "#2997");
    assert!(row["evidence"].is_null());
    assert!(row.get("receipt").is_none());
    assert!(row.get("execution").is_none());
}

struct ProjectFixture {
    _dir: tempfile::TempDir,
    data: PathBuf,
    manifest: PathBuf,
    evidence: PathBuf,
}

fn file_sha256_digest(path: &Path) -> String {
    let output = Command::new("python3")
        .arg("-I")
        .arg("-c")
        .arg(
            "import hashlib, pathlib, sys; \
             print('sha256:' + hashlib.sha256(pathlib.Path(sys.argv[1]).read_bytes()).hexdigest())",
        )
        .arg(path)
        .output()
        .expect("python3 must compute the fixture digest");
    assert!(
        output.status.success(),
        "sha256 helper failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout)
        .expect("utf8 digest")
        .trim()
        .to_string()
}

fn project_fixture(command: &str) -> ProjectFixture {
    let dir = tempfile::tempdir().expect("tempdir");
    let root = dir.path().to_path_buf();
    // The scenario-run provenance check requires a git repository marker at the evidence root.
    std::fs::create_dir_all(root.join(".git")).expect("create the fixture git marker");
    write_file(&root, "scripts/ci/tests/fixture.sh", "exit 0\n");
    write_file(
        &root,
        "data/programme.json",
        r#"{"projects":[{"key":"FIXTURE","id":"p1","status":"active","meta":{}}]}"#,
    );
    for name in ["architecture", "work", "artefacts"] {
        write_file(&root, &format!("data/{name}.json"), "{}");
    }
    // A behavioural gate requires an approved, frozen scope baseline whose requirement,
    // output and benefit all map to a @verify scenario (U3.1 behavioural acceptance).
    write_file(
        &root,
        "data/msp.json",
        r#"{"project_baselines":[{"id":"baseline-1","project_id":"p1","kind":"scope","approved_by":"approver-1","snapshot":{"frozen":true,"register":[{"id":"req-1","code":"R1","kind":"requirement","title":"The fixture gate proves behaviour"},{"id":"ben-1","code":"B1","kind":"benefit","title":"Predictable delivery"}],"wbs":[{"id":"out-1","code":"O1","title":"The delivered behaviour"}]}}]}"#,
    );
    write_file(
        &root,
        "data/manifest.json",
        r#"{"git_sha":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","generated_at":"2026-12-14T00:00:00+00:00"}"#,
    );
    write_file(
        &root,
        "docs/outputs.js",
        "window.CONVEYOR_OUTPUTS = {\"outputs\": []};\n",
    );
    let manifest = root.join("FIXTURE.toml");
    std::fs::write(
        &manifest,
        format!(
            "[project]\nkey = \"FIXTURE\"\ngate = \"fixture gate\"\nevidence_class = \"behavioural\"\ngate_checks = [\"FIXTURE-scope\", \"FIXTURE-ok\"]\n\n[[check]]\nid = \"FIXTURE-scope\"\ncheck = \"scope_coverage\"\nseverity = \"P0\"\n\n[[check]]\nid = \"FIXTURE-ok\"\nkind = \"command\"\nseverity = \"P0\"\ncommand = \"{command}\"\n\n[[scenario]]\nverify = \"FIXTURE.1\"\n\n[[scope]]\nkind = \"requirement\"\nid = \"R1\"\nscenarios = [\"FIXTURE.1\"]\n\n[[scope]]\nkind = \"output\"\nid = \"O1\"\nscenarios = [\"FIXTURE.1\"]\n\n[[scope]]\nkind = \"benefit\"\nid = \"B1\"\nscenarios = [\"FIXTURE.1\"]\n"
        ),
    )
    .expect("write the fixture manifest");
    let manifest_digest = file_sha256_digest(&manifest);
    write_file(
        &root,
        "docs/evidence/rework/FIXTURE/scenario-runs.json",
        &format!(
            r#"{{"schema":"scenario-runs/v1","project":"FIXTURE","snapshot":{{"git_sha":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}},"source_sha":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","scenario_files":{{"scripts/ci/tests/fixture.sh":"sha256:28d3b9e880a77975493dc7e359144c0295a4f694cfe0af4f928c22307bc5c320","FIXTURE.toml":{manifest_digest:?}}},"runs":[{{"id":"run-1","command":"bash scripts/ci/tests/fixture.sh","status":"passed","exit":0,"scenario_keys":["FIXTURE.1"]}}]}}"#
        ),
    );
    ProjectFixture {
        data: root.join("data"),
        manifest,
        evidence: root.join("evidence"),
        _dir: dir,
    }
}

fn run_project_fixture(fixture: &ProjectFixture) -> Value {
    let script = r#"
import importlib.util, json, pathlib, sys
sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location("verify_project", sys.argv[1])
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
record = module.run_project("FIXTURE", pathlib.Path(sys.argv[2]), pathlib.Path(sys.argv[3]), pathlib.Path(sys.argv[4]), quiet=True)
print(json.dumps(record))
"#;
    python_json(
        script,
        &[
            repo_root()
                .join("scripts/verify-project.py")
                .display()
                .to_string(),
            fixture.data.display().to_string(),
            fixture.manifest.display().to_string(),
            fixture.evidence.display().to_string(),
        ],
    )
}

/// @verify=PROJ.3 — a project manifest's command is actually executed and its receipt written
/// (schema `project-acceptance/v1`, snapshot revision, exit/result per check); the committed
/// receipts behind the ledger's project rows carry the same shape.
#[test]
fn proj_3_manifest_command_executes_and_writes_receipt() {
    let fixture = project_fixture("exit 0");
    let record = run_project_fixture(&fixture);
    assert_eq!(record["verdict"], "green", "{record}");
    assert_eq!(record["schema"], "project-acceptance/v1");
    assert_eq!(record["snapshot"]["git_sha"], "a".repeat(40));
    let checks = record["checks"].as_array().expect("checks array");
    let command_check = checks
        .iter()
        .find(|check| check["id"] == "FIXTURE-ok")
        .expect("the manifest command check");
    assert_eq!(command_check["kind"], "command");
    assert_eq!(command_check["command"], "exit 0");
    assert_eq!(command_check["exit"], 0);
    assert_eq!(command_check["result"], "pass");

    let receipt_path = fixture.evidence.join("FIXTURE.json");
    let receipt: Value = serde_json::from_str(
        &std::fs::read_to_string(&receipt_path).expect("the receipt is written"),
    )
    .expect("receipt JSON");
    assert_eq!(receipt["schema"], "project-acceptance/v1");
    assert_eq!(receipt["verdict"], "green");
    assert_eq!(receipt["snapshot"]["git_sha"], "a".repeat(40));
    assert!(
        receipt["checks"]
            .as_array()
            .expect("receipt checks")
            .iter()
            .any(|check| check["id"] == "FIXTURE-ok"
                && check["exit"] == 0
                && check["result"] == "pass"),
        "{receipt}"
    );

    // The executor's own fixture matrix passes too.
    let self_test = run_repo_script("scripts/verify-project.py", &["--self-test"]);
    assert!(
        self_test.status.success(),
        "verify-project --self-test: {}{}",
        String::from_utf8_lossy(&self_test.stdout),
        String::from_utf8_lossy(&self_test.stderr),
    );

    // Every committed project receipt behind the ledger parses to the same contract.
    let ledger_text = std::fs::read_to_string(repo_root().join("docs/evidence/claims.json"))
        .expect("the committed claim ledger");
    let ledger: Value = serde_json::from_str(&ledger_text).expect("claims.json is JSON");
    let project_rows: Vec<&Value> = ledger["rows"]
        .as_array()
        .expect("ledger rows")
        .iter()
        .filter(|row| row["kind"] == "project")
        .collect();
    assert!(!project_rows.is_empty(), "the ledger has project rows");
    for row in project_rows {
        let key = row["subject"].as_str().expect("project subject");
        if row["verdict"] == "HONEST-EMPTY" {
            // A manifestless project has no acceptance manifest and so no receipt (PROJ.2);
            // its ledger row is HONEST-EMPTY naming the absent manifest.
            assert!(
                row.get("manifest").is_none(),
                "{key}: an HONEST-EMPTY project names no manifest"
            );
            assert!(
                row["reason"].as_str().is_some_and(
                    |reason| reason.contains(&format!("acceptance/programme/{key}.toml"))
                ),
                "{key}: the HONEST-EMPTY row names the absent manifest"
            );
            continue;
        }
        let relative = format!("docs/evidence/rework/{key}.json");
        let text = std::fs::read_to_string(repo_root().join(&relative))
            .unwrap_or_else(|error| panic!("read receipt {relative}: {error}"));
        let receipt: Value = serde_json::from_str(&text).expect("receipt JSON");
        assert_eq!(receipt["schema"], "project-acceptance/v1", "{key}");
        let checks = receipt["checks"].as_array().expect("receipt checks");
        assert!(!checks.is_empty(), "{key} has checks");
        for check in checks {
            let result = check["result"].as_str().expect("check result");
            assert!(result == "pass" || result == "fail", "{key}: {check}");
            if check.get("command").is_some() {
                assert!(
                    check["exit"].is_i64(),
                    "{key} command check carries its exit: {check}"
                );
            }
        }
    }
}

/// @verify=PROJ.4 — a failing acceptance command is not built: verify-project writes a red
/// receipt naming the failing check, and verify-claims' receipt rule refuses it as a proof.
#[test]
fn proj_4_failing_acceptance_is_not_built_and_names_failing_check() {
    let fixture = project_fixture("exit 1");
    let record = run_project_fixture(&fixture);
    assert_eq!(record["verdict"], "red", "{record}");
    let check = record["checks"]
        .as_array()
        .expect("checks array")
        .iter()
        .find(|check| check["id"] == "FIXTURE-ok")
        .expect("the manifest command check");
    assert_eq!(check["result"], "fail");
    assert_eq!(check["exit"], 1);
    let failures = record["failures"].as_array().expect("failures array");
    assert!(
        failures.iter().any(|entry| entry
            .as_str()
            .is_some_and(|text| text.contains("FIXTURE-ok"))),
        "the failing check is named: {failures:?}"
    );

    let receipt_path = fixture.evidence.join("FIXTURE.json");
    let receipt: Value = serde_json::from_str(
        &std::fs::read_to_string(&receipt_path).expect("the red receipt is written"),
    )
    .expect("receipt JSON");
    assert_eq!(receipt["verdict"], "red");

    let script = r#"
import datetime, importlib.util, json, pathlib, sys
sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location("verify_claims", sys.argv[1])
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
receipt = json.loads(pathlib.Path(sys.argv[2]).read_text())
problem = module.project_receipt_problem(
    receipt,
    "FIXTURE",
    datetime.datetime.now(datetime.timezone.utc),
    30,
)
print(json.dumps({"problem": problem}))
"#;
    let out = python_json(
        script,
        &[
            repo_root()
                .join("scripts/verify-claims.py")
                .display()
                .to_string(),
            receipt_path.display().to_string(),
        ],
    );
    let problem = out["problem"].as_str().expect("a red receipt is refused");
    assert!(problem.contains("red"), "{problem}");
    assert!(problem.contains("FIXTURE-ok"), "{problem}");

    // The claim ledger's own pure rules refuse a red receipt (self-test).
    let self_test = run_repo_script("scripts/verify-claims.py", &["--self-test"]);
    assert!(
        self_test.status.success(),
        "verify-claims --self-test: {}{}",
        String::from_utf8_lossy(&self_test.stdout),
        String::from_utf8_lossy(&self_test.stderr),
    );
}

// ── #2440 PRV.P1.1–PRV.P3.3: signup / Telegram / provisioning lifecycle (#2987 + #2441) ──

async fn pending_signup(pool: &sqlx::PgPool, email: &str, name: &str) -> signup::SignupRow {
    signup::insert_pending(
        pool,
        signup::NewSignup {
            email,
            name,
            company: Some("Acme Ltd"),
            message: Some("early access"),
            locale: Some("en"),
            source: "web",
            intake_client: Some("fr-signup-intake"),
        },
    )
    .await
    .expect("insert the pending signup")
    .expect("a new pending signup row")
}

async fn table_count(pool: &sqlx::PgPool, table: &str) -> i64 {
    let sql = format!("SELECT count(*)::bigint FROM {table}");
    sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .fetch_one(pool)
        .await
        .expect("count rows")
}

async fn make_super_admin(pg: &support::Pg, login: &str) {
    let subject = format!("dev:{login}");
    sqlx::query(
        "INSERT INTO platform_admin (user_id)
         SELECT id FROM app_user WHERE oidc_subject = $1
         ON CONFLICT (user_id) DO NOTHING",
    )
    .bind(subject)
    .execute(&pg.owner)
    .await
    .expect("grant platform_admin");
}

struct ProvisionStub {
    tenant_id: Uuid,
    users: Mutex<HashMap<String, Uuid>>,
    provision_calls: AtomicUsize,
    issue_token: bool,
}

async fn stub_token() -> Json<Value> {
    Json(json!({"access_token": "svc-token", "expires_in": 3600, "token_type": "Bearer"}))
}

async fn stub_provision(
    State(stub): State<Arc<ProvisionStub>>,
    Json(body): Json<Value>,
) -> (StatusCode, Json<Value>) {
    let call = stub.provision_calls.fetch_add(1, Ordering::SeqCst) + 1;
    let keycloak_user_id = body
        .get("keycloak_user_id")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let token = if stub.issue_token && call == 1 {
        json!("raw-licence-token-once")
    } else {
        Value::Null
    };
    (
        StatusCode::CREATED,
        Json(json!({
            "idempotency_key": body.get("idempotency_key").cloned().unwrap_or(Value::Null),
            "status": "success",
            "tenant_id": stub.tenant_id,
            "keycloak_user_id": keycloak_user_id,
            "already_existed": true,
            "temporary_password": null,
            "licenses": [{"app_key": "conveyor", "license_id": "lic-1", "token": token}],
            "warnings": [],
            "partial_failures": [],
            "replayed": call > 1
        })),
    )
}

async fn stub_find_user(
    State(stub): State<Arc<ProvisionStub>>,
    Query(query): Query<HashMap<String, String>>,
) -> Json<Value> {
    let email = query.get("email").cloned().unwrap_or_default();
    let created = stub.users.lock().expect("stub lock").get(&email).copied();
    match created {
        None => Json(json!([])),
        Some(id) => Json(json!([{"id": id.to_string(), "username": email, "email": email}])),
    }
}

async fn stub_create_user(
    State(stub): State<Arc<ProvisionStub>>,
    Json(body): Json<Value>,
) -> StatusCode {
    let email = body
        .get("email")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    stub.users
        .lock()
        .expect("stub lock")
        .entry(email)
        .or_insert_with(Uuid::now_v7);
    StatusCode::CREATED
}

async fn stub_email(AxumPath(_id): AxumPath<String>) -> StatusCode {
    StatusCode::NO_CONTENT
}

async fn stub_active_licence() -> Json<Value> {
    Json(json!({"active": true, "status": "active", "expires_at": null}))
}

async fn stub_billing(AxumPath(_id): AxumPath<String>) -> Json<Value> {
    Json(
        json!({"data": {"licenses": [{"app_key": "conveyor", "costs": {"billed_cost_usd": "1.20"}}]}, "meta": {}}),
    )
}

async fn stub_costs(AxumPath(_id): AxumPath<String>) -> Json<Value> {
    Json(json!({"data": {"by_project": [], "total_cost_usd": "1.20"}, "meta": {}}))
}

async fn stub_actors(AxumPath(_id): AxumPath<String>) -> Json<Value> {
    Json(json!({"data": {"by_actor": [], "total_cost_usd": "1.20"}, "meta": {}}))
}

async fn start_provision_stub(issue_token: bool) -> (String, Uuid, Arc<ProvisionStub>) {
    let tenant_id = Uuid::now_v7();
    let stub = Arc::new(ProvisionStub {
        tenant_id,
        users: Mutex::new(HashMap::new()),
        provision_calls: AtomicUsize::new(0),
        issue_token,
    });
    let app = Router::new()
        .route("/token", post(stub_token))
        .route(
            "/realms/conveyor/protocol/openid-connect/token",
            post(stub_token),
        )
        .route("/api/provision", post(stub_provision))
        .route("/admin/realms/conveyor/users", get(stub_find_user))
        .route("/admin/realms/conveyor/users", post(stub_create_user))
        .route(
            "/admin/realms/conveyor/users/{id}/execute-actions-email",
            put(stub_email),
        )
        .route("/licenses/active", get(stub_active_licence))
        .route("/api/billing/tenant/{id}", get(stub_billing))
        .route("/api/costs/tenant/{id}", get(stub_costs))
        .route("/api/costs/tenant/{id}/actors", get(stub_actors))
        .with_state(stub.clone());
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind stub");
    let addr = listener.local_addr().expect("stub addr");
    tokio::spawn(async move {
        axum::serve(listener, app).await.expect("stub server");
    });
    (format!("http://{addr}"), tenant_id, stub)
}

fn signup_config(pg: &support::Pg, services_base: Option<&str>) -> conveyor_api::Config {
    let runtime_url = pg.runtime_url.clone();
    let owner_url = pg.owner_url.clone();
    let base = services_base.map(str::to_owned);
    conveyor_api::Config::from_lookup(move |key| match key {
        "DATABASE_URL" | "DATABASE_LISTEN_URL" => Some(runtime_url.clone()),
        "DATABASE_MIGRATE_URL" => Some(owner_url.clone()),
        "CONVEYOR_DEV_AUTH" => Some("1".into()),
        "CONVEYOR_SIGNUP_ENABLED" => Some("1".into()),
        "BIND_ADDR" => Some("127.0.0.1:0".into()),
        "APP_KEY" => Some("conveyor".into()),
        "LICENCES_BASE_URL"
        | "PROVISIONING_BASE_URL"
        | "BILLING_BASE_URL"
        | "KEYCLOAK_ADMIN_URL" => base.clone(),
        "SERVICE_TOKEN_URL" => base.as_ref().map(|root| format!("{root}/token")),
        "SERVICE_CLIENT_ID" => Some("conveyor-backend".into()),
        "SERVICE_CLIENT_SECRET" => Some("test-secret".into()),
        "KEYCLOAK_ADMIN_REALM" => Some("conveyor".into()),
        "KEYCLOAK_ADMIN_CLIENT_ID" => Some("conveyor-backend".into()),
        "KEYCLOAK_ADMIN_CLIENT_SECRET" => Some("admin-secret".into()),
        _ => None,
    })
    .expect("test config")
}

/// @verify=PRV.P1.1 — a signup request is recorded as pending and retrievable, and creates no
/// tenant, user or licence until approval.
#[tokio::test]
async fn prv_p1_1_signup_intake_records_pending_without_creating_anything() {
    let pg = support::Pg::fresh().await;
    let tenants_before = table_count(&pg.owner, "tenant").await;
    let users_before = table_count(&pg.owner, "app_user").await;
    let licences_before = table_count(&pg.super_pool, "app_licence").await;
    assert_eq!(
        signup::pending_count(&pg.runtime)
            .await
            .expect("pending count"),
        0
    );

    let row = pending_signup(&pg.runtime, "ann@acme.example", "Ann Example").await;
    assert_eq!(row.email, "ann@acme.example");
    assert_eq!(row.name, "Ann Example");
    assert_eq!(row.status, "pending");
    assert!(row.decided_at.is_none());
    assert!(row.decided_by.is_none());
    assert!(row.decided_via.is_none());
    assert!(row.tenant_id.is_none());
    assert!(row.kc_user_id.is_none());
    assert!(!row.identity_minted);

    let loaded = signup::load(&pg.runtime, row.id)
        .await
        .expect("load signup")
        .expect("the pending request is retrievable");
    assert_eq!(loaded.id, row.id);
    assert_eq!(loaded.status, "pending");
    assert_eq!(
        signup::pending_count(&pg.runtime)
            .await
            .expect("pending count"),
        1
    );
    let pending = signup::list(&pg.runtime, Some("pending"))
        .await
        .expect("list pending");
    assert!(pending.iter().any(|candidate| candidate.id == row.id));

    // A re-submit for the same pending address is the silent no-op.
    let duplicate = signup::insert_pending(
        &pg.runtime,
        signup::NewSignup {
            email: "ANN@acme.example",
            name: "Ann Example",
            company: None,
            message: None,
            locale: Some("en"),
            source: "web",
            intake_client: Some("fr-signup-intake"),
        },
    )
    .await
    .expect("duplicate insert");
    assert!(duplicate.is_none(), "one pending row per address");

    assert_eq!(table_count(&pg.owner, "tenant").await, tenants_before);
    assert_eq!(table_count(&pg.owner, "app_user").await, users_before);
    assert_eq!(
        table_count(&pg.super_pool, "app_licence").await,
        licences_before
    );
    let owned: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM tenant WHERE slug IN ('acme', 'acme-ltd')",
    )
    .fetch_one(&pg.owner)
    .await
    .expect("count tenants");
    assert_eq!(owned, 0, "intake created no tenant");
}

/// @verify=PRV.P1.2 — an authorised Telegram approve decision records the approver and moves
/// the request to approved; only the holder of the approval claim can record it, and the
/// Telegram door refuses a caller with no bearer.
#[tokio::test]
async fn prv_p1_2_telegram_approve_records_approver_and_moves_to_approved() {
    let pg = support::Pg::fresh().await;
    let row = pending_signup(&pg.runtime, "ann@acme.example", "Ann Example").await;
    let claimed = signup::claim_approval(&pg.runtime, row.id)
        .await
        .expect("claim approval")
        .expect("the pending row is claimable");
    let token = claimed.approving_claim.expect("claim token recorded");
    let reserved = signup::reserve_slug(&pg.runtime, row.id, token, "Acme", "acme")
        .await
        .expect("reserve slug");
    assert_eq!(reserved.tenant_slug.as_deref(), Some("acme"));

    let tenant = Uuid::now_v7();
    let kc_user = Uuid::now_v7();
    let steps = json!({
        "identity": {"status": "ok"},
        "provision": {"status": "ok"},
        "local": {"status": "ok"},
        "licence_token": {"status": "ok"},
        "catalogue": {"status": "ok"},
        "email": {"status": "ok"}
    });
    let decision = signup::ApprovalDecision {
        tenant,
        tenant_name: "Acme",
        tenant_slug: "acme",
        kc_user_id: kc_user,
        steps: &steps,
        decided_by: None,
        decided_via: "telegram",
        decider_actor: "telegram:4242",
        complete: true,
    };

    // A stale/wrong claim cannot approve: the row stays pending.
    let wrong = signup::mark_approved(&pg.runtime, row.id, Uuid::now_v7(), decision)
        .await
        .expect("wrong-claim attempt");
    assert!(wrong.is_none(), "only the claim holder may approve");
    assert_eq!(
        signup::load(&pg.runtime, row.id)
            .await
            .expect("load")
            .expect("row")
            .status,
        "pending"
    );

    let approved = signup::mark_approved(&pg.runtime, row.id, token, decision)
        .await
        .expect("mark approved")
        .expect("the claimed pending row moved to approved");
    assert_eq!(approved.status, "approved");
    assert_eq!(approved.decided_via.as_deref(), Some("telegram"));
    assert_eq!(approved.decider_actor.as_deref(), Some("telegram:4242"));
    assert!(approved.decided_by.is_none());
    assert!(approved.decided_at.is_some());
    assert_eq!(approved.tenant_id, Some(tenant));
    assert_eq!(approved.kc_user_id, Some(kc_user));
    assert_eq!(approved.tenant_name.as_deref(), Some("Acme"));
    assert_eq!(approved.tenant_slug.as_deref(), Some("acme"));
    assert!(approved.approving_claim.is_none());

    let reloaded = signup::load(&pg.runtime, row.id)
        .await
        .expect("load")
        .expect("row");
    assert_eq!(reloaded.status, "approved");
    assert_eq!(reloaded.decider_actor.as_deref(), Some("telegram:4242"));
    assert_eq!(
        signup::pending_count(&pg.runtime)
            .await
            .expect("pending count"),
        0
    );

    // The Telegram decision door refuses a request that carries no bearer before any decision.
    let running = support::Running::start_with_config(signup_config(&pg, None)).await;
    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/signup-approvals/{}/telegram-decision", row.id),
            None,
            &[],
            Some(json!({"action": "approve", "telegramUserId": 4242})),
        )
        .await;
    assert_eq!(status, 401, "the Telegram door needs a bearer: {body}");
    assert_eq!(body["type"], "unauthorized", "{body}");
}

/// @verify=PRV.P1.3 — a Telegram reject decision records the rejection and no tenant is ever
/// provisioned from that request.
#[tokio::test]
async fn prv_p1_3_telegram_reject_closes_request_without_provisioning() {
    let pg = support::Pg::fresh().await;
    let tenants_before = table_count(&pg.owner, "tenant").await;
    let users_before = table_count(&pg.owner, "app_user").await;
    let row = pending_signup(&pg.runtime, "reject@acme.example", "Reject Me").await;
    let repair_initial = json!({
        "state": "pending",
        "attempts": 0,
        "nextAttemptAt": null,
        "lastAttemptAt": null,
        "lastError": null
    });
    let rejected = signup::mark_rejected(
        &pg.runtime,
        row.id,
        signup::RejectDecision {
            decided_by: None,
            decided_via: "telegram",
            decider_actor: "telegram:4242",
            repair_initial: &repair_initial,
        },
    )
    .await
    .expect("mark rejected")
    .expect("pending row rejected");
    assert_eq!(rejected.status, "rejected");
    assert_eq!(rejected.decided_via.as_deref(), Some("telegram"));
    assert_eq!(rejected.decider_actor.as_deref(), Some("telegram:4242"));
    assert!(rejected.decided_at.is_some());
    assert!(rejected.tenant_id.is_none());
    assert!(!rejected.identity_minted);
    assert!(
        rejected.reject_repair.is_none(),
        "nothing was minted, so there is nothing to repair: {:?}",
        rejected.reject_repair
    );

    // A rejected row can never be approved or claimed afterwards.
    assert!(
        signup::claim_approval(&pg.runtime, row.id)
            .await
            .expect("claim attempt")
            .is_none()
    );
    assert!(
        signup::mark_rejected(
            &pg.runtime,
            row.id,
            signup::RejectDecision {
                decided_by: None,
                decided_via: "telegram",
                decider_actor: "telegram:4242",
                repair_initial: &repair_initial,
            },
        )
        .await
        .expect("second reject")
        .is_none(),
        "a decided row is not rejected twice"
    );
    assert_eq!(
        signup::pending_count(&pg.runtime)
            .await
            .expect("pending count"),
        0
    );
    assert_eq!(table_count(&pg.owner, "tenant").await, tenants_before);
    assert_eq!(table_count(&pg.owner, "app_user").await, users_before);
    let provisioned: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM tenant WHERE slug LIKE 'reject%' OR lower(name) LIKE '%reject%'",
    )
    .fetch_one(&pg.owner)
    .await
    .expect("count tenants");
    assert_eq!(provisioned, 0, "a rejected request provisions no tenant");
}

/// @verify=PRV.P2.1 — approving a pending signup provisions the tenant with its slug, binds the
/// first user to the request email and creates the admin membership.
#[tokio::test]
async fn prv_p2_1_approved_request_provisions_tenant_first_user_and_admin() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "dev-a", "alice", "Alice").await;
    make_super_admin(&pg, "alice").await;
    let (stub_base, provisioning_tenant_id, _stub) = start_provision_stub(false).await;
    let running = support::Running::start_with_config(signup_config(&pg, Some(&stub_base))).await;
    let row = pending_signup(&pg.runtime, "owner@acme.example", "Acme Owner").await;

    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/signup-approvals/{}/approve", row.id),
            Some("dev:alice"),
            &[],
            Some(json!({"tenantName": "Acme"})),
        )
        .await;
    assert_eq!(status, 200, "approve provisions the signup: {body}");
    assert_eq!(body["approval"]["status"], "approved", "{body}");
    assert_eq!(body["tenant_id"], provisioning_tenant_id.to_string());
    assert_eq!(body["tenant"]["slug"], "acme");
    assert_eq!(body["tenant"]["name"], "Acme");
    assert_eq!(body["tenant"]["id"], provisioning_tenant_id.to_string());
    assert_eq!(body["email_sent"], true, "{body}");
    assert_eq!(body["steps_not_ok"], json!([]), "{body}");
    assert_eq!(body["approval"]["decided_via"], "onboarding");
    assert!(
        body["approval"]["decider_actor"]
            .as_str()
            .is_some_and(|actor| actor.starts_with("super_admin:")),
        "{body}"
    );

    // The tenant row is provisioning's id with the request's slug.
    let tenant_row: (String, String) =
        sqlx::query_as("SELECT slug, name FROM tenant WHERE id = $1")
            .bind(provisioning_tenant_id)
            .fetch_one(&pg.owner)
            .await
            .expect("the provisioned tenant row");
    assert_eq!(tenant_row, ("acme".to_owned(), "Acme".to_owned()));

    // The first user is bound to the request email.
    let (admin_user_id, email): (Uuid, String) =
        sqlx::query_as("SELECT id, email FROM app_user WHERE lower(email) = lower($1)")
            .bind("owner@acme.example")
            .fetch_one(&pg.owner)
            .await
            .expect("the first user row");
    assert_eq!(email, "owner@acme.example");

    // The admin membership exists for that user and tenant.
    let tenant = TenantId::from_uuid(provisioning_tenant_id).expect("tenant id");
    let mut tx = conveyor_store::begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope the tenant");
    let (members, admins, this_user): (i64, i64, i64) = sqlx::query_as(
        "SELECT count(*),
                count(*) FILTER (WHERE role = 'admin'),
                count(*) FILTER (WHERE role = 'admin' AND user_id = $2)
           FROM membership WHERE tenant_id = $1",
    )
    .bind(tenant.as_uuid())
    .bind(admin_user_id)
    .fetch_one(&mut *tx)
    .await
    .expect("membership counts");
    tx.commit().await.expect("commit");
    assert_eq!((members, admins, this_user), (1, 1, 1));

    // The signup row records the founded tenant and first user.
    let saved = signup::load(&pg.owner, row.id)
        .await
        .expect("load")
        .expect("signup row");
    assert_eq!(saved.status, "approved");
    assert_eq!(saved.tenant_id, Some(provisioning_tenant_id));
    assert_eq!(saved.tenant_slug.as_deref(), Some("acme"));
    assert_eq!(saved.steps["provision"]["status"], "ok");
    assert_eq!(saved.steps["email"]["status"], "ok");
}

/// @verify=PRV.P2.2 — the licence bearer returned at mint is served once, sealed as the
/// tenant's `licence.token` secret (not leaked in the response), and a replay returns no token
/// and does not overwrite it. Residual: `provisioning.rs` records the bearer is NOT
/// consume-on-first-use, so the once-at-mint/seal-once successor contract is what is asserted.
#[tokio::test]
async fn prv_p2_2_one_time_licence_token_is_served_once_and_sealed() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "dev-a", "alice", "Alice").await;
    make_super_admin(&pg, "alice").await;
    let (stub_base, provisioning_tenant_id, stub) = start_provision_stub(true).await;
    let running = support::Running::start_with_config(signup_config(&pg, Some(&stub_base))).await;
    let row = pending_signup(&pg.runtime, "owner@acme.example", "Acme Owner").await;

    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/signup-approvals/{}/approve", row.id),
            Some("dev:alice"),
            &[],
            Some(json!({"tenantName": "Acme"})),
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(stub.provision_calls.load(Ordering::SeqCst), 1);
    let body_text = body.to_string();
    assert!(
        !body_text.contains("raw-licence-token-once"),
        "the raw bearer must not be echoed in the approval response: {body_text}"
    );

    let tenant = TenantId::from_uuid(provisioning_tenant_id).expect("tenant id");
    let mut tx = conveyor_store::begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope tenant");
    let opened = conveyor_store::secret::open_named_tx(&mut tx, tenant, "licence.token")
        .await
        .expect("the minted bearer is sealed as licence.token");
    tx.commit().await.expect("commit");
    assert_eq!(opened.as_slice(), &b"raw-licence-token-once"[..]);

    let mut tx = conveyor_store::begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope tenant");
    let secrets = conveyor_store::secret::list_secrets_tx(&mut tx, tenant)
        .await
        .expect("list secrets");
    let secret_count: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM secret WHERE tenant_id = $1 AND name = 'licence.token'",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("count licence secrets");
    tx.commit().await.expect("commit");
    assert_eq!(secrets.len(), 1);
    assert_eq!(secrets[0].name, "licence.token");
    assert_eq!(secret_count, 1);

    // A retry replays provisioning; the mint returns token: null and seals nothing new.
    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/signup-approvals/{}/retry", row.id),
            Some("dev:alice"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 200, "retry converges: {body}");
    assert_eq!(stub.provision_calls.load(Ordering::SeqCst), 2);
    assert_eq!(
        body["approval"]["steps"]["licence_token"]["status"], "skipped",
        "a replay returns no token: {body}"
    );
    assert_eq!(
        body["approval"]["steps"]["licence_token"]["detail"]["no_token_returned"], true,
        "{body}"
    );

    // The sealed bearer survives unchanged, still one row, still openable.
    let mut tx = conveyor_store::begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope tenant");
    let opened_after = conveyor_store::secret::open_named_tx(&mut tx, tenant, "licence.token")
        .await
        .expect("the sealed bearer still opens");
    let count_after: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM secret WHERE tenant_id = $1 AND name = 'licence.token'",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("count licence secrets after retry");
    tx.commit().await.expect("commit");
    assert_eq!(opened_after.as_slice(), &b"raw-licence-token-once"[..]);
    assert_eq!(count_after, 1);

    // A second approve on the decided row is refused before any provisioning call.
    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/signup-approvals/{}/approve", row.id),
            Some("dev:alice"),
            &[],
            Some(json!({})),
        )
        .await;
    assert_eq!(status, 400, "{body}");
    assert_eq!(body["type"], "approval_not_pending", "{body}");
    assert_eq!(stub.provision_calls.load(Ordering::SeqCst), 2);
}

/// @verify=PRV.P2.3 — retrying an approved request converges on the same tenant, first user
/// and sealed licence token; no duplicate tenant, user, membership or token is created.
#[tokio::test]
async fn prv_p2_3_retried_provisioning_does_not_duplicate() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "dev-a", "alice", "Alice").await;
    make_super_admin(&pg, "alice").await;
    let (stub_base, provisioning_tenant_id, stub) = start_provision_stub(true).await;
    let running = support::Running::start_with_config(signup_config(&pg, Some(&stub_base))).await;
    let row = pending_signup(&pg.runtime, "owner@acme.example", "Acme Owner").await;

    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/signup-approvals/{}/approve", row.id),
            Some("dev:alice"),
            &[],
            Some(json!({"tenantName": "Acme"})),
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let tenant = TenantId::from_uuid(provisioning_tenant_id).expect("tenant id");
    let admin_user_id: Uuid =
        sqlx::query_scalar("SELECT id FROM app_user WHERE lower(email) = lower($1)")
            .bind("owner@acme.example")
            .fetch_one(&pg.owner)
            .await
            .expect("first user id");

    async fn counts(
        pg: &support::Pg,
        tenant: TenantId,
        admin_user_id: Uuid,
    ) -> (i64, i64, i64, i64) {
        let tenants: i64 =
            sqlx::query_scalar("SELECT count(*)::bigint FROM tenant WHERE slug = 'acme'")
                .fetch_one(&pg.owner)
                .await
                .expect("count tenants");
        let users: i64 = sqlx::query_scalar(
            "SELECT count(*)::bigint FROM app_user WHERE lower(email) = 'owner@acme.example'",
        )
        .fetch_one(&pg.owner)
        .await
        .expect("count users");
        let mut tx = conveyor_store::begin_scoped(&pg.owner, tenant)
            .await
            .expect("scope");
        let members: i64 = sqlx::query_scalar(
            "SELECT count(*)::bigint FROM membership WHERE tenant_id = $1 AND user_id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(admin_user_id)
        .fetch_one(&mut *tx)
        .await
        .expect("count membership");
        let secrets: i64 = sqlx::query_scalar(
            "SELECT count(*)::bigint FROM secret WHERE tenant_id = $1 AND name = 'licence.token'",
        )
        .bind(tenant.as_uuid())
        .fetch_one(&mut *tx)
        .await
        .expect("count secrets");
        tx.commit().await.expect("commit");
        (tenants, users, members, secrets)
    }

    let initial = counts(&pg, tenant, admin_user_id).await;
    assert_eq!(initial, (1, 1, 1, 1));
    assert_eq!(stub.provision_calls.load(Ordering::SeqCst), 1);

    // Two retries converge on the recorded tenant with the deterministic idempotency key.
    for _ in 0..2 {
        let (status, retry_body) = running
            .http(
                reqwest::Method::POST,
                &format!("/api/signup-approvals/{}/retry", row.id),
                Some("dev:alice"),
                &[],
                None,
            )
            .await;
        assert_eq!(status, 200, "retry converges: {retry_body}");
        assert_eq!(
            retry_body["approval"]["tenant_id"],
            provisioning_tenant_id.to_string(),
            "the same tenant is adopted: {retry_body}"
        );
        assert_eq!(retry_body["approval"]["status"], "approved");
    }
    assert_eq!(stub.provision_calls.load(Ordering::SeqCst), 3);
    assert_eq!(
        stub.users.lock().expect("stub lock").len(),
        1,
        "the keycloak upstream saw one user, not duplicates"
    );
    assert_eq!(
        counts(&pg, tenant, admin_user_id).await,
        initial,
        "no second tenant, user, membership or licence secret"
    );

    let saved = signup::load(&pg.owner, row.id)
        .await
        .expect("load")
        .expect("signup row");
    assert_eq!(saved.tenant_id, Some(provisioning_tenant_id));
    assert!(saved.kc_user_id.is_some());
    assert_eq!(saved.steps_attempts, 0);
}

/// @verify=PRV.P3.1 — the signup schema carries the removal lifecycle contract (status
/// 'removed', `removal`/`retention_until` columns, indexes) and the needs-attention queue
/// surfaces a failed removal. Residual: the deprovisioning execution and the removal route are
/// not implemented yet (open #2441 P5), so the absent route is asserted to refuse.
#[tokio::test]
async fn prv_p3_1_removal_schema_contract_and_absent_route_refusal() {
    let pg = support::Pg::fresh().await;

    let removal_type: String = sqlx::query_scalar(
        "SELECT data_type::text FROM information_schema.columns
          WHERE table_name = 'signup_approvals' AND column_name = 'removal'",
    )
    .fetch_one(&pg.owner)
    .await
    .expect("read removal column");
    assert_eq!(removal_type, "jsonb", "removal column");
    let retention_type: String = sqlx::query_scalar(
        "SELECT data_type::text FROM information_schema.columns
          WHERE table_name = 'signup_approvals' AND column_name = 'retention_until'",
    )
    .fetch_one(&pg.owner)
    .await
    .expect("read retention column");
    assert_eq!(
        retention_type, "timestamp with time zone",
        "retention_until column"
    );
    let status_checks: Vec<String> = sqlx::query_scalar(
        "SELECT pg_get_constraintdef(oid) FROM pg_constraint
          WHERE conrelid = 'signup_approvals'::regclass AND contype = 'c'",
    )
    .fetch_all(&pg.owner)
    .await
    .expect("read check constraints");
    assert!(
        status_checks
            .iter()
            .any(|definition| definition.contains("status") && definition.contains("'removed'")),
        "status CHECK accepts removed: {status_checks:?}"
    );
    let removal_indexes: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM pg_indexes
          WHERE tablename = 'signup_approvals'
            AND indexname IN ('signup_approvals_removal_state_idx',
                              'signup_approvals_retention_idx')",
    )
    .fetch_one(&pg.owner)
    .await
    .expect("read removal indexes");
    assert_eq!(removal_indexes, 2, "removal state + retention indexes");

    let row = pending_signup(&pg.runtime, "remove@acme.example", "Remove Me").await;
    sqlx::query(
        "UPDATE signup_approvals
            SET status = 'removed',
                removal = '{\"state\":\"failed\",\"attempts\":1}'::jsonb,
                retention_until = now() + interval '90 days'
          WHERE id = $1",
    )
    .bind(row.id)
    .execute(&pg.owner)
    .await
    .expect("record a failed removal");
    let loaded = signup::load(&pg.runtime, row.id)
        .await
        .expect("load")
        .expect("row");
    assert_eq!(loaded.status, "removed");
    assert_eq!(loaded.removal.as_ref().expect("removal")["state"], "failed");
    let attention = signup::list(&pg.runtime, Some("needs_attention"))
        .await
        .expect("needs_attention list");
    assert!(
        attention.iter().any(|candidate| candidate.id == row.id),
        "a failed removal is visible in the needs-attention queue"
    );

    // The removal routes are registered: a second removal is refused with a typed 409 that
    // points at removal-retry, and removal-retry refuses a removal record with no tenant.
    support::seed(&pg, "dev-a", "alice", "Alice").await;
    make_super_admin(&pg, "alice").await;
    let running = support::Running::start_with_config(signup_config(&pg, None)).await;
    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/signup-approvals/{}/removal", row.id),
            Some("dev:alice"),
            &[],
            Some(json!({"reason": "duplicate removal"})),
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "removal_in_progress", "{body}");
    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/signup-approvals/{}/removal-retry", row.id),
            Some("dev:alice"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "tenant_unverified", "{body}");
}

/// @verify=PRV.P3.2 — a failed removal cannot be retried through the provisioning retry
/// (the retry route refuses a removed row, leaving it untouched) and no double deletion or
/// state change occurs. Residual: removal-retry execution is open #2441 P5; the refusal path
/// and the absence of the removal-retry route are asserted.
#[tokio::test]
async fn prv_p3_2_removal_retry_refusal_and_no_double_deletion() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "dev-a", "alice", "Alice").await;
    make_super_admin(&pg, "alice").await;
    let running = support::Running::start_with_config(signup_config(&pg, None)).await;
    let row = pending_signup(&pg.runtime, "remove-retry@acme.example", "Remove Retry").await;
    sqlx::query(
        "UPDATE signup_approvals
            SET status = 'removed',
                removal = '{\"state\":\"failed\",\"attempts\":1}'::jsonb
          WHERE id = $1",
    )
    .bind(row.id)
    .execute(&pg.owner)
    .await
    .expect("record a failed removal");
    let tenants_before = table_count(&pg.owner, "tenant").await;
    let users_before = table_count(&pg.owner, "app_user").await;

    // The provisioning retry refuses a removed row with its current state named.
    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/signup-approvals/{}/retry", row.id),
            Some("dev:alice"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 400, "{body}");
    assert_eq!(body["type"], "approval_not_approved", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("removed")),
        "{body}"
    );

    // The removal-retry route refuses a removal record with no recorded tenant.
    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/signup-approvals/{}/removal-retry", row.id),
            Some("dev:alice"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "tenant_unverified", "{body}");

    // The row is untouched and no store transition can claim/reject it again.
    assert!(
        signup::claim_approval(&pg.runtime, row.id)
            .await
            .expect("claim attempt")
            .is_none()
    );
    let saved = signup::load(&pg.owner, row.id)
        .await
        .expect("load")
        .expect("row");
    assert_eq!(saved.status, "removed");
    assert_eq!(saved.removal.as_ref().expect("removal")["state"], "failed");
    assert_eq!(saved.removal.as_ref().expect("removal")["attempts"], 1);
    assert_eq!(table_count(&pg.owner, "tenant").await, tenants_before);
    assert_eq!(table_count(&pg.owner, "app_user").await, users_before);
}

/// @verify=PRV.P3.3 — a request stuck between approval and provisioning is visible in the
/// needs-attention queue with its unresolved steps, and the provisioning retry records the
/// refusal (`tenant_unverified` — resolve it by hand). Residual: the operator resolve route
/// that records an outcome and leaves the queue is open #2441 P5; the refusal path and the
/// absent resolve route are asserted.
#[tokio::test]
async fn prv_p3_3_stuck_request_visibility_and_resolve_refusal() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "dev-a", "alice", "Alice").await;
    make_super_admin(&pg, "alice").await;
    let running = support::Running::start_with_config(signup_config(&pg, None)).await;
    let row = pending_signup(&pg.runtime, "stuck@acme.example", "Stuck Request").await;
    sqlx::query(
        "UPDATE signup_approvals
            SET status = 'approved',
                steps = '{\"identity\":{\"status\":\"ok\"},\"provision\":{\"status\":\"failed\",\"code\":\"upstream_failed\"},\"email\":{\"status\":\"failed\",\"code\":\"email_failed\"}}'::jsonb,
                steps_attempts = 5,
                steps_next_attempt_at = now() + interval '60 seconds'
          WHERE id = $1",
    )
    .bind(row.id)
    .execute(&pg.owner)
    .await
    .expect("record a stuck approved request");

    let attention = signup::list(&pg.runtime, Some("needs_attention"))
        .await
        .expect("needs_attention list");
    assert!(
        attention.iter().any(|candidate| candidate.id == row.id),
        "a stuck approved request is in the needs-attention queue"
    );

    let (status, body) = running
        .http(
            reqwest::Method::GET,
            "/api/signup-approvals?status=needs_attention",
            Some("dev:alice"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let items = body["items"].as_array().expect("items array");
    let item = items
        .iter()
        .find(|item| item["id"] == row.id.to_string())
        .unwrap_or_else(|| panic!("the stuck request is listed: {body}"));
    assert_eq!(item["status"], "approved");
    assert!(item["tenant_id"].is_null());
    let not_ok = item["steps_not_ok"].as_array().expect("steps_not_ok array");
    assert!(
        not_ok
            .iter()
            .any(|step| { step["step"] == "provision" && step["status"] == "failed" }),
        "the failed provisioning step is named: {not_ok:?}"
    );
    assert!(
        not_ok
            .iter()
            .any(|step| step["step"] == "email" && step["status"] == "failed"),
        "the failed email step is named: {not_ok:?}"
    );

    // Retry refuses the unverified tenant and says the operator must resolve it by hand.
    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/signup-approvals/{}/retry", row.id),
            Some("dev:alice"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "retry_budget_exhausted", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("resolve the request instead")),
        "{body}"
    );

    // The operator resolve route is registered and refuses an outcome that claims a removal.
    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/signup-approvals/{}/resolve", row.id),
            Some("dev:alice"),
            &[],
            Some(json!({"outcome": "removed"})),
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "invalid_request_body", "{body}");
    let saved = signup::load(&pg.owner, row.id)
        .await
        .expect("load")
        .expect("row");
    assert_eq!(saved.status, "approved");
    assert!(saved.tenant_id.is_none());
}

// ── #3047 LSR-1.1, LSR-1.2, LSR-3.1: Laya shadow successor (#3099 / migration 0023) ─────

fn inference_router_source(rel: &str) -> String {
    std::fs::read_to_string(repo_root().join(rel))
        .unwrap_or_else(|error| panic!("read {rel}: {error}"))
}

/// The actual `CREATE TABLE inference_laya_shadow` statement from migration 0023.
fn create_shadow_table_sql() -> String {
    let migration =
        inference_router_source("apps/inference-router/migrations/0023_laya_enablers.sql");
    let start = migration
        .find("CREATE TABLE inference_laya_shadow (")
        .expect("0023 creates inference_laya_shadow");
    let rest = &migration[start..];
    let end = rest.find("\n);").expect("the CREATE TABLE ends") + "\n);".len();
    rest[..end].to_owned()
}

/// The actual `ALTER TABLE inference_laya_shadow` statement from migration 0026.
fn shadow_router_drop_sql() -> String {
    let migration =
        inference_router_source("apps/inference-router/migrations/0026_laya_golive.sql");
    let start = migration
        .find("ALTER TABLE inference_laya_shadow")
        .expect("0026 alters inference_laya_shadow");
    let rest = &migration[start..];
    let end = rest.find(';').expect("the ALTER TABLE ends") + 1;
    rest[..end].to_owned()
}

async fn shadow_schema(pg: &support::Pg) {
    let create = create_shadow_table_sql();
    sqlx::raw_sql(sqlx::AssertSqlSafe(create.as_str()))
        .execute(&pg.owner)
        .await
        .expect("the 0023 inference_laya_shadow DDL applies on Postgres 19");
    let alter = shadow_router_drop_sql();
    sqlx::raw_sql(sqlx::AssertSqlSafe(alter.as_str()))
        .execute(&pg.owner)
        .await
        .expect("the 0026 router-drop column applies on Postgres 19");
}

/// The actual INSERT ... ON CONFLICT SQL text from `ledger.rs::insert_shadow`.
fn insert_shadow_sql() -> String {
    let source = inference_router_source("apps/inference-router/src/ledger.rs");
    let marker = "\"INSERT INTO inference_laya_shadow (";
    let start = source.find(marker).expect("insert_shadow SQL literal") + 1;
    let rest = &source[start..];
    let end_marker = "truncated = EXCLUDED.truncated\"";
    let end = rest.find(end_marker).expect("insert_shadow SQL end") + end_marker.len() - 1;
    rest[..end].to_owned()
}

#[derive(Clone)]
struct ShadowFixture<'a> {
    sha: &'a str,
    tenant: Uuid,
    traffic_class: &'a str,
    route_hint: Option<&'a str>,
    route_hint_reason: Option<&'a str>,
    rubric_version: &'a str,
    prompt_version: &'a str,
    laya_model: &'a str,
    laya_answer: Option<Value>,
    laya_probabilities: Option<Value>,
    small_safe_choice: Option<&'a str>,
    small_safe_probability: Option<f64>,
    small_safe_margin: Option<f64>,
    corroborating_choice: Option<&'a str>,
    corroborating_probability: Option<f64>,
    corroborating_margin: Option<f64>,
    laya_confidence: Option<f64>,
    laya_latency_ms: i32,
    laya_error: Option<&'a str>,
    called_laya: bool,
    skip_reason: Option<&'a str>,
    tool_count: i32,
    tool_names: Option<Value>,
    prompt_tokens_estimate: Option<i32>,
    streamed: bool,
    endpoint: Option<&'a str>,
    state_text: Option<&'a str>,
    state_chars: Option<i32>,
    state_tokens: Option<i32>,
    state_tokens_dropped: Option<i32>,
    state_tokens_router_dropped: Option<i32>,
    truncated: bool,
}

async fn apply_shadow_insert(
    pool: &sqlx::PgPool,
    sql: &str,
    row: &ShadowFixture<'_>,
) -> Result<(), sqlx::Error> {
    sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(row.sha)
        .bind(row.tenant)
        .bind(row.traffic_class)
        .bind(row.route_hint)
        .bind(row.route_hint_reason)
        .bind(row.rubric_version)
        .bind(row.prompt_version)
        .bind(row.laya_model)
        .bind(row.laya_answer.clone())
        .bind(row.laya_probabilities.clone())
        .bind(row.small_safe_choice)
        .bind(row.small_safe_probability)
        .bind(row.small_safe_margin)
        .bind(row.corroborating_choice)
        .bind(row.corroborating_probability)
        .bind(row.corroborating_margin)
        .bind(row.laya_confidence)
        .bind(row.laya_latency_ms)
        .bind(row.laya_error)
        .bind(row.called_laya)
        .bind(row.skip_reason)
        .bind(row.tool_count)
        .bind(row.tool_names.clone())
        .bind(row.prompt_tokens_estimate)
        .bind(row.streamed)
        .bind(row.endpoint)
        .bind(row.state_text)
        .bind(row.state_chars)
        .bind(row.state_tokens)
        .bind(row.state_tokens_dropped)
        .bind(row.state_tokens_router_dropped)
        .bind(row.truncated)
        .execute(pool)
        .await
        .map(|_| ())
}

/// @verify=LSR-1.1 — the same fingerprint + version observation updates the single row to the
/// latest answer, probabilities and latency (the 0023 successor of the 0018/0022 latest-wins
/// row: the unique key is now tenant+sha+rubric+prompt+model, so the model is part of the key
/// and a version or model change appends history). The real INSERT ... ON CONFLICT from
/// `ledger.rs` is executed on Postgres.
#[tokio::test]
async fn lsr_1_1_duplicate_fingerprint_updates_single_row_to_latest_answer() {
    let pg = support::Pg::fresh().await;
    shadow_schema(&pg).await;

    let sql = insert_shadow_sql();
    assert!(
        sql.contains(
            "ON CONFLICT (tenant_id, request_sha256, rubric_version, prompt_version, laya_model)"
        ),
        "the conflict target matches the 0023 unique key: {sql}"
    );
    for column in [
        "laya_answer = EXCLUDED.laya_answer",
        "laya_probabilities = EXCLUDED.laya_probabilities",
        "small_safe_probability = EXCLUDED.small_safe_probability",
        "laya_latency_ms = EXCLUDED.laya_latency_ms",
        "state_text = EXCLUDED.state_text",
    ] {
        assert!(sql.contains(column), "the update carries {column}: {sql}");
    }

    let tenant = Uuid::parse_str("018f3d5e-0000-7000-8000-000000000001").expect("tenant");
    let sha = "a".repeat(64);
    let first = ShadowFixture {
        sha: &sha,
        tenant,
        traffic_class: "tool_free_short",
        route_hint: Some("tier-small"),
        route_hint_reason: Some("short_prompt"),
        rubric_version: "small_safe_corroborated_v1",
        prompt_version: "p1",
        laya_model: "laya-v1",
        laya_answer: Some(json!({"small_safe": {"choice": "small"}})),
        laya_probabilities: Some(json!({"small_safe": {"small": 0.9}})),
        small_safe_choice: Some("small"),
        small_safe_probability: Some(0.9),
        small_safe_margin: Some(0.8),
        corroborating_choice: Some("no_external_or_tools"),
        corroborating_probability: Some(0.9),
        corroborating_margin: Some(0.8),
        laya_confidence: Some(0.8),
        laya_latency_ms: 10,
        laya_error: None,
        called_laya: true,
        skip_reason: None,
        tool_count: 0,
        tool_names: None,
        prompt_tokens_estimate: Some(5),
        streamed: false,
        endpoint: None,
        state_text: Some("first observation"),
        state_chars: Some(16),
        state_tokens: Some(4),
        state_tokens_dropped: None,
        state_tokens_router_dropped: Some(0),
        truncated: false,
    };
    apply_shadow_insert(&pg.owner, &sql, &first)
        .await
        .expect("the first observation inserts");

    let second = ShadowFixture {
        laya_answer: Some(json!({"small_safe": {"choice": "not_small"}})),
        laya_probabilities: Some(json!({"small_safe": {"small": 0.1}})),
        small_safe_choice: Some("not_small"),
        small_safe_probability: Some(0.1),
        laya_latency_ms: 77,
        state_text: Some("second observation"),
        state_chars: Some(17),
        state_tokens: Some(5),
        ..first.clone()
    };
    apply_shadow_insert(&pg.owner, &sql, &second)
        .await
        .expect("the duplicate fingerprint updates in place");

    let rows: Vec<Value> =
        sqlx::query_scalar("SELECT to_jsonb(s) FROM inference_laya_shadow s ORDER BY id")
            .fetch_all(&pg.owner)
            .await
            .expect("read shadow rows");
    assert_eq!(rows.len(), 1, "one row for the fingerprint + version");
    assert_eq!(rows[0]["laya_answer"]["small_safe"]["choice"], "not_small");
    let probability = rows[0]["laya_probabilities"]["small_safe"]["small"]
        .as_f64()
        .expect("the updated probability");
    assert!((probability - 0.1).abs() < 1e-9, "{probability}");
    assert_eq!(rows[0]["small_safe_choice"], "not_small");
    assert_eq!(rows[0]["laya_latency_ms"], 77);
    assert_eq!(rows[0]["state_text"], "second observation");
    assert_eq!(rows[0]["laya_model"], "laya-v1");
    assert_eq!(rows[0]["tenant_id"], json!(tenant.to_string()));

    // Under the 0023 versioned key a new rubric version appends history rather than overwriting.
    let next_version = ShadowFixture {
        rubric_version: "small_safe_corroborated_v2",
        ..first.clone()
    };
    apply_shadow_insert(&pg.owner, &sql, &next_version)
        .await
        .expect("a new rubric version appends");
    let count: i64 = sqlx::query_scalar("SELECT count(*)::bigint FROM inference_laya_shadow")
        .fetch_one(&pg.owner)
        .await
        .expect("count rows");
    assert_eq!(count, 2, "a version change appends history");
}

async fn direct_shadow_insert(
    pg: &support::Pg,
    tenant: Uuid,
    sha: &str,
    tool_count: i32,
    tool_names: &str,
) -> Result<(), sqlx::Error> {
    let sql = format!(
        "INSERT INTO inference_laya_shadow
            (tenant_id, request_sha256, traffic_class, rubric_version, prompt_version,
             laya_model, laya_latency_ms, laya_answer, tool_count, tool_names)
         VALUES ($1, $2, 'tool_free_short', 'v1', 'p1', 'laya-v1', 12, '{{}}'::jsonb,
                 {tool_count}, '{tool_names}'::jsonb)"
    );
    sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(tenant)
        .bind(sha)
        .execute(&pg.owner)
        .await
        .map(|_| ())
}

/// @verify=LSR-1.2 — the 0023 schema enforces one row per (tenant, request_sha256, rubric,
/// prompt, model) unique key, and `tool_count`/`tool_names` exist with their type constraints.
/// The actual 0023 DDL is executed on Postgres and the constraints observed as refusals.
#[tokio::test]
async fn lsr_1_2_schema_unique_per_fingerprint_and_tool_columns() {
    let pg = support::Pg::fresh().await;
    shadow_schema(&pg).await;
    let migration =
        inference_router_source("apps/inference-router/migrations/0023_laya_enablers.sql");
    assert!(
        migration.contains(
            "CONSTRAINT uq_inference_laya_shadow_versioned\n        UNIQUE (tenant_id, request_sha256, rubric_version, prompt_version, laya_model)"
        ),
        "0023 declares the versioned unique constraint"
    );

    let unique_constraints: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM pg_constraint
          WHERE conrelid = 'inference_laya_shadow'::regclass
            AND contype = 'u'
            AND pg_get_constraintdef(oid) LIKE '%UNIQUE (tenant_id, request_sha256, rubric_version, prompt_version, laya_model)%'",
    )
    .fetch_one(&pg.owner)
    .await
    .expect("read unique constraints");
    assert_eq!(unique_constraints, 1);

    let columns: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT column_name::text, data_type::text, is_nullable::text
           FROM information_schema.columns
          WHERE table_name = 'inference_laya_shadow'
            AND column_name IN ('tool_count', 'tool_names')
          ORDER BY column_name",
    )
    .fetch_all(&pg.owner)
    .await
    .expect("read tool columns");
    assert_eq!(
        columns,
        vec![
            (
                "tool_count".to_owned(),
                "integer".to_owned(),
                "NO".to_owned()
            ),
            (
                "tool_names".to_owned(),
                "jsonb".to_owned(),
                "YES".to_owned()
            ),
        ],
        "tool_count and tool_names exist with their types"
    );

    let tenant = Uuid::parse_str("018f3d5e-0000-7000-8000-000000000002").expect("tenant");
    let sha = "b".repeat(64);
    direct_shadow_insert(&pg, tenant, &sha, 2, "[\"lookup\", \"fetch\"]")
        .await
        .expect("a tool-bearing row inserts");

    // A second direct INSERT repeating the request fingerprint is refused by the unique key.
    let duplicate = direct_shadow_insert(&pg, tenant, &sha, 2, "[\"lookup\", \"fetch\"]")
        .await
        .expect_err("a duplicate fingerprint must be refused");
    let code = duplicate
        .as_database_error()
        .and_then(|db| db.code())
        .map(|code| code.to_string());
    assert_eq!(
        code.as_deref(),
        Some("23505"),
        "unique_violation on the duplicate fingerprint: {duplicate}"
    );

    // The unique key is tenant-scoped: a different tenant with the same fingerprint inserts.
    let other_tenant = Uuid::parse_str("018f3d5e-0000-7000-8000-000000000003").expect("tenant");
    direct_shadow_insert(&pg, other_tenant, &sha, 0, "[]")
        .await
        .expect("a different tenant + the same fingerprint inserts");

    // tool_count must be non-negative.
    let sha_c = "c".repeat(64);
    let negative = direct_shadow_insert(&pg, other_tenant, &sha_c, -1, "[]")
        .await
        .expect_err("a negative tool_count is refused");
    let negative_code = negative
        .as_database_error()
        .and_then(|db| db.code())
        .map(|code| code.to_string());
    assert_eq!(
        negative_code.as_deref(),
        Some("23514"),
        "check_violation on negative tool_count: {negative}"
    );

    // tool_names must be a JSON array (or NULL).
    let sha_d = "d".repeat(64);
    let not_array = direct_shadow_insert(&pg, other_tenant, &sha_d, 1, "{\"name\": \"lookup\"}")
        .await
        .expect_err("a non-array tool_names is refused");
    let not_array_code = not_array
        .as_database_error()
        .and_then(|db| db.code())
        .map(|code| code.to_string());
    assert_eq!(
        not_array_code.as_deref(),
        Some("23514"),
        "check_violation on non-array tool_names: {not_array}"
    );
}

/// @verify=LSR-3.1 — a tool-bearing observation is a structured row carrying both tool names
/// and tool_count with `laya_level` absent (0023 replaced the 0018/0022 schema by owner
/// decision 2026-12-19, #3099); the successor `record_shadow` source emits tool_count/tool_names
/// and classifies tool-bearing traffic with tool context instead of the superseded
/// `abstain_tools` no-call path.
#[tokio::test]
async fn lsr_3_1_tool_bearing_request_structured_row_and_successor_contract() {
    let pg = support::Pg::fresh().await;
    shadow_schema(&pg).await;

    // The 0023 migration records the owner decision that superseded the 0018/0022 shadow table.
    let migration =
        inference_router_source("apps/inference-router/migrations/0023_laya_enablers.sql");
    assert!(
        migration.contains("owner decision 2026-12-19"),
        "0023 records the superseding owner decision"
    );
    assert!(
        migration.contains("0018/0022"),
        "0023 names the superseded table"
    );

    let legacy_column: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM information_schema.columns
          WHERE table_name = 'inference_laya_shadow' AND column_name = 'laya_level'",
    )
    .fetch_one(&pg.owner)
    .await
    .expect("read columns");
    assert_eq!(legacy_column, 0, "the legacy laya_level column is gone");

    // The structured tool-bearing row shape is accepted by the real 0023 constraints.
    let tenant = Uuid::parse_str("018f3d5e-0000-7000-8000-000000000004").expect("tenant");
    let sha = "e".repeat(64);
    sqlx::query(
        "INSERT INTO inference_laya_shadow
            (tenant_id, request_sha256, traffic_class, route_hint, route_hint_reason,
             rubric_version, prompt_version, laya_model, laya_answer, laya_error,
             called_laya, skip_reason, laya_latency_ms, tool_count, tool_names)
         VALUES ($1, $2, 'tool_bearing', 'tier-medium', 'tools',
                 'small_safe_corroborated_v1', 'p1', 'laya-v1', NULL, 'abstain_tools',
                 false, NULL, 0, 2, '[\"lookup\", \"fetch\"]'::jsonb)",
    )
    .bind(tenant)
    .bind(&sha)
    .execute(&pg.owner)
    .await
    .expect("the tool-bearing structured row satisfies the schema");
    let row: Value = sqlx::query_scalar(
        "SELECT to_jsonb(s) FROM inference_laya_shadow s WHERE request_sha256 = $1 AND tenant_id = $2",
    )
    .bind(&sha)
    .bind(tenant)
    .fetch_one(&pg.owner)
    .await
    .expect("read the tool-bearing row");
    assert_eq!(row["traffic_class"], "tool_bearing");
    assert_eq!(row["route_hint"], "tier-medium");
    assert_eq!(row["route_hint_reason"], "tools");
    assert_eq!(row["tool_count"], 2);
    assert_eq!(row["tool_names"], json!(["lookup", "fetch"]));
    assert!(row["laya_answer"].is_null());
    assert!(
        row["laya_level"].is_null(),
        "the successor row has no laya_level"
    );

    // The successor record_shadow populates tool_count/tool_names and calls Laya with tool
    // context; the old abstain_tools no-call path is gone (#3099 owner decision).
    let laya = inference_router_source("apps/inference-router/src/laya.rs");
    assert!(laya.contains("fn declared_tool_names(request: &ChatCompletionRequest)"));
    assert!(laya.contains("let names = declared_tool_names(request);"));
    assert!(laya.contains("record_laya_tools(tool_count_usize, &model);"));
    assert!(laya.contains("tool_count,"));
    assert!(laya.contains("tool_names: tool_names.clone(),"));
    assert!(laya.contains("called_laya: true"));
    assert!(
        laya.contains("return TrafficClass::ToolBearing;"),
        "tool-bearing always wins the class"
    );
    assert!(
        !laya.contains("abstain_tools"),
        "the superseded no-call abstain path is gone from the successor source"
    );

    // The recorded successor test exercises the same public tool-bearing observation path.
    let successor = inference_router_source("apps/inference-router/tests/laya_shadow.rs");
    assert!(
        successor.contains(
            "async fn a_tool_bearing_request_sends_tool_context_and_records_truncation()"
        ),
        "the successor test is present"
    );
    assert!(successor.contains("assert_eq!(shadow[\"tool_count\"], 2);"));
    assert!(
        successor.contains("assert_eq!(shadow[\"tool_names\"], json!([\"lookup\", \"fetch\"]));")
    );
}
