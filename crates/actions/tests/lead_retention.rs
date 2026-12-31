//! #4618 — an undecided held enquiry is announced when it is held and from day 60, and is erased
//! after 90 days, at least 7 days after that second notice.
//!
//! The boundary tests write a row and run the job in one transaction: `now()` is the
//! transaction's own time there, so a row can sit exactly on the boundary.

use crate::lead_capture::{
    call_as, capture, decide, enquiry, held_list, one_held, output, request, set_limits, total,
};
use crate::support;

use std::time::Duration;

use conveyor_actions::build::BuildIdentity;
use conveyor_actions::lead_held::{
    expire_held_tx, expiring_tx, notify_expiring_tx, notify_held_tx, would_expire_tx,
};
use conveyor_actions::sources::IntegrationSources;
use conveyor_actions::{invoke, invoke_with_build, registry};
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

/// Insert an undecided, unannounced enquiry received `days` days and `seconds` seconds before `now()`.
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

/// Make an enquiry `days` days old, with its deletion announced a week ago.
async fn age(pg: &support::Pg, id: &str, days: i32) {
    sqlx::query(
        "UPDATE lead_held_enquiry
            SET created_at = now() - make_interval(hours => $2 * 24),
                expiry_notice_at = now() - make_interval(hours => 7 * 24)
          WHERE id = $1",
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
    sqlx::query(
        "UPDATE lead_held_enquiry SET expiry_notice_at = now() - make_interval(days => 20)",
    )
    .execute(&mut *tx)
    .await
    .expect("announce both long ago");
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

/// Wait until `count` sessions queue for an advisory lock in this test's own database.
async fn queued(pg: &support::Pg, count: i64) {
    for _ in 0..200 {
        let waiting: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM pg_locks
              WHERE locktype = 'advisory' AND NOT granted
                AND database = (SELECT oid FROM pg_database WHERE datname = current_database())",
        )
        .fetch_one(&pg.super_pool)
        .await
        .expect("read the lock queue");
        if waiting == count {
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("{count} sessions never queued for the intake lock");
}

/// @verify=LEADRET.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_decision_and_the_deletion_cannot_both_apply() {
    for deletion_first in [true, false] {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
        let id = one_held(&pg, &seeded, "a real question").await;
        // A run that finds nothing still holds the intake lock until it commits, so the two calls
        // queue behind it in the order they arrive, and the lock is granted in that order.
        let mut gate = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("begin");
        assert_eq!(
            expire_held_tx(&mut gate, seeded.tenant)
                .await
                .expect("hold the lock"),
            0
        );
        age(&pg, &id, 90).await;

        let deletion = async {
            queued(&pg, i64::from(!deletion_first)).await;
            expire(&pg, &seeded).await
        };
        let decision = async {
            queued(&pg, i64::from(deletion_first)).await;
            decide(&pg, &seeded, &id, "release").await
        };
        let release_gate = async {
            queued(&pg, 2).await;
            gate.commit().await.expect("open the gate");
        };
        let (expired, decided, ()) = tokio::join!(deletion, decision, release_gate);

        let decided = decided.expect("the person gets an answer either way");
        let after = row(&pg, &id).await;
        let outcome = if deletion_first {
            "expired"
        } else {
            "released"
        };
        assert_eq!(expired, u64::from(deletion_first), "{outcome}");
        assert_eq!(after["status"], json!(outcome));
        assert_eq!(decided["status"], json!(outcome));
        assert_eq!(decided["already_decided"], json!(deletion_first));
        // `one_held` made one lead before this enquiry was held.
        let leads = total(&pg, &seeded, "card").await - 1;
        assert_eq!(leads, i64::from(!deletion_first), "{outcome}");

        assert_eq!(expire(&pg, &seeded).await, 0, "nothing is left to erase");
        assert_eq!(row(&pg, &id).await, after, "a second run changes nothing");
        let late = decide(&pg, &seeded, &id, "release").await.expect("late");
        assert_eq!(late["already_decided"], json!(true));
        assert_eq!(total(&pg, &seeded, "card").await - 1, leads);
    }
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
        expiring_tx(&mut tx, seeded.tenant, true)
            .await
            .expect("notice"),
        (0, None),
        "a second before day 60 there is no notice"
    );
    let due = held(&mut tx, &seeded, 60, 0.0).await;
    let (count, first) = expiring_tx(&mut tx, seeded.tenant, true)
        .await
        .expect("notice");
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

    // The list a person reads carries the same notice, with the date only when deletion is on.
    let list = held_list_in(&pg, &seeded, true).await;
    assert!(
        list["expiring_total"].as_i64().is_some_and(|n| n >= 1),
        "{list}"
    );
    assert!(list["expires_from"].is_string(), "{list}");
}

/// `lead.held_list` with the retention switch set explicitly.
async fn held_list_in(pg: &support::Pg, seeded: &support::Seeded, apply: bool) -> Value {
    let request = request(seeded, "lead.held_list", "user", json!({}));
    let outcome = invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request,
        BuildIdentity::default(),
        IntegrationSources {
            lead_retention_apply: apply,
            ..IntegrationSources::default()
        },
    )
    .await
    .unwrap_or_else(|error| panic!("lead.held_list: {} — {}", error.code, error.detail));
    output(&outcome).clone()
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
    notify_mode(pg, seeded, true).await
}

