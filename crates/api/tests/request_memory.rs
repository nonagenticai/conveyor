//! What request bodies may take in this process, over the real routes: each body is measured
//! before it is parsed, all of them together stay inside the pools of
//! `conveyor_api::memory`, and what a request claimed is free again once it has ended.

use crate::{support, watched_body};

use std::convert::Infallible;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use axum::body::{Body, Bytes};
use conveyor_actions::spec::LargeValidations;
use conveyor_api::memory::{Claim, Holder, Pool, RequestMemory};
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio_stream::StreamExt as _;
use uuid::Uuid;

const MIB: usize = 1024 * 1024;

/// What the smallest request with a body claims.
const FLOOR: usize = 64 * 1024;

const INVOKE: &str = "/api/actions/departments.create/invocations";

/// Two actions, the limit of their body, and what else the answer to a longer one names.
const LIMITS: [(&str, usize, &str); 2] = [
    ("departments.create", 16 * MIB, "limit"),
    (
        "documents.create",
        conveyor_actions::documents::CreateLimit::DEFAULT.body_bytes(),
        "a file of at most 120 MiB",
    ),
];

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

/// Longer than any test takes.
const LONG: Duration = Duration::from_secs(600);

/// The books of a process whose clocks all run longer than a test, so that a body ends only when
/// its client ends it.
fn patient() -> RequestMemory {
    RequestMemory::with_times(LONG, LONG)
        .with_reservation(LONG)
        .with_discard(LONG, LONG)
}

struct Fixture {
    pg: support::Pg,
    running: support::Running,
    seeded: support::Seeded,
}

async fn fixture() -> Fixture {
    fixture_with(RequestMemory::default()).await
}

async fn fixture_with(memory: RequestMemory) -> Fixture {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let mut state = conveyor_api::AppState::connect(support::config(&pg))
        .await
        .expect("AppState");
    state.memory = Arc::new(memory);
    let running = support::Running::start_with_state(state).await;
    Fixture {
        pg,
        running,
        seeded,
    }
}

impl Fixture {
    async fn post(&self, path: &str, token: &str, body: String) -> reqwest::Response {
        self.send(reqwest::Method::POST, path, token, body).await
    }

    async fn send(
        &self,
        method: reqwest::Method,
        path: &str,
        token: &str,
        body: String,
    ) -> reqwest::Response {
        reqwest::Client::new()
            .request(method, format!("{}{path}", self.running.base()))
            .header("authorization", format!("Bearer {token}"))
            .header("accept", "application/json, text/event-stream")
            .header("content-type", "application/json")
            .body(body)
            .send()
            .await
            .expect("the route answers")
    }

    /// The answer to a request that declares a body of `length` bytes and sends none of it. A route
    /// that waits for the body does not answer in this time.
    async fn answer_before_the_body(&self, path: &str, length: usize) -> (String, Value) {
        let mut socket = tokio::net::TcpStream::connect(self.running.addr)
            .await
            .expect("connect");
        let head = format!(
            "POST {path} HTTP/1.1\r\nhost: conveyor\r\nauthorization: Bearer dev:alice\r\n\
             content-type: application/json\r\ncontent-length: {length}\r\n\
             connection: close\r\n\r\n"
        );
        socket.write_all(head.as_bytes()).await.expect("the head");
        let mut answer = String::new();
        tokio::time::timeout(Duration::from_secs(20), socket.read_to_string(&mut answer))
            .await
            .expect("answered before the body")
            .expect("the answer");
        let (head, body) = answer.split_once("\r\n\r\n").expect("a head and a body");
        let body = serde_json::from_str(body).expect("a problem");
        (head.to_ascii_lowercase(), body)
    }

