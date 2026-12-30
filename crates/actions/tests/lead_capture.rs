//! #2377 U3 and #4595 — `lead.capture` makes one lead card per sender, keeps repeat content on it
//! and holds enquiries over a limit for review instead of losing them.
//!
//! @verify=U3-LEAD.1 one request yields exactly one lead card of the `lead` type.
//! @verify=U3-LEAD.2 an identical repeat returns the existing outcome.
//!
//! U3-LEAD.3 and U3-LEAD.4 (the 4th enquiry per address and the 21st per source refused) are
//! superseded by LEADLIM.3: those enquiries are now held.

use std::sync::Arc;

use crate::support;

use conveyor_actions::{ActionError, InvokeOutcome, InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use serde_json::{Value, json};
use uuid::Uuid;

async fn call(
    pg: &support::Pg,
    seeded: &support::Seeded,
    input: Value,
) -> Result<InvokeOutcome, ActionError> {
    call_as(pg, seeded, "lead.capture", "user", input).await
}

async fn call_as(
    pg: &support::Pg,
    seeded: &support::Seeded,
    action: &str,
    actor_kind: &str,
    input: Value,
) -> Result<InvokeOutcome, ActionError> {
    invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        InvokeRequest {
            credential_alias: None,
            action: action.to_owned(),
            input,
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id: seeded.user_id,
            actor_kind: actor_kind.to_owned(),
            role: Role::Admin,
            policy: Default::default(),
            authority: conveyor_actions::Authority::Role,
            request_id: Some("rid-lead-capture".to_owned()),
            trace_id: None,
            depth: 0,
            app_key: "conveyor-test".to_owned(),
            usage: None,
        },
    )
    .await
}

fn output(outcome: &InvokeOutcome) -> &Value {
    &outcome.body["output"]
}

async fn count(
    pg: &support::Pg,
    seeded: &support::Seeded,
    table: &str,
    key: &str,
    value: &str,
) -> i64 {
    let sql = format!("SELECT count(*)::bigint FROM {table} WHERE tenant_id = $1 AND {key} = $2");
    sqlx::query_scalar::<_, i64>(sqlx::AssertSqlSafe(sql))
        .bind(seeded.tenant_id)
        .bind(value)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count rows")
}