/// The "waiting" notice with the retention switch set explicitly.
async fn notify_mode(pg: &support::Pg, seeded: &support::Seeded, apply: bool) -> usize {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("begin");
    let told = notify_held_tx(&mut tx, seeded.tenant, apply)
        .await
        .unwrap_or_else(|error| panic!("notify: {} — {}", error.code, error.detail));
    tx.commit().await.expect("commit");
    told
}

/// Send the notice before deletion in its own transaction, as the worker does.
async fn announce(pg: &support::Pg, seeded: &support::Seeded) -> usize {
    announce_mode(pg, seeded, true).await
}

/// The day-60 notice with the retention switch set explicitly.
async fn announce_mode(pg: &support::Pg, seeded: &support::Seeded, apply: bool) -> usize {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("begin");
    let told = notify_expiring_tx(&mut tx, seeded.tenant, apply)
        .await
        .unwrap_or_else(|error| panic!("announce: {} — {}", error.code, error.detail));
    tx.commit().await.expect("commit");
    told
}

/// The notices in Alice's inbox, newest first.
async fn inbox(pg: &support::Pg, seeded: &support::Seeded) -> Vec<String> {
    let inbox = call_as(pg, seeded, "notifications.list", "user", json!({}))
        .await
        .expect("read the inbox");
    output(&inbox)["items"]
        .as_array()
        .expect("items")
        .iter()
        .map(|item| item["body"].as_str().expect("the notice's text").to_owned())
        .collect()
}

/// The day `days` from now, as the database counts it.
async fn day_in(pg: &support::Pg, days: i32) -> String {
    sqlx::query_scalar(
        "SELECT to_char((now() + make_interval(hours => $1 * 24)) AT TIME ZONE 'UTC', 'YYYY-MM-DD')",
    )
    .bind(days)
    .fetch_one(&pg.super_pool)
    .await
    .expect("a day")
}

async fn age_notices(pg: &support::Pg, hours: i32) {
    sqlx::query("UPDATE message SET created_at = now() - make_interval(hours => $1)")
        .bind(hours)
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

    let notices = inbox(&pg, &seeded).await;
    assert_eq!(notices.len(), 1, "{notices:?}");
    let body = &notices[0];
    assert!(body.contains("waiting for your review: 2"), "{body}");
    let first = format!(
        "deleted after 90 days, the first from {}",
        day_in(&pg, 90).await
    );
    assert!(body.contains(&first), "{body}");
    assert!(
        !body.contains("ada@example.com") && !body.contains("secret words"),
        "{body}"
    );
}

