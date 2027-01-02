//! conveyor#4596 — `ci.scenario_attestation`: a card's scenario proven by a test that CI ran on
//! the default branch, against an ephemeral Postgres 19 and a GitHub stub.
//!
//! Every refusal test starts from the same sound CI result, changes one thing, and expects the
//! code of the one check that guards it. [`World::proves`] shows that the unchanged result does
//! prove the scenario, so no refusal can come from a broken fixture.
//!
//! * @verify=CIATT.2 `an_executed_scenario_is_recorded_and_cited`
//! * @verify=CIATT.3 `a_source_reading_row_is_refused`
//! * @verify=CIATT.4 `an_unrelated_action_step_is_not_evidence`

use crate::support;

use std::io::Write as _;
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode, Uri, header};
use axum::response::{IntoResponse, Response};
use base64::Engine as _;
use conveyor_actions::ci_evidence::SCENARIO_ATTESTATION;
use conveyor_actions::sources::IntegrationSources;
use conveyor_actions::{
    ActionError, Authority, InvokeRequest, Precondition, UsageContext, invoke_with_build, registry,
};
use conveyor_auth::Role;
use conveyor_domain::TenantId;
use conveyor_domain::inference::CallerKind;
use conveyor_store as store;
use conveyor_workflow::trace::hash_value;
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};
use support::work_package::*;
use uuid::Uuid;

const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";
const OTHER_COMMIT: &str = "89abcdef0123456789abcdef0123456789abcdef";
const REPO: &str = "acme/widgets";
const REPO_ID: u64 = 4242;
const PRODUCER: &str = ".github/workflows/scenario-attest-main.yml";
const TESTS: &str = ".github/workflows/ci-public.yml";
const PRODUCER_RUN: u64 = 900;
const TEST_RUN: u64 = 800;
const ARTIFACT: u64 = 700;
const RESULTS: u64 = 600;
const FILE: &str = "scenario-attestation.json";
const QUEUE_BRANCH: &str = "gh-readonly-queue/main/pr-12-0123456789abcdef0123456789abcdef01234567";
const KEY: &str = "the-first-part";
const TEST: &str = "crates/actions/tests/some_module.rs::some_test";
/// The commit that merged the package's pull request.
const MERGE: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
/// A later commit of the default branch, and the producer's run for it.
const NEWER: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const NEWER_RUN: u64 = 950;
const NEWER_ARTIFACT: u64 = 750;
/// A project's pull request, merged into its tranche, and the tranche's, squashed into `main`.
const PROJECT_MERGE: &str = "cccccccccccccccccccccccccccccccccccccccc";
const PROJECT_HEAD: &str = "dddddddddddddddddddddddddddddddddddddddd";
const TRANCHE_MERGE: &str = "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee";
const TRANCHE_HEAD: &str = "ffffffffffffffffffffffffffffffffffffffff";

/// The spec, with the test of [`KEY`] named in it.
fn named(feature: &str) -> String {
    feature.replace("@verify=V1", &format!("@verify=V1 @test={TEST}"))
}

// ── the GitHub stub ─────────────────────────────────────────────────────────────────────

/// What GitHub answers. [`Ci::sound`] is a result that proves [`KEY`]; a test changes one part.
#[derive(Clone)]
struct Ci {
    repository: Value,
    resolved: String,
    compare: &'static str,
    /// How many commits the default branch is ahead.
    ahead_by: Value,
    runs: Vec<Value>,
    jobs: Vec<Value>,
    test_jobs: Vec<Value>,
    /// How many jobs GitHub says the test run has.
    test_jobs_total: usize,
    /// The artifact with the test results.
    results: Value,
    artifacts: Vec<Value>,
    test_runs: Vec<Value>,
    record: Value,
    /// What the merge of the package's pull request is to the tested commit.
    merged: &'static str,
    /// Which commit is an ancestor of which: earlier, later. These come before the fields above.
    history: Vec<(&'static str, &'static str, bool)>,
    /// The issues that carry the package's label.
    issues: Value,
    package: Uuid,
    /// The test files on the tested commit.
    source: String,
    /// The scenario rows of the record of [`NEWER`], when it has one.
    newer: Option<Value>,
    /// The archive's bytes, when they are not the record in a plain ZIP.
    archive: Option<Vec<u8>>,
    /// The digest GitHub states, when it is not that of the bytes.
    digest: Option<String>,
    /// Every GitHub answer, when GitHub does not work.
    down: Option<(u16, &'static str)>,
    /// The part of an address whose reads GitHub refuses, with its answer.
    denied: Option<(&'static str, u16, &'static str)>,
}

/// The time so many hours from now. The specs these tests write are from now.
fn at(hours: i64) -> Value {
    json!((chrono::Utc::now() + chrono::Duration::hours(hours)).to_rfc3339())
}

fn job(name: &str) -> Value {
    json!({"name": name, "conclusion": "success", "started_at": at(2)})
}

fn run(id: u64, workflow: &str, event: &str, branch: &str) -> Value {
    json!({
        "id": id, "run_attempt": 1, "path": workflow, "event": event, "head_sha": COMMIT,
        "head_branch": branch, "status": "completed", "conclusion": "success",
        "created_at": at(1), "run_started_at": at(1),
        "repository": {"id": REPO_ID}, "head_repository": {"id": REPO_ID},
    })
}

impl Ci {
    fn sound(package: Uuid) -> Self {
        Self {
            repository: json!({"id": REPO_ID, "full_name": REPO, "default_branch": "main"}),
            resolved: COMMIT.to_owned(),
            compare: "ahead",
            ahead_by: json!(20),
            runs: vec![run(PRODUCER_RUN, PRODUCER, "push", "main")],
            jobs: vec![job("Scenario attestation (main)")],
            test_jobs: vec![job("checks-shard (1)"), job("checks-shard (2)")],
            test_jobs_total: 2,
            results: json!({
                "id": RESULTS, "name": "junit-1", "created_at": at(2),
                "workflow_run": {"id": TEST_RUN},
            }),
            artifacts: vec![json!({
                "id": ARTIFACT,
                "name": format!("scenario-attestation-{COMMIT}"),
                "expired": false,
                "size_in_bytes": 1000,
                "workflow_run": {"id": PRODUCER_RUN, "head_sha": COMMIT},
            })],
            test_runs: vec![run(TEST_RUN, TESTS, "merge_group", QUEUE_BRANCH)],
            record: json!({
                "schema": "scenario-attestation/v1",
                "repository": {"id": REPO_ID, "full_name": REPO},
                "commit": COMMIT,
                "producer": {"workflow": PRODUCER, "run_id": PRODUCER_RUN, "run_attempt": 1},
                "sources": [{"workflow": TESTS, "run_id": TEST_RUN, "run_attempt": 1,
                             "artifacts": [{"id": RESULTS, "name": "junit-1"}]}],
                "scenarios": [{
                    "id": "V1",
                    "work_packages": [package],
                    "work_package_check": "in the snapshot",
                    "manifest": "acceptance/programme/T0.json",
                    "description_sha256": "ab".repeat(32),
                    "test": TEST,
                    "evidence_class": "executed",
                    "passed": true,
                    "detail": "passed",
                    "review": {"reviewed_by": "a reviewer"},
                }],
            }),
            merged: "ahead",
            history: Vec::new(),
            issues: json!([]),
            package,
            source: "async fn some_test() {}\nfn part_1() {} fn part_2() {}\nfn part_3() {} \
                     fn part_4() {}\ntest(\"a card moves @verify=V1\", async () => {});\n"
                .to_owned(),
            newer: None,
            archive: None,
            digest: None,
            down: None,
            denied: None,
        }
    }

    /// Runs made before the spec, of which every job ran again after it.
    fn run_again(&mut self) {
        for run in [&mut self.runs[0], &mut self.test_runs[0]] {
            run["created_at"] = at(-1);
            run["run_attempt"] = json!(2);
        }
        self.record["producer"]["run_attempt"] = json!(2);
        self.record["sources"][0]["run_attempt"] = json!(2);
    }

    /// The tests ran on the push to `main`, in all eight shards.
    fn pushed(&mut self) {
        self.test_runs = vec![run(TEST_RUN, TESTS, "push", "main")];
        self.test_jobs = (1..=8)
            .map(|number| job(&format!("checks-shard ({number})")))
            .collect();
        self.test_jobs_total = 8;
    }

    fn row(&mut self) -> &mut Value {
        &mut self.record["scenarios"][0]
    }

    /// The archive of the record of [`NEWER`].
    fn newer_bytes(&self) -> Vec<u8> {
        let mut record = self.record.clone();
        record["commit"] = json!(NEWER);
        record["producer"]["run_id"] = json!(NEWER_RUN);
        record["scenarios"] = self.newer.clone().unwrap_or_default();
        let record = serde_json::to_vec(&record).expect("the record");
        zip(FILE, &record, true)
    }

    fn bytes(&self) -> Vec<u8> {
        self.archive.clone().unwrap_or_else(|| {
            let record = serde_json::to_vec(&self.record).expect("the record");
            zip(FILE, &record, true)
        })
    }
}

fn digest(bytes: &[u8]) -> String {
    let hex: String = Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    format!("sha256:{hex}")
}

/// A ZIP with one file, laid out as `actions/upload-artifact` writes it.
fn zip(name: &str, data: &[u8], deflate: bool) -> Vec<u8> {
    let packed = if deflate {
        let mut encoder =
            flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::default());
        encoder.write_all(data).expect("deflate");
        encoder.finish().expect("deflate")
    } else {
        data.to_vec()
    };
    let method: u16 = if deflate { 8 } else { 0 };
    let size = |bytes: &[u8]| {
        u32::try_from(bytes.len())
            .expect("a small file")
            .to_le_bytes()
    };
    let name_length = u16::try_from(name.len())
        .expect("a short name")
        .to_le_bytes();
    // From the version to the extra field: the same fields in both headers.
    let mut common = Vec::new();
    common.extend(20u16.to_le_bytes());
    common.extend(0u16.to_le_bytes());
    common.extend(method.to_le_bytes());
    common.extend([0; 4]);
    common.extend(conveyor_zipstore::crc32(data).to_le_bytes());
    common.extend(size(&packed));
    common.extend(size(data));
    common.extend(name_length);
    common.extend([0; 2]);

    let mut out = b"PK\x03\x04".to_vec();
    out.extend(&common);
    out.extend(name.as_bytes());
    out.extend(&packed);
    let central = size(&out);
    let start = out.len();
    out.extend(b"PK\x01\x02");
    out.extend(20u16.to_le_bytes());
    out.extend(&common);
    out.extend([0; 14]);
    out.extend(name.as_bytes());
    let length = size(&out[start..]);
    out.extend(b"PK\x05\x06");
    out.extend([0; 4]);
    out.extend([1, 0, 1, 0]);
    out.extend(length);
    out.extend(central);
    out.extend([0; 2]);
    out
}

struct Hub {
    ci: Ci,
    base: String,
    /// Each request's path, and whether it carried the credential.
    seen: Vec<(String, bool)>,
}

type Shared = Arc<Mutex<Hub>>;

async fn answer(State(hub): State<Shared>, uri: Uri, headers: HeaderMap) -> Response {
    let mut hub = hub.lock().expect("the stub");
    let path = uri.path().to_owned();
    let signed = headers.contains_key(header::AUTHORIZATION);
    hub.seen.push((path.clone(), signed));
    let ci = &hub.ci;
    if path == "/storage" {
        return ci.bytes().into_response();
    }
    if path == "/storage-newer" {
        return ci.newer_bytes().into_response();
    }
    if let Some((status, body)) = ci.down {
        let status = StatusCode::from_u16(status).expect("a status");
        return (status, body).into_response();
    }
    if let Some((part, status, body)) = ci.denied
        && path.contains(part)
    {
        let status = StatusCode::from_u16(status).expect("a status");
        return (status, body).into_response();
    }
    let missing = || StatusCode::NOT_FOUND.into_response();
    let Some(rest) = path.strip_prefix("/repos/acme/widgets") else {
        return missing();
    };
    if rest == format!("/actions/artifacts/{ARTIFACT}/zip") {
        let storage = format!("{}/storage", hub.base);
        return (StatusCode::FOUND, [(header::LOCATION, storage)]).into_response();
    }
    if rest == format!("/actions/artifacts/{NEWER_ARTIFACT}/zip") {
        let storage = format!("{}/storage-newer", hub.base);
        return (StatusCode::FOUND, [(header::LOCATION, storage)]).into_response();
    }
    let every_commit = !uri.query().unwrap_or_default().contains("head_sha=");
    let known = ci
        .history
        .iter()
        .find(|(earlier, later, _)| rest == format!("/compare/{earlier}...{later}"));
    let body = if rest.is_empty() {
        ci.repository.clone()
    } else if let Some((_, _, holds)) = known {
        json!({"status": if *holds { "ahead" } else { "diverged" }})
    } else if rest == "/issues" {
        let labels = format!("labels=work-package,wp:{}&", ci.package);
        let asked = uri.query().unwrap_or_default().starts_with(&labels);
        if asked { ci.issues.clone() } else { json!([]) }
    } else if rest.starts_with("/commits/") {
        json!({"sha": ci.resolved})
    } else if rest == format!("/compare/{MERGE}...{COMMIT}") {
        json!({"status": ci.merged})
    } else if let Some(file) = rest.strip_prefix("/contents/") {
        let content = base64::engine::general_purpose::STANDARD.encode(&ci.source);
        json!({"type": "file", "path": file, "sha": MERGE, "encoding": "base64",
               "content": content})
    } else if rest == format!("/actions/runs/{NEWER_RUN}/artifacts") {
        json!({"total_count": 1, "artifacts": [{
            "id": NEWER_ARTIFACT,
            "name": format!("scenario-attestation-{NEWER}"),
            "expired": false,
            "size_in_bytes": 1000,
            "digest": digest(&ci.newer_bytes()),
            "workflow_run": {"id": NEWER_RUN, "head_sha": NEWER},
        }]})
    } else if every_commit && rest.ends_with("/scenario-attest-main.yml/runs") {
        let mut runs = ci.runs.clone();
        if ci.newer.is_some() {
            let mut newer = run(NEWER_RUN, PRODUCER, "push", "main");
            newer["head_sha"] = json!(NEWER);
            runs.insert(0, newer);
        }
        json!({"total_count": runs.len(), "workflow_runs": runs})
    } else if rest == format!("/compare/{OTHER_COMMIT}...{COMMIT}") {
        json!({"status": "diverged"})
    } else if rest.starts_with("/compare/") {
        json!({"status": ci.compare, "ahead_by": ci.ahead_by})
    } else if rest == "/actions/workflows/scenario-attest-main.yml/runs" {
        json!({"total_count": ci.runs.len(), "workflow_runs": ci.runs})
    } else if rest == format!("/actions/artifacts/{RESULTS}") {
        ci.results.clone()
    } else if rest.starts_with(&format!("/actions/runs/{TEST_RUN}/attempts/")) {
        json!({"total_count": ci.test_jobs_total, "jobs": ci.test_jobs})
    } else if rest.ends_with("/jobs") {
        json!({"total_count": ci.jobs.len(), "jobs": ci.jobs})
    } else if rest.ends_with("/artifacts") {
        let stated = ci.digest.clone().unwrap_or_else(|| digest(&ci.bytes()));
        let mut artifacts = ci.artifacts.clone();
        for artifact in &mut artifacts {
            artifact["digest"] = json!(stated);
        }
        json!({"total_count": artifacts.len(), "artifacts": artifacts})
    } else {
        let found = ci
            .test_runs
            .iter()
            .find(|run| rest == format!("/actions/runs/{}", run["id"]));
        match found {
            Some(run) => run.clone(),
            None => return missing(),
        }
    };
    axum::Json(body).into_response()
}

