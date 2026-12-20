//! #2063 — the CRM machine write path: the board, its fields, the `mcp` grant, the licence
//! token and the idempotent round trip.
//!
//! Every call goes through `POST /api/actions/<name>/invocations`. Two apps are served over one
//! database: a dev-auth app for the human setup steps (`channels.policy_set` is human-only) and
//! a licence-auth app for the machine calls, whose bearer is resolved by a stub licences service
//! into the `mcp` channel. The licence path is the one a connector uses, so the proof is the
//! caller a website connector will be, not a test-only shortcut.
//!
//! The properties each test keeps returning to:
//!
//! * **the grant is the difference** — the compiled `mcp` default admits `cards.create` but not
//!   `cards.comment`, `trace_links.create` or `custom_fields.set_value`, so those succeed only
//!   because `channels.policy_set` wrote the four rows; an action outside both is a `403`;
//! * **a machine cannot widen its own grant** — `channels` is in the machine-denied resources;
//! * **the idempotency key is the dedupe** — cards carry no external-ref column, so a retried
//!   turn creates one card because the key is repeated, not because a field matches.

#[path = "support/mod.rs"]
mod support;

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::Router;
use axum::body::Body;
use axum::extract::State;
use axum::response::Response;
use axum::routing::post;
use conveyor_actions::board::matrix;
use conveyor_actions::channel::MCP_DEFAULT_ACTIONS;
use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

/// The subject the stub licences service resolves `"good"` to; `app_user.oidc_subject` is
/// `licence:<subject_id>`.
const AGENT_SUBJECT: &str = "licence:agent-1";
/// The opaque bearer the stub accepts; it never leaves the test.
const MACHINE_TOKEN: &str = "good";
/// The capture grant: `cards.create` is already in the compiled default; the other three are
/// not, so they are the rows this unit exists to add.
const GRANT: [&str; 4] = [
    "cards.create",
    "cards.comment",
    "custom_fields.set_value",
    "trace_links.create",
];
/// The three fields a captured prospect fills (D5 defers the wider schema to M2).
const FIELDS: [&str; 3] = ["source", "email", "company_name"];

// ── the licences stub ────────────────────────────────────────────────────────────────────

#[derive(Clone)]
struct StubState {
    tenant: String,
    hits: Arc<AtomicUsize>,
}

struct LicencesStub {
    base: String,
    hits: Arc<AtomicUsize>,
    task: tokio::task::JoinHandle<()>,
}

impl LicencesStub {
    async fn start(tenant: Uuid) -> Self {
        let hits = Arc::new(AtomicUsize::new(0));
        let state = StubState {
            tenant: tenant.to_string(),
            hits: hits.clone(),
        };
        let app = Router::new()
            .route("/license/introspect", post(introspect))
            .with_state(state);
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind licences stub");
        let addr = listener.local_addr().expect("stub addr");
        let task = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Self {
            base: format!("http://{addr}"),
            hits,
            task,
        }
    }
}

impl Drop for LicencesStub {
    fn drop(&mut self) {
        self.task.abort();
    }
}

async fn introspect(
    State(state): State<StubState>,
    axum::Json(body): axum::Json<Value>,
) -> Response {
    state.hits.fetch_add(1, Ordering::SeqCst);
    let token = body
        .get("token")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let (status, body) = match token {
        MACHINE_TOKEN => (
            200,
            json!({
                "active": true,
                "tenant_id": state.tenant,
                "app": {"key": "conveyor"},
                "subject_id": "agent-1",
                "token_expires_at": "2099-01-01T00:00:00Z"
            }),
        ),
        "other-app" => (
            200,
            json!({
                "active": true,
                "tenant_id": state.tenant,
                "app": {"key": "other"},
                "subject_id": "agent-1"
            }),
        ),
        _ => (500, json!({"error": "introspection failed"})),
    };
    Response::builder()
        .status(status)
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .expect("stub response")
}

// ── the fixture ─────────────────────────────────────────────────────────────────────────

