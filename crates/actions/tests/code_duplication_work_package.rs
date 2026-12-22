//! conveyor#3050/#3061 — the code-duplication work package is real end to end.
//!
//! `code_duplication_analysis.DOING` submits a reviewed `input.analyze` duplication profile
//! (kind analyze, git source at the card's ref, families [duplication], scope from
//! card.meta.scope, mode exhaustive, granularity both, report artifact, engine-default near
//! threshold and no fixed gate threshold), parks a `wait` step polling `coding_jobs.get` until
//! the terminal document, submits the deterministic `redundancy` job (same source, scope mapped
//! into input.intelligence, timeout 3600 and its own idempotency key) and waits for it, has the
//! report-only agent write the evidence report from both terminal summaries, calls
//! `documents.store_artifact` to fetch the complete report bytes, verify sha256 against the
//! terminal manifest and store the unchanged JSON as an application/json document outside agent
//! context, and composes the evidence document with the verified provenance, discovery, quality
//! and redundancy meta and no caller-supplied `gate` key.
//!
//! The coding, inference and laya URLs are process-global, so every test in this binary takes
//! the same serial lock.

#![recursion_limit = "512"]

mod support;

use std::collections::{BTreeSet, VecDeque};
use std::path::Path;
use std::sync::{Arc, Mutex};

use base64::Engine as _;
use serde_json::{Value, json};
use tokio::sync::Mutex as AsyncMutex;
use uuid::Uuid;

const TOKEN: &str = "dev:alice";
const CARD_TYPE: &str = "code_duplication_analysis";
const PROCESS_KEY: &str = "code_duplication_analysis.DOING";
const REPO_URL: &str = "https://github.com/nonagenticai/template-rust-service";
const SOURCE_COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";
const JOB_ID: &str = "job-dup-1";
const REDUNDANCY_JOB_ID: &str = "job-dup-redundancy-1";
const REDUNDANCY_DIGEST: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const REPORT: &str = "Code duplication analysis job job-dup-1 (analyze) succeeded on source commit \
0123456789abcdef0123456789abcdef01234567. Engine identity as reported by the terminal result: \
coding-duplication 6.0.0 (contract coding.duplication/6; a future contract/version reported by \
the job is accepted and recorded), mode exhaustive, discovery complete, delivery complete, not \
truncated. One actionable exact cross-file production cluster (src/lib.rs lines 1-12); \
same-file overlap excluded from actionable totals; coverage complete.";

static SERIAL: AsyncMutex<()> = AsyncMutex::const_new(());

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

async fn fixture() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
}

/// The shipped capability vocabulary the catalogue's agents hang off.
async fn seed_capabilities(pg: &support::Pg, seeded: &support::Seeded) {
    let export = conveyor_store::seed::capability_export().expect("the capability seed parses");
    for capability in export.capabilities {
        sqlx::query(
            "INSERT INTO capability (tenant_id, code, label, status)
             VALUES ($1, $2, $2, 'active')
             ON CONFLICT (tenant_id, code) DO NOTHING",
        )
        .bind(seeded.tenant_id)
        .bind(&capability.code)
        .execute(&pg.super_pool)
        .await
        .expect("seed a capability");
    }
}

/// A project type whose matrix lets a code-duplication card move active -> waiting.
async fn seed_duplication_project_type(pg: &support::Pg, seeded: &support::Seeded) {
    let matrix = json!({
        CARD_TYPE: {
            "intake": ["active"],
            "active": ["waiting", "done", "archive"],
            "waiting": ["done", "archive"],
            "done": ["archive"]
        }
    });
    sqlx::query(
        "INSERT INTO catalogue_entry (tenant_id, kind, code, label, meta, sort)
         VALUES ($1, 'project_type', 'code_duplication_delivery', 'Code duplication delivery', $2, 0)
         ON CONFLICT (tenant_id, kind, code) DO UPDATE SET meta = excluded.meta",
    )
    .bind(seeded.tenant_id)
    .bind(json!({ "matrix": matrix }))
    .execute(&pg.super_pool)
    .await
    .expect("seed the code-duplication project type");
}

/// The catalogue vocabulary, the code_duplication_analysis type file and a project type matrix.
async fn seed_duplication_catalogue(pg: &support::Pg, seeded: &support::Seeded) {
    conveyor_store::seed::seed_catalogue(&pg.owner, Some("dev-a"))
        .await
        .expect("the catalogue vocabulary");
    seed_capabilities(pg, seeded).await;
    seed_duplication_project_type(pg, seeded).await;
    conveyor_store::process_seed::apply_type(&pg.runtime, seeded.tenant, CARD_TYPE)
        .await
        .expect("the code_duplication_analysis type file applies");
}

/// Seal the tenant's `laya.token` so `laya.judge` is configured.
async fn seal_laya_token(pg: &support::Pg, seeded: &support::Seeded) {
    let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scoped tx");
    conveyor_store::secret::create_secret_tx(
        &mut tx,
        seeded.tenant,
        "laya.token",
        b"test-laya-token",
        "tenant",
    )
    .await
    .expect("seal the laya token");
    tx.commit().await.expect("commit the laya token");
}

struct Stub {
    base: String,
    task: tokio::task::JoinHandle<()>,
}

impl Drop for Stub {
    fn drop(&mut self) {
        self.task.abort();
    }
}

async fn serve(app: axum::Router) -> Stub {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    let task = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    Stub { base, task }
}

/// A stand-in for the coding service: POST /api/jobs records the create body once and returns
/// the configured job; POST /api/jobs/status walks the configured status sequence; POST
/// /api/jobs/artifacts records the artifact fetch and returns the configured report or refusal.
struct CodingStub {
    stub: Stub,
    creates: Arc<Mutex<Vec<Value>>>,
    polls: Arc<Mutex<Vec<Value>>>,
    artifacts: Arc<Mutex<Vec<Value>>>,
}

impl CodingStub {
    async fn start(
        job_id: &str,
        kind: &str,
        replies: Vec<Value>,
        artifact_status: u16,
        artifact_body: Value,
    ) -> CodingStub {
        let creates: Arc<Mutex<Vec<Value>>> = Arc::new(Mutex::new(Vec::new()));
        let polls: Arc<Mutex<Vec<Value>>> = Arc::new(Mutex::new(Vec::new()));
        let artifacts: Arc<Mutex<Vec<Value>>> = Arc::new(Mutex::new(Vec::new()));
        let queue: Arc<Mutex<VecDeque<Value>>> =
            Arc::new(Mutex::new(replies.into_iter().collect()));
        let last: Arc<Mutex<Value>> = Arc::new(Mutex::new(Value::Null));
        let redundancy_queue: Arc<Mutex<VecDeque<Value>>> =
            Arc::new(Mutex::new(vec![redundancy_terminal_success()].into()));
        let redundancy_last: Arc<Mutex<Value>> = Arc::new(Mutex::new(Value::Null));
        let analyze_reply = json!({
            "id": job_id,
            "kind": kind,
            "status": "queued",
        });
        let redundancy_reply = json!({
            "id": REDUNDANCY_JOB_ID,
            "kind": "redundancy",
            "status": "queued",
        });
        let artifact_code =
            axum::http::StatusCode::from_u16(artifact_status).expect("a valid artifact status");
        let app = axum::Router::new()
            .route(
                "/api/jobs",
                axum::routing::post({
                    let creates = Arc::clone(&creates);
                    let analyze_reply = analyze_reply.clone();
                    let redundancy_reply = redundancy_reply.clone();
                    move |axum::Json(body): axum::Json<Value>| {
                        let creates = Arc::clone(&creates);
                        let analyze_reply = analyze_reply.clone();
                        let redundancy_reply = redundancy_reply.clone();
                        async move {
                            let is_redundancy =
                                body.get("kind").and_then(Value::as_str) == Some("redundancy");
                            creates.lock().expect("creates").push(body);
                            axum::Json(if is_redundancy {
                                redundancy_reply
                            } else {
                                analyze_reply
                            })
                        }
                    }
                }),
            )
            .route(
                "/api/jobs/status",
                axum::routing::post({
                    let polls = Arc::clone(&polls);
                    let queue = Arc::clone(&queue);
                    let last = Arc::clone(&last);
                    let redundancy_queue = Arc::clone(&redundancy_queue);
                    let redundancy_last = Arc::clone(&redundancy_last);
                    move |axum::Json(body): axum::Json<Value>| {
                        let polls = Arc::clone(&polls);
                        let queue = Arc::clone(&queue);
                        let last = Arc::clone(&last);
                        let redundancy_queue = Arc::clone(&redundancy_queue);
                        let redundancy_last = Arc::clone(&redundancy_last);
                        async move {
                            let is_redundancy =
                                body.get("id").and_then(Value::as_str) == Some(REDUNDANCY_JOB_ID);
                            polls.lock().expect("polls").push(body);
                            let next = if is_redundancy {
                                let next = redundancy_queue
                                    .lock()
                                    .expect("redundancy queue")
                                    .pop_front()
                                    .unwrap_or_else(|| {
                                        redundancy_last.lock().expect("redundancy last").clone()
                                    });
                                *redundancy_last.lock().expect("redundancy last") = next.clone();
                                next
                            } else {
                                let next = queue
                                    .lock()
                                    .expect("queue")
                                    .pop_front()
                                    .unwrap_or_else(|| last.lock().expect("last").clone());
                                *last.lock().expect("last") = next.clone();
                                next
                            };
                            axum::Json(next)
                        }
                    }
                }),
            )
            .route(
                "/api/jobs/artifacts",
                axum::routing::post({
                    let artifacts = Arc::clone(&artifacts);
                    let reply = artifact_body.clone();
                    move |axum::Json(body): axum::Json<Value>| {
                        let artifacts = Arc::clone(&artifacts);
                        let reply = reply.clone();
                        async move {
                            artifacts.lock().expect("artifacts").push(body);
                            (artifact_code, axum::Json(reply))
                        }
                    }
                }),
            )
            .fallback(|| async {
                (
                    axum::http::StatusCode::NOT_FOUND,
                    axum::Json(json!({"error": "undeclared coding stub path"})),
                )
            });
        CodingStub {
            stub: serve(app).await,
            creates,
            polls,
            artifacts,
        }
    }

