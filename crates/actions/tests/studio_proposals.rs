//! #1749 M5V W7 — AI proposals and the human decision, `@verify=M5V.5`
//! (`docs/plans/merqi/M5V/video-editor-design.md` §8, §11 W7).
//!
//! An AI actor proposes through `studio.propose` (the compose transport, a real local router
//! stub), and a person decides through `studio.proposal_decide`. The observable records are the
//! point: acceptance writes one normal timeline revision whose operation names the proposal and
//! whose author is the human decider; rejection writes no timeline revision at all; a moved base
//! or a stale decision expectation is a typed 409 that leaves the timeline untouched; a machine
//! principal cannot decide.
//!
//! `cargo test -p conveyor-actions --test studio_proposals -- --nocapture`.

#[path = "support/mod.rs"]
mod support;

use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::Json;
use axum::extract::State;
use conveyor_actions::{ActionError, Authority, InvokeOutcome, InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use conveyor_store::begin_scoped;
use conveyor_store::document::NewDocument;
use serde_json::{Value, json};
use uuid::Uuid;

const INFERENCE_ENV: &str = "CONVEYOR_EXTERNAL_INFERENCE_URL";

struct Fixture {
    pg: support::Pg,
    alice: support::Seeded,
    board_id: Uuid,
    list_id: Uuid,
}

async fn fixture() -> Fixture {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, 'M5V', 'M5V')
         RETURNING id",
    )
    .bind(alice.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the project");
    let board_id: Uuid = sqlx::query_scalar(
        "INSERT INTO board (tenant_id, project_id, name, position)
         VALUES ($1, $2, 'Board', 0) RETURNING id",
    )
    .bind(alice.tenant_id)
    .bind(project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the board");
    let list_id: Uuid = sqlx::query_scalar(
        "INSERT INTO list (tenant_id, board_id, name, position, kind)
         VALUES ($1, $2, 'Active', 0, 'active') RETURNING id",
    )
    .bind(alice.tenant_id)
    .bind(board_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the lane");
    Fixture {
        pg,
        alice,
        board_id,
        list_id,
    }
}

/// A real local inference router stub: counts calls and replays the answer it is given.
struct Recorder {
    hits: AtomicUsize,
    reply: Mutex<Value>,
}

struct Stub {
    base: String,
    recorder: Arc<Recorder>,
    task: tokio::task::JoinHandle<()>,
}

impl Stub {
    async fn start() -> Stub {
        let recorder = Arc::new(Recorder {
            hits: AtomicUsize::new(0),
            reply: Mutex::new(completion("")),
        });
        let app = axum::Router::new()
            .fallback(answer)
            .with_state(recorder.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the inference stub");
        let addr = listener.local_addr().expect("stub address");
        let task = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Stub {
            base: format!("http://{addr}"),
            recorder,
            task,
        }
    }

    /// The model's answer for the next proposal: `{"patch": [...], "rationale": "..."}`.
    fn answer(&self, answer: Value) {
        *self
            .recorder
            .reply
            .lock()
            .unwrap_or_else(|poison| poison.into_inner()) = completion(&answer.to_string());
    }

    fn hits(&self) -> usize {
        self.recorder.hits.load(Ordering::SeqCst)
    }
}

impl Drop for Stub {
    fn drop(&mut self) {
        self.task.abort();
    }
}

async fn answer(State(recorder): State<Arc<Recorder>>) -> Json<Value> {
    recorder.hits.fetch_add(1, Ordering::SeqCst);
    let reply = recorder
        .reply
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .clone();
    Json(reply)
}

/// The router's OpenAI-shaped document around one JSON content string.
fn completion(content: &str) -> Value {
    json!({
        "choices": [{
            "finish_reason": "stop",
            "message": {"content": content},
        }]
    })
}

fn request(
    seeded: &support::Seeded,
    action: &str,
    input: Value,
    role: Role,
    actor_kind: &str,
    authority: Authority,
) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: seeded.user_id,
        actor_kind: actor_kind.to_owned(),
        role,
        policy: Default::default(),
        authority,
        request_id: Some(format!("rid-{action}")),
        trace_id: Some(format!("trace-{action}")),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None,
    }
}

async fn invoke_as(
    fx: &Fixture,
    action: &str,
    input: Value,
    role: Role,
    actor_kind: &str,
    authority: Authority,
) -> Result<InvokeOutcome, ActionError> {
    invoke(
        &fx.pg.runtime,
        registry(),
        fx.alice.tenant,
        request(&fx.alice, action, input, role, actor_kind, authority),
    )
    .await
}

/// A person's synchronous call (the editor's own lane).
async fn human(fx: &Fixture, action: &str, input: Value) -> Result<InvokeOutcome, ActionError> {
    invoke_as(fx, action, input, Role::Admin, "user", Authority::Role).await
}

/// A job binding's call on the engine lane: the synthetic machine role, an agent actor.
async fn machine(fx: &Fixture, action: &str, input: Value) -> Result<InvokeOutcome, ActionError> {
    invoke_as(
        fx,
        action,
        input,
        Role::KataExecutor,
        "agent",
        Authority::Internal,
    )
    .await
}

fn uuid_of(body: &Value, field: &str) -> Uuid {
    body["output"][field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {body}"))
        .parse()
        .expect("a uuid")
}

/// Open a project and return its revision-1 timeline id.
async fn project(fx: &Fixture) -> Uuid {
    let created = human(
        fx,
        "studio.project_create",
        json!({
            "board_id": fx.board_id,
            "list_id": fx.list_id,
            "name": "Launch film",
        }),
    )
    .await
    .expect("studio.project_create succeeds");
    uuid_of(&created.body, "timeline_document_id")
}

/// A committed media document with the given content hash.
async fn media(fx: &Fixture, hash: &str, title: &str) -> Uuid {
    let mut tx = begin_scoped(&fx.pg.owner, fx.alice.tenant)
        .await
        .expect("scope the media insert");
    let record = conveyor_store::document::create_document_tx(
        &mut tx,
        fx.alice.tenant,
        &NewDocument {
            id: Uuid::now_v7(),
            project_id: None,
            card_id: None,
            parent_document_id: None,
            kind: "document".to_owned(),
            title: title.to_owned(),
            status: "active".to_owned(),
            object_key: None,
            content_hash: Some(hash.to_owned()),
            body: None,
            external_ref: None,
            meta: json!({"studio": {"role": "media"}}),
            publishable: false,
            category: None,
            unit: None,
            created_by: Some(fx.alice.user_id),
            updated_by: Some(fx.alice.user_id),
        },
    )
    .await
    .expect("create the media document");
    tx.commit().await.expect("commit the media document");
    record.id
}

fn clip(id: &str, media_document_id: Uuid, media_hash: &str, source_out: u64) -> Value {
    json!({
        "id": id,
        "media_document_id": media_document_id,
        "media_hash": media_hash,
        "source_in_ticks": 0,
        "source_out_ticks": source_out,
        "start_ticks": 0,
        "speed": {"num": 1, "den": 1},
        "fit": "cover",
        "volume": 1.0,
    })
}

async fn apply(
    fx: &Fixture,
    document_id: Uuid,
    expected_version: u64,
    patch: Value,
) -> Result<InvokeOutcome, ActionError> {
    human(
        fx,
        "studio.timeline_apply",
        json!({
            "document_id": document_id,
            "expected_version": expected_version,
            "patch": patch,
        }),
    )
    .await
}

async fn timeline(fx: &Fixture, document_id: Uuid) -> Value {
    human(
        fx,
        "studio.timeline_get",
        json!({"document_id": document_id}),
    )
    .await
    .expect("studio.timeline_get succeeds")
    .body["output"]
        .clone()
}

/// The revision rows for one document: `(seq, label, author_id)`, ascending.
async fn revision_rows(fx: &Fixture, document_id: Uuid) -> Vec<(i32, String, Option<Uuid>)> {
    let mut tx = begin_scoped(&fx.pg.owner, fx.alice.tenant)
        .await
        .expect("scope the revision read");
    let rows: Vec<(i32, String, Option<Uuid>)> = sqlx::query_as(
        "SELECT seq, label, author_id FROM revision
          WHERE tenant_id = $1 AND entity_type = 'document' AND entity_id = $2
          ORDER BY seq",
    )
    .bind(fx.alice.tenant_id)
    .bind(document_id)
    .fetch_all(&mut *tx)
    .await
    .expect("read the revisions");
    tx.commit().await.expect("commit the revision read");
    rows
}

/// One revision's stored post-image.
async fn revision_content(fx: &Fixture, document_id: Uuid, seq: i32) -> Value {
    let mut tx = begin_scoped(&fx.pg.owner, fx.alice.tenant)
        .await
        .expect("scope the revision read");
    let content: Value = sqlx::query_scalar(
        "SELECT content FROM revision
          WHERE tenant_id = $1 AND entity_type = 'document' AND entity_id = $2 AND seq = $3",
    )
    .bind(fx.alice.tenant_id)
    .bind(document_id)
    .bind(seq)
    .fetch_one(&mut *tx)
    .await
    .expect("read the revision content");
    tx.commit().await.expect("commit the revision read");
    content
}

/// One document row's `(status, version, meta, body)`.
async fn document_row(fx: &Fixture, document_id: Uuid) -> (String, i64, Value, Option<String>) {
    let mut tx = begin_scoped(&fx.pg.owner, fx.alice.tenant)
        .await
        .expect("scope the document read");
    let row: (String, i64, Value, Option<String>) = sqlx::query_as(
        "SELECT status, version, meta, body FROM document
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fx.alice.tenant_id)
    .bind(document_id)
    .fetch_one(&mut *tx)
    .await
    .expect("read the document row");
    tx.commit().await.expect("commit the document read");
    row
}

async fn propose(
    fx: &Fixture,
    document_id: Uuid,
    base_version: u64,
    intent: &str,
) -> InvokeOutcome {
    machine(
        fx,
        "studio.propose",
        json!({
            "document_id": document_id,
            "base_version": base_version,
            "intent": intent,
            "budget_tokens": 1024,
        }),
    )
    .await
    .expect("studio.propose succeeds")
}

async fn decide(
    fx: &Fixture,
    proposal_document_id: Uuid,
    decision: &str,
    expected_proposal_version: u64,
    expected_timeline_version: Option<u64>,
    preview: bool,
) -> Result<InvokeOutcome, ActionError> {
    let mut input = json!({
        "proposal_document_id": proposal_document_id,
        "decision": decision,
        "expected_proposal_version": expected_proposal_version,
        "preview": preview,
    });
    if let Some(version) = expected_timeline_version {
        input["expected_timeline_version"] = json!(version);
    }
    human(fx, "studio.proposal_decide", input).await
}

#[tokio::test]
async fn m5v5_an_accepted_proposal_is_a_normal_revision_and_a_rejection_writes_none() {
    let fx = fixture().await;
    let stub = Stub::start().await;
    support::set_env(INFERENCE_ENV, &stub.base);

    let timeline_id = project(&fx).await;
    let hash = "a".repeat(64);
    let media_id = media(&fx, &hash, "A-roll").await;
    let added = apply(
        &fx,
        timeline_id,
        1,
        json!([{
            "op": "add",
            "path": "/tracks/0/clips/-",
            "value": clip("clip_01", media_id, &hash, 1_500_000),
        }]),
    )
    .await
    .expect("add the A-roll clip");
    assert_eq!(added.body["output"]["version"], 2);
    assert_eq!(stub.hits(), 0, "a human edit never calls the model");

    // ── the AI proposes, and writes a proposal document, not a timeline revision ────────────
    stub.answer(json!({
        "patch": [{
            "op": "replace",
            "path": "/tracks/0/clips/0/volume",
            "value": 0.5,
        }],
        "rationale": "The first line lands on the beat; drop the A-roll 6 dB under it.",
    }));
    let first = propose(&fx, timeline_id, 2, "tighten the opening").await;
    let first_proposal = uuid_of(&first.body, "proposal_document_id");
    assert_eq!(first.body["output"]["patch"][0]["op"], "replace");
    assert_eq!(stub.hits(), 1, "one proposal is one model call");
    let head = timeline(&fx, timeline_id).await;
    assert_eq!(head["version"], 2, "proposing never writes the timeline");

    let (status, version, meta, body) = document_row(&fx, first_proposal).await;
    assert_eq!(status, "active");
    assert_eq!(version, 1, "a new proposal document is revision 1");
    assert_eq!(
        meta.pointer("/studio/role").and_then(Value::as_str),
        Some("proposal")
    );
    assert_eq!(
        meta.pointer("/studio/timeline_document_id")
            .and_then(Value::as_str),
        Some(timeline_id.to_string().as_str())
    );
    let body: Value = serde_json::from_str(body.as_deref().expect("a proposal body"))
        .expect("the proposal body parses");
    assert_eq!(body["schema"], "studio.proposal/1");
    assert_eq!(body["timeline"]["base_version"], 2);
    assert_eq!(body["patch"][0]["value"], 0.5);
    assert_eq!(body["proposer"]["actor_kind"], "agent");
    assert_eq!(
        body["proposer"]["binding_id"],
        fx.alice.user_id.to_string(),
        "with no run in the usage context the binding names the acting principal"
    );

    // ── preview returns the exact diff and writes nothing ───────────────────────────────────
    let preview = decide(&fx, first_proposal, "accept", 1, Some(2), true)
        .await
        .expect("a preview succeeds");
    assert_eq!(preview.body["output"]["decision"], "preview");
    assert_eq!(
        preview.body["output"]["diff"]["schema"],
        "studio.proposal-diff/1"
    );
    assert_eq!(preview.body["output"]["diff"]["stale"], false);
    assert_eq!(
        preview.body["output"]["diff"]["paths"][0]["path"],
        "/tracks/0/clips/0/volume"
    );
    assert_eq!(preview.body["output"]["diff"]["paths"][0]["incoming"], 0.5);
    assert_eq!(
        timeline(&fx, timeline_id).await["version"],
        2,
        "a preview writes no timeline revision"
    );
    assert_eq!(revision_rows(&fx, timeline_id).await.len(), 2);

    // ── accept writes one normal revision, attributed to the human decision ────────────────
    let accepted = decide(&fx, first_proposal, "accept", 1, Some(2), false)
        .await
        .expect("an acceptance succeeds");
    assert_eq!(accepted.body["output"]["decision"], "accept");
    assert_eq!(accepted.body["output"]["timeline_version"], 3);
    assert_eq!(accepted.body["output"]["revision_seq"], 3);
    assert_eq!(accepted.body["output"]["proposal_version"], 2);

    let head = timeline(&fx, timeline_id).await;
    assert_eq!(head["version"], 3, "acceptance is one ordinary revision");
    assert_eq!(head["body"]["tracks"][0]["clips"][0]["volume"], 0.5);
    let rows = revision_rows(&fx, timeline_id).await;
    assert_eq!(rows.len(), 3);
    let (seq, label, author) = rows.last().expect("the accepted revision");
    assert_eq!(*seq, 3);
    assert_eq!(
        *author,
        Some(fx.alice.user_id),
        "the decider authors the revision"
    );
    assert!(
        label.contains(&first_proposal.to_string()),
        "the label names the proposal"
    );
    let content = revision_content(&fx, timeline_id, 3).await;
    let operation = content
        .pointer("/meta/studio/last_operation")
        .expect("the operation record");
    assert_eq!(operation["kind"], "proposal_accept");
    assert_eq!(
        operation["proposal_id"].as_str(),
        Some(first_proposal.to_string().as_str())
    );
    assert_eq!(
        operation["decided_by"].as_str(),
        Some(fx.alice.user_id.to_string().as_str())
    );
    assert_eq!(operation["ops"][0]["value"], 0.5);
    let (status, version, meta, _) = document_row(&fx, first_proposal).await;
    assert_eq!(
        status, "active",
        "an accepted proposal's patch stays readable"
    );
    assert_eq!(version, 2);
    assert_eq!(
        meta.pointer("/studio/decision/decision")
            .and_then(Value::as_str),
        Some("accepted")
    );
    assert_eq!(
        meta.pointer("/studio/decision/timeline_version"),
        Some(&json!(3))
    );

    // ── a second proposal is rejected: no timeline revision at all ──────────────────────────
    stub.answer(json!({
        "patch": [{
            "op": "replace",
            "path": "/tracks/0/clips/0/volume",
            "value": 1.0,
        }],
        "rationale": "The drop is too deep for a music-free cut; restore the gain.",
    }));
    let second = propose(&fx, timeline_id, 3, "restore the gain").await;
    let second_proposal = uuid_of(&second.body, "proposal_document_id");
    let before = revision_rows(&fx, timeline_id).await;
    let rejected = decide(&fx, second_proposal, "reject", 1, None, false)
        .await
        .expect("a rejection succeeds");
    assert_eq!(rejected.body["output"]["decision"], "reject");
    assert_eq!(rejected.body["output"]["timeline_version"], Value::Null);
    assert_eq!(rejected.body["output"]["revision_seq"], Value::Null);
    let after = revision_rows(&fx, timeline_id).await;
    assert_eq!(after, before, "a rejection writes no timeline revision");
    assert_eq!(timeline(&fx, timeline_id).await["version"], 3);
    let (status, version, meta, _) = document_row(&fx, second_proposal).await;
    assert_eq!(status, "rejected");
    assert_eq!(version, 2);
    assert_eq!(
        meta.pointer("/studio/decision/decision")
            .and_then(Value::as_str),
        Some("rejected")
    );
    assert_eq!(
        meta.pointer("/studio/decision/decided_by")
            .and_then(Value::as_str),
        Some(fx.alice.user_id.to_string().as_str())
    );

    // A decided proposal is not re-decided.
    let again = decide(&fx, second_proposal, "accept", 2, Some(3), false)
        .await
        .expect_err("a rejected proposal cannot be accepted");
    assert_eq!(again.status, 409);
    assert_eq!(again.code, "proposal_decided");

    // ── stale expectations are typed 409s and leave the timeline untouched ──────────────────
    stub.answer(json!({
        "patch": [{
            "op": "replace",
            "path": "/tracks/0/clips/0/volume",
            "value": 0.25,
        }],
        "rationale": "A softer bed under the opening line.",
    }));
    let third = propose(&fx, timeline_id, 3, "soften the opening").await;
    let third_proposal = uuid_of(&third.body, "proposal_document_id");
    let wrong_proposal_version = decide(&fx, third_proposal, "accept", 99, Some(3), false)
        .await
        .expect_err("a stale proposal expectation is refused");
    assert_eq!(wrong_proposal_version.status, 409);
    assert_eq!(wrong_proposal_version.code, "proposal_version_mismatch");
    assert_eq!(
        wrong_proposal_version
            .current
            .as_ref()
            .and_then(|c| c.get("version")),
        Some(&json!(1))
    );

    // The head moves after the AI read it: the proposal's base is now stale.
    apply(
        &fx,
        timeline_id,
        3,
        json!([{
            "op": "replace",
            "path": "/tracks/0/clips/0/volume",
            "value": 0.75,
        }]),
    )
    .await
    .expect("a human edit moves the head");
    let rows_before_stale = revision_rows(&fx, timeline_id).await;
    let stale = decide(&fx, third_proposal, "accept", 1, Some(3), false)
        .await
        .expect_err("a moved base is not auto-applied");
    assert_eq!(stale.status, 409);
    assert_eq!(stale.code, "proposal_stale");
    let conflict = stale.current.clone().expect("the conflict diff");
    assert_eq!(conflict["schema"], "studio.conflict/1");
    assert_eq!(conflict["base_version"], 3);
    assert_eq!(conflict["head_version"], 4);
    assert_eq!(conflict["paths"][0]["path"], "/tracks/0/clips/0/volume");
    assert_eq!(conflict["paths"][0]["incoming"], 0.25);
    assert_eq!(
        revision_rows(&fx, timeline_id).await,
        rows_before_stale,
        "a stale acceptance writes no revision"
    );
    assert_eq!(timeline(&fx, timeline_id).await["version"], 4);
    let (status, version, _, _) = document_row(&fx, third_proposal).await;
    assert_eq!(
        status, "active",
        "the stale proposal stays decidable after a rebase"
    );
    assert_eq!(version, 1);

    // A preview of the stale proposal reports the conflict without writing.
    let preview = decide(&fx, third_proposal, "accept", 1, Some(4), true)
        .await
        .expect("a stale preview still returns the diff");
    assert_eq!(preview.body["output"]["diff"]["stale"], true);
    assert_eq!(
        preview.body["output"]["diff"]["conflict"]["schema"],
        "studio.conflict/1"
    );
    assert_eq!(timeline(&fx, timeline_id).await["version"], 4);

    // ── guardrails: a proposal cannot lock a track ─────────────────────────────────────────
    stub.answer(json!({
        "patch": [{
            "op": "replace",
            "path": "/tracks/0/locked",
            "value": true,
        }],
        "rationale": "Lock the A-roll so later edits cannot move it.",
    }));
    let locked = machine(
        &fx,
        "studio.propose",
        json!({
            "document_id": timeline_id,
            "base_version": 4,
            "intent": "lock the A-roll",
        }),
    )
    .await
    .expect_err("a proposal cannot lock a track");
    assert_eq!(locked.status, 422);
    assert_eq!(locked.code, "proposal_invalid");
    assert!(
        locked.detail.contains("locked flag"),
        "the refusal names the lock guardrail: {}",
        locked.detail
    );

    // ── guardrails: a machine cannot decide, and a human cannot propose ─────────────────────
    let machine_decision = invoke_as(
        &fx,
        "studio.proposal_decide",
        json!({
            "proposal_document_id": third_proposal,
            "decision": "accept",
            "expected_proposal_version": 1,
        }),
        Role::Admin,
        "agent",
        Authority::Internal,
    )
    .await
    .expect_err("a job binding cannot accept its own proposal");
    assert_eq!(machine_decision.status, 403);
    assert_eq!(machine_decision.code, "proposal_decide_requires_human");

    // The AI side has no write lane at all: even with the write scope, the apply handler
    // refuses a machine principal (§8.3, "an AI never writes the timeline directly").
    let machine_apply = invoke_as(
        &fx,
        "studio.timeline_apply",
        json!({
            "document_id": timeline_id,
            "expected_version": 4,
            "patch": [{
                "op": "replace",
                "path": "/tracks/0/clips/0/volume",
                "value": 0.1,
            }],
        }),
        Role::Admin,
        "agent",
        Authority::Internal,
    )
    .await
    .expect_err("a job binding cannot apply the timeline");
    assert_eq!(machine_apply.status, 403);
    assert_eq!(machine_apply.code, "timeline_apply_requires_human");
    assert_eq!(timeline(&fx, timeline_id).await["version"], 4);

    let hits = stub.hits();
    let human_propose = human(
        &fx,
        "studio.propose",
        json!({
            "document_id": timeline_id,
            "base_version": 4,
            "intent": "a human trying to spend the model budget",
        }),
    )
    .await
    .expect_err("studio:propose is a machine scope");
    assert_eq!(human_propose.status, 403);
    assert_eq!(
        stub.hits(),
        hits,
        "a refused proposal never reaches the model"
    );

    support::unset_env(INFERENCE_ENV);
}