// ── the world: a work package whose project is linked to the repository ─────────────────

struct World {
    pg: support::Pg,
    seeded: support::Seeded,
    board: String,
    active: String,
    done: String,
    project: Uuid,
    card: String,
    version: i64,
    package: Uuid,
    /// A run that pinned the card's spec.
    run: String,
    hub: Shared,
}

fn uuid(value: &str) -> Uuid {
    Uuid::parse_str(value).expect("a uuid")
}

async fn work_package(
    pg: &support::Pg,
    seeded: &support::Seeded,
    project: Uuid,
    card: &str,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO wbs_node (tenant_id, project_id, kind, title, meta, card_id)
         VALUES ($1, $2, 'work_package', 'The work package', '{}'::jsonb, $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .bind(uuid(card))
    .fetch_one(&pg.super_pool)
    .await
    .expect("the work package")
}

impl World {
    async fn new() -> Self {
        Self::build(true).await
    }

    async fn build(linked: bool) -> Self {
        let (pg, seeded) = fixture().await;
        seed_delivery_card_type(&pg, &seeded).await;
        let (board, active, done) = board_and_lanes(&pg, &seeded).await;
        let project: Uuid = sqlx::query_scalar("SELECT project_id FROM board WHERE id = $1")
            .bind(uuid(&board))
            .fetch_one(&pg.super_pool)
            .await
            .expect("the board's project");
        if linked {
            link(&pg, &seeded, project, REPO, "primary").await;
        }
        let (card, version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
        let package = work_package(&pg, &seeded, project, &card).await;
        put_spec(&pg, &seeded, &card, &named(TWO_SCENARIOS), None).await;
        let run = run_to_success(&pg, &seeded, &card, &[KEY]).await;

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the GitHub stub");
        let base = format!(
            "http://{}",
            listener.local_addr().expect("the stub's address")
        );
        let hub = Arc::new(Mutex::new(Hub {
            ci: Ci::sound(package),
            base,
            seen: Vec::new(),
        }));
        let app = Router::new().fallback(answer).with_state(hub.clone());
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        let world = Self {
            pg,
            seeded,
            board,
            active,
            done,
            project,
            card,
            version,
            package,
            run,
            hub,
        };
        world.trust(&[REPO_ID, REPO_ID + 1]).await;
        if linked {
            world.merged(package).await;
        }
        world
    }

    /// The repositories whose CI the tenant believes, as an admin's setting stores them.
    async fn trust(&self, repositories: &[u64]) {
        sqlx::query("UPDATE tenant SET settings = $2 WHERE id = $1")
            .bind(self.seeded.tenant_id)
            .bind(json!({"ci_evidence": {"github_repository_ids": repositories}}))
            .execute(&self.pg.super_pool)
            .await
            .expect("the tenant's setting");
    }

    /// The merged pull request that names `package`, as the GitHub sync stores it.
    async fn merged(&self, package: Uuid) {
        self.pull_request(12, &format!("Work package `wp:{package}`"), Some(MERGE))
            .await;
    }

    async fn pull_request(&self, number: i64, body: &str, merge: Option<&str>) {
        sqlx::query(
            "INSERT INTO github_pull_request_fact
                 (tenant_id, repository_id, github_id, number, title, body, state, head_ref,
                  head_sha, base_ref, merged, merged_at, merge_commit_sha, html_url)
             SELECT $1, id, $2, $2, 'The work', $3, 'closed', 'issue/12-work', $4, 'main',
                    $5::text IS NOT NULL, CASE WHEN $5::text IS NOT NULL THEN now() END, $5, ''
               FROM repository WHERE tenant_id = $1 AND url = $6
             ON CONFLICT (tenant_id, repository_id, number) DO UPDATE
                SET body = github_pull_request_fact.body || ' ' || EXCLUDED.body",
        )
        .bind(self.seeded.tenant_id)
        .bind(number)
        .bind(body)
        .bind(OTHER_COMMIT)
        .bind(merge)
        .bind(format!("https://github.com/{REPO}"))
        .execute(&self.pg.super_pool)
        .await
        .expect("the pull request");
    }

    /// A merged pull request between two branches, as the sync stores it.
    async fn branch_merge(
        &self,
        number: i64,
        body: &str,
        (head, head_sha): (&str, &str),
        base: &str,
        merge: &str,
    ) {
        self.pull_request(number, body, Some(merge)).await;
        sqlx::query(
            "UPDATE github_pull_request_fact SET head_ref = $3, head_sha = $4, base_ref = $5
              WHERE tenant_id = $1 AND number = $2",
        )
        .bind(self.seeded.tenant_id)
        .bind(number)
        .bind(head)
        .bind(head_sha)
        .bind(base)
        .execute(&self.pg.super_pool)
        .await
        .expect("the branches");
    }

    /// A change request of `project` and its gate, as `changes.request` stores them, `age` hours ago.
    async fn approved_change(&self, project: Uuid, text: &str, status: &str, age: i32) -> Uuid {
        let change: Uuid = sqlx::query_scalar(
            "WITH b AS (
                INSERT INTO project_baseline (tenant_id, project_id, snapshot, taken_by)
                VALUES ($1, $2, '{}'::jsonb, $3) RETURNING id)
             INSERT INTO project_register_item
                    (tenant_id, project_id, kind, title, body, baseline_ref, meta)
             SELECT $1, $2, 'change', 'A change', $4, id, '{\"impact\": {\"scope\": \"text\"}}'::jsonb
               FROM b RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .bind(project)
        .bind(self.seeded.user_id)
        .bind(text)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("the change");
        sqlx::query(
            "INSERT INTO approval (tenant_id, project_id, gate, kind, status, meta, created_at)
             VALUES ($1, $2, 'change', 'pm', $3, $4, now() - make_interval(hours => $5))",
        )
        .bind(self.seeded.tenant_id)
        .bind(project)
        .bind(status)
        .bind(json!({"change_id": change, "change_text": format!("A change\n\n{text}")}))
        .bind(age)
        .execute(&self.pg.super_pool)
        .await
        .expect("the change's gate");
        change
    }

    async fn forget_pull_requests(&self) {
        sqlx::query("DELETE FROM github_pull_request_fact WHERE tenant_id = $1")
            .bind(self.seeded.tenant_id)
            .execute(&self.pg.super_pool)
            .await
            .expect("forget the pull requests");
    }

    fn change(&self, change: impl FnOnce(&mut Ci)) {
        let mut hub = self.hub.lock().expect("the stub");
        hub.ci = Ci::sound(self.package);
        change(&mut hub.ci);
    }

    /// Start a step of `action` that declares `keys`: its id and position.
    async fn start(&self, run: &str, action: &str, keys: &[&str]) -> (Uuid, i32) {
        let mut tx = store::begin_scoped(&self.pg.runtime, self.seeded.tenant)
            .await
            .expect("scope");
        let position: i32 = sqlx::query_scalar(
            "SELECT coalesce(max(position), 0) + 1 FROM run_step WHERE run_id = $1",
        )
        .bind(uuid(run))
        .fetch_one(&mut *tx)
        .await
        .expect("the next position");
        let step = store::workflow::run::start_step_tx(
            &mut tx,
            self.seeded.tenant,
            uuid(run),
            &store::workflow::run::NewWorkflowStep {
                position,
                attempt: 1,
                node_id: Some(format!("node-{position}")),
                action: action.to_owned(),
                input: json!({}),
                input_hash: None,
                scenario_keys: keys.iter().map(|&key| key.to_owned()).collect(),
            },
        )
        .await
        .expect("start the step");
        tx.commit().await.expect("commit");
        (step, position)
    }

    /// Finish a step exactly as the engine does.
    async fn finish(&self, run: &str, position: i32, output: &Value) {
        let mut tx = store::begin_scoped(&self.pg.runtime, self.seeded.tenant)
            .await
            .expect("scope");
        store::workflow::run::finish_step_tx(
            &mut tx,
            self.seeded.tenant,
            uuid(run),
            position,
            1,
            "succeeded",
            output,
            Some(&hash_value(output)),
            Some(0),
            None,
        )
        .await
        .expect("finish the step");
        tx.commit().await.expect("commit");
    }

    async fn invoke(
        &self,
        tenant: TenantId,
        run: &str,
        step: Uuid,
        input: Value,
    ) -> Result<Value, ActionError> {
        let base = self.hub.lock().expect("the stub").base.clone();
        let request = InvokeRequest {
            credential_alias: None,
            action: SCENARIO_ATTESTATION.to_owned(),
            input,
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id: Uuid::nil(),
            actor_kind: "service".to_owned(),
            role: Role::KataExecutor,
            policy: Default::default(),
            authority: Authority::Internal,
            request_id: Some(format!("rid-ci-{}", Uuid::now_v7())),
            trace_id: None,
            depth: 1,
            app_key: "conveyor-test".to_owned(),
            usage: Some(UsageContext {
                caller_kind: CallerKind::WorkflowStep,
                run_id: Some(uuid(run)),
                run_step_id: Some(step),
                conversation_turn_id: None,
                eval_run_id: None,
                prompt_ref: None,
                prompt_version: None,
                prompt_sha256: None,
                call_role: None,
                correlation_id: None,
                benchmark_case_id: None,
            }),
        };
        invoke_with_build(
            &self.pg.runtime,
            registry(),
            tenant,
            request,
            Default::default(),
            IntegrationSources {
                github_read_token: Some("test-github-read-token".to_owned()),
                github_api_base: base,
                ..Default::default()
            },
        )
        .await
        .map(|outcome| outcome.body["output"].clone())
    }

    /// Run one attestation step to its end.
    async fn attest(&self, run: &str, commit: &str) -> Result<(Uuid, Value), ActionError> {
        let (step, position) = self.start(run, SCENARIO_ATTESTATION, &[KEY]).await;
        let output = self
            .invoke(self.seeded.tenant, run, step, json!({"commit": commit}))
            .await?;
        self.finish(run, position, &output).await;
        Ok((step, output))
    }

    /// The sound CI result proves the scenario.
    async fn proves(&self) -> (Uuid, Value) {
        self.change(|_| {});
        let (step, output) = self
            .attest(&self.run, COMMIT)
            .await
            .unwrap_or_else(|error| panic!("refused: {} — {}", error.code, error.detail));
        self.cite(step)
            .await
            .unwrap_or_else(|error| panic!("not evidence: {}", error.detail));
        (step, output)
    }

    /// One change to the CI result, and the code of the check that must refuse it.
    async fn refuses(&self, code: &str, what: &str, change: impl FnOnce(&mut Ci)) {
        self.change(change);
        match self.attest(&self.run, COMMIT).await {
            Ok((_, output)) => panic!("{what}: accepted as proof: {output}"),
            Err(error) => {
                assert_eq!(error.code, code, "{what}: {}", error.detail);
                assert_eq!(error.status, 422, "{what}: {}", error.detail);
            }
        }
    }

    /// Request the card's gate with `step` as the evidence for the scenario.
    async fn cite(&self, step: Uuid) -> Result<String, ActionError> {
        let cited = json!([{"scenario": KEY, "step_id": step}]);
        request_scenario_gate(&self.pg, &self.seeded, &self.card, cited)
            .await
            .map(|gate| text(output(&gate.body), "id"))
    }

    /// The gate refuses `step`, and says why.
    async fn not_evidence(&self, step: Uuid, reason: &str) {
        let refused = self
            .cite(step)
            .await
            .expect_err("the step must not count as evidence");
        assert_eq!(refused.code, "gate_evidence_step_not_executed");
        assert!(refused.detail.contains(reason), "{}", refused.detail);
    }

    /// A finished attestation step that stores `output`, as if the action had written it.
    async fn stored(&self, change: impl FnOnce(&mut Value)) -> Uuid {
        let (_, mut output) = self.proves().await;
        let (step, position) = self.start(&self.run, SCENARIO_ATTESTATION, &[KEY]).await;
        output["step_id"] = json!(step);
        change(&mut output);
        self.finish(&self.run, position, &output).await;
        step
    }
}

/// Register a repository and link it to the project, through the real actions.
async fn link(
    pg: &support::Pg,
    seeded: &support::Seeded,
    project: Uuid,
    name: &str,
    role: &str,
) -> Uuid {
    let created = call(
        pg,
        seeded,
        request(
            seeded.user_id,
            "repositories.create",
            json!({"url": format!("https://github.com/{name}"), "default_branch": "main"}),
        ),
    )
    .await
    .expect("register the repository");
    let repository = uuid(&text(output(&created.body), "id"));
    call(
        pg,
        seeded,
        request(
            seeded.user_id,
            "repositories.link",
            json!({"project_id": project, "repository_id": repository, "role": role}),
        ),
    )
    .await
    .expect("link the repository");
    repository
}

// ── what it records ─────────────────────────────────────────────────────────────────────

/// @verify=CIATT.2 — the step stores CI's own result, the gate derives its evidence from it, and
/// the card closes.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_executed_scenario_is_recorded_and_cited() {
    let world = World::new().await;
    // One scenario, so that its proof is all the card needs.
    put_spec(
        &world.pg,
        &world.seeded,
        &world.card,
        &named(ONE_OF_TWO),
        Some(Precondition::Version(1)),
    )
    .await;
    let run = new_run(&world).await;
    let (step, proof) = world
        .attest(&run, COMMIT)
        .await
        .unwrap_or_else(|error| panic!("refused: {} — {}", error.code, error.detail));

    let archive = world.hub.lock().expect("the stub").ci.bytes();
    for (field, value) in [
        ("commit", json!(COMMIT)),
        ("ci_run_id", json!(PRODUCER_RUN)),
        ("ci_run_attempt", json!(1)),
        ("artifact_id", json!(ARTIFACT)),
        ("artifact_digest", json!(digest(&archive))),
        ("github_repository", json!(REPO)),
        ("github_repository_id", json!(REPO_ID)),
        ("card_id", json!(world.card)),
        ("work_package_id", json!(world.package)),
        ("step_id", json!(step)),
        ("run_id", json!(run)),
        ("spec_version", json!(2)),
    ] {
        assert_eq!(proof[field], value, "{field}");
    }
    let results = proof["scenarios"].as_array().expect("the results");
    assert_eq!(results.len(), 1);
    for (field, value) in [
        ("scenario", json!(KEY)),
        ("verify", json!("V1")),
        ("evidence_class", json!("executed")),
        ("passed", json!(true)),
        ("test", json!(TEST)),
    ] {
        assert_eq!(results[0][field], value, "{field}");
    }
    let source = &proof["sources"][0];
    assert_eq!(source["workflow"], TESTS);
    assert_eq!(source["run_id"], TEST_RUN);
    assert_eq!(source["branch"], QUEUE_BRANCH);
    // The credential goes to GitHub and never to the storage host.
    let seen = world.hub.lock().expect("the stub").seen.clone();
    assert!(seen.iter().any(|(path, _)| path == "/storage"));
    for (path, signed) in seen {
        assert_eq!(signed, path != "/storage", "{path}");
    }

    finish_run(&world, &run).await;
    let gate = request_scenario_gate(&world.pg, &world.seeded, &world.card, json!([]))
        .await
        .expect("the stored CI result is the scenario's evidence");
    let gate = text(output(&gate.body), "id");
    let (evidence, source) = approval_meta(&world.pg, &world.seeded, &gate).await;
    // Whoever approves sees which commit was tested, and when.
    assert_eq!(
        evidence,
        Some(
            json!([{"scenario": KEY, "step_id": step, "basis": "run by CI on the default branch",
                          "maker": "recorded: the maker cannot approve this card",
                          "issue": "no issue on record to compare with",
                          "ci_results": [{
                "commit": COMMIT,
                "merged_work": [{"pull_request": 12, "merge_commit": MERGE}],
                "github_repository": REPO,
                "github_repository_id": REPO_ID,
                "test": TEST,
                "ci_run_id": PRODUCER_RUN,
                "ci_run_started_at": proof["ci_run_started_at"],
                "review": "not checked",
                "reviewed_by_unchecked": "a reviewer",
            }]}])
        )
    );
    assert!(proof["ci_run_started_at"].is_string());
    assert_eq!(source.as_deref(), Some("executed"));
    approve(&world.pg, &world.seeded, &gate).await;
    let moved = move_to_done(
        &world.pg,
        &world.seeded,
        &world.card,
        world.version,
        &world.done,
    )
    .await
    .expect("the proven work package closes");
    assert_eq!(moved.status, 200, "{}", moved.body);
}

/// A started run that pins the card's current spec.
async fn new_run(world: &World) -> String {
    run_of(world, &[KEY]).await
}

async fn run_of(world: &World, keys: &[&str]) -> String {
    let created = call(
        &world.pg,
        &world.seeded,
        request(
            world.seeded.user_id,
            "runs.create",
            json!({"card_id": world.card, "scenario_keys": keys}),
        ),
    )
    .await
    .expect("create the run");
    let run = text(output(&created.body), "id");
    call(
        &world.pg,
        &world.seeded,
        request(world.seeded.user_id, "runs.start", json!({"id": run})),
    )
    .await
    .expect("start the run");
    run
}

async fn finish_run(world: &World, run: &str) {
    call(
        &world.pg,
        &world.seeded,
        request(
            world.seeded.user_id,
            "runs.finish",
            json!({"id": run, "outcome": "succeeded"}),
        ),
    )
    .await
    .expect("finish the run");
}

/// The engine ticks one shared workflow: the run's inputs name the card's scenario and commit.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_shared_workflow_proves_the_scenarios_its_run_lists() {
    let world = World::new().await;
    let base = world.hub.lock().expect("the stub").base.clone();
    support::set_env("CONVEYOR_GITHUB_API_BASE", &base);
    support::set_env("GITHUB_READ_TOKEN", "test-github-read-token");
    let admin = world.seeded.user_id;
    let created = call(
        &world.pg,
        &world.seeded,
        request(
            admin,
            "workflows.create",
            json!({
                "key": "ci.attest",
                "title": "Record a CI result",
                "definition": {
                    "schema": 1,
                    "nodes": [{
                        "id": "attest",
                        "kind": "action",
                        "action": SCENARIO_ATTESTATION,
                        "scenario_keys": ["$inputs.scenarios"],
                        "input_template": {"commit": "{{run.inputs.commit}}"}
                    }],
                    "edges": []
                }
            }),
        ),
    )
    .await
    .expect("create the workflow");
    let workflow = text(output(&created.body), "workflow_id");
    call(
        &world.pg,
        &world.seeded,
        request_with(
            admin,
            "workflows.publish",
            json!({"workflow_id": workflow}),
            Some(Precondition::Version(1)),
        ),
    )
    .await
    .expect("publish the workflow");
    let start = |inputs: Value| {
        call(
            &world.pg,
            &world.seeded,
            request(
                admin,
                "workflow_runs.start",
                json!({
                    "workflow_id": workflow,
                    "project_id": world.project,
                    "card_id": world.card,
                    "inputs": inputs
                }),
            ),
        )
    };
    for inputs in [
        json!({"commit": COMMIT}),
        json!({"commit": COMMIT, "scenarios": []}),
        json!({"commit": COMMIT, "scenarios": KEY}),
        json!({"commit": COMMIT, "scenarios": [KEY, 5]}),
        json!({"commit": COMMIT, "scenarios": [KEY, "no-such-scenario"]}),
    ] {
        let refused = start(inputs.clone())
            .await
            .expect_err("a run must name a scenario of its card");
        assert_eq!(refused.code, "work_package_scenario_unknown", "{inputs}");
    }

    let started = start(json!({"commit": COMMIT, "scenarios": [KEY]}))
        .await
        .expect("start the run");
    let run = uuid(&text(output(&started.body), "id"));
    // One tick while GitHub is down: the step waits and decides nothing.
    world.change(|ci| ci.down = Some((502, "bad gateway")));
    tick(&world, run).await;
    let waiting = steps(&world, run).await;
    assert_eq!(waiting.len(), 1);
    assert_eq!(waiting[0].1, "running");
    // GitHub is back. Ticks after the end write no second step.
    world.change(|_| {});
    for _ in 0..3 {
        tick(&world, run).await;
    }
    let done = steps(&world, run).await;
    assert_eq!(done.len(), 1, "one step however often the engine ticks");
    assert_eq!(done[0].0, waiting[0].0);
    assert_eq!(done[0].1, "succeeded");
    assert_eq!(done[0].2, vec![KEY.to_owned()]);
    world
        .cite(done[0].0)
        .await
        .expect("the engine's own step proves the scenario");
}

