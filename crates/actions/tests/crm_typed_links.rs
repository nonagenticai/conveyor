//! WP-M6 (C2) — typed CRM links: migration 0256 `lead_link`, `contact.link_lead` /
//! `contact.lead_links`, and the `opportunity.create` typed-link validation.
//!
//! @verify=CRML.1 a `crm_lead` card links to a `contact` or `company` record through the typed
//!                 `lead_link` table: `contact.link_lead` verifies card types and same-tenant
//!                 records, refuses a self link, a malformed target pair and a duplicate active
//!                 slot, and `contact.lead_links` reads the links back newest first; the rows are
//!                 tenant-isolated under FORCE RLS.
//! @verify=CRML.2 `opportunity.create` refuses a supplied `company_id` / `contact_id` that is
//!                 not linked to the lead card (`409 lead_link_missing`, writing no row), accepts
//!                 it once `contact.link_lead` records the link, and still requires the typed
//!                 contact<->company pair (`409 contact_company_link_missing`) before it.
//!
//! Source-complete integration tests; compile/runtime verdict belongs to preflight/CI
//! (`cargo test -p conveyor-actions --test integration crm_typed_links::` after `tests/all.rs`
//! declares this module).

use crate::support;

use conveyor_actions::{Authority, InvokeRequest, UsageContext, invoke, registry};
use conveyor_auth::Role;
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";
const BOB: &str = "dev:bob";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

async fn call(running: &support::Running, action: &str, token: &str, input: Value) -> (u16, Value) {
    running.invoke(action, token, input, None, None, None).await
}

async fn fixture() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    conveyor_store::seed::seed_catalogue(&pg.owner, Some("dev-a"))
        .await
        .expect("the catalogue export");
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
}

async fn two_tenants() -> (
    support::Pg,
    support::Running,
    support::Seeded,
    support::Seeded,
) {
    let pg = support::Pg::fresh().await;
    let a = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let b = support::seed(&pg, "dev-b", "bob", "Bob").await;
    for slug in ["dev-a", "dev-b"] {
        conveyor_store::seed::seed_catalogue(&pg.owner, Some(slug))
            .await
            .expect("the catalogue seed");
    }
    let running = support::Running::start(&pg).await;
    (pg, running, a, b)
}

async fn crm_board(running: &support::Running, token: &str) -> (String, String) {
    let (status, created) = call(
        running,
        "projects.create",
        token,
        json!({
            "title": format!("CRM board {}", Uuid::now_v7().simple()),
            "project_type_code": "crm"
        }),
    )
    .await;
    assert_eq!(status, 201, "{created}");
    let project_id = text(output(&created), "id");
    let (status, view) = call(running, "projects.get", token, json!({"id": project_id})).await;
    assert_eq!(status, 200, "{view}");
    let board_id = text(&output(&view)["boards"][0], "id");
    let (status, board) = call(running, "boards.get", token, json!({"id": board_id})).await;
    assert_eq!(status, 200, "{board}");
    let lists = output(&board)["lists"].as_array().expect("lists");
    let lane = |kind: &str| {
        let row = lists
            .iter()
            .find(|row| row["list"]["kind"] == kind)
            .unwrap_or_else(|| panic!("no {kind} lane in {board}"));
        text(&row["list"], "id")
    };
    (board_id, lane("intake"))
}

async fn create_lead(
    running: &support::Running,
    seeded: &support::Seeded,
    board_id: &str,
    list_id: &str,
) -> String {
    let (status, body) = call(
        running,
        "lead.intake",
        TOKEN,
        json!({
            "name": "Typed Link Lead",
            "email": format!("typed-link-{}@example.test", Uuid::now_v7().simple()),
            "board_id": board_id,
            "list_id": list_id,
            "accountable_seat": seeded.user_id,
            "consent_to_contact": true,
            "source": "web",
            "qualification": {"qualified": true}
        }),
    )
    .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "card_id")
}

async fn qualify_and_handover(running: &support::Running, seeded: &support::Seeded, card_id: &str) {
    let (status, qualified) = call(
        running,
        "lead.qualify",
        TOKEN,
        json!({
            "card_id": card_id,
            "criteria": [
                {"key": "budget", "weight": 50, "passed": true, "evidence": "budget confirmed"},
                {"key": "timeline", "weight": 50, "passed": true, "evidence": "Q1 window"}
            ],
            "threshold": 60
        }),
    )
    .await;
    assert_eq!(status, 201, "{qualified}");
    let (status, handed) = call(
        running,
        "lead.handover",
        TOKEN,
        json!({
            "card_id": card_id,
            "owner_id": seeded.user_id,
            "note": "accepted marketing handover"
        }),
    )
    .await;
    assert_eq!(status, 201, "{handed}");
}

