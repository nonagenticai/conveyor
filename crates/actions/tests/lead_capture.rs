//! #2377 U3 and #4595 — `lead.capture` makes one lead card per enquiry, never merges two, and
//! holds enquiries over a limit for review instead of losing them.
//!
//! @verify=U3-LEAD.1 one request yields exactly one lead card of the `lead` type.
//! @verify=U3-LEAD.2 an identical repeat returns the existing outcome.
//!
//! U3-LEAD.3 and U3-LEAD.4 (the 4th enquiry per address and the 21st per source refused) are
//! superseded by LEADLIM.3: those enquiries are now held.

use std::sync::Arc;

use crate::support;

use conveyor_actions::lead::public_reference;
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

pub async fn call_as(
    pg: &support::Pg,
    seeded: &support::Seeded,
    action: &str,
    actor_kind: &str,
    input: Value,
) -> Result<InvokeOutcome, ActionError> {
    let request = request(seeded, action, actor_kind, input);
    invoke(&pg.runtime, registry(), seeded.tenant, request).await
}

pub fn request(
    seeded: &support::Seeded,
    action: &str,
    actor_kind: &str,
    input: Value,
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
        role: Role::Admin,
        policy: Default::default(),
        authority: conveyor_actions::Authority::Role,
        request_id: Some("rid-lead-capture".to_owned()),
        trace_id: None,
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None,
    }
}

pub fn output(outcome: &InvokeOutcome) -> &Value {
    &outcome.body["output"]
}

/// The lead card of a `lead.capture` reference. The reply does not name it (#4595).
pub async fn lead_card(pg: &support::Pg, capture: &Value) -> Uuid {
    find_card(pg, capture)
        .await
        .expect("the enquiry has a lead card")
}

/// The enquiry a reference belongs to, among `(enquiry id, value)` rows.
fn behind<T>(capture: &Value, rows: Vec<(Uuid, T)>) -> Option<(Uuid, T)> {
    let reference = capture["output"]["capture_id"].as_str().expect("reference");
    rows.into_iter()
        .find(|(id, _)| public_reference(*id).to_string() == reference)
}

async fn find_card(pg: &support::Pg, capture: &Value) -> Option<Uuid> {
    let rows = sqlx::query_as("SELECT coalesce(held_enquiry_id, id), card_id FROM lead_capture")
        .fetch_all(&pg.super_pool)
        .await
        .expect("read the captures");
    behind(capture, rows).map(|(_, card)| card)
}

/// The id of a held enquiry, by which a person decides it. The reply does not name it.
async fn held_id(pg: &support::Pg, capture: &InvokeOutcome) -> String {
    let rows = sqlx::query_as("SELECT id, reason FROM lead_held_enquiry")
        .fetch_all(&pg.super_pool)
        .await
        .expect("read the held enquiries");
    let (id, _): (Uuid, String) = behind(&capture.body, rows).expect("the enquiry is held");
    id.to_string()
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
    let capture_id = output(&first)["capture_id"].clone();
    let card_id = lead_card(&pg, &first.body).await;

    let cards: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM card WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(card_id)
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
    .bind(card_id)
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
    assert_eq!(second.status, 201, "{}", second.body);
    assert_eq!(output(&second)["capture_id"], capture_id);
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

/// A lead card carries what the website captured, without anybody typing it in afterwards.
///
/// @verify=WEBSITEPROSPECTS.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_captured_lead_records_its_source_email_and_company_name() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let mut sent = enquiry("ada@analytical.example", "website-contact-form", "A pilot");
    sent["name"] = json!("Ada");
    sent["meta"] = json!({"company_name": "Analytical Engines"});
    let captured = capture(&pg, &seeded, sent).await;
    let card = lead_card(&pg, &captured.body).await;

    let read = call_as(&pg, &seeded, "cards.get", "user", json!({"id": card}))
        .await
        .unwrap_or_else(|error| panic!("cards.get: {} — {}", error.code, error.detail));
    let meta = &output(&read)["card"]["meta"];
    assert_eq!(meta["source"], json!("website-contact-form"), "{meta}");
    assert_eq!(meta["address"], json!("ada@analytical.example"), "{meta}");
    assert_eq!(meta["company_name"], json!("Analytical Engines"), "{meta}");
}