async fn tick(world: &World, run: Uuid) {
    conveyor_actions::workflow::node::execute_node(
        &world.pg.runtime,
        world.seeded.tenant,
        "conveyor-test",
        run,
    )
    .await
    .unwrap_or_else(|failure| panic!("tick: {}", failure.message));
}

async fn steps(world: &World, run: Uuid) -> Vec<(Uuid, String, Vec<String>)> {
    sqlx::query_as("SELECT id, status, scenario_keys FROM run_step WHERE run_id = $1")
        .bind(run)
        .fetch_all(&world.pg.super_pool)
        .await
        .expect("the run's steps")
}

/// One run proves a card's four scenarios. While one of them is not proven, the step proves none,
/// and says which one is missing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn one_run_proves_every_scenario_or_none() {
    let world = World::new().await;
    let mut feature = "Feature: the work package\n".to_owned();
    for part in 1..=4 {
        feature.push_str(&format!(
            "\n  @verify=V{part} @test=crates/x/tests/parts.rs::part_{part}\n"
        ));
        feature.push_str(&format!(
            "  Scenario: part {part}\n    Given a work package\n"
        ));
        feature.push_str(&format!(
            "    When part {part} is executed\n    Then it passes\n"
        ));
    }
    let version = Some(Precondition::Version(1));
    put_spec(&world.pg, &world.seeded, &world.card, &feature, version).await;
    let keys = ["part-1", "part-2", "part-3", "part-4"];
    let run = run_of(&world, &keys).await;

    let four = |ci: &mut Ci| {
        let row = ci.row().clone();
        let rows = (1..=4).map(|part| {
            let mut row = row.clone();
            row["id"] = json!(format!("V{part}"));
            row["test"] = json!(format!("crates/x/tests/parts.rs::part_{part}"));
            row
        });
        ci.record["scenarios"] = rows.collect();
    };
    let tenant = world.seeded.tenant;
    let input = json!({"commit": COMMIT});
    let (step, position) = world.start(&run, SCENARIO_ATTESTATION, &keys).await;
    for failing in 0..4 {
        world.change(|ci| {
            four(ci);
            ci.record["scenarios"][failing]["passed"] = json!(false);
        });
        let refused = world
            .invoke(tenant, &run, step, input.clone())
            .await
            .expect_err("three proven scenarios do not hide the fourth");
        assert_eq!(refused.code, "ci_evidence_not_passed");
        for part in 0..4 {
            let named = refused.detail.contains(&format!("V{}", part + 1));
            assert_eq!(named, part == failing, "{}", refused.detail);
        }
    }
    world.change(|ci| {
        four(ci);
        ci.record["scenarios"][1]["passed"] = json!(false);
        ci.record["scenarios"][3]["evidence_class"] = json!("not-run");
    });
    let refused = world
        .invoke(tenant, &run, step, input.clone())
        .await
        .expect_err("two scenarios are not proven");
    for id in ["V2", "V4"] {
        assert!(refused.detail.contains(id), "{}", refused.detail);
    }

    world.change(four);
    let proof = world
        .invoke(tenant, &run, step, input)
        .await
        .unwrap_or_else(|error| panic!("refused: {} — {}", error.code, error.detail));
    world.finish(&run, position, &proof).await;
    finish_run(&world, &run).await;
    let gate = request_scenario_gate(&world.pg, &world.seeded, &world.card, json!([]))
        .await
        .expect("the one step proves the four scenarios");
    let gate = text(output(&gate.body), "id");
    let (evidence, _) = approval_meta(&world.pg, &world.seeded, &gate).await;
    let evidence = evidence.expect("the evidence");
    for (part, key) in keys.iter().enumerate() {
        assert_eq!(evidence[part]["scenario"], *key);
        assert_eq!(evidence[part]["step_id"], json!(step));
        let result = &evidence[part]["ci_results"][0];
        let test = format!("crates/x/tests/parts.rs::part_{}", part + 1);
        assert_eq!(result["test"], json!(test));
        assert_eq!(result["commit"], COMMIT);
    }
}

