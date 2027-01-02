//! conveyor#4312 (C5) — the work-package PR open and gated merge callers over the GitHub
//! transport (`crates/actions/src/integrations/work_package_pr.rs`), against a local GitHub stub.
//!
//! Run with `conveyor-actions --test work_package_pr`.
//!
//! @verify=WPACT.1 `open_pr_opens_the_work_package_pr_and_adopts_a_repeat`: `work_package.pr_open`
//! opens one non-draft PR on `wp/<KEY>-<wp8>-<slug>` targeting `project/<KEY>`, carrying the body
//! contract and `Closes #<anchor>`/`Closes #<task>`, and a repeat on the same branch adopts it.
//! @verify=WPACT.2 `open_pr_refuses_wrong_base_branch_and_body`: a base other than
//! `project/<KEY>` is `wrong_base`, a mis-shaped branch `branch_identity_mismatch`, a body
//! missing a delivery heading `body_contract_incomplete` and one without `Closes #<anchor>`
//! `anchor_not_closed`; none opens a PR.
//! @verify=WPACT.3 `open_pr_refuses_duplicate_unknown_and_ungranted`: an unknown id is
//! `unknown_work_package`, a non-`work_package` node `not_work_package`, a project with no
//! repository `publish_not_configured`, a second PR naming the same work package
//! `duplicate_work_package_pr`, and a caller without `integrations:write` `action-forbidden`.
//! @verify=WPACT.4 `open_pr_refuses_sequencing_tranche_and_baseline`: with exactly one active
//! tranche a work package outside it is `sequencing_tranche`, one whose project has no accepted
//! scope baseline `sequencing_baseline_missing`, and one absent from the baseline
//! `sequencing_baseline_absent`; the work package in the active tranche and baseline opens.
//! @verify=WPACT.5 `merge_enqueues_the_pr_behind_an_approved_gate`: `work_package.pr_merge`
//! merges the open work-package PR directly into `project/<KEY>`, squashed and pinned to the
//! reviewed head, behind an approved human gate decided by a distinct reviewer; the merge queue is
//! used only for a PR based on `main`.
//! @verify=WPACT.6 `merge_refuses_no_gate_self_approval_and_moved_head`: no gate is
//! `approval_required`, an unapproved gate `approval_not_approved`, a self-approved gate
//! `self_approved`, a moved head `branch_head_mismatch`, a wrong base `wrong_base`, a non-wp head
//! `branch_identity_mismatch`, a closed PR `pr_not_open` and a merge GitHub refuses
//! `merge_refused`; none reaches the merge queue.
//! @verify=WPACT.7 `open_pr_refuses_an_unaccepted_needs_prerequisite`: in the active tranche and
//! baseline, a `needs` prerequisite that is not accepted is `sequencing_prerequisite_not_accepted`,
//! one no WBS node carries `sequencing_prerequisite_missing`; an accepted one lets the PR open, and
//! `informs` or incoming edges never gate it.
//! @verify=WPACT.8 `merge_requires_green_required_checks_at_the_head`: below `main` a red, pending
//! or missing required check, green checks on another SHA only, and a repository with no required
//! checks are each refused with a typed code and merge nothing.
//! @verify=WPACT.9 `packages_that_share_their_first_8_characters_stay_apart`: only the full
//! `wp:<uuid>`, in the body or as a label, says which package a PR delivers. A branch with the older
//! first-8 name works for the package that its PR names in full, and for no other.
//! @verify=DEPREAL.2 `a_real_dependency_blocks_and_names_the_result`: a package that uses a named
//! result of a package that is not accepted cannot open its PR; the refusal names both.
//! @verify=WPACT.10 `the_short_id_is_the_one_the_scripts_use`: the branch name shows the same 8
//! characters in Rust as in `scripts/ci/work_package_lineage.py:short_id`.

mod support;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::to_bytes;
use axum::extract::Request;
use axum::response::{IntoResponse, Response};
use conveyor_actions::integrations::github::{GitHub, MergeQueueEntry, RepoRef};
use conveyor_actions::integrations::work_package_pr::{Landed, land_pull, short_id};
use conveyor_actions::{Authority, InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";
const REVIEWER: &str = "dev:reviewer";
const GATE: &str = "work_package.pr_merge";
const ANCHOR: u64 = 4312;
const TASK: u64 = 4313;

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

// ── the GitHub stub ───────────────────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
struct StubPull {
    number: u64,
    html_url: String,
    body: String,
    branch: String,
    base: String,
    sha: String,
    state: String,
    merged: bool,
    labels: Vec<String>,
}

#[derive(Default)]
struct StubState {
    pulls: Vec<StubPull>,
    next: u64,
    heads: BTreeMap<String, String>,
    open_pull_calls: usize,
    enqueue_calls: usize,
    /// Every body the direct-merge route received.
    merge_bodies: Vec<Value>,
    refuse_merge: bool,
    /// The check runs GitHub reports, by commit SHA.
    checks: BTreeMap<String, Vec<Value>>,
}

#[derive(Clone)]
struct GhStub {
    base: String,
    state: Arc<Mutex<StubState>>,
}

impl GhStub {
    async fn start() -> GhStub {
        let state = Arc::new(Mutex::new(StubState {
            next: 100,
            checks: BTreeMap::from([("head-sha".to_owned(), vec![check("completed", "success")])]),
            ..StubState::default()
        }));
        let stub = GhStub {
            base: String::new(),
            state,
        };
        let app = Router::new()
            .fallback(stub_handler)
            .with_state(stub.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind github stub");
        let addr = listener.local_addr().expect("github stub addr");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        GhStub {
            base: format!("http://{addr}"),
            ..stub
        }
    }

    fn seed_pull(&self, number: u64, branch: &str, base: &str, body: &str, state: &str) {
        let mut guard = self.state.lock().expect("stub state");
        guard.pulls.push(StubPull {
            number,
            html_url: format!("https://github.example/acme/site/pull/{number}"),
            body: body.to_owned(),
            branch: branch.to_owned(),
            base: base.to_owned(),
            sha: "head-sha".to_owned(),
            state: state.to_owned(),
            merged: false,
            labels: Vec::new(),
        });
    }

    fn set_pull_state(&self, number: u64, state: &str) {
        let mut guard = self.state.lock().expect("stub state");
        if let Some(pull) = guard.pulls.iter_mut().find(|pull| pull.number == number) {
            pull.state = state.to_owned();
        }
    }

    fn open_pull_calls(&self) -> usize {
        self.state.lock().expect("stub state").open_pull_calls
    }

    fn set_checks(&self, checks: &[(&str, Vec<Value>)]) {
        self.state.lock().expect("stub state").checks = checks
            .iter()
            .map(|(sha, runs)| ((*sha).to_owned(), runs.clone()))
            .collect();
    }

    fn merge_calls(&self) -> usize {
        self.state.lock().expect("stub state").merge_bodies.len()
    }

    fn enqueue_calls(&self) -> usize {
        self.state.lock().expect("stub state").enqueue_calls
    }
}

/// One run of the repository's required check, `checks`; an empty conclusion is GitHub's `null`.
fn label_rows(labels: &[String]) -> Vec<Value> {
    labels.iter().map(|name| json!({"name": name})).collect()
}

fn check(status: &str, conclusion: &str) -> Value {
    json!({
        "id": 1,
        "name": "checks",
        "status": status,
        "conclusion": (!conclusion.is_empty()).then_some(conclusion),
        "pull_requests": [],
    })
}

async fn stub_handler(
    axum::extract::State(stub): axum::extract::State<GhStub>,
    request: Request,
) -> Response {
    let method = request.method().as_str().to_owned();
    let path = request.uri().path().to_owned();
    let query = request.uri().query().unwrap_or_default().to_owned();
    let body_bytes = to_bytes(request.into_body(), usize::MAX)
        .await
        .unwrap_or_default();
    let body: Value = if body_bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&body_bytes).unwrap_or(Value::Null)
    };
    let mut state = stub.state.lock().expect("stub state");
    match route(&mut state, &method, &path, &query, &body) {
        Some((status, value)) => (
            axum::http::StatusCode::from_u16(status).expect("status"),
            axum::Json(value),
        )
            .into_response(),
        None => (
            axum::http::StatusCode::NOT_FOUND,
            axum::Json(json!({"message": "Not Found"})),
        )
            .into_response(),
    }
}

