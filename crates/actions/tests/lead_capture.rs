//! #2377 U3 — `lead.capture` creates one lead card per request, dedupes inside ten minutes and
//! enforces the per-address and per-source daily caps.
//!
//! @verify=U3-LEAD.1 one request yields exactly one lead card of the `lead` type.
//! @verify=U3-LEAD.2 same-address repeat inside ten minutes returns the existing outcome.
//! @verify=U3-LEAD.3 the 4th capture for one address inside 24 hours is refused `429`.
//! @verify=U3-LEAD.4 the 21st capture for one source inside 24 hours is refused `429`.

#[path = "support/mod.rs"]
mod support;

use conveyor_actions::{ActionError, InvokeOutcome, InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use serde_json::{Value, json};
use uuid::Uuid;

async fn call(
    pg: &support::Pg,
    seeded: &support::Seeded,
    input: Value,
) -> Result<InvokeOutcome, ActionError> {
    invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        InvokeRequest {
            credential_alias: None,
            action: "lead.capture".to_owned(),
            input,
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id: seeded.user_id,
            actor_kind: "user".to_owned(),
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

    // Same address again inside the window: same outcome, no second card or capture row.
    let second = call(
        &pg,
        &seeded,
        json!({
            "address": " ada@EXAMPLE.com ",
            "source": "merqi-site",
            "name": "Ada again",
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

async fn backdate_capture(pg: &support::Pg, seeded: &support::Seeded, address: &str) {
    sqlx::query(
        "UPDATE lead_capture
            SET created_at = now() - interval '20 minutes'
          WHERE tenant_id = $1 AND address = $2",
    )
    .bind(seeded.tenant_id)
    .bind(address)
    .execute(&pg.super_pool)
    .await
    .expect("backdate the capture");
}

/// @verify=U3-LEAD.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_per_address_daily_cap_refuses_the_fourth_capture() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let address = "cap@example.com";
    let input = json!({"address": address, "source": "address-cap-site"});

    for expected in 1..=3 {
        let outcome = call(&pg, &seeded, input.clone())
            .await
            .unwrap_or_else(|error| panic!("capture {expected} refused: {}", error.detail));
        assert_eq!(outcome.status, 201, "capture {expected}: {}", outcome.body);
        backdate_capture(&pg, &seeded, address).await;
    }
    let error = call(&pg, &seeded, input)
        .await
        .expect_err("the fourth capture is capped");
    assert_eq!(error.status, 429);
    assert_eq!(error.code, "lead_address_cap");
    assert_eq!(
        count(&pg, &seeded, "lead_capture", "address", address).await,
        3,
        "only three captures were stored"
    );
}

/// @verify=U3-LEAD.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_per_source_daily_cap_refuses_the_twenty_first_capture() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let source = "source-cap-site";

    for index in 0..20 {
        let outcome = call(
            &pg,
            &seeded,
            json!({
                "address": format!("reader-{index}@example.com"),
                "source": source,
            }),
        )
        .await
        .unwrap_or_else(|error| panic!("capture {index} refused: {}", error.detail));
        assert_eq!(outcome.status, 201, "capture {index}: {}", outcome.body);
    }
    let error = call(
        &pg,
        &seeded,
        json!({
            "address": "reader-20@example.com",
            "source": source,
        }),
    )
    .await
    .expect_err("the twenty-first capture is capped");
    assert_eq!(error.status, 429);
    assert_eq!(error.code, "lead_source_cap");
    assert_eq!(
        count(&pg, &seeded, "lead_capture", "source", source).await,
        20,
        "only twenty captures were stored"
    );
}