/// The same step invoked twice reads the same proof and writes no row of its own.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_replay_writes_one_step() {
    let world = World::new().await;
    let (step, position) = world.start(&world.run, SCENARIO_ATTESTATION, &[KEY]).await;
    let tenant = world.seeded.tenant;
    let input = json!({"commit": COMMIT});
    let first = world
        .invoke(tenant, &world.run, step, input.clone())
        .await
        .expect("the first read");
    let second = world
        .invoke(tenant, &world.run, step, input)
        .await
        .expect("the replay");
    assert_eq!(first, second);
    world.finish(&world.run, position, &second).await;
    let attested = steps(&world, uuid(&world.run)).await;
    assert_eq!(attested.len(), 1);
    world
        .cite(step)
        .await
        .expect("the replayed step proves the scenario");
}

// ── only a test that ran ────────────────────────────────────────────────────────────────

/// @verify=CIATT.3 — a test that reads source code or a saved receipt, a script and a harness
/// check never count: not when CI is read, and not in a stored output.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_source_reading_row_is_refused() {
    let world = World::new().await;
    world.proves().await;
    for class in [
        "reads_source",
        "receipt",
        "harness",
        "script",
        "Executed",
        "",
    ] {
        world
            .refuses("ci_evidence_not_executed", class, |ci| {
                ci.row()["evidence_class"] = json!(class);
            })
            .await;
    }
    let step = world
        .stored(|output| output["scenarios"][0]["evidence_class"] = json!("reads_source"))
        .await;
    world.not_evidence(step, "no complete CI result").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_row_that_did_not_pass_or_is_not_reviewed_is_refused() {
    let world = World::new().await;
    world.proves().await;
    world
        .refuses("ci_evidence_not_passed", "a failed test", |ci| {
            ci.row()["passed"] = json!(false);
        })
        .await;
    for (field, value) in [
        ("test", Value::Null),
        ("test", json!("  ")),
        ("review", Value::Null),
    ] {
        world
            .refuses("ci_evidence_not_reviewed", field, |ci| {
                ci.row()[field] = value;
            })
            .await;
    }
    world
        .refuses("ci_evidence_scenario_missing", "no row for the id", |ci| {
            ci.row()["id"] = json!("V2");
        })
        .await;
    world
        .refuses(
            "ci_evidence_scenario_missing",
            "two rows for the id",
            |ci| {
                let mut failed = ci.row().clone();
                failed["passed"] = json!(false);
                let rows = ci.record["scenarios"].as_array_mut().expect("the rows");
                rows.push(failed);
            },
        )
        .await;
    let step = world
        .stored(|output| output["scenarios"][0]["passed"] = json!(false))
        .await;
    world.not_evidence(step, "no complete CI result").await;
}

/// @verify=CIATT.4 — another action's step proves nothing, even with a copy of a real proof, and
/// neither does a copy on another attestation step.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unrelated_action_step_is_not_evidence() {
    let world = World::new().await;
    let (_, proof) = world.proves().await;
    for (action, reason) in [
        ("cards.get", "not a scenario executor"),
        ("agent.run", "an agent step only states"),
        (SCENARIO_ATTESTATION, "for another card, work package"),
    ] {
        let (step, position) = world.start(&world.run, action, &[KEY]).await;
        world.finish(&world.run, position, &proof).await;
        world.not_evidence(step, reason).await;
    }
}

// ── where the proof comes from ──────────────────────────────────────────────────────────

/// Any project may link any repository, so the link alone makes nobody's CI a source of proof. The
/// tenant's list does, and it is empty until an admin fills it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_repository_the_tenant_does_not_trust_is_refused() {
    let world = World::new().await;
    let (step, proof) = world.proves().await;
    assert_eq!(proof["github_repository"], REPO);
    for trusted in [&[][..], &[REPO_ID + 7][..]] {
        world.trust(trusted).await;
        world
            .refuses(
                "ci_evidence_repository_not_trusted",
                "a copied repository",
                |_| {},
            )
            .await;
        // A proof that was recorded while the repository was on the list does not outlive it.
        world.not_evidence(step, "not on the tenant's list").await;
    }
    sqlx::query("UPDATE tenant SET settings = '{}' WHERE id = $1")
        .bind(world.seeded.tenant_id)
        .execute(&world.pg.super_pool)
        .await
        .expect("a tenant without the setting");
    world
        .refuses("ci_evidence_repository_not_trusted", "no list", |_| {})
        .await;
    world.trust(&[REPO_ID]).await;
    let (step, _) = world.proves().await;

    // The approver reads the repository's name.
    let gate = world.cite(step).await.expect("the gate");
    let (evidence, _) = approval_meta(&world.pg, &world.seeded, &gate).await;
    let result = evidence.expect("the evidence")[0]["ci_results"][0].clone();
    assert_eq!(result["github_repository"], REPO);
    assert_eq!(result["github_repository_id"], json!(REPO_ID));
}

/// The engine's own roles may write settings, and only a person who is an admin may say whose CI
/// counts.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn only_an_admin_changes_the_trusted_repositories() {
    let world = World::new().await;
    let (pg, seeded) = (&world.pg, &world.seeded);
    let update = async |role: Role, kind: &str, settings: Value| {
        let version: i64 = sqlx::query_scalar("SELECT version FROM tenant WHERE id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the tenant");
        let mut asked = request(
            seeded.user_id,
            "tenants.update_settings",
            json!({"settings": settings}),
        );
        asked.role = role;
        asked.actor_kind = kind.to_owned();
        // A machine comes in over the engine's own road; every other one is a person's.
        if kind != "user" {
            asked.authority = Authority::Internal;
        }
        asked.precondition = Some(Precondition::Version(version));
        call(pg, seeded, asked).await
    };
    let list = |id: u64| json!({"ci_evidence": {"github_repository_ids": [id]}});
    for (role, kind) in [
        (Role::KataExecutor, "service"),
        (Role::KataExecutor, "user"),
        (Role::Admin, "agent"),
    ] {
        for settings in [list(7), json!({})] {
            let refused = update(role, kind, settings)
                .await
                .expect_err("not a person who is an admin");
            assert_eq!(
                refused.code, "ci_evidence_admin_required",
                "{role:?} {kind}"
            );
            assert_eq!(refused.status, 403);
        }
    }
    // The rest of the settings stays theirs to write.
    let mut kept = list(REPO_ID);
    kept["ci_evidence"]["github_repository_ids"] = json!([REPO_ID, REPO_ID + 1]);
    kept["theme"] = json!("dark");
    update(Role::KataExecutor, "service", kept)
        .await
        .expect("another setting");
    for wrong in [
        json!("acme/widgets"),
        json!({"github_repository_ids": ["acme/widgets"]}),
        json!({"github_repository_ids": [0]}),
        json!({"repositories": [7]}),
    ] {
        let refused = update(Role::Admin, "user", json!({"ci_evidence": wrong}))
            .await
            .expect_err("a list that would be read as empty");
        assert_eq!(refused.status, 422, "{}", refused.detail);
    }
    update(Role::Admin, "user", list(REPO_ID))
        .await
        .expect("an admin sets the list");
}

/// Two approvals that run at the same time judge the same test one after the other. The trigger
/// keeps each transaction open for a while after its judgement, just before it commits.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn two_approvals_at_the_same_time_cannot_share_a_test() {
    let world = World::new().await;
    let (pg, seeded) = (&world.pg, &world.seeded);
    let (first, _) = world.proves().await;
    let first = world.cite(first).await.expect("the first card's gate");
    let (card, _) = create_card_of_type(pg, seeded, &world.board, &world.active, "delivery").await;
    let package = work_package(pg, seeded, world.project, &card).await;
    world.merged(package).await;
    put_spec(pg, seeded, &card, &named(TWO_SCENARIOS), None).await;
    let run = run_to_success(pg, seeded, &card, &[KEY]).await;
    world.change(|ci| ci.row()["work_packages"] = json!([package]));
    let (second, _) = world
        .attest(&run, COMMIT)
        .await
        .unwrap_or_else(|error| panic!("refused: {} — {}", error.code, error.detail));
    let cited = json!([{"scenario": KEY, "step_id": second}]);
    let second = request_scenario_gate(pg, seeded, &card, cited)
        .await
        .expect("no other card is closed by the test yet");
    let second = text(output(&second.body), "id");
    for gate in [&first, &second] {
        seed_laya_decision(pg, seeded, gate, "accepted").await;
        approve_as_reviewer_agent(pg, seeded, gate).await;
    }
    sqlx::raw_sql(
        "CREATE FUNCTION slow_approval() RETURNS trigger LANGUAGE plpgsql AS
             $$ BEGIN PERFORM pg_sleep(2); RETURN NEW; END $$;
         CREATE CONSTRAINT TRIGGER slow_approval AFTER UPDATE ON approval
             DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.status = 'approved') EXECUTE FUNCTION slow_approval();",
    )
    .execute(&pg.super_pool)
    .await
    .expect("slow approvals");

    let reviewer = support::reviewer_id(pg).await;
    let decide = |gate: &str| {
        let input = json!({"approval_id": gate, "decision": "approve", "note": "done"});
        call(pg, seeded, request(reviewer, "approvals.decide", input))
    };
    let (one, two) = tokio::join!(decide(&first), decide(&second));
    let approved: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval WHERE tenant_id = $1 AND status = 'approved'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the approved gates");
    assert_eq!(approved, 1, "one test closed {approved} cards");
    let refused = match (one, two) {
        (Ok(_), Err(refused)) | (Err(refused), Ok(_)) => refused,
        (one, two) => panic!("not exactly one approval: {one:?} {two:?}"),
    };
    assert!(
        refused.detail.contains("already closed another card"),
        "{}: {}",
        refused.code,
        refused.detail
    );
}

/// A test can pass on a commit that never had the package's work. The merged pull request that
/// names the package must be in the commit, and so must the test.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_commit_without_the_packages_work_is_refused() {
    let world = World::new().await;
    let (_, proof) = world.proves().await;
    assert_eq!(
        proof["merged_work"],
        json!([{"pull_request": 12, "merge_commit": MERGE}])
    );
    for merged in ["behind", "diverged"] {
        world
            .refuses("ci_evidence_commit_without_work", merged, |ci| {
                ci.merged = merged
            })
            .await;
    }
    for source in ["", "// some_test was here", "fn some_test_too() {}"] {
        world
            .refuses("ci_evidence_test_not_in_commit", source, |ci| {
                ci.source = source.to_owned();
            })
            .await;
    }
    // Every merged pull request of the package counts, not only one of them.
    let body = format!("The rest of wp:{}", world.package);
    world.pull_request(13, &body, Some(OTHER_COMMIT)).await;
    world
        .refuses("ci_evidence_commit_without_work", "a second one", |_| {})
        .await;
    world.forget_pull_requests().await;
    for (what, number, body, merge) in [
        (
            "no pull request",
            14,
            "Another package".to_owned(),
            Some(MERGE),
        ),
        ("one that is not merged", 15, body.clone(), None),
        (
            "one that names only the start of the id",
            16,
            format!("wp:{}", &world.package.to_string()[..8]),
            Some(MERGE),
        ),
    ] {
        world.pull_request(number, &body, merge).await;
        world.change(|_| {});
        let refused = world
            .attest(&world.run, COMMIT)
            .await
            .expect_err("the card records no merged work");
        assert_eq!(refused.code, "ci_evidence_work_not_recorded", "{what}");
        for told in [&world.package.to_string()[..], REPO, "merged pull request"] {
            assert!(refused.detail.contains(told), "{}", refused.detail);
        }
    }
}

/// A project's pull request goes into its tranche, and the tranche is squashed into `main` (#4626).
/// Before that `main` has no result for the package. After it the result counts there, because the
/// history that was squashed holds the project's merge. Naming the package brings nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_projects_work_counts_on_main_after_its_tranche_was_squashed() {
    let world = World::new().await;
    world.forget_pull_requests().await;
    let project = format!("Rolls-up: project WIDGETS\n- `wp:{}`", world.package);
    let tranche = "tranche/0-widgets";
    let from = ("project/WIDGETS", PROJECT_HEAD);
    world
        .branch_merge(20, &project, from, tranche, PROJECT_MERGE)
        .await;
    // The commit of the project's own merge: GitHub runs no trusted workflow there.
    let what = "the tranche commit after the project's merge";
    world
        .refuses("ci_evidence_commit_not_on_default_branch", what, |ci| {
            ci.compare = "diverged";
            ci.history = vec![(PROJECT_MERGE, COMMIT, true)];
        })
        .await;
    let missing = "ci_evidence_commit_without_work";
    let squashed = |tranche_holds_project: bool, main_holds_tranche: bool| {
        vec![
            (PROJECT_MERGE, COMMIT, false),
            (PROJECT_MERGE, TRANCHE_HEAD, tranche_holds_project),
            (TRANCHE_MERGE, COMMIT, main_holds_tranche),
        ]
    };
    world
        .refuses(missing, "main before the tranche", |ci| {
            ci.history = squashed(true, true)
        })
        .await;
    // On the tested commit, and it names the package, and it brought nothing of it.
    let names = format!("About wp:{}", world.package);
    world.pull_request(21, &names, Some(MERGE)).await;
    world
        .refuses(missing, "a pull request that only names it", |ci| {
            ci.history = squashed(true, true)
        })
        .await;
    world.forget_pull_requests().await;
    world
        .branch_merge(20, &project, from, tranche, PROJECT_MERGE)
        .await;
    let rolls_up = "Rolls-up: tranche 0";
    let from = (tranche, TRANCHE_HEAD);
    world
        .branch_merge(30, rolls_up, from, "main", TRANCHE_MERGE)
        .await;
    for (what, holds_project, holds_tranche) in [
        ("a tranche squashed before the project's merge", false, true),
        ("main before the tranche's squash", true, false),
    ] {
        world
            .refuses(missing, what, |ci| {
                ci.history = squashed(holds_project, holds_tranche)
            })
            .await;
    }
    world.change(|ci| ci.history = squashed(true, true));
    let (step, proof) = world
        .attest(&world.run, COMMIT)
        .await
        .unwrap_or_else(|error| panic!("refused: {} — {}", error.code, error.detail));
    let brought = json!([{
        "pull_request": 20, "merge_commit": PROJECT_MERGE,
        "brought_by": {"pull_request": 30, "merge_commit": TRANCHE_MERGE},
    }]);
    assert_eq!(proof["merged_work"], brought);
    let gate = world.cite(step).await.expect("it is evidence");
    let (evidence, _) = approval_meta(&world.pg, &world.seeded, &gate).await;
    let shown = evidence.expect("the evidence")[0]["ci_results"][0].clone();
    assert_eq!(shown["merged_work"], brought, "the approver sees both");
}

