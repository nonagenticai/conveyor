//! M3 — Sales capability: lead cards, tenant isolation, and governed sales procedure.
//!
//! @verify=M3-LEAD-CARD A lead card is created with linked contact/company cards, create/list/advance actions
//! @verify=M3-LEAD-TENANT A lead never crosses a tenant boundary (cross-tenant read returns not-found)
//! @verify=M3-UNKNOWN-LINK an unknown link on a lead card is refused with a typed not-found and leaves the lead's links unchanged
//! @verify=M3-SALES-PROCEDURE the published sales procedure runs a lead to its gate with per-step evidence
//! @verify=M3-SALES-GATE an ungated transition past the parked gate is refused with a typed code
//!
//! `cargo test -p conveyor-actions --test m3`.
// @verify=MAIN-RED.2 the M3 sales tests use the real card contracts

#[path = "support/mod.rs"]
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

/// A CRM project board with its `intake` and `active` lanes.
async fn crm_board(running: &support::Running) -> (String, String, String) {
    let (status, created) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({
                "title": format!("Sales pipeline {}", Uuid::now_v7().simple()),
                "project_type_code": "crm"
            }),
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
    let lists = output(&board)["lists"].as_array().expect("lists");
    let lane = |kind: &str| -> String {
        let row = lists
            .iter()
            .find(|row| row["list"]["kind"] == kind)
            .unwrap_or_else(|| panic!("no {kind} lane in {board}"));
        text(&row["list"], "id")
    };
    (board_id, lane("intake"), lane("active"))
}

