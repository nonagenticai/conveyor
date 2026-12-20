//! @verify=R04.1 @verify=R04.2 — beat slice ids resolve through the documents store before any
//! writer starts, and a resolved map reaches the writers unchanged.
//!
//! `blog.framings_plan` used to stop at a key-presence check: a beat slice id that named no
//! stored document still produced a plan and reached writer A as an empty prompt. The action now
//! resolves every id in the tenant before it returns a plan.

#[path = "support/mod.rs"]
mod support;

use conveyor_actions::{invoke, registry};
use serde_json::{Value, json};
use uuid::Uuid;

fn request(action: &str, user_id: Uuid, input: Value) -> conveyor_actions::InvokeRequest {
    conveyor_actions::InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: user_id,
        actor_kind: "user".to_owned(),
        role: conveyor_auth::Role::Admin,
        policy: Default::default(),
        authority: conveyor_actions::Authority::Role,
        request_id: Some(format!("rid-{}", action.replace('.', "-"))),
        trace_id: Some("trace-r04".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None,
    }
}

fn plan_input(beat_slices: Value) -> Value {
    json!({
        "commission": {
            "series": "origins",
            "audience": "engineers",
            "word_target": 1200,
        },
        "outline": "The approved outline.",
        "beat_slices": beat_slices,
    })
}

/// Store one slice document in the tenant, as `blog.dossier_slice` does.
async fn store_slice(pg: &support::Pg, seeded: &support::Seeded, text: &str) -> Uuid {
    let id = Uuid::now_v7();
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scope the slice insert");
    conveyor_store::document::create_document_tx(
        &mut tx,
        seeded.tenant,
        &conveyor_store::document::NewDocument {
            id,
            project_id: None,
            card_id: None,
            parent_document_id: None,
            kind: "export".to_owned(),
            title: format!("slice {id}"),
            status: "active".to_owned(),
            object_key: None,
            content_hash: Some(conveyor_blog::sha256_hex(text.as_bytes())),
            body: Some(text.to_owned()),
            external_ref: None,
            meta: json!({"content_type": "text/plain", "format": "blog-dossier-slice"}),
            publishable: false,
            category: None,
            unit: None,
            created_by: Some(seeded.user_id),
            updated_by: Some(seeded.user_id),
        },
    )
    .await
    .expect("create the slice document");
    tx.commit().await.expect("commit the slice document");
    id
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn unresolved_slice_blocks_writers() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    // Three beats resolve; `claim` names an id that is not a stored document.
    let claim = Uuid::now_v7();
    let beat_slices = json!({
        "claim": claim.to_string(),
        "transfer": store_slice(&pg, &seeded, "transfer slice").await.to_string(),
        "mechanism": store_slice(&pg, &seeded, "mechanism slice").await.to_string(),
        "frontier": store_slice(&pg, &seeded, "frontier slice").await.to_string(),
    });
    let input = plan_input(beat_slices);

    // The pure presence check passes this map: resolution is the action's job, not the map's.
    let pure: conveyor_workflow::blog::FramingsPlanIn =
        serde_json::from_value(input.clone()).expect("the plan input deserialises");
    assert!(
        conveyor_workflow::blog::framings_plan(&pure).is_plan(),
        "the key-presence check alone would produce a plan"
    );

    let refused = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request("blog.framings_plan", seeded.user_id, input),
    )
    .await
    .expect_err("an unresolved slice id blocks the plan before any writer starts");

    assert_eq!(refused.status, 422, "{refused:?}");
    assert!(
        refused
            .errors
            .iter()
            .any(|error| error.field == "claim" && error.code == "slice_unresolved"),
        "the refusal names the beat and the code: {refused:?}"
    );
    assert!(
        refused
            .errors
            .iter()
            .any(|error| error.detail.contains(&claim.to_string())),
        "the refusal names the unresolved id: {refused:?}"
    );

    // A refusal returns no `plan`; the writer prompts substitute only
    // `steps.1.output.plan.beat_slices`, and `framings.ok` gates `core.a` on `kind == "plan"`, so
    // the writers receive no slice input and none starts.
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn resolved_slice_reaches_writer() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let mut beat_slices = serde_json::Map::new();
    let mut expected = Vec::new();
    for beat in [
        "claim",
        "classical",
        "transfer",
        "mechanism",
        "evidence",
        "frontier",
        "action",
    ] {
        let id = store_slice(&pg, &seeded, &format!("{beat} slice")).await;
        beat_slices.insert(beat.to_owned(), json!(id.to_string()));
        expected.push((beat.to_owned(), id.to_string()));
    }

    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "blog.framings_plan",
            seeded.user_id,
            plan_input(Value::Object(beat_slices)),
        ),
    )
    .await
    .expect("stored slice ids resolve");

    assert!(
        (200..300).contains(&outcome.status),
        "the plan succeeds: {}",
        outcome.body
    );
    assert_eq!(
        outcome.body["output"]["kind"],
        json!("plan"),
        "{}",
        outcome.body
    );
    let carried = outcome.body["output"]["plan"]["beat_slices"]
        .as_object()
        .expect("the plan carries the beat map");
    for (beat, id) in expected {
        assert_eq!(
            carried.get(&beat),
            Some(&json!(id)),
            "beat {beat} carries its resolved id unchanged"
        );
    }
}