/// A package's own pull request from before that rule is followed through both squashes, and each
/// of the two must hold the merge below it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_packages_own_pull_request_is_followed_through_both_squashes() {
    let world = World::new().await;
    world.forget_pull_requests().await;
    let package = format!("wp:{}", world.package);
    let (project, tranche) = ("project/WIDGETS", "tranche/0-widgets");
    for (number, body, from, base, merge) in [
        (10, &package[..], ("wp/a", OTHER_COMMIT), project, MERGE),
        (20, "", (project, PROJECT_HEAD), tranche, PROJECT_MERGE),
        (30, "", (tranche, TRANCHE_HEAD), "main", TRANCHE_MERGE),
    ] {
        world.branch_merge(number, body, from, base, merge).await;
    }
    let history = |project_holds: bool, tranche_holds: bool| {
        vec![
            (MERGE, COMMIT, false),
            (MERGE, PROJECT_HEAD, project_holds),
            (PROJECT_MERGE, COMMIT, false),
            (PROJECT_MERGE, TRANCHE_HEAD, tranche_holds),
            (TRANCHE_MERGE, COMMIT, true),
        ]
    };
    for (project_holds, tranche_holds) in [(false, true), (true, false)] {
        world
            .refuses("ci_evidence_commit_without_work", "a gap", |ci| {
                ci.history = history(project_holds, tranche_holds)
            })
            .await;
    }
    world.change(|ci| ci.history = history(true, true));
    let (_, proof) = world
        .attest(&world.run, COMMIT)
        .await
        .unwrap_or_else(|error| panic!("refused: {} — {}", error.code, error.detail));
    assert_eq!(proof["merged_work"][0]["brought_by"]["pull_request"], 30);
}

/// One pull request may name seven packages. Each is proven by its own test only, and a package that
/// the pull request does not name gets nothing from it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn one_pull_request_names_seven_packages_and_each_needs_its_own_test() {
    let world = World::new().await;
    let (pg, seeded) = (&world.pg, &world.seeded);
    let own_test = "crates/actions/tests/some_module.rs::part_1";
    let feature = TWO_SCENARIOS.replace("@verify=V1", &format!("@verify=V7 @test={own_test}"));
    let mut cards = Vec::new();
    for _ in 0..2 {
        let (card, _) =
            create_card_of_type(pg, seeded, &world.board, &world.active, "delivery").await;
        let package = work_package(pg, seeded, world.project, &card).await;
        put_spec(pg, seeded, &card, &feature, None).await;
        let run = run_to_success(pg, seeded, &card, &[KEY]).await;
        cards.push((card, package, run));
    }
    let (second, unnamed) = (&cards[0], &cards[1]);
    let mut named = vec![world.package, second.1];
    named.extend((0..5).map(|_| Uuid::now_v7()));
    let list: String = named.iter().map(|id| format!("- `wp:{id}`\n")).collect();
    world.forget_pull_requests().await;
    world.pull_request(20, &list, Some(MERGE)).await;

    let seven = |owner: Uuid| {
        move |ci: &mut Ci| {
            let mut row = ci.row().clone();
            row["id"] = json!("V7");
            row["test"] = json!(own_test);
            row["work_packages"] = json!([owner]);
            let rows = ci.record["scenarios"].as_array_mut().expect("the rows");
            rows.push(row);
        }
    };
    world.change(seven(second.1));
    for run in [&world.run, &second.2] {
        let (_, proof) = world
            .attest(run, COMMIT)
            .await
            .unwrap_or_else(|error| panic!("refused: {} — {}", error.code, error.detail));
        assert_eq!(proof["merged_work"][0]["pull_request"], 20);
    }
    // Named in the pull request, and the test that ran belongs to the first package.
    world.change(seven(world.package));
    let refused = world
        .attest(&second.2, COMMIT)
        .await
        .expect_err("no test of its own ran");
    assert_eq!(refused.code, "ci_evidence_other_work_package");
    // A test of its own, and no pull request that names it.
    world.change(seven(unnamed.1));
    let refused = world
        .attest(&unnamed.2, COMMIT)
        .await
        .expect_err("nothing shows where its work is");
    assert_eq!(refused.code, "ci_evidence_work_not_recorded");
}

/// A scenario can be written so that its test proves nothing. One that differs from the package's
/// issue is refused, and otherwise the approver reads what it was compared with, if anything.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_approver_reads_whether_the_scenario_is_that_of_the_issue() {
    let world = World::new().await;
    let issue = |number: u64, text: &str| {
        json!({"number": number, "updated_at": "2026-12-31T10:00:00Z",
               "body": format!("The work.\n\n```gherkin\n{text}```\n")})
    };
    let weaker = TWO_SCENARIOS.replace("the first scenario passes", "it prints its help");
    let ids_only = json!({"number": 5, "updated_at": "2026-12-31T10:00:00Z", "body": "`V1`"});
    let mut pull_request = issue(6, TWO_SCENARIOS);
    pull_request["pull_request"] = json!({});
    let nothing = "no issue on record to compare with";
    let no_text = "nothing to compare with, the issue states no scenario text";
    let at =
        |what: &str, number: u64| format!("{what} (#{number}, last changed 2026-12-31T10:00:00Z)");
    for (issues, denied, expected) in [
        (json!([]), false, nothing.to_owned()),
        (json!([pull_request]), false, nothing.to_owned()),
        (json!([issue(7, TWO_SCENARIOS)]), true, nothing.to_owned()),
        (json!([ids_only]), false, at(no_text, 5)),
        (
            json!([issue(7, TWO_SCENARIOS)]),
            false,
            at("same as the issue", 7),
        ),
        (
            json!([issue(7, &weaker)]),
            false,
            at("differs from the issue", 7),
        ),
        (
            json!([issue(7, "Feature: broken\n")]),
            false,
            at("differs from the issue", 7),
        ),
        // A second issue cannot cover for the first.
        (
            json!([issue(8, TWO_SCENARIOS), issue(7, &weaker), ids_only]),
            false,
            at("differs from the issue", 7),
        ),
    ] {
        world.change(|ci| {
            ci.issues = issues;
            if denied {
                let answer = "Resource not accessible by personal access token";
                ci.denied = Some(("/issues", 403, answer));
            }
        });
        let (step, _) = world
            .attest(&world.run, COMMIT)
            .await
            .unwrap_or_else(|error| panic!("refused: {} — {}", error.code, error.detail));
        if expected.starts_with("differs") {
            world
                .not_evidence(step, "differs from the work package's issue")
                .await;
            continue;
        }
        let gate = world.cite(step).await.expect("there is no difference");
        let (evidence, _) = approval_meta(&world.pg, &world.seeded, &gate).await;
        assert_eq!(evidence.expect("the evidence")[0]["issue"], expected);
    }
}

/// Only an approved change lets the card's scenario differ from the issue. It names the package and
/// the scenario, is of the same project, and was asked for after the scenario was written. What
/// counts is the text that was approved, not a later edit of the change.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_scenario_that_differs_from_its_issue_needs_an_approved_change() {
    let world = World::new().await;
    let weaker = TWO_SCENARIOS.replace("the first scenario passes", "it prints its help");
    world.change(|ci| {
        ci.issues = json!([{"number": 7, "updated_at": "2026-12-31T10:00:00Z",
                            "body": format!("```gherkin\n{weaker}```\n")}]);
    });
    let (step, _) = world
        .attest(&world.run, COMMIT)
        .await
        .unwrap_or_else(|error| panic!("refused: {} — {}", error.code, error.detail));
    let reason = "differs from the work package's issue";
    world.not_evidence(step, reason).await;
    let package = world.package;
    let names_both = format!("Package {package}: the new text of @verify=V1.");
    let both = names_both.as_str();
    let other_scenario = format!("Package {package}: @verify=V10 and @verify=V2.");
    let other_project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, 'OTHER', 'Another project')
         RETURNING id",
    )
    .bind(world.seeded.tenant_id)
    .fetch_one(&world.pg.super_pool)
    .await
    .expect("another project");
    for (what, project, text, status, age) in [
        ("not approved yet", world.project, both, "pending", 0),
        ("rejected", world.project, both, "rejected", 0),
        ("another project's", other_project, both, "approved", 0),
        ("older than the spec", world.project, both, "approved", 24),
        (
            "another scenario",
            world.project,
            other_scenario.as_str(),
            "approved",
            0,
        ),
        (
            "another package",
            world.project,
            "Package 01a2c684: the new text of @verify=V1.",
            "approved",
            0,
        ),
    ] {
        world.approved_change(project, text, status, age).await;
        let refused = world.cite(step).await.expect_err(what);
        assert!(
            refused.detail.contains(reason),
            "{what}: {}",
            refused.detail
        );
    }
    // An approved change that was edited afterwards to name the scenario.
    let edited = world
        .approved_change(world.project, "Something else.", "approved", 0)
        .await;
    sqlx::query("UPDATE project_register_item SET body = $2 WHERE id = $1")
        .bind(edited)
        .bind(&names_both)
        .execute(&world.pg.super_pool)
        .await
        .expect("edit the change");
    world.not_evidence(step, reason).await;

    world
        .approved_change(world.project, both, "approved", 0)
        .await;
    let gate = world.cite(step).await.expect("the change allows it");
    let (evidence, _) = approval_meta(&world.pg, &world.seeded, &gate).await;
    let shown = evidence.expect("the evidence")[0]["issue"].clone();
    assert!(
        shown.as_str().unwrap_or_default().starts_with("differs"),
        "the approver still reads it: {shown}"
    );
}

/// The result stays valid when the test fails later, and the approver sees that it did.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_approver_sees_that_the_test_failed_on_a_newer_commit() {
    let world = World::new().await;
    for (passed, seen) in [(false, true), (true, false)] {
        world.change(|ci| {
            let mut row = ci.row().clone();
            row["passed"] = json!(passed);
            row["detail"] = json!("the newer result");
            ci.newer = Some(json!([row]));
        });
        let (step, _) = world
            .attest(&world.run, COMMIT)
            .await
            .unwrap_or_else(|error| panic!("refused: {} — {}", error.code, error.detail));
        let gate = world
            .cite(step)
            .await
            .expect("the older result still counts");
        let (evidence, _) = approval_meta(&world.pg, &world.seeded, &gate).await;
        let result = evidence.expect("the evidence")[0]["ci_results"][0].clone();
        let expected = json!({
            "commit": NEWER, "ci_run_id": NEWER_RUN, "detail": "the newer result",
        });
        assert_eq!(
            result.get("failed_on_newer_commit"),
            seen.then_some(&expected),
            "{result}"
        );
    }
}

/// A shell test prints its own verdict, and so can the code it tests.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_shell_test_is_refused() {
    let world = World::new().await;
    let shell = "scripts/ci/tests/some_harness.sh::V1";
    let feature = TWO_SCENARIOS.replace("@verify=V1", &format!("@verify=V1 @test={shell}"));
    let version = Some(Precondition::Version(1));
    put_spec(&world.pg, &world.seeded, &world.card, &feature, version).await;
    let run = new_run(&world).await;
    world.change(|ci| {
        ci.row()["test"] = json!(shell);
        ci.source = "some_harness V1".to_owned();
    });
    let refused = world
        .attest(&run, COMMIT)
        .await
        .expect_err("a printed verdict is no proof");
    assert_eq!(refused.code, "ci_evidence_shell_test");
}

