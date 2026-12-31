//! #4654 — the result the WEBSITE-PROSPECTS project exists for, from the website form to the CRM.
//!
//! @verify=WP.WEBSITE-PROSPECTS.1 an inbound prospect is captured without loss.
//! @verify=WP.WEBSITE-PROSPECTS.2 a prospect is qualified into a CRM lead.
//!
//! Every step goes through `POST /api/actions/<name>/invocations` of a served app on a real
//! Postgres, and every result is read from the rows it stored. `lead_capture.rs` holds the rules of
//! one limit or one reply at a time; this file follows whole submissions.

use crate::support;

use serde_json::{Value, json};
use uuid::Uuid;

/// The tenant's owner: a signed-in person with the admin role.
const OWNER: &str = "dev:alice";

async fn call(running: &support::Running, action: &str, input: Value) -> (u16, Value) {
    running.invoke(action, OWNER, input, None, None, None).await
}

/// Call an action that must answer `status`, and return its output.
async fn done(running: &support::Running, action: &str, input: Value, status: u16) -> Value {
    let (answered, body) = call(running, action, input).await;
    assert_eq!(answered, status, "{action}: {body}");
    body["output"].clone()
}

/// What the website sends when a visitor submits the intake form.
fn form(address: &str, name: &str, source: &str, message: &str, phone: &str) -> Value {
    json!({
        "address": address,
        "name": name,
        "source": source,
        "message": message,
        "site": "example-site",
        "locale": "en",
        "utm": {"utm_campaign": "spring"},
        "consent_to_contact": true,
        "meta": {"phone": phone},
    })
}

/// Submit the form and return the reference the visitor's website receives.
async fn submit(running: &support::Running, form: &Value) -> String {
    let output = done(running, "lead.capture", form.clone(), 201).await;
    output["capture_id"].as_str().expect("reference").to_owned()
}

/// The cards that carry a submission's reference: id, card type, name, message, meta and lane.
async fn prospects(
    pg: &support::Pg,
    tenant: Uuid,
    reference: &str,
) -> Vec<(Uuid, String, String, String, Value, String)> {
    sqlx::query_as(
        "SELECT c.id, t.code, c.name, c.description, c.meta, l.kind
           FROM card c
           JOIN card_type t ON t.tenant_id = c.tenant_id AND t.id = c.card_type_id
           JOIN list l ON l.tenant_id = c.tenant_id AND l.id = c.list_id
          WHERE c.tenant_id = $1 AND c.meta->>'lead_reference' = $2",
    )
    .bind(tenant)
    .bind(reference)
    .fetch_all(&pg.super_pool)
    .await
    .expect("read the recorded prospects")
}

/// @verify=WP.WEBSITE-PROSPECTS.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn every_submitted_form_is_recorded_as_a_prospect_with_its_source() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    crate::lead_capture::set_limits(&pg, &seeded, json!({"per_source_daily": 3})).await;

    // Two websites. One address writes twice with different questions, and the fourth form of the
    // first website is over its limit.
    let forms = [
        form("a@example.com", "Visitor A", "site-one", "A pilot", "100"),
        form(
            "b@example.com",
            "Visitor B",
            "site-two",
            "Prices\nand dates",
            "200",
        ),
        form(
            "a@example.com",
            "Visitor A",
            "site-one",
            "A second question",
            "100",
        ),
        form("c@example.com", "Visitor C", "site-one", "A demo", "300"),
        form(
            "d@example.com",
            "Visitor D",
            "site-one",
            "Over the limit",
            "400",
        ),
        form(
            "e@example.com",
            "Visitor E",
            "site-two",
            "A partnership",
            "500",
        ),
    ];
    let over_the_limit = 4;
    let mut references = Vec::new();
    for form in &forms {
        references.push(submit(&running, form).await);
    }

    // The form over the limit waits, whole and with its source, for a person to release it.
    let held = done(&running, "lead.held_list", json!({}), 200).await;
    let items = held["items"].as_array().expect("held enquiries");
    assert_eq!(items.len(), 1, "only the form over the limit waits: {held}");
    let sent = &forms[over_the_limit];
    assert_eq!(items[0]["reference"], json!(references[over_the_limit]));
    for field in ["address", "name", "source", "message"] {
        assert_eq!(items[0][field], sent[field], "held {field}");
    }
    let release = json!({"ids": [items[0]["id"]], "decision": "release"});
    let released = done(&running, "lead.held_decide", release, 200).await;
    assert_eq!(released["items"][0]["status"], json!("released"));

    // Now every form is one prospect of its own, with everything the visitor sent.
    for (sent, reference) in forms.iter().zip(&references) {
        let found = prospects(&pg, seeded.tenant_id, reference).await;
        assert_eq!(found.len(), 1, "one prospect for {sent}");
        let (card_id, card_type, name, message, meta, lane) = &found[0];
        assert_eq!((card_type.as_str(), lane.as_str()), ("lead", "intake"));
        assert_eq!(json!(name), sent["name"]);
        assert_eq!(json!(message), sent["message"]);
        for field in [
            "source",
            "address",
            "site",
            "locale",
            "utm",
            "consent_to_contact",
        ] {
            assert_eq!(meta[field], sent[field], "{field} of {sent}");
        }
        assert_eq!(meta["phone"], sent["meta"]["phone"], "phone of {sent}");

        // The capture record names the same source, and the owner reads it back on the card.
        let recorded: Vec<(String, String)> = sqlx::query_as(
            "SELECT address, source FROM lead_capture WHERE tenant_id = $1 AND card_id = $2",
        )
        .bind(seeded.tenant_id)
        .bind(card_id)
        .fetch_all(&pg.super_pool)
        .await
        .expect("read the capture record");
        assert_eq!(recorded.len(), 1, "one capture record for {sent}");
        assert_eq!(json!(recorded[0].0), sent["address"]);
        assert_eq!(json!(recorded[0].1), sent["source"]);
        let read = done(&running, "cards.get", json!({"id": card_id}), 200).await;
        assert_eq!(read["card"]["meta"]["source"], sent["source"], "{read}");
    }
    assert_eq!(
        crate::lead_capture::total(&pg, &seeded, "card").await,
        forms.len() as i64,
        "as many prospects as submitted forms"
    );
}

