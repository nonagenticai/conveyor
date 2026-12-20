//! Owner plan U3 (conveyor#2568) — the platform transcript store.
//!
//! `conversations.upsert` and `conversations.import_turns` are exercised through the real HTTP
//! action surface against the real Postgres test database: idempotent replay, ordering by `seq`,
//! atomic conflict refusal, tenant isolation under FORCE RLS, and `/mcp` exposure.
//!
//! @verify=CONV.1 — upsert creates one conversation by external id; an identical replay is a no-op.
//! @verify=CONV.2 — upsert updates metadata in place without creating a second row.
//! @verify=CONV.3 — imported turns are returned and stored in ascending seq order.
//! @verify=CONV.4 — replaying an imported transcript inserts nothing new.
//! @verify=CONV.5 — a conflicting seq refuses the whole import batch atomically.
//! @verify=CONV.6 — tenant isolation holds through RLS on both tables and through the actions.
//! @verify=CONV.7 — both actions are registered and exposed as MCP tools, including the agent
//!                 default allowlist.

#[path = "support/mod.rs"]
mod support;

use std::collections::BTreeSet;

use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

const ALICE: &str = "dev:alice";
const BOB: &str = "dev:bob";

fn output(body: &Value) -> &Value {
    body.get("output")
        .unwrap_or_else(|| panic!("no output in {body}"))
}

fn upsert_input(external_id: &str, channel: &str) -> Value {
    json!({
        "external_id": external_id,
        "channel": channel,
        "title": "Chat 1",
        "external_customer_ref": "visitor-1",
        "meta": {"page": "/"}
    })
}

async fn upsert(
    running: &support::Running,
    token: &str,
    external_id: &str,
    channel: &str,
) -> Value {
    let (status, body) = running
        .invoke(
            "conversations.upsert",
            token,
            upsert_input(external_id, channel),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "conversations.upsert: {body}");
    output(&body).clone()
}

async fn import_turns(
    running: &support::Running,
    token: &str,
    selector: Value,
    turns: Value,
) -> (u16, Value) {
    let mut input = selector;
    input["turns"] = turns;
    running
        .invoke("conversations.import_turns", token, input, None, None, None)
        .await
}

async fn conversation_row_count(pg: &support::Pg, tenant: Uuid, external_id: &str) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM conversation WHERE tenant_id = $1 AND external_id = $2",
    )
    .bind(tenant)
    .bind(external_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count conversations")
}

async fn turn_count(pg: &support::Pg, conversation_id: Uuid) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM conversation_turn WHERE conversation_id = $1")
        .bind(conversation_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count turns")
}

async fn usage_event_count(pg: &support::Pg, tenant: Uuid) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM usage_event WHERE tenant_id = $1 AND kind = 'turn'")
        .bind(tenant)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count usage events")
}

/// @verify=CONV.1 — upsert creates one conversation by external id and an identical replay
/// inserts nothing new.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn upsert_creates_one_conversation_and_replays_idempotently() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let first = upsert(&running, ALICE, "site-conv-1", "web_chat").await;
    let id = first["id"].as_str().expect("conversation id").to_owned();
    assert_eq!(first["external_id"], json!("site-conv-1"));
    assert_eq!(first["channel"], json!("web_chat"));
    assert_eq!(first["external_customer_ref"], json!("visitor-1"));
    assert_eq!(first["title"], json!("Chat 1"));
    assert_eq!(first["meta"], json!({"page": "/"}));
    assert_eq!(first["status"], json!("active"));

    let replay = upsert(&running, ALICE, "site-conv-1", "web_chat").await;
    assert_eq!(replay["id"], json!(id), "the replay returns the same id");
    assert_eq!(
        replay["created_at"], first["created_at"],
        "the replay creates no second row: {replay}"
    );
    assert_eq!(
        replay["updated_at"], first["updated_at"],
        "the replay moves no activity clock: {replay}"
    );
    assert_eq!(
        conversation_row_count(&pg, seeded.tenant_id, "site-conv-1").await,
        1,
        "exactly one conversation row exists for the tenant and external id"
    );

    running.shutdown().await;
}

