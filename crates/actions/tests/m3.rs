//! M3 — Sales capability: lead cards, tenant isolation, and governed sales procedure.
//!
//! @verify=M3-LEAD-CARD A lead card is created with linked contact/company cards, create/list/advance actions
//! @verify=M3-LEAD-TENANT A lead never crosses a tenant boundary (cross-tenant read returns not-found)
//!
//! `cargo test -p conveyor-actions --test m3`.
// @verify=MAIN-RED.2 the M3 sales tests use the real card contracts

mod support;

use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

async fn fixture() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::seed_catalogue(&pg.owner, Some("dev-a"))
        .await
        .expect("the catalogue seed");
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

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

/// M3-LEAD-CARD: A lead card is created with linked contact/company cards.
///
/// Proves that:
/// - A `crm_lead` card can be created
/// - It can link to `crm_contact` and `crm_company` cards
/// - The create/list/advance actions work
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn m3_lead_card_create_and_link() {
    let (_pg, running, _seeded) = fixture().await;

    // Create a project board for sales
    let (status, created) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({"title": format!("Sales test {}", Uuid::now_v7().simple()), "project_type_code": "delivery"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project_id = text(output(&created), "id");

    // Get the board
    let (status, view) = running
        .invoke(
            "projects.get",
            TOKEN,
            json!({"id": project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    let board_id = text(&output(&view)["boards"][0], "id");

    // Get the active lane
    let (status, board) = running
        .invoke(
            "boards.get",
            TOKEN,
            json!({"id": board_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{board}");
    let lane = output(&board)["lists"]
        .as_array()
        .expect("lists")
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .unwrap_or_else(|| panic!("no active lane in {board}"));
    let list_id = text(&lane["list"], "id");

    // Create a contact card
    let (status, contact) = running
        .invoke(
            "cards.create",
            TOKEN,
            json!({
                "board_id": board_id,
                "list_id": list_id,
                "name": "Test Contact",
                "card_type_code": "crm_contact"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{contact}");
    let contact_id = text(output(&contact), "id");

    // Create a company card
    let (status, company) = running
        .invoke(
            "cards.create",
            TOKEN,
            json!({
                "board_id": board_id,
                "list_id": list_id,
                "name": "Test Company",
                "card_type_code": "crm_company"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{company}");
    let company_id = text(output(&company), "id");

    // Create a lead card with links to contact and company
    let (status, lead) = running
        .invoke(
            "cards.create",
            TOKEN,
            json!({
                "board_id": board_id,
                "list_id": list_id,
                "name": "Test Lead",
                "card_type_code": "crm_lead"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{lead}");
    let lead_id = text(output(&lead), "id");

    // Links are trace edges, not a member of `cards.create` (the contract has no `links`).
    for target_id in [&contact_id, &company_id] {
        let (status, link) = running
            .invoke(
                "trace_links.create",
                TOKEN,
                json!({
                    "from_type": "card",
                    "from_id": lead_id,
                    "to_type": "card",
                    "to_id": target_id,
                    "kind": "traces",
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "{link}");
    }

    // List the lead: `cards.list` answers a Page, so the rows are under `items`.
    let (status, listed) = running
        .invoke(
            "cards.list",
            TOKEN,
            json!({"board_id": board_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{listed}");

    let lead_row = output(&listed)["items"]
        .as_array()
        .expect("items")
        .iter()
        .find(|c| c["id"] == lead_id)
        .expect("lead not found in list");
    assert_eq!(lead_row["name"], "Test Lead", "{listed}");

    // The two trace edges are readable from the lead.
    let (status, link_page) = running
        .invoke(
            "trace_links.list",
            TOKEN,
            json!({"from_type": "card", "from_id": lead_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{link_page}");
    let links = output(&link_page)["items"].as_array().expect("items");
    assert_eq!(
        links.len(),
        2,
        "the lead carries both trace edges: {link_page}"
    );

    // Advance the lead card: an edit needs its precondition (`_version`).
    let (status, advanced) = running
        .invoke(
            "cards.move",
            TOKEN,
            json!({
                "id": lead_id,
                "list_id": list_id,
                "_version": 1
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{advanced}");
}

/// M3-LEAD-TENANT: A lead never crosses a tenant boundary.
///
/// Proves that reading another tenant's lead returns not-found.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn m3_lead_tenant_isolation() {
    let (_pg, running, _seeded_a, _seeded_b) = two_tenants().await;

    // Tenant A creates a lead
    let (status, project_a) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({"title": "Tenant A Project", "project_type_code": "delivery"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{project_a}");
    let project_a_id = text(output(&project_a), "id");

    let (status, view_a) = running
        .invoke(
            "projects.get",
            "dev:alice",
            json!({"id": project_a_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view_a}");
    let board_a_id = text(&output(&view_a)["boards"][0], "id");

    let (status, board_a) = running
        .invoke(
            "boards.get",
            "dev:alice",
            json!({"id": board_a_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{board_a}");
    let lane_a = output(&board_a)["lists"]
        .as_array()
        .expect("lists")
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .unwrap();
    let list_a_id = text(&lane_a["list"], "id");

    let (status, lead) = running
        .invoke(
            "cards.create",
            "dev:alice",
            json!({
                "board_id": board_a_id,
                "list_id": list_a_id,
                "name": "Tenant A Lead",
                "card_type_code": "crm_lead"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{lead}");
    let lead_id = text(output(&lead), "id");

    // Tenant B tries to read tenant A's lead — should get not-found
    let (status, _) = running
        .invoke(
            "cards.get",
            "dev:bob",
            json!({"id": lead_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "cross-tenant read should return 404");
}

/// A run is created against a lead card.
///
/// This does NOT prove the M3-SALES-RUN scenario ("a lead runs the sales procedure end-to-end
/// with evidence at each gate"): no procedure engine or gate evidence is exercised. The
/// scenario's `@verify` tag was removed until that surface is implemented; the test states
/// only what it proves.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn m3_sales_procedure_run() {
    let (_pg, running, _seeded) = fixture().await;

    // Create a project and lead card
    let (status, project) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({"title": format!("Sales Procedure {}", Uuid::now_v7().simple()), "project_type_code": "delivery"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{project}");
    let project_id = text(output(&project), "id");

    let (status, view) = running
        .invoke(
            "projects.get",
            TOKEN,
            json!({"id": project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    let board_id = text(&output(&view)["boards"][0], "id");

    let (status, board) = running
        .invoke(
            "boards.get",
            TOKEN,
            json!({"id": board_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{board}");
    let lane = output(&board)["lists"]
        .as_array()
        .expect("lists")
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .unwrap();
    let list_id = text(&lane["list"], "id");

    let (status, lead) = running
        .invoke(
            "cards.create",
            TOKEN,
            json!({
                "board_id": board_id,
                "list_id": list_id,
                "name": "Sales Lead",
                "card_type_code": "crm_lead"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{lead}");
    let lead_id = text(output(&lead), "id");

    // A run is created against the lead card. `RunCreateIn` carries no procedure selector:
    // the procedure is the binding the card is assigned to, so the assertion is the run it
    // records against this card.
    let (status, run) = running
        .invoke(
            "runs.create",
            TOKEN,
            json!({ "card_id": lead_id }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{run}");
    assert_eq!(
        output(&run)["card_id"],
        lead_id.as_str(),
        "the run records the lead it executes: {run}"
    );
}

/// An edit without its precondition is refused with a typed code.
///
/// This does NOT prove the M3-SALES-REFUSAL scenario (an ungated SALES transition refused with
/// a typed code): it exercises the generic §3 precondition, not a sales gate. The scenario's
/// `@verify` tag was removed until the gate exists; the test states only what it proves.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn m3_sales_gate_refusal() {
    let (_pg, running, _seeded) = fixture().await;

    let (status, created) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({"title": format!("Sales Refusal {}", Uuid::now_v7().simple()), "project_type_code": "delivery"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project_id = text(output(&created), "id");

    let (status, view) = running
        .invoke(
            "projects.get",
            TOKEN,
            json!({"id": project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    let board_id = text(&output(&view)["boards"][0], "id");

    let (status, board) = running
        .invoke(
            "boards.get",
            TOKEN,
            json!({"id": board_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{board}");
    let lane = output(&board)["lists"]
        .as_array()
        .expect("lists")
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .unwrap_or_else(|| panic!("no active lane in {board}"));
    let list_id = text(&lane["list"], "id");

    let (status, lead) = running
        .invoke(
            "cards.create",
            TOKEN,
            json!({
                "board_id": board_id,
                "list_id": list_id,
                "name": "Refusal Lead",
                "card_type_code": "crm_lead"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{lead}");
    let lead_id = text(output(&lead), "id");

    // An edit without its precondition is an ungated transition: refused, typed, with the
    // current representation so the caller can retry against the right version (CONTRACT §3).
    let (status, refused) = running
        .invoke(
            "cards.move",
            TOKEN,
            json!({ "id": lead_id, "list_id": list_id }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 412, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        "precondition-failed",
        "the refusal carries its typed code: {refused}"
    );
    assert!(
        output(&refused)["current"].is_object(),
        "the refusal carries the current representation: {refused}"
    );
}