/// @verify=U3-LEAD.1
/// @verify=U3-LEAD.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn one_request_makes_one_card_and_a_repeat_returns_the_same_outcome() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let first = call(
        &pg,
        &seeded,
        json!({
            "address": "Ada@Example.com ",
            "source": "merqi-site",
            "name": "Ada",
            "message": "Please send the book",
            "site": "merqi",
            "locale": "en",
            "utm": {"utm_source": "site"},
        }),
    )
    .await
    .unwrap_or_else(|error| panic!("lead.capture refused: {} — {}", error.code, error.detail));
    assert_eq!(first.status, 201, "{}", first.body);
    let first_out = output(&first);
    assert_eq!(first_out["deduplicated"], json!(false));
    assert_eq!(first_out["address"], json!("ada@example.com"));
    assert_eq!(first_out["source"], json!("merqi-site"));
    assert_eq!(first_out["card_type_code"], json!("lead"));
    let card_id = first_out["card_id"].as_str().expect("card_id");
    let capture_id = first_out["capture_id"].as_str().expect("capture_id");
    let created_at = first_out["created_at"].clone();

    let cards: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM card WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(Uuid::parse_str(card_id).expect("card uuid"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("count the lead card");
    assert_eq!(cards, 1, "one card for one request");
    let (card_type_code, meta): (String, Value) = sqlx::query_as(
        "SELECT t.code, c.meta
           FROM card c
           JOIN card_type t ON t.tenant_id = c.tenant_id AND t.id = c.card_type_id
          WHERE c.tenant_id = $1 AND c.id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(card_id).expect("card uuid"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the lead card");
    assert_eq!(card_type_code, "lead");
    assert_eq!(meta["address"], json!("ada@example.com"));
    assert_eq!(meta["source"], json!("merqi-site"));
    assert_eq!(meta["site"], json!("merqi"));
    assert_eq!(meta["utm"]["utm_source"], json!("site"));

    // The same enquiry again: same outcome, no second card or capture row.
    let second = call(
        &pg,
        &seeded,
        json!({
            "address": " ada@EXAMPLE.com ",
            "source": "merqi-site",
            "name": "Ada",
            "message": "Please send the book ",
            "site": "merqi",
            "locale": "en",
            "utm": {"utm_source": "site"},
        }),
    )
    .await
    .expect("the repeat returns the existing outcome");
    assert_eq!(second.status, 200, "{}", second.body);
    let second_out = output(&second);
    assert_eq!(second_out["deduplicated"], json!(true));
    assert_eq!(second_out["card_id"], json!(card_id));
    assert_eq!(second_out["capture_id"], json!(capture_id));
    assert_eq!(second_out["created_at"], created_at);
    assert_eq!(
        count(&pg, &seeded, "lead_capture", "address", "ada@example.com").await,
        1,
        "no second capture row"
    );
    let total_cards: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM card WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count cards");
    assert_eq!(total_cards, 1, "still exactly one lead card");
}

/// Count one tenant's rows in a table.
async fn total(pg: &support::Pg, seeded: &support::Seeded, table: &str) -> i64 {
    let sql = format!("SELECT count(*)::bigint FROM {table} WHERE tenant_id = $1");
    sqlx::query_scalar::<_, i64>(sqlx::AssertSqlSafe(sql))
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count rows")
}

/// Everything a held enquiry must not cause: cards, comments, events, queued jobs, captures.
async fn triggered(pg: &support::Pg, seeded: &support::Seeded) -> Vec<i64> {
    let mut counts = Vec::new();
    for table in ["card", "comment", "event", "job", "lead_capture"] {
        counts.push(total(pg, seeded, table).await);
    }
    counts
}

async fn set_limits(pg: &support::Pg, seeded: &support::Seeded, limits: Value) {
    sqlx::query(
        "UPDATE tenant SET settings = jsonb_build_object('lead_intake', $2::jsonb) WHERE id = $1",
    )
    .bind(seeded.tenant_id)
    .bind(limits)
    .execute(&pg.super_pool)
    .await
    .expect("set the tenant's intake limits");
}

fn enquiry(address: &str, source: &str, message: &str) -> Value {
    json!({"address": address, "source": source, "message": message})
}

async fn capture(pg: &support::Pg, seeded: &support::Seeded, input: Value) -> InvokeOutcome {
    call(pg, seeded, input)
        .await
        .unwrap_or_else(|error| panic!("lead.capture refused: {} — {}", error.code, error.detail))
}

/// Send one enquiry per address, all at the same time.
async fn capture_at_once(
    pg: &Arc<support::Pg>,
    seeded: &Arc<support::Seeded>,
    addresses: Vec<String>,
) -> Vec<InvokeOutcome> {
    let mut calls = tokio::task::JoinSet::new();
    for address in addresses {
        let (pg, seeded) = (Arc::clone(pg), Arc::clone(seeded));
        calls.spawn(async move { capture(&pg, &seeded, enquiry(&address, "site", "Hello")).await });
    }
    calls.join_all().await
}

async fn held_list(pg: &support::Pg, seeded: &support::Seeded) -> Value {
    let outcome = call_as(pg, seeded, "lead.held_list", "user", json!({}))
        .await
        .unwrap_or_else(|error| panic!("lead.held_list: {} — {}", error.code, error.detail));
    output(&outcome).clone()
}

async fn decide(
    pg: &support::Pg,
    seeded: &support::Seeded,
    id: &str,
    decision: &str,
) -> Result<Value, ActionError> {
    call_as(
        pg,
        seeded,
        "lead.held_decide",
        "user",
        json!({"ids": [id], "decision": decision}),
    )
    .await
    .map(|outcome| output(&outcome)["items"][0].clone())
}

/// Capture one enquiry for a tenant whose limits let one per source through, then a second that is
/// held; return the held enquiry's id.
async fn one_held(pg: &support::Pg, seeded: &support::Seeded, message: &str) -> String {
    set_limits(pg, seeded, json!({"per_source_daily": 1})).await;
    capture(pg, seeded, enquiry("first@example.com", "site", "first")).await;
    let held = capture(pg, seeded, enquiry("second@example.com", "site", message)).await;
    assert!(output(&held).get("card_id").is_none(), "{}", held.body);
    output(&held)["capture_id"]
        .as_str()
        .expect("the held enquiry id")
        .to_owned()
}

/// @verify=LEADLIM.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_second_message_is_kept_on_the_same_lead() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let first = capture(&pg, &seeded, enquiry("ada@example.com", "site", "Hello")).await;
    let second = capture(
        &pg,
        &seeded,
        json!({
            "address": "ada@example.com",
            "source": "campaign",
            "message": "My phone number is in the details",
            "consent_to_contact": true,
            "meta": {"phone": "555-0100"},
        }),
    )
    .await;
    assert_eq!(second.status, 200, "{}", second.body);
    assert_eq!(output(&second)["deduplicated"], json!(true));
    assert_eq!(output(&second)["card_id"], output(&first)["card_id"]);
    assert_eq!(total(&pg, &seeded, "card").await, 1, "no second card");
    assert_eq!(total(&pg, &seeded, "lead_capture").await, 2);
    let body: String = sqlx::query_scalar("SELECT body FROM comment WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("one comment carries the repeat");
    for part in [
        "My phone number is in the details",
        "campaign",
        "555-0100",
        "Consent to contact: yes",
    ] {
        assert!(body.contains(part), "{part:?} is missing from {body}");
    }

    // An archived lead is finished work: the next message starts a new one.
    sqlx::query("UPDATE card SET archived_at = now() WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .execute(&pg.super_pool)
        .await
        .expect("archive the lead");
    let third = capture(&pg, &seeded, enquiry("ada@example.com", "site", "Again")).await;
    assert_eq!(third.status, 201, "{}", third.body);
    assert_ne!(output(&third)["card_id"], output(&first)["card_id"]);
}

/// @verify=LEADLIM.2
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn concurrent_identical_enquiries_make_one_lead() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (pg, seeded) = (Arc::new(pg), Arc::new(seeded));
    let addresses = vec!["ada@example.com".to_owned(); 8];
    let outcomes = capture_at_once(&pg, &seeded, addresses).await;
    for outcome in &outcomes {
        assert_eq!(output(outcome)["card_id"], output(&outcomes[0])["card_id"]);
    }
    assert_eq!(total(&pg, &seeded, "card").await, 1);
    assert_eq!(total(&pg, &seeded, "lead_capture").await, 1);
    assert_eq!(total(&pg, &seeded, "comment").await, 0);
}

/// @verify=LEADLIM.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn over_a_soft_limit_the_enquiry_is_held_and_triggers_nothing() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    sqlx::query(
        "INSERT INTO webhook_subscription (tenant_id, url) VALUES ($1, 'https://example.com/hook')",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("subscribe to every event");

    // Two enquiries go straight through; each limit in turn then stops the third.
    set_limits(&pg, &seeded, json!({"per_address_daily": 2})).await;
    capture(&pg, &seeded, enquiry("ada@example.com", "site", "one")).await;
    capture(&pg, &seeded, enquiry("ada@example.com", "site", "two")).await;
    let before = triggered(&pg, &seeded).await;
    assert!(before[3] >= 2, "the webhook fires for recorded enquiries");

    for (limits, address, source, reason) in [
        (
            json!({"per_address_daily": 2}),
            "ada@example.com",
            "site",
            "address_limit",
        ),
        (
            json!({"per_source_daily": 2}),
            "bob@example.com",
            "site",
            "source_limit",
        ),
        (
            json!({"per_tenant_daily": 2}),
            "cy@example.com",
            "other",
            "tenant_limit",
        ),
    ] {
        set_limits(&pg, &seeded, limits).await;
        let message = format!("held by {reason}");
        let held = capture(&pg, &seeded, enquiry(address, source, &message)).await;
        assert_eq!(held.status, 201, "{}", held.body);
        assert!(output(&held).get("card_id").is_none(), "{}", held.body);
        assert!(!held.body.to_string().contains("limit"), "{}", held.body);
        // A resend of a held enquiry is not held twice.
        let again = capture(&pg, &seeded, enquiry(address, source, &message)).await;
        assert_eq!(output(&again)["capture_id"], output(&held)["capture_id"]);

        let list = held_list(&pg, &seeded).await;
        let items = list["items"].as_array().expect("items");
        let row = items
            .iter()
            .find(|row| row["id"] == output(&held)["capture_id"])
            .expect("the held enquiry is listed");
        assert_eq!(row["reason"], json!(reason));
        assert_eq!(row["message"], json!(message));
        assert_eq!(row["address"], json!(address));
    }
    assert_eq!(held_list(&pg, &seeded).await["held_total"], json!(3));
    assert_eq!(
        triggered(&pg, &seeded).await,
        before,
        "a held enquiry writes no card, comment, event, job or capture"
    );
}

/// @verify=LEADLIM.4
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn concurrent_enquiries_never_pass_the_source_limit() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    set_limits(&pg, &seeded, json!({"per_source_daily": 2})).await;
    let (pg, seeded) = (Arc::new(pg), Arc::new(seeded));
    let addresses = (0..8).map(|n| format!("reader-{n}@example.com")).collect();
    capture_at_once(&pg, &seeded, addresses).await;
    assert_eq!(total(&pg, &seeded, "card").await, 2);
    assert_eq!(held_list(&pg, &seeded).await["held_total"], json!(6));
}

/// @verify=LEADLIM.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn limits_follow_the_tenant_settings() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    assert_eq!(
        held_list(&pg, &seeded).await["limits"],
        json!({"per_address_daily": 5, "per_source_daily": 100, "per_tenant_daily": 200})
    );
    set_limits(
        &pg,
        &seeded,
        json!({"per_address_daily": 0, "per_source_daily": 7, "per_tenant_daily": "many"}),
    )
    .await;
    assert_eq!(
        held_list(&pg, &seeded).await["limits"],
        json!({"per_address_daily": 5, "per_source_daily": 7, "per_tenant_daily": 200})
    );
}

