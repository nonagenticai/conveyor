//! A2 — the governed bulk backfill of work-package cards (`wbs.cards_backfill`).
//!
//! A `work_package` WBS node owes the card that executes it (SPEC_V2 §5.1, v1-p5-5; 0097's
//! `wbs_node_work_package_card_required`). The backfill creates a card for every card-less
//! work-package node of a project and records the card id on the node, so the plan can reach
//! the work and `projects.baseline`'s `card_id` prerequisite can be met.
//!
//! `cargo test -p conveyor-actions --test integration wp_cards_backfill::`

use crate::support;

use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

async fn fixture() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
}

async fn create_project(running: &support::Running, title: &str) -> String {
    let (status, body) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({"title": title, "project_type_code": "delivery"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

async fn create_wbs(running: &support::Running, project: &str, kind: &str, title: &str) -> String {
    let (status, body) = running
        .invoke(
            "wbs.create",
            TOKEN,
            json!({"project_id": project, "kind": kind, "title": title}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

async fn backfill(running: &support::Running, input: Value) -> (u16, Value) {
    running
        .invoke("wbs.cards_backfill", TOKEN, input, None, None, None)
        .await
}

/// A legacy `work_package` node with no card: the historical shape the 0097 CHECK refuses to
/// new writes. The constraint is dropped for the insert and restored afterwards, so the rest of
/// the test still runs under the real invariant.
async fn seed_cardless_work_package(
    pg: &support::Pg,
    seeded: &support::Seeded,
    project: &str,
    title: &str,
) -> String {
    sqlx::query("ALTER TABLE wbs_node DROP CONSTRAINT wbs_node_work_package_card_required")
        .execute(&pg.super_pool)
        .await
        .expect("drop the work-package card constraint");
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO wbs_node (tenant_id, project_id, kind, title, card_id)
         VALUES ($1, $2, 'work_package', $3, NULL) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(project).expect("project uuid"))
    .bind(title)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the card-less work package");
    sqlx::query(
        "ALTER TABLE wbs_node ADD CONSTRAINT wbs_node_work_package_card_required
            CHECK (kind <> 'work_package' OR card_id IS NOT NULL) NOT VALID",
    )
    .execute(&pg.super_pool)
    .await
    .expect("restore the work-package card constraint");
    id.to_string()
}

async fn wbs_card_id(running: &support::Running, project: &str, node_id: &str) -> Option<String> {
    let (status, body) = running
        .invoke(
            "wbs.list",
            TOKEN,
            json!({"project_id": project}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let items = output(&body)["items"].as_array().expect("items");
    items
        .iter()
        .find(|item| item["id"] == json!(node_id))
        .unwrap_or_else(|| panic!("node {node_id} is not in wbs.list: {body}"))["card_id"]
        .as_str()
        .map(str::to_owned)
}

async fn card_count(pg: &support::Pg, seeded: &support::Seeded) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM card WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count cards")
}

async fn intake_lane_id(running: &support::Running, project: &str) -> String {
    let (status, view) = running
        .invoke(
            "projects.get",
            TOKEN,
            json!({"id": project}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    let board = text(&output(&view)["boards"][0], "id");
    let (status, board_view) = running
        .invoke("boards.get", TOKEN, json!({"id": board}), None, None, None)
        .await;
    assert_eq!(status, 200, "{board_view}");
    text(&output(&board_view)["lists"][0]["list"], "id")
}

#[tokio::test]
async fn backfill_creates_a_card_for_every_cardless_work_package_and_records_it() {
    let (pg, running, seeded) = fixture().await;
    let project = create_project(&running, "Backfill project").await;
    let first = seed_cardless_work_package(&pg, &seeded, &project, "First work package").await;
    let second = seed_cardless_work_package(&pg, &seeded, &project, "Second work package").await;
    let before = card_count(&pg, &seeded).await;

    let (status, body) = backfill(&running, json!({"project_id": project})).await;
    assert_eq!(status, 200, "{body}");
    let out = output(&body);
    assert_eq!(out["dry_run"], false, "{out}");
    assert_eq!(out["created"], 2, "{out}");
    assert_eq!(out["skipped"], 0, "{out}");
    let nodes = out["nodes"].as_array().expect("nodes");
    assert_eq!(nodes.len(), 2, "{out}");

    for (node_id, title) in [
        (&first, "First work package"),
        (&second, "Second work package"),
    ] {
        let row = nodes
            .iter()
            .find(|row| row["node_id"] == json!(node_id))
            .unwrap_or_else(|| panic!("node {node_id} is not in the result: {out}"));
        assert_eq!(row["status"], "created", "{row}");
        assert_eq!(row["title"], title, "{row}");
        let card_id = text(row, "card_id");
        assert_eq!(
            wbs_card_id(&running, &project, node_id).await.as_deref(),
            Some(card_id.as_str()),
            "the node records the card that executes it"
        );
    }
    assert_eq!(
        card_count(&pg, &seeded).await,
        before + 2,
        "two cards were created"
    );

    // Each card carries the node in its meta and sits in the project's intake lane.
    let intake = intake_lane_id(&running, &project).await;
    for (node_id, title) in [
        (&first, "First work package"),
        (&second, "Second work package"),
    ] {
        let card_id = wbs_card_id(&running, &project, node_id)
            .await
            .expect("the node now carries a card");
        let (status, card) = running
            .invoke("cards.get", TOKEN, json!({"id": card_id}), None, None, None)
            .await;
        assert_eq!(status, 200, "{card}");
        let card = &output(&card)["card"];
        assert_eq!(card["name"], title, "{card}");
        assert_eq!(card["list_id"], intake.as_str(), "{card}");
        assert_eq!(card["meta"]["wbs_node_id"], node_id.as_str(), "{card}");
    }
}

#[tokio::test]
async fn a_second_run_skips_every_carded_node_and_creates_nothing() {
    let (pg, running, seeded) = fixture().await;
    let project = create_project(&running, "Idempotent backfill").await;
    let node = seed_cardless_work_package(&pg, &seeded, &project, "Once carded").await;

    let (status, first) = backfill(&running, json!({"project_id": project})).await;
    assert_eq!(status, 200, "{first}");
    assert_eq!(output(&first)["created"], 1, "{first}");
    let card_id = wbs_card_id(&running, &project, &node)
        .await
        .expect("the first run links the node");
    let after_first = card_count(&pg, &seeded).await;

    let (status, second) = backfill(&running, json!({"project_id": project})).await;
    assert_eq!(status, 200, "{second}");
    let out = output(&second);
    assert_eq!(out["created"], 0, "{out}");
    assert_eq!(out["skipped"], 1, "{out}");
    let row = &out["nodes"][0];
    assert_eq!(row["node_id"], node.as_str(), "{out}");
    assert_eq!(row["status"], "already_carded", "{out}");
    assert_eq!(row["card_id"], card_id.as_str(), "{out}");
    assert_eq!(
        card_count(&pg, &seeded).await,
        after_first,
        "a re-run creates no card"
    );
}

#[tokio::test]
async fn backfill_leaves_non_work_package_nodes_alone() {
    let (pg, running, seeded) = fixture().await;
    let project = create_project(&running, "Mixed plan").await;
    let deliverable = create_wbs(&running, &project, "deliverable", "A deliverable").await;
    let milestone = create_wbs(&running, &project, "milestone", "A milestone").await;
    let phase = create_wbs(&running, &project, "phase", "A phase").await;
    let work_package =
        seed_cardless_work_package(&pg, &seeded, &project, "The only work package").await;

    let (status, body) = backfill(&running, json!({"project_id": project})).await;
    assert_eq!(status, 200, "{body}");
    let out = output(&body);
    assert_eq!(out["created"], 1, "{out}");
    assert_eq!(out["skipped"], 0, "{out}");
    let nodes = out["nodes"].as_array().expect("nodes");
    assert_eq!(nodes.len(), 1, "only work packages are examined: {out}");
    assert_eq!(nodes[0]["node_id"], work_package.as_str(), "{out}");
    for node in [&deliverable, &milestone, &phase] {
        assert_eq!(
            wbs_card_id(&running, &project, node).await,
            None,
            "a non-work-package node carries no card"
        );
    }
}

#[tokio::test]
async fn a_dry_run_reports_the_plan_and_writes_nothing() {
    let (pg, running, seeded) = fixture().await;
    let project = create_project(&running, "Dry-run backfill").await;
    let node = seed_cardless_work_package(&pg, &seeded, &project, "Planned work package").await;
    let before = card_count(&pg, &seeded).await;

    let (status, body) = backfill(&running, json!({"project_id": project, "dry_run": true})).await;
    assert_eq!(status, 200, "{body}");
    let out = output(&body);
    assert_eq!(out["dry_run"], true, "{out}");
    assert_eq!(out["created"], 0, "{out}");
    assert_eq!(out["skipped"], 0, "{out}");
    assert_eq!(out["nodes"][0]["node_id"], node.as_str(), "{out}");
    assert_eq!(out["nodes"][0]["status"], "would_create", "{out}");
    assert_eq!(out["nodes"][0]["card_id"], Value::Null, "{out}");
    assert_eq!(
        card_count(&pg, &seeded).await,
        before,
        "a dry run creates no card"
    );
    assert_eq!(
        wbs_card_id(&running, &project, &node).await,
        None,
        "a dry run links no node"
    );

    // The real run then creates exactly the one card the dry run planned.
    let (status, body) = backfill(&running, json!({"project_id": project})).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["created"], 1, "{body}");
}

#[tokio::test]
async fn an_unknown_project_is_refused_and_creates_nothing() {
    let (pg, running, seeded) = fixture().await;
    let before = card_count(&pg, &seeded).await;

    let (status, body) = backfill(&running, json!({"project_id": Uuid::now_v7()})).await;
    assert_eq!(status, 404, "{body}");
    assert_eq!(body["type"], "not_found", "{body}");

    let (status, body) = backfill(&running, json!({"project_key": "NO-SUCH-PROJECT"})).await;
    assert_eq!(status, 404, "{body}");
    assert_eq!(body["type"], "not_found", "{body}");

    assert_eq!(
        card_count(&pg, &seeded).await,
        before,
        "a refused backfill creates no card"
    );
}

#[tokio::test]
async fn a_named_card_type_is_honoured_and_an_unknown_one_is_refused() {
    let (pg, running, seeded) = fixture().await;
    let project = create_project(&running, "Card type backfill").await;
    let _node = seed_cardless_work_package(&pg, &seeded, &project, "Typed work package").await;

    let (status, body) = backfill(
        &running,
        json!({"project_id": project, "card_type_code": "no-such-type"}),
    )
    .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["errors"][0]["field"], "card_type_code", "{body}");
    assert_eq!(body["errors"][0]["code"], "invalid_value", "{body}");

    let (status, body) = backfill(
        &running,
        json!({"project_id": project, "card_type_code": "feature"}),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["created"], 1, "{body}");
}
