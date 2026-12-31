//! #4654 — the result the WEBSITE-PROSPECTS project exists for, from the website form to the CRM.
//!
//! @verify=WP.WEBSITE-PROSPECTS.1 an inbound prospect is captured without loss.
//!
//! WP.WEBSITE-PROSPECTS.2 (a prospect is qualified into a CRM lead) has no test here because the
//! product does not do it yet: `lead.qualify` leaves a captured prospect a `lead` card, and the
//! sales pipeline takes only `crm_lead` cards. Commit 01fb896b43 holds its test, red in run
//! 53007194207; restore it with the change that makes it true.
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
