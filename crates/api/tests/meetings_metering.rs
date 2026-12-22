//! T19 (#606) D7 — participant-hours as the third D52 source and the never-decided flag.
//!
//! `cargo test -p conveyor-api --test meetings_metering`.

#[path = "meetings_support/mod.rs"]
mod meetings;
#[path = "../../actions/tests/support/mod.rs"]
mod support;

use chrono::{Duration, Utc};
use serde_json::json;
use uuid::Uuid;

#[tokio::test(flavor = "multi_thread")]
async fn participant_hours_enter_the_rollup() {
    let f = meetings::fixture().await;
    let bob = meetings::member(&f.pg, f.seeded.tenant_id, "dev:bob").await;
    let meeting = meetings::schedule(&f, "board", Some(meetings::policy()), None).await;
    let meeting_id = meetings::id_of(&meeting);
    meetings::open(&f, &meeting_id).await;
    for participant in [f.seeded.user_id, bob] {
        meetings::invite(&f, &meeting_id, "app_user", participant, "member", None).await;
        meetings::respond(&f, &meeting_id, "app_user", participant, "accepted").await;
    }
    // A two-hour sitting, capped by the type's one-hour timebox: 2 seats × 1 h = 2 hours.
    sqlx::query(
        "UPDATE meeting
            SET status = 'closed', opens_at = now() - interval '2 hours', closed_at = now(),
                version = version + 1
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(f.seeded.tenant_id)
    .bind(meeting_id.parse::<Uuid>().expect("meeting uuid"))
    .execute(&f.pg.super_pool)
    .await
    .expect("close the sitting for metering");

    let usage = meetings::ok(
        &f.running,
        "metrics.usage",
        json!({
            "level": "tenant",
            "since": (Utc::now() - Duration::days(1)).to_rfc3339(),
            "until": (Utc::now() + Duration::days(1)).to_rfc3339(),
        }),
        None,
    )
    .await;
    let row = usage["rows"]
        .as_array()
        .and_then(|rows| rows.first())
        .unwrap_or_else(|| panic!("no metering row: {usage}"));
    let hours = row["participant_hours"]
        .as_f64()
        .expect("participant_hours");
    assert!(
        (hours - 2.0).abs() < 1e-6,
        "two seats times the one-hour cap: {usage}"
    );

    let detail = meetings::ok(
        &f.running,
        "meetings.get",
        json!({"meeting_id": meeting_id}),
        None,
    )
    .await;
    let instrument_hours = detail["instruments"]["participant_hours"]
        .as_f64()
        .expect("instrument hours");
    assert!(
        (instrument_hours - 2.0).abs() < 1e-6,
        "the meeting's own instrument recomputes from rows: {detail}"
    );
    assert_eq!(
        detail["instruments"]["decisions"], 0,
        "no decision was taken"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_forum_with_no_decision_is_flagged() {
    let f = meetings::fixture().await;
    let meeting = meetings::schedule(&f, "board", Some(meetings::policy()), None).await;
    let meeting_id = meetings::id_of(&meeting);
    meetings::open(&f, &meeting_id).await;
    sqlx::query(
        "UPDATE meeting
            SET status = 'closed', opens_at = now() - interval '1 hour', closed_at = now(),
                version = version + 1
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(f.seeded.tenant_id)
    .bind(meeting_id.parse::<Uuid>().expect("meeting uuid"))
    .execute(&f.pg.super_pool)
    .await
    .expect("close the forum");

    let list = meetings::ok(&f.running, "meetings.list", json!({}), None).await;
    let row = list["items"]
        .as_array()
        .and_then(|items| {
            items
                .iter()
                .find(|item| item["id"].as_str() == Some(meeting_id.as_str()))
        })
        .unwrap_or_else(|| panic!("the meeting is not listed: {list}"));
    assert_eq!(
        row["retirement_candidate"], true,
        "a closed forum with no decision is eligible for retirement: {row}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn meetings_list_pages_with_a_keyset_cursor() {
    let f = meetings::fixture().await;
    let first =
        meetings::id_of(&meetings::schedule(&f, "board", Some(meetings::policy()), None).await);
    let second = meetings::id_of(&meetings::schedule(&f, "board", None, None).await);
    let third = meetings::id_of(&meetings::schedule(&f, "board", None, None).await);

    // Pin the store's immutable sort key: created_at orders the page, even after opens_at moves.
    for (id, created_at) in [
        (&first, "2026-01-01T00:00:00Z"),
        (&second, "2026-01-02T00:00:00Z"),
        (&third, "2026-01-03T00:00:00Z"),
    ] {
        sqlx::query(
            "UPDATE meeting SET created_at = $3::timestamptz
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(f.seeded.tenant_id)
        .bind(id.parse::<Uuid>().expect("meeting uuid"))
        .bind(created_at)
        .execute(&f.pg.super_pool)
        .await
        .expect("pin the meeting's sort key");
    }

    let page1 = meetings::ok(&f.running, "meetings.list", json!({"limit": 2}), None).await;
    let page1_ids: Vec<&str> = page1["items"]
        .as_array()
        .expect("page 1 items")
        .iter()
        .map(|row| row["id"].as_str().expect("meeting id"))
        .collect();
    assert_eq!(
        page1_ids,
        vec![third.as_str(), second.as_str()],
        "newest sort key first: {page1}"
    );
    let cursor = page1["next_cursor"]
        .as_str()
        .expect("a partial page returns a cursor")
        .to_owned();

    // Opening a scheduled meeting sets `opens_at = now()`. That mutable timestamp is display
    // only: it must not move the row across the keyset cursor and skip it on the next page.
    sqlx::query(
        "UPDATE meeting SET opens_at = now()
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(f.seeded.tenant_id)
    .bind(first.parse::<Uuid>().expect("meeting uuid"))
    .execute(&f.pg.super_pool)
    .await
    .expect("open the next page's meeting between pages");

    let page2 = meetings::ok(
        &f.running,
        "meetings.list",
        json!({"limit": 2, "cursor": cursor}),
        None,
    )
    .await;
    let page2_ids: Vec<&str> = page2["items"]
        .as_array()
        .expect("page 2 items")
        .iter()
        .map(|row| row["id"].as_str().expect("meeting id"))
        .collect();
    assert_eq!(
        page2_ids,
        vec![first.as_str()],
        "the cursor continues after the last key without repeating it: {page2}"
    );
    assert!(
        page2.get("next_cursor").is_none(),
        "the terminal page carries no cursor: {page2}"
    );

    let (status, refused) = meetings::call(
        &f.running,
        "meetings.list",
        json!({"cursor": "not-a-cursor"}),
        None,
    )
    .await;
    assert_eq!(status, 422, "{refused}");
    assert!(
        refused["errors"].as_array().is_some_and(|rows| rows
            .iter()
            .any(|row| row["field"] == "cursor" && row["code"] == "invalid_cursor")),
        "a malformed cursor names the field: {refused}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn meetings_list_breaks_same_timestamp_ties_by_descending_id_across_pages() {
    let f = meetings::fixture().await;
    let first =
        meetings::id_of(&meetings::schedule(&f, "board", Some(meetings::policy()), None).await);
    let second = meetings::id_of(&meetings::schedule(&f, "board", None, None).await);
    let third = meetings::id_of(&meetings::schedule(&f, "board", None, None).await);
    let expected = [first.as_str(), second.as_str(), third.as_str()];

    // One pinned instant for all three rows: only the `id DESC` tiebreaker orders them.
    let ids: Vec<Uuid> = expected
        .iter()
        .map(|id| id.parse().expect("meeting uuid"))
        .collect();
    sqlx::query(
        "UPDATE meeting SET created_at = $2::timestamptz
          WHERE tenant_id = $1 AND id = ANY($3::uuid[])",
    )
    .bind(f.seeded.tenant_id)
    .bind("2026-02-01T12:00:00Z")
    .bind(&ids)
    .execute(&f.pg.super_pool)
    .await
    .expect("pin one shared sort key");

    let mut seen: Vec<String> = Vec::new();
    let mut cursor: Option<String> = None;
    loop {
        let mut input = json!({"limit": 1});
        if let Some(raw) = &cursor {
            input["cursor"] = json!(raw);
        }
        let page = meetings::ok(&f.running, "meetings.list", input, None).await;
        let items = page["items"].as_array().expect("page items");
        assert_eq!(items.len(), 1, "one row per page: {page}");
        seen.push(items[0]["id"].as_str().expect("meeting id").to_owned());
        match page["next_cursor"].as_str() {
            Some(next) => cursor = Some(next.to_owned()),
            None => break,
        }
        assert!(
            seen.len() <= expected.len(),
            "the cursor repeated a page instead of advancing: {seen:?}"
        );
    }

    assert_eq!(
        seen.len(),
        expected.len(),
        "every meeting is listed exactly once across the pages: {seen:?}"
    );
    for id in expected {
        assert_eq!(
            seen.iter().filter(|listed| *listed == id).count(),
            1,
            "meeting {id} appears exactly once: {seen:?}"
        );
    }
    let listed: Vec<Uuid> = seen.iter().map(|id| id.parse().expect("uuid")).collect();
    let mut descending = listed.clone();
    descending.sort_unstable_by(|a, b| b.cmp(a));
    assert_eq!(
        listed, descending,
        "equal timestamps order by id DESC: {seen:?}"
    );
}