/// @verify=LEADRET.13
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn from_day_sixty_the_inbox_says_what_will_be_deleted() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("begin");
    held(&mut tx, &seeded, 60, -1.0).await;
    let told = notify_expiring_tx(&mut tx, seeded.tenant, true).await;
    assert_eq!(told.expect("notice"), 0, "a second before day 60");
    held(&mut tx, &seeded, 60, 0.0).await;
    let told = notify_expiring_tx(&mut tx, seeded.tenant, true).await;
    assert_eq!(told.expect("notice"), 3, "every admin is told at day 60");
    tx.commit().await.expect("commit");

    let notices = inbox(&pg, &seeded).await;
    assert_eq!(notices.len(), 1, "{notices:?}");
    let body = &notices[0];
    assert!(body.contains("will be deleted: 1."), "{body}");
    let first = format!("the first from {}", day_in(&pg, 30).await);
    assert!(body.contains(&first), "{body}");
    assert!(
        !body.contains("ada@example.com") && !body.contains("secret words"),
        "{body}"
    );

    // The other enquiry is past day 60 by now: it is announced a day later, not at once.
    age_notices(&pg, 23).await;
    assert_eq!(announce(&pg, &seeded).await, 0, "at most one a day");
    age_notices(&pg, 25).await;
    tokio::time::sleep(Duration::from_secs(1)).await;
    assert_eq!(announce(&pg, &seeded).await, 3, "the second enquiry");
    age_notices(&pg, 25).await;
    assert_eq!(
        announce(&pg, &seeded).await,
        0,
        "each one is announced once"
    );
}

/// @verify=LEADRET.14
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn nothing_is_deleted_without_a_notice_a_week_earlier() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    // Already past 90 days at the first run: a new release, or a worker that stood still.
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("begin");
    let id = held(&mut tx, &seeded, 200, 0.0).await.to_string();
    tx.commit().await.expect("commit");
    assert_eq!(expire(&pg, &seeded).await, 0, "nobody was told yet");

    assert_eq!(announce(&pg, &seeded).await, 3);
    let body = inbox(&pg, &seeded).await.remove(0);
    let first = format!("the first from {}", day_in(&pg, 7).await);
    assert!(body.contains(&first), "{body}");
    assert_eq!(expire(&pg, &seeded).await, 0, "told a moment ago");

    for (seconds, erased) in [(-1.0, 0), (0.0, 1)] {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("begin");
        sqlx::query(
            "UPDATE lead_held_enquiry
                SET expiry_notice_at = now() - make_interval(hours => 7 * 24, secs => $1)",
        )
        .bind(seconds)
        .execute(&mut *tx)
        .await
        .expect("age the notice");
        let expired = expire_held_tx(&mut tx, seeded.tenant).await;
        assert_eq!(expired.expect("expire"), erased, "7 days, {seconds} s");
        tx.commit().await.expect("commit");
    }
    assert_eq!(row(&pg, &id).await["status"], json!("expired"));
}

