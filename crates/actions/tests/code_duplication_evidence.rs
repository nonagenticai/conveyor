//! conveyor#3061 — verified duplication artifact evidence, least-privilege writer and meta
//! hardening.
//!
//! `documents.store_artifact` fetches the coding job's exact report artifact bytes, recomputes
//! sha256 over those bytes, compares it with the terminal result's artifact manifest sha256, and
//! stores the unchanged JSON as an `application/json` document attached to the card outside the
//! agent's context; a mismatch or an artifact above the 10 MiB cap fails closed and stores
//! nothing. The `code_duplication_analysis` writer agent's grant reaches no `jobs_get` or
//! `jobs_artifacts` tool and its step-5 inference request carries no artifact locations, and a
//! non-SHA `resolved_commit` is never recorded as a resolved commit. The DOING process also
//! submits the deterministic `redundancy` job (coding.redundancy/1) and records its id/status,
//! schema, digest, symbols_considered, candidates, truncated and limits in the composed
//! `meta.redundancy_*` fields.
//!
//! The coding, inference and laya URLs are process-global, so every test in this binary takes the
//! same serial lock.

#![recursion_limit = "512"]

mod support;

use std::collections::{BTreeSet, VecDeque};
use std::path::Path;
use std::sync::{Arc, Mutex};

use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use base64::Engine as _;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tokio::sync::Mutex as AsyncMutex;
use uuid::Uuid;

const TOKEN: &str = "dev:alice";
const CARD_TYPE: &str = "code_duplication_analysis";
const PROCESS_KEY: &str = "code_duplication_analysis.DOING";
const REPO_URL: &str = "https://github.com/nonagenticai/template-rust-service";
const SOURCE_COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";
const JOB_ID: &str = "job-dup-evidence-1";
const REDUNDANCY_JOB_ID: &str = "job-dup-evidence-redundancy-1";
const REDUNDANCY_DIGEST: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const REPORT: &str = "Code duplication analysis job job-dup-evidence-1 (analyze) succeeded on source \
commit 0123456789abcdef0123456789abcdef01234567. Engine identity as reported by the terminal \
result: coding-duplication 6.0.0 (contract coding.duplication/6; a future contract/version \
reported by the job is accepted and recorded), mode exhaustive, discovery complete, delivery \
complete, not truncated. One actionable exact cross-file production cluster (src/lib.rs lines \
1-12); same-file overlap excluded from actionable totals; coverage complete.";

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