/// @verify=LEADLIM.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn at_the_held_ceiling_the_enquiry_is_refused_in_plain_words() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    set_limits(&pg, &seeded, json!({"per_tenant_daily": 1})).await;
    capture(&pg, &seeded, enquiry("first@example.com", "site", "first")).await;
    fill_held(&pg, &seeded, "site", 1_000).await;

    let error = call(&pg, &seeded, enquiry("late@example.com", "site", "late"))
        .await
        .expect_err("the source is at its held ceiling");
    assert_eq!((error.status, error.code), (429, "enquiry_not_recorded"));
    assert!(
        error.detail.contains("was not recorded"),
        "{}",
        error.detail
    );
    assert!(
        !error.detail.contains(|c: char| c.is_ascii_digit()) && !error.detail.contains("limit"),
        "the refusal names no limit: {}",
        error.detail
    );
    assert_eq!(total(&pg, &seeded, "lead_held_enquiry").await, 1_000);

    // Another source still has room, until the tenant's own ceiling.
    capture(&pg, &seeded, enquiry("late@example.com", "other", "late")).await;
    assert_eq!(total(&pg, &seeded, "lead_held_enquiry").await, 1_001);
    fill_held(&pg, &seeded, "third", 999).await;
    fill_held(&pg, &seeded, "fourth", 500).await;
    let error = call(&pg, &seeded, enquiry("late@example.com", "fifth", "late"))
        .await
        .expect_err("the tenant is at its held ceiling");
    assert_eq!(error.code, "enquiry_not_recorded");
    assert_eq!(total(&pg, &seeded, "lead_held_enquiry").await, 2_500);
}

