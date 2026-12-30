//! What request bodies may take in this process, over the real routes: each body is measured
//! before it is parsed, all of them together stay inside the pools of
//! `conveyor_api::memory`, and what a request claimed is free again once it has ended.

use crate::{support, watched_body};

use std::convert::Infallible;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use axum::body::{Body, Bytes};
use conveyor_api::memory::{Claim, Holder, Pool, RequestMemory};
use serde_json::{Value, json};
use tokio::io::AsyncWriteExt as _;
use tokio_stream::StreamExt as _;
use uuid::Uuid;

const MIB: usize = 1024 * 1024;

/// What the smallest request with a body claims.
const FLOOR: usize = 64 * 1024;

const INVOKE: &str = "/api/actions/departments.create/invocations";

const POOLS: [Pool; 4] = [Pool::General, Pool::Spare, Pool::Jobs, Pool::Control];

const ALICE: [(&str, &str); 2] = [
    ("authorization", "Bearer dev:alice"),
    ("content-type", "application/json"),
];

/// A body of `parts` parts of one byte that then stays open, and whether it was asked for.
fn unfinished(parts: usize) -> (Body, Arc<AtomicBool>) {
    let polled = Arc::new(AtomicBool::new(false));
    let seen = Arc::clone(&polled);
    let parts = (0..parts).map(move |_| {
        seen.store(true, Ordering::SeqCst);
        Ok::<_, Infallible>(Bytes::from_static(b" "))
    });
    let body = tokio_stream::iter(parts).chain(tokio_stream::pending());
    (Body::from_stream(body), polled)
}

struct Fixture {
    pg: support::Pg,
    running: support::Running,
    seeded: support::Seeded,
}

async fn fixture() -> Fixture {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    Fixture {
        pg,
        running,
        seeded,
    }
}

impl Fixture {
    async fn post(&self, path: &str, token: &str, body: String) -> reqwest::Response {
        reqwest::Client::new()
            .post(format!("{}{path}", self.running.base()))
            .header("authorization", format!("Bearer {token}"))
            .header("accept", "application/json, text/event-stream")
            .header("content-type", "application/json")
            .body(body)
            .send()
            .await
            .expect("the route answers")
    }

    fn used(&self) -> usize {
        let memory = &self.running.state.memory;
        memory.used(Pool::General) + memory.used(Pool::Spare)
    }

    /// Claim all of the general pool for two other tenants.
    fn fill(&self) -> Vec<Claim> {
        self.hold(&[(Pool::General, 1, 512), (Pool::General, 2, 128)])
    }

    /// Claim the spare pool as well.
    fn fill_spare(&self) -> Vec<Claim> {
        self.hold(&[(Pool::Spare, 1, 16), (Pool::Spare, 2, 16)])
    }

    fn hold(&self, claims: &[(Pool, u128, usize)]) -> Vec<Claim> {
        let memory = &self.running.state.memory;
        claims
            .iter()
            .map(|(pool, tenant, mib)| {
                memory
                    .hold(*pool, Holder::Tenant(Uuid::from_u128(*tenant)), mib * MIB)
                    .expect("there is room")
            })
            .collect()
    }

    /// A bound telegram route whose caller presents `gateway`.
    async fn channel_binding(&self) -> Uuid {
        let tenant = self.seeded.tenant;
        let mut tx = conveyor_store::begin_scoped(&self.pg.owner, tenant)
            .await
            .expect("scope");
        for (name, value) in [("bot", "123:token"), ("incoming", "gateway")] {
            conveyor_store::secret::create_secret_tx(
                &mut tx,
                tenant,
                name,
                value.as_bytes(),
                "tenant",
            )
            .await
            .expect("a secret");
        }
        let binding = conveyor_store::channel::upsert_binding_tx(
            &mut tx,
            tenant,
            &conveyor_store::channel::NewChannelBinding {
                channel_kind: "telegram".to_owned(),
                route_key: "default".to_owned(),
                config: json!({
                    "chat_id": "1",
                    "bot_token_secret": "bot",
                    "incoming_secret": "incoming",
                    "senders": {},
                }),
                active: true,
            },
        )
        .await
        .expect("bind the telegram route");
        conveyor_store::channel::ensure_service_account_tx(&mut tx, tenant, "telegram")
            .await
            .expect("provision the connector identity");
        tx.commit().await.expect("commit");
        binding.id
    }