/// @verify=LEADRET.15
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn when_nobody_can_be_told_nothing_is_deleted() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let set_role = async |role: &str| {
        sqlx::query("UPDATE membership SET role = $2 WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .bind(role)
            .execute(&pg.super_pool)
            .await
            .expect("set everybody's role");
    };
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("begin");
    let id = held(&mut tx, &seeded, 200, 0.0).await.to_string();
    tx.commit().await.expect("commit");

    set_role("viewer").await;
    assert_eq!(announce(&pg, &seeded).await, 0);
    assert_eq!(expire(&pg, &seeded).await, 0);
    let kept = row(&pg, &id).await;
    assert_eq!(kept["status"], json!("held"));
    assert_eq!(kept["expiry_notice_at"], Value::Null, "nobody was told");

    set_role("admin").await;
    assert_eq!(announce(&pg, &seeded).await, 3, "told once somebody can be");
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

/// The reference on an enquiry's lead card.
async fn card_reference(pg: &support::Pg, reply: &Value) -> Value {
    sqlx::query_scalar("SELECT meta->'lead_reference' FROM card WHERE id = $1")
        .bind(crate::lead_capture::lead_card(pg, reply).await)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the lead card has a reference")
}

/// @verify=LEADRET.17
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn staff_can_look_up_the_reference_a_sender_quotes() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    set_limits(&pg, &seeded, json!({"per_source_daily": 1})).await;
    // A sender cannot choose the reference that staff see.
    let mut first = enquiry("ada@example.com", "site", "recorded");
    first["meta"] = json!({"lead_reference": "chosen by the sender"});
    let lead = capture(&pg, &seeded, first.clone()).await;
    assert_eq!(
        card_reference(&pg, &lead.body).await,
        output(&lead)["capture_id"]
    );

    let second = enquiry("bob@example.com", "site", "held");
    let held = capture(&pg, &seeded, second.clone()).await;
    // It is an opaque id: nothing the sender submitted is in it.
    for (sent, reply) in [(&first, &lead), (&second, &held)] {
        let reference = output(reply)["capture_id"].as_str().expect("reference");
        assert_eq!(
            Uuid::parse_str(reference).expect("uuid").get_version_num(),
            5
        );
        for (field, value) in sent.as_object().expect("the submitted fields") {
            let text = value
                .as_str()
                .map_or_else(|| value.to_string(), str::to_owned);
            assert!(!reference.contains(&text), "{field}");
        }
    }
    let list = held_list(&pg, &seeded).await;
    let row = &list["items"][0];
    assert_eq!(row["reference"], output(&held)["capture_id"], "{list}");
    let id = row["id"].as_str().expect("id");
    decide(&pg, &seeded, id, "release").await.expect("release");
    assert_eq!(
        card_reference(&pg, &held.body).await,
        output(&held)["capture_id"]
    );
}

/// @verify=LEADRET.18
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn off_mode_notice_has_no_date_and_nothing_is_deleted() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("begin");
    let due = held(&mut tx, &seeded, 100, 0.0).await;
    tx.commit().await.expect("commit");

    assert_eq!(
        announce_mode(&pg, &seeded, false).await,
        3,
        "while the switch is off the day-60 notice still goes out"
    );
    assert_eq!(
        announce_mode(&pg, &seeded, false).await,
        0,
        "at most one a day"
    );
    let notices = inbox(&pg, &seeded).await;
    let body = &notices[0];
    assert!(body.contains("older than the retention period"), "{body}");
    assert!(body.contains("Nothing is deleted automatically"), "{body}");
    assert!(!body.contains("will be deleted"), "{body}");
    assert!(!body.contains("the first from"), "{body}");
    assert!(!body.contains(&day_in(&pg, 30).await), "{body}");
    assert!(
        !body.contains("ada@example.com") && !body.contains("secret words"),
        "{body}"
    );

    // The "waiting" notice also drops the deletion sentence and the date.
    assert_eq!(notify_mode(&pg, &seeded, false).await, 3);
    let waiting = inbox(&pg, &seeded)
        .await
        .into_iter()
        .find(|body| body.contains("waiting for your review"))
        .expect("the waiting notice");
    assert!(waiting.contains("not deleted automatically"), "{waiting}");
    assert!(!waiting.contains("deleted after 90 days"), "{waiting}");
    assert!(!waiting.contains("the first from"), "{waiting}");

    let kept = row(&pg, &due.to_string()).await;
    assert_eq!(
        kept["status"],
        json!("held"),
        "the 100-day enquiry is not deleted"
    );
    assert_eq!(
        kept["expiry_notice_at"],
        Value::Null,
        "a notice sent while off authorises nothing"
    );
    assert_eq!(kept["address"], json!("ada@example.com"));

    // The Sales screen still reports how many have waited the period, with no date.
    let list = held_list_in(&pg, &seeded, false).await;
    assert!(
        list["expiring_total"].as_i64().is_some_and(|n| n >= 1),
        "{list}"
    );
    assert!(list["expires_from"].is_null(), "{list}");
    let on = held_list_in(&pg, &seeded, true).await;
    assert!(
        on["expires_from"].is_string(),
        "with the switch on the date is still reported: {on}"
    );
}

