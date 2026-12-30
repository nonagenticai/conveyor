//! #4618 — an undecided held enquiry is announced when it is held and from day 60, and is erased
//! after 90 days.
//!
//! The boundary tests write a row and run the job in one transaction: `now()` is the
//! transaction's own time there, so a row can sit exactly on the boundary.

use crate::lead_capture::{call_as, decide, held_list, one_held, output, request, total};
use crate::support;

use conveyor_actions::lead_held::{HELD_NOTICE_KIND, expire_held_tx, expiring_tx, notify_held_tx};
use conveyor_actions::{invoke, registry};
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

/// Insert an undecided enquiry received `days` days and `seconds` seconds before `now()`.
async fn held(tx: &mut PgConnection, seeded: &support::Seeded, days: i32, seconds: f64) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO lead_held_enquiry
             (tenant_id, source, reason, address, content, content_sha256, created_at)
         VALUES ($1, 'site', 'source_limit', 'ada@example.com',
                 '{\"name\": \"Ada\", \"message\": \"secret words\", \"meta\": {}}'::jsonb, 'hash',
                 now() - make_interval(hours => $2, secs => $3))
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(days * 24)
    .bind(seconds)
    .fetch_one(tx)
    .await
    .expect("insert a held enquiry")
}

async fn age(pg: &support::Pg, id: &str, days: i32) {
    sqlx::query(
        "UPDATE lead_held_enquiry SET created_at = now() - make_interval(days => $2) WHERE id = $1",
    )
    .bind(Uuid::parse_str(id).expect("uuid"))
    .bind(days)
    .execute(&pg.super_pool)
    .await
    .expect("age the enquiry");
}

/// Run the erasure in its own transaction, as the worker does.
async fn expire(pg: &support::Pg, seeded: &support::Seeded) -> u64 {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("begin");
    let expired = expire_held_tx(&mut tx, seeded.tenant)
        .await
        .unwrap_or_else(|error| panic!("expire: {} — {}", error.code, error.detail));
    tx.commit().await.expect("commit");
    expired
}

async fn row(pg: &support::Pg, id: &str) -> Value {
    sqlx::query_scalar("SELECT to_jsonb(h) FROM lead_held_enquiry h WHERE id = $1")
        .bind(Uuid::parse_str(id).expect("uuid"))
        .fetch_one(&pg.super_pool)
        .await
        .expect("the enquiry's row stays")
}

/// @verify=LEADRET.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_undecided_enquiry_expires_at_exactly_ninety_days() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("begin");
    let due = held(&mut tx, &seeded, 90, 0.0).await;
    let not_yet = held(&mut tx, &seeded, 90, -1.0).await;
    let expired = expire_held_tx(&mut tx, seeded.tenant)
        .await
        .expect("expire");
    assert_eq!(expired, 1);
    tx.commit().await.expect("commit");

    let erased = row(&pg, &due.to_string()).await;
    assert_eq!(erased["status"], json!("expired"));
    for field in [
        "address",
        "content",
        "content_sha256",
        "decided_by",
        "card_id",
    ] {
        assert_eq!(erased[field], Value::Null, "{field}");
    }
    let kept = row(&pg, &not_yet.to_string()).await;
    assert_eq!(kept["status"], json!("held"));
    assert_eq!(kept["address"], json!("ada@example.com"));
    assert_eq!(kept["content"]["message"], json!("secret words"));
}

/// @verify=LEADRET.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn decided_enquiries_are_untouched() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let released = one_held(&pg, &seeded, "release me").await;
    let lead = decide(&pg, &seeded, &released, "release")
        .await
        .expect("release");
    let dismissed = {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("begin");
        let id = held(&mut tx, &seeded, 0, 0.0).await.to_string();
        tx.commit().await.expect("commit");
        id
    };
    decide(&pg, &seeded, &dismissed, "dismiss")
        .await
        .expect("dismiss");
    for id in [&released, &dismissed] {
        age(&pg, id, 200).await;
    }
    let card = Uuid::parse_str(lead["card_id"].as_str().expect("card id")).expect("uuid");
    let read_card = || async {
        sqlx::query_scalar::<_, Value>("SELECT to_jsonb(c) FROM card c WHERE id = $1")
            .bind(card)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the lead card")
    };
    let before = (
        row(&pg, &released).await,
        row(&pg, &dismissed).await,
        read_card().await,
    );
    assert_eq!(before.2["description"], json!("release me"));

    assert_eq!(expire(&pg, &seeded).await, 0);

    let after = (
        row(&pg, &released).await,
        row(&pg, &dismissed).await,
        read_card().await,
    );
    assert_eq!(before, after);
}