fn hex_sha256(bytes: &[u8]) -> String {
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
        "truncation_reasons": [],
        "truncation_details": [],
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

fn branch_meta() -> Value {
    json!({
        "source": git_source("release/not-a-sha"),
        "scope": duplication_scope(),
    })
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

#[derive(Clone)]
enum ArtifactReply {
    Json(Value),
    Bytes(u16, Vec<u8>),
}

fn json_bytes_response(status: u16, bytes: Vec<u8>) -> Response {
    (
        StatusCode::from_u16(status).expect("valid status"),
        [(header::CONTENT_TYPE, "application/json")],
        bytes,
    )
        .into_response()
}

struct CodingStub {
    stub: Stub,
    creates: Arc<Mutex<Vec<Value>>>,
    #[allow(dead_code)]
    polls: Arc<Mutex<Vec<Value>>>,
    artifacts: Arc<Mutex<Vec<Value>>>,
}

impl CodingStub {
    async fn start(job_id: &str, kind: &str, replies: Vec<Value>, artifact: ArtifactReply) -> Self {
        let creates: Arc<Mutex<Vec<Value>>> = Arc::new(Mutex::new(Vec::new()));
        let polls: Arc<Mutex<Vec<Value>>> = Arc::new(Mutex::new(Vec::new()));
        let artifacts: Arc<Mutex<Vec<Value>>> = Arc::new(Mutex::new(Vec::new()));
        let queue: Arc<Mutex<VecDeque<Value>>> =
            Arc::new(Mutex::new(replies.into_iter().collect()));
        let last: Arc<Mutex<Value>> = Arc::new(Mutex::new(Value::Null));
        let redundancy_queue: Arc<Mutex<VecDeque<Value>>> =
            Arc::new(Mutex::new(vec![redundancy_terminal_success()].into()));
        let redundancy_last: Arc<Mutex<Value>> = Arc::new(Mutex::new(Value::Null));
        let analyze_reply = json!({"id": job_id, "kind": kind, "status": "queued"});
        let redundancy_reply =
            json!({"id": REDUNDANCY_JOB_ID, "kind": "redundancy", "status": "queued"});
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
                    move |axum::Json(body): axum::Json<Value>| {
                        let artifacts = Arc::clone(&artifacts);
                        let reply = artifact.clone();
                        async move {
                            artifacts.lock().expect("artifacts").push(body);
                            match reply {
                                ArtifactReply::Json(value) => {
                                    let bytes = serde_json::to_vec(&value)
                                        .expect("serialize artifact reply");
                                    json_bytes_response(200, bytes)
                                }
                                ArtifactReply::Bytes(status, bytes) => {
                                    json_bytes_response(status, bytes)
                                }
                            }
                        }
                    }
                }),
            )
            .fallback(|| async {
                (
                    StatusCode::NOT_FOUND,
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

    #[allow(dead_code)]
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

async fn download_document(running: &support::Running, document_id: &str) -> (Vec<u8>, Value) {
    let (status, downloaded) = running
        .invoke(
            "documents.download",
            TOKEN,
            json!({"id": document_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{downloaded}");
    let out = output(&downloaded).clone();
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(out["content_base64"].as_str().expect("content_base64"))
        .expect("stored bytes decode");
    (bytes, out)
}

async fn document_count(pg: &support::Pg, seeded: &support::Seeded) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM document WHERE tenant_id = $1 AND title = 'Duplication report artifact'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count documents")
}

fn patch_manifest(mut replies: Vec<Value>, sha: &str, len: usize) -> Vec<Value> {
    for reply in &mut replies {
        if let Some(duplication) = reply.pointer_mut("/result/analysis/0/families/0/duplication")
            && let Some(artifact) = duplication.get_mut("artifact")
        {
            artifact["sha256"] = json!(sha);
            artifact["uncompressed_bytes"] = json!(len as u64);
        }
    }
    replies
}

struct Harness {
    pg: support::Pg,
    running: support::Running,
    seeded: support::Seeded,
    coding: CodingStub,
    inference_seen: Arc<Mutex<Vec<Value>>>,
    #[allow(dead_code)]
    laya_seen: Arc<Mutex<Vec<Value>>>,
    #[allow(dead_code)]
    artifact_bytes: Vec<u8>,
    #[allow(dead_code)]
    artifact_sha256: String,
    _inference: Stub,
    _laya: Stub,
}

impl Harness {
    async fn start(
        replies: Vec<Value>,
        replies_sha: &str,
        artifact: Value,
        meta: Value,
    ) -> (Harness, String, String) {
        let (pg, running, seeded) = fixture().await;
        seed_duplication_catalogue(&pg, &seeded).await;

        let artifact_bytes = serde_json::to_vec(&artifact).expect("artifact JSON bytes");
        let artifact_sha = hex_sha256(&artifact_bytes);
        let replies = patch_manifest(replies, replies_sha, artifact_bytes.len());
        let coding =
            CodingStub::start(JOB_ID, "analyze", replies, ArtifactReply::Json(artifact)).await;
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
                artifact_bytes,
                artifact_sha256: artifact_sha,
                _inference: inference,
                _laya: laya,
            },
            card,
            run,
        )
    }
}

/// @verify=CODDUP6.EVIDENCE
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn stores_verified_artifact_outside_agent_context() {
    let _guard = SERIAL.lock().await;
    let artifact = artifact_report(Value::Null);
    let artifact_bytes = serde_json::to_vec(&artifact).expect("artifact bytes");
    let manifest_sha = hex_sha256(&artifact_bytes);
    let (harness, card, run) = Harness::start(
        vec![terminal_success(json!(SOURCE_COMMIT), "job_result")],
        &manifest_sha,
        artifact,
        duplication_meta(),
    )
    .await;
    let pg = &harness.pg;
    let running = &harness.running;
    let seeded = &harness.seeded;
    let run_id = Uuid::parse_str(&run).expect("run id");

    for position in 1..=6 {
        execute(pg, seeded, &run, position).await;
        let (status, _, out, error, _) = step_row(pg, seeded, &run, position).await;
        assert_eq!(status, "succeeded", "step {position}: {error:?} {out}");
    }

    // The process submitted the redundancy job with the same source and intelligence scope,
    // and recorded its terminal id/status.
    let (status, _, create_out, error, _) = step_row(pg, seeded, &run, 3).await;
    assert_eq!(status, "succeeded", "{error:?} {create_out}");
    assert_eq!(create_out["id"], json!(REDUNDANCY_JOB_ID), "{create_out}");
    let (status, _, wait_out, error, _) = step_row(pg, seeded, &run, 4).await;
    assert_eq!(status, "succeeded", "{error:?} {wait_out}");
    assert_eq!(wait_out["id"], json!(REDUNDANCY_JOB_ID), "{wait_out}");
    assert_eq!(wait_out["status"], json!("succeeded"), "{wait_out}");
    let creates = harness.coding.creates();
    assert_eq!(
        creates.len(),
        2,
        "two coding_jobs.create bodies: {creates:?}"
    );
    let redundancy = &creates[1];
    assert_eq!(redundancy["kind"], json!("redundancy"), "{redundancy}");
    assert_eq!(redundancy["timeout_seconds"], json!(3600), "{redundancy}");
    assert_eq!(
        redundancy["input"]["source"],
        duplication_meta()["source"],
        "the redundancy job carries the same source object: {redundancy}"
    );
    assert_eq!(
        redundancy["input"]["intelligence"],
        duplication_scope(),
        "the redundancy job maps the scope into input.intelligence: {redundancy}"
    );
    assert_eq!(
        redundancy["idempotency_key"],
        json!(format!("conveyor-code-redundancy-{run_id}")),
        "{redundancy}"
    );

    let (_, _, out, _, _) = step_row(pg, seeded, &run, 6).await;
    assert_eq!(out["sha256"], json!(manifest_sha), "{out}");
    assert_eq!(out["bytes"], json!(artifact_bytes.len()), "{out}");
    let document_id = text(&out, "document_id");
    let document = fetch_document(running, &document_id).await;
    assert_eq!(document["card_id"], json!(card), "{document}");
    assert_eq!(
        document["content_type"],
        json!("application/json"),
        "{document}"
    );
    assert_eq!(document["content_hash"], json!(manifest_sha), "{document}");
    let (stored_bytes, downloaded) = download_document(running, &document_id).await;
    assert_eq!(
        stored_bytes, artifact_bytes,
        "the stored document is the unchanged fetched JSON"
    );
    assert_eq!(hex_sha256(&stored_bytes), manifest_sha);
    assert_eq!(downloaded["content_hash"], json!(manifest_sha));

    // The agent's inference request carried no artifact cluster/location data.
    let inference = harness
        .inference_seen
        .lock()
        .expect("inference requests")
        .clone();
    assert!(!inference.is_empty());
    let context = serde_json::to_string(&inference).expect("inference JSON");
    for forbidden in [
        "artifact-only-cluster",
        "artifact_only_path.py",
        "app/other.py",
        "artifact_locator",
    ] {
        assert!(
            !context.contains(forbidden),
            "the agent inference request carries no artifact location {forbidden:?}: {context}"
        );
    }

    // The evidence meta names the stored artifact document and verified sha, plus the
    // redundancy job summary.
    execute(pg, seeded, &run, 7).await;
    let (status, _, out, error, _) = step_row(pg, seeded, &run, 7).await;
    assert_eq!(status, "succeeded", "{error:?} {out}");
    let evidence = fetch_document(running, &text(&out, "id")).await;
    assert_eq!(evidence["meta"]["artifact_document_id"], json!(document_id));
    assert_eq!(evidence["meta"]["artifact_sha256"], json!(manifest_sha));
    assert_eq!(
        evidence["meta"]["artifact_bytes"],
        json!(artifact_bytes.len())
    );
    assert_eq!(
        evidence["meta"]["redundancy_job_id"],
        json!(REDUNDANCY_JOB_ID)
    );
    assert_eq!(
        evidence["meta"]["redundancy_job_status"],
        json!("succeeded")
    );
    assert_eq!(
        evidence["meta"]["redundancy_schema"],
        json!("coding.redundancy/1")
    );
    assert_eq!(
        evidence["meta"]["redundancy_digest"],
        json!(REDUNDANCY_DIGEST)
    );
    assert_eq!(evidence["meta"]["redundancy_symbols_considered"], json!(42));
    assert_eq!(
        evidence["meta"]["redundancy_candidates"],
        redundancy_terminal_success()["result"]["candidates"]
    );
    assert_eq!(evidence["meta"]["redundancy_truncated"], json!(false));
    assert_eq!(
        evidence["meta"]["redundancy_limits"]["max_candidates"],
        json!(300)
    );
}

/// @verify=CODDUP6.MISMATCH
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn mismatched_artifact_bytes_are_refused() {
    let _guard = SERIAL.lock().await;
    let (pg, running, seeded) = fixture().await;
    let artifact = artifact_report(Value::Null);
    let artifact_bytes = serde_json::to_vec(&artifact).expect("artifact bytes");
    let fetched_sha = hex_sha256(&artifact_bytes);
    let manifest_sha = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    assert_ne!(fetched_sha, manifest_sha);
    let replies = patch_manifest(
        vec![terminal_success(json!(SOURCE_COMMIT), "job_result")],
        manifest_sha,
        artifact_bytes.len(),
    );
    let coding = CodingStub::start(JOB_ID, "analyze", replies, ArtifactReply::Json(artifact)).await;
    support::set_env("CONVEYOR_EXTERNAL_CODING_URL", coding.base());

    let (status, body) = running
        .invoke(
            "documents.store_artifact",
            TOKEN,
            json!({
                "job_id": JOB_ID,
                "kind": "duplication_report",
                "title": "Duplication report artifact",
                "category": "evidence"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_ne!(
        status, 200,
        "a mismatched artifact must fail closed: {body}"
    );
    assert_eq!(
        body["status"],
        json!(502),
        "the refusal is a 502 artifact_sha256_mismatch: {body}"
    );
    assert_eq!(body["type"], json!("artifact_sha256_mismatch"), "{body}");
    let detail = body["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains("sha256 mismatch"),
        "the refusal names the digest mismatch: {body}"
    );
    assert!(
        detail.contains(&fetched_sha) && detail.contains(manifest_sha),
        "the refusal names both digests: {body}"
    );
    assert_eq!(
        coding.artifact_requests(),
        vec![json!({"id": JOB_ID, "kind": "duplication_report"})],
        "the fetch used the closed artifact request"
    );
    assert_eq!(
        document_count(&pg, &seeded).await,
        0,
        "no evidence document is stored on a hash mismatch"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn oversized_artifact_is_refused() {
    let _guard = SERIAL.lock().await;
    let (pg, running, seeded) = fixture().await;
    let mut oversized = serde_json::to_vec(&artifact_report(Value::Null)).expect("artifact bytes");
    oversized.resize(10 * 1024 * 1024 + 1, b' ');
    let manifest_sha = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";
    let replies = patch_manifest(
        vec![terminal_success(json!(SOURCE_COMMIT), "job_result")],
        manifest_sha,
        oversized.len(),
    );
    let coding = CodingStub::start(
        JOB_ID,
        "analyze",
        replies,
        ArtifactReply::Bytes(200, oversized),
    )
    .await;
    support::set_env("CONVEYOR_EXTERNAL_CODING_URL", coding.base());

    let (status, body) = running
        .invoke(
            "documents.store_artifact",
            TOKEN,
            json!({
                "job_id": JOB_ID,
                "kind": "duplication_report",
                "title": "Duplication report artifact",
                "category": "evidence"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_ne!(
        status, 200,
        "an oversized artifact must fail closed: {body}"
    );
    assert_eq!(body["status"], json!(413), "the refusal is 413: {body}");
    assert_eq!(body["type"], json!("payload_too_large"), "{body}");
    let detail = body["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains("10485760") || detail.contains("10 MiB"),
        "the refusal names the cap: {body}"
    );
    assert!(
        detail.contains("never truncated"),
        "the refusal says it never truncates: {body}"
    );
    assert_eq!(
        document_count(&pg, &seeded).await,
        0,
        "no truncated or partial document is stored"
    );
}

/// @verify=CODDUP6.GRANT
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn writer_agent_cannot_fetch_full_artifact() {
    let _guard = SERIAL.lock().await;

    // The declaration: no tools.call, no jobs_get/jobs_artifacts grant.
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
    let reachable: BTreeSet<String> = grant["expected_tools"]
        .as_array()
        .expect("expected_tools")
        .iter()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect();
    for forbidden in ["jobs_get", "jobs_artifacts"] {
        assert!(
            !reachable.contains(forbidden),
            "the writer grant must not reach {forbidden}: {reachable:?}"
        );
    }
    let catalogue = conveyor_store::process_seed::catalogue().expect("embedded catalogue");
    let file = catalogue
        .types
        .iter()
        .find(|file| file.card_type == CARD_TYPE)
        .expect("code_duplication_analysis embedded");
    let agent = &file.agents[0];
    assert!(
        agent.allowed_actions.is_empty(),
        "the report-only writer declares no actions (allowed_actions must be []): {:?}",
        agent.allowed_actions
    );
    assert!(
        !agent
            .allowed_actions
            .iter()
            .any(|action| action == "tools.call"),
        "the report-only writer declares no tools.call: {:?}",
        agent.allowed_actions
    );
    for forbidden in ["coding_jobs.artifacts", "coding_jobs.get"] {
        assert!(
            !agent
                .allowed_actions
                .iter()
                .any(|action| action == forbidden),
            "the writer agent cannot call {forbidden}"
        );
    }

    // The captured step-5 tool surface and inference request reach neither exclusion.
    let artifact = artifact_report(Value::Null);
    let artifact_bytes = serde_json::to_vec(&artifact).expect("artifact bytes");
    let manifest_sha = hex_sha256(&artifact_bytes);
    let (harness, _card, run) = Harness::start(
        vec![terminal_success(json!(SOURCE_COMMIT), "job_result")],
        &manifest_sha,
        artifact,
        duplication_meta(),
    )
    .await;
    let pg = &harness.pg;
    let seeded = &harness.seeded;
    for position in 1..=5 {
        execute(pg, seeded, &run, position).await;
    }
    let (status, input, out, error, _) = step_row(pg, seeded, &run, 5).await;
    assert_eq!(status, "succeeded", "{error:?} {out}");
    let input_text = serde_json::to_string(&input).expect("step input JSON");
    for forbidden in [
        "artifact-only-cluster",
        "artifact_only_path.py",
        "artifact_locator",
    ] {
        assert!(
            !input_text.contains(forbidden),
            "the step-5 input carries no artifact location {forbidden:?}: {input_text}"
        );
    }
    let inference = harness
        .inference_seen
        .lock()
        .expect("inference requests")
        .clone();
    let tools: BTreeSet<String> = inference
        .iter()
        .flat_map(|request| request["tools"].as_array().into_iter().flatten())
        .filter_map(|tool| tool["function"]["name"].as_str())
        .map(str::to_owned)
        .collect();
    for forbidden in [
        "coding_jobs.artifacts",
        "coding_jobs.get",
        "jobs_artifacts",
        "jobs_get",
        "tools.call",
    ] {
        assert!(
            !tools.contains(forbidden),
            "the writer inference request exposes no {forbidden:?} tool: {tools:?}"
        );
    }
    let context = serde_json::to_string(&inference).expect("inference JSON");
    for forbidden in [
        "artifact-only-cluster",
        "artifact_only_path.py",
        "app/other.py",
    ] {
        assert!(
            !context.contains(forbidden),
            "no artifact location {forbidden:?} reaches the agent: {context}"
        );
    }
    assert_eq!(harness.coding.artifact_requests(), Vec::<Value>::new());
}

/// @verify=CODDUP6.META
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn non_sha_resolved_commit_is_not_recorded() {
    let _guard = SERIAL.lock().await;
    let mut terminal = terminal_success(json!("release/not-a-sha"), "job_result");
    terminal["result"]["provenance"]["resolved_commit"] = json!("release/not-a-sha");
    terminal["result"]["provenance"]["commit_provenance"] = json!("job_result");
    let artifact = artifact_report(Value::Null);
    let artifact_bytes = serde_json::to_vec(&artifact).expect("artifact bytes");
    let manifest_sha = hex_sha256(&artifact_bytes);
    let (harness, _card, run) =
        Harness::start(vec![terminal], &manifest_sha, artifact, branch_meta()).await;
    let pg = &harness.pg;
    let running = &harness.running;
    let seeded = &harness.seeded;

    for position in 1..=7 {
        execute(pg, seeded, &run, position).await;
        let (status, _, out, error, _) = step_row(pg, seeded, &run, position).await;
        assert_eq!(status, "succeeded", "step {position}: {error:?} {out}");
    }

    let creates = harness.coding.creates();
    assert_eq!(creates.len(), 2, "{creates:?}");
    assert_eq!(creates[0]["timeout_seconds"], json!(3600), "{}", creates[0]);
    assert_eq!(
        creates[0]["input"]["source"],
        branch_meta()["source"],
        "the job carries the card's single source object unchanged: {}",
        creates[0]
    );
    assert_eq!(
        creates[0]["input"]["source"]["ref"],
        json!("release/not-a-sha")
    );
    assert_eq!(
        creates[1]["kind"],
        json!("redundancy"),
        "the second job is the redundancy job: {}",
        creates[1]
    );
    assert_eq!(
        creates[1]["input"]["source"],
        branch_meta()["source"],
        "the redundancy job carries the same source object: {}",
        creates[1]
    );
    assert_eq!(
        creates[1]["input"]["intelligence"],
        duplication_scope(),
        "the redundancy job carries the same intelligence scope: {}",
        creates[1]
    );

    let (_, _, artifact_out, _, _) = step_row(pg, seeded, &run, 6).await;
    assert!(
        artifact_out["resolved_commit"].is_null(),
        "the branch name is never recorded as a resolved commit: {artifact_out}"
    );
    assert_eq!(
        artifact_out["commit_provenance"],
        json!("client_head"),
        "{artifact_out}"
    );
    let stored = fetch_document(running, &text(&artifact_out, "document_id")).await;
    assert!(stored["meta"]["resolved_commit"].is_null(), "{stored}");
    assert_eq!(stored["meta"]["commit_provenance"], json!("client_head"));

    let (_, _, out, _, _) = step_row(pg, seeded, &run, 7).await;
    let document = fetch_document(running, &text(&out, "id")).await;
    let meta = &document["meta"];
    assert!(meta["resolved_commit"].is_null(), "{meta}");
    assert_eq!(meta["commit_provenance"], json!("client_head"), "{meta}");
    assert_eq!(
        meta["source"],
        branch_meta()["source"],
        "the evidence meta records the source object with its requested ref: {meta}"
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
    assert_eq!(
        meta["redundancy_schema"],
        json!("coding.redundancy/1"),
        "{meta}"
    );
    assert_eq!(
        meta["redundancy_digest"],
        json!(REDUNDANCY_DIGEST),
        "{meta}"
    );
    assert_eq!(meta["redundancy_symbols_considered"], json!(42), "{meta}");
    assert_eq!(meta["redundancy_truncated"], json!(false), "{meta}");
    assert_eq!(
        meta["redundancy_candidates"].as_array().map(Vec::len),
        Some(1),
        "{meta}"
    );
}