    /// Lock the table `department`, so that a call that creates one runs until this ends.
    async fn lock_departments(&self) -> sqlx::Transaction<'static, sqlx::Postgres> {
        let mut blocker = self.pg.super_pool.begin().await.expect("begin");
        sqlx::query("LOCK TABLE department IN ACCESS EXCLUSIVE MODE")
            .execute(&mut *blocker)
            .await
            .expect("lock the table");
        blocker
    }

    /// Wait until a statement waits for the table `department`, which the test has locked.
    async fn wait_for_the_locked_table(&self) {
        for _ in 0..200 {
            let waiting: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM pg_locks
                 WHERE NOT granted AND relation = 'department'::regclass
                   AND database = (SELECT oid FROM pg_database WHERE datname = current_database()))",
            )
            .fetch_one(&self.pg.super_pool)
            .await
            .expect("read the locks");
            if waiting {
                return;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        panic!("no statement waits for the table");
    }

    fn used(&self) -> usize {
        used(&self.running.state.memory)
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
        hold(&self.running.state.memory, claims)
    }

    async fn grant_platform_admin(&self) {
        sqlx::query(
            "INSERT INTO platform_admin (user_id)
             SELECT id FROM app_user WHERE oidc_subject = 'dev:alice'
             ON CONFLICT (user_id) DO NOTHING",
        )
        .execute(&self.pg.owner)
        .await
        .expect("grant platform_admin");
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
        wait_until(&self.running.state.memory, what, done).await;
    }
}

/// Claim this many MiB of a pool for each of these tenants.
fn hold(memory: &Arc<RequestMemory>, claims: &[(Pool, u128, usize)]) -> Vec<Claim> {
    claims
        .iter()
        .map(|(pool, tenant, mib)| {
            memory
                .hold(*pool, Holder::Tenant(Uuid::from_u128(*tenant)), mib * MIB)
                .expect("there is room")
        })
        .collect()
}

fn used(memory: &RequestMemory) -> usize {
    memory.used(Pool::General) + memory.used(Pool::Spare)
}