/// @verify=LEADRET.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn no_stored_copy_keeps_the_personal_data() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let id = one_held(&pg, &seeded, "secret words").await;
    age(&pg, &id, 90).await;
    let list = || {
        let mut request = request(&seeded, "lead.held_list", "user", json!({}));
        request.idempotency_key = Some("key-list".to_owned());
        invoke(&pg.runtime, registry(), seeded.tenant, request)
    };
    let listed = list().await.expect("list");
    assert!(listed.body.to_string().contains("secret words"));

    assert_eq!(expire(&pg, &seeded).await, 1);

    for table in [
        "idempotency_key",
        "async_invocation",
        "action_invocation",
        "audit_event",
        "event",
        "job",
        "approval",
        "message",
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
            "{table} still carries the expired enquiry"
        );
    }
    let again = list().await.expect("list again");
    assert_eq!(
        output(&again)["items"],
        json!([]),
        "the old list is not replayed"
    );
    let kept = row(&pg, &id).await;
    assert_eq!(kept["source"], json!("site"));
    assert_eq!(kept["reason"], json!("source_limit"));
    assert!(kept["created_at"].is_string() && kept["decided_at"].is_string());
}

/// @verify=LEADRET.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_decision_and_the_deletion_cannot_both_apply() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let id = one_held(&pg, &seeded, "a real question").await;
    age(&pg, &id, 90).await;

    let (decided, expired) =
        tokio::join!(decide(&pg, &seeded, &id, "release"), expire(&pg, &seeded));
    let decided = decided.expect("the person gets an answer either way");
    let after = row(&pg, &id).await;
    // `one_held` made one lead before this enquiry was held.
    let leads = total(&pg, &seeded, "card").await - 1;
    if expired == 1 {
        assert_eq!(after["status"], json!("expired"));
        assert_eq!(decided["status"], json!("expired"));
        assert_eq!(decided["already_decided"], json!(true));
        assert_eq!(leads, 0, "an erased enquiry is not a lead");
    } else {
        assert_eq!(after["status"], json!("released"));
        assert_eq!(decided["status"], json!("released"));
        assert_eq!(leads, 1);
    }

    assert_eq!(expire(&pg, &seeded).await, 0, "nothing is left to erase");
    assert_eq!(row(&pg, &id).await, after, "a second run changes nothing");
    let late = decide(&pg, &seeded, &id, "release").await.expect("late");
    assert_eq!(late["already_decided"], json!(true));
    assert_eq!(total(&pg, &seeded, "card").await - 1, leads);
}

/// @verify=LEADRET.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn expiry_is_tenant_isolated() {
    let pg = support::Pg::fresh().await;
    let one = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let two = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let first = one_held(&pg, &one, "first tenant").await;
    let second = one_held(&pg, &two, "second tenant").await;
    age(&pg, &first, 90).await;
    age(&pg, &second, 90).await;

    assert_eq!(expire(&pg, &one).await, 1);
    assert_eq!(row(&pg, &first).await["status"], json!("expired"));
    let other = row(&pg, &second).await;
    assert_eq!(other["status"], json!("held"));
    assert_eq!(other["content"]["message"], json!("second tenant"));
}

/// @verify=LEADRET.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_notice_starts_at_exactly_sixty_days() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("begin");
    held(&mut tx, &seeded, 60, -1.0).await;
    assert_eq!(
        expiring_tx(&mut tx, seeded.tenant).await.expect("notice"),
        (0, None),
        "a second before day 60 there is no notice"
    );
    let due = held(&mut tx, &seeded, 60, 0.0).await;
    let (count, first) = expiring_tx(&mut tx, seeded.tenant).await.expect("notice");
    assert_eq!(count, 1);
    let thirty_days_left: bool = sqlx::query_scalar(
        "SELECT $1 = now() + make_interval(hours => 30 * 24)
            AND $1 = created_at + make_interval(hours => 90 * 24)
           FROM lead_held_enquiry WHERE id = $2",
    )
    .bind(first.expect("the first deletion time"))
    .bind(due)
    .fetch_one(&mut *tx)
    .await
    .expect("compare the times");
    assert!(thirty_days_left, "erased 90 days after it was received");
    tx.commit().await.expect("commit");

    // The list a person reads carries the same notice.
    let list = held_list(&pg, &seeded).await;
    assert!(
        list["expiring_total"].as_i64().is_some_and(|n| n >= 1),
        "{list}"
    );
    assert!(list["expires_from"].is_string(), "{list}");
}