/// @verify=LEADRET.19
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn switching_retention_on_sends_a_new_dated_notice_and_waits_seven_days() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("begin");
    let old = held(&mut tx, &seeded, 100, 0.0).await.to_string();
    let other = held(&mut tx, &seeded, 70, 0.0).await.to_string();
    tx.commit().await.expect("commit");

    // Off: the advisory notice goes out and sets nothing.
    assert_eq!(announce_mode(&pg, &seeded, false).await, 3);
    assert_eq!(
        expire(&pg, &seeded).await,
        0,
        "an off-mode notice cannot authorise a deletion"
    );
    let kept = row(&pg, &old).await;
    assert_eq!(kept["status"], json!("held"));
    assert_eq!(kept["expiry_notice_at"], Value::Null);

    // First on-run: a new dated notice covering every due enquiry, and nothing is deleted.
    assert_eq!(
        announce_mode(&pg, &seeded, true).await,
        3,
        "every due enquiry gets the dated notice"
    );
    let dated = inbox(&pg, &seeded)
        .await
        .into_iter()
        .find(|body| body.contains("will be deleted"))
        .expect("a dated notice");
    assert!(dated.contains("will be deleted: 2."), "{dated}");
    let first = format!("the first from {}", day_in(&pg, 7).await);
    assert!(dated.contains(&first), "{dated}");
    assert_eq!(
        expire(&pg, &seeded).await,
        0,
        "not on the run that announced it, however old"
    );
    let kept = row(&pg, &old).await;
    assert_eq!(kept["status"], json!("held"));
    assert!(kept["expiry_notice_at"].is_string());

    // Seven days after the dated notice the old one is deleted; the 70-day one stays.
    for (seconds, erased) in [(-1.0, 0), (0.0, 1)] {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("begin");
        sqlx::query(
            "UPDATE lead_held_enquiry
                SET expiry_notice_at = now() - make_interval(hours => 7 * 24, secs => $1)",
        )
        .bind(seconds)
        .execute(&mut *tx)
        .await
        .expect("age the notice");
        let expired = expire_held_tx(&mut tx, seeded.tenant).await;
        assert_eq!(expired.expect("expire"), erased, "7 days, {seconds} s");
        tx.commit().await.expect("commit");
    }
    assert_eq!(row(&pg, &old).await["status"], json!("expired"));
    let still = row(&pg, &other).await;
    assert_eq!(still["status"], json!("held"));
    assert_eq!(still["address"], json!("ada@example.com"));
}

/// The off-mode count is what `expire_held_tx` would erase: only dated, long-announced enquiries.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_off_mode_count_matches_the_erasure_rule() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("begin");
    let due = held(&mut tx, &seeded, 92, 0.0).await;
    let _unannounced = held(&mut tx, &seeded, 92, 0.0).await;
    let too_young = held(&mut tx, &seeded, 89, 0.0).await;
    sqlx::query(
        "UPDATE lead_held_enquiry
            SET expiry_notice_at = now() - interval '8 days'
          WHERE id = $1 OR id = $2",
    )
    .bind(due)
    .bind(too_young)
    .execute(&mut *tx)
    .await
    .expect("announce two of them");
    assert_eq!(
        would_expire_tx(&mut tx, seeded.tenant)
            .await
            .expect("count"),
        1,
        "only the announced, old enough enquiry"
    );
    tx.commit().await.expect("commit");
}