/// The CRM leads (`crm_lead` cards) that carry an address, in their meta or their `email` field.
async fn crm_leads(pg: &support::Pg, tenant: Uuid, address: &str) -> Vec<Uuid> {
    sqlx::query_scalar(
        "SELECT c.id
           FROM card c
           JOIN card_type t ON t.tenant_id = c.tenant_id AND t.id = c.card_type_id
          WHERE c.tenant_id = $1 AND t.code = 'crm_lead'
            AND (c.meta->>'address' = $2 OR c.meta->>'email' = $2 OR EXISTS (
                SELECT 1
                  FROM custom_field_value v
                  JOIN custom_field f
                    ON f.tenant_id = v.tenant_id AND f.id = v.custom_field_id
                 WHERE v.tenant_id = c.tenant_id AND v.card_id = c.id
                   AND f.name = 'email' AND v.content #>> '{}' = $2))",
    )
    .bind(tenant)
    .bind(address)
    .fetch_all(&pg.super_pool)
    .await
    .expect("read the CRM leads")
}

/// Subscribe a website to card changes, so that every one queues a delivery.
async fn subscribe(pg: &support::Pg, tenant: Uuid) {
    sqlx::query(
        "INSERT INTO webhook_subscription (tenant_id, url, events)
         VALUES ($1, 'https://example.com/hook', '{card.updated}')",
    )
    .bind(tenant)
    .execute(&pg.super_pool)
    .await
    .expect("subscribe to card changes");
}

/// A captured prospect on the tenant's default board.
async fn prospect(
    pg: &support::Pg,
    running: &support::Running,
    tenant: Uuid,
    address: &str,
) -> Uuid {
    let reference = submit(
        running,
        &form(address, "Visitor", "site-one", "A pilot", "100"),
    )
    .await;
    let found = prospects(pg, tenant, &reference).await;
    assert_eq!(found.len(), 1, "one recorded prospect");
    found[0].0
}

/// Everything a card row stores, with its type's code as `type`.
async fn stored(pg: &support::Pg, card: Uuid) -> Value {
    sqlx::query_scalar(
        "SELECT to_jsonb(c) || jsonb_build_object('type', t.code)
           FROM card c
           JOIN card_type t ON t.tenant_id = c.tenant_id AND t.id = c.card_type_id
          WHERE c.id = $1",
    )
    .bind(card)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the card")
}

/// The card is the same one as `before`: only its type changed, in one write.
fn assert_converted(before: &Value, after: &Value) {
    let mut expected = before.clone();
    expected["type"] = json!("crm_lead");
    expected["version"] = json!(before["version"].as_i64().expect("version") + 1);
    for field in ["card_type_id", "updated_at"] {
        assert_ne!(after[field], before[field], "{field} changes");
        expected[field] = after[field].clone();
    }
    assert_eq!(before["type"], json!("lead"));
    assert_eq!(after, &expected, "nothing else on the card changes");
}

/// How many qualifications, change events and queued deliveries a card has.
async fn written(pg: &support::Pg, card: Uuid) -> (i64, i64, i64) {
    sqlx::query_as(
        "SELECT (SELECT count(*) FROM lead_qualification WHERE card_id = $1),
                (SELECT count(*) FROM event WHERE aggregate_id = $1 AND type = 'card.updated'),
                (SELECT count(*) FROM job
                  WHERE kind = 'webhook.deliver' AND payload #>> '{body,data,id}' = $1::text)",
    )
    .bind(card)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count what the qualification wrote")
}

/// A rule that scores 75 of 100 when the budget is confirmed, and 0 when it is not.
fn criteria(budget: bool) -> Value {
    json!([
        {"key": "budget", "weight": 75, "passed": budget, "evidence": "asked by phone"},
        {"key": "authority", "weight": 25, "passed": false, "evidence": "not yet known"},
    ])
}

/// Qualify a prospect against a threshold of 60.
async fn qualify(running: &support::Running, card: Uuid, budget: bool) -> (u16, Value) {
    let rule = json!({"card_id": card, "criteria": criteria(budget), "threshold": 60});
    call(running, "lead.qualify", rule).await
}

/// Qualify a prospect and expect the band that `budget` gives.
async fn qualified(running: &support::Running, card: Uuid, budget: bool) {
    let (status, body) = qualify(running, card, budget).await;
    assert_eq!(status, 201, "{body}");
    let band = if budget { "qualified" } else { "unqualified" };
    assert_eq!(body["output"]["band"], json!(band), "{body}");
}

/// @verify=WP.WEBSITE-PROSPECTS.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_qualified_prospect_is_a_crm_lead_with_its_outcome() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    conveyor_store::seed::seed_catalogue(&pg.owner, Some("dev-a"))
        .await
        .expect("the full catalogue export");
    let running = support::Running::start(&pg).await;

    // The website's form is recorded on the tenant's own CRM board.
    let project = json!({"title": "Website prospects", "project_type_code": "crm"});
    let project = done(&running, "projects.create", project, 201).await;
    let view = done(&running, "projects.get", json!({"id": project["id"]}), 200).await;
    let board = view["boards"][0]["id"].clone();
    let mut sent = form("a@example.com", "Visitor A", "site-one", "A pilot", "100");
    sent["board_id"] = board.clone();
    let reference = submit(&running, &sent).await;
    let found = prospects(&pg, seeded.tenant_id, &reference).await;
    assert_eq!(found.len(), 1, "one recorded prospect");
    let prospect = found[0].0;
    let before = stored(&pg, prospect).await;
    let captured = capture_record(&pg, prospect).await;
    let cards = crate::lead_capture::total(&pg, &seeded, "card").await;

    qualified(&running, prospect, true).await;

    // The prospect's own card is now the one CRM lead, with everything the visitor sent.
    let leads = crm_leads(&pg, seeded.tenant_id, "a@example.com").await;
    assert_eq!(leads, [prospect], "the prospect itself is the one CRM lead");
    let now = crate::lead_capture::total(&pg, &seeded, "card").await;
    assert_eq!(now, cards, "no card is added");
    assert_converted(&before, &stored(&pg, prospect).await);
    let lead = prospects(&pg, seeded.tenant_id, &reference).await;
    assert_eq!(lead.len(), 1, "the visitor's reference still finds it");
    assert_eq!(json!(lead[0].2), sent["name"]);
    assert_eq!(json!(lead[0].3), sent["message"]);
    assert_eq!(lead[0].4["source"], sent["source"]);
    assert_eq!(lead[0].5, "intake");
    assert_eq!(capture_record(&pg, prospect).await, captured);

    // It carries its outcome.
    let read = json!({"card_id": prospect});
    let carried = done(&running, "lead.qualification_get", read, 200).await;
    assert_eq!(carried["address"], json!("a@example.com"));
    assert_eq!(carried["source"], json!("site-one"));
    assert_eq!(carried["score"], json!(75));
    assert_eq!(carried["band"], json!("qualified"));
    assert_eq!(carried["evidence"]["budget"], json!("asked by phone"));

    // Sales takes the card's type now. An opportunity still needs a handover and a typed lead with
    // an accountable seat, which no action adds to an existing card yet.
    let opportunity = json!({
        "card_id": prospect,
        "amount_cents": 250000,
        "currency": "usd",
        "probability": 40,
        "next_action": "book demo",
        "expected_close_date": "2027-03-31",
        "attributes": {},
    });
    let (status, refused) = call(&running, "opportunity.create", opportunity).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        refused["type"],
        json!("sales_lead_unqualified"),
        "{refused}"
    );
    let reason = json!("the lead card has no typed lead row");
    assert_eq!(refused["detail"], reason, "{refused}");

    // And the CRM board's own rules move it on.
    let view = done(&running, "boards.get", json!({"id": board}), 200).await;
    let lanes = view["lists"].as_array().expect("lanes");
    let active = lanes
        .iter()
        .find(|lane| lane["list"]["kind"] == json!("active"))
        .expect("an active lane");
    let target = json!({"id": prospect, "list_id": active["list"]["id"]});
    let version = stored(&pg, prospect).await["version"].to_string();
    let version = Some(format!("\"{version}\""));
    let (status, moved) = running
        .invoke("cards.move", OWNER, target, version.as_deref(), None, None)
        .await;
    assert_eq!(status, 200, "{moved}");
    assert_eq!(moved["output"]["list_id"], active["list"]["id"]);
    assert_eq!(moved["output"]["card_type_code"], json!("crm_lead"));
}

/// The capture record behind a card, whole.
async fn capture_record(pg: &support::Pg, card: Uuid) -> Vec<Value> {
    sqlx::query_scalar("SELECT to_jsonb(l) FROM lead_capture l WHERE l.card_id = $1")
        .bind(card)
        .fetch_all(&pg.super_pool)
        .await
        .expect("read the capture record")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unqualified_score_changes_nothing_and_a_later_pass_converts() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    subscribe(&pg, seeded.tenant_id).await;
    let card = prospect(&pg, &running, seeded.tenant_id, "a@example.com").await;
    let before = stored(&pg, card).await;

    qualified(&running, card, false).await;
    assert_eq!(stored(&pg, card).await, before, "the card is untouched");
    assert_eq!(written(&pg, card).await, (1, 0, 0), "only the outcome");

    // On the default board, which the tenant never set up, the card converts where it is.
    qualified(&running, card, true).await;
    assert_converted(&before, &stored(&pg, card).await);
    assert_eq!(written(&pg, card).await, (2, 1, 1));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_lead_that_later_fails_stays_a_crm_lead_and_is_not_handed_over() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let card = prospect(&pg, &running, seeded.tenant_id, "a@example.com").await;
    qualified(&running, card, true).await;
    let converted = stored(&pg, card).await;
    assert_eq!(converted["type"], json!("crm_lead"));

    // Without a `qualification_id` the latest result decides the handover. A call that names the
    // earlier qualified one is still accepted, as it was before #4654.
    qualified(&running, card, false).await;
    let handover = json!({"card_id": card, "owner_id": seeded.user_id});
    let (status, refused) = call(&running, "lead.handover", handover).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], json!("lead_unqualified"), "{refused}");
    assert_eq!(stored(&pg, card).await, converted, "it stays a CRM lead");
    assert_eq!(written(&pg, card).await.1, 1, "one conversion event");
}

