//! T13 P4 — a record names the actions its caller may invoke.
//!
//! `actions.available` answers for one record in the caller's tenant: the family's entries the
//! caller's scopes permit, minus the entries the record's own state refuses. The one existing
//! eligibility rule is the claim lease — the store refuses a claim while another principal's
//! lease is live, so the contract must not offer a control that would 409. An absent record is
//! a 404 and an unsupported kind is a 422: neither may read as "nothing may be done here".

#[path = "support/mod.rs"]
mod support;

use conveyor_actions::{ActionError, InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use serde_json::{Value, json};
use uuid::Uuid;

fn request(actor: Uuid, role: Role, action: &str, input: Value) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: actor,
        actor_kind: "user".to_owned(),
        role,
        policy: Default::default(),
        authority: conveyor_actions::Authority::Internal,
        request_id: Some("rid-actions-available".to_owned()),
        trace_id: Some("trace-actions-available".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    }
}

async fn call(
    pg: &support::Pg,
    seeded: &support::Seeded,
    actor: Uuid,
    role: Role,
    action: &str,
    input: Value,
) -> Result<Value, ActionError> {
    invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(actor, role, action, input),
    )
    .await
    .map(|outcome| outcome.body["output"].clone())
}

/// A tenant with one created card: project → template board → active lane → card.
async fn fixture() -> (support::Pg, support::Seeded, String) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");

    let project = call(
        &pg,
        &seeded,
        seeded.user_id,
        Role::Admin,
        "projects.create",
        json!({"title": "Available actions", "project_type_code": "delivery"}),
    )
    .await
    .expect("create the project");
    let project_id = project["id"].as_str().expect("project id").to_owned();

    let view = call(
        &pg,
        &seeded,
        seeded.user_id,
        Role::Admin,
        "projects.get",
        json!({"id": project_id}),
    )
    .await
    .expect("read the project");
    let board_id = view["boards"][0]["id"]
        .as_str()
        .expect("the template board")
        .to_owned();

    let board = call(
        &pg,
        &seeded,
        seeded.user_id,
        Role::Admin,
        "boards.get",
        json!({"id": board_id}),
    )
    .await
    .expect("read the board");
    let list_id = board["lists"]
        .as_array()
        .expect("the board's lanes")
        .iter()
        .find(|row| row["list"]["kind"] == json!("active"))
        .expect("an active lane")["list"]["id"]
        .as_str()
        .expect("lane id")
        .to_owned();

    let card = call(
        &pg,
        &seeded,
        seeded.user_id,
        Role::Admin,
        "cards.create",
        json!({
            "board_id": board_id,
            "list_id": list_id,
            "name": "Available",
            "card_type_code": "feature",
        }),
    )
    .await
    .expect("create the card");
    let card_id = card["id"].as_str().expect("card id").to_owned();
    (pg, seeded, card_id)
}

fn names(out: &Value) -> Vec<String> {
    out["actions"]
        .as_array()
        .expect("the available actions")
        .iter()
        .map(|action| action["name"].as_str().expect("an action name").to_owned())
        .collect()
}

/// action-contract.6 — available actions follow scope and record state.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn available_actions_follow_scope() {
    let (pg, seeded, card_id) = fixture().await;
    let reviewer = support::reviewer_id(&pg).await;
    let card = Uuid::parse_str(&card_id).expect("card uuid");
    let input = json!({"kind": "card", "id": card_id});

    // A live lease held by another principal: the caller may edit, but a claim would 409.
    // The card table is RLS-scoped, so the fixture writes inside a scoped transaction, as the
    // other suites do.
    let mut tx = conveyor_store::scope::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scope the lease");
    let leased = sqlx::query(
        "UPDATE card
            SET assignee_id = $3, lease_expires_at = now() + interval '1 hour',
                lease_token = uuidv7()
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(card)
    .bind(seeded.user_id)
    .execute(&mut *tx)
    .await
    .expect("lease the card to alice");
    assert_eq!(leased.rows_affected(), 1, "the lease must name the card");
    tx.commit().await.expect("commit the lease");

    let out = call(
        &pg,
        &seeded,
        reviewer,
        Role::Admin,
        "actions.available",
        input.clone(),
    )
    .await
    .expect("available for the reviewer");
    let available = names(&out);
    assert!(
        available.contains(&"cards.update".to_owned()),
        "an editable card offers the edit: {available:?}"
    );
    assert!(
        !available.contains(&"cards.claim".to_owned()),
        "another principal's live lease is not claimable: {available:?}"
    );
    let update = out["actions"]
        .as_array()
        .expect("actions")
        .iter()
        .find(|action| action["name"] == json!("cards.update"))
        .expect("the edit entry");
    assert_eq!(update["effect"], json!("write"), "{update}");
    assert_eq!(update["confirm"], json!("none"), "{update}");

    // A read-only principal sees only read actions.
    let out = call(
        &pg,
        &seeded,
        seeded.user_id,
        Role::Viewer,
        "actions.available",
        input.clone(),
    )
    .await
    .expect("available for the viewer");
    let visible = out["actions"].as_array().expect("actions");
    assert!(!visible.is_empty(), "a viewer reads the card's reads");
    for action in visible {
        assert_eq!(action["effect"], json!("read"), "{action}");
    }
    let read_only = names(&out);
    assert!(read_only.contains(&"cards.get".to_owned()), "{read_only:?}");
    assert!(
        !read_only.contains(&"cards.update".to_owned()),
        "{read_only:?}"
    );

    // An absent record answers 404.
    let error = call(
        &pg,
        &seeded,
        reviewer,
        Role::Admin,
        "actions.available",
        json!({"kind": "card", "id": Uuid::new_v4()}),
    )
    .await
    .expect_err("an absent card is not an empty success");
    assert_eq!(error.status, 404, "{}", error.detail);

    // A kind without a resolver is a 422, never an empty list.
    let error = call(
        &pg,
        &seeded,
        reviewer,
        Role::Admin,
        "actions.available",
        json!({"kind": "board", "id": card_id}),
    )
    .await
    .expect_err("an unsupported kind is refused");
    assert_eq!(error.status, 422, "{}", error.detail);
}