fn percent_decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3])
            && let Ok(byte) = u8::from_str_radix(hex, 16)
        {
            out.push(byte);
            i += 3;
            continue;
        }
        if bytes[i] == b'+' {
            out.push(b' ');
        } else {
            out.push(bytes[i]);
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn query_param(query: &str, key: &str) -> Option<String> {
    query.split('&').find_map(|pair| {
        let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
        (name == key).then(|| percent_decode(value))
    })
}

fn route(
    state: &mut StubState,
    method: &str,
    path: &str,
    query: &str,
    body: &Value,
) -> Option<(u16, Value)> {
    let segments: Vec<&str> = path.trim_matches('/').split('/').collect();
    if method == "POST" && segments == ["graphql"] {
        let query_text = body
            .get("query")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if query_text.contains("enqueuePullRequest") {
            state.enqueue_calls += 1;
            return Some((
                200,
                json!({"data": {"enqueuePullRequest": {"mergeQueueEntry": {"position": 2, "state": "QUEUED"}}}}),
            ));
        }
        let number = body
            .pointer("/variables/number")
            .and_then(Value::as_u64)
            .unwrap_or(0);
        let pull = state.pulls.iter().find(|pull| pull.number == number)?;
        let state_name = if pull.merged {
            "MERGED"
        } else if pull.state == "open" {
            "OPEN"
        } else {
            "CLOSED"
        };
        return Some((
            200,
            json!({"data": {"repository": {"pullRequest": {
                "id": format!("PR_{number}"),
                "state": state_name,
                "headRefOid": pull.sha,
            }}}}),
        ));
    }
    if segments.len() < 4 || segments[0] != "repos" {
        return None;
    }
    let rest = &segments[3..];
    if method == "GET" && rest.len() == 1 && rest[0] == "pulls" {
        let wanted_state = query_param(query, "state").unwrap_or_else(|| "open".to_owned());
        let head = query_param(query, "head");
        let rows: Vec<Value> = state
            .pulls
            .iter()
            .filter(|pull| wanted_state == "all" || pull.state == wanted_state)
            .filter(|pull| match &head {
                Some(head) => head
                    .split_once(':')
                    .is_some_and(|(owner, branch)| owner == "acme" && branch == pull.branch),
                None => true,
            })
            .map(|pull| {
                json!({
                    "number": pull.number,
                    "html_url": pull.html_url,
                    "body": pull.body,
                    "labels": label_rows(&pull.labels),
                    "state": pull.state,
                    "title": "stub pull",
                    "head": {
                        "ref": pull.branch,
                        "label": format!("acme:{}", pull.branch),
                        "sha": pull.sha,
                    },
                    "base": {
                        "ref": pull.base,
                        "label": format!("acme:{}", pull.base),
                        "sha": "",
                    },
                })
            })
            .collect();
        return Some((200, Value::Array(rows)));
    }
    if method == "POST" && rest.len() == 1 && rest[0] == "pulls" {
        let head = body.get("head").and_then(Value::as_str)?.to_owned();
        let base = body.get("base").and_then(Value::as_str)?.to_owned();
        let body_text = body
            .get("body")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        state.next += 1;
        let number = state.next;
        let html_url = format!("https://github.example/acme/site/pull/{number}");
        let sha = state
            .heads
            .get(&head)
            .cloned()
            .unwrap_or_else(|| "head-sha".to_owned());
        state.open_pull_calls += 1;
        state.pulls.push(StubPull {
            number,
            html_url: html_url.clone(),
            body: body_text,
            branch: head,
            base,
            sha,
            state: "open".to_owned(),
            merged: false,
            labels: Vec::new(),
        });
        return Some((201, json!({"number": number, "html_url": html_url})));
    }
    if method == "GET" && rest.len() == 3 && rest[0] == "commits" && rest[2] == "check-runs" {
        let runs = state.checks.get(rest[1]).cloned().unwrap_or_default();
        return Some((200, json!({"total_count": runs.len(), "check_runs": runs})));
    }
    if method == "PUT" && rest.len() == 3 && rest[0] == "pulls" && rest[2] == "merge" {
        let number: u64 = rest[1].parse().ok()?;
        state.merge_bodies.push(body.clone());
        if state.refuse_merge {
            return Some((405, json!({"message": "Pull Request is not mergeable"})));
        }
        let pull = state.pulls.iter_mut().find(|pull| pull.number == number)?;
        if body["sha"] != json!(pull.sha) {
            return Some((409, json!({"message": "Head branch was modified"})));
        }
        pull.merged = true;
        pull.state = "closed".to_owned();
        return Some((200, json!({"sha": "merge-sha", "merged": true})));
    }
    if method == "GET" && rest.len() == 2 && rest[0] == "pulls" {
        let number: u64 = rest[1].parse().ok()?;
        let pull = state.pulls.iter().find(|pull| pull.number == number)?;
        return Some((
            200,
            json!({
                "number": pull.number,
                "body": pull.body,
                "state": pull.state,
                "merged": pull.merged,
                "merge_commit_sha": null,
                "mergeable": true,
                "body": pull.body,
                "labels": label_rows(&pull.labels),
                "html_url": pull.html_url,
                "head": {
                    "sha": pull.sha,
                    "ref": pull.branch,
                    "label": format!("acme:{}", pull.branch),
                },
                "base": {
                    "ref": pull.base,
                    "label": format!("acme:{}", pull.base),
                    "sha": "",
                },
            }),
        ));
    }
    None
}

// ── fixtures ──────────────────────────────────────────────────────────────────────────────

struct Fixture {
    pg: support::Pg,
    seeded: support::Seeded,
    stub: GhStub,
    running: support::Running,
}

async fn fixture() -> Fixture {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let stub = GhStub::start().await;
    let running =
        support::Running::start_with_config(support::config_with_github(&pg, &stub.base)).await;
    Fixture {
        pg,
        seeded,
        stub,
        running,
    }
}

async fn project(
    f: &Fixture,
    key: &str,
    programme_id: Option<Uuid>,
    tranche_id: Option<Uuid>,
) -> Uuid {
    let (status, body) = f
        .running
        .invoke(
            "projects.create",
            TOKEN,
            json!({
                "title": format!("Work package PRs {key}"),
                "key": key,
                "project_type_code": "delivery",
                "programme_id": programme_id,
                "tranche_id": tranche_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "projects.create {key}: {body}");
    Uuid::parse_str(output(&body)["id"].as_str().expect("project id")).expect("project uuid")
}

async fn link_repository(f: &Fixture, project_id: Uuid) {
    let mut tx = store::begin_scoped(&f.pg.owner, f.seeded.tenant)
        .await
        .expect("scoped tx");
    let secret = store::secret::create_secret_tx(
        &mut tx,
        f.seeded.tenant,
        "github.delivery",
        b"test-delivery-token",
        "tenant",
    )
    .await
    .expect("the delivery secret");
    let repo = store::repository::create_repository_tx(
        &mut tx,
        f.seeded.tenant,
        &store::repository::NewRepository {
            provider: "github".to_owned(),
            url: "https://github.com/acme/site".to_owned(),
            default_branch: "main".to_owned(),
            installation_ref: None,
            credential_secret_id: Some(secret.id),
        },
    )
    .await
    .expect("the repository row");
    store::repository::link_repository_tx(&mut tx, f.seeded.tenant, project_id, repo.id, "primary")
        .await
        .expect("link the repository");
    store::development::set_gate_set_tx(
        &mut tx,
        f.seeded.tenant,
        repo.id,
        &json!([]),
        &json!(["checks"]),
        false,
        None,
    )
    .await
    .expect("the repository gate set");
    tx.commit().await.expect("commit repository");
}

/// A card on the project's active lane: a `kind='work_package'` WBS node must name the card
/// that executes it (`wbs_node_work_package_card_required`, SPEC_V2 §5.1).
async fn create_card(running: &support::Running, project: Uuid) -> Uuid {
    let (status, view) = running
        .invoke(
            "projects.get",
            TOKEN,
            json!({"id": project}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "projects.get: {view}");
    let board = output(&view)["boards"][0]["id"]
        .as_str()
        .expect("the project board");
    let (status, board_view) = running
        .invoke("boards.get", TOKEN, json!({"id": board}), None, None, None)
        .await;
    assert_eq!(status, 200, "boards.get: {board_view}");
    let lane = output(&board_view)["lists"]
        .as_array()
        .expect("lists")
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .unwrap_or_else(|| panic!("no active lane in {board_view}"));
    let lane = lane["list"]["id"].as_str().expect("lane id");
    let (status, card) = running
        .invoke(
            "cards.create",
            TOKEN,
            json!({
                "board_id": board,
                "list_id": lane,
                "name": format!("WP card {}", Uuid::now_v7().simple()),
                "card_type_code": "feature",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "cards.create: {card}");
    Uuid::parse_str(output(&card)["id"].as_str().expect("card id")).expect("card uuid")
}

async fn insert_wbs(f: &Fixture, project_id: Uuid, kind: &str, title: &str) -> Uuid {
    let card = if kind == "work_package" {
        Some(create_card(&f.running, project_id).await)
    } else {
        None
    };
    sqlx::query_scalar(
        "INSERT INTO wbs_node (tenant_id, project_id, kind, title, meta, card_id)
         VALUES ($1, $2, $3, $4, '{}'::jsonb, $5) RETURNING id",
    )
    .bind(f.seeded.tenant_id)
    .bind(project_id)
    .bind(kind)
    .bind(title)
    .bind(card)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("insert the wbs node")
}

/// Two packages of one project whose ids share their first 8 characters.
async fn insert_twins(f: &Fixture, project_id: Uuid) -> [Uuid; 2] {
    let start = &Uuid::new_v4().to_string()[..8];
    let mut twins = [Uuid::nil(); 2];
    for (index, twin) in twins.iter_mut().enumerate() {
        let made = insert_wbs(f, project_id, "work_package", &format!("Twin {index}")).await;
        *twin = format!("{start}{}", &Uuid::new_v4().to_string()[8..])
            .parse()
            .expect("a package id");
        sqlx::query("UPDATE wbs_node SET id = $1 WHERE id = $2")
            .bind(*twin)
            .bind(made)
            .execute(&f.pg.super_pool)
            .await
            .expect("give the package its id");
    }
    twins
}

async fn set_wbs(f: &Fixture, id: Uuid, status: &str, meta: Value) {
    sqlx::query("UPDATE wbs_node SET status = $1, meta = $2 WHERE id = $3")
        .bind(status)
        .bind(meta)
        .bind(id)
        .execute(&f.pg.super_pool)
        .await
        .expect("update the wbs node");
}

/// A programme whose one active tranche is number 0: `(programme, tranche 0, tranche 1)`.
async fn programme_with_active_tranche(f: &Fixture) -> (Uuid, Uuid, Uuid) {
    let programme_id: Uuid =
        sqlx::query_scalar("INSERT INTO programme (tenant_id, name) VALUES ($1, $2) RETURNING id")
            .bind(f.seeded.tenant_id)
            .bind("WPACT programme")
            .fetch_one(&f.pg.super_pool)
            .await
            .expect("insert the programme");
    let mut tranches = Vec::new();
    for (number, state) in [(0_i32, "authorised"), (1, "retired")] {
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO programme_tranche (tenant_id, programme_id, number, name, state)
             VALUES ($1, $2, $3, $4, $5) RETURNING id",
        )
        .bind(f.seeded.tenant_id)
        .bind(programme_id)
        .bind(number)
        .bind(format!("Tranche {number}"))
        .bind(state)
        .fetch_one(&f.pg.super_pool)
        .await
        .expect("insert the tranche");
        tranches.push(id);
    }
    (programme_id, tranches[0], tranches[1])
}

/// Take the project's scope baseline as alice and approve it as the distinct reviewer.
async fn accept_scope_baseline(f: &Fixture, project_id: Uuid) {
    let reviewer = support::reviewer_id(&f.pg).await;
    let mut tx = store::begin_scoped(&f.pg.owner, f.seeded.tenant)
        .await
        .expect("scoped tx");
    let baseline = store::spine::take_baseline_tx(
        &mut tx,
        f.seeded.tenant,
        project_id,
        "scope",
        f.seeded.user_id,
        None,
    )
    .await
    .expect("take the scope baseline");
    let approved =
        store::spine::approve_baseline_tx(&mut tx, f.seeded.tenant, baseline.id, reviewer)
            .await
            .expect("approve the scope baseline");
    assert!(approved.is_some(), "the baseline row is approved");
    tx.commit().await.expect("commit the baseline");
}

fn branch_for(key: &str, id: Uuid, slug: &str) -> String {
    format!("wp/{key}-{}-{slug}", short_id(id))
}

/// The name a branch got before 2026-12-31, with the first 8 characters of the package id.
fn older_branch_for(key: &str, id: Uuid, slug: &str) -> String {
    format!("wp/{key}-{}-{slug}", &id.to_string()[..8])
}

fn pr_body(anchor: u64, tasks: &[u64]) -> String {
    let mut body = String::from(
        "## User story\n\nAs a delivery worker, I want the work package PR, so that it lands through the gate.\n\n\
         ## Acceptance criteria\n\nScenario: the work-package PR opens on its branch\n  Given a work package\n  When the PR opens\n  Then it targets project/<KEY>\n\n\
         ## Definition of ready\n\n| Criterion | Evidence |\n|---|---|\n| Independent | one work package |\n\n\
         ## Definition of done\n\n| Scenario | Evidence |\n|---|---|\n| WPACT.1 | test |\n\n\
         ## Programme\n\n| Field | Value |\n|---|---|\n| Package | #4312 |\n",
    );
    body.push_str(&format!("\nCloses #{anchor}\n"));
    for task in tasks {
        body.push_str(&format!("Closes #{task}\n"));
    }
    body
}

/// The Programme table that names a work package.
fn programme_row(wp: Uuid) -> String {
    format!("## Programme\n\n| Field | Value |\n|---|---|\n| Work package | `wp:{wp}` |\n")
}

fn open_input(wp: Uuid, branch: &str, base: &str, tasks: &[u64]) -> Value {
    json!({
        "work_package_id": wp,
        "branch": branch,
        "base": base,
        "anchor_issue": ANCHOR,
        "title": "C5: work-package PR actions",
        "body": format!("{}\n{}", pr_body(ANCHOR, tasks), programme_row(wp)),
        "task_issues": tasks,
    })
}

async fn open_pr(f: &Fixture, input: Value) -> u64 {
    let (status, body) = f
        .running
        .invoke("work_package.pr_open", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 200, "work_package.pr_open: {body}");
    output(&body)["pr_number"].as_u64().expect("pr number")
}

async fn request_and_approve(running: &support::Running, gate: &str, target: &str) -> Uuid {
    let (status, gate_body) = running
        .invoke(
            "approvals.request",
            TOKEN,
            json!({
                "gate": gate,
                "kind": "gate",
                "description": "Human gate for the work-package merge",
                "target": target,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "approvals.request {gate}: {gate_body}");
    let id = Uuid::parse_str(output(&gate_body)["id"].as_str().expect("the gate id"))
        .expect("approval uuid");
    let (status, decided) = running
        .invoke(
            "approvals.decide",
            REVIEWER,
            json!({"approval_id": id, "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "approvals.decide {gate}: {decided}");
    id
}

async fn self_approve_gate(f: &Fixture, gate: &str, target: &str) -> Uuid {
    let (status, gate_body) = f
        .running
        .invoke(
            "approvals.request",
            TOKEN,
            json!({
                "gate": gate,
                "kind": "gate",
                "description": "Self-approval fixture",
                "target": target,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "approvals.request self {gate}: {gate_body}");
    let id = Uuid::parse_str(output(&gate_body)["id"].as_str().expect("gate id")).expect("uuid");
    let mut tx = store::begin_scoped(&f.pg.runtime, f.seeded.tenant)
        .await
        .expect("scoped tx");
    sqlx::query("UPDATE approval SET status = 'approved' WHERE id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await
        .expect("mark self-approved");
    sqlx::query(
        "INSERT INTO approval_decision (tenant_id, approval_id, approver_id, decision, decided_by_kind)
         VALUES ($1, $2, $3, 'approve', 'human')",
    )
    .bind(f.seeded.tenant_id)
    .bind(id)
    .bind(f.seeded.user_id)
    .execute(&mut *tx)
    .await
    .expect("insert self decision");
    tx.commit().await.expect("commit self approval");
    id
}

// ── WPACT.1 ───────────────────────────────────────────────────────────────────────────────

/// @verify=WPACT.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn open_pr_opens_the_work_package_pr_and_adopts_a_repeat() {
    let f = fixture().await;
    let project_id = project(&f, "WPACT", None, None).await;
    link_repository(&f, project_id).await;
    let wp = insert_wbs(&f, project_id, "work_package", "C5 work-package PR actions").await;
    let branch = branch_for("WPACT", wp, "work-package-pr-actions");
    let base = "project/WPACT";
    let input = open_input(wp, &branch, base, &[TASK]);

    let (status, body) = f
        .running
        .invoke(
            "work_package.pr_open",
            TOKEN,
            input.clone(),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "work_package.pr_open: {body}");
    let out = output(&body);
    assert_eq!(out["adopted"], json!(false));
    assert_eq!(out["project_key"], json!("WPACT"));
    assert_eq!(out["work_package_id"], json!(wp.to_string()));
    assert_eq!(out["branch"], json!(branch));
    assert_eq!(out["base"], json!(base));
    let pr_number = out["pr_number"].as_u64().expect("pr number");
    assert_eq!(
        out["pr_url"],
        json!(format!("https://github.example/acme/site/pull/{pr_number}"))
    );
    {
        let state = f.stub.state.lock().expect("stub state");
        assert_eq!(state.open_pull_calls, 1);
        let pull = state
            .pulls
            .iter()
            .find(|pull| pull.number == pr_number)
            .expect("the opened pull");
        assert_eq!(pull.branch, branch);
        assert_eq!(pull.base, base);
        assert!(pull.body.contains(&format!("Closes #{ANCHOR}")));
        assert!(pull.body.contains(&format!("Closes #{TASK}")));
    }

    // A repeat on the same open branch adopts the PR, never a second one.
    let (status, again) = f
        .running
        .invoke("work_package.pr_open", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 200, "repeat work_package.pr_open: {again}");
    assert_eq!(output(&again)["adopted"], json!(true));
    assert_eq!(output(&again)["pr_number"], json!(pr_number));
    assert_eq!(f.stub.open_pull_calls(), 1);
}

// ── WPACT.2 ───────────────────────────────────────────────────────────────────────────────

/// @verify=WPACT.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn open_pr_refuses_wrong_base_branch_and_body() {
    let f = fixture().await;
    let project_id = project(&f, "BASE", None, None).await;
    link_repository(&f, project_id).await;
    let wp = insert_wbs(&f, project_id, "work_package", "Base refusal").await;
    let branch = branch_for("BASE", wp, "base-refusal");
    let base = "project/BASE";

    // Wrong base: a work-package PR never targets main.
    let (status, refused) = f
        .running
        .invoke(
            "work_package.pr_open",
            TOKEN,
            open_input(wp, &branch, "main", &[]),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "wrong base: {refused}");
    assert_eq!(refused["type"], json!("wrong_base"));

    // A branch that is not wp/<KEY>-<wp8>-<slug> for this work package.
    let wrong_branch = "wp/BASE-deadbeef-base-refusal";
    let (status, refused) = f
        .running
        .invoke(
            "work_package.pr_open",
            TOKEN,
            open_input(wp, wrong_branch, base, &[]),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "wrong branch: {refused}");
    assert_eq!(refused["type"], json!("branch_identity_mismatch"));

    // A body missing the delivery headings.
    let mut input = open_input(wp, &branch, base, &[]);
    input["body"] = json!(format!("Closes #{ANCHOR}\n"));
    let (status, refused) = f
        .running
        .invoke("work_package.pr_open", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 422, "body without headings: {refused}");
    assert_eq!(refused["type"], json!("body_contract_incomplete"));

    // A body with the headings but no `Closes #<anchor>`.
    let mut input = open_input(wp, &branch, base, &[]);
    input["body"] = json!(pr_body(ANCHOR, &[]).replace(&format!("Closes #{ANCHOR}"), ""));
    let (status, refused) = f
        .running
        .invoke("work_package.pr_open", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 422, "body without anchor: {refused}");
    assert_eq!(refused["type"], json!("anchor_not_closed"));

    // A task issue named but not closed by the body.
    let mut input = open_input(wp, &branch, base, &[]);
    input["task_issues"] = json!([TASK]);
    let (status, refused) = f
        .running
        .invoke("work_package.pr_open", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 422, "task not closed: {refused}");
    assert_eq!(refused["type"], json!("anchor_not_closed"));

    assert_eq!(f.stub.open_pull_calls(), 0, "no refusal opens a PR");
}

// ── WPID.6 ────────────────────────────────────────────────────────────────────────────────

/// @verify=WPID.6 — a PR is opened, adopted and counted as a second one by the full id its body
/// names, not by the characters its branch shares with other work packages.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn each_work_package_opens_its_own_pr() {
    let f = fixture().await;
    let project_id = project(&f, "SHARE", None, None).await;
    link_repository(&f, project_id).await;
    let wp = insert_wbs(&f, project_id, "work_package", "The second one").await;
    let made = insert_wbs(&f, project_id, "work_package", "The first one").await;
    let sibling = Uuid::parse_str(&format!(
        "{}{}",
        &Uuid::new_v4().to_string()[..28],
        &wp.to_string()[28..]
    ))
    .expect("an id with the same short id");
    sqlx::query("UPDATE wbs_node SET id = $2 WHERE id = $1")
        .bind(made)
        .bind(sibling)
        .execute(&f.pg.super_pool)
        .await
        .expect("give the sibling its id");
    let base = "project/SHARE";
    let branch = branch_for("SHARE", wp, "second");
    let refused = async |input: Value| {
        let (status, body) = f
            .running
            .invoke("work_package.pr_open", TOKEN, input, None, None, None)
            .await;
        assert!(status == 409 || status == 422, "{status}: {body}");
        body["type"].as_str().expect("a refusal code").to_owned()
    };

    let mut unnamed = open_input(wp, &branch, base, &[]);
    // A mention does not name it.
    unnamed["body"] = json!(format!(
        "{}\nThis builds on `wp:{wp}`.\n",
        pr_body(ANCHOR, &[])
    ));
    assert_eq!(refused(unnamed).await, "work_package_id_missing");

    // An open PR on a branch that may mean this work package, and that names none.
    let other = branch_for("SHARE", sibling, "first");
    f.stub.seed_pull(500, &other, base, "no id", "open");
    let input = || open_input(wp, &branch, base, &[]);
    assert_eq!(refused(input()).await, "open_pr_id_missing");

    // So is one on a branch without the id that lists this work package below some text.
    f.stub.set_pull_state(500, "closed");
    f.stub.seed_pull(
        503,
        "project/OTHER",
        "main",
        &format!("## Work packages\n\nDelivers:\n\n| Node |\n|---|\n| `{wp}` |\n"),
        "open",
    );
    assert_eq!(refused(input()).await, "open_pr_id_missing");
    f.stub.set_pull_state(503, "closed");

    // The sibling's own PR on the very same branch is not adopted.
    f.stub.set_pull_state(500, "closed");
    f.stub
        .seed_pull(501, &branch, base, &programme_row(sibling), "open");
    assert_eq!(refused(input()).await, "work_package_id_missing");
    assert_eq!(f.stub.open_pull_calls(), 0, "no refusal opens a PR");

    // Nor is it merged as this work package's, even behind an approved gate.
    let gate = request_and_approve(&f.running, GATE, &format!("wp:{wp}#501")).await;
    let (status, body) = f
        .running
        .invoke(
            "work_package.pr_merge",
            TOKEN,
            json!({
                "work_package_id": wp,
                "pr_number": 501,
                "head_sha": "head-sha",
                "approval_id": gate,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], json!("work_package_id_missing"), "{body}");
    assert_eq!(f.stub.merge_calls(), 0);

    // On its own branch it does not stand in the way.
    f.stub.set_pull_state(501, "closed");
    f.stub
        .seed_pull(502, &other, base, &programme_row(sibling), "open");
    open_pr(&f, input()).await;
}

// ── WPACT.3 ───────────────────────────────────────────────────────────────────────────────

/// @verify=WPACT.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn open_pr_refuses_duplicate_unknown_and_ungranted() {
    let f = fixture().await;
    let project_id = project(&f, "DUP", None, None).await;
    link_repository(&f, project_id).await;
    let wp = insert_wbs(&f, project_id, "work_package", "Duplicate refusal").await;
    let branch = branch_for("DUP", wp, "duplicate-refusal");
    let base = "project/DUP";

    // Unknown work package id.
    let unknown = Uuid::now_v7();
    let (status, refused) = f
        .running
        .invoke(
            "work_package.pr_open",
            TOKEN,
            open_input(unknown, &branch, base, &[]),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "unknown work package: {refused}");
    assert_eq!(refused["type"], json!("unknown_work_package"));

    // A WBS node that is not a work_package.
    let phase = insert_wbs(&f, project_id, "phase", "A phase").await;
    let phase_branch = branch_for("DUP", phase, "phase-node");
    let (status, refused) = f
        .running
        .invoke(
            "work_package.pr_open",
            TOKEN,
            open_input(phase, &phase_branch, base, &[]),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "not a work package: {refused}");
    assert_eq!(refused["type"], json!("not_work_package"));

    // A project with no linked repository.
    let bare = project(&f, "NOREPO", None, None).await;
    let bare_wp = insert_wbs(&f, bare, "work_package", "No repository").await;
    let bare_branch = branch_for("NOREPO", bare_wp, "no-repository");
    let (status, refused) = f
        .running
        .invoke(
            "work_package.pr_open",
            TOKEN,
            open_input(bare_wp, &bare_branch, "project/NOREPO", &[]),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "no repository: {refused}");
    assert_eq!(refused["type"], json!("publish_not_configured"));

    // A second PR naming the same work package (another branch) is a duplicate.
    f.stub.seed_pull(
        500,
        "wp/DUP-deadbeef-older",
        base,
        &programme_row(wp),
        "open",
    );
    let (status, refused) = f
        .running
        .invoke(
            "work_package.pr_open",
            TOKEN,
            open_input(wp, &branch, base, &[]),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "duplicate work-package PR: {refused}");
    assert_eq!(refused["type"], json!("duplicate_work_package_pr"));

    // A viewer holds no integrations:write: refused before the handler runs.
    let request = InvokeRequest {
        credential_alias: None,
        action: "work_package.pr_open".to_owned(),
        input: open_input(wp, &branch, base, &[]),
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: f.seeded.user_id,
        actor_kind: "user".to_owned(),
        role: Role::Viewer,
        policy: Default::default(),
        authority: Authority::Role,
        request_id: Some("rid-wpact-ungranted".to_owned()),
        trace_id: Some("trace-wpact".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    };
    let error = invoke(&f.pg.runtime, registry(), f.seeded.tenant, request)
        .await
        .expect_err("a viewer must not open a work-package PR");
    assert_eq!(error.status, 403, "{}", error.detail);
    assert_eq!(error.code, "action-forbidden");

    assert_eq!(f.stub.open_pull_calls(), 0, "no refusal opens a PR");
}

// ── WPACT.4 ───────────────────────────────────────────────────────────────────────────────

/// @verify=WPACT.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn open_pr_refuses_sequencing_tranche_and_baseline() {
    let f = fixture().await;
    let (programme_id, tranche_zero, tranche_one) = programme_with_active_tranche(&f).await;
    let project_id = project(&f, "SEQ", Some(programme_id), Some(tranche_one)).await;
    link_repository(&f, project_id).await;
    let wp = insert_wbs(&f, project_id, "work_package", "Sequenced work package").await;
    let branch = branch_for("SEQ", wp, "sequenced-work-package");
    let base = "project/SEQ";
    let input = open_input(wp, &branch, base, &[]);

    // (a) The project sits in tranche 1 while tranche 0 is the one active tranche.
    let (status, refused) = f
        .running
        .invoke(
            "work_package.pr_open",
            TOKEN,
            input.clone(),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "tranche sequencing: {refused}");
    assert_eq!(refused["type"], json!("sequencing_tranche"));

    // Move the project into the active tranche 0: the baseline is now missing.
    sqlx::query("UPDATE project SET tranche_id = $1 WHERE id = $2")
        .bind(tranche_zero)
        .bind(project_id)
        .execute(&f.pg.super_pool)
        .await
        .expect("move the project to tranche 0");
    let (status, refused) = f
        .running
        .invoke(
            "work_package.pr_open",
            TOKEN,
            input.clone(),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "baseline missing: {refused}");
    assert_eq!(refused["type"], json!("sequencing_baseline_missing"));

    // Take and approve the scope baseline (taken by alice, approved by the distinct reviewer).
    accept_scope_baseline(&f, project_id).await;

    // A work package created after the baseline is absent from it.
    let later = insert_wbs(&f, project_id, "work_package", "Added after the baseline").await;
    let later_branch = branch_for("SEQ", later, "added-later");
    let (status, refused) = f
        .running
        .invoke(
            "work_package.pr_open",
            TOKEN,
            open_input(later, &later_branch, base, &[]),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "baseline absent: {refused}");
    assert_eq!(refused["type"], json!("sequencing_baseline_absent"));

    // The work package in the active tranche and the accepted baseline opens.
    let pr_number = open_pr(&f, input).await;
    assert!(pr_number >= 101);
    assert_eq!(f.stub.open_pull_calls(), 1);
}

// ── WPACT.7 ───────────────────────────────────────────────────────────────────────────────

/// @verify=WPACT.7
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn open_pr_refuses_an_unaccepted_needs_prerequisite() {
    let f = fixture().await;
    let (programme_id, tranche_zero, _) = programme_with_active_tranche(&f).await;
    let project_id = project(&f, "NEEDS", Some(programme_id), Some(tranche_zero)).await;
    link_repository(&f, project_id).await;
    let prerequisite = insert_wbs(&f, project_id, "work_package", "Prerequisite").await;
    let informs = insert_wbs(&f, project_id, "work_package", "Only informs").await;
    let dependent = insert_wbs(&f, project_id, "work_package", "Depends on this one").await;
    let wp = insert_wbs(&f, project_id, "work_package", "Dependent work package").await;
    let mut tx = store::begin_scoped(&f.pg.owner, f.seeded.tenant)
        .await
        .expect("scoped tx");
    // Only `wp needs prerequisite` gates `wp`: an `informs` edge and an incoming `needs` do not.
    for (from, to, kind) in [(wp, prerequisite, "needs"), (dependent, wp, "needs")] {
        let mut edges = vec![(to, kind.to_owned())];
        if from == wp {
            edges.push((informs, "informs".to_owned()));
        }
        store::work_package_lineage::set_wbs_dependencies_tx(
            &mut tx,
            f.seeded.tenant,
            from,
            &edges,
        )
        .await
        .expect("set the dependency edges");
    }
    tx.commit().await.expect("commit the edges");
    accept_scope_baseline(&f, project_id).await;
    let branch = branch_for("NEEDS", wp, "dependent");
    let input = open_input(wp, &branch, "project/NEEDS", &[]);

    // Unmet, by both non-accepted statuses.
    for unmet in ["open", "cancelled"] {
        set_wbs(&f, prerequisite, unmet, json!({})).await;
        let (status, refused) = f
            .running
            .invoke(
                "work_package.pr_open",
                TOKEN,
                input.clone(),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 422, "prerequisite {unmet}: {refused}");
        assert_eq!(
            refused["type"],
            json!("sequencing_prerequisite_not_accepted")
        );
    }

    // A prerequisite named in the node's meta that no WBS node carries.
    set_wbs(&f, prerequisite, "accepted", json!({})).await;
    set_wbs(&f, wp, "open", json!({"needs": [Uuid::now_v7()]})).await;
    let (status, refused) = f
        .running
        .invoke(
            "work_package.pr_open",
            TOKEN,
            input.clone(),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "prerequisite absent: {refused}");
    assert_eq!(refused["type"], json!("sequencing_prerequisite_missing"));
    assert_eq!(f.stub.open_pull_calls(), 0, "no refusal opens a PR");

    // Met: the one `needs` prerequisite is accepted.
    set_wbs(&f, wp, "open", json!({})).await;
    open_pr(&f, input).await;
    assert_eq!(f.stub.open_pull_calls(), 1);
}

// ── DEPREAL.2 ─────────────────────────────────────────────────────────────────────────────

/// Package B uses a named result of package A. While A is not accepted, B cannot open its pull
/// request and the refusal names A and the result; once A is accepted, B opens.
///
/// @verify=DEPREAL.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_real_dependency_blocks_and_names_the_result() {
    const RESULT: &str = "the signed import file";
    let f = fixture().await;
    let (programme_id, tranche_zero, _) = programme_with_active_tranche(&f).await;
    let project_id = project(&f, "USES", Some(programme_id), Some(tranche_zero)).await;
    link_repository(&f, project_id).await;
    let a = insert_wbs(&f, project_id, "work_package", "Package A").await;
    let b = insert_wbs(&f, project_id, "work_package", "Package B").await;
    // The typed edge and the entry that names the result are one dependency, reported once.
    let mut tx = store::begin_scoped(&f.pg.owner, f.seeded.tenant)
        .await
        .expect("scoped tx");
    store::work_package_lineage::set_wbs_dependencies_tx(
        &mut tx,
        f.seeded.tenant,
        b,
        &[(a, "needs".to_owned())],
    )
    .await
    .expect("set the dependency edge");
    tx.commit().await.expect("commit the edge");
    set_wbs(
        &f,
        b,
        "open",
        json!({"needs": [{"to": a, "result": RESULT}]}),
    )
    .await;
    accept_scope_baseline(&f, project_id).await;
    let input = open_input(b, &branch_for("USES", b, "package-b"), "project/USES", &[]);

    let (status, refused) = f
        .running
        .invoke(
            "work_package.pr_open",
            TOKEN,
            input.clone(),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "A is not accepted: {refused}");
    assert_eq!(
        refused["type"],
        json!("sequencing_prerequisite_not_accepted")
    );
    let detail = refused["detail"].as_str().expect("a detail");
    assert!(detail.contains(&a.to_string()), "names A: {detail}");
    assert!(detail.contains("Package A"), "names A: {detail}");
    assert_eq!(
        detail.matches(RESULT).count(),
        1,
        "names the result once: {detail}"
    );
    assert_eq!(f.stub.open_pull_calls(), 0, "the refusal opens no PR");

    set_wbs(&f, a, "accepted", json!({})).await;
    open_pr(&f, input).await;
    assert_eq!(f.stub.open_pull_calls(), 1);
}

// ── WPACT.5 ───────────────────────────────────────────────────────────────────────────────

/// @verify=WPACT.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn merge_enqueues_the_pr_behind_an_approved_gate() {
    let f = fixture().await;
    let project_id = project(&f, "MERGE", None, None).await;
    link_repository(&f, project_id).await;
    let wp = insert_wbs(&f, project_id, "work_package", "Gated merge").await;
    let branch = branch_for("MERGE", wp, "gated-merge");
    let base = "project/MERGE";
    let pr_number = open_pr(&f, open_input(wp, &branch, base, &[])).await;
    let target = format!("wp:{wp}#{pr_number}");
    let gate = request_and_approve(&f.running, GATE, &target).await;

    let (status, body) = f
        .running
        .invoke(
            "work_package.pr_merge",
            TOKEN,
            json!({
                "work_package_id": wp,
                "pr_number": pr_number,
                "head_sha": "head-sha",
                "approval_id": gate,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "work_package.pr_merge: {body}");
    let out = output(&body);
    assert_eq!(out["work_package_id"], json!(wp.to_string()));
    assert_eq!(out["pr_number"], json!(pr_number));
    assert_eq!(out["merged"], json!(true));
    assert_eq!(out["merge_sha"], json!("merge-sha"));
    assert_eq!(out["state"], json!("MERGED"));
    assert_eq!(out["queued"], json!(false));
    assert_eq!(out["position"], json!(null));
    assert_eq!(out["approval_id"], json!(gate.to_string()));
    assert_eq!(out["merge_queue"], json!(false));
    assert_eq!(out["automatic"], json!(false));
    assert_eq!(f.stub.enqueue_calls(), 0, "no merge queue below main");
    assert_eq!(
        f.stub.state.lock().expect("stub state").merge_bodies,
        vec![json!({"merge_method": "squash", "sha": "head-sha"})]
    );

    // The same PR shape based on `main` enters the merge queue instead, and is not merged.
    f.stub.seed_pull(902, "tranche/0-spine", "main", "", "open");
    let github = GitHub::with_credential("test-delivery-token", &f.stub.base, None)
        .expect("the stub transport");
    let repo = RepoRef::parse_slug("acme/site").expect("the repository slug");
    let landed = land_pull(
        &github,
        &repo,
        902,
        "main",
        "head-sha",
        &["checks".to_owned()],
        GATE,
    )
    .await
    .expect("main takes the PR through its queue");
    assert_eq!(
        landed,
        Landed::Queued(MergeQueueEntry {
            position: Some(2),
            state: "QUEUED".to_owned(),
        })
    );
    assert_eq!(f.stub.enqueue_calls(), 1);
    assert_eq!(f.stub.merge_calls(), 1, "main is never merged directly");
}

// ── WPACT.8 ───────────────────────────────────────────────────────────────────────────────

/// @verify=WPACT.8
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn merge_requires_green_required_checks_at_the_head() {
    let f = fixture().await;
    let project_id = project(&f, "CHECKS", None, None).await;
    link_repository(&f, project_id).await;
    let wp = insert_wbs(&f, project_id, "work_package", "Checked merge").await;
    let branch = branch_for("CHECKS", wp, "checked-merge");
    let pr_number = open_pr(&f, open_input(wp, &branch, "project/CHECKS", &[])).await;
    let gate = request_and_approve(&f.running, GATE, &format!("wp:{wp}#{pr_number}")).await;
    let input = json!({
        "work_package_id": wp,
        "pr_number": pr_number,
        "head_sha": "head-sha",
        "approval_id": gate,
    });
    let green = check("completed", "success");
    let other = json!({"id": 2, "name": "lint", "status": "completed", "conclusion": "success"});
    for (case, checks, code) in [
        (
            "red",
            vec![("head-sha", vec![check("completed", "failure")])],
            "required_checks_red",
        ),
        (
            "pending",
            vec![("head-sha", vec![check("in_progress", "")])],
            "required_checks_pending",
        ),
        (
            "missing beside another green check",
            vec![("head-sha", vec![other])],
            "required_checks_missing",
        ),
        (
            "green on an older SHA only",
            vec![("old-sha", vec![green.clone()])],
            "required_checks_missing",
        ),
    ] {
        f.stub.set_checks(&checks);
        let (status, refused) = f
            .running
            .invoke(
                "work_package.pr_merge",
                TOKEN,
                input.clone(),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 409, "{case}: {refused}");
        assert_eq!(refused["type"], json!(code), "{case}");
    }

    // Green checks prove nothing when the repository declares none as required.
    f.stub.set_checks(&[("head-sha", vec![green])]);
    sqlx::query("DELETE FROM dev_gate_set WHERE tenant_id = $1")
        .bind(f.seeded.tenant_id)
        .execute(&f.pg.super_pool)
        .await
        .expect("drop the gate set");
    let (status, refused) = f
        .running
        .invoke("work_package.pr_merge", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 409, "no required checks: {refused}");
    assert_eq!(refused["type"], json!("required_checks_not_configured"));
    assert_eq!(f.stub.merge_calls(), 0, "no refusal merges");
    assert_eq!(f.stub.enqueue_calls(), 0, "no refusal enqueues");
}

// ── WPACT.6 ───────────────────────────────────────────────────────────────────────────────

/// @verify=WPACT.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn merge_refuses_no_gate_self_approval_and_moved_head() {
    let f = fixture().await;
    let project_id = project(&f, "GATE", None, None).await;
    link_repository(&f, project_id).await;
    let wp = insert_wbs(&f, project_id, "work_package", "Merge gate refusals").await;
    let branch = branch_for("GATE", wp, "merge-gate-refusals");
    let base = "project/GATE";
    let pr_number = open_pr(&f, open_input(wp, &branch, base, &[])).await;
    let target = format!("wp:{wp}#{pr_number}");
    let merge = |head: &str, approval: Option<Uuid>, number: u64| {
        let mut input = json!({
            "work_package_id": wp,
            "pr_number": number,
            "head_sha": head,
        });
        if let Some(id) = approval {
            input["approval_id"] = json!(id);
        }
        input
    };

    // No gate named.
    let (status, refused) = f
        .running
        .invoke(
            "work_package.pr_merge",
            TOKEN,
            merge("head-sha", None, pr_number),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 403, "no gate: {refused}");
    assert_eq!(refused["type"], json!("approval_required"));

    // A gate id that is not an approved gate for this target.
    let (status, refused) = f
        .running
        .invoke(
            "work_package.pr_merge",
            TOKEN,
            merge("head-sha", Some(Uuid::now_v7()), pr_number),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 403, "unknown gate: {refused}");
    assert_eq!(refused["type"], json!("approval_not_approved"));

    // A gate approved by its own requester.
    let self_gate = self_approve_gate(&f, GATE, &target).await;
    let (status, refused) = f
        .running
        .invoke(
            "work_package.pr_merge",
            TOKEN,
            merge("head-sha", Some(self_gate), pr_number),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "self-approved gate: {refused}");
    assert_eq!(refused["type"], json!("self_approved"));

    // A gate approved by the distinct reviewer.
    let gate = request_and_approve(&f.running, GATE, &target).await;

    // The PR head moved after the review.
    let (status, refused) = f
        .running
        .invoke(
            "work_package.pr_merge",
            TOKEN,
            merge("stale-sha", Some(gate), pr_number),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "moved head: {refused}");
    assert_eq!(refused["type"], json!("branch_head_mismatch"));

    // A PR on the same branch whose base is main, not project/<KEY>. The gate names its own
    // PR (`wp:<uuid>#<pr>`), so a gate is approved for target 900.
    let gate_900 = request_and_approve(&f.running, GATE, &format!("wp:{wp}#900")).await;
    f.stub
        .seed_pull(900, &branch, "main", &pr_body(ANCHOR, &[]), "open");
    let (status, refused) = f
        .running
        .invoke(
            "work_package.pr_merge",
            TOKEN,
            merge("head-sha", Some(gate_900), 900),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "wrong base: {refused}");
    assert_eq!(refused["type"], json!("wrong_base"));

    // A PR whose head branch is not this work package's branch.
    let gate_901 = request_and_approve(&f.running, GATE, &format!("wp:{wp}#901")).await;
    f.stub
        .seed_pull(901, "feature/other", base, &pr_body(ANCHOR, &[]), "open");
    let (status, refused) = f
        .running
        .invoke(
            "work_package.pr_merge",
            TOKEN,
            merge("head-sha", Some(gate_901), 901),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "wrong branch: {refused}");
    assert_eq!(refused["type"], json!("branch_identity_mismatch"));

    // A closed PR.
    f.stub.set_pull_state(pr_number, "closed");
    let (status, refused) = f
        .running
        .invoke(
            "work_package.pr_merge",
            TOKEN,
            merge("head-sha", Some(gate), pr_number),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "closed PR: {refused}");
    assert_eq!(refused["type"], json!("pr_not_open"));

    assert_eq!(
        f.stub.enqueue_calls(),
        0,
        "no refusal reaches the merge queue"
    );
    assert_eq!(f.stub.merge_calls(), 0, "no refusal merges");

    // An open, green PR GitHub itself refuses to merge.
    f.stub.set_pull_state(pr_number, "open");
    f.stub.state.lock().expect("stub state").refuse_merge = true;
    let (status, refused) = f
        .running
        .invoke(
            "work_package.pr_merge",
            TOKEN,
            merge("head-sha", Some(gate), pr_number),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "merge refused: {refused}");
    assert_eq!(refused["type"], json!("merge_refused"));
    assert_eq!(f.stub.merge_calls(), 1);
    assert_eq!(f.stub.enqueue_calls(), 0, "no merge queue below main");
}

// ── WPACT.9 ───────────────────────────────────────────────────────────────────────────────

/// @verify=WPACT.9
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn packages_that_share_their_first_8_characters_stay_apart() {
    let f = fixture().await;
    let project_id = project(&f, "TWIN", None, None).await;
    link_repository(&f, project_id).await;
    let base = "project/TWIN";
    let [first, second] = insert_twins(&f, project_id).await;
    let older = older_branch_for("TWIN", first, "shared");
    assert_eq!(older, older_branch_for("TWIN", second, "shared"));
    let open = |wp: Uuid, branch: &str| open_input(wp, branch, base, &[]);
    let refused = async |action: &str, input: Value, status: u16, code: &str| {
        let (got, body) = f
            .running
            .invoke(action, TOKEN, input, None, None, None)
            .await;
        assert_eq!((got, &body["type"]), (status, &json!(code)), "{body}");
    };

    // An open PR of the first package, on a branch with the older name, names it in full.
    f.stub
        .seed_pull(700, &older, base, &programme_row(first), "open");

    // It does not block the second package, because the full id names the first.
    let new_name = branch_for("TWIN", second, "own");
    let number = open_pr(&f, open(second, &new_name)).await;
    assert_ne!(number, 700);
    assert_eq!(f.stub.open_pull_calls(), 1);

    // It does block a second PR of the first package.
    refused(
        "work_package.pr_open",
        open(first, &branch_for("TWIN", first, "again")),
        409,
        "duplicate_work_package_pr",
    )
    .await;

    // The older branch is still the first package's, and the second cannot adopt its PR.
    assert_eq!(open_pr(&f, open(first, &older)).await, 700);
    refused(
        "work_package.pr_open",
        open(second, &older),
        422,
        "work_package_id_missing",
    )
    .await;

    // A body without the full id opens nothing: the next session could not recognise the PR.
    let mut unnamed = open(second, &branch_for("TWIN", second, "unnamed"));
    unnamed["body"] = json!(pr_body(ANCHOR, &[]));
    refused(
        "work_package.pr_open",
        unnamed,
        422,
        "work_package_id_missing",
    )
    .await;
    assert_eq!(f.stub.open_pull_calls(), 1);

    // The merge: the older name counts for the package that its body names in full, and only it.
    f.stub
        .seed_pull(701, &older, base, &programme_row(first), "open");
    let merge = async |wp: Uuid| {
        let gate = request_and_approve(&f.running, GATE, &format!("wp:{wp}#701")).await;
        json!({"work_package_id": wp, "pr_number": 701, "head_sha": "head-sha", "approval_id": gate})
    };
    refused(GATE, merge(second).await, 422, "branch_identity_mismatch").await;
    assert_eq!(f.stub.merge_calls(), 0);
    let of_first = merge(first).await;
    let (status, body) = f
        .running
        .invoke(GATE, TOKEN, of_first, None, None, None)
        .await;
    assert_eq!(status, 200, "the named package merges: {body}");
    assert_eq!(f.stub.merge_calls(), 1);
}

// ── WPACT.10 ──────────────────────────────────────────────────────────────────────────────

/// @verify=WPACT.10
#[test]
fn the_short_id_is_the_one_the_scripts_use() {
    let shared: Value = serde_json::from_str(include_str!(
        "../../../scripts/ci/tests/fixtures/package-short-id.json"
    ))
    .expect("the shared examples");
    let examples = shared["short_ids"].as_object().expect("the examples");
    assert!(!examples.is_empty());
    for (id, short) in examples {
        let id: Uuid = id.parse().expect("a package id");
        assert_eq!(json!(short_id(id)), *short, "{id}");
    }
}