/// [`Fixture::wait_for`] on the books of another state.
async fn wait_until(memory: &RequestMemory, what: &str, done: impl Fn(usize) -> bool) {
    for _ in 0..200 {
        if done(used(memory)) {
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("{what}: {} bytes are claimed", used(memory));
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

/// @verify=REQMEM.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn every_json_route_measures_its_body() {
    let fixture = fixture().await;
    fixture.grant_platform_admin().await;
    let id = Uuid::from_u128(7);
    let body = format!("[{}]", small_objects(400_000));
    let post = reqwest::Method::POST;
    let patch = reqwest::Method::PATCH;
    for (method, path) in [
        (&post, "/api/copilot/conversations".to_owned()),
        (&post, format!("/api/copilot/conversations/{id}/ask")),
        (&post, format!("/api/copilot/conversations/{id}/turns")),
        (
            &post,
            format!("/api/copilot/conversations/{id}/surface/actions"),
        ),
        (&post, "/api/platform/tenants".to_owned()),
        (&post, format!("/api/platform/tenants/{id}/invite-admin")),
        (&post, format!("/api/platform/tenants/{id}/invites")),
        (&patch, format!("/api/platform/tenants/{id}/members/{id}")),
        (
            &post,
            format!("/api/authoring/intakes/{id}/sources/{id}/promote"),
        ),
    ] {
        let response = fixture
            .send(method.clone(), &path, "dev:alice", body.clone())
            .await;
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

/// Two workbooks of 250,000 cells, each with a value, a formula and a format, through the action
/// route. The first one fits in a file and is exported. The second one has the costliest values;
/// it is parsed, validated and run, and only the size of its file refuses it.
///
/// @verify=REQMEM.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_largest_workbook_is_admitted() {
    let fixture = fixture().await;
    let row = |cell: &str, cells: usize| format!("[{}]", vec![cell; cells].join(","));
    let body = |rows: &[&str]| {
        format!(
            r#"{{"input":{{"as":"document","workbook":{{"sheets":[{{"name":"S","rows":[{}]}}]}}}}}}"#,
            rows.join(",")
        )
    };
    let number = row(r#"{"v":1,"f":"A1","fmt":"decimal"}"#, 100);
    let text = r#"{"v":"1","f":"A1","fmt":"decimal"}"#;
    let (long, short) = (row(text, 3), row(text, 2));
    let mut costliest = vec![long.as_str(); 50_000];
    costliest.extend(vec![short.as_str(); 50_000]);
    for (body, expected, code) in [
        (body(&vec![number.as_str(); 2_500]), 200, Value::Null),
        (body(&costliest), 422, json!("package_too_large")),
    ] {
        let started = std::time::Instant::now();
        let response = fixture
            .post("/api/actions/sheets.export/invocations", "dev:alice", body)
            .await;
        let status = response.status().as_u16();
        let answer: Value = response.json().await.expect("a JSON answer");
        println!("sheets.export answered {status} in {:?}", started.elapsed());
        assert_eq!(
            status, expected,
            "{} {} {}",
            answer["type"], answer["detail"], answer["errors"]
        );
        assert_eq!(answer["errors"][0]["code"], code, "{}", answer["errors"]);
        fixture.wait_for("after the export", |used| used == 0).await;
    }
}

/// @verify=REQMEM.7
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

    let (status, answer) = watched_body::post(
        &fixture.running.state,
        "/mcp",
        &ALICE,
        " ".repeat(limit + 1).into(),
    )
    .await;
    assert_eq!(status, 413, "{answer}");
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

    // The same books do show a message that is still arriving.
    let state = fixture.running.state.clone();
    let message =
        tokio::spawn(
            async move { watched_body::post(&state, "/mcp", &ALICE, unfinished(1).0).await },
        );
    fixture
        .wait_for("while a message arrives", |used| used >= FLOOR)
        .await;
    message.abort();
    fixture
        .wait_for("after the message", |used| used == 0)
        .await;
}

/// @verify=REQMEM.26
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_mcp_call_holds_its_claim_while_it_runs() {
    let fixture = fixture().await;
    let mut mcp = support::Mcp::connect(&fixture.running, "dev:alice").await;
    fixture.wait_for("after initialize", |used| used == 0).await;
    let blocker = fixture.lock_departments().await;
    let call = tokio::spawn(async move {
        mcp.call("departments_create", json!({"name": "Operations"}), None)
            .await
    });
    fixture.wait_for_the_locked_table().await;
    assert_eq!(fixture.used(), FLOOR, "the running call holds its claim");

    blocker.rollback().await.expect("release the table");
    let answer = call.await.expect("the call ends");
    assert_eq!(answer["isError"], false, "{answer}");
    fixture.wait_for("after the call", |used| used == 0).await;
}

/// @verify=REQMEM.10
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

/// @verify=REQMEM.12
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

/// @verify=REQMEM.11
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
///
/// @verify=REQMEM.13
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_asynchronous_invocation_keeps_its_claim_until_it_ends() {
    let fixture = fixture().await;
    let blocker = fixture.lock_departments().await;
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
    fixture.wait_for_the_locked_table().await;
    assert_eq!(fixture.used(), FLOOR, "the job still holds its claim");

    blocker.rollback().await.expect("release the table");
    fixture.wait_for("after the job", |used| used == 0).await;
}

/// @verify=REQMEM.14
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
///
/// @verify=REQMEM.15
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
///
/// @verify=REQMEM.18
#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn a_request_is_answered_while_a_large_validation_runs() {
    let fixture = fixture().await;
    let schema = json!({"items": {"type": "string"}});
    let mut input = vec![json!("a"); 300_000];
    input.push(json!(1));
    let input = Value::Array(input);
    // It has started, and cannot end before the turn is free: how long it takes does not matter.
    // The turn is this test's own, so no other test waits for it.
    static VALIDATIONS: LargeValidations = LargeValidations::idle();
    let turn = VALIDATIONS.hold_turn();
    let (started, start) = tokio::sync::oneshot::channel();
    let validation = tokio::spawn(async move {
        started.send(()).expect("the test waits");
        VALIDATIONS.validate_input(&schema, &input)
    });
    start.await.expect("the validation starts");
    let health = reqwest::get(format!("{}/health", fixture.running.base()));
    let response = tokio::time::timeout(Duration::from_secs(60), health)
        .await
        .expect("answered while the validation is in progress")
        .expect("the route answers");
    assert_eq!(response.status().as_u16(), 200);
    assert!(!validation.is_finished(), "the request waited for it");
    drop(turn);
    let errors = validation.await.expect("the validation ends");
    assert_eq!(errors.len(), 1);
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

/// @verify=REQMEM.16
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
            watched_body::post(&state, &path, &[("content-length", "4000")], body),
        );
        let (status, answer) = answer.await.expect("answered while the body is open");
        assert_eq!(status, expected, "{path}: {answer}");
        assert!(!polled.load(Ordering::SeqCst), "{path}: the body was read");
        for pool in POOLS {
            assert_eq!(state.memory.used(pool), 0, "{path}: {pool:?}");
        }
    }
}

/// @verify=REQMEM.17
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
///
/// @verify=REQMEM.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_body_over_the_limit_of_its_action_is_answered_with_413() {
    const PIECE: usize = 64 * 1024;
    let fixture = fixture().await;
    for (action, limit, named) in LIMITS {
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
        let detail = answer["detail"].as_str().unwrap_or_default();
        assert!(detail.contains(&format!("{limit} bytes")), "{answer}");
        assert!(detail.contains(named), "{answer}");
    }
}

