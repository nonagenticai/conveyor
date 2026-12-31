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
    let mut sent = form("a@example.com", "Visitor A", "site-one", "A pilot", "100");
    sent["board_id"] = view["boards"][0]["id"].clone();
    let reference = submit(&running, &sent).await;
    let found = prospects(&pg, seeded.tenant_id, &reference).await;
    assert_eq!(found.len(), 1, "one recorded prospect");
    let prospect = found[0].0;

    let criteria = json!([
        {"key": "budget", "weight": 75, "passed": true, "evidence": "budget confirmed"},
        {"key": "authority", "weight": 25, "passed": false, "evidence": "not yet known"},
    ]);
    let rule = json!({"card_id": prospect, "criteria": criteria, "threshold": 60});
    let outcome = done(&running, "lead.qualify", rule, 201).await;
    assert_eq!(outcome["band"], json!("qualified"), "{outcome}");

    let leads = crm_leads(&pg, seeded.tenant_id, "a@example.com").await;
    let opportunity = json!({
        "card_id": prospect,
        "amount_cents": 250000,
        "currency": "usd",
        "probability": 40,
        "next_action": "book demo",
        "expected_close_date": "2027-03-31",
        "attributes": {},
    });
    let (status, sales) = call(&running, "opportunity.create", opportunity).await;
    assert_eq!(
        leads.len(),
        1,
        "the qualified prospect is one CRM lead; its card is still of type {:?} and sales answers \
         {status}: {sales}",
        found[0].1
    );
    let read = json!({"card_id": leads[0]});
    let carried = done(&running, "lead.qualification_get", read, 200).await;
    assert_eq!(carried["address"], json!("a@example.com"));
    assert_eq!(carried["source"], json!("site-one"));
    assert_eq!(carried["score"], json!(75));
    assert_eq!(carried["band"], json!("qualified"));
    assert_eq!(carried["evidence"]["budget"], json!("budget confirmed"));
}