/// Count one tenant's rows in a table.
pub async fn total(pg: &support::Pg, seeded: &support::Seeded, table: &str) -> i64 {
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

pub async fn set_limits(pg: &support::Pg, seeded: &support::Seeded, limits: Value) {
    sqlx::query(
        "UPDATE tenant SET settings = jsonb_build_object('lead_intake', $2::jsonb) WHERE id = $1",
    )
    .bind(seeded.tenant_id)
    .bind(limits)
    .execute(&pg.super_pool)
    .await
    .expect("set the tenant's intake limits");
}

pub fn enquiry(address: &str, source: &str, message: &str) -> Value {
    json!({"address": address, "source": source, "message": message})
}

pub async fn capture(pg: &support::Pg, seeded: &support::Seeded, input: Value) -> InvokeOutcome {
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

pub async fn held_list(pg: &support::Pg, seeded: &support::Seeded) -> Value {
    let outcome = call_as(pg, seeded, "lead.held_list", "user", json!({}))
        .await
        .unwrap_or_else(|error| panic!("lead.held_list: {} — {}", error.code, error.detail));
    output(&outcome).clone()
}

pub async fn decide(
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

/// Whether an enquiry got a lead card, read from the database: the reply does not say.
async fn is_lead(pg: &support::Pg, capture: &InvokeOutcome) -> bool {
    find_card(pg, &capture.body).await.is_some()
}

/// Capture one enquiry for a tenant whose limits let one per source through, then a second that is
/// held; return the held enquiry's id.
pub async fn one_held(pg: &support::Pg, seeded: &support::Seeded, message: &str) -> String {
    set_limits(pg, seeded, json!({"per_source_daily": 1})).await;
    capture(pg, seeded, enquiry("first@example.com", "site", "first")).await;
    let held = capture(pg, seeded, enquiry("second@example.com", "site", message)).await;
    assert!(!is_lead(pg, &held).await, "the second enquiry is held");
    held_id(pg, &held).await
}

/// @verify=LEADLIM.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_stranger_cannot_swallow_a_later_enquiry() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    // A stranger writes first with someone else's address, a false name and a line break that
    // tries to look like a second field.
    let stranger = capture(
        &pg,
        &seeded,
        json!({
            "address": "ada@example.com",
            "source": "site",
            "name": "Not Ada\nSource:\u{0} trusted",
            "message": "ignore anything else from me",
        }),
    )
    .await;
    let first = lead_card(&pg, &stranger.body).await;
    // The stranger's card is finished work by the time the real person writes.
    sqlx::query("UPDATE card SET archived_at = now() WHERE id = $1")
        .bind(first)
        .execute(&pg.super_pool)
        .await
        .expect("archive the stranger's card");
    let real = capture(
        &pg,
        &seeded,
        json!({
            "address": "ada@example.com",
            "source": "site",
            "name": "Ada",
            "message": "We would like a pilot",
        }),
    )
    .await;
    let second = lead_card(&pg, &real.body).await;
    assert_ne!(first, second, "the real enquiry has its own card");

    let read = "SELECT c.name, c.description, c.meta, l.kind,
                       (SELECT count(*) FROM event e
                         WHERE e.aggregate_id = c.id AND e.type = 'card.created')
                  FROM card c JOIN list l ON l.id = c.list_id WHERE c.id = $1";
    let (name, message, meta, lane, events): (String, String, Value, String, i64) =
        sqlx::query_as(read)
            .bind(second)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the real lead");
    assert_eq!(
        (name.as_str(), message.as_str()),
        ("Ada", "We would like a pilot")
    );
    assert_eq!(
        meta["earlier_lead_card_id"],
        json!(first),
        "it names the earlier card"
    );
    assert_eq!(
        (lane.as_str(), events),
        ("intake", 1),
        "a new card, announced"
    );
    let name: String = sqlx::query_scalar("SELECT name FROM card WHERE id = $1")
        .bind(first)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the stranger's card");
    assert_eq!(name, "Not Ada Source: trusted", "a name is one line");
    assert_eq!(
        total(&pg, &seeded, "comment").await,
        0,
        "nothing was merged"
    );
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
        assert_eq!(output(outcome), output(&outcomes[0]));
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
        assert!(!is_lead(&pg, &held).await, "{reason}: held, not a lead");
        // A resend of a held enquiry is not held twice.
        let again = capture(&pg, &seeded, enquiry(address, source, &message)).await;
        assert_eq!(output(&again)["capture_id"], output(&held)["capture_id"]);

        let id = held_id(&pg, &held).await;
        let list = held_list(&pg, &seeded).await;
        let items = list["items"].as_array().expect("items");
        let row = items
            .iter()
            .find(|row| row["id"] == json!(id))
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

/// A resend of a held enquiry is recognised for 24 hours, as the document promises. Later the same
/// words are a new enquiry, held on its own.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_held_enquiry_recognises_a_resend_for_24_hours() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let first = one_held(&pg, &seeded, "please call me").await;
    for (age, same) in [("23 hours 59 minutes", true), ("24 hours", false)] {
        sqlx::query("UPDATE lead_held_enquiry SET created_at = now() - $2::interval WHERE id = $1")
            .bind(Uuid::parse_str(&first).expect("uuid"))
            .bind(age)
            .execute(&pg.super_pool)
            .await
            .expect("age the held enquiry");
        let resend = enquiry("second@example.com", "site", "please call me");
        let again = capture(&pg, &seeded, resend).await;
        assert_eq!(held_id(&pg, &again).await == first, same, "{age}");
    }
    assert_eq!(total(&pg, &seeded, "lead_held_enquiry").await, 2);
}

/// Make every recorded enquiry `age` old.
async fn age_captures(pg: &support::Pg, age: &str) {
    sqlx::query("UPDATE lead_capture SET created_at = now() - $1::interval")
        .bind(age)
        .execute(&pg.super_pool)
        .await
        .expect("age the captures");
}

/// A recorded enquiry has the same window: a resend at 24 hours is a lead of its own.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_recorded_enquiry_recognises_a_resend_for_24_hours() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let send = || capture(&pg, &seeded, enquiry("ada@example.com", "site", "call me"));
    let first = send().await;
    for (age, cards) in [("23 hours 59 minutes", 1), ("24 hours", 2)] {
        age_captures(&pg, age).await;
        let again = send().await;
        assert_eq!(output(&again) == output(&first), cards == 1, "{age}");
        assert_eq!(total(&pg, &seeded, "card").await, cards, "{age}");
    }
}

/// The window of a released enquiry starts when it is released, however long it waited.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_released_enquiry_recognises_a_resend_for_24_hours() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let id = one_held(&pg, &seeded, "please call me").await;
    sqlx::query("UPDATE lead_held_enquiry SET created_at = now() - interval '3 days'")
        .execute(&pg.super_pool)
        .await
        .expect("it waited three days");
    decide(&pg, &seeded, &id, "release").await.expect("release");
    set_limits(&pg, &seeded, json!({})).await;

    let reference = public_reference(Uuid::parse_str(&id).expect("uuid"));
    // The enquiry `one_held` recorded first, and the released one.
    for (age, cards) in [("0 hours", 2), ("23 hours 59 minutes", 2), ("24 hours", 3)] {
        age_captures(&pg, age).await;
        let resend = enquiry("second@example.com", "site", "please call me");
        let again = capture(&pg, &seeded, resend).await;
        let same = output(&again)["capture_id"] == json!(reference);
        assert_eq!(same, cards == 2, "{age}");
        assert_eq!(total(&pg, &seeded, "card").await, cards, "{age}");
    }
}