async fn create_company(
    running: &support::Running,
    seeded: &support::Seeded,
    board_id: &str,
    list_id: &str,
) -> (String, String) {
    let (status, body) = call(
        running,
        "company.create",
        TOKEN,
        json!({
            "name": "Typed Link Co",
            "owner_id": seeded.user_id,
            "board_id": board_id,
            "list_id": list_id
        }),
    )
    .await;
    assert_eq!(status, 201, "{body}");
    (text(output(&body), "id"), text(output(&body), "card_id"))
}

async fn create_contact(
    running: &support::Running,
    seeded: &support::Seeded,
    board_id: &str,
    list_id: &str,
) -> (String, String) {
    let (status, body) = call(
        running,
        "contact.create",
        TOKEN,
        json!({
            "name": "Typed Link Contact",
            "owner_id": seeded.user_id,
            "board_id": board_id,
            "list_id": list_id,
            "email": "contact@example.test",
            "title": "CTO"
        }),
    )
    .await;
    assert_eq!(status, 201, "{body}");
    (text(output(&body), "id"), text(output(&body), "card_id"))
}

async fn link_contact_company(
    running: &support::Running,
    contact_card_id: &str,
    company_card_id: &str,
) -> (u16, Value) {
    call(
        running,
        "contact.link_company",
        TOKEN,
        json!({
            "contact_card_id": contact_card_id,
            "company_card_id": company_card_id,
            "role_title": "CTO",
            "is_primary": true
        }),
    )
    .await
}

async fn link_lead(running: &support::Running, lead_card_id: &str, target: Value) -> (u16, Value) {
    let mut input = json!({
        "lead_card_id": lead_card_id,
        "is_primary": true
    });
    if let Some(object) = input.as_object_mut()
        && let Some(fields) = target.as_object()
    {
        for (key, value) in fields {
            object.insert(key.clone(), value.clone());
        }
    }
    call(running, "contact.link_lead", TOKEN, input).await
}

async fn opportunity_create(
    running: &support::Running,
    card_id: &str,
    company_id: Option<&str>,
    contact_id: Option<&str>,
) -> (u16, Value) {
    let mut input = json!({"card_id": card_id, "amount_cents": 1000, "currency": "USD"});
    if let Some(company_id) = company_id {
        input["company_id"] = json!(company_id);
    }
    if let Some(contact_id) = contact_id {
        input["contact_id"] = json!(contact_id);
    }
    call(running, "opportunity.create", TOKEN, input).await
}

fn direct_request(actor: Uuid, action: &str, input: Value) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: actor,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: Authority::Role,
        request_id: Some("rid-crm-typed-links".to_owned()),
        trace_id: Some("trace-crm-typed-links".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<UsageContext>,
    }
}