/// The routes on which an operator decides a signup take a small body.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_signup_decision_has_a_small_body_limit() {
    let fixture = fixture().await;
    fixture.grant_platform_admin().await;
    let id = Uuid::from_u128(7);
    for route in ["approve", "removal", "resolve"] {
        let path = format!("/api/signup-approvals/{id}/{route}");
        let body = " ".repeat(128 * 1024 + 1);
        let response = fixture.post(&path, "dev:alice", body).await;
        let status = response.status().as_u16();
        let answer: Value = response.json().await.expect("a problem");
        assert_eq!(status, 413, "{route}: {answer}");
        assert_eq!(answer["type"], "payload_too_large", "{route}: {answer}");
    }
    fixture
        .wait_for("after the refusals", |used| used == 0)
        .await;
}

/// @verify=REQMEM.20
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_declared_length_over_the_limit_is_refused_before_the_body() {
    let fixture = fixture().await;
    for (action, limit, named) in LIMITS {
        let path = format!("/api/actions/{action}/invocations");
        let (head, answer) = fixture.answer_before_the_body(&path, limit + 1).await;
        assert!(head.starts_with("http/1.1 413 "), "{action}: {head}");
        assert_eq!(answer["type"], "payload_too_large", "{action}: {answer}");
        let detail = answer["detail"].as_str().unwrap_or_default();
        assert!(detail.contains(&format!("{limit} bytes")), "{answer}");
        assert!(detail.contains(named), "{answer}");
    }
    fixture
        .wait_for("after the refusals", |used| used == 0)
        .await;
}

/// @verify=REQMEM.21
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_declared_length_without_room_is_refused_before_the_body() {
    let fixture = fixture().await;
    let _held = fixture.fill();
    let held = fixture.used();
    let (head, answer) = fixture.answer_before_the_body(INVOKE, 5_000_000).await;
    assert!(head.starts_with("http/1.1 503 "), "{head}");
    assert!(head.contains("retry-after: 5"), "{head}");
    assert_eq!(answer["type"], "overloaded", "{answer}");
    fixture
        .wait_for("after the refusal", |used| used == held)
        .await;
}