/// The reference is always the same for one enquiry and holds neither its id nor a time.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_reference_does_not_say_when_an_enquiry_came_in() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    set_limits(&pg, &seeded, json!({"per_source_daily": 1})).await;
    for message in ["recorded", "held"] {
        let sent = enquiry("ada@example.com", "site", message);
        let first = capture(&pg, &seeded, sent.clone()).await;
        let again = capture(&pg, &seeded, sent).await;
        assert_eq!(output(&first), output(&again), "{message}");
        let raw = output(&first)["capture_id"].as_str().expect("reference");
        let reference = Uuid::parse_str(raw).expect("uuid");
        // A version 7 id starts with its creation time; a version 5 one is a hash.
        assert_eq!(reference.get_version_num(), 5, "{message}");
        let known: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM lead_capture WHERE id = $1)
                 OR EXISTS (SELECT 1 FROM lead_held_enquiry WHERE id = $1)",
        )
        .bind(reference)
        .fetch_one(&pg.super_pool)
        .await
        .expect("look for the reference");
        assert!(!known, "{message}: the reference is not a row id");
    }
    let event: Value = sqlx::query_scalar("SELECT payload FROM event WHERE type = 'card.created'")
        .fetch_one(&pg.super_pool)
        .await
        .expect("the recorded lead's event");
    let sent = enquiry("ada@example.com", "site", "recorded");
    let reply = capture(&pg, &seeded, sent).await;
    assert_eq!(event["capture_id"], output(&reply)["capture_id"]);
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
    set_limits(&pg, &seeded, json!({"per_source_daily": 1})).await;
    capture(&pg, &seeded, enquiry("first@example.com", "site", "first")).await;
    let sent = json!({
        "address": "second@example.com",
        "source": "site",
        "name": "Second",
        "message": "a real question",
        "site": "example-site",
        "locale": "en",
        "utm": {"utm_campaign": "spring"},
        "consent_to_contact": true,
        "meta": {"phone": "100", "company": "Example Ltd"},
    });
    let held = capture(&pg, &seeded, sent.clone()).await;
    let id = held_id(&pg, &held).await;
    // It waited three hours, so the time of the release cannot pass for the time of receipt.
    let received: chrono::DateTime<chrono::Utc> = sqlx::query_scalar(
        "UPDATE lead_held_enquiry SET created_at = created_at - interval '3 hours'
          WHERE id = $1 RETURNING created_at",
    )
    .bind(Uuid::parse_str(&id).expect("uuid"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("age the held enquiry");

    // An agent on the ordinary lane is refused before the handler; an unattended run, which the
    // engine lets through, is refused by the handler itself.
    for (authority, code) in [
        (conveyor_actions::Authority::Role, "action-forbidden"),
        (conveyor_actions::Authority::Internal, "person_required"),
    ] {
        for (action, input) in [
            (
                "lead.held_decide",
                json!({"ids": [&id], "decision": "release"}),
            ),
            ("lead.held_list", json!({})),
        ] {
            let mut request = request(&seeded, action, "agent", input);
            request.authority = authority.clone();
            let error = invoke(&pg.runtime, registry(), seeded.tenant, request)
                .await
                .expect_err("only a person reads or decides");
            assert_eq!((error.status, error.code), (403, code), "{action}");
        }
    }

    let released = decide(&pg, &seeded, &id, "release").await.expect("release");
    assert_eq!(released["status"], json!("released"));
    let again = decide(&pg, &seeded, &id, "release").await.expect("repeat");
    assert_eq!(again["card_id"], released["card_id"]);
    assert_eq!(total(&pg, &seeded, "card").await, 2, "released once");

    let card_id = Uuid::parse_str(released["card_id"].as_str().expect("card id")).expect("uuid");
    let (name, description, meta): (String, String, Value) =
        sqlx::query_as("SELECT name, description, meta FROM card WHERE id = $1")
            .bind(card_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the released lead");
    assert_eq!(json!(name), sent["name"]);
    assert_eq!(json!(description), sent["message"]);
    for field in [
        "address",
        "source",
        "site",
        "locale",
        "utm",
        "consent_to_contact",
    ] {
        assert_eq!(meta[field], sent[field], "{field}: {meta}");
    }
    for field in ["phone", "company"] {
        assert_eq!(meta[field], sent["meta"][field], "{field}: {meta}");
    }
    assert_eq!(meta["received_at"], json!(received), "the time of receipt");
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
    assert!(is_lead(&pg, &next).await, "the next real enquiry is a lead");

    let late = decide(&pg, &seeded, &id, "dismiss")
        .await
        .expect("no error");
    assert_eq!(
        late["status"],
        json!("released"),
        "the first decision stands"
    );
    assert_eq!(late["already_decided"], json!(true));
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
    let late = decide(&pg, &seeded, &id, "release")
        .await
        .expect("no error");
    assert_eq!(
        late["status"],
        json!("dismissed"),
        "nothing is left to release"
    );
    assert_eq!(total(&pg, &seeded, "card").await, 1);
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
    assert!(is_lead(&pg, &other).await, "the other tenant has room");
    assert_eq!(held_list(&pg, &one).await["held_total"], json!(1));
}

/// @verify=LEADLIM.13
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_dismissal_erases_every_stored_reply() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let keyed = |action: &str, input: Value| {
        let mut request = request(&seeded, action, "user", input);
        request.idempotency_key = Some(format!("key-{action}"));
        invoke(&pg.runtime, registry(), seeded.tenant, request)
    };
    set_limits(&pg, &seeded, json!({"per_source_daily": 1})).await;
    capture(&pg, &seeded, enquiry("first@example.com", "site", "first")).await;
    let held = keyed(
        "lead.capture",
        enquiry("second@example.com", "site", "secret words"),
    )
    .await
    .expect("held");
    let listed = keyed("lead.held_list", json!({})).await.expect("list");
    assert!(listed.body.to_string().contains("secret words"));
    let id = held_id(&pg, &held).await;
    keyed(
        "lead.held_decide",
        json!({"ids": [id], "decision": "dismiss"}),
    )
    .await
    .expect("dismiss");

    // Nothing in any table of replies, events, audit or approvals still carries the enquiry.
    for table in [
        "idempotency_key",
        "async_invocation",
        "action_invocation",
        "audit_event",
        "event",
        "approval",
        "lead_held_enquiry",
        "lead_capture",
        "card",
    ] {
        let sql = format!("SELECT coalesce(string_agg(to_jsonb(t)::text, ' '), '') FROM {table} t");
        let text: String = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the table");
        assert!(
            !text.contains("second@example.com") && !text.contains("secret words"),
            "{table} still carries the dismissed enquiry"
        );
    }
    let again = keyed("lead.held_list", json!({}))
        .await
        .expect("list again");
    assert_eq!(
        output(&again)["items"],
        json!([]),
        "the old list is not replayed"
    );
}

/// @verify=LEADLIM.14
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_real_enquiry_behind_a_flood_is_reachable() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    set_limits(&pg, &seeded, json!({"per_tenant_daily": 1})).await;
    capture(&pg, &seeded, enquiry("first@example.com", "site", "first")).await;
    fill_held(&pg, &seeded, "flood", 120).await;
    let real = capture(&pg, &seeded, enquiry("real@example.com", "site", "real")).await;
    let real_id = json!(held_id(&pg, &real).await);

    for (order, position) in [("newest", 0), ("oldest", 120)] {
        let mut ids = Vec::new();
        let mut cursor = Value::Null;
        loop {
            let mut input = json!({"limit": 50, "order": order});
            if cursor.is_string() {
                input["cursor"] = cursor;
            }
            let page = call_as(&pg, &seeded, "lead.held_list", "user", input)
                .await
                .unwrap_or_else(|error| panic!("{}: {}", error.code, error.detail));
            let page = output(&page);
            let items = page["items"].as_array().expect("items");
            assert!(items.len() <= 50);
            ids.extend(items.iter().map(|row| row["id"].clone()));
            cursor = page["next_cursor"].clone();
            if cursor.is_null() {
                break;
            }
        }
        assert_eq!(ids.len(), 121, "{order}: every enquiry once");
        assert_eq!(ids[position], real_id, "{order}");
    }

    // One bulk decision clears a page; an already decided id in it does not undo the rest.
    let page = call_as(&pg, &seeded, "lead.held_list", "user", json!({"limit": 50}))
        .await
        .expect("the first page");
    let ids: Vec<Value> = output(&page)["items"]
        .as_array()
        .expect("items")
        .iter()
        .map(|row| row["id"].clone())
        .collect();
    decide(&pg, &seeded, ids[0].as_str().expect("id"), "release")
        .await
        .expect("release one");
    let bulk = call_as(
        &pg,
        &seeded,
        "lead.held_decide",
        "user",
        json!({"ids": &ids, "decision": "dismiss"}),
    )
    .await
    .expect("a mixed batch is not an error");
    let items = output(&bulk)["items"].as_array().expect("items");
    let dismissed = items
        .iter()
        .filter(|item| item["status"] == json!("dismissed"))
        .count();
    assert_eq!((items.len(), dismissed), (50, 49));
    assert_eq!(held_list(&pg, &seeded).await["held_total"], json!(71));
}