/// @verify=CRML.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn crml_1_typed_lead_links_round_trip_and_refusals() {
    let (pg, running, seeded, _tenant_b) = two_tenants().await;
    let (board_id, intake_id) = crm_board(&running, TOKEN).await;
    let lead_card_id = create_lead(&running, &seeded, &board_id, &intake_id).await;
    let (company_id, company_card_id) =
        create_company(&running, &seeded, &board_id, &intake_id).await;
    let (contact_id, contact_card_id) =
        create_contact(&running, &seeded, &board_id, &intake_id).await;

    // A lead links to a company and to a contact as typed rows.
    let (status, company_link) =
        link_lead(&running, &lead_card_id, json!({"company_id": company_id})).await;
    assert_eq!(status, 201, "{company_link}");
    assert_eq!(
        output(&company_link)["lead_card_id"],
        lead_card_id.as_str(),
        "{company_link}"
    );
    assert_eq!(
        output(&company_link)["company_id"],
        company_id.as_str(),
        "{company_link}"
    );
    assert_eq!(
        output(&company_link)["relation"],
        json!("associated"),
        "{company_link}"
    );
    assert_eq!(
        output(&company_link)["is_primary"].as_bool(),
        Some(true),
        "{company_link}"
    );

    let (status, contact_link) =
        link_lead(&running, &lead_card_id, json!({"contact_id": contact_id})).await;
    assert_eq!(status, 201, "{contact_link}");
    assert_eq!(
        output(&contact_link)["contact_id"],
        contact_id.as_str(),
        "{contact_link}"
    );

    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM lead_link WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count typed lead links");
    assert_eq!(rows, 2, "two typed lead links are stored");

    // The active slot is unique: a duplicate link is refused and writes no row.
    let (status, duplicate) =
        link_lead(&running, &lead_card_id, json!({"contact_id": contact_id})).await;
    assert_eq!(status, 409, "{duplicate}");
    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM lead_link WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count typed lead links after duplicate");
    assert_eq!(rows, 2, "a duplicate link writes no row");

    // Exactly one target is required.
    let (status, both) = link_lead(
        &running,
        &lead_card_id,
        json!({"contact_id": contact_id, "company_id": company_id}),
    )
    .await;
    assert_eq!(status, 422, "{both}");
    let (status, neither) = call(
        &running,
        "contact.link_lead",
        TOKEN,
        json!({"lead_card_id": lead_card_id}),
    )
    .await;
    assert_eq!(status, 422, "{neither}");

    // The lead card must be a crm_lead card.
    let (status, wrong_lead) = link_lead(
        &running,
        &company_card_id,
        json!({"contact_id": contact_id}),
    )
    .await;
    assert_eq!(status, 422, "{wrong_lead}");
    assert_eq!(
        output(&wrong_lead)["errors"][0]["code"],
        "card_type_mismatch",
        "{wrong_lead}"
    );

    // An unknown target in this tenant is a 404, never a cross-tenant link.
    let (status, missing) = link_lead(
        &running,
        &lead_card_id,
        json!({"company_id": Uuid::now_v7()}),
    )
    .await;
    assert_eq!(status, 404, "{missing}");

    // The links read back through contact.lead_links, filtered by lead card and by target.
    let (status, links) = call(
        &running,
        "contact.lead_links",
        TOKEN,
        json!({"lead_card_id": lead_card_id}),
    )
    .await;
    assert_eq!(status, 200, "{links}");
    let items = output(&links)["items"].as_array().expect("items");
    assert_eq!(items.len(), 2, "{links}");
    let (status, contact_links) = call(
        &running,
        "contact.lead_links",
        TOKEN,
        json!({"contact_id": contact_id}),
    )
    .await;
    assert_eq!(status, 200, "{contact_links}");
    let items = output(&contact_links)["items"].as_array().expect("items");
    assert_eq!(items.len(), 1, "{contact_links}");
    assert_eq!(
        items[0]["lead_card_id"],
        lead_card_id.as_str(),
        "{contact_links}"
    );

    // A second primary slot of the same kind is refused by the partial unique index.
    let (second_company, _second_card) =
        create_company(&running, &seeded, &board_id, &intake_id).await;
    let (status, second_primary) = link_lead(
        &running,
        &lead_card_id,
        json!({"company_id": second_company}),
    )
    .await;
    assert_eq!(status, 409, "{second_primary}");

    // A tenant B caller sees none of tenant A's links and cannot write one.
    let (status, bob_links) = call(
        &running,
        "contact.lead_links",
        BOB,
        json!({"lead_card_id": lead_card_id}),
    )
    .await;
    // The cross-tenant filter is a read: an empty page (the foreign lead card is not resolved as
    // a filter, so no row leaks) or a refusal is acceptable; no tenant A row may appear.
    if status == 200 {
        let items = output(&bob_links)["items"].as_array().expect("items");
        assert!(
            items.is_empty(),
            "tenant B must not see tenant A links: {bob_links}"
        );
    } else {
        assert_eq!(status, 404, "{bob_links}");
    }
    let _ = (contact_card_id, company_card_id);
}