/// Create one card as `dev:alice` and return its id.
async fn create_card(
    running: &support::Running,
    board_id: &str,
    list_id: &str,
    name: &str,
    card_type_code: &str,
) -> String {
    let (status, card) = running
        .invoke(
            "cards.create",
            TOKEN,
            json!({
                "board_id": board_id,
                "list_id": list_id,
                "name": name,
                "card_type_code": card_type_code,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{card}");
    text(output(&card), "id")
}

/// Execute one step attempt exactly as the worker's `process.step` arm does.
async fn execute_step(pg: &support::Pg, seeded: &support::Seeded, run: &str, position: i32) {
    conveyor_actions::process::step::execute_step(
        &pg.runtime,
        seeded.tenant,
        "conveyor",
        Uuid::parse_str(run).expect("run id"),
        position,
        1,
    )
    .await
    .unwrap_or_else(|failure| panic!("step {position} failed: {}", failure.message));
}

/// Publish the `crm_lead` processes, create a lead on a CRM board, and start `crm_lead.READY`.
async fn start_sales_run(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
) -> (String, String) {
    conveyor_store::process_seed::apply_type(&pg.runtime, seeded.tenant, "crm_lead")
        .await
        .expect("the crm_lead processes publish");
    let bound: Option<String> = sqlx::query_scalar(
        "SELECT ct.code FROM process p
           JOIN card_type ct ON ct.tenant_id = p.tenant_id AND ct.id = p.card_type_id
          WHERE p.tenant_id = $1 AND p.key = 'crm_lead.READY' AND p.status = 'published'",
    )
    .bind(seeded.tenant_id)
    .fetch_optional(&pg.super_pool)
    .await
    .expect("the published sales procedure");
    assert_eq!(
        bound.as_deref(),
        Some("crm_lead"),
        "the published sales procedure is bound to crm_lead"
    );

    let (board_id, intake_id, _active_id) = crm_board(running).await;
    let lead_id = create_card(running, &board_id, &intake_id, "Sales Lead", "crm_lead").await;
    let (status, run) = running
        .invoke(
            "process_runs.start",
            TOKEN,
            json!({
                "card_id": lead_id,
                "process_key": "crm_lead.READY",
                "inputs": {}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{run}");
    (lead_id, text(output(&run), "id"))
}

async fn run_status(
    pg: &support::Pg,
    seeded: &support::Seeded,
    run: &str,
) -> (String, Option<String>) {
    sqlx::query_as("SELECT status, error_class FROM run WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(Uuid::parse_str(run).expect("run id"))
        .fetch_one(&pg.super_pool)
        .await
        .expect("the run row")
}

/// `(status, action, input, output, error)` for the first attempt at `position`.
async fn step_row(
    pg: &support::Pg,
    seeded: &support::Seeded,
    run: &str,
    position: i32,
) -> (String, String, Value, Value, Option<String>) {
    sqlx::query_as(
        "SELECT status, action, input, output, error FROM run_step
          WHERE tenant_id = $1 AND run_id = $2 AND position = $3 AND attempt = 1",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(run).expect("run id"))
    .bind(position)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the run_step row")
}

/// `(id, status, required_decisions, gate, meta)` for the run's process approval.
async fn process_approval(
    pg: &support::Pg,
    seeded: &support::Seeded,
    run: &str,
) -> (Uuid, String, i32, String, Value) {
    sqlx::query_as(
        "SELECT id, status, required_decisions, gate, meta FROM approval
          WHERE tenant_id = $1 AND run_id = $2 AND kind = 'process'
          ORDER BY created_at DESC LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(run).expect("run id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("the process approval")
}

async fn invocations(pg: &support::Pg, seeded: &support::Seeded, action: &str) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM action_invocation WHERE tenant_id = $1 AND action = $2",
    )
    .bind(seeded.tenant_id)
    .bind(action)
    .fetch_one(&pg.super_pool)
    .await
    .expect("invocation count")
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

/// M3-UNKNOWN-LINK: an unknown link on a lead card is refused with a typed not-found error and
/// leaves the lead's existing links unchanged.
///
/// @verify=M3-UNKNOWN-LINK
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn m3_lead_unknown_link_refused() {
    let (_pg, running, _seeded) = fixture().await;
    let (board_id, intake_id, _active_id) = crm_board(&running).await;

    let contact_id = create_card(
        &running,
        &board_id,
        &intake_id,
        "Test Contact",
        "crm_contact",
    )
    .await;
    let company_id = create_card(
        &running,
        &board_id,
        &intake_id,
        "Test Company",
        "crm_company",
    )
    .await;
    let lead_id = create_card(&running, &board_id, &intake_id, "Test Lead", "crm_lead").await;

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

    // A link to a card id that does not exist is refused, typed, and writes no edge.
    let unknown_id = Uuid::now_v7().to_string();
    let (status, refused) = running
        .invoke(
            "trace_links.create",
            TOKEN,
            json!({
                "from_type": "card",
                "from_id": lead_id,
                "to_type": "card",
                "to_id": unknown_id,
                "kind": "traces",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        "not_found",
        "the unknown link is refused with a typed not-found error: {refused}"
    );

    // The lead keeps exactly its two existing links.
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
        "the refused link leaves the lead's existing links unchanged: {link_page}"
    );
    let mut to_ids: Vec<&str> = links
        .iter()
        .map(|link| link["to_id"].as_str().expect("to_id is a string"))
        .collect();
    to_ids.sort_unstable();
    let mut expected = vec![contact_id.as_str(), company_id.as_str()];
    expected.sort_unstable();
    assert_eq!(
        to_ids, expected,
        "the lead keeps its contact and company links: {link_page}"
    );
}

/// M3-SALES-PROCEDURE: the published sales procedure runs a lead to its gate with per-step
/// evidence and parks at the gate as `waiting_approval` with an open approval.
///
/// @verify=M3-SALES-PROCEDURE
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn m3_sales_procedure_runs_to_gate() {
    let (pg, running, seeded) = fixture().await;
    let (lead_id, run_id) = start_sales_run(&pg, &running, &seeded).await;

    // Step 1: computed evidence step.
    execute_step(&pg, &seeded, &run_id, 1).await;
    let (status, action, input, out, error) = step_row(&pg, &seeded, &run_id, 1).await;
    assert_eq!(status, "succeeded", "{error:?}");
    assert_eq!(action, "cards.comment");
    assert_eq!(
        input["id"],
        lead_id.as_str(),
        "the step names the lead: {input}"
    );
    assert!(
        out.get("id").is_some(),
        "the first pre-gate step records its action output: {out}"
    );
    assert_eq!(
        out["card_id"],
        lead_id.as_str(),
        "the action output is recorded for the lead: {out}"
    );
    let first_comment_id = out["id"].as_str().expect("comment id").to_owned();

    // Step 2: computed evidence step.
    execute_step(&pg, &seeded, &run_id, 2).await;
    let (status, action, _input, out, error) = step_row(&pg, &seeded, &run_id, 2).await;
    assert_eq!(status, "succeeded", "{error:?}");
    assert_eq!(action, "cards.comment");
    assert!(
        out.get("id").is_some(),
        "the second pre-gate step records its action output: {out}"
    );
    assert_ne!(
        out["id"].as_str(),
        Some(first_comment_id.as_str()),
        "each pre-gate step records its own evidence row: {out}"
    );

    // Step 3: the gate parks the run without claiming or invoking the step.
    execute_step(&pg, &seeded, &run_id, 3).await;
    let (gate_step, _, _, _, _) = step_row(&pg, &seeded, &run_id, 3).await;
    assert_eq!(
        gate_step, "queued",
        "the gated step is never claimed before its approval"
    );
    let (state, error_class) = run_status(&pg, &seeded, &run_id).await;
    assert_eq!(
        state, "waiting_approval",
        "the run parks at the gate: {error_class:?}"
    );
    let (_approval_id, approval_state, quorum, gate, meta) =
        process_approval(&pg, &seeded, &run_id).await;
    assert_eq!(approval_state, "pending", "the approval is open");
    assert_eq!(gate, "human_approval");
    assert_eq!(quorum, 1, "the shipped gate has one approver");
    assert_eq!(
        meta["position"].as_i64(),
        Some(3),
        "the open approval is on the gated step: {meta}"
    );

    // Step 4: the post-gate step has no evidence and cannot run while the run is parked.
    let (post_step, _, _, _, _) = step_row(&pg, &seeded, &run_id, 4).await;
    assert_eq!(post_step, "queued", "the post-gate step has not run");
    assert_eq!(invocations(&pg, &seeded, "cards.comment").await, 2);
    assert_eq!(invocations(&pg, &seeded, "cards.move").await, 0);

    // The gate is the only transition past step 3: a direct delivery of step 4 is a no-op.
    execute_step(&pg, &seeded, &run_id, 4).await;
    let (post_step, _, _, _, _) = step_row(&pg, &seeded, &run_id, 4).await;
    assert_eq!(
        post_step, "queued",
        "the gate is the only transition past the gated step"
    );
    assert_eq!(invocations(&pg, &seeded, "cards.move").await, 0);

    // A duplicate delivery of the gate job opens no second approval.
    execute_step(&pg, &seeded, &run_id, 3).await;
    let gates: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval
          WHERE tenant_id = $1 AND run_id = $2 AND kind = 'process'",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&run_id).expect("run id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("gate count");
    assert_eq!(gates, 1, "one open approval, not two");
}

/// M3-SALES-GATE: from the parked state, a session trying to move past the gated step is refused
/// with a typed code; the run stays parked, the approval stays pending, and no post-gate step
/// executes.
///
/// @verify=M3-SALES-GATE
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn m3_sales_ungated_transition_refused() {
    let (pg, running, seeded) = fixture().await;
    let (_lead_id, run_id) = start_sales_run(&pg, &running, &seeded).await;

    execute_step(&pg, &seeded, &run_id, 1).await;
    execute_step(&pg, &seeded, &run_id, 2).await;
    execute_step(&pg, &seeded, &run_id, 3).await;
    assert_eq!(
        run_status(&pg, &seeded, &run_id).await.0,
        "waiting_approval",
        "the run must be parked at the gate before the refusal"
    );

    // A session trying to move past the gate without an approved approval is refused, typed.
    let (status, refused) = running
        .invoke("runs.start", TOKEN, json!({"id": run_id}), None, None, None)
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        "conflict",
        "the ungated transition is refused with a typed code: {refused}"
    );

    // The run stays parked, the approval stays pending, and nothing after the gate runs.
    assert_eq!(
        run_status(&pg, &seeded, &run_id).await.0,
        "waiting_approval",
        "the run stays parked at the gate"
    );
    let (_approval_id, approval_state, _, gate, _meta) =
        process_approval(&pg, &seeded, &run_id).await;
    assert_eq!(approval_state, "pending", "the approval stays pending");
    assert_eq!(gate, "human_approval");
    let (gate_step, _, _, _, _) = step_row(&pg, &seeded, &run_id, 3).await;
    assert_eq!(gate_step, "queued");
    let (post_step, _, _, _, _) = step_row(&pg, &seeded, &run_id, 4).await;
    assert_eq!(post_step, "queued", "no post-gate step executes");
    assert_eq!(invocations(&pg, &seeded, "cards.comment").await, 2);
    assert_eq!(invocations(&pg, &seeded, "cards.move").await, 0);

    // Even a direct delivery of the post-gate step cannot move past the gate while parked.
    execute_step(&pg, &seeded, &run_id, 4).await;
    let (post_step, _, _, _, _) = step_row(&pg, &seeded, &run_id, 4).await;
    assert_eq!(post_step, "queued");
    assert_eq!(invocations(&pg, &seeded, "cards.move").await, 0);
}