/// @verify=CONV.2 — upsert updates metadata in place without creating a second conversation.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn upsert_updates_metadata_in_place_without_a_second_row() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let created = upsert(&running, ALICE, "site-conv-1", "web_chat").await;
    let id = created["id"].as_str().expect("conversation id").to_owned();

    let (status, body) = running
        .invoke(
            "conversations.upsert",
            ALICE,
            json!({
                "external_id": "site-conv-1",
                "channel": "web_chat",
                "title": "Renamed chat",
                "external_customer_ref": "visitor-2",
                "meta": {"page": "/pricing", "locale": "nl"}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let updated = output(&body);
    assert_eq!(updated["id"], json!(id), "the same row is updated in place");
    assert_eq!(updated["title"], json!("Renamed chat"));
    assert_eq!(updated["external_customer_ref"], json!("visitor-2"));
    assert_eq!(updated["meta"], json!({"page": "/pricing", "locale": "nl"}));
    assert_eq!(
        conversation_row_count(&pg, seeded.tenant_id, "site-conv-1").await,
        1,
        "upsert never creates a second row for the same external id"
    );

    // An update carrying only identity + channel leaves the stored optional fields untouched.
    let (status, body) = running
        .invoke(
            "conversations.upsert",
            ALICE,
            json!({"external_id": "site-conv-1", "channel": "web_chat"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let kept = output(&body);
    assert_eq!(kept["id"], json!(id));
    assert_eq!(kept["title"], json!("Renamed chat"));
    assert_eq!(kept["external_customer_ref"], json!("visitor-2"));
    assert_eq!(kept["meta"], json!({"page": "/pricing", "locale": "nl"}));

    running.shutdown().await;
}

/// @verify=CONV.3 — imported turns are returned and stored in ascending seq order.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn import_orders_turns_by_seq() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let conversation = upsert(&running, ALICE, "site-conv-1", "web_chat").await;
    let conversation_id = conversation["id"]
        .as_str()
        .expect("conversation id")
        .to_owned();

    let (status, body) = import_turns(
        &running,
        ALICE,
        json!({"external_id": "site-conv-1"}),
        json!([
            {"seq": 3, "role": "assistant", "body": "third"},
            {"seq": 1, "role": "user", "body": "first"},
            {"seq": 2, "role": "assistant", "body": "second", "meta": {"kind": "answer"}}
        ]),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let out = output(&body);
    assert_eq!(out["conversation_id"], json!(conversation_id));
    assert_eq!(out["external_id"], json!("site-conv-1"));
    assert_eq!(out["inserted"], json!(3));
    assert_eq!(out["replayed"], json!(0));
    let seqs: Vec<i64> = out["turns"]
        .as_array()
        .expect("turns")
        .iter()
        .map(|turn| turn["seq"].as_i64().expect("seq"))
        .collect();
    assert_eq!(
        seqs,
        vec![1, 2, 3],
        "the action returns ascending seq order: {out}"
    );
    assert_eq!(out["turns"][1]["meta"], json!({"kind": "answer"}));

    // The store read agrees: ordered by seq.
    let conv_uuid = Uuid::parse_str(&conversation_id).expect("uuid");
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("tenant-scoped read");
    let stored = conveyor_store::copilot::turns_page(&mut tx, seeded.tenant, conv_uuid, None, 50)
        .await
        .expect("read the turns");
    tx.rollback().await.expect("close the read");
    let stored_seqs: Vec<i32> = stored.iter().map(|turn| turn.seq).collect();
    assert_eq!(
        stored_seqs,
        vec![1, 2, 3],
        "stored rows read back in seq order"
    );
    assert_eq!(
        turn_count(&pg, conv_uuid).await,
        3,
        "the three turns were stored exactly once"
    );

    running.shutdown().await;
}

/// @verify=CONV.4 — replaying an imported transcript inserts nothing new.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn import_replay_inserts_nothing_new() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let conversation = upsert(&running, ALICE, "site-conv-1", "web_chat").await;
    let conversation_id = conversation["id"]
        .as_str()
        .expect("conversation id")
        .to_owned();
    let conv_uuid = Uuid::parse_str(&conversation_id).expect("uuid");
    let turns = json!([
        {"seq": 1, "role": "user", "body": "hi"},
        {"seq": 2, "role": "assistant", "body": "hello"},
        {"seq": 3, "role": "user", "body": "bye"}
    ]);

    let (status, body) = import_turns(
        &running,
        ALICE,
        json!({"external_id": "site-conv-1"}),
        turns.clone(),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let first = output(&body);
    assert_eq!(first["inserted"], json!(3));
    let ids: Vec<Value> = first["turns"]
        .as_array()
        .expect("turns")
        .iter()
        .map(|turn| turn["id"].clone())
        .collect();
    let updated_at: String = sqlx::query_scalar(
        "SELECT updated_at::text FROM conversation WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(conv_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("conversation updated_at");
    assert_eq!(usage_event_count(&pg, seeded.tenant_id).await, 3);

    let (status, body) = import_turns(
        &running,
        ALICE,
        json!({"conversation_id": conversation_id}),
        turns,
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let replay = output(&body);
    assert_eq!(replay["inserted"], json!(0), "replay inserts nothing");
    assert_eq!(replay["replayed"], json!(3));
    let replay_ids: Vec<Value> = replay["turns"]
        .as_array()
        .expect("turns")
        .iter()
        .map(|turn| turn["id"].clone())
        .collect();
    assert_eq!(replay_ids, ids, "every turn keeps its original id");
    assert_eq!(
        turn_count(&pg, conv_uuid).await,
        3,
        "row count is unchanged"
    );
    assert_eq!(
        usage_event_count(&pg, seeded.tenant_id).await,
        3,
        "a replay meters no new turn"
    );
    let unchanged: String = sqlx::query_scalar(
        "SELECT updated_at::text FROM conversation WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(conv_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("conversation updated_at");
    assert_eq!(
        unchanged, updated_at,
        "the conversation activity clock is unchanged by a replay"
    );

    // A subset replay is also a no-op.
    let (status, body) = import_turns(
        &running,
        ALICE,
        json!({"external_id": "site-conv-1"}),
        json!([
            {"seq": 2, "role": "assistant", "body": "hello"},
            {"seq": 3, "role": "user", "body": "bye"}
        ]),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["inserted"], json!(0));
    assert_eq!(output(&body)["replayed"], json!(2));
    assert_eq!(turn_count(&pg, conv_uuid).await, 3);

    running.shutdown().await;
}

/// @verify=CONV.5 — a conflicting seq refuses the whole import batch atomically.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn import_conflicting_seq_refuses_the_batch_atomically() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let conversation = upsert(&running, ALICE, "site-conv-1", "web_chat").await;
    let conversation_id = conversation["id"]
        .as_str()
        .expect("conversation id")
        .to_owned();
    let conv_uuid = Uuid::parse_str(&conversation_id).expect("uuid");

    let (status, body) = import_turns(
        &running,
        ALICE,
        json!({"external_id": "site-conv-1"}),
        json!([{"seq": 1, "role": "user", "body": "hello"}]),
    )
    .await;
    assert_eq!(status, 200, "{body}");

    let (status, body) = import_turns(
        &running,
        ALICE,
        json!({"external_id": "site-conv-1"}),
        json!([
            {"seq": 2, "role": "assistant", "body": "new turn that must roll back"},
            {"seq": 1, "role": "user", "body": "different body"}
        ]),
    )
    .await;
    assert_eq!(status, 409, "a conflicting seq is a 409: {body}");
    assert_eq!(body["type"], json!("conversation_turn_conflict"), "{body}");
    assert_eq!(
        turn_count(&pg, conv_uuid).await,
        1,
        "the whole batch rolled back: seq 2 did not land"
    );
    let body_text: String = sqlx::query_scalar(
        "SELECT body FROM conversation_turn WHERE tenant_id = $1 AND conversation_id = $2 AND seq = 1",
    )
    .bind(seeded.tenant_id)
    .bind(conv_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("stored turn 1");
    assert_eq!(body_text, "hello", "the existing turn is untouched");

    running.shutdown().await;
}

/// @verify=CONV.6 — tenant isolation holds through RLS on both tables and through the actions.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn tenant_isolation_is_enforced_by_rls_and_the_actions() {
    let pg = support::Pg::fresh().await;
    let tenant_a = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let tenant_b = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let running = support::Running::start(&pg).await;

    // Tenant A stores a conversation and one turn.
    let conv_a = upsert(&running, ALICE, "site-shared", "web_chat").await;
    let conv_a_id = Uuid::parse_str(conv_a["id"].as_str().expect("id")).expect("uuid");
    let (status, body) = import_turns(
        &running,
        ALICE,
        json!({"external_id": "site-shared"}),
        json!([{"seq": 1, "role": "user", "body": "A secret"}]),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let turn_a: Uuid = sqlx::query_scalar(
        "SELECT id FROM conversation_turn WHERE conversation_id = $1 AND seq = 1",
    )
    .bind(conv_a_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("tenant A's turn");

    // Tenant B has its own conversation for the same external id — never A's row.
    let conv_b = upsert(&running, BOB, "site-shared", "web_chat").await;
    let conv_b_id = Uuid::parse_str(conv_b["id"].as_str().expect("id")).expect("uuid");
    assert_ne!(
        conv_b_id, conv_a_id,
        "the same external id is scoped per tenant"
    );

    // 1. The schema owner with no tenant GUC sees 0 rows — FORCE RLS is active.
    let owner_rows: i64 = sqlx::query_scalar("SELECT count(*) FROM conversation WHERE id = $1")
        .bind(conv_a_id)
        .fetch_one(&pg.owner)
        .await
        .expect("owner read");
    assert_eq!(
        owner_rows, 0,
        "FORCE RLS hides A's row from the schema owner"
    );
    let owner_turns: i64 =
        sqlx::query_scalar("SELECT count(*) FROM conversation_turn WHERE id = $1")
            .bind(turn_a)
            .fetch_one(&pg.owner)
            .await
            .expect("owner turn read");
    assert_eq!(
        owner_turns, 0,
        "FORCE RLS hides A's turn from the schema owner"
    );

    // 2. Runtime scoped to B sees none of A's rows on either table.
    let tenant_b_id = TenantId::from_uuid(tenant_b.tenant_id).expect("non-nil");
    let mut tx = begin_scoped(&pg.runtime, tenant_b_id)
        .await
        .expect("scope B");
    let visible_conv: i64 = sqlx::query_scalar("SELECT count(*) FROM conversation WHERE id = $1")
        .bind(conv_a_id)
        .fetch_one(&mut *tx)
        .await
        .expect("scoped conversation read");
    let visible_turn: i64 =
        sqlx::query_scalar("SELECT count(*) FROM conversation_turn WHERE id = $1")
            .bind(turn_a)
            .fetch_one(&mut *tx)
            .await
            .expect("scoped turn read");
    assert_eq!(visible_conv, 0, "B must not see A's conversation");
    assert_eq!(visible_turn, 0, "B must not see A's turn");
    tx.rollback().await.expect("roll back");

    // 3. A forged insert naming tenant A under tenant B's scope is refused by WITH CHECK.
    let mut tx = begin_scoped(&pg.runtime, tenant_b_id)
        .await
        .expect("scope B for forged conversation");
    let error = sqlx::query(
        "INSERT INTO conversation (tenant_id, external_id, channel)
         VALUES ($1, 'forged', 'web_chat')",
    )
    .bind(tenant_a.tenant_id)
    .execute(&mut *tx)
    .await
    .expect_err("forged conversation insert must fail RLS");
    let code = match &error {
        sqlx::Error::Database(db) => db.code().map(|code| code.into_owned()),
        other => panic!("expected database error: {other:?}"),
    };
    assert_eq!(
        code.as_deref(),
        Some("42501"),
        "RLS WITH CHECK refuses: {error}"
    );
    tx.rollback().await.expect("roll back forged conversation");

    let mut tx = begin_scoped(&pg.runtime, tenant_b_id)
        .await
        .expect("scope B for forged turn");
    let error = sqlx::query(
        "INSERT INTO conversation_turn (tenant_id, conversation_id, seq, role, body)
         VALUES ($1, $2, 1, 'user', 'forged')",
    )
    .bind(tenant_a.tenant_id)
    .bind(conv_b_id)
    .execute(&mut *tx)
    .await
    .expect_err("forged turn insert must fail RLS");
    let code = match &error {
        sqlx::Error::Database(db) => db.code().map(|code| code.into_owned()),
        other => panic!("expected database error: {other:?}"),
    };
    assert_eq!(
        code.as_deref(),
        Some("42501"),
        "RLS WITH CHECK refuses: {error}"
    );
    tx.rollback().await.expect("roll back forged turn");

    // 4. The action called as B naming A's conversation id is a 404 and writes nothing.
    let (status, body) = import_turns(
        &running,
        BOB,
        json!({"conversation_id": conv_a_id}),
        json!([{"seq": 2, "role": "assistant", "body": "cross-tenant"}]),
    )
    .await;
    assert_eq!(status, 404, "B cannot import into A's conversation: {body}");
    assert_eq!(
        turn_count(&pg, conv_a_id).await,
        1,
        "no cross-tenant turn landed"
    );

    assert_eq!(
        conversation_row_count(&pg, tenant_a.tenant_id, "site-shared").await,
        1,
        "A still has exactly its own conversation"
    );
    assert_eq!(
        conversation_row_count(&pg, tenant_b.tenant_id, "site-shared").await,
        1,
        "B has exactly its own conversation"
    );

    running.shutdown().await;
}

/// @verify=CONV.7 — both actions are registered and exposed as MCP tools, including the agent
/// default allowlist.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn actions_are_registered_and_exposed_over_mcp() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let mut mcp = support::Mcp::connect(&running, ALICE).await;
    let listed = mcp.list_tools().await;
    let tools = listed["tools"].as_array().expect("tools");
    let operations: BTreeSet<String> = tools
        .iter()
        .filter_map(|tool| tool["_meta"]["operation"].as_str().map(str::to_owned))
        .collect();
    for operation in ["conversations.upsert", "conversations.import_turns"] {
        assert!(
            operations.contains(operation),
            "missing MCP operation {operation}: {listed}"
        );
    }
    let upsert_tool = tools
        .iter()
        .find(|tool| tool["name"] == json!("conversations_upsert"))
        .unwrap_or_else(|| panic!("conversations_upsert is not listed: {listed}"));
    assert_eq!(
        upsert_tool["_meta"]["operation"],
        json!("conversations.upsert")
    );
    let import_tool = tools
        .iter()
        .find(|tool| tool["name"] == json!("conversations_import_turns"))
        .unwrap_or_else(|| panic!("conversations_import_turns is not listed: {listed}"));
    assert_eq!(
        import_tool["_meta"]["operation"],
        json!("conversations.import_turns")
    );

    // Both actions are in the agent MCP default allowlist and pass the machine-channel floor
    // for the default authority. (The exact licence-bearer -> default-list equality is asserted
    // in crates/api/tests/mcp_agent.rs and machine_login.rs.)
    let authority =
        conveyor_auth::ChannelAuthority::new("mcp", None, std::collections::BTreeMap::new());
    for action in ["conversations.upsert", "conversations.import_turns"] {
        assert!(
            conveyor_actions::channel::MCP_DEFAULT_ACTIONS.contains(&action),
            "{action} is missing from the agent MCP default allowlist"
        );
        let spec = conveyor_actions::registry()
            .get(action)
            .unwrap_or_else(|| panic!("{action} is not registered"));
        assert!(
            spec.permits_channel(&authority),
            "{action} must be permitted to the default mcp channel authority"
        );
    }

    // Both tools execute over `/mcp`, not only list.
    let created = mcp
        .call(
            "conversations_upsert",
            json!({"external_id": "mcp-conv", "channel": "web_chat"}),
            None,
        )
        .await;
    assert_eq!(created["isError"], json!(false), "{created}");
    assert_eq!(
        created["structuredContent"]["output"]["external_id"],
        json!("mcp-conv")
    );
    let imported = mcp
        .call(
            "conversations_import_turns",
            json!({
                "external_id": "mcp-conv",
                "turns": [{"seq": 1, "role": "user", "body": "over mcp"}]
            }),
            None,
        )
        .await;
    assert_eq!(imported["isError"], json!(false), "{imported}");
    assert_eq!(
        imported["structuredContent"]["output"]["inserted"],
        json!(1)
    );

    running.shutdown().await;
}

/// Input validation refuses malformed selectors, roles, seqs and batch duplicates with 422.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn validation_refuses_malformed_inputs() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "conversations.upsert",
            ALICE,
            json!({"external_id": " ", "channel": "web_chat"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");

    let conversation = upsert(&running, ALICE, "site-conv-1", "web_chat").await;
    let conversation_id = conversation["id"].as_str().expect("id").to_owned();
    for (selector, turns, field) in [
        (
            json!({"conversation_id": conversation_id, "external_id": "site-conv-1"}),
            json!([]),
            "conversation_id",
        ),
        (json!({}), json!([]), "conversation_id"),
        (
            json!({"external_id": "site-conv-1"}),
            json!([{"seq": 0, "role": "user", "body": "x"}]),
            "turns[0].seq",
        ),
        (
            json!({"external_id": "site-conv-1"}),
            json!([{"seq": 1, "role": "tool", "body": "x"}]),
            "turns[0].role",
        ),
        (
            json!({"external_id": "site-conv-1"}),
            json!([
                {"seq": 1, "role": "user", "body": "x"},
                {"seq": 1, "role": "assistant", "body": "y"}
            ]),
            "turns[1].seq",
        ),
    ] {
        let (status, body) = import_turns(&running, ALICE, selector, turns).await;
        assert_eq!(status, 422, "expected 422 for {field}: {body}");
        assert_eq!(
            body["errors"][0]["field"],
            json!(field),
            "the refusal names {field}: {body}"
        );
    }
    running.shutdown().await;
}