/// Wait until `count` sessions of this test's database wait for a lock.
async fn until_waiting(pg: &support::Pg, count: i64) {
    for _ in 0..200 {
        let waiting: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM pg_stat_activity
              WHERE datname = current_database() AND wait_event_type = 'Lock'",
        )
        .fetch_one(&pg.super_pool)
        .await
        .expect("read the waiting sessions");
        if waiting >= count {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    panic!("{count} qualifications never waited at the same time");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn repeated_and_concurrent_qualifications_convert_once() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    subscribe(&pg, seeded.tenant_id).await;

    // The first card is also the tenant's first CRM lead, so both calls create the card type.
    for address in ["a@example.com", "b@example.com"] {
        let card = prospect(&pg, &running, seeded.tenant_id, address).await;
        let before = stored(&pg, card).await;

        // Both calls are held at the card until each of them is inside its transaction.
        let mut hold = pg.super_pool.begin().await.expect("begin");
        sqlx::query("SELECT id FROM card WHERE id = $1 FOR UPDATE")
            .bind(card)
            .execute(&mut *hold)
            .await
            .expect("hold the card");
        let release = async {
            until_waiting(&pg, 2).await;
            hold.rollback().await.expect("release the card");
        };
        let (first, second, ()) = tokio::join!(
            qualify(&running, card, true),
            qualify(&running, card, true),
            release,
        );
        assert_eq!((first.0, second.0), (201, 201), "{first:?} {second:?}");
        assert_converted(&before, &stored(&pg, card).await);
        assert_eq!(written(&pg, card).await, (2, 1, 1), "one conversion");

        qualified(&running, card, true).await;
        assert_converted(&before, &stored(&pg, card).await);
        assert_eq!(written(&pg, card).await, (3, 1, 1), "still one conversion");
        let leads = crm_leads(&pg, seeded.tenant_id, address).await;
        assert_eq!(leads, [card], "one CRM lead");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_suppressed_address_is_neither_qualified_nor_converted() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let card = prospect(&pg, &running, seeded.tenant_id, "a@example.com").await;
    let before = stored(&pg, card).await;
    sqlx::query(
        "INSERT INTO email_suppression (tenant_id, address, reason)
         VALUES ($1, 'a@example.com', 'manual')",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("suppress the address");

    let (status, refused) = qualify(&running, card, true).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], json!("lead_suppressed"), "{refused}");
    assert_eq!(stored(&pg, card).await, before);
    assert_eq!(written(&pg, card).await, (0, 0, 0));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn another_tenants_prospect_is_not_found_and_not_changed() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let other = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let running = support::Running::start(&pg).await;
    let card = prospect(&pg, &running, seeded.tenant_id, "a@example.com").await;
    let before = stored(&pg, card).await;

    let rule = json!({"card_id": card, "criteria": criteria(true), "threshold": 60});
    let (status, refused) = running
        .invoke("lead.qualify", "dev:bob", rule, None, None, None)
        .await;
    assert_eq!(status, 404, "{refused}");
    assert_eq!(stored(&pg, card).await, before);
    assert_eq!(written(&pg, card).await, (0, 0, 0));
    let rows = crate::lead_capture::total(&pg, &other, "lead_qualification").await;
    assert_eq!(rows, 0, "nothing is recorded for the other tenant");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_conversation_that_qualifies_a_prospect_makes_it_a_crm_lead() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    subscribe(&pg, seeded.tenant_id).await;
    let card = prospect(&pg, &running, seeded.tenant_id, "a@example.com").await;
    let before = stored(&pg, card).await;
    let policy = json!({"qualification_threshold": 60});
    done(&running, "sdr.policy_set", policy, 200).await;
    let conversation = json!({"external_id": "chat-1", "channel": "web_chat", "title": "Chat"});
    done(&running, "conversations.upsert", conversation, 200).await;

    let rule =
        |budget| json!({"external_id": "chat-1", "card_id": card, "criteria": criteria(budget)});
    done(&running, "sdr.qualify", rule(false), 201).await;
    assert_eq!(stored(&pg, card).await, before, "the card is untouched");
    let outcome = done(&running, "sdr.qualify", rule(true), 201).await;
    assert_eq!(outcome["band"], json!("qualified"), "{outcome}");
    assert_eq!(outcome["address"], json!("a@example.com"));
    assert_eq!(outcome["source"], json!("site-one"));
    assert_converted(&before, &stored(&pg, card).await);
    done(&running, "sdr.qualify", rule(true), 201).await;
    assert_converted(&before, &stored(&pg, card).await);
    assert_eq!(written(&pg, card).await, (3, 1, 1), "one conversion");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_conversion_is_announced_once_and_makes_an_older_version_stale() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    subscribe(&pg, seeded.tenant_id).await;
    let card = prospect(&pg, &running, seeded.tenant_id, "a@example.com").await;
    let old = stored(&pg, card).await["version"].to_string();
    qualified(&running, card, true).await;
    qualified(&running, card, true).await;

    // One delivery is queued for the website, and it shows the type before and after.
    let queued: Vec<Value> = sqlx::query_scalar(
        "SELECT payload -> 'body' FROM job WHERE tenant_id = $1 AND kind = 'webhook.deliver'",
    )
    .bind(seeded.tenant_id)
    .fetch_all(&pg.super_pool)
    .await
    .expect("read the queued deliveries");
    assert_eq!(queued.len(), 1, "{queued:?}");
    assert_eq!(queued[0]["event"], json!("card.updated"));
    assert_eq!(queued[0]["data"]["id"], json!(card));
    assert_eq!(queued[0]["prevData"]["id"], json!(card));
    assert_eq!(queued[0]["prevData"]["card_type_code"], json!("lead"));
    assert_eq!(queued[0]["data"]["card_type_code"], json!("crm_lead"));

    // Somebody who still has the prospect open cannot overwrite the CRM lead.
    let converted = stored(&pg, card).await;
    let rename = json!({"id": card, "name": "Renamed"});
    let old = Some(format!("\"{old}\""));
    let (status, stale) = running
        .invoke("cards.update", OWNER, rename, old.as_deref(), None, None)
        .await;
    assert_eq!(status, 412, "{stale}");
    assert_eq!(stored(&pg, card).await, converted);
}