struct Fixture {
    pg: support::Pg,
    seeded: support::Seeded,
    /// Dev auth on: the human setup calls (`projects.create`, `custom_fields.create`,
    /// `channels.policy_set`), which a machine may not make.
    human: support::Running,
    /// Dev auth off, licence introspection on: the `mcp` channel a connector authenticates as.
    machine: support::Running,
    stub: LicencesStub,
}

/// Provision one `app_user` of `kind` and its membership, exactly as an operator's onboarding
/// step does — the auth path itself never writes.
async fn provision(pg: &support::Pg, tenant_id: Uuid, subject: &str, kind: &str, role: &str) {
    let user_id: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, display_name, kind) VALUES ($1, $1, $2)
         ON CONFLICT (oidc_subject) WHERE oidc_subject IS NOT NULL
         DO UPDATE SET kind = excluded.kind
         RETURNING id",
    )
    .bind(subject)
    .bind(kind)
    .fetch_one(&pg.owner)
    .await
    .expect("insert app_user");
    let tenant = TenantId::from_uuid(tenant_id).expect("non-nil tenant");
    let mut tx = begin_scoped(&pg.owner, tenant).await.expect("scoped tx");
    sqlx::query(
        "INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, $3)
         ON CONFLICT (tenant_id, user_id) DO UPDATE SET role = excluded.role",
    )
    .bind(tenant_id)
    .bind(user_id)
    .bind(role)
    .execute(&mut *tx)
    .await
    .expect("insert membership");
    tx.commit().await.expect("commit provision");
}

async fn fixture() -> Fixture {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    // The full checked-in export is imported per tenant exactly as `--seed --tenant <slug>`
    // does; the plain `catalogue()` seed writes no `crm` project_type or `crm_*` card types
    // (PR #2055's lesson).
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    conveyor_store::seed::seed_catalogue(&pg.runtime, Some("dev-a"))
        .await
        .expect("the full catalogue export");
    matrix::clear_cache_for(seeded.tenant);
    provision(&pg, seeded.tenant_id, AGENT_SUBJECT, "agent", "member").await;
    let stub = LicencesStub::start(seeded.tenant_id).await;
    let human = support::Running::start(&pg).await;
    let machine =
        support::Running::start_with_config(support::config_with_licences(&pg, &stub.base)).await;
    Fixture {
        pg,
        seeded,
        human,
        machine,
        stub,
    }
}