/// @verify=REQMEM.22
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_declared_length_is_claimed_once_and_what_arrives_is_counted() {
    let fixture = fixture().await;
    let mut state = fixture.running.state.clone();
    let long = Duration::from_secs(600);
    state.memory = Arc::new(RequestMemory::default().with_reservation(long));
    for (declared, parts, claimed) in [("4194304", 1, 12 * MIB), ("10", 5_000, 5_000 * 97)] {
        let state = state.clone();
        let memory = state.memory.clone();
        let request = tokio::spawn(async move {
            let mut headers = ALICE.to_vec();
            headers.push(("content-length", declared));
            watched_body::post(&state, INVOKE, &headers, unfinished(parts).0).await
        });
        let what = format!("{declared} bytes are declared");
        wait_until(&memory, &what, |used| used == claimed).await;
        request.abort();
        wait_until(&memory, "after the request", |used| used == 0).await;
    }

    // Three times this body fits in what is left of the share, and six times does not.
    let _held = fixture
        .running
        .state
        .memory
        .hold(
            Pool::General,
            Holder::Tenant(fixture.seeded.tenant_id),
            504 * MIB,
        )
        .expect("there is room");
    let body = format!(r#"{{"input":{{"name":7}}}}{}"#, " ".repeat(2 * MIB));
    let response = fixture.post(INVOKE, "dev:alice", body).await;
    assert_eq!(response.status().as_u16(), 422);
}

/// @verify=REQMEM.23
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_slow_body_gives_its_reservation_back() {
    let fixture = fixture().await;
    let mut state = fixture.running.state.clone();
    let time = Duration::from_secs(5);
    state.memory = Arc::new(RequestMemory::default().with_reservation(time));
    let memory = state.memory.clone();
    let (part, parts) = tokio::sync::mpsc::channel::<Bytes>(1);
    let parts = tokio_stream::wrappers::ReceiverStream::new(parts).map(Ok::<_, Infallible>);
    let request = tokio::spawn(async move {
        let mut headers = ALICE.to_vec();
        headers.push(("content-length", "4194304"));
        watched_body::post(&state, INVOKE, &headers, Body::from_stream(parts)).await
    });
    part.send(Bytes::from_static(b" ")).await.expect("a part");
    wait_until(&memory, "with the reservation", |used| used == 12 * MIB).await;
    wait_until(&memory, "after the reservation", |used| used == FLOOR).await;
    assert!(!request.is_finished(), "the body may go on");

    let more = Bytes::from(vec![b' '; MIB]);
    part.send(more).await.expect("the body goes on");
    let arrived = 1 + MIB + 2 * 96;
    wait_until(&memory, "with more of the body", |used| used == arrived).await;
    drop(part);
    let (status, answer) = request.await.expect("the request ends");
    assert_eq!(status, 422, "{answer}");
    assert_eq!(used(&memory), 0);
}

/// @verify=REQMEM.28
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_reservations_of_one_tenant_leave_room_for_another() {
    let fixture = fixture().await;
    let mut state = fixture.running.state.clone();
    let long = Duration::from_secs(600);
    state.memory = Arc::new(RequestMemory::default().with_reservation(long));
    let memory = state.memory.clone();
    let (more, open): (Vec<_>, Vec<_>) = (0..4)
        .map(|_| tokio::sync::mpsc::channel::<Bytes>(1))
        .unzip();
    let requests: Vec<_> = open
        .into_iter()
        .map(|parts| {
            let state = state.clone();
            let parts = tokio_stream::wrappers::ReceiverStream::new(parts).map(Ok::<_, Infallible>);
            tokio::spawn(async move {
                let mut headers = ALICE.to_vec();
                headers.push(("content-length", "104857600"));
                let path = "/api/actions/documents.create/invocations";
                watched_body::post(&state, path, &headers, Body::from_stream(parts)).await
            })
        })
        .collect();
    for upload in &more {
        let part = Bytes::from_static(b" ");
        upload.send(part).await.expect("a part");
    }
    // One has all that a tenant may reserve, and the others claim what has arrived.
    let claimed = 16 * MIB + 3 + 3 * FLOOR;
    wait_until(&memory, "with four uploads", |used| used == claimed).await;
    let other = Holder::Tenant(Uuid::from_u128(1));
    assert!(memory.hold(Pool::General, other, 512 * MIB).is_some());
    // Each goes on, and what it claims grows by what arrives.
    for upload in &more {
        let part = Bytes::from(vec![b' '; 2 * MIB]);
        upload.send(part).await.expect("the upload goes on");
    }
    // Three times the first and its reservation, and once each of the others.
    let claimed = 16 * MIB + 3 * (1 + 2 * MIB) + 3 * (1 + 2 * MIB + 2 * 96);
    wait_until(&memory, "with more of each", |used| used == claimed).await;
    for request in requests {
        assert!(!request.is_finished(), "an upload without a reservation");
        request.abort();
    }
    wait_until(&memory, "after the uploads", |used| used == 0).await;
}

/// The client sends its whole body before it reads the answer.
///
/// @verify=REQMEM.29
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_client_that_is_still_sending_gets_the_early_answer() {
    let fixture = fixture_with(patient()).await;
    let response = fixture
        .post(INVOKE, "dev:alice", " ".repeat(16 * MIB + 1))
        .await;
    assert_eq!(response.status().as_u16(), 413);
    let answer: Value = response.json().await.expect("a problem");
    assert_eq!(answer["type"], "payload_too_large", "{answer}");

    let held = fixture.fill();
    let response = fixture.post(INVOKE, "dev:alice", " ".repeat(8 * MIB)).await;
    assert_overloaded(response).await;

    // Here the room runs out while the body arrives, because its length is not declared.
    drop(held);
    let _held = fixture.hold(&[(Pool::General, 1, 512), (Pool::General, 2, 125)]);
    let mut socket = tokio::net::TcpStream::connect(fixture.running.addr)
        .await
        .expect("connect");
    let head = format!(
        "POST {INVOKE} HTTP/1.1\r\nhost: conveyor\r\nauthorization: Bearer dev:alice\r\n\
         content-type: application/json\r\ntransfer-encoding: chunked\r\n\
         connection: close\r\n\r\n"
    );
    socket.write_all(head.as_bytes()).await.expect("the head");
    let part = format!("{MIB:x}\r\n{}\r\n", " ".repeat(MIB));
    for _ in 0..12 {
        let sent = socket.write_all(part.as_bytes()).await;
        sent.expect("the connection stays open");
    }
    socket.write_all(b"0\r\n\r\n").await.expect("the end");
    let mut answer = String::new();
    tokio::time::timeout(Duration::from_secs(20), socket.read_to_string(&mut answer))
        .await
        .expect("answered in time")
        .expect("the answer");
    assert!(answer.starts_with("HTTP/1.1 503"), "{answer}");
    assert!(answer.contains("overloaded"), "{answer}");
}

/// What a refused body has claimed is free before its client has stopped sending.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_refused_body_claims_nothing_while_it_goes_on() {
    let fixture = fixture_with(patient()).await;
    let state = fixture.running.state.clone();
    let _held = fixture.hold(&[(Pool::General, 1, 512), (Pool::General, 2, 125)]);
    let before = fixture.used();
    let (part, parts) = tokio::sync::mpsc::channel::<Bytes>(1);
    let parts = tokio_stream::wrappers::ReceiverStream::new(parts).map(Ok::<_, Infallible>);
    let request = tokio::spawn(async move {
        watched_body::post(&state, INVOKE, &ALICE, Body::from_stream(parts)).await
    });
    // The first two fit, and the third does not.
    for _ in 0..2 {
        let bytes = Bytes::from(vec![b' '; MIB + MIB / 4]);
        part.send(bytes).await.expect("the body arrives");
    }
    fixture
        .wait_for("with a part of the body", |used| used > before + 2 * MIB)
        .await;
    let bytes = Bytes::from(vec![b' '; MIB]);
    part.send(bytes).await.expect("the body arrives");
    fixture
        .wait_for("while the body goes on", |used| used == before)
        .await;
    assert!(!request.is_finished(), "the rest is still read");
    drop(part);
    let (status, answer) = request.await.expect("the request ends");
    assert_eq!(status, 503, "{answer}");
}