async fn fill_held(pg: &support::Pg, seeded: &support::Seeded, source: &str, count: i32) {
    sqlx::query(
        "INSERT INTO lead_held_enquiry (tenant_id, source, reason, address, content, content_sha256)
         SELECT $1, $2, 'source_limit', 'flood-' || n || '@example.com',
                '{\"name\": \"n\", \"message\": \"m\", \"meta\": {}}'::jsonb, 'hash-' || n
           FROM generate_series(1, $3) AS n",
    )
    .bind(seeded.tenant_id)
    .bind(source)
    .bind(count)
    .execute(&pg.super_pool)
    .await
    .expect("fill the held list");
}

/// @verify=LEADLIM.7
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_oversized_message_is_refused_and_not_stored() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let longest = "é".repeat(10_000);
    let error = call(
        &pg,
        &seeded,
        enquiry("ada@example.com", "site", &format!("{longest}é")),
    )
    .await
    .expect_err("one character too many");
    assert_eq!(error.status, 422);
    assert_eq!(error.errors[0].field, "message");
    assert_eq!(error.errors[0].code, "too_large");
    assert_eq!(total(&pg, &seeded, "card").await, 0);
    assert_eq!(total(&pg, &seeded, "lead_held_enquiry").await, 0);
    capture(&pg, &seeded, enquiry("ada@example.com", "site", &longest)).await;
}