/// Hold one enquiry in its own transaction.
async fn hold(pg: &support::Pg, seeded: &support::Seeded) -> Uuid {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("begin");
    let id = held(&mut tx, seeded, 0, 0.0).await;
    tx.commit().await.expect("commit");
    id
}

/// Send the notice in its own transaction, as the worker does; returns how many people were told.
async fn notify(pg: &support::Pg, seeded: &support::Seeded) -> usize {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("begin");
    let told = notify_held_tx(&mut tx, seeded.tenant)
        .await
        .unwrap_or_else(|error| panic!("notify: {} — {}", error.code, error.detail));
    tx.commit().await.expect("commit");
    told
}

async fn age_notices(pg: &support::Pg, hours: i32) {
    sqlx::query(
        "UPDATE message SET created_at = now() - make_interval(hours => $1) WHERE kind = $2",
    )
    .bind(hours)
    .bind(HELD_NOTICE_KIND)
    .execute(&pg.super_pool)
    .await
    .expect("age the notices");
}

/// @verify=LEADRET.8
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_held_enquiry_is_announced_at_most_once_a_day() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let other = support::seed(&pg, "dev-b", "bob", "Bob").await;
    assert_eq!(notify(&pg, &seeded).await, 0, "nothing waits");

    hold(&pg, &seeded).await;
    // The seed gives this tenant three admins: Alice and two reviewers.
    assert_eq!(notify(&pg, &seeded).await, 3, "the first one is announced");
    assert_eq!(
        notify(&pg, &other).await,
        0,
        "the other tenant hears nothing"
    );
    hold(&pg, &seeded).await;
    assert_eq!(notify(&pg, &seeded).await, 0, "not twice in a day");

    age_notices(&pg, 23).await;
    assert_eq!(notify(&pg, &seeded).await, 0, "a day is 24 hours");
    age_notices(&pg, 25).await;
    assert_eq!(notify(&pg, &seeded).await, 3, "the second one, a day later");
    age_notices(&pg, 25).await;
    assert_eq!(notify(&pg, &seeded).await, 0, "nothing new was held since");
}

/// @verify=LEADRET.9
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_notice_reaches_only_people_who_can_decide_and_names_nobody() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    sqlx::query(
        "UPDATE membership SET role = 'viewer'
          WHERE tenant_id = $1 AND user_id <> $2",
    )
    .bind(seeded.tenant_id)
    .bind(seeded.user_id)
    .execute(&pg.super_pool)
    .await
    .expect("make the reviewer a viewer");
    hold(&pg, &seeded).await;
    hold(&pg, &seeded).await;
    assert_eq!(notify(&pg, &seeded).await, 1, "a viewer cannot decide");

    let inbox = call_as(&pg, &seeded, "notifications.list", "user", json!({}))
        .await
        .expect("read the inbox");
    let items = output(&inbox)["items"].as_array().expect("items").clone();
    assert_eq!(items.len(), 1, "{}", output(&inbox));
    let body = items[0]["body"].as_str().expect("the notice's text");
    assert!(body.contains("waiting for your review: 2"), "{body}");
    assert!(
        !body.contains("ada@example.com") && !body.contains("secret words"),
        "{body}"
    );
}

/// @verify=LEADRET.10
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_list_shows_the_fields_a_website_sent() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let id = hold(&pg, &seeded).await;
    sqlx::query("UPDATE lead_held_enquiry SET content = $2 WHERE id = $1")
        .bind(id)
        .bind(json!({
            "name": "Ada",
            "message": "",
            "meta": {
                "address": "ada@example.com",
                "consent_to_contact": true,
                "phone": "+31 20 000 0000",
                "conversation": {"id": 7},
            },
        }))
        .execute(&pg.super_pool)
        .await
        .expect("an enquiry with only a phone number");
    let list = held_list(&pg, &seeded).await;
    assert_eq!(
        list["items"][0]["details"],
        json!({"phone": "+31 20 000 0000", "conversation": "{\"id\":7}"}),
        "{list}"
    );
}