/// The rest of a refused body is read for a limited time, and not at all once it is silent.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_refused_body_is_answered_before_its_client_ends_it() {
    let fixture = fixture().await;
    let parts = std::iter::repeat_with(|| Ok::<_, Infallible>(Bytes::from_static(b" ")));
    let endless = tokio_stream::iter(parts).throttle(Duration::from_millis(1));
    for (what, body, time, pause) in [
        ("endless", Body::from_stream(endless), Duration::ZERO, LONG),
        ("silent", unfinished(1).0, LONG, Duration::ZERO),
    ] {
        let mut state = fixture.running.state.clone();
        state.memory = Arc::new(RequestMemory::with_times(LONG, LONG).with_discard(time, pause));
        let _held = hold(
            &state.memory,
            &[
                (Pool::General, 1, 512),
                (Pool::General, 2, 128),
                (Pool::Spare, 1, 16),
                (Pool::Spare, 2, 16),
            ],
        );
        let answer = watched_body::post(&state, INVOKE, &ALICE, body);
        let (status, answer) = tokio::time::timeout(Duration::from_secs(60), answer)
            .await
            .unwrap_or_else(|_| panic!("the {what} body is never answered"));
        assert_eq!(status, 503, "{what}: {answer}");
    }
}

/// An upload that breaks off inside a field the route does not know is refused for that field,
/// although its file is complete. The same upload with its end gets past the fields.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_upload_that_breaks_off_in_an_unknown_field_is_refused() {
    let fixture = fixture().await;
    let path = format!("/api/authoring/intakes/{}/sources", Uuid::from_u128(7));
    let headers = [
        ALICE[0],
        ("content-type", "multipart/form-data; boundary=part"),
    ];
    let broken = "--part\r\ncontent-disposition: form-data; name=\"file\"; filename=\"a.txt\"\r\n\
                  content-type: text/plain\r\n\r\nhello\r\n\
                  --part\r\ncontent-disposition: form-data; name=\"note\"\r\n\r\nbreaks off";
    let whole = format!("{broken}\r\n--part--\r\n");
    let state = &fixture.running.state;
    let (status, answer) = watched_body::post(state, &path, &headers, Body::from(broken)).await;
    assert_eq!(status, 400, "{answer}");
    let detail = answer["detail"].as_str().unwrap_or_default();
    assert!(detail.starts_with("unreadable field"), "{answer}");

    let (status, answer) = watched_body::post(state, &path, &headers, Body::from(whole)).await;
    assert_eq!(status, 404, "there is no such intake: {answer}");
}