    /// Wait until `done` accepts what is claimed. A claim ends with its request, which can be
    /// just after the client has the answer.
    async fn wait_for(&self, what: &str, done: impl Fn(usize) -> bool) {
        for _ in 0..200 {
            if done(self.used()) {
                return;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        panic!("{what}: {} bytes are claimed", self.used());
    }
}

/// `count` small objects: a few bytes each on the wire, and far more once parsed.
fn small_objects(count: usize) -> String {
    vec![r#"{"":0}"#; count].join(",")
}

/// An invocation that is small on the wire and takes several megabytes once parsed.
fn medium_invocation() -> String {
    format!(r#"{{"input":{{"name":[{}]}}}}"#, small_objects(20_000))
}

async fn assert_overloaded(response: reqwest::Response) {
    assert_eq!(response.status().as_u16(), 503);
    assert_eq!(response.headers()["retry-after"], "5");
    assert_eq!(
        response.headers()["content-type"],
        "application/problem+json"
    );
    let body: Value = response.json().await.expect("a problem");
    assert_eq!(body["type"], "overloaded", "{body}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn every_json_route_measures_its_body() {
    let fixture = fixture().await;
    sqlx::query(
        "INSERT INTO platform_admin (user_id)
         SELECT id FROM app_user WHERE oidc_subject = 'dev:alice'
         ON CONFLICT (user_id) DO NOTHING",
    )
    .execute(&fixture.pg.owner)
    .await
    .expect("grant platform_admin");
    let id = Uuid::from_u128(7);
    let body = format!("[{}]", small_objects(400_000));
    for path in [
        "/api/copilot/conversations".to_owned(),
        format!("/api/copilot/conversations/{id}/ask"),
        format!("/api/copilot/conversations/{id}/turns"),
        format!("/api/copilot/conversations/{id}/surface/actions"),
        "/api/platform/tenants".to_owned(),
        format!("/api/platform/tenants/{id}/invite-admin"),
        format!("/api/authoring/intakes/{id}/sources/{id}/promote"),
    ] {
        let response = fixture.post(&path, "dev:alice", body.clone()).await;
        let status = response.status().as_u16();
        let answer: Value = response.json().await.expect("a problem");
        assert_eq!(status, 422, "{path}: {answer}");
        assert_eq!(
            answer["detail"], "the body holds too many values",
            "{path}: {answer}"
        );
    }
    fixture
        .wait_for("after the refusals", |used| used == 0)
        .await;
}

/// 250,000 cells, each with a value, a formula and a format, through the action route.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_largest_workbook_is_admitted() {
    let fixture = fixture().await;
    let row = |cells: usize| {
        let cell = r#"{"v":"1","f":"A1","fmt":"decimal"}"#;
        format!("[{}]", vec![cell; cells].join(","))
    };
    let (long, short) = (row(3), row(2));
    let mut rows = vec![long.as_str(); 50_000];
    rows.extend(vec![short.as_str(); 50_000]);
    let body = format!(
        r#"{{"input":{{"workbook":{{"sheets":[{{"name":"S","rows":[{}]}}]}}}}}}"#,
        rows.join(",")
    );
    let started = std::time::Instant::now();
    let response = fixture
        .post("/api/actions/sheets.export/invocations", "dev:alice", body)
        .await;
    let status = response.status().as_u16();
    let answer: Value = response.json().await.expect("a JSON answer");
    println!("sheets.export answered {status} in {:?}", started.elapsed());
    assert_eq!(
        status, 200,
        "{} {} {}",
        answer["type"], answer["detail"], answer["errors"]
    );
    fixture.wait_for("after the export", |used| used == 0).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_mcp_message_is_read_up_to_the_transport_limit() {
    let fixture = fixture().await;
    let mut mcp = support::Mcp::connect(&fixture.running, "dev:alice").await;
    let limit = conveyor_actions::mcp::MAX_BODY_BYTES;
    let answer = mcp
        .raw(
            "tools/call",
            json!({"name": "departments_create", "arguments": {"name": "a".repeat(limit - 1024)}}),
        )
        .await;
    assert_eq!(answer["jsonrpc"], "2.0");
    assert!(answer["id"].is_number());

    let response = fixture
        .post("/mcp", "dev:alice", " ".repeat(limit + 1))
        .await;
    assert_eq!(response.status().as_u16(), 413);
}

/// The session outlives its requests, and keeps nothing of them claimed.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_open_mcp_session_claims_nothing() {
    let fixture = fixture().await;
    let mut mcp = support::Mcp::connect(&fixture.running, "dev:alice").await;
    fixture.wait_for("after initialize", |used| used == 0).await;
    mcp.list_tools().await;
    fixture.wait_for("after tools/list", |used| used == 0).await;
    let answer = mcp
        .raw(
            "tools/call",
            json!({"name": "departments_create", "arguments": {"name": 7}}),
        )
        .await;
    assert_eq!(answer["jsonrpc"], "2.0");
    fixture
        .wait_for("after a refused call", |used| used == 0)
        .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_request_without_room_is_answered_with_retry_after() {
    let fixture = fixture().await;
    let general = fixture.fill();
    assert_overloaded(fixture.post(INVOKE, "dev:alice", medium_invocation()).await).await;
    let message = format!(
        r#"{{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{{"arguments":[{}]}}}}"#,
        small_objects(20_000)
    );
    assert_overloaded(fixture.post("/mcp", "dev:alice", message).await).await;

    // A small request still has the spare pool.
    let small = r#"{"input":{"name":7}}"#.to_owned();
    let response = fixture.post(INVOKE, "dev:alice", small.clone()).await;
    assert_eq!(response.status().as_u16(), 422);
    let spare = fixture.fill_spare();
    assert_overloaded(fixture.post(INVOKE, "dev:alice", small).await).await;

    // With room again, the same request is judged on its input.
    drop((general, spare));
    let response = fixture.post(INVOKE, "dev:alice", medium_invocation()).await;
    assert_eq!(response.status().as_u16(), 422);
    fixture
        .wait_for("after the answers", |used| used == 0)
        .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_andon_cord_and_sign_in_work_without_room() {
    let fixture = fixture().await;
    let _held = (fixture.fill(), fixture.fill_spare());
    for (action, input) in [
        ("andon.engage", json!({"reason": "no room left"})),
        ("andon.state", json!({})),
        ("andon.release", json!({})),
    ] {
        let (status, body) = fixture
            .running
            .invoke(action, "dev:alice", input, None, None, None)
            .await;
        assert_eq!(status, 200, "{action}: {body}");
    }
    let (status, me) = fixture
        .running
        .http(
            reqwest::Method::GET,
            "/api/me",
            Some("dev:alice"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 200, "{me}");
    let login = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .expect("a client")
        .post(format!(
            "{}/__dev/login?login=alice",
            fixture.running.base()
        ))
        .send()
        .await
        .expect("the route answers");
    assert_eq!(login.status().as_u16(), 303);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn one_tenant_at_its_share_leaves_room_for_another() {
    let fixture = fixture().await;
    let other = support::seed(&fixture.pg, "dev-b", "bob", "Bob").await;
    let _held = fixture
        .running
        .state
        .memory
        .hold(Pool::General, Holder::Tenant(other.tenant_id), 512 * MIB)
        .expect("there is room");
    assert_overloaded(fixture.post(INVOKE, "dev:bob", medium_invocation()).await).await;
    let response = fixture.post(INVOKE, "dev:alice", medium_invocation()).await;
    assert_eq!(response.status().as_u16(), 422);
}

/// The answer to an asynchronous invocation comes first; its room is free when its work ends.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_asynchronous_invocation_keeps_its_claim_until_it_ends() {
    let fixture = fixture().await;
    let mut blocker = fixture.pg.super_pool.begin().await.expect("begin");
    sqlx::query("LOCK TABLE department IN ACCESS EXCLUSIVE MODE")
        .execute(&mut *blocker)
        .await
        .expect("lock the table");
    let (status, body) = fixture
        .running
        .http(
            reqwest::Method::POST,
            INVOKE,
            Some("dev:alice"),
            &[("prefer", "respond-async")],
            Some(json!({"input": {"name": "Operations"}})),
        )
        .await;
    assert_eq!(status, 202, "{body}");
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(fixture.used(), FLOOR, "the job still holds its claim");

    blocker.rollback().await.expect("release the table");
    fixture.wait_for("after the job", |used| used == 0).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_broken_connection_releases_its_claim() {
    let fixture = fixture().await;
    let mut socket = tokio::net::TcpStream::connect(fixture.running.addr)
        .await
        .expect("connect");
    let head = format!(
        "POST {INVOKE} HTTP/1.1\r\nhost: conveyor\r\nauthorization: Bearer dev:alice\r\n\
         content-type: application/json\r\ncontent-length: 5000000\r\n\r\n"
    );
    socket.write_all(head.as_bytes()).await.expect("the head");
    socket
        .write_all(&vec![b' '; 200_000])
        .await
        .expect("a part of the body");
    fixture
        .wait_for("while the body arrives", |used| used >= 200_000)
        .await;
    drop(socket);
    fixture
        .wait_for("after the connection", |used| used == 0)
        .await;
}

/// The gateway sends the update again after a `503`, so nothing is lost.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_channel_update_without_room_is_refused_for_a_retry() {
    let fixture = fixture().await;
    let binding = fixture.channel_binding().await;

    let send = |body: String| {
        reqwest::Client::new()
            .post(format!(
                "{}/api/channels/{}/inbound",
                fixture.running.base(),
                binding
            ))
            .header("x-telegram-bot-api-secret-token", "gateway")
            .body(body)
            .send()
    };
    let update = format!("[{}]", small_objects(20_000));
    let held = fixture.fill();
    assert_overloaded(send(update.clone()).await.expect("the route answers")).await;
    drop(held);
    let response = send(update).await.expect("the route answers");
    assert_eq!(response.status().as_u16(), 200);
}

/// A process with one processor has one worker thread, and a validation never yields.
#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn a_request_is_answered_while_a_large_validation_runs() {
    let fixture = fixture().await;
    let mut branches = vec![json!({"type": "string"}); 1_000];
    branches.push(json!({"type": "integer"}));
    let schema = json!({"items": {"anyOf": branches}});
    let input = json!(vec![1; 100_000]);
    let (started, start) = tokio::sync::oneshot::channel();
    let validation = tokio::spawn(async move {
        started.send(()).expect("the test waits");
        conveyor_actions::validate_input(&schema, &input)
    });
    start.await.expect("the validation starts");
    let response = reqwest::get(format!("{}/health", fixture.running.base()))
        .await
        .expect("the route answers");
    assert_eq!(response.status().as_u16(), 200);
    assert!(!validation.is_finished(), "the request waited for it");
    let errors = validation.await.expect("the validation ends");
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].field, "body");
}

/// Every received part is claimed with what keeping it takes, on top of its bytes.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_body_in_small_parts_is_claimed_by_its_parts() {
    const PARTS: usize = 5_000;
    let fixture = fixture().await;
    let state = fixture.running.state.clone();
    let request = tokio::spawn(async move {
        let (body, _) = unfinished(PARTS);
        watched_body::post(&state, INVOKE, &ALICE, body).await
    });
    fixture
        .wait_for("while the body is open", |used| used == PARTS * 97)
        .await;
    request.abort();
    fixture
        .wait_for("after the request", |used| used == 0)
        .await;

    // Within the byte limit of the andon cord, and past its share of memory.
    let parts = vec![Ok::<_, Infallible>(Bytes::from_static(b" ")); 12_000];
    let (status, answer) = watched_body::post(
        &fixture.running.state,
        "/api/actions/andon.engage/invocations",
        &ALICE,
        Body::from_stream(tokio_stream::iter(parts)),
    )
    .await;
    assert_eq!(status, 422, "{answer}");
    assert_eq!(
        answer["detail"], "the request takes more memory than one request may take",
        "{answer}"
    );
    assert_eq!(fixture.running.state.memory.used(Pool::Control), 0);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_caller_without_a_credential_is_refused_while_its_body_is_open() {
    let fixture = fixture().await;
    let binding = fixture.channel_binding().await;
    let runtime_url = fixture.pg.runtime_url.clone();
    let owner_url = fixture.pg.owner_url.clone();
    let config = conveyor_api::Config::from_lookup(move |key| match key {
        "DATABASE_URL" | "DATABASE_LISTEN_URL" => Some(runtime_url.clone()),
        "DATABASE_MIGRATE_URL" => Some(owner_url.clone()),
        "CONVEYOR_DEV_AUTH" | "CONVEYOR_SIGNUP_ENABLED" => Some("1".into()),
        "CONVEYOR_SIGNUP_APPROVER_IDS" => Some("4242".into()),
        "CONVEYOR_SIGNUP_INTAKE_ISSUER" | "CONVEYOR_SIGNUP_DECIDER_ISSUER" => {
            Some("https://auth.example/realms/secure-apps".into())
        }
        "CONVEYOR_JOB_TOKEN_KEY" => Some("07".repeat(32)),
        "BIND_ADDR" => Some("127.0.0.1:0".into()),
        "APP_KEY" => Some("conveyor".into()),
        _ => None,
    })
    .expect("test config");
    let state = conveyor_api::AppState::connect(config)
        .await
        .expect("the app state");
    let id = Uuid::from_u128(7);
    for (path, expected) in [
        (format!("/api/jobs/{id}/outputs/report.txt"), 403),
        (format!("/api/channels/{binding}/inbound"), 401),
        ("/api/signup-approvals/intake".to_owned(), 401),
        (format!("/api/signup-approvals/{id}/telegram-decision"), 401),
    ] {
        let (body, polled) = unfinished(1_000);
        let answer = tokio::time::timeout(
            Duration::from_secs(20),
            watched_body::post(&state, &path, &[], body),
        );
        let (status, answer) = answer.await.expect("answered while the body is open");
        assert_eq!(status, expected, "{path}: {answer}");
        assert!(!polled.load(Ordering::SeqCst), "{path}: the body was read");
        for pool in POOLS {
            assert_eq!(state.memory.used(pool), 0, "{path}: {pool:?}");
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_body_that_arrives_too_slowly_is_answered_with_408() {
    let fixture = fixture().await;
    let mut state = fixture.running.state.clone();
    let long = Duration::from_secs(60);

    // Silent after its first part.
    state.memory = Arc::new(RequestMemory::with_times(Duration::from_millis(200), long));
    let (silent, polled) = unfinished(1);
    let (status, answer) = watched_body::post(&state, INVOKE, &ALICE, silent).await;
    assert_eq!(status, 408, "{answer}");
    assert_eq!(answer["type"], "request_timeout", "{answer}");
    assert!(polled.load(Ordering::SeqCst));
    assert_eq!(state.memory.used(Pool::General), 0);

    // Never silent for long, but one byte at a time.
    state.memory = Arc::new(RequestMemory::with_times(long, Duration::from_millis(200)));
    let parts = std::iter::repeat_with(|| Ok::<_, Infallible>(Bytes::from_static(b" ")));
    let slow = tokio_stream::iter(parts).throttle(Duration::from_millis(20));
    let (status, answer) =
        watched_body::post(&state, INVOKE, &ALICE, Body::from_stream(slow)).await;
    assert_eq!(status, 408, "{answer}");
    assert_eq!(answer["type"], "request_timeout", "{answer}");
    assert_eq!(state.memory.used(Pool::General), 0);
}

/// A file past the limit of one call gets the answer that names the reason.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_body_over_the_limit_of_its_action_is_answered_with_413() {
    const PIECE: usize = 64 * 1024;
    let fixture = fixture().await;
    for (action, limit) in [
        ("departments.create", 16 * MIB),
        (
            "documents.create",
            conveyor_actions::documents::MAX_DOCUMENT_CREATE_BODY_BYTES,
        ),
    ] {
        let pieces =
            (0..limit / PIECE + 1).map(|_| Ok::<_, Infallible>(Bytes::from_static(&[b' '; PIECE])));
        let (status, answer) = watched_body::post(
            &fixture.running.state,
            &format!("/api/actions/{action}/invocations"),
            &ALICE,
            Body::from_stream(tokio_stream::iter(pieces)),
        )
        .await;
        assert_eq!(status, 413, "{action}: {answer}");
        assert_eq!(answer["type"], "payload_too_large", "{action}: {answer}");
    }
}