    fn base(&self) -> &str {
        &self.stub.base
    }

    fn creates(&self) -> Vec<Value> {
        self.creates.lock().expect("creates").clone()
    }

    fn polls(&self) -> Vec<Value> {
        self.polls.lock().expect("polls").clone()
    }

    fn artifact_requests(&self) -> Vec<Value> {
        self.artifacts.lock().expect("artifacts").clone()
    }
}

async fn inference_stub(report: &str) -> (Stub, Arc<Mutex<Vec<Value>>>) {
    let content = report.to_owned();
    let seen: Arc<Mutex<Vec<Value>>> = Arc::new(Mutex::new(Vec::new()));
    let capture = Arc::clone(&seen);
    let stub = serve(axum::Router::new().route(
        "/api/chat/completions",
        axum::routing::post(move |axum::Json(body): axum::Json<Value>| {
            let content = content.clone();
            let capture = Arc::clone(&capture);
            async move {
                capture.lock().expect("inference requests").push(body);
                axum::Json(json!({
                    "id": "chatcmpl-code-duplication",
                    "choices": [{
                        "index": 0,
                        "message": {"role": "assistant", "content": content},
                        "finish_reason": "stop"
                    }],
                    "usage": {"total_tokens": 42}
                }))
            }
        }),
    ))
    .await;
    (stub, seen)
}

async fn laya_stub() -> (Stub, Arc<Mutex<Vec<Value>>>) {
    let seen: Arc<Mutex<Vec<Value>>> = Arc::new(Mutex::new(Vec::new()));
    let capture = Arc::clone(&seen);
    let stub = serve(axum::Router::new().fallback(axum::routing::post(
        move |axum::Json(body): axum::Json<Value>| {
            let capture = Arc::clone(&capture);
            async move {
                capture.lock().expect("laya requests").push(body);
                axum::Json(json!({
                    "answers": {"accept": {"score": 0.9, "reason": "meets the criteria"}}
                }))
            }
        },
    )))
    .await;
    (stub, seen)
}