/// The review entry is its author's word, and the approver is told so. Whoever asked for the gate
/// or is recorded as the card's maker cannot approve it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_review_is_shown_as_unchecked_and_no_maker_approves() {
    let world = World::new().await;
    let (pg, seeded) = (&world.pg, &world.seeded);
    let maker = support::reviewer_id(pg).await;
    let made_by = async |maker: Option<Uuid>| {
        sqlx::query("UPDATE card SET assignee_id = $2, created_by = NULL WHERE id = $1::uuid")
            .bind(&world.card)
            .bind(maker)
            .execute(&pg.super_pool)
            .await
            .expect("the card's maker");
    };
    made_by(None).await;
    let (step, _) = world.proves().await;
    let gate = world.cite(step).await.expect("the gate");
    let (evidence, _) = approval_meta(pg, seeded, &gate).await;
    let item = evidence.expect("the evidence")[0].clone();
    assert_eq!(
        item["maker"],
        "not recorded: conveyor cannot say that the approver is independent of the maker"
    );
    assert_eq!(item["ci_results"][0]["review"], "not checked");

    made_by(Some(maker)).await;
    let gate = world.cite(step).await.expect("the gate");
    let (evidence, _) = approval_meta(pg, seeded, &gate).await;
    let item = evidence.expect("the evidence")[0].clone();
    assert_eq!(
        item["maker"],
        "recorded: the maker cannot approve this card"
    );
    seed_laya_decision(pg, seeded, &gate, "accepted").await;
    approve_as_reviewer_agent(pg, seeded, &gate).await;
    for person in [maker, seeded.user_id] {
        let input = json!({"approval_id": gate, "decision": "approve", "note": "done"});
        let refused = call(pg, seeded, request(person, "approvals.decide", input))
            .await
            .expect_err("the maker and the requester cannot approve");
        let requester = refused.detail.contains("the requester cannot decide");
        assert!(
            requester || refused.code == "card_done_builder_cannot_decide",
            "{}: {}",
            refused.code,
            refused.detail
        );
    }
}

// ── the repository ──────────────────────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unregistered_repository_is_refused() {
    let world = World::build(false).await;
    let refused = world
        .attest(&world.run, COMMIT)
        .await
        .expect_err("the project has no repository");
    assert_eq!(refused.code, "ci_evidence_project_not_linked");
    for told in ["not linked to a repository", "repositories.link"] {
        assert!(refused.detail.contains(told), "{}", refused.detail);
    }
    assert!(world.hub.lock().expect("the stub").seen.is_empty());
}

/// A project linked after its spec was written is told so. Writing exactly the same spec again
/// is enough; a new link makes the spec old again.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_spec_older_than_its_repository_link_must_be_written_again() {
    let world = World::build(false).await;
    let (pg, seeded) = (&world.pg, &world.seeded);
    let repository = link(pg, seeded, world.project, REPO, "primary").await;
    world.merged(world.package).await;
    // The operator can read the link back, with the time of the link itself.
    let shown = call(
        pg,
        seeded,
        request(seeded.user_id, "projects.get", json!({"id": world.project})),
    )
    .await
    .expect("read the project");
    let linked_at: chrono::DateTime<chrono::Utc> =
        sqlx::query_scalar("SELECT created_at FROM project_repository WHERE project_id = $1")
            .bind(world.project)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the link");
    assert_eq!(
        output(&shown.body)["repository_links"],
        json!([{
            "repository_id": repository,
            "url": format!("https://github.com/{REPO}"),
            "role": "primary",
            "linked_at": linked_at,
        }])
    );
    let older = |refused: ActionError| {
        assert_eq!(refused.code, "ci_evidence_spec_older_than_link");
        for told in ["older than its project's repository link", "cards.spec_put"] {
            assert!(refused.detail.contains(told), "{}", refused.detail);
        }
    };
    older(
        world
            .attest(&world.run, COMMIT)
            .await
            .expect_err("the spec is older than the link"),
    );
    assert!(world.hub.lock().expect("the stub").seen.is_empty());

    put_spec(
        pg,
        seeded,
        &world.card,
        &named(TWO_SCENARIOS),
        Some(Precondition::Version(1)),
    )
    .await;
    let run = new_run(&world).await;
    world
        .attest(&run, COMMIT)
        .await
        .unwrap_or_else(|error| panic!("refused: {} — {}", error.code, error.detail));

    let mut tx = store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    store::repository::unlink_repository_tx(&mut tx, seeded.tenant, world.project, repository)
        .await
        .expect("unlink");
    tx.commit().await.expect("commit");
    let mut tx = store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    store::repository::link_repository_tx(
        &mut tx,
        seeded.tenant,
        world.project,
        repository,
        "primary",
    )
    .await
    .expect("link again");
    tx.commit().await.expect("commit");
    older(
        world
            .attest(&run, COMMIT)
            .await
            .expect_err("the link is new again"),
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn another_or_an_ambiguous_repository_is_refused() {
    let world = World::new().await;
    world.proves().await;
    world
        .refuses("ci_evidence_repository_mismatch", "a moved name", |ci| {
            ci.repository["full_name"] = json!("somebody/widgets");
        })
        .await;
    world
        .refuses(
            "ci_evidence_run_refused",
            "another repository's run",
            |ci| {
                ci.repository["id"] = json!(REPO_ID + 1);
            },
        )
        .await;
    world
        .refuses("ci_evidence_record_mismatch", "another record", |ci| {
            ci.record["repository"]["id"] = json!(REPO_ID + 1);
        })
        .await;
    link(
        &world.pg,
        &world.seeded,
        world.project,
        "acme/other",
        "primary",
    )
    .await;
    world
        .refuses(
            "ci_evidence_project_repository_ambiguous",
            "two primary repositories",
            |_| {},
        )
        .await;
}

// ── the commit ──────────────────────────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_missing_or_shortened_commit_is_refused() {
    let world = World::new().await;
    world.proves().await;
    let tenant = world.seeded.tenant;
    for (input, code) in [
        (json!({}), None),
        (json!({"commit": null}), None),
        (json!({"commit": COMMIT, "scenario": KEY}), None),
        (json!({"commit": ""}), Some("ci_evidence_commit_invalid")),
        (
            json!({"commit": "main"}),
            Some("ci_evidence_commit_invalid"),
        ),
        (
            json!({"commit": &COMMIT[..12]}),
            Some("ci_evidence_commit_invalid"),
        ),
        (
            json!({"commit": COMMIT.to_uppercase()}),
            Some("ci_evidence_commit_invalid"),
        ),
    ] {
        let (step, _) = world.start(&world.run, SCENARIO_ATTESTATION, &[KEY]).await;
        let refused = world
            .invoke(tenant, &world.run, step, input.clone())
            .await
            .expect_err("only a full commit is accepted");
        assert!((400..500).contains(&refused.status), "{input}");
        // The input schema refuses the others before the action runs.
        if let Some(code) = code {
            assert_eq!(refused.code, code, "{input}");
        }
    }
    for commit in [json!(&COMMIT[..12]), json!(""), Value::Null] {
        let step = world.stored(|output| output["commit"] = commit).await;
        world.not_evidence(step, "no complete CI result").await;
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_commit_that_is_not_on_the_default_branch_is_refused() {
    let world = World::new().await;
    world.proves().await;
    for status in ["behind", "diverged"] {
        world
            .refuses("ci_evidence_commit_not_on_default_branch", status, |ci| {
                ci.compare = status;
            })
            .await;
    }
    world
        .refuses(
            "ci_evidence_commit_not_on_default_branch",
            "a name that resolves elsewhere",
            |ci| ci.resolved = OTHER_COMMIT.to_owned(),
        )
        .await;
}

/// The sound result is 20 commits behind and proves; one more, or no answer, does not.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_commit_too_far_behind_the_default_branch_is_refused() {
    let world = World::new().await;
    world.proves().await;
    for (ahead_by, told) in [
        (json!(21), "21 commits behind"),
        (Value::Null, "an unknown number of commits behind"),
        (json!(-1), "an unknown number of commits behind"),
    ] {
        world.change(|ci| ci.ahead_by = ahead_by.clone());
        let refused = world
            .attest(&world.run, COMMIT)
            .await
            .expect_err("the commit is too old, or its distance is unknown");
        assert_eq!(refused.code, "ci_evidence_commit_too_old", "{ahead_by}");
        assert!(refused.detail.contains(told), "{}", refused.detail);
    }
}

/// Tests that started before the spec was written cannot show what it asks for, in a first
/// attempt or a later one.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_run_started_before_the_spec_is_refused() {
    let world = World::new().await;
    world.proves().await;
    world
        .refuses("ci_evidence_run_older_than_spec", "the producer", |ci| {
            ci.runs[0]["run_started_at"] = at(-1);
        })
        .await;
    world
        .refuses("ci_evidence_run_older_than_spec", "the tests", |ci| {
            ci.test_runs[0]["run_started_at"] = at(-1);
        })
        .await;
    world
        .refuses("ci_evidence_run_older_than_spec", "a rerun", |ci| {
            ci.run_again();
            ci.test_runs[0]["run_started_at"] = at(-1);
        })
        .await;
    world.change(|ci| ci.test_runs[0]["run_started_at"] = at(-1));
    let told = world
        .attest(&world.run, COMMIT)
        .await
        .expect_err("the run is older than the spec")
        .detail;
    for needed in ["a new merge into the default branch", "`Re-run all jobs`"] {
        assert!(told.contains(needed), "{told}");
    }
    world
        .refuses("ci_evidence_run_refused", "no time", |ci| {
            ci.runs[0]["run_started_at"] = Value::Null;
        })
        .await;
}

/// All jobs run again after the spec prove as much as a new run, up to the same distance.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_full_rerun_after_the_spec_is_accepted() {
    let world = World::new().await;
    world.change(Ci::run_again);
    let (step, proof) = world
        .attest(&world.run, COMMIT)
        .await
        .unwrap_or_else(|error| panic!("refused: {} — {}", error.code, error.detail));
    assert_eq!(proof["ci_run_attempt"], 2);
    assert_eq!(proof["sources"][0]["run_attempt"], 2);
    world.cite(step).await.expect("the rerun is evidence");
    world
        .refuses("ci_evidence_commit_too_old", "an old commit", |ci| {
            ci.run_again();
            ci.ahead_by = json!(21);
        })
        .await;
}

/// GitHub lists a job that a partial rerun kept under the new attempt, with its old start time.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_partial_rerun_is_refused() {
    let world = World::new().await;
    world.proves().await;
    let kept = |job: &mut Value| job["started_at"] = at(-1);
    world
        .refuses("ci_evidence_run_partial", "a kept test job", |ci| {
            ci.run_again();
            kept(&mut ci.test_jobs[1]);
        })
        .await;
    world
        .refuses("ci_evidence_run_partial", "a kept producer job", |ci| {
            ci.run_again();
            kept(&mut ci.jobs[0]);
        })
        .await;
    world
        .refuses("ci_evidence_run_partial", "no start time", |ci| {
            ci.test_jobs[1]["started_at"] = Value::Null;
        })
        .await;
    world
        .refuses("ci_evidence_run_refused", "a cut-off job list", |ci| {
            ci.test_jobs_total = 101;
        })
        .await;
    world.change(|ci| {
        ci.run_again();
        kept(&mut ci.test_jobs[1]);
    });
    let told = world
        .attest(&world.run, COMMIT)
        .await
        .expect_err("a job was kept")
        .detail;
    assert!(told.contains("checks-shard (2)"), "{told}");
    // A job that did not run in either attempt has no result to be old.
    world.change(|ci| {
        ci.run_again();
        kept(&mut ci.test_jobs[1]);
        ci.test_jobs[1]["conclusion"] = json!("skipped");
    });
    world
        .attest(&world.run, COMMIT)
        .await
        .expect("a skipped job is no kept result");
}

/// The results of an earlier attempt stay in the run beside the new ones.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_results_of_an_earlier_attempt_are_refused() {
    let world = World::new().await;
    world.proves().await;
    world
        .refuses("ci_evidence_results_outdated", "old results", |ci| {
            ci.run_again();
            ci.results["created_at"] = at(-1);
        })
        .await;
    world
        .refuses("ci_evidence_results_outdated", "another run", |ci| {
            ci.results["workflow_run"]["id"] = json!(TEST_RUN + 1);
        })
        .await;
    world
        .refuses("ci_evidence_source_refused", "no results", |ci| {
            ci.record["sources"][0]["artifacts"] = json!([]);
        })
        .await;
}

// ── the runs ────────────────────────────────────────────────────────────────────────────

/// A pull request's own run never counts, whatever its base is or was.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_pull_request_run_is_refused_whatever_its_base() {
    let world = World::new().await;
    world.proves().await;
    for base in ["main", "project/KEY"] {
        world
            .refuses("ci_evidence_run_refused", base, |ci| {
                ci.test_runs[0]["event"] = json!("pull_request");
                ci.test_runs[0]["pull_requests"] = json!([{"base": {"ref": base}}]);
            })
            .await;
    }
}

/// Without a merge queue a push to the default branch runs the whole suite. That run counts.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_push_run_that_ran_the_whole_suite_is_accepted() {
    let world = World::new().await;
    world.change(Ci::pushed);
    let (step, proof) = world
        .attest(&world.run, COMMIT)
        .await
        .unwrap_or_else(|error| panic!("refused: {} — {}", error.code, error.detail));
    world
        .cite(step)
        .await
        .unwrap_or_else(|error| panic!("not evidence: {}", error.detail));
    assert_eq!(proof["sources"][0]["run_id"], TEST_RUN, "{proof}");
    assert_eq!(proof["sources"][0]["branch"], "main", "{proof}");

    // What is asked of a merge-queue run is asked of this one too.
    for (field, value) in [
        ("head_branch", json!("feature")),
        ("head_branch", json!(QUEUE_BRANCH)),
        ("head_sha", json!(OTHER_COMMIT)),
        ("head_repository", json!({"id": REPO_ID + 1})),
    ] {
        world
            .refuses("ci_evidence_run_refused", field, |ci| {
                ci.pushed();
                ci.test_runs[0][field] = value;
            })
            .await;
    }
    world
        .refuses("ci_evidence_run_not_successful", "a failed push", |ci| {
            ci.pushed();
            ci.test_runs[0]["conclusion"] = json!("failure");
        })
        .await;
}

