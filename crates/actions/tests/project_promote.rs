//! #2654 P3 — project birth through `project_requests.promote` carries the same start card and
//! start state `projects.create` records.
//!
//! The harness is `support::Pg::fresh()` plus the real HTTP router, the same shape `board.rs`
//! uses. The request is prepared through the store (created and approved), and the promotion
//! runs through the action surface against real Postgres.

#[path = "support/mod.rs"]
mod support;

use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

/// Seed the catalogue exactly as `migrate --dev-seed` does, then start the server.
async fn fixture() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
}

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

/// @verify=UF3.1 — an approved project request promoted by `project_requests.promote` carries
/// its active start card and the same pending start state `projects.create` records.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn promoted_project_carries_start_card() {
    let (pg, running, seeded) = fixture().await;
    let request_id: Uuid = {
        let mut tx = begin_scoped(&pg.owner, seeded.tenant)
            .await
            .expect("scoped transaction");
        let mut intake = conveyor_store::project_request::NewProjectRequest::new(
            format!("UF31-{}", Uuid::now_v7().simple()),
            "control-plane",
        );
        intake.payload = json!({"title": "Promoted start"});
        intake.objective = Some("Promote the start request".to_owned());
        intake.size_estimate = Some("s".to_owned());
        intake.complexity = Some("low".to_owned());
        intake.autonomy = Some("approval".to_owned());
        intake.outputs = json!(["Output one"]);
        intake.stage = "proposed".to_owned();
        let request = conveyor_store::project_request::create_project_request_tx(
            &mut tx,
            seeded.tenant,
            &intake,
        )
        .await
        .expect("create the project request");
        conveyor_store::project_request::approve_project_request_tx(
            &mut tx,
            seeded.tenant,
            request.id,
        )
        .await
        .expect("approve the project request");
        tx.commit().await.expect("commit the approved request");
        request.id
    };

    let (status, promoted) = running
        .invoke(
            "project_requests.promote",
            "dev:alice",
            json!({
                "id": request_id,
                "title": "Promoted start",
                "key": format!("UF31-{}", Uuid::now_v7().simple()),
                "project_type_code": "delivery",
                "board_template_code": "standard",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{promoted}");
    let project_id = output(&promoted)["project_id"]
        .as_str()
        .expect("the promoted project id")
        .to_owned();
    let project_uuid = Uuid::parse_str(&project_id).expect("project uuid");

    let (status, view) = running
        .invoke(
            "projects.get",
            "dev:alice",
            json!({"id": &project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    let project = &output(&view)["project"];
    assert_eq!(
        project["meta"]["start_state"], "pending",
        "the promoted project records the same pending start as projects.create: {project}"
    );
    assert_eq!(
        project["meta"]["start_reason"], "start_process_missing",
        "the pending start names its reason: {project}"
    );
    let card_id = project["meta"]["start_card_id"]
        .as_str()
        .expect("the promoted project records its start card");

    let (card_type, live, lane_kind): (String, bool, String) = sqlx::query_as(
        "SELECT t.code, c.archived_at IS NULL, l.kind
           FROM card c
           JOIN card_type t ON t.tenant_id = c.tenant_id AND t.id = c.card_type_id
           JOIN list l ON l.tenant_id = c.tenant_id AND l.id = c.list_id
           JOIN board b ON b.tenant_id = c.tenant_id AND b.id = c.board_id
          WHERE c.tenant_id = $1 AND c.id = $2 AND b.project_id = $3",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(card_id).expect("start card uuid"))
    .bind(project_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the promoted project's start card");
    assert_eq!(
        card_type, "project_start_request_analysis",
        "the start card has the start card type"
    );
    assert!(live, "the start card is active (not archived)");
    assert_eq!(
        lane_kind, "intake",
        "the start card sits in the board's intake lane"
    );
    running.shutdown().await;
}