// ── helpers ─────────────────────────────────────────────────────────────────────────────

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn id_of(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

/// The CRM board and its five template lanes, by kind.
struct Board {
    board_id: String,
    lanes: HashMap<String, String>,
}

impl Board {
    fn lane(&self, kind: &str) -> &str {
        self.lanes
            .get(kind)
            .unwrap_or_else(|| panic!("no {kind} lane"))
    }
}

/// Create a `crm` project as the human and read its board back through the projections,
/// exactly as the UI does.
async fn make_crm_board(fixture: &Fixture) -> Board {
    let (status, created) = fixture
        .human
        .invoke(
            "projects.create",
            "dev:alice",
            json!({"title": "prospect pipeline", "project_type_code": "crm"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project_id = id_of(output(&created), "id");
    let (status, view) = fixture
        .human
        .invoke(
            "projects.get",
            "dev:alice",
            json!({"id": project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    let board_id = id_of(&output(&view)["boards"][0], "id");
    let (status, board) = fixture
        .human
        .invoke(
            "boards.get",
            "dev:alice",
            json!({"id": board_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{board}");
    let mut lanes = HashMap::new();
    for row in output(&board)["lists"].as_array().expect("lists") {
        lanes.insert(
            row["list"]["kind"].as_str().expect("kind").to_owned(),
            id_of(&row["list"], "id"),
        );
    }
    Board { board_id, lanes }
}

/// Create one card as the human and return its id.
async fn create_card(
    running: &support::Running,
    board_id: &str,
    list_id: &str,
    name: &str,
    card_type_code: &str,
    idempotency: Option<&str>,
) -> String {
    let (status, card) = running
        .invoke(
            "cards.create",
            "dev:alice",
            json!({
                "board_id": board_id,
                "list_id": list_id,
                "name": name,
                "card_type_code": card_type_code,
            }),
            None,
            idempotency,
            None,
        )
        .await;
    assert_eq!(status, 201, "{card}");
    id_of(output(&card), "id")
}

/// Create the three capture fields on the board as the human (board schema is not a capture
/// action) and return their ids by name.
async fn create_fields(fixture: &Fixture, board_id: &str) -> HashMap<String, String> {
    let mut ids = HashMap::new();
    for name in FIELDS {
        let (status, field) = fixture
            .human
            .invoke(
                "custom_fields.create",
                "dev:alice",
                json!({"board_id": board_id, "name": name, "kind": "text"}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "{field}");
        ids.insert(name.to_owned(), id_of(output(&field), "id"));
    }
    ids
}

/// The human writes the `mcp` grant: exactly the capture set, so the machine's surface is the
/// compiled default plus the three actions the default lacks.
async fn set_capture_grant(fixture: &Fixture) {
    let entries: Vec<Value> = GRANT
        .iter()
        .map(|action| json!({"action": action, "allowed": true}))
        .collect();
    let (status, body) = fixture
        .human
        .invoke(
            "channels.policy_set",
            "dev:alice",
            json!({"channel_kind": "mcp", "entries": entries}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    // The rows the machine will read: exactly the four, all allowed, no residue.
    let stored: Vec<(String, bool)> = sqlx::query_as(
        "SELECT action, allowed FROM channel_action_grant
          WHERE tenant_id = $1 AND channel_kind = 'mcp' ORDER BY action",
    )
    .bind(fixture.seeded.tenant_id)
    .fetch_all(&fixture.pg.super_pool)
    .await
    .expect("read the stored grant");
    let mut granted: Vec<String> = stored
        .iter()
        .filter(|(_, allowed)| *allowed)
        .map(|(action, _)| action.clone())
        .collect();
    granted.sort();
    let mut expected: Vec<String> = GRANT.iter().map(|action| (*action).to_owned()).collect();
    expected.sort();
    assert_eq!(
        granted, expected,
        "the human wrote exactly the capture grant"
    );
}

/// The machine's tool surface, by action name, from the MCP transport.
async fn machine_tools(fixture: &Fixture) -> Vec<String> {
    let mut mcp = support::Mcp::connect(&fixture.machine, MACHINE_TOKEN).await;
    let listed = mcp.list_tools().await;
    let mut names: Vec<String> = listed["tools"]
        .as_array()
        .expect("tools is an array")
        .iter()
        .map(|tool| {
            tool["_meta"]["operation"]
                .as_str()
                .unwrap_or_default()
                .to_owned()
        })
        .collect();
    names.sort();
    names
}

// ── CRMWRITE.1 ──────────────────────────────────────────────────────────────────────────

/// @verify=CRMWRITE.1
#[tokio::test]
async fn a_crm_project_board_carries_the_five_lanes_and_admits_a_lead_move() {
    let fixture = fixture().await;
    let board = make_crm_board(&fixture).await;

    for kind in ["intake", "active", "waiting", "done", "archive"] {
        assert!(
            board.lanes.contains_key(kind),
            "the crm board carries the {kind} lane: {:?}",
            board.lanes
        );
    }

    let lead = create_card(
        &fixture.human,
        &board.board_id,
        board.lane("intake"),
        "Ada at Analytical Engines",
        "crm_lead",
        None,
    )
    .await;
    let (status, moved) = fixture
        .human
        .invoke(
            "cards.move",
            "dev:alice",
            json!({"id": lead, "list_id": board.lane("active")}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{moved}");
    assert_eq!(output(&moved)["list_id"], board.lane("active"));

    fixture.human.shutdown().await;
    fixture.machine.shutdown().await;
}

// ── CRMWRITE.2 ──────────────────────────────────────────────────────────────────────────

/// @verify=CRMWRITE.2
#[tokio::test]
async fn a_captured_lead_records_its_source_email_and_company_name() {
    let fixture = fixture().await;
    let board = make_crm_board(&fixture).await;
    let fields = create_fields(&fixture, &board.board_id).await;
    let lead = create_card(
        &fixture.human,
        &board.board_id,
        board.lane("intake"),
        "Ada at Analytical Engines",
        "crm_lead",
        None,
    )
    .await;

    for (name, value) in [
        ("source", "website-contact-form"),
        ("email", "ada@analytical.example"),
        ("company_name", "Analytical Engines"),
    ] {
        let (status, body) = fixture
            .human
            .invoke(
                "custom_fields.set_value",
                "dev:alice",
                json!({
                    "card_id": lead,
                    "custom_field_id": fields[name],
                    "content": value,
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "{name}: {body}");
    }

    let (status, read) = fixture
        .human
        .invoke(
            "cards.get",
            "dev:alice",
            json!({"id": lead}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{read}");
    let values = output(&read)["custom_field_values"]
        .as_array()
        .expect("custom_field_values");
    let recorded: HashMap<&str, &str> = values
        .iter()
        .filter_map(|row| Some((row["custom_field_id"].as_str()?, row["content"].as_str()?)))
        .collect();
    assert_eq!(
        recorded.get(fields["source"].as_str()),
        Some(&"website-contact-form")
    );
    assert_eq!(
        recorded.get(fields["email"].as_str()),
        Some(&"ada@analytical.example")
    );
    assert_eq!(
        recorded.get(fields["company_name"].as_str()),
        Some(&"Analytical Engines")
    );

    fixture.human.shutdown().await;
    fixture.machine.shutdown().await;
}

// ── CRMWRITE.3 ──────────────────────────────────────────────────────────────────────────

/// @verify=CRMWRITE.3
#[tokio::test]
async fn the_mcp_channel_admits_the_capture_grant_and_refuses_anything_wider() {
    let fixture = fixture().await;
    let board = make_crm_board(&fixture).await;
    let fields = create_fields(&fixture, &board.board_id).await;
    set_capture_grant(&fixture).await;

    // Each granted action succeeds for the machine.
    let (status, lead) = fixture
        .machine
        .invoke(
            "cards.create",
            MACHINE_TOKEN,
            json!({
                "board_id": board.board_id,
                "list_id": board.lane("intake"),
                "name": "Grace at the Navy",
                "card_type_code": "crm_lead",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{lead}");
    let lead_id = id_of(output(&lead), "id");

    let (status, comment) = fixture
        .machine
        .invoke(
            "cards.comment",
            MACHINE_TOKEN,
            json!({"id": lead_id, "body": "captured from the website"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{comment}");

    let (status, field) = fixture
        .machine
        .invoke(
            "custom_fields.set_value",
            MACHINE_TOKEN,
            json!({
                "card_id": lead_id,
                "custom_field_id": fields["source"],
                "content": "website-contact-form",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{field}");

    let (status, contact) = fixture
        .machine
        .invoke(
            "cards.create",
            MACHINE_TOKEN,
            json!({
                "board_id": board.board_id,
                "list_id": board.lane("intake"),
                "name": "Grace Hopper",
                "card_type_code": "crm_contact",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{contact}");
    let (status, link) = fixture
        .machine
        .invoke(
            "trace_links.create",
            MACHINE_TOKEN,
            json!({
                "from_type": "card",
                "from_id": lead_id,
                "to_type": "card",
                "to_id": id_of(output(&contact), "id"),
                "kind": "traces",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{link}");

    // `cards.move` is neither granted nor in the compiled default: 403, named.
    let (status, refused) = fixture
        .machine
        .invoke(
            "cards.move",
            MACHINE_TOKEN,
            json!({"id": lead_id, "list_id": board.lane("active")}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 403, "{refused}");
    assert_eq!(refused["type"], "action-forbidden", "{refused}");

    // A machine cannot widen its own grant: `channels` is a machine-denied resource.
    let (status, refused) = fixture
        .machine
        .invoke(
            "channels.policy_set",
            MACHINE_TOKEN,
            json!({"channel_kind": "mcp", "entries": []}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 403, "{refused}");
    assert_eq!(refused["type"], "action-forbidden", "{refused}");

    fixture.human.shutdown().await;
    fixture.machine.shutdown().await;
}

// ── CRMWRITE.4 ──────────────────────────────────────────────────────────────────────────

/// @verify=CRMWRITE.4
#[tokio::test]
async fn the_licence_token_is_the_mcp_channel_for_app_conveyor() {
    let fixture = fixture().await;
    set_capture_grant(&fixture).await;

    let (status, me) = fixture
        .machine
        .http(
            reqwest::Method::GET,
            "/api/me",
            Some(MACHINE_TOKEN),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 200, "{me}");
    assert_eq!(me["principal"]["subject"], AGENT_SUBJECT);
    assert_eq!(me["active_tenant"]["slug"], "dev-a");

    // A second good call is answered from the cache: the verified licence is not
    // re-introspected per request.
    let (status, again) = fixture
        .machine
        .http(
            reqwest::Method::GET,
            "/api/me",
            Some(MACHINE_TOKEN),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 200, "{again}");
    assert_eq!(
        fixture.stub.hits.load(Ordering::SeqCst),
        1,
        "a verified licence is cached, not re-introspected per request"
    );

    // The app key is load-bearing: a licence for another app is not this channel. The refusal
    // is an introspected answer, so it costs exactly one more lookup — never a cached pass.
    let (status, refused) = fixture
        .machine
        .http(
            reqwest::Method::GET,
            "/api/me",
            Some("other-app"),
            &[],
            None,
        )
        .await;
    assert_eq!(
        status, 401,
        "an app other than conveyor is refused: {refused}"
    );
    assert_eq!(
        fixture.stub.hits.load(Ordering::SeqCst),
        2,
        "the other-app refusal was introspected, not served from the good token's cache"
    );

    // The mcp channel's surface is the compiled default plus exactly the grant's non-default
    // actions — the token names the channel, and the grant is what widens it.
    let tools = machine_tools(&fixture).await;
    let mut expected: Vec<String> = MCP_DEFAULT_ACTIONS
        .iter()
        .map(|name| (*name).to_owned())
        .collect();
    for action in [
        "cards.comment",
        "custom_fields.set_value",
        "trace_links.create",
    ] {
        if !expected.iter().any(|name| name == action) {
            expected.push(action.to_owned());
        }
    }
    expected.sort();
    assert_eq!(tools, expected, "the machine's tool surface is its grant");

    fixture.human.shutdown().await;
    fixture.machine.shutdown().await;
}

// ── CRMWRITE.5 ──────────────────────────────────────────────────────────────────────────

/// @verify=CRMWRITE.5
#[tokio::test]
async fn a_connector_creates_a_prospect_and_reads_it_back_once() {
    let fixture = fixture().await;
    let board = make_crm_board(&fixture).await;
    let fields = create_fields(&fixture, &board.board_id).await;
    set_capture_grant(&fixture).await;

    let key = format!("carebus:{}", Uuid::now_v7());
    let lead_body = json!({
        "board_id": board.board_id,
        "list_id": board.lane("intake"),
        "name": "Kathleen at the Laboratory",
        "card_type_code": "crm_lead",
    });
    let (status, first) = fixture
        .machine
        .invoke(
            "cards.create",
            MACHINE_TOKEN,
            lead_body.clone(),
            None,
            Some(&key),
            None,
        )
        .await;
    assert_eq!(status, 201, "{first}");
    let lead = id_of(output(&first), "id");

    // The same key and the same input: the stored response, no second card.
    let (status, replay) = fixture
        .machine
        .invoke(
            "cards.create",
            MACHINE_TOKEN,
            lead_body,
            None,
            Some(&key),
            None,
        )
        .await;
    assert_eq!(status, 201, "{replay}");
    assert_eq!(
        id_of(output(&replay), "id"),
        lead,
        "a retried turn reuses the card"
    );

    let (status, contact) = fixture
        .machine
        .invoke(
            "cards.create",
            MACHINE_TOKEN,
            json!({
                "board_id": board.board_id,
                "list_id": board.lane("intake"),
                "name": "Kathleen Johnson",
                "card_type_code": "crm_contact",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{contact}");
    let contacts = id_of(output(&contact), "id");
    let (status, company) = fixture
        .machine
        .invoke(
            "cards.create",
            MACHINE_TOKEN,
            json!({
                "board_id": board.board_id,
                "list_id": board.lane("intake"),
                "name": "Langley Research",
                "card_type_code": "crm_company",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{company}");
    let companies = id_of(output(&company), "id");

    for (to_type, to_id) in [("contact", &contacts), ("company", &companies)] {
        let (status, body) = fixture
            .machine
            .invoke(
                "trace_links.create",
                MACHINE_TOKEN,
                json!({
                    "from_type": "card",
                    "from_id": lead,
                    "to_type": "card",
                    "to_id": to_id,
                    "kind": "traces",
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "link to {to_type}: {body}");
    }

    let (status, comment) = fixture
        .machine
        .invoke(
            "cards.comment",
            MACHINE_TOKEN,
            json!({"id": lead, "body": "asked about the wind tunnel"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{comment}");

    for (name, value) in [
        ("source", "website-contact-form"),
        ("email", "kathleen@langley.example"),
        ("company_name", "Langley Research"),
    ] {
        let (status, body) = fixture
            .machine
            .invoke(
                "custom_fields.set_value",
                MACHINE_TOKEN,
                json!({
                    "card_id": lead,
                    "custom_field_id": fields[name],
                    "content": value,
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "{name}: {body}");
    }

    // Read back through the projection the board screen uses.
    let (status, read) = fixture
        .machine
        .invoke(
            "cards.get",
            MACHINE_TOKEN,
            json!({"id": lead}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{read}");
    let values = output(&read)["custom_field_values"]
        .as_array()
        .expect("custom_field_values");
    assert_eq!(values.len(), 3, "{read}");
    let recorded: HashMap<&str, &str> = values
        .iter()
        .filter_map(|row| Some((row["custom_field_id"].as_str()?, row["content"].as_str()?)))
        .collect();
    assert_eq!(
        recorded.get(fields["source"].as_str()),
        Some(&"website-contact-form")
    );
    assert_eq!(
        recorded.get(fields["email"].as_str()),
        Some(&"kathleen@langley.example")
    );
    assert_eq!(
        recorded.get(fields["company_name"].as_str()),
        Some(&"Langley Research")
    );

    // The capture grant is write-only: `trace_links.list` needs `governance:read`, so the
    // links are read back as the human the board screen is.
    let (status, links) = fixture
        .human
        .invoke(
            "trace_links.list",
            "dev:alice",
            json!({"from_type": "card", "from_id": lead}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{links}");
    let rows = output(&links)["items"].as_array().expect("items");
    assert_eq!(
        rows.len(),
        2,
        "the lead is linked to its contact and company: {links}"
    );
    let mut targets: Vec<&str> = rows
        .iter()
        .filter_map(|row| row["to_id"].as_str())
        .collect();
    targets.sort();
    let mut expected_targets = vec![contacts.as_str(), companies.as_str()];
    expected_targets.sort();
    assert_eq!(
        targets, expected_targets,
        "both links point at the two cards"
    );

    // The board read lists it: `cards.list` on the intake lane is the board's card page.
    let (status, listed) = fixture
        .human
        .invoke(
            "cards.list",
            "dev:alice",
            json!({"board_id": board.board_id, "list_id": board.lane("intake")}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{listed}");
    let on_board: Vec<&str> = output(&listed)["items"]
        .as_array()
        .expect("items")
        .iter()
        .filter_map(|row| row["id"].as_str())
        .collect();
    assert!(
        on_board.contains(&lead.as_str()),
        "the lead is on the board's intake lane: {listed}"
    );

    // One lead, not two: the key is the dedupe (cards carry no external-ref column).
    let name = "Kathleen at the Laboratory";
    let cards: i64 =
        sqlx::query_scalar("SELECT count(*) FROM card WHERE tenant_id = $1 AND name = $2")
            .bind(fixture.seeded.tenant_id)
            .bind(name)
            .fetch_one(&fixture.pg.super_pool)
            .await
            .expect("count the lead");
    assert_eq!(cards, 1, "a repeated key creates one card, not two");

    fixture.human.shutdown().await;
    fixture.machine.shutdown().await;
}