/// @verify=LEADLIM.8
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_released_enquiry_becomes_a_lead_once() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let id = one_held(&pg, &seeded, "a real question").await;

    let error = call_as(
        &pg,
        &seeded,
        "lead.held_decide",
        "agent",
        json!({"ids": [&id], "decision": "release"}),
    )
    .await
    .expect_err("only a person decides");
    assert_eq!((error.status, error.code), (403, "person_required"));

    let released = decide(&pg, &seeded, &id, "release").await.expect("release");
    assert_eq!(released["status"], json!("released"));
    let again = decide(&pg, &seeded, &id, "release").await.expect("repeat");
    assert_eq!(again["card_id"], released["card_id"]);
    assert_eq!(total(&pg, &seeded, "card").await, 2, "released once");

    let card_id = Uuid::parse_str(released["card_id"].as_str().expect("card id")).expect("uuid");
    let (description, meta): (String, Value) =
        sqlx::query_as("SELECT description, meta FROM card WHERE id = $1")
            .bind(card_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the released lead");
    assert_eq!(description, "a real question");
    assert_eq!(meta["address"], json!("second@example.com"));
    assert!(meta["received_at"].is_string(), "{meta}");
    let events: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM event WHERE aggregate_id = $1 AND type = 'card.created'",
    )
    .bind(card_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count events");
    assert_eq!(
        events, 1,
        "a released enquiry is announced like any new lead"
    );
    let kept: (Option<String>, Option<Value>) =
        sqlx::query_as("SELECT address, content FROM lead_held_enquiry WHERE id = $1")
            .bind(Uuid::parse_str(&id).expect("uuid"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("the decided row");
    assert_eq!(kept, (None, None), "the content lives on the card only");

    // The release did not use up the limit: with room for two, the next real enquiry gets in.
    set_limits(&pg, &seeded, json!({"per_source_daily": 2})).await;
    let next = capture(&pg, &seeded, enquiry("third@example.com", "site", "next")).await;
    assert!(output(&next)["card_id"].is_string(), "{}", next.body);

    let error = decide(&pg, &seeded, &id, "dismiss")
        .await
        .expect_err("a released enquiry cannot be dismissed");
    assert_eq!(error.code, "enquiry_already_decided");
}

/// @verify=LEADLIM.9
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_dismissed_enquiry_is_erased() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let id = one_held(&pg, &seeded, "buy cheap things").await;
    let dismissed = decide(&pg, &seeded, &id, "dismiss").await.expect("dismiss");
    assert_eq!(dismissed["status"], json!("dismissed"));
    assert!(dismissed.get("card_id").is_none());

    let row: Value =
        sqlx::query_scalar("SELECT to_jsonb(h) FROM lead_held_enquiry h WHERE id = $1")
            .bind(Uuid::parse_str(&id).expect("uuid"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("the decision record stays");
    let text = row.to_string();
    assert!(
        !text.contains("second@example.com") && !text.contains("cheap"),
        "{text}"
    );
    assert_eq!(row["decided_by"], json!(seeded.user_id));
    assert_eq!(total(&pg, &seeded, "card").await, 1, "no card for it");
    assert_eq!(held_list(&pg, &seeded).await["held_total"], json!(0));
    let error = decide(&pg, &seeded, &id, "release")
        .await
        .expect_err("nothing is left to release");
    assert_eq!(error.code, "enquiry_already_decided");
}

/// @verify=LEADLIM.10
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn held_enquiries_are_tenant_isolated() {
    let pg = support::Pg::fresh().await;
    let one = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let two = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let id = one_held(&pg, &one, "private").await;

    let list = held_list(&pg, &two).await;
    assert_eq!(list["items"], json!([]));
    assert_eq!(list["held_total"], json!(0));
    assert_eq!(list["limits"]["per_source_daily"], json!(100));
    for decision in ["release", "dismiss"] {
        let error = decide(&pg, &two, &id, decision)
            .await
            .expect_err("another tenant's enquiry does not exist here");
        assert_eq!(error.status, 404);
    }
    let other = capture(&pg, &two, enquiry("second@example.com", "site", "private")).await;
    assert!(output(&other)["card_id"].is_string(), "{}", other.body);
    assert_eq!(held_list(&pg, &one).await["held_total"], json!(1));
}