/// A push run skips its shards when the merge queue proved the commit, and succeeds all the same.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_push_run_that_skipped_a_test_shard_is_refused() {
    let world = World::new().await;
    world.change(Ci::pushed);
    world
        .attest(&world.run, COMMIT)
        .await
        .unwrap_or_else(|error| panic!("refused: {} — {}", error.code, error.detail));
    let code = "ci_evidence_suite_not_run";
    world
        .refuses(code, "every shard skipped", |ci| {
            ci.pushed();
            ci.test_jobs = vec![job("classify"), job("checks-shard")];
            ci.test_jobs[1]["conclusion"] = json!("skipped");
            ci.test_jobs_total = 2;
        })
        .await;
    world
        .refuses(code, "one shard skipped", |ci| {
            ci.pushed();
            ci.test_jobs[4]["conclusion"] = json!("skipped");
        })
        .await;
    world
        .refuses(code, "one shard failed", |ci| {
            ci.pushed();
            ci.test_jobs[7]["conclusion"] = json!("failure");
        })
        .await;
    world
        .refuses(code, "one shard absent", |ci| {
            ci.pushed();
            ci.test_jobs.pop();
            ci.test_jobs_total = 7;
        })
        .await;
}

/// A run somebody started by hand, of either workflow or of another one, and an old run that was
/// started again.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_run_started_by_hand_is_refused() {
    let world = World::new().await;
    world.proves().await;
    world
        .refuses("ci_evidence_run_refused", "the producer", |ci| {
            ci.runs[0]["event"] = json!("workflow_dispatch");
        })
        .await;
    world
        .refuses("ci_evidence_run_refused", "the tests", |ci| {
            ci.test_runs[0]["event"] = json!("workflow_dispatch");
        })
        .await;
    world
        .refuses("ci_evidence_source_refused", "named tests", |ci| {
            let other = json!(".github/workflows/gate-evidence.yml");
            ci.test_runs[0]["path"] = other.clone();
            ci.record["sources"][0]["workflow"] = other;
        })
        .await;
    world
        .refuses("ci_evidence_record_mismatch", "started again", |ci| {
            ci.runs[0]["run_attempt"] = json!(2);
        })
        .await;
}

/// A branch can change the producer or a workflow and run it. That run is not on the default
/// branch, so it never counts.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_run_of_a_branch_with_its_own_workflow_is_refused() {
    let world = World::new().await;
    world.proves().await;
    world
        .refuses("ci_evidence_run_refused", "the producer's branch", |ci| {
            ci.runs[0]["head_branch"] = json!("slice/changes-the-producer");
        })
        .await;
    world
        .refuses(
            "ci_evidence_commit_not_on_default_branch",
            "the branch's commit",
            |ci| ci.compare = "diverged",
        )
        .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_pull_request_fork_or_branch_run_is_refused() {
    let world = World::new().await;
    world.proves().await;
    for (field, value) in [
        ("event", json!("pull_request")),
        ("event", json!("workflow_dispatch")),
        ("head_branch", json!("feature")),
        ("head_sha", json!(OTHER_COMMIT)),
        ("head_repository", json!({"id": REPO_ID + 1})),
        ("repository", json!({"id": REPO_ID + 1})),
    ] {
        let what = format!("{field} = {value}");
        world
            .refuses(
                "ci_evidence_run_refused",
                &format!("producer {what}"),
                |ci| {
                    ci.runs[0][field] = value.clone();
                },
            )
            .await;
        world
            .refuses("ci_evidence_run_refused", &format!("tests {what}"), |ci| {
                ci.test_runs[0][field] = value;
            })
            .await;
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn another_workflow_file_is_refused() {
    let world = World::new().await;
    world.proves().await;
    let other = json!(".github/workflows/other.yml");
    world
        .refuses("ci_evidence_run_refused", "the producer's file", |ci| {
            ci.runs[0]["path"] = other.clone();
        })
        .await;
    world
        .refuses("ci_evidence_run_refused", "the test run's file", |ci| {
            ci.test_runs[0]["path"] = other.clone();
        })
        .await;
    world
        .refuses(
            "ci_evidence_record_mismatch",
            "the record's producer",
            |ci| {
                ci.record["producer"]["workflow"] = other.clone();
            },
        )
        .await;
    world
        .refuses("ci_evidence_source_refused", "the record's source", |ci| {
            ci.record["sources"][0]["workflow"] = other.clone();
        })
        .await;
    world
        .refuses("ci_evidence_source_refused", "no source", |ci| {
            ci.record["sources"] = json!([]);
        })
        .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_failed_or_cancelled_run_is_refused() {
    let world = World::new().await;
    world.proves().await;
    for (status, conclusion) in [
        ("completed", json!("failure")),
        ("completed", json!("cancelled")),
        ("completed", json!("skipped")),
        ("in_progress", Value::Null),
    ] {
        let set = |run: &mut Value| {
            run["status"] = json!(status);
            run["conclusion"] = conclusion.clone();
        };
        let what = format!("{status} {conclusion}");
        world
            .refuses("ci_evidence_run_not_successful", &what, |ci| {
                set(&mut ci.runs[0]);
            })
            .await;
        world
            .refuses("ci_evidence_run_not_successful", &what, |ci| {
                set(&mut ci.test_runs[0]);
            })
            .await;
    }
    world
        .refuses("ci_evidence_run_missing", "no producer run", |ci| {
            ci.runs.clear();
        })
        .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unsuccessful_producer_job_is_refused() {
    let world = World::new().await;
    world.proves().await;
    for conclusion in ["failure", "skipped", "cancelled"] {
        world
            .refuses("ci_evidence_job_not_successful", conclusion, |ci| {
                ci.jobs[0]["conclusion"] = json!(conclusion);
            })
            .await;
    }
    world
        .refuses("ci_evidence_job_not_successful", "another job", |ci| {
            ci.jobs[0]["name"] = json!("Something else");
        })
        .await;
}

/// A later run, or a later attempt of the tests, with another result voids the earlier success.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_rerun_that_failed_is_refused() {
    let world = World::new().await;
    world.proves().await;
    world
        .refuses(
            "ci_evidence_run_not_successful",
            "a later producer run",
            |ci| {
                let mut later = ci.runs[0].clone();
                later["id"] = json!(PRODUCER_RUN + 1);
                later["conclusion"] = json!("failure");
                ci.runs.push(later);
            },
        )
        .await;
    world
        .refuses(
            "ci_evidence_run_not_successful",
            "a later test attempt",
            |ci| {
                ci.test_runs[0]["run_attempt"] = json!(2);
                ci.test_runs[0]["conclusion"] = json!("failure");
            },
        )
        .await;
    world
        .refuses("ci_evidence_source_rerun", "tests run again", |ci| {
            ci.test_runs[0]["run_attempt"] = json!(2);
        })
        .await;
}

// ── the record ──────────────────────────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_record_for_another_run_or_commit_is_refused() {
    let world = World::new().await;
    world.proves().await;
    for (pointer, value) in [
        ("/commit", json!(OTHER_COMMIT)),
        ("/commit", json!(&COMMIT[..12])),
        ("/producer/run_id", json!(PRODUCER_RUN + 1)),
        ("/producer/run_attempt", json!(2)),
        ("/schema", json!("scenario-attestation/v2")),
    ] {
        world
            .refuses("ci_evidence_record_mismatch", pointer, |ci| {
                *ci.record.pointer_mut(pointer).expect("the field") = value;
            })
            .await;
    }
    world
        .refuses("ci_evidence_record_unreadable", "no commit", |ci| {
            ci.record
                .as_object_mut()
                .expect("a record")
                .remove("commit");
        })
        .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_expired_altered_or_missing_artifact_is_refused() {
    let world = World::new().await;
    world.proves().await;
    world
        .refuses("ci_evidence_artifact_missing", "none", |ci| {
            ci.artifacts.clear();
        })
        .await;
    world
        .refuses("ci_evidence_artifact_missing", "another name", |ci| {
            ci.artifacts[0]["name"] = json!("scenario-attestation");
        })
        .await;
    world
        .refuses("ci_evidence_artifact_expired", "expired", |ci| {
            ci.artifacts[0]["expired"] = json!(true);
        })
        .await;
    world
        .refuses("ci_evidence_artifact_altered", "other bytes", |ci| {
            ci.digest = Some(digest(b"other bytes"));
        })
        .await;
    world
        .refuses("ci_evidence_artifact_refused", "no digest", |ci| {
            ci.digest = Some(String::new());
        })
        .await;
    for (pointer, value) in [
        ("/workflow_run/id", json!(PRODUCER_RUN + 1)),
        ("/workflow_run/head_sha", json!(OTHER_COMMIT)),
        ("/size_in_bytes", json!(1_u64 << 40)),
    ] {
        world
            .refuses("ci_evidence_artifact_refused", pointer, |ci| {
                *ci.artifacts[0].pointer_mut(pointer).expect("the field") = value;
            })
            .await;
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_hostile_archive_is_refused() {
    let world = World::new().await;
    world.proves().await;
    let record = serde_json::to_vec(&Ci::sound(world.package).record).expect("the record");
    // A stored file reads as well as a deflated one, so these archives fail for their own fault.
    let sound = zip(FILE, &record, false);
    world.change(|ci| ci.archive = Some(sound.clone()));
    world
        .attest(&world.run, COMMIT)
        .await
        .unwrap_or_else(|error| panic!("refused: {} — {}", error.code, error.detail));

    let central = sound.len() - 22 - 46 - FILE.len();
    let altered = |at: usize, bytes: &[u8]| {
        let mut archive = sound.clone();
        archive[at..at + bytes.len()].copy_from_slice(bytes);
        archive
    };
    let two = conveyor_zipstore::archive(&[(FILE, &record), ("more.json", b"{}")])
        .expect("an archive of two files");
    let large = (33_u32 * 1024 * 1024).to_le_bytes();
    for (what, archive) in [
        ("no archive", b"{}".to_vec()),
        ("two files", two),
        ("another file", zip("other.json", &record, true)),
        ("a path", zip("../scenario-attestation.json", &record, true)),
        ("a cut archive", sound[..sound.len() - 1].to_vec()),
        ("an encrypted file", altered(central + 8, &[1, 0])),
        ("an unknown compression", altered(central + 10, &[99, 0])),
        ("a wrong checksum", altered(central + 16, &[0; 4])),
        ("a size that lies", altered(central + 24, &[1, 0, 0, 0])),
        ("a file that is too large", altered(central + 24, &large)),
        ("ZIP64", altered(central + 24, &[0xff; 4])),
        ("an offset outside", altered(central + 42, &[0xfe; 4])),
    ] {
        world
            .refuses("ci_evidence_archive_refused", what, |ci| {
                ci.archive = Some(archive);
            })
            .await;
    }
    world
        .refuses(
            "ci_evidence_github_refused",
            "a download over the limit",
            |ci| {
                ci.archive = Some(vec![0; 8 * 1024 * 1024 + 1]);
            },
        )
        .await;
}

// ── the card ────────────────────────────────────────────────────────────────────────────

/// A changed spec stops a run that pinned the old one, and voids a proof recorded for it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_stale_spec_version_is_refused() {
    let world = World::new().await;
    let (step, _) = world.proves().await;
    put_spec(
        &world.pg,
        &world.seeded,
        &world.card,
        &named(TWO_SCENARIOS),
        Some(Precondition::Version(1)),
    )
    .await;
    world
        .refuses("ci_evidence_spec_stale", "the spec moved on", |_| {})
        .await;
    world
        .cite(step)
        .await
        .expect_err("the proof is for the old spec");
}

/// Two cards can carry the same `@verify` id. The record names the work package, so one card's
/// result never proves the other's scenario.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_shared_id_on_another_card_is_refused() {
    let world = World::new().await;
    let (_, proof) = world.proves().await;
    let (pg, seeded) = (&world.pg, &world.seeded);
    let (card, _) = create_card_of_type(pg, seeded, &world.board, &world.active, "delivery").await;
    let package = work_package(pg, seeded, world.project, &card).await;
    world.merged(package).await;
    put_spec(pg, seeded, &card, &named(TWO_SCENARIOS), None).await;
    let run = run_to_success(pg, seeded, &card, &[KEY]).await;
    let refused = world
        .attest(&run, COMMIT)
        .await
        .expect_err("the record names another work package");
    assert_eq!(refused.code, "ci_evidence_other_work_package");

    // Not with a copy of the first card's proof either.
    let (step, position) = world.start(&run, SCENARIO_ATTESTATION, &[KEY]).await;
    let mut copy = proof;
    copy["step_id"] = json!(step);
    copy["run_id"] = json!(run);
    world.finish(&run, position, &copy).await;
    let cited = json!([{"scenario": KEY, "step_id": step}]);
    let refused = request_scenario_gate(pg, seeded, &card, cited)
        .await
        .expect_err("the proof is another card's");
    assert!(
        refused.detail.contains("for another card, work package"),
        "{}",
        refused.detail
    );

    for (what, packages, check) in [
        ("no work package", json!([]), "in the snapshot"),
        ("a check that failed", json!([world.package]), "missing"),
    ] {
        world
            .refuses("ci_evidence_other_work_package", what, |ci| {
                ci.row()["work_packages"] = packages;
                ci.row()["work_package_check"] = json!(check);
            })
            .await;
    }
}

/// Two packages cannot rest on one test: not on one shared row, not on one test under two ids, and
/// not one after the other.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn two_packages_cannot_share_one_proof() {
    let world = World::new().await;
    world.proves().await;
    let other = Uuid::now_v7();
    let bound = |ci: &mut Ci, id: &str, test: &str, package: Uuid| {
        let mut row = ci.row().clone();
        row["id"] = json!(id);
        row["test"] = json!(test);
        row["work_packages"] = json!([package]);
        // What the other row is worth does not matter: its package names this test.
        row["passed"] = json!(false);
        let rows = ci.record["scenarios"].as_array_mut().expect("the rows");
        rows.push(row);
    };
    world
        .refuses("ci_evidence_shared", "one row for two packages", |ci| {
            ci.row()["work_packages"] = json!([world.package, other]);
        })
        .await;
    world
        .refuses("ci_evidence_shared", "one test under two ids", |ci| {
            bound(ci, "V9", TEST, other);
        })
        .await;
    // The same package may use its test twice, and another package may have a test of its own.
    world.change(|ci| {
        bound(ci, "V8", TEST, world.package);
        bound(ci, "V9", "crates/actions/tests/some_module.rs::own", other);
    });
    world
        .attest(&world.run, COMMIT)
        .await
        .unwrap_or_else(|error| panic!("refused: {} — {}", error.code, error.detail));
}

/// The record shows one commit. A manifest that moves a test from a closed package to the next one
/// is sound there, and the gate still refuses it: when it is requested and when it is approved.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_test_that_closed_one_card_does_not_close_another() {
    let world = World::new().await;
    let (pg, seeded) = (&world.pg, &world.seeded);
    let (first, _) = world.proves().await;
    let (card, _) = create_card_of_type(pg, seeded, &world.board, &world.active, "delivery").await;
    let package = work_package(pg, seeded, world.project, &card).await;
    world.merged(package).await;
    put_spec(pg, seeded, &card, &named(TWO_SCENARIOS), None).await;
    let run = run_to_success(pg, seeded, &card, &[KEY]).await;
    world.change(|ci| ci.row()["work_packages"] = json!([package]));
    let (second, _) = world
        .attest(&run, COMMIT)
        .await
        .unwrap_or_else(|error| panic!("refused: {} — {}", error.code, error.detail));
    let cited = json!([{"scenario": KEY, "step_id": second}]);
    // While no gate rests on the test, either card may ask.
    let waiting = request_scenario_gate(pg, seeded, &card, cited.clone())
        .await
        .expect("no other card is closed by the test yet");
    let waiting = text(output(&waiting.body), "id");

    let gate = world.cite(first).await.expect("the first card's gate");
    approve(pg, seeded, &gate).await;

    seed_laya_decision(pg, seeded, &waiting, "accepted").await;
    let refused = decide_as_reviewer_agent(pg, seeded, &waiting)
        .await
        .expect_err("the waiting gate rests on the same test");
    assert_eq!(refused.code, "gate_evidence_step_not_executed");
    assert!(
        refused.detail.contains("already closed another card"),
        "{}",
        refused.detail
    );
    let refused = request_scenario_gate(pg, seeded, &card, cited)
        .await
        .expect_err("a new gate rests on it too");
    assert!(
        refused.detail.contains("already closed another card"),
        "{}",
        refused.detail
    );
}

/// The database's tenant separation stops this one: the other tenant cannot see the step. The test
/// does not reach a check of the action itself.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn another_tenants_card_is_refused() {
    let world = World::new().await;
    world.proves().await;
    let other = support::seed(&world.pg, "dev-b", "bob", "Bob").await;
    let (step, _) = world.start(&world.run, SCENARIO_ATTESTATION, &[KEY]).await;
    let refused = world
        .invoke(other.tenant, &world.run, step, json!({"commit": COMMIT}))
        .await
        .expect_err("the step belongs to another tenant");
    assert_eq!(refused.code, "ci_evidence_step_required");
}