/// A project, board and active lane for a code-duplication card.
async fn project_board_active(running: &support::Running) -> (String, String, String) {
    let (status, created) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({
                "title": format!("Code duplication {}", Uuid::now_v7().simple()),
                "project_type_code": "code_duplication_delivery"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project = text(output(&created), "id");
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
    assert_eq!(status, 200, "{view}");
    let board = text(&output(&view)["boards"][0], "id");
    let (status, board_view) = running
        .invoke("boards.get", TOKEN, json!({"id": board}), None, None, None)
        .await;
    assert_eq!(status, 200, "{board_view}");
    let active = output(&board_view)["lists"]
        .as_array()
        .expect("lists")
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .unwrap_or_else(|| panic!("no active lane in {board_view}"));
    (project, board, text(&active["list"], "id"))
}

async fn create_duplication_card(
    running: &support::Running,
    board: &str,
    lane: &str,
    meta: Value,
) -> String {
    let (status, created) = running
        .invoke(
            "cards.create",
            TOKEN,
            json!({
                "board_id": board,
                "list_id": lane,
                "name": format!("Code duplication card {}", Uuid::now_v7().simple()),
                "description": "Analyse app for duplication clusters",
                "card_type_code": CARD_TYPE,
                "meta": meta,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    text(output(&created), "id")
}

fn duplication_scope() -> Value {
    json!({
        "path_prefix": "app",
        "include": ["**/*.py"],
        "exclude": ["dist/**"],
        "languages": ["python"]
    })
}

fn git_source(git_ref: &str) -> Value {
    json!({"kind": "git", "url": REPO_URL, "ref": git_ref})
}

fn duplication_meta() -> Value {
    json!({
        "source": git_source(SOURCE_COMMIT),
        "scope": duplication_scope(),
    })
}

fn branch_meta() -> Value {
    json!({
        "source": git_source("release/not-a-sha"),
        "scope": duplication_scope(),
    })
}

fn hex_sha256(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest.iter() {
        use std::fmt::Write as _;
        let _ = write!(out, "{byte:02x}");
    }
    out
}

fn complete_discovery() -> Value {
    json!({
        "complete": true,
        "budget_exhausted": false,
        "cursor": null,
        "enumeration": {
            "complete": true, "units_total": 7, "units_eligible": 7,
            "units_represented": 7, "units_unrepresentable": 0
        },
        "representation": {
            "complete": true, "units_with_complete_shingles": 7, "shingles_total": 70
        },
        "candidates": {"complete": true, "candidate_pairs": 3},
        "verification": {"complete": true, "pairs_verified": 3, "pairs_remaining": 0},
        "clustering": {"complete": true, "clusters_derived": 2}
    })
}

fn complete_delivery() -> Value {
    json!({
        "clusters_retained": 2,
        "clusters_omitted": 0,
        "items_returned": 1,
        "items_omitted": 1,
        "complete": true
    })
}

/// The `/6` duplication report artifact payload the coding service returns from
/// `POST /api/jobs/artifacts`.
fn artifact_report(gate: Value) -> Value {
    json!({
        "format": "coding.duplication/6",
        "engine": {
            "name": "coding-duplication",
            "version": "6.0.0",
            "contract": "coding.duplication/6"
        },
        "mode": "exhaustive",
        "discovery": complete_discovery(),
        "delivery": complete_delivery(),
        "complete": true,
        "truncated": false,
        "files": 2,
        "loc": 100,
        "clusters_total": 2,
        "clusters_retained": 2,
        "clusters_omitted": 0,
        "duplicated_lines": 12,
        "ratio_bp": 1200,
        "removable_lines": 6,
        "removable_ratio_bp": 600,
        "exact_normalized_duplicated_lines": 8,
        "exact_normalized_ratio_bp": 800,
        "files_with_duplicates": 2,
        "units": {
            "cap": 1000,
            "collected": 5,
            "block_cap": 1000,
            "block_collected": 2,
            "files_parsed": 2,
            "files_unit_skipped": 0,
            "loc_parsed": 100,
            "loc_unit_skipped": 0,
            "seeds_total": 7,
            "seeds_unattempted": 0,
            "per_file": []
        },
        "sampling": {
            "exhaustive": true,
            "seeds_total": 7,
            "seeds_attempted": 7,
            "seeds_unattempted": 0
        },
        "by_kind": [
            {"kind": "exact", "clusters": 1, "locations": 2, "files": 2, "duplicated_lines": 8, "removable_lines": 4, "ratio_bp": 800},
            {"kind": "normalized", "clusters": 0, "locations": 0, "files": 0, "duplicated_lines": 0, "removable_lines": 0, "ratio_bp": 0},
            {"kind": "near", "clusters": 1, "locations": 2, "files": 2, "duplicated_lines": 4, "removable_lines": 2, "ratio_bp": 400}
        ],
        "by_kind_detail": [
            {"kind": "exact", "granularity": "symbol", "role": "production", "clusters": 1, "locations": 2, "files": 2, "duplicated_lines": 8, "removable_lines": 4, "ratio_bp": 800}
        ],
        "truncation_reasons": [],
        "truncation_details": [],
        "coverage": {
            "files_walked": 2,
            "files_eligible": 2,
            "files_outside_scope": 0,
            "files_analyzed": 2,
            "files_skipped": {
                "excluded_scope": 0,
                "excluded_config": 0,
                "excluded_default": 0,
                "unsupported_language": 0,
                "too_large": 0,
                "unreadable": 0,
                "cap": 0
            },
            "unsupported_extensions": [],
            "complete": true
        },
        "scope": {
            "requested": {"path_prefix": "app", "include": ["**/*.py"], "exclude": ["dist/**"], "languages": ["python"]},
            "effective": {"path_prefix": "app", "include": ["**/*.py"], "exclude": ["dist/**"], "languages": ["python"]}
        },
        "exclusions": [],
        "config": {"path": ".jscpd.json", "present": false, "keys": []},
        "options": {
            "min_tokens": 10,
            "min_lines": 1,
            "min_similarity_bp": 6500,
            "granularity": "both",
            "block_min_tokens": 30,
            "block_min_lines": 3,
            "kinds": ["exact", "normalized", "near"],
            "use_default_excludes": true,
            "near_metric": "token_sequence_shingle_jaccard_v2",
            "min_similarity_bp_lowered": false,
            "sources": {"granularity": "request", "kinds": "request", "min_similarity_bp": "default"}
        },
        "gate": gate,
        "clusters": [
            {
                "cluster_id": "inline-cluster",
                "kind": "exact",
                "language": "Python",
                "tokens": 60,
                "lines": 10,
                "similarity": 10000,
                "similarity_metric": "content_identity",
                "granularity": "symbol",
                "same_file": false,
                "overlap_lines": 0,
                "min_pairwise_similarity_bp": 10000,
                "actionable": true,
                "locations_total": 2,
                "locations_omitted": 0,
                "locations": [
                    {"path": "app/lib.py", "start_line": 1, "end_line": 12, "symbol": "parse", "role": "production"},
                    {"path": "app/other.py", "start_line": 4, "end_line": 15, "symbol": "parse_again", "role": "production"}
                ]
            },
            {
                "cluster_id": "artifact-only-cluster",
                "kind": "near",
                "language": "Python",
                "tokens": 40,
                "lines": 8,
                "similarity": 7200,
                "similarity_metric": "token_sequence_shingle_jaccard_v2",
                "granularity": "block",
                "same_file": true,
                "overlap_lines": 3,
                "min_pairwise_similarity_bp": 7200,
                "actionable": false,
                "locations_total": 2,
                "locations_omitted": 0,
                "locations": [
                    {"path": "app/artifact_only_path.py", "start_line": 1, "end_line": 8, "symbol": null, "role": "production"},
                    {"path": "app/artifact_only_path.py", "start_line": 6, "end_line": 13, "symbol": null, "role": "production"}
                ]
            }
        ]
    })
}

/// A succeeded `/5` analyze job document as `coding_jobs.get` returns it.
fn terminal_success(resolved_commit: Value, commit_provenance: &str) -> Value {
    json!({
        "id": JOB_ID,
        "kind": "analyze",
        "status": "succeeded",
        "result": {
            "status": "succeeded",
            "summary": "1 of 1 analysis families ran",
            "provenance": {
                "engines": [{
                    "family": "duplication",
                    "name": "coding-duplication",
                    "version": "6.0.0",
                    "contract": "coding.duplication/6",
                    "family_version": "coding-duplication 6.0.0"
                }],
                "resolved_commit": resolved_commit,
                "commit_provenance": commit_provenance
            },
            "analysis": [{
                "ecosystem": "python",
                "families": [{
                    "family": "duplication",
                    "status": "ran",
                    "duplication": {
                        "engine": {"name": "coding-duplication", "version": "6.0.0", "contract": "coding.duplication/6"},
                        "mode": "exhaustive",
                        "discovery": complete_discovery(),
                        "delivery": complete_delivery(),
                        "clusters": 2,
                        "clusters_retained": 2,
                        "complete": true,
                        "truncated": false,
                        "duplicated_lines": 12,
                        "removable_lines": 6,
                        "ratio_bp": 1200,
                        "exact_normalized_duplicated_lines": 8,
                        "exact_normalized_ratio_bp": 800,
                        "by_kind_detail": [
                            {"kind": "exact", "granularity": "symbol", "role": "production", "clusters": 1, "locations": 2, "files": 2, "duplicated_lines": 8, "removable_lines": 4, "ratio_bp": 800}
                        ],
                        "truncation_reasons": [],
                        "truncation_details": [],
                        "by_kind": [
                            {"kind": "exact", "clusters": 1, "locations": 2, "files": 2, "duplicated_lines": 8, "removable_lines": 4, "ratio_bp": 800},
                            {"kind": "normalized", "clusters": 0, "locations": 0, "files": 0, "duplicated_lines": 0, "removable_lines": 0, "ratio_bp": 0},
                            {"kind": "near", "clusters": 1, "locations": 2, "files": 2, "duplicated_lines": 4, "removable_lines": 2, "ratio_bp": 400}
                        ],
                        "options": {"granularity": "both", "min_similarity_bp": 6500, "min_similarity_bp_lowered": false, "kinds": ["exact", "normalized", "near"]},
                        "coverage": {"files_walked": 2, "files_eligible": 2, "files_outside_scope": 0, "files_analyzed": 2, "complete": true},
                        "sampling": {"exhaustive": true, "seeds_total": 7, "seeds_attempted": 7, "seeds_unattempted": 0},
                        "items": [{
                            "cluster_id": "inline-cluster",
                            "kind": "exact",
                            "language": "Python",
                            "granularity": "symbol",
                            "same_file": false,
                            "overlap_lines": 0,
                            "actionable": true,
                            "locations": [
                                {"path": "app/lib.py", "start_line": 1, "end_line": 12, "symbol": "parse", "role": "production"}
                            ]
                        }],
                        "artifact": {
                            "format": "coding.duplication/6",
                            "encoding": "gzip+json",
                            "sha256": "0000000000000000000000000000000000000000000000000000000000000000",
                            "compressed_bytes": 512,
                            "uncompressed_bytes": 1400,
                            "clusters": 2,
                            "locations": 4,
                            "engine": {"name": "coding-duplication", "version": "6.0.0", "contract": "coding.duplication/6"},
                            "complete": true
                        }
                    },
                    "duration_ms": 42
                }]
            }]
        }
    })
}

/// A succeeded `redundancy` job document (`coding.redundancy/1`) as `coding_jobs.get` returns it.
fn redundancy_terminal_success() -> Value {
    json!({
        "id": REDUNDANCY_JOB_ID,
        "kind": "redundancy",
        "status": "succeeded",
        "result": {
            "status": "succeeded",
            "schema": "coding.redundancy/1",
            "digest": REDUNDANCY_DIGEST,
            "scope": duplication_scope(),
            "symbols_considered": 42,
            "candidates": [{
                "id": "redundancy-structural-1",
                "kind": "structural",
                "left": {"path": "src/left.py", "symbol": "parse", "lines": [1, 12]},
                "right": {"path": "src/right.py", "symbol": "parse_again", "lines": [4, 15]},
                "shared_features": 5,
                "similarity_bp": 8000,
                "evidence": {"calls": ["parse"], "imports": []},
                "reason": "shared structural signature features"
            }],
            "truncated": false,
            "limits": {
                "max_symbols": 500,
                "max_components": 500,
                "max_scenarios": 500,
                "max_pair_comparisons": 125000,
                "max_candidates_per_kind": 100,
                "max_candidates": 300,
                "min_shared_features": 3,
                "min_containment_bp": 6000,
                "component_min_shared_features": 2,
                "component_min_containment_bp": 6000,
                "scenario_shingle_tokens": 2,
                "scenario_min_shared_features": 2,
                "scenario_min_containment_bp": 6000
            }
        }
    })
}

fn job_sequence_completed() -> Vec<Value> {
    vec![
        json!({"id": JOB_ID, "kind": "analyze", "status": "queued"}),
        json!({"id": JOB_ID, "kind": "analyze", "status": "running"}),
        terminal_success(json!(SOURCE_COMMIT), "job_result"),
    ]
}

fn job_sequence_direct() -> Vec<Value> {
    vec![terminal_success(json!(SOURCE_COMMIT), "job_result")]
}

fn gate_verdict() -> Value {
    json!({
        "metric": "exact-normalized-duplicated-lines/v1",
        "basis": "duplicated-lines-union/v1 over exact+normalized clusters",
        "kinds": ["exact", "normalized", "near"],
        "threshold_bp": 150,
        "threshold_origin": "repo_config",
        "value_bp": 100,
        "passed": true,
        "exact_normalized_value_bp": 100,
        "exact_normalized_passed": true,
        "comparable_to_jscpd": false,
        "enforced": false,
        "verdict": "pass",
        "metrics": [
            {"id": "exact-normalized-duplicated-lines/v1", "kinds": ["exact", "normalized"], "value_bp": 100, "passed": true, "verdict": "pass", "advisory": false},
            {"id": "near-duplicated-lines/v1", "kinds": ["near"], "value_bp": 400, "passed": false, "verdict": "fail", "advisory": true}
        ]
    })
}

fn budget_exhausted_discovery() -> Value {
    json!({
        "complete": false,
        "budget_exhausted": true,
        "cursor": "pairs:1",
        "enumeration": {
            "complete": true, "units_total": 7, "units_eligible": 7,
            "units_represented": 7, "units_unrepresentable": 0
        },
        "representation": {
            "complete": true, "units_with_complete_shingles": 7, "shingles_total": 70
        },
        "candidates": {"complete": true, "candidate_pairs": 3},
        "verification": {"complete": false, "pairs_verified": 1, "pairs_remaining": 2},
        "clustering": {"complete": false, "clusters_derived": 0}
    })
}

/// A budget-exhausted `/6` terminal result and its artifact payload.
fn budget_exhausted_replies() -> (Vec<Value>, Value) {
    let mut terminal = terminal_success(json!(SOURCE_COMMIT), "job_result");
    let duplication = terminal
        .pointer_mut("/result/analysis/0/families/0/duplication")
        .expect("duplication in terminal result");
    duplication["discovery"] = budget_exhausted_discovery();
    duplication["sampling"]["exhaustive"] = json!(false);
    duplication["truncated"] = json!(true);
    duplication["truncation_reasons"] = json!(["verification_budget_exhausted"]);
    duplication["truncation_details"] = json!([{
        "scope": "discovery",
        "reason": "budget_exhausted",
        "cap": 1,
        "retained": 1,
        "omitted": 2
    }]);
    let mut artifact = artifact_report(Value::Null);
    artifact["discovery"] = budget_exhausted_discovery();
    artifact["sampling"]["exhaustive"] = json!(false);
    artifact["truncated"] = json!(true);
    artifact["truncation_reasons"] = json!(["verification_budget_exhausted"]);
    artifact["truncation_details"] = json!([{
        "scope": "discovery",
        "reason": "budget_exhausted",
        "cap": 1,
        "retained": 1,
        "omitted": 2
    }]);
    (vec![terminal], artifact)
}

async fn publish_sop(running: &support::Running, key: &str) -> String {
    let (status, body) = running
        .invoke(
            "procedures.create",
            TOKEN,
            json!({
                "key": key,
                "title": format!("SOP {key}"),
                "acceptance_criteria": ["the output is complete"],
                "inspection": {"kind": "checker", "rule": "always"},
                "outputs": [],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let id = text(output(&body), "id");
    let (status, body) = running
        .invoke(
            "procedures.publish",
            TOKEN,
            json!({"procedure_id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    id
}

async fn create_process(running: &support::Running, key: &str, steps: Value) -> String {
    let (status, body) = running
        .invoke(
            "processes.create",
            TOKEN,
            json!({"key": key, "title": format!("Process {key}"), "steps": steps}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

async fn publish_process(running: &support::Running, id: &str) {
    let (status, body) = running
        .invoke(
            "processes.publish",
            TOKEN,
            json!({"process_id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
}

async fn start_process(running: &support::Running, card: &str, key: &str, inputs: Value) -> String {
    let (status, body) = running
        .invoke(
            "process_runs.start",
            TOKEN,
            json!({"card_id": card, "process_key": key, "inputs": inputs}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

async fn execute(pg: &support::Pg, seeded: &support::Seeded, run: &str, position: i32) {
    conveyor_actions::process::step::execute_step(
        &pg.runtime,
        seeded.tenant,
        "conveyor",
        Uuid::parse_str(run).expect("run id"),
        position,
        1,
    )
    .await
    .unwrap_or_else(|failure| panic!("step {position}: {}", failure.message));
}

async fn step_row(
    pg: &support::Pg,
    seeded: &support::Seeded,
    run: &str,
    position: i32,
) -> (String, Value, Value, Option<String>, Value) {
    sqlx::query_as(
        "SELECT status, input, output, error, COALESCE(judge, 'null'::jsonb) FROM run_step
          WHERE tenant_id = $1 AND run_id = $2 AND position = $3 AND attempt = 1",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(run).expect("run id"))
    .bind(position)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the run_step row")
}

async fn run_status(pg: &support::Pg, seeded: &support::Seeded, run: &str) -> String {
    sqlx::query_scalar("SELECT status FROM run WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(Uuid::parse_str(run).expect("run id"))
        .fetch_one(&pg.super_pool)
        .await
        .expect("the run row")
}

async fn evidence_document_count(pg: &support::Pg, seeded: &support::Seeded, card: &str) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM document WHERE tenant_id = $1 AND card_id = $2")
        .bind(seeded.tenant_id)
        .bind(Uuid::parse_str(card).expect("card id"))
        .fetch_one(&pg.super_pool)
        .await
        .expect("count the evidence documents")
}

async fn fetch_document(running: &support::Running, document_id: &str) -> Value {
    let (status, fetched) = running
        .invoke(
            "documents.get",
            TOKEN,
            json!({"id": document_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{fetched}");
    output(&fetched).clone()
}

struct Harness {
    pg: support::Pg,
    running: support::Running,
    seeded: support::Seeded,
    coding: CodingStub,
    inference_seen: Arc<Mutex<Vec<Value>>>,
    laya_seen: Arc<Mutex<Vec<Value>>>,
    board: String,
    artifact_sha256: String,
    artifact_bytes: usize,
    _inference: Stub,
    _laya: Stub,
}

impl Harness {
    async fn start(
        mut replies: Vec<Value>,
        artifact_status: u16,
        artifact_body: Value,
        meta: Value,
    ) -> (Harness, String, String) {
        let (pg, running, seeded) = fixture().await;
        seed_duplication_catalogue(&pg, &seeded).await;

        // The stub returns the artifact JSON through `axum::Json`; its exact bytes are what the
        // verified store hashes, so the terminal result manifest names that digest and length.
        let artifact_bytes = serde_json::to_vec(&artifact_body).expect("artifact JSON bytes");
        let artifact_sha256 = hex_sha256(&artifact_bytes);
        for reply in &mut replies {
            if let Some(duplication) =
                reply.pointer_mut("/result/analysis/0/families/0/duplication")
                && let Some(artifact) = duplication.get_mut("artifact")
            {
                artifact["sha256"] = json!(artifact_sha256);
                artifact["uncompressed_bytes"] = json!(artifact_bytes.len() as u64);
            }
        }
        let coding =
            CodingStub::start(JOB_ID, "analyze", replies, artifact_status, artifact_body).await;
        support::set_env("CONVEYOR_EXTERNAL_CODING_URL", coding.base());
        let (inference, inference_seen) = inference_stub(REPORT).await;
        support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &inference.base, None)
            .await;
        let (laya, laya_seen) = laya_stub().await;
        support::register_service_endpoint(&pg, seeded.tenant, "decision_model", &laya.base, None)
            .await;
        seal_laya_token(&pg, &seeded).await;

        let (_project, board, active) = project_board_active(&running).await;
        let card = create_duplication_card(&running, &board, &active, meta).await;
        let run = start_process(
            &running,
            &card,
            PROCESS_KEY,
            json!({"limits": {"cost_budget_usd": 1.0}}),
        )
        .await;
        (
            Harness {
                pg,
                running,
                seeded,
                coding,
                inference_seen,
                laya_seen,
                board,
                artifact_sha256,
                artifact_bytes: artifact_bytes.len(),
                _inference: inference,
                _laya: laya,
            },
            card,
            run,
        )
    }
}

/// @verify=COD-DUP5-DISPATCH
/// @verify=CODDUP6.REQUEST
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn creates_exhaustive_v6_duplication_job() {
    let _guard = SERIAL.lock().await;
    let (harness, card, run) = Harness::start(
        job_sequence_completed(),
        200,
        artifact_report(Value::Null),
        duplication_meta(),
    )
    .await;
    let pg = &harness.pg;
    let running = &harness.running;
    let seeded = &harness.seeded;
    let coding = &harness.coding;
    let inference_seen = &harness.inference_seen;
    let laya_seen = &harness.laya_seen;
    let board = &harness.board;
    let run_id = Uuid::parse_str(&run).expect("run id");

    // Step 1 — coding_jobs.create: the reviewed duplication profile, the card's pinned git source
    // and scope, and a deterministic key. No threshold is fixed and the near threshold stays at
    // the engine default (min_similarity_bp omitted, never lowered).
    execute(pg, seeded, &run, 1).await;
    let (status, _, out, error, _) = step_row(pg, seeded, &run, 1).await;
    assert_eq!(status, "succeeded", "{error:?} {out}");
    assert_eq!(out["id"], json!(JOB_ID));
    let creates = coding.creates();
    assert_eq!(creates.len(), 1, "one coding_jobs.create body: {creates:?}");
    let body = &creates[0];
    assert_eq!(body["kind"], json!("analyze"), "{body}");
    assert_eq!(body["timeout_seconds"], json!(3600), "{body}");
    assert_eq!(
        body["input"]["source"],
        json!({"kind": "git", "url": REPO_URL, "ref": SOURCE_COMMIT}),
        "the job carries the card's single source object unchanged: {body}"
    );
    assert_eq!(
        body["input"]["source"],
        duplication_meta()["source"],
        "input.source equals card.meta.source: {body}"
    );
    assert_eq!(
        body["input"]["analyze"],
        json!({
            "families": ["duplication"],
            "scope": duplication_scope(),
            "duplication": {
                "config": "repo",
                "mode": "exhaustive",
                "granularity": "both",
                "report": "artifact",
                "kinds": ["exact", "normalized", "near"]
            }
        }),
        "the reviewed input.analyze duplication profile: {body}"
    );
    assert!(
        body["input"]["analyze"]["duplication"]
            .get("min_similarity_bp")
            .is_none(),
        "the near threshold is the engine default, never lowered: {body}"
    );
    assert!(
        body["input"]["analyze"]["duplication"]
            .get("threshold_bp")
            .is_none(),
        "no fixed gate threshold is sent: {body}"
    );
    assert_eq!(
        body["idempotency_key"],
        json!(format!("conveyor-code-duplication-{run_id}")),
        "{body}"
    );

    // Step 2 — wait: queued parks, running parks, succeeded resumes with the terminal document.
    execute(pg, seeded, &run, 2).await;
    let (status, _, out, error, judge) = step_row(pg, seeded, &run, 2).await;
    assert_eq!(status, "running", "{error:?} {out}");
    assert_eq!(judge["decision"], json!("waiting_job"), "{judge}");
    assert_eq!(judge["job_status"], json!("queued"), "{judge}");
    execute(pg, seeded, &run, 2).await;
    let (status, _, out, error, judge) = step_row(pg, seeded, &run, 2).await;
    assert_eq!(status, "running", "{error:?} {out}");
    assert_eq!(judge["job_status"], json!("running"), "{judge}");
    execute(pg, seeded, &run, 2).await;
    let (status, _, out, error, judge) = step_row(pg, seeded, &run, 2).await;
    assert_eq!(status, "succeeded", "{error:?} {out}");
    assert_eq!(out["id"], json!(JOB_ID), "{out}");
    assert_eq!(out["status"], json!("succeeded"), "{out}");
    assert_eq!(judge["decision"], json!("accept"), "{judge}");
    let polls = coding.polls();
    assert_eq!(polls.len(), 3, "three status polls: {polls:?}");
    assert!(
        polls.iter().all(|poll| poll["id"] == json!(JOB_ID)),
        "{polls:?}"
    );
    assert_eq!(
        coding.creates().len(),
        1,
        "the wait never re-creates the job"
    );

    // Step 3 — coding_jobs.create (kind redundancy): the same source, the scope mapped into
    // input.intelligence, timeout 3600 and its own deterministic idempotency key.
    execute(pg, seeded, &run, 3).await;
    let (status, _, out, error, _) = step_row(pg, seeded, &run, 3).await;
    assert_eq!(status, "succeeded", "{error:?} {out}");
    assert_eq!(out["id"], json!(REDUNDANCY_JOB_ID), "{out}");
    let creates = coding.creates();
    assert_eq!(
        creates.len(),
        2,
        "two coding_jobs.create bodies: {creates:?}"
    );
    let redundancy_body = &creates[1];
    assert_eq!(
        redundancy_body["kind"],
        json!("redundancy"),
        "{redundancy_body}"
    );
    assert_eq!(
        redundancy_body["timeout_seconds"],
        json!(3600),
        "{redundancy_body}"
    );
    assert_eq!(
        redundancy_body["input"]["source"],
        duplication_meta()["source"],
        "the redundancy job carries the card's single source object unchanged: {redundancy_body}"
    );
    assert_eq!(
        redundancy_body["input"]["intelligence"],
        duplication_scope(),
        "the redundancy job maps card.meta.scope into input.intelligence: {redundancy_body}"
    );
    assert!(
        redundancy_body["input"].get("analyze").is_none(),
        "the redundancy job does not send input.analyze: {redundancy_body}"
    );
    assert_eq!(
        redundancy_body["idempotency_key"],
        json!(format!("conveyor-code-redundancy-{run_id}")),
        "{redundancy_body}"
    );

    // Step 4 — wait for the redundancy job: one poll returns its terminal document.
    execute(pg, seeded, &run, 4).await;
    let (status, _, out, error, judge) = step_row(pg, seeded, &run, 4).await;
    assert_eq!(status, "succeeded", "{error:?} {out}");
    assert_eq!(out["id"], json!(REDUNDANCY_JOB_ID), "{out}");
    assert_eq!(out["status"], json!("succeeded"), "{out}");
    assert_eq!(
        out["result"]["schema"],
        json!("coding.redundancy/1"),
        "{out}"
    );
    assert_eq!(judge["decision"], json!("accept"), "{judge}");
    let polls = coding.polls();
    assert_eq!(
        polls.len(),
        4,
        "three analyze polls and one redundancy poll: {polls:?}"
    );
    assert_eq!(
        polls[3]["id"],
        json!(REDUNDANCY_JOB_ID),
        "the second wait polls the redundancy job id: {polls:?}"
    );

    // Step 5 — the agent writes the evidence report from the terminal results alone; the full
    // artifact cluster list is not yet fetched, so it cannot be in the agent's context.
    execute(pg, seeded, &run, 5).await;
    let (status, input, out, error, judge) = step_row(pg, seeded, &run, 5).await;
    assert_eq!(status, "succeeded", "{error:?} {out}");
    assert_eq!(
        input["redundancy"]["job_id"],
        json!(REDUNDANCY_JOB_ID),
        "{input}"
    );
    assert_eq!(
        input["redundancy"]["job_status"],
        json!("succeeded"),
        "{input}"
    );
    assert_eq!(
        input["redundancy"]["schema"],
        json!("coding.redundancy/1"),
        "{input}"
    );
    assert_eq!(
        input["redundancy"]["digest"],
        json!(REDUNDANCY_DIGEST),
        "{input}"
    );
    assert_eq!(
        input["redundancy"]["symbols_considered"],
        json!(42),
        "{input}"
    );
    assert_eq!(
        input["redundancy"]["candidates"].as_array().map(Vec::len),
        Some(1),
        "{input}"
    );
    assert_eq!(input["redundancy"]["truncated"], json!(false), "{input}");
    assert_eq!(
        input["redundancy"]["limits"]["max_candidates"],
        json!(300),
        "{input}"
    );
    assert_eq!(out["output"], json!(REPORT));
    assert_eq!(judge["decision"], json!("accept"), "{judge}");
    let inference = inference_seen.lock().expect("inference requests").clone();
    assert!(
        !inference.is_empty(),
        "the agent ran against the model stub"
    );
    let context = serde_json::to_string(&inference).expect("serialize the inference request");
    assert!(
        context.contains("coding-duplication")
            && context.contains(SOURCE_COMMIT)
            && context.contains("source")
            && context.contains("artifact_summary"),
        "the agent context carries the source, terminal provenance summary and artifact summary: {context}"
    );
    assert!(
        context.contains("coding.redundancy/1")
            && context.contains(REDUNDANCY_DIGEST)
            && context.contains("redundancy-structural-1")
            && context.contains("redundancy"),
        "the agent context carries the redundancy terminal summary: {context}"
    );
    let mut prompt_text = String::new();
    for request in &inference {
        let Some(messages) = request.get("messages").and_then(Value::as_array) else {
            continue;
        };
        for message in messages {
            if let Some(content) = message.get("content").and_then(Value::as_str) {
                prompt_text.push_str(content);
                prompt_text.push('\n');
            }
        }
    }
    for field in [
        "engine",
        "coverage",
        "by_kind",
        "delivery",
        "truncated",
        "resolved_commit",
        "commit_provenance",
        "artifact_format",
        "redundancy",
        "schema",
        "digest",
        "symbols_considered",
        "candidates",
        "limits",
    ] {
        let key = format!("\"{field}\":");
        assert!(
            prompt_text.contains(&key),
            "the agent context carries the terminal summary field {field:?}: {prompt_text}"
        );
    }
    assert!(
        !context.contains("artifact-only-cluster") && !context.contains("artifact_only_path.py"),
        "the full artifact cluster list never enters the agent context: {context}"
    );
    // The report-only writer has no cluster list by design, so a semantic Laya judge cannot
    // inspect the location-level criteria; the DOING SOP accepts the non-empty report through
    // the deterministic checker and still records the criterion names on the verdict.
    let laya = laya_seen.lock().expect("laya requests").clone();
    assert!(
        laya.is_empty(),
        "the DOING SOP uses the non-empty checker, not the semantic judge: {laya:?}"
    );
    assert_eq!(judge["decision"], json!("accept"), "{judge}");
    assert_eq!(judge["reason"], json!("checker `non_empty`"), "{judge}");
    assert_eq!(
        judge["raw"],
        json!({"rule": "non_empty", "accepted": true}),
        "{judge}"
    );
    let criteria = judge["criteria"].as_array().expect("criterion names");
    for criterion in [
        "cluster_shaped_findings",
        "every_location_exists",
        "self_overlap_excluded",
        "coverage_and_truncation_disclosed",
        "discovery_and_budget_disclosed",
        "gate_comparability_stated",
        "engine_identity_recorded",
        "coding_job_recorded",
        "artifact_sha_recorded",
    ] {
        assert!(
            criteria.iter().any(|name| name == criterion),
            "the DOING SOP criterion {criterion:?} is recorded on the verdict: {judge}"
        );
    }

    // Step 6 — documents.store_artifact fetches the artifact through the closed coding request,
    // verifies its exact bytes against the terminal result manifest and stores the unchanged
    // JSON as an application/json evidence document attached to the card.
    execute(pg, seeded, &run, 6).await;
    let (status, _, out, error, _) = step_row(pg, seeded, &run, 6).await;
    assert_eq!(status, "succeeded", "{error:?} {out}");
    assert_eq!(
        coding.artifact_requests(),
        vec![json!({"id": JOB_ID, "kind": "duplication_report"})],
        "the fetch uses the closed artifact request"
    );
    assert_eq!(out["sha256"], json!(harness.artifact_sha256), "{out}");
    assert_eq!(out["bytes"], json!(harness.artifact_bytes), "{out}");
    assert_eq!(out["engine"]["name"], json!("coding-duplication"), "{out}");
    assert_eq!(out["format"], json!("coding.duplication/6"), "{out}");
    assert_eq!(out["clusters"], json!(2), "{out}");
    assert_eq!(out["locations"], json!(4), "{out}");
    assert!(
        !out.to_string().contains("artifact-only-cluster"),
        "the full cluster list stays in the stored document, not the step output: {out}"
    );
    let artifact_document_id = text(&out, "document_id");
    let stored_artifact = fetch_document(running, &artifact_document_id).await;
    assert_eq!(stored_artifact["card_id"], json!(card), "{stored_artifact}");
    assert_eq!(
        stored_artifact["content_type"],
        json!("application/json"),
        "{stored_artifact}"
    );
    assert_eq!(
        stored_artifact["content_hash"],
        json!(harness.artifact_sha256),
        "{stored_artifact}"
    );
    assert_eq!(
        stored_artifact["meta"]["artifact_sha256"],
        json!(harness.artifact_sha256),
        "{stored_artifact}"
    );

    // Step 7 — documents.compose turns the agent's answer into a card evidence document with
    // provenance/quality/redundancy meta and no caller-supplied `gate` key.
    execute(pg, seeded, &run, 7).await;
    let (status, _, out, error, _) = step_row(pg, seeded, &run, 7).await;
    assert_eq!(status, "succeeded", "{error:?} {out}");
    let document_id = text(&out, "id");
    let document = fetch_document(running, &document_id).await;
    assert_eq!(document["card_id"], json!(card), "{document}");
    assert_eq!(document["body"], json!(REPORT), "{document}");
    assert_eq!(document["category"], json!("evidence"), "{document}");
    let meta = &document["meta"];
    assert_eq!(meta["coding_job_id"], json!(JOB_ID), "{document}");
    assert_eq!(meta["job_kind"], json!("analyze"), "{document}");
    assert_eq!(meta["job_status"], json!("succeeded"), "{document}");
    assert_eq!(meta["resolved_commit"], json!(SOURCE_COMMIT), "{document}");
    assert_eq!(meta["commit_provenance"], json!("job_result"), "{document}");
    assert_eq!(
        meta["source"],
        duplication_meta()["source"],
        "the evidence meta records the card's source object: {document}"
    );
    assert_eq!(
        meta["engine"]["name"],
        json!("coding-duplication"),
        "{document}"
    );
    assert_eq!(meta["engine"]["version"], json!("6.0.0"), "{document}");
    assert_eq!(
        meta["engine"]["contract"],
        json!("coding.duplication/6"),
        "{document}"
    );
    assert_eq!(meta["mode"], json!("exhaustive"), "{document}");
    assert_eq!(meta["discovery_complete"], json!(true), "{document}");
    assert_eq!(
        meta["discovery_budget_exhausted"],
        json!(false),
        "{document}"
    );
    assert!(meta["discovery_cursor"].is_null(), "{document}");
    assert_eq!(meta["complete"], json!(true), "{document}");
    assert_eq!(meta["exhaustive"], json!(true), "{document}");
    assert_eq!(meta["options"]["granularity"], json!("both"), "{document}");
    assert_eq!(
        meta["by_kind"].as_array().map(Vec::len),
        Some(3),
        "{document}"
    );
    assert_eq!(meta["coverage"]["complete"], json!(true), "{document}");
    assert_eq!(meta["truncated"], json!(false), "{document}");
    assert_eq!(meta["truncation_reasons"], json!([]), "{document}");
    assert_eq!(meta["sampling"]["exhaustive"], json!(true), "{document}");
    assert_eq!(
        meta["artifact_sha256"],
        json!(harness.artifact_sha256),
        "{document}"
    );
    assert_eq!(
        meta["artifact_uncompressed_bytes"],
        json!(harness.artifact_bytes),
        "{document}"
    );
    assert_eq!(
        meta["artifact_document_id"],
        json!(artifact_document_id),
        "{document}"
    );
    assert_eq!(meta["truncation_details"], json!([]), "{document}");
    assert_eq!(meta["artifact_clusters"], json!(2), "{document}");
    assert_eq!(meta["artifact_locations"], json!(4), "{document}");
    assert_eq!(
        meta["artifact_locator"]["step_position"],
        json!(6),
        "{document}"
    );
    assert_eq!(
        meta["artifact_locator"]["action"],
        json!("documents.store_artifact"),
        "{document}"
    );
    assert_eq!(
        meta["artifact_locator"]["document_id"],
        json!(artifact_document_id),
        "{document}"
    );
    assert_eq!(
        meta["redundancy_job_id"],
        json!(REDUNDANCY_JOB_ID),
        "{document}"
    );
    assert_eq!(
        meta["redundancy_job_status"],
        json!("succeeded"),
        "{document}"
    );
    assert_eq!(
        meta["redundancy_schema"],
        json!("coding.redundancy/1"),
        "{document}"
    );
    assert_eq!(
        meta["redundancy_digest"],
        json!(REDUNDANCY_DIGEST),
        "{document}"
    );
    assert_eq!(
        meta["redundancy_symbols_considered"],
        json!(42),
        "{document}"
    );
    assert_eq!(
        meta["redundancy_candidates"],
        redundancy_terminal_success()["result"]["candidates"],
        "{document}"
    );
    assert_eq!(meta["redundancy_truncated"], json!(false), "{document}");
    assert_eq!(
        meta["redundancy_limits"]["max_candidates"],
        json!(300),
        "{document}"
    );
    assert!(
        meta.get("gate").is_none(),
        "documents.compose strips a caller `gate` key; none is supplied: {meta}"
    );
    assert!(
        meta["threshold_summary"].is_null(),
        "no gate threshold was configured: {meta}"
    );

    // Step 8 — the card moves to the waiting lane as the ladder says.
    execute(pg, seeded, &run, 8).await;
    let (status, _, _, error, _) = step_row(pg, seeded, &run, 8).await;
    assert_eq!(status, "succeeded", "{error:?}");
    assert_eq!(run_status(pg, seeded, &run).await, "succeeded");
    let card_list: Uuid =
        sqlx::query_scalar("SELECT list_id FROM card WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(Uuid::parse_str(&card).expect("card id"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("the card list");
    let waiting: Uuid = sqlx::query_scalar(
        "SELECT id FROM list WHERE tenant_id = $1 AND board_id = $2 AND kind = 'waiting'",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(board).expect("board id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("the waiting lane");
    assert_eq!(
        card_list, waiting,
        "the DOING process moved the card to waiting"
    );
}

/// @verify=COD-DUP5-EVIDENCE
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_duplication_process_stores_the_report_with_provenance_meta_and_no_gate_key() {
    let _guard = SERIAL.lock().await;
    let (harness, card, run) = Harness::start(
        job_sequence_direct(),
        200,
        artifact_report(gate_verdict()),
        duplication_meta(),
    )
    .await;
    let pg = &harness.pg;
    let running = &harness.running;
    let seeded = &harness.seeded;
    let coding = &harness.coding;
    let inference_seen = &harness.inference_seen;

    for position in 1..=7 {
        execute(pg, seeded, &run, position).await;
        let (status, _, out, error, _) = step_row(pg, seeded, &run, position).await;
        assert_eq!(status, "succeeded", "step {position}: {error:?} {out}");
    }

    // Step 6 stores the complete report as a verified application/json evidence document; the
    // exact fetched bytes reproduce the terminal result manifest sha256.
    let (_, _, artifact_out, _, _) = step_row(pg, seeded, &run, 6).await;
    let expected_report = artifact_report(gate_verdict());
    let expected_bytes = serde_json::to_vec(&expected_report).expect("artifact bytes");
    assert_eq!(artifact_out["sha256"], json!(harness.artifact_sha256));
    assert_eq!(artifact_out["bytes"], json!(expected_bytes.len()));
    let stored_artifact_id = text(&artifact_out, "document_id");
    let stored_artifact = fetch_document(running, &stored_artifact_id).await;
    assert_eq!(stored_artifact["card_id"], json!(card));
    assert_eq!(stored_artifact["content_type"], json!("application/json"));
    assert_eq!(
        stored_artifact["content_hash"],
        json!(harness.artifact_sha256)
    );
    assert!(stored_artifact["body"].is_null(), "{stored_artifact}");
    let (status, downloaded) = running
        .invoke(
            "documents.download",
            TOKEN,
            json!({"id": stored_artifact_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{downloaded}");
    let stored_bytes = base64::engine::general_purpose::STANDARD
        .decode(
            output(&downloaded)["content_base64"]
                .as_str()
                .expect("stored bytes base64"),
        )
        .expect("stored bytes decode");
    assert_eq!(
        stored_bytes, expected_bytes,
        "the stored document is the unchanged fetched JSON"
    );
    assert_eq!(hex_sha256(&stored_bytes), harness.artifact_sha256);
    assert_eq!(
        coding.artifact_requests(),
        vec![json!({"id": JOB_ID, "kind": "duplication_report"})]
    );

    // The agent context carried the provenance summary but never the full cluster list.
    let inference = inference_seen.lock().expect("inference requests").clone();
    let context = serde_json::to_string(&inference).expect("serialize the inference request");
    assert!(
        context.contains("resolved_commit") && context.contains(harness.artifact_sha256.as_str()),
        "the provenance summary and artifact sha256 are in the terminal result: {context}"
    );
    assert!(
        !context.contains("artifact-only-cluster") && !context.contains("artifact_only_path.py"),
        "the full cluster list stays out of the agent context: {context}"
    );

    // The composed evidence document carries every provenance/quality meta field, the gate
    // verdict under threshold_summary (never a caller `gate` key), the artifact locator and the
    // redundancy job summary.
    let (_, _, out, _, _) = step_row(pg, seeded, &run, 7).await;
    let document = fetch_document(running, &text(&out, "id")).await;
    assert_eq!(document["card_id"], json!(card));
    assert_eq!(document["body"], json!(REPORT));
    let meta = &document["meta"];
    assert_eq!(meta["coding_job_id"], json!(JOB_ID));
    assert_eq!(meta["job_kind"], json!("analyze"));
    assert_eq!(meta["job_status"], json!("succeeded"));
    assert_eq!(meta["resolved_commit"], json!(SOURCE_COMMIT));
    assert_eq!(meta["commit_provenance"], json!("job_result"));
    assert_eq!(
        meta["source"],
        duplication_meta()["source"],
        "the evidence meta records the card's source object"
    );
    assert_eq!(meta["source_scope"], duplication_scope());
    assert_eq!(meta["engine"]["name"], json!("coding-duplication"));
    assert_eq!(meta["engine"]["version"], json!("6.0.0"));
    assert_eq!(meta["engine"]["contract"], json!("coding.duplication/6"));
    assert_eq!(meta["artifact_format"], json!("coding.duplication/6"));
    assert_eq!(meta["mode"], json!("exhaustive"));
    assert_eq!(meta["discovery_complete"], json!(true));
    assert_eq!(meta["discovery_budget_exhausted"], json!(false));
    assert!(meta["discovery_cursor"].is_null());
    assert_eq!(meta["complete"], json!(true));
    assert_eq!(meta["exhaustive"], json!(true));
    assert_eq!(meta["truncation_details"], json!([]));
    assert_eq!(
        meta["options"]["near_metric"],
        json!("token_sequence_shingle_jaccard_v2")
    );
    assert_eq!(meta["options"]["min_similarity_bp_lowered"], json!(false));
    assert_eq!(meta["by_kind"].as_array().map(Vec::len), Some(3));
    assert_eq!(meta["by_kind_detail"].as_array().map(Vec::len), Some(1));
    assert_eq!(meta["coverage"]["files_walked"], json!(2));
    assert_eq!(meta["coverage"]["files_analyzed"], json!(2));
    assert_eq!(meta["coverage"]["complete"], json!(true));
    assert_eq!(meta["truncated"], json!(false));
    assert_eq!(meta["truncation_reasons"], json!([]));
    assert_eq!(meta["sampling"]["exhaustive"], json!(true));
    assert_eq!(meta["sampling"]["seeds_attempted"], json!(7));
    assert_eq!(meta["artifact_sha256"], json!(harness.artifact_sha256));
    assert_eq!(meta["artifact_document_id"], json!(stored_artifact_id));
    assert_eq!(meta["artifact_compressed_bytes"], json!(512));
    assert_eq!(
        meta["artifact_uncompressed_bytes"],
        json!(harness.artifact_bytes)
    );
    assert_eq!(meta["artifact_clusters"], json!(2));
    assert_eq!(meta["artifact_locations"], json!(4));
    assert_eq!(meta["artifact_complete"], json!(true));
    assert_eq!(meta["threshold_summary"], gate_verdict());
    assert_eq!(
        meta["threshold_summary"]["comparable_to_jscpd"],
        json!(false)
    );
    assert_eq!(meta["threshold_summary"]["enforced"], json!(false));
    assert_eq!(meta["artifact_locator"]["step_position"], json!(6));
    assert_eq!(
        meta["artifact_locator"]["action"],
        json!("documents.store_artifact")
    );
    assert_eq!(
        meta["artifact_locator"]["document_id"],
        json!(stored_artifact_id)
    );
    assert_eq!(meta["artifact_locator"]["job_id"], json!(JOB_ID));
    assert_eq!(
        meta["artifact_locator"]["kind"],
        json!("duplication_report")
    );
    assert_eq!(meta["redundancy_job_id"], json!(REDUNDANCY_JOB_ID));
    assert_eq!(meta["redundancy_job_status"], json!("succeeded"));
    assert_eq!(meta["redundancy_schema"], json!("coding.redundancy/1"));
    assert_eq!(meta["redundancy_digest"], json!(REDUNDANCY_DIGEST));
    assert_eq!(meta["redundancy_symbols_considered"], json!(42));
    assert_eq!(
        meta["redundancy_candidates"].as_array().map(Vec::len),
        Some(1)
    );
    assert_eq!(meta["redundancy_truncated"], json!(false));
    assert_eq!(meta["redundancy_limits"]["max_candidates"], json!(300));
    assert!(
        meta.get("gate").is_none(),
        "no caller-supplied gate key reaches the document meta: {meta}"
    );
}

/// @verify=COD-DUP5-SHA
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_duplication_artifact_with_a_mismatched_sha_is_refused() {
    let _guard = SERIAL.lock().await;
    let (harness, card, run) = Harness::start(
        job_sequence_direct(),
        503,
        json!({"error": {"code": "unavailable", "message": "stored artifact failed its sha256 check", "retryable": false}}),
        duplication_meta(),
    )
    .await;
    let pg = &harness.pg;
    let seeded = &harness.seeded;
    let coding = &harness.coding;

    for position in 1..=5 {
        execute(pg, seeded, &run, position).await;
    }

    // The coding service refuses a stored artifact whose bytes do not reproduce the manifest
    // sha256 (503). The fetch step fails visibly and the run stops before compose.
    let failure = conveyor_actions::process::step::execute_step(
        &pg.runtime,
        seeded.tenant,
        "conveyor",
        Uuid::parse_str(&run).expect("run id"),
        6,
        1,
    )
    .await
    .expect_err("a refused artifact fetch must fail the step");
    assert!(
        failure.message.contains("coding answered 503"),
        "the refusal names the coding service and its 503: {}",
        failure.message
    );
    assert_eq!(
        coding.artifact_requests(),
        vec![json!({"id": JOB_ID, "kind": "duplication_report"})]
    );
    let (status, _, artifact_out, _, _) = step_row(pg, seeded, &run, 6).await;
    assert_ne!(status, "succeeded", "the refused fetch is not a success");
    assert_eq!(
        artifact_out,
        json!({}),
        "no stored report output: {artifact_out}"
    );
    assert_eq!(
        evidence_document_count(pg, seeded, &card).await,
        0,
        "no evidence document is stored when the artifact fetch is refused"
    );

    // Even if the compose step is reached without the artifact, it fails closed on the missing
    // artifact references and stores no document.
    execute(pg, seeded, &run, 7).await;
    let (status, _, _, error, _) = step_row(pg, seeded, &run, 7).await;
    assert_eq!(status, "failed");
    let error = error.unwrap_or_default();
    assert!(
        error.contains("process.template_unresolved"),
        "the compose fails visibly without the fetched artifact: {error}"
    );
    assert_eq!(
        evidence_document_count(pg, seeded, &card).await,
        0,
        "a refused artifact leaves no evidence document"
    );
}

/// @verify=COD-DUP5-COMMIT
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_non_sha_ref_is_not_recorded_as_the_resolved_commit() {
    let _guard = SERIAL.lock().await;
    let (harness, _card, run) = Harness::start(
        vec![terminal_success(Value::Null, "client_head")],
        200,
        artifact_report(Value::Null),
        branch_meta(),
    )
    .await;
    let pg = &harness.pg;
    let running = &harness.running;
    let seeded = &harness.seeded;
    let coding = &harness.coding;

    for position in 1..=7 {
        execute(pg, seeded, &run, position).await;
        let (status, _, out, error, _) = step_row(pg, seeded, &run, position).await;
        assert_eq!(status, "succeeded", "step {position}: {error:?} {out}");
    }

    // The branch ref is sent as the requested ref on both jobs, never relabelled as the resolved
    // commit.
    let creates = coding.creates();
    assert_eq!(creates.len(), 2, "{creates:?}");
    assert_eq!(
        creates[0]["input"]["source"]["ref"],
        json!("release/not-a-sha"),
        "{}",
        creates[0]
    );
    assert_eq!(
        creates[1]["input"]["source"],
        branch_meta()["source"],
        "the redundancy job carries the same requested ref: {}",
        creates[1]
    );
    let (_, _, out, _, _) = step_row(pg, seeded, &run, 7).await;
    let document = fetch_document(running, &text(&out, "id")).await;
    let meta = &document["meta"];
    assert!(
        meta["resolved_commit"].is_null(),
        "a non-SHA ref is never recorded as the resolved commit: {meta}"
    );
    assert_eq!(meta["commit_provenance"], json!("client_head"), "{meta}");
    assert_eq!(
        meta["source"],
        branch_meta()["source"],
        "the source object records the requested ref, not a resolved commit: {meta}"
    );
    assert_ne!(
        meta["resolved_commit"],
        json!("release/not-a-sha"),
        "{meta}"
    );
    assert_eq!(
        meta["redundancy_job_id"],
        json!(REDUNDANCY_JOB_ID),
        "{meta}"
    );
    assert_eq!(meta["redundancy_job_status"], json!("succeeded"), "{meta}");
}

/// @verify=CODDUP6.BUDGET
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn budget_exhausted_result_is_incomplete() {
    let _guard = SERIAL.lock().await;
    let (replies, artifact) = budget_exhausted_replies();
    let (harness, _card, run) = Harness::start(replies, 200, artifact, duplication_meta()).await;
    let pg = &harness.pg;
    let running = &harness.running;
    let seeded = &harness.seeded;
    let laya_seen = &harness.laya_seen;

    for position in 1..=7 {
        execute(pg, seeded, &run, position).await;
        let (status, _, out, error, _) = step_row(pg, seeded, &run, position).await;
        assert_eq!(status, "succeeded", "step {position}: {error:?} {out}");
    }

    // The stored artifact document records the budget-exhausted discovery and its cursor.
    let (_, _, artifact_out, _, _) = step_row(pg, seeded, &run, 6).await;
    let stored_artifact = fetch_document(running, &text(&artifact_out, "document_id")).await;
    let stored_meta = &stored_artifact["meta"];
    assert_eq!(
        stored_meta["discovery_complete"],
        json!(false),
        "{stored_meta}"
    );
    assert_eq!(
        stored_meta["discovery_budget_exhausted"],
        json!(true),
        "{stored_meta}"
    );
    assert_eq!(
        stored_meta["discovery_cursor"],
        json!("pairs:1"),
        "{stored_meta}"
    );
    assert_eq!(stored_meta["complete"], json!(false), "{stored_meta}");
    assert_eq!(stored_meta["exhaustive"], json!(false), "{stored_meta}");
    assert_eq!(
        stored_meta["sampling"]["exhaustive"],
        json!(false),
        "{stored_meta}"
    );

    // The composed evidence meta records the incomplete stage and cursor and never publishes the
    // budget-exhausted partial as complete or exhaustive.
    let (_, _, out, _, _) = step_row(pg, seeded, &run, 7).await;
    let document = fetch_document(running, &text(&out, "id")).await;
    let meta = &document["meta"];
    assert_eq!(meta["discovery_complete"], json!(false), "{meta}");
    assert_eq!(meta["discovery_budget_exhausted"], json!(true), "{meta}");
    assert_eq!(meta["discovery_cursor"], json!("pairs:1"), "{meta}");
    assert_eq!(meta["discovery"]["complete"], json!(false), "{meta}");
    assert_eq!(meta["discovery"]["budget_exhausted"], json!(true), "{meta}");
    assert_eq!(meta["discovery"]["cursor"], json!("pairs:1"), "{meta}");
    assert_eq!(meta["complete"], json!(false), "{meta}");
    assert_eq!(meta["exhaustive"], json!(false), "{meta}");
    assert_eq!(meta["sampling"]["exhaustive"], json!(false), "{meta}");
    assert_eq!(meta["artifact_complete"], json!(false), "{meta}");
    assert_eq!(
        meta["truncation_details"][0]["scope"],
        json!("discovery"),
        "{meta}"
    );
    assert_eq!(
        meta["truncation_details"][0]["reason"],
        json!("budget_exhausted"),
        "{meta}"
    );
    assert_eq!(meta["mode"], json!("exhaustive"), "{meta}");

    // The DOING SOP still records the budget and truncation disclosure criteria on the verdict,
    // while accepting the non-empty report through the deterministic checker (the stored
    // artifact and evidence meta assertions above verify the budget-exhausted facts).
    let (_, _, _, _, judge) = step_row(pg, seeded, &run, 5).await;
    assert_eq!(judge["decision"], json!("accept"), "{judge}");
    assert_eq!(judge["reason"], json!("checker `non_empty`"), "{judge}");
    assert_eq!(
        judge["raw"],
        json!({"rule": "non_empty", "accepted": true}),
        "{judge}"
    );
    let criteria = judge["criteria"].as_array().expect("criterion names");
    for criterion in [
        "coverage_and_truncation_disclosed",
        "discovery_and_budget_disclosed",
        "gate_comparability_stated",
    ] {
        assert!(
            criteria.iter().any(|name| name == criterion),
            "the DOING SOP criterion {criterion:?} is recorded on the verdict: {judge}"
        );
    }
    let laya = laya_seen.lock().expect("laya requests").clone();
    assert!(
        laya.is_empty(),
        "the DOING SOP uses the non-empty checker, not the semantic judge: {laya:?}"
    );
}

/// @verify=COD-DUP5-SEED
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_seeded_duplication_type_wires_the_coding_grant_and_publishes_a_wait_step() {
    let _guard = SERIAL.lock().await;
    let (pg, running, seeded) = fixture().await;
    seed_duplication_catalogue(&pg, &seeded).await;

    let catalogue = conveyor_store::process_seed::catalogue().expect("the embedded catalogue");
    let file = catalogue
        .types
        .iter()
        .find(|file| file.card_type == CARD_TYPE)
        .expect("code_duplication_analysis is embedded");
    let agent = &file.agents[0];
    assert!(
        agent.allowed_actions.is_empty(),
        "the report-only duplication writer declares no actions (allowed_actions must be []): {:?}",
        agent.allowed_actions
    );
    assert!(
        !agent
            .allowed_actions
            .iter()
            .any(|action| action == "tools.call"),
        "the report-only duplication writer holds no broker tool surface: {:?}",
        agent.allowed_actions
    );
    for forbidden in ["coding_jobs.artifacts", "coding_jobs.get"] {
        assert!(
            !agent
                .allowed_actions
                .iter()
                .any(|action| action == forbidden),
            "the writer agent cannot call {forbidden}: {:?}",
            agent.allowed_actions
        );
    }

    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let grants: Value = serde_json::from_str(
        &std::fs::read_to_string(root.join("seed/agent-grants.json")).expect("agent grants"),
    )
    .expect("grants parse");
    let grant = grants["grants"]
        .as_array()
        .expect("grants")
        .iter()
        .find(|grant| grant["agent_key"] == json!(CARD_TYPE))
        .expect("a code_duplication_analysis grant");
    assert_eq!(grant["toolkit_key"], json!("coding"), "{grant}");
    assert_eq!(grant["effect_ceiling"], json!("write"), "{grant}");
    let coding: Value = serde_json::from_str(
        &std::fs::read_to_string(root.join("seed/toolkits/coding.json")).expect("coding toolkit"),
    )
    .expect("coding toolkit parses");
    let toolkit_tools: BTreeSet<String> = coding["tools"]
        .as_array()
        .expect("tools")
        .iter()
        .filter_map(|tool| tool["key"].as_str().map(str::to_owned))
        .collect();
    let expected: BTreeSet<String> = grant["expected_tools"]
        .as_array()
        .expect("expected_tools")
        .iter()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect();
    assert!(
        toolkit_tools.contains("jobs_artifacts"),
        "the coding toolkit publishes jobs_artifacts: {toolkit_tools:?}"
    );
    assert!(
        expected.is_subset(&toolkit_tools),
        "every grant tool is published by the coding toolkit: {expected:?}"
    );
    for forbidden in ["jobs_get", "jobs_artifacts"] {
        assert!(
            !expected.contains(forbidden),
            "the least-privilege duplication writer grant excludes {forbidden}: {expected:?}"
        );
    }

    // The publish validator accepts the wait step and refuses a non-idempotent poll target.
    let sop = publish_sop(&running, "code-duplication-publish-sop").await;
    let wait_process = create_process(
        &running,
        "code-duplication-wait-publish",
        json!([{
            "kind": "wait",
            "action": "coding_jobs.get",
            "procedure_id": sop,
            "input_template": {"id": JOB_ID},
            "outputs": ["id", "status"]
        }]),
    )
    .await;
    publish_process(&running, &wait_process).await;

    let bad_process = create_process(
        &running,
        "code-duplication-wait-bad",
        json!([{
            "kind": "wait",
            "action": "coding_jobs.create",
            "procedure_id": sop,
            "input_template": {"id": JOB_ID}
        }]),
    )
    .await;
    let (status, body) = running
        .invoke(
            "processes.publish",
            TOKEN,
            json!({"process_id": bad_process}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert!(
        body.to_string().contains("not idempotent"),
        "a write action cannot be polled: {body}"
    );

    // A tenant copy of the seeded DOING process publishes through the API: every action, SOP and
    // template reference passes validate_publish and the plan projection.
    let (status, forked) = running
        .invoke(
            "processes.create",
            TOKEN,
            json!({"key": PROCESS_KEY, "title": "Code duplication analysis — doing (tenant copy)"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{forked}");
    let draft = text(output(&forked), "id");
    let (status, published) = running
        .invoke(
            "processes.publish",
            TOKEN,
            json!({"process_id": draft}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 200,
        "the seeded duplication DOING process passes publish validation: {published}"
    );
    assert_eq!(
        output(&published)["version"],
        json!(2),
        "the fork publishes as version 2: {published}"
    );
}

/// @verify=COD-DUP5-SOP
#[test]
fn the_seeded_duplication_criteria_require_cluster_findings_locations_and_disclosure() {
    let catalogue = conveyor_store::process_seed::catalogue().expect("the embedded catalogue");
    let file = catalogue
        .types
        .iter()
        .find(|file| file.card_type == CARD_TYPE)
        .expect("code_duplication_analysis is embedded");
    for (sop_key, required) in [
        (
            "code_duplication_analysis.doing",
            vec![
                "cluster-shaped finding",
                "all locations",
                "file",
                "function",
                "line span",
                "kind",
                "granularity",
                "self-overlap",
                "same-file",
                "coverage",
                "truncation",
                "sampling",
                "comparable_to_jscpd",
                "enforced",
                "jscpd",
                "coding-duplication 6.0.0",
                "coding.duplication/6",
                "a future contract/version reported by the job is accepted and recorded",
                "pinned commit",
                "discovery.complete",
                "budget_exhausted",
                "discovery.cursor",
                "truncation_details",
                "redundancy job id and status",
                "coding.redundancy/1",
                "structural evidence",
                "adjudication",
                "semantic equivalence",
                "recorded as a gap",
            ],
        ),
        (
            "code_duplication_analysis.qa",
            vec![
                "cluster-shaped finding",
                "all locations",
                "file",
                "function",
                "line span",
                "kind",
                "granularity",
                "self-overlap",
                "same-file",
                "coverage",
                "truncation",
                "sampling",
                "comparable_to_jscpd",
                "enforced",
                "jscpd",
                "coding-duplication 6.0.0",
                "coding.duplication/6",
                "a future contract/version reported by the job is accepted and recorded",
                "pinned commit",
                "discovery.complete",
                "budget_exhausted",
                "discovery.cursor",
                "truncation_details",
            ],
        ),
    ] {
        let sop = file
            .sops
            .iter()
            .find(|sop| sop.key == sop_key)
            .unwrap_or_else(|| panic!("{sop_key} is embedded"));
        let combined = sop
            .acceptance_criteria
            .as_array()
            .expect("criteria")
            .iter()
            .filter_map(|criterion| criterion["text"].as_str())
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase();
        for phrase in required {
            assert!(
                combined.contains(phrase),
                "{sop_key} criteria require {phrase:?}: {combined}"
            );
        }
    }

    let raw = include_str!("../../../seed/catalogue.json");
    let document: Value = serde_json::from_str(raw).expect("seed/catalogue.json parses");
    let entry = document["card_types"]
        .as_array()
        .expect("card_types")
        .iter()
        .find(|entry| entry["code"] == json!(CARD_TYPE))
        .expect("the code_duplication_analysis catalogue entry");
    let inputs: BTreeSet<String> = entry["definition"]["inputs"]
        .as_array()
        .expect("inputs")
        .iter()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect();
    for input in ["source", "scope"] {
        assert!(
            inputs.contains(input),
            "catalogue inputs name {input}: {inputs:?}"
        );
    }
    for removed in ["repository_url", "git_ref"] {
        assert!(
            !inputs.contains(removed),
            "catalogue inputs no longer name {removed}: {inputs:?}"
        );
    }
    let outputs: Vec<&str> = entry["definition"]["outputs"]
        .as_array()
        .expect("outputs")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert_eq!(
        outputs,
        vec![
            "draft_artifact_id",
            "report_artifact_id",
            "published_artifact_id"
        ],
        "the catalogue declares the duplication outputs"
    );
    let acceptance: Vec<&str> = entry["definition"]["acceptance"]
        .as_array()
        .expect("acceptance")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    for criterion in [
        "READY: scope_paths_exist",
        "DOING: cluster_shaped_findings",
        "DOING: every_location_exists",
        "DOING: self_overlap_excluded",
        "DOING: coverage_and_truncation_disclosed",
        "DOING: discovery_and_budget_disclosed",
        "DOING: gate_comparability_stated",
        "DOING: engine_identity_recorded",
        "QA: every_confirmed_location_exists",
        "QA: capability_acceptance_met",
        "QA: evidence_fields_present",
        "DONE: artifact_is_qa_version",
    ] {
        assert!(
            acceptance.contains(&criterion),
            "catalogue acceptance names {criterion}: {acceptance:?}"
        );
    }

    let it = document["entries"]
        .as_array()
        .expect("entries")
        .iter()
        .find(|entry| entry["kind"] == "project_type" && entry["code"] == "it")
        .expect("the it project type");
    assert!(
        it["meta"]["card_types"]
            .as_array()
            .expect("card_types")
            .iter()
            .any(|row| row["code"] == json!(CARD_TYPE)),
        "the it project type places code_duplication_analysis"
    );
    assert_eq!(
        it["meta"]["matrix"][CARD_TYPE]["active"],
        json!(["waiting", "done", "archive"]),
        "the it project type carries the move matrix for the new type"
    );
}