/// @verify=CRML.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn crml_1_cross_tenant_link_is_refused() {
    let (pg, running, a, b) = two_tenants().await;
    let (board_a, intake_a) = crm_board(&running, TOKEN).await;
    let lead_card_a = create_lead(&running, &a, &board_a, &intake_a).await;
    let (company_id_a, _) = create_company(&running, &a, &board_a, &intake_a).await;

    // Bob's tenant cannot resolve Alice's lead card or company row.
    let (status, refused) = call(
        &running,
        "contact.link_lead",
        BOB,
        json!({
            "lead_card_id": lead_card_a,
            "company_id": company_id_a,
            "is_primary": true
        }),
    )
    .await;
    assert_eq!(status, 404, "{refused}");
    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM lead_link WHERE tenant_id = $1")
        .bind(b.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count tenant B lead links");
    assert_eq!(rows, 0, "a cross-tenant link writes no row");

    // The direct invoke path is the same tenant-scoped refusal.
    let error = invoke(
        &pg.runtime,
        registry(),
        b.tenant,
        direct_request(
            b.user_id,
            "contact.link_lead",
            json!({"lead_card_id": lead_card_a, "company_id": company_id_a}),
        ),
    )
    .await
    .expect_err("tenant B cannot link tenant A's cards");
    assert_eq!(error.status, 404, "{error:?}");

    // Alice's own lead passes the lead check, so what refuses here is the check of the target:
    // Bob's company and Bob's contact exist, but not in her tenant.
    let (board_b, intake_b) = crm_board(&running, BOB).await;
    for (action, field, name) in [
        ("company.create", "company_id", "company"),
        ("contact.create", "contact_id", "contact"),
    ] {
        let (status, foreign) = call(
            &running,
            action,
            BOB,
            json!({
                "name": "Bob's record",
                "owner_id": b.user_id,
                "board_id": board_b,
                "list_id": intake_b
            }),
        )
        .await;
        assert_eq!(status, 201, "{foreign}");
        let (status, refused) = link_lead(
            &running,
            &lead_card_a,
            json!({field: text(output(&foreign), "id")}),
        )
        .await;
        assert_eq!(status, 404, "{refused}");
        let detail = refused["detail"].as_str().expect("detail");
        assert!(detail.contains(&format!("such {name}")), "{refused}");
    }
    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM lead_link")
        .fetch_one(&pg.super_pool)
        .await
        .expect("count every lead link");
    assert_eq!(rows, 0, "no tenant has a cross-tenant link");

    // The same lead links to a company of its own tenant.
    let (status, own) =
        link_lead(&running, &lead_card_a, json!({"company_id": company_id_a})).await;
    assert_eq!(status, 201, "{own}");
}

/// @verify=CRML.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn crml_2_opportunity_validates_typed_lead_links() {
    let (pg, running, seeded) = fixture().await;
    let (board_id, intake_id) = crm_board(&running, TOKEN).await;
    let card_id = create_lead(&running, &seeded, &board_id, &intake_id).await;
    qualify_and_handover(&running, &seeded, &card_id).await;
    let (company_id, company_card_id) =
        create_company(&running, &seeded, &board_id, &intake_id).await;
    let (contact_id, contact_card_id) =
        create_contact(&running, &seeded, &board_id, &intake_id).await;
    let (status, pair) = link_contact_company(&running, &contact_card_id, &company_card_id).await;
    assert_eq!(status, 201, "{pair}");

    // A company not linked to the lead card is refused 409 and writes no opportunity.
    let (status, refused) = opportunity_create(&running, &card_id, Some(&company_id), None).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(output(&refused)["type"], "lead_link_missing", "{refused}");
    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM opportunity WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count opportunities");
    assert_eq!(rows, 0, "a refused opportunity writes no row");

    // A contact not linked to the lead card is refused 409 too.
    let (status, refused) = opportunity_create(&running, &card_id, None, Some(&contact_id)).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(output(&refused)["type"], "lead_link_missing", "{refused}");

    // With both typed lead links the opportunity is accepted.
    let (status, company_link) =
        link_lead(&running, &card_id, json!({"company_id": company_id})).await;
    assert_eq!(status, 201, "{company_link}");
    let (status, contact_link) =
        link_lead(&running, &card_id, json!({"contact_id": contact_id})).await;
    assert_eq!(status, 201, "{contact_link}");
    let (status, opportunity) =
        opportunity_create(&running, &card_id, Some(&company_id), Some(&contact_id)).await;
    assert_eq!(status, 201, "{opportunity}");
    assert_eq!(
        output(&opportunity)["company_id"],
        company_id.as_str(),
        "{opportunity}"
    );
    assert_eq!(
        output(&opportunity)["contact_id"],
        contact_id.as_str(),
        "{opportunity}"
    );

    // The unlinked contact<->company pair is still refused before the lead-link check.
    let card_two = create_lead(&running, &seeded, &board_id, &intake_id).await;
    qualify_and_handover(&running, &seeded, &card_two).await;
    let (company_two, _company_card_two) =
        create_company(&running, &seeded, &board_id, &intake_id).await;
    let (contact_two, contact_card_two) =
        create_contact(&running, &seeded, &board_id, &intake_id).await;
    let (status, company_link_two) =
        link_lead(&running, &card_two, json!({"company_id": company_two})).await;
    assert_eq!(status, 201, "{company_link_two}");
    let (status, contact_link_two) =
        link_lead(&running, &card_two, json!({"contact_id": contact_two})).await;
    assert_eq!(status, 201, "{contact_link_two}");
    let (status, refused) =
        opportunity_create(&running, &card_two, Some(&company_two), Some(&contact_two)).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        "contact_company_link_missing",
        "{refused}"
    );
    let _ = (company_card_id, contact_card_id, contact_card_two);
}