/// An id can sit on a test of something else. Only the test that the card's spec names counts, when
/// the result is recorded and when the gate judges it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn another_test_than_the_spec_names_is_refused() {
    let world = World::new().await;
    world.proves().await;
    for other in [
        "crates/actions/tests/some_module.rs::another_test",
        "crates/actions/tests/another_module.rs::some_test",
        "crates/actions/tests/some_module.rs::some_test_too",
    ] {
        world
            .refuses("ci_evidence_other_test", other, |ci| {
                ci.row()["test"] = json!(other);
            })
            .await;
    }
    let step = world
        .stored(|proof| {
            proof["scenarios"][0]["test"] =
                json!("crates/actions/tests/some_module.rs::another_test");
        })
        .await;
    world
        .cite(step)
        .await
        .expect_err("a stored proof by another test is not evidence");
}

/// A browser test's name holds an `@`, which a tag cannot.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_spec_names_a_browser_test_without_its_at_sign() {
    let world = World::new().await;
    let feature = TWO_SCENARIOS.replace(
        "@verify=V1",
        "@verify=V1 @test=apps/web/e2e/some.spec.ts::verify=V1",
    );
    let version = Some(Precondition::Version(1));
    put_spec(&world.pg, &world.seeded, &world.card, &feature, version).await;
    let run = new_run(&world).await;
    world.change(|ci| ci.row()["test"] = json!("apps/web/e2e/some.spec.ts::@verify=V1"));
    world
        .attest(&run, COMMIT)
        .await
        .unwrap_or_else(|error| panic!("refused: {} — {}", error.code, error.detail));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_spec_that_names_no_test_is_refused() {
    let world = World::new().await;
    world.proves().await;
    let version = Some(Precondition::Version(1));
    let unnamed = TWO_SCENARIOS;
    put_spec(&world.pg, &world.seeded, &world.card, unnamed, version).await;
    let run = new_run(&world).await;
    let refused = world
        .attest(&run, COMMIT)
        .await
        .expect_err("the spec names no test");
    assert_eq!(refused.code, "ci_evidence_test_not_named");
    assert!(refused.detail.contains("@test="), "{}", refused.detail);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_step_must_name_a_scenario() {
    let world = World::new().await;
    world.proves().await;
    let (step, _) = world.start(&world.run, SCENARIO_ATTESTATION, &[]).await;
    let refused = world
        .invoke(
            world.seeded.tenant,
            &world.run,
            step,
            json!({"commit": COMMIT}),
        )
        .await
        .expect_err("the step names no scenario");
    assert_eq!(refused.code, "ci_evidence_scenario_required");
}

// ── an outage ───────────────────────────────────────────────────────────────────────────

/// GitHub being away is no answer: the step waits, never passes, and ends after half an hour.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_outage_or_rate_limit_never_passes() {
    let world = World::new().await;
    world.proves().await;
    let (step, _) = world.start(&world.run, SCENARIO_ATTESTATION, &[KEY]).await;
    let tenant = world.seeded.tenant;
    let read = || world.invoke(tenant, &world.run, step, json!({"commit": COMMIT}));
    for down in [
        (500, "oops"),
        (503, "unavailable"),
        (429, "slow down"),
        (403, "API rate limit exceeded"),
    ] {
        world.change(|ci| ci.down = Some(down));
        let waits = read().await.expect_err("an outage proves nothing");
        assert_eq!(waits.code, "ci_evidence_github_unavailable", "{down:?}");
        assert_eq!(waits.status, 503, "{down:?}: the engine tries again");
    }
    for (down, code) in [
        ((403, "forbidden"), "ci_evidence_github_refused"),
        ((404, "not found"), "ci_evidence_github_not_found"),
    ] {
        world.change(|ci| ci.down = Some(down));
        let refused = read().await.expect_err("a refusal proves nothing");
        assert_eq!(refused.status, 422, "{down:?}");
        assert_eq!(refused.code, code, "{down:?}");
    }
    world.change(|_| {});
    read().await.expect("GitHub is back");

    sqlx::query("UPDATE run_step SET created_at = now() - interval '31 minutes' WHERE id = $1")
        .bind(step)
        .execute(&world.pg.super_pool)
        .await
        .expect("age the step");
    world.change(|ci| ci.down = Some((503, "unavailable")));
    let ended = read().await.expect_err("the wait has an end");
    assert_eq!(ended.code, "ci_evidence_github_unavailable");
    assert_eq!(
        ended.status, 422,
        "the step fails instead of waiting forever"
    );
}

/// A credential that lacks a permission proves nothing. The refusal names the permission, so its
/// owner knows what to grant.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_missing_github_permission_is_named() {
    const LACKS: &str = r#"{"message":"Resource not accessible by integration"}"#;
    let world = World::new().await;
    let (step, _) = world.start(&world.run, SCENARIO_ATTESTATION, &[KEY]).await;
    for (part, code, permission) in [
        (
            "/repos/",
            "ci_evidence_contents_read_missing",
            "Contents: read",
        ),
        (
            "/commits/",
            "ci_evidence_contents_read_missing",
            "Contents: read",
        ),
        (
            "/compare/",
            "ci_evidence_contents_read_missing",
            "Contents: read",
        ),
        (
            "/actions/workflows/",
            "ci_evidence_actions_read_missing",
            "Actions: read",
        ),
        (
            "/actions/runs/",
            "ci_evidence_actions_read_missing",
            "Actions: read",
        ),
        (
            "/attempts/",
            "ci_evidence_actions_read_missing",
            "Actions: read",
        ),
        (
            "/artifacts",
            "ci_evidence_actions_read_missing",
            "Actions: read",
        ),
        ("/zip", "ci_evidence_actions_read_missing", "Actions: read"),
    ] {
        for (status, body, code) in [
            (403, LACKS, code),
            (404, "not found", "ci_evidence_github_not_found"),
        ] {
            world.change(|ci| ci.denied = Some((part, status, body)));
            let refused = world
                .invoke(
                    world.seeded.tenant,
                    &world.run,
                    step,
                    json!({"commit": COMMIT}),
                )
                .await
                .expect_err("a read that GitHub refuses proves nothing");
            assert_eq!(refused.status, 422, "{part} {status}");
            assert_eq!(refused.code, code, "{part} {status}");
            assert!(refused.detail.contains(permission), "{}", refused.detail);
        }
    }
    let output: Option<Value> = sqlx::query_scalar("SELECT output FROM run_step WHERE id = $1")
        .bind(step)
        .fetch_one(&world.pg.super_pool)
        .await
        .expect("the step");
    // A started step holds an empty object until it finishes.
    assert_eq!(output, Some(json!({})), "nothing is recorded");
}

// ── the stored output ───────────────────────────────────────────────────────────────────

/// The gate judges the stored output, so nobody else may write it: an agent that calls the action
/// as a tool, a person, a person who edits the step, and a change behind the step's back all end
/// without proof.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn nobody_else_can_write_or_edit_the_stored_proof() {
    let world = World::new().await;
    let (step, proof) = world.proves().await;

    // An agent step that holds the action as a tool.
    let (agent, _) = world.start(&world.run, "agent.run", &[KEY]).await;
    let refused = world
        .invoke(
            world.seeded.tenant,
            &world.run,
            agent,
            json!({"commit": COMMIT}),
        )
        .await
        .expect_err("an agent step is not this action's step");
    assert_eq!(refused.code, "ci_evidence_step_required");

    // A person, with every right.
    call(
        &world.pg,
        &world.seeded,
        request(
            world.seeded.user_id,
            SCENARIO_ATTESTATION,
            json!({"commit": COMMIT}),
        ),
    )
    .await
    .expect_err("only the engine may run the action");

    // An edit through the one action that can write a step's output, even with the same proof.
    let edited = call(
        &world.pg,
        &world.seeded,
        request_with(
            world.seeded.user_id,
            "runs.checkpoints_edit",
            json!({"run_id": world.run, "checkpoint_id": step, "fields": {"output": proof}}),
            Some(Precondition::Version(1)),
        ),
    )
    .await
    .expect("the edit itself is allowed");
    assert_eq!(edited.status, 200, "{}", edited.body);
    world.not_evidence(step, "was edited afterwards").await;

    // A change that leaves no trace on the step's version.
    let step = world.stored(|_| {}).await;
    world.cite(step).await.expect("a sound stored proof counts");
    sqlx::query(
        "UPDATE run_step SET output = jsonb_set(output, '{commit}', to_jsonb($2::text))
          WHERE id = $1",
    )
    .bind(step)
    .bind(OTHER_COMMIT)
    .execute(&world.pg.super_pool)
    .await
    .expect("change the stored output");
    world.not_evidence(step, "was edited afterwards").await;
}

/// A stored output counts only as the complete proof of this step, card and scenario.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_stored_proof_for_something_else_is_not_evidence() {
    let world = World::new().await;
    for (field, value) in [
        ("schema", json!("something/v1")),
        ("workflow", json!(TESTS)),
        ("artifact_digest", json!("sha256:short")),
        ("ci_run_id", json!(0)),
        ("ci_run_attempt", json!(0)),
        ("unknown", json!(true)),
    ] {
        let step = world.stored(|output| output[field] = value).await;
        world.not_evidence(step, "no complete CI result").await;
    }
    for (field, value) in [
        ("card_id", json!(Uuid::now_v7())),
        ("work_package_id", json!(Uuid::now_v7())),
        ("run_id", json!(Uuid::now_v7())),
        ("step_id", json!(Uuid::now_v7())),
        ("spec_version", json!(2)),
    ] {
        let step = world.stored(|output| output[field] = value).await;
        world
            .not_evidence(step, "for another card, work package")
            .await;
    }
    for (field, value) in [
        ("scenario", json!("the-second-part")),
        ("verify", json!("V2")),
    ] {
        let step = world
            .stored(|output| output["scenarios"][0][field] = value)
            .await;
        world
            .not_evidence(step, "for another card, work package")
            .await;
    }
}