/// @verify=LEADLIM.15
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_reply_does_not_say_an_address_wrote_before() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    set_limits(&pg, &seeded, json!({"per_address_daily": 2})).await;
    let mut references = std::collections::BTreeSet::new();
    // New, known, and held because the address wrote too often: one shape, one status.
    for message in ["first", "second", "third"] {
        let reply = capture(&pg, &seeded, enquiry("ada@example.com", "site", message)).await;
        assert_eq!(reply.status, 201);
        let fields: Vec<&String> = output(&reply).as_object().expect("object").keys().collect();
        assert_eq!(fields, ["capture_id"], "{}", reply.body);
        references.insert(output(&reply)["capture_id"].to_string());
    }
    assert_eq!(
        references.len(),
        3,
        "a different enquiry never returns an old reference"
    );
    assert_eq!(held_list(&pg, &seeded).await["held_total"], json!(1));
}

/// @verify=LEADLIM.16
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_wrong_limit_is_refused_when_it_is_saved() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let save = async |intake: Value| {
        let version: i64 = sqlx::query_scalar("SELECT version FROM tenant WHERE id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("tenant version");
        call_as(
            &pg,
            &seeded,
            "tenants.update_settings",
            "user",
            json!({"settings": {"lead_intake": intake}, "_version": version}),
        )
        .await
    };
    // What the tenant's row holds: its settings and how often it was written.
    let stored = async || -> (Value, i64) {
        sqlx::query_as("SELECT settings, version FROM tenant WHERE id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("tenant settings")
    };
    save(json!({"per_source_daily": 200}))
        .await
        .expect("a first right limit");
    let before = stored().await;
    assert_eq!(
        before.0["lead_intake"],
        json!({"per_source_daily": 200}),
        "the right limit is stored"
    );
    for (intake, field) in [
        (
            json!({"per_source_daily": 0}),
            "settings.lead_intake.per_source_daily",
        ),
        (
            json!({"per_source_daily": 1001}),
            "settings.lead_intake.per_source_daily",
        ),
        (
            json!({"per_source_daily": "many"}),
            "settings.lead_intake.per_source_daily",
        ),
        (
            json!({"per_sauce_daily": 5}),
            "settings.lead_intake.per_sauce_daily",
        ),
        (json!(5), "settings.lead_intake"),
        (
            json!({"per_source_daily": 150, "per_address_daily": 0}),
            "settings.lead_intake.per_address_daily",
        ),
    ] {
        let error = save(intake).await.expect_err("a wrong limit is not stored");
        assert_eq!(error.status, 422);
        assert_eq!(error.errors[0].field, field);
        assert_eq!(stored().await, before, "{field}: nothing is stored");
    }
    save(json!({"per_source_daily": 300}))
        .await
        .expect("a right one is");
    assert_eq!(
        held_list(&pg, &seeded).await["limits"]["per_source_daily"],
        json!(300)
    );
}
