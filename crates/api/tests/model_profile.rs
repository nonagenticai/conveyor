//! S08 Part B §7 (e) and the parts of (a)/(b)/(g) that only the served surface can prove:
//! profile rejection at the door, publish → compare, view generation, the four read-only
//! architecture tools, and cross-tenant invisibility.
//!
//! Every call is HTTP against the served router as a dev principal; every assertion about
//! what was written reads the database on the **superuser** pool, because RLS would hide the
//! very row a refused write might have created (CONTRACT §2).
// @verify=MAIN-RED.4 the served-spec lock matches the built document

use crate::support;

use serde_json::{Value, json};

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn id_of(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

fn if_match(value: &Value) -> String {
    format!("\"{}\"", value["version"])
}

/// Every outbox row the tenant wrote, as its `type`, read on the **superuser** pool.
///
/// RLS would hide nothing here (the rows are the caller's own), but the superuser is what the
/// rest of this file uses for write-proof, and a missing event is the failure being hunted.
async fn events(pg: &support::Pg, tenant: uuid::Uuid, event_type: &str) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM event WHERE tenant_id = $1 AND type = $2")
        .bind(tenant)
        .bind(event_type)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count the outbox")
}

#[tokio::test]
async fn an_out_of_profile_element_kind_is_refused_at_the_door() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "models.create",
            "dev:alice",
            json!({"title": "T", "language": "archimate", "language_version": "3.2"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "models.create: {body}");
    let model = output(&body);
    let model_id = id_of(model, "id");

    // `widget` is not one of the 61 ArchiMate 3.2 registry concepts in
    // `conveyor-archimate-3.2-v1` (all 61 are now in profile; owner decision 2026-12-22).
    let (status, body) = running
        .invoke(
            "model_elements.create",
            "dev:alice",
            json!({"model_id": model_id, "kind": "widget", "name": "Chat"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 422,
        "an out-of-profile kind must be refused: {body}"
    );
    assert_eq!(body["type"], "model-profile-violation", "{body}");
    let detail = body["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains("widget"),
        "the detail must name the kind: {detail}"
    );
    assert!(
        detail.contains("conveyor-archimate-3.2-v1"),
        "the detail must name the profile version: {detail}"
    );
    assert_eq!(body["errors"][0]["field"], "kind", "{body}");

    // Nothing was written: a refused write must leave the graph empty.
    let (status, body) = running
        .invoke(
            "model_elements.list",
            "dev:alice",
            json!({"model_id": model_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        output(&body)["items"].as_array().map(Vec::len),
        Some(0),
        "a refused create writes nothing"
    );
}

#[tokio::test]
async fn a_model_round_trips_publishes_and_compares() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "models.create",
            "dev:alice",
            json!({"title": "Payments", "language": "archimate", "language_version": "3.2"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "models.create: {body}");
    let model = output(&body).clone();
    let model_id = id_of(&model, "id");
    assert_eq!(
        events(&pg, alice.tenant_id, "model.created").await,
        1,
        "models.create announces exactly one model.created"
    );
    assert_eq!(
        events(&pg, alice.tenant_id, "model.published").await,
        0,
        "nothing is published yet"
    );

    let mut element_ids = Vec::new();
    for (kind, name) in [
        ("application_component", "API"),
        ("application_service", "Serve"),
        ("node", "Server"),
    ] {
        let (status, body) = running
            .invoke(
                "model_elements.create",
                "dev:alice",
                json!({"model_id": model_id, "kind": kind, "name": name}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "model_elements.create({kind}): {body}");
        element_ids.push(id_of(output(&body), "id"));
    }

    let (status, body) = running
        .invoke(
            "model_relationships.create",
            "dev:alice",
            json!({
                "model_id": model_id,
                "kind": "serving",
                "source_id": element_ids[0],
                "target_id": element_ids[1],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "model_relationships.create: {body}");

    // Publish freezes the whole graph into revision 1.
    let (status, body) = running
        .invoke(
            "models.publish",
            "dev:alice",
            json!({"id": model_id}),
            Some(&if_match(&model)),
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "models.publish: {body}");
    let first = output(&body).clone();
    assert_eq!(first["seq"], 1, "{first}");
    assert_eq!(first["content_hash"].as_str().map(str::len), Some(64));
    assert_eq!(
        events(&pg, alice.tenant_id, "model.published").await,
        1,
        "models.publish announces exactly one model.published"
    );
    let revision_one = id_of(&first, "revision_id");
    let published_model = first["model"].clone();
    assert_eq!(
        published_model["published_revision_id"].as_str(),
        Some(revision_one.as_str())
    );

    // A stale precondition on the second publish is a 412 that carries the row.
    let (status, body) = running
        .invoke(
            "models.publish",
            "dev:alice",
            json!({"id": model_id}),
            Some(&if_match(&model)),
            None,
            None,
        )
        .await;
    assert_eq!(status, 412, "a stale If-Match must refuse: {body}");
    assert!(body.get("current").is_some(), "{body}");

    // The second publish advances the sequence.
    let (status, body) = running
        .invoke(
            "models.publish",
            "dev:alice",
            json!({"id": model_id}),
            Some(&if_match(&published_model)),
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "second publish: {body}");
    assert_eq!(
        events(&pg, alice.tenant_id, "model.published").await,
        2,
        "each publish announces one model.published"
    );
    let second = output(&body).clone();
    assert_eq!(second["seq"], 2, "{second}");
    let revision_two = id_of(&second, "revision_id");

    // Comparing two published revisions is a read and reports the id-matched diff.
    let (status, body) = running
        .invoke(
            "models.compare",
            "dev:alice",
            json!({
                "model_id": model_id,
                "from_revision_id": revision_one,
                "to_revision_id": revision_two,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "models.compare: {body}");
    let compared = output(&body);
    assert_eq!(
        compared["from_content_hash"], compared["to_content_hash"],
        "both revisions froze the same graph, so the hashes are equal: {compared}"
    );

    // Validating queues a job in the action's own transaction; the worker runs it later
    // (proved in `apps/server/tests/model_validate.rs`).
    let (status, body) = running
        .invoke(
            "models.validate",
            "dev:alice",
            json!({"id": model_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "models.validate: {body}");
    let validate = output(&body).clone();
    assert_eq!(validate["queued"], true, "{validate}");
    assert_eq!(
        validate["content_hash"].as_str().map(str::len),
        Some(64),
        "the job's dedupe key is the canonical content hash: {validate}"
    );

    // `models.get` carries the newest validation run slot (absent until one exists).
    let (status, body) = running
        .invoke(
            "models.get",
            "dev:alice",
            json!({"id": model_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["head_revision"], 2);
}

#[tokio::test]
async fn a_view_generates_one_object_per_element_and_needs_a_fresh_etag() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "models.create",
            "dev:alice",
            json!({"title": "Layout", "language": "archimate", "language_version": "3.2"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let model_id = id_of(output(&body), "id");

    for (kind, name) in [("node", "Server"), ("goal", "Fast"), ("node", "Cache")] {
        let (status, body) = running
            .invoke(
                "model_elements.create",
                "dev:alice",
                json!({"model_id": model_id, "kind": kind, "name": name}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "{body}");
    }

    let (status, body) = running
        .invoke(
            "model_views.create",
            "dev:alice",
            json!({"model_id": model_id, "kind": "archimate_view", "name": "Overview"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "model_views.create: {body}");
    let view = output(&body).clone();
    let view_id = id_of(&view, "id");

    let (status, body) = running
        .invoke(
            "model_views.generate",
            "dev:alice",
            json!({"view_id": view_id}),
            Some(&if_match(&view)),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "model_views.generate: {body}");
    let generated = output(&body).clone();
    assert_eq!(
        generated["objects"], 3,
        "one object per element: {generated}"
    );
    let regenerated_view = generated["view"].clone();
    assert_ne!(
        regenerated_view["version"], view["version"],
        "generating edits the view, so its version must advance"
    );

    // The old ETag is now stale: a second generate with it is a 412, not a silent overwrite.
    let (status, body) = running
        .invoke(
            "model_views.generate",
            "dev:alice",
            json!({"view_id": view_id}),
            Some(&if_match(&view)),
            None,
            None,
        )
        .await;
    assert_eq!(status, 412, "a stale generate must refuse: {body}");
}

#[tokio::test]
async fn the_four_architecture_tools_answer_over_http() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "models.create",
            "dev:alice",
            json!({"title": "Tools", "language": "archimate", "language_version": "3.2"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let model_id = id_of(output(&body), "id");

    let (_, body) = running
        .invoke(
            "model_elements.create",
            "dev:alice",
            json!({"model_id": model_id, "kind": "application_component", "name": "API"}),
            None,
            None,
            None,
        )
        .await;
    let component = id_of(output(&body), "id");
    let (_, body) = running
        .invoke(
            "model_elements.create",
            "dev:alice",
            json!({"model_id": model_id, "kind": "application_service", "name": "Serve"}),
            None,
            None,
            None,
        )
        .await;
    let service = id_of(output(&body), "id");
    let (status, _) = running
        .invoke(
            "model_relationships.create",
            "dev:alice",
            json!({
                "model_id": model_id,
                "kind": "serving",
                "source_id": component,
                "target_id": service,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201);

    let (status, body) = running
        .invoke(
            "models.traceability",
            "dev:alice",
            json!({"model_id": model_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "models.traceability: {body}");
    let trace = output(&body);
    assert_eq!(
        trace["elements"].as_array().map(Vec::len),
        Some(2),
        "{trace}"
    );
    assert_eq!(trace["untraced"], 2, "no trace links were created: {trace}");

    let (status, body) = running
        .invoke(
            "models.gaps",
            "dev:alice",
            json!({"model_id": model_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "models.gaps: {body}");
    let gaps = output(&body)["gaps"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    assert!(
        gaps.iter().any(|gap| gap["code"] == "undrawn_element"),
        "nothing is drawn yet: {gaps:?}"
    );

    let (status, body) = running
        .invoke(
            "models.impact",
            "dev:alice",
            json!({"model_id": model_id, "element_id": component}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "models.impact: {body}");
    let impacted = output(&body)["impacted"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    assert_eq!(
        impacted.len(),
        1,
        "the component reaches the service: {impacted:?}"
    );
    assert_eq!(impacted[0]["distance"], 1);

    let (status, body) = running
        .invoke(
            "models.completeness",
            "dev:alice",
            json!({"model_id": model_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "models.completeness: {body}");
    let completeness = output(&body);
    assert_eq!(completeness["elements"], 2);
    assert_eq!(completeness["relationships"], 1);
    assert_eq!(completeness["undrawn"], 2);
    assert_eq!(completeness["score"], 0.0);
}

#[tokio::test]
async fn another_tenant_reads_none_of_it() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "dev-a", "alice", "Alice").await;
    support::seed(&pg, "dev-b", "bob", "Bob").await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "models.create",
            "dev:alice",
            json!({"title": "Private", "language": "uml", "language_version": "2.5.1"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let model_id = id_of(output(&body), "id");

    let (status, body) = running
        .invoke(
            "models.get",
            "dev:bob",
            json!({"id": model_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "another tenant's model is not found: {body}");
    assert_eq!(body["type"], "not_found", "{body}");

    let (status, body) = running
        .invoke("models.list", "dev:bob", json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        output(&body)["items"].as_array().map(Vec::len),
        Some(0),
        "another tenant's list is empty"
    );

    let (status, _) = running
        .invoke(
            "model_elements.create",
            "dev:bob",
            json!({"model_id": model_id, "kind": "node", "name": "Theirs"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 404,
        "a write against another tenant's model is a 404, never a row"
    );
}

#[tokio::test]
async fn a_uml_model_accepts_its_own_profile_and_refuses_archimate_kinds() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "models.create",
            "dev:alice",
            json!({"title": "UML", "language": "uml", "language_version": "2.5.1"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let model_id = id_of(output(&body), "id");

    let (status, body) = running
        .invoke(
            "model_elements.create",
            "dev:alice",
            json!({"model_id": model_id, "kind": "class", "name": "Order"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "a UML class is in profile: {body}");

    let (status, body) = running
        .invoke(
            "model_elements.create",
            "dev:alice",
            json!({"model_id": model_id, "kind": "business_actor", "name": "Buyer"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 422,
        "an ArchiMate kind on a UML model is out of profile: {body}"
    );
    assert!(
        body["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("conveyor-uml-2.5.1-v1"),
        "{body}"
    );

    // An unknown language version is refused at create time, not silently defaulted.
    let (status, body) = running
        .invoke(
            "models.create",
            "dev:alice",
            json!({"title": "X", "language": "uml", "language_version": "9.9"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "an unknown version has no profile: {body}");
}

/// Property (g) — a dangling relationship is a `findings` run naming its id, and the run is
/// post-commit: the graph mutation and the action's own transaction write no run row.
///
/// A dangling end cannot come through `model_relationships.create` (the store resolves both
/// ends), so it arrives the way an import or a hand fixture does: one transaction that inserts
/// the row, checked for a run row inside itself. The action then queues; the worker is the only
/// writer, and this test runs the real worker against the tenant's real graph.
#[tokio::test]
async fn a_dangling_relationship_is_a_finding_naming_its_id_after_the_mutation_commits() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "models.create",
            "dev:alice",
            json!({"title": "Dangling", "language": "archimate", "language_version": "3.2"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "models.create: {body}");
    let model_id = id_of(output(&body), "id");
    let model: uuid::Uuid = model_id.parse().expect("the model id");

    let (status, body) = running
        .invoke(
            "model_elements.create",
            "dev:alice",
            json!({"model_id": model_id, "kind": "application_component", "name": "API"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "model_elements.create: {body}");
    let source: uuid::Uuid = id_of(output(&body), "id").parse().expect("the source id");

    // The mutation transaction: a relationship whose target does not exist. Inside it, before
    // the commit, no validation run is written.
    let mut mutation = pg.super_pool.begin().await.expect("the mutation tx");
    let relationship: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO model_relationship (tenant_id, model_id, kind, source_id, target_id)
         VALUES ($1, $2, 'serving', $3, $4) RETURNING id",
    )
    .bind(alice.tenant_id)
    .bind(model)
    .bind(source)
    .bind(uuid::Uuid::now_v7())
    .fetch_one(&mut *mutation)
    .await
    .expect("seed the deliberately dangling relationship");
    let inside: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM model_validation_run WHERE tenant_id = $1 AND model_id = $2",
    )
    .bind(alice.tenant_id)
    .bind(model)
    .fetch_one(&mut *mutation)
    .await
    .expect("count the runs inside the mutation tx");
    assert_eq!(inside, 0, "the mutation transaction writes no run row");
    mutation.commit().await.expect("commit the graph mutation");

    // The action queues a job in its own transaction; it does not validate inside it either.
    let (status, body) = running
        .invoke(
            "models.validate",
            "dev:alice",
            json!({"id": model_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "models.validate: {body}");
    assert_eq!(output(&body)["queued"], true, "{body}");
    let after_action: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM model_validation_run WHERE tenant_id = $1 AND model_id = $2",
    )
    .bind(alice.tenant_id)
    .bind(model)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the runs after the action");
    assert_eq!(after_action, 0, "the action queues; it does not validate");

    // The worker writes the run: the status is `findings`, and the finding names the id.
    conveyor_server::worker::run_kind(
        &pg.runtime,
        &support::config(&pg),
        None,
        alice.tenant,
        "model.validate",
        &json!({ "model_id": model_id }),
    )
    .await
    .expect("the worker validates the model");

    let (status, findings): (String, Value) = sqlx::query_as(
        "SELECT status, findings FROM model_validation_run
          WHERE tenant_id = $1 AND model_id = $2
          ORDER BY created_at DESC, id DESC LIMIT 1",
    )
    .bind(alice.tenant_id)
    .bind(model)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the worker wrote a run");
    assert_eq!(status, "findings");
    let finding = findings
        .as_array()
        .expect("findings is an array")
        .iter()
        .find(|finding| finding["code"] == "dangling_relationship")
        .unwrap_or_else(|| panic!("no dangling_relationship finding in {findings}"));
    assert_eq!(
        finding["relationship_id"],
        json!(relationship),
        "the finding must name the dangling relationship"
    );
}

// ── conveyor#1587: a relationship's endpoints and a connection's ends are editable ──────

// @verify=IC.3.1 conveyor#2192: the regenerated lock matches the served document.
// @verify=endpoint-lock-match
#[test]
fn the_served_spec_lock_matches_the_document() {
    let document = conveyor_api::openapi();
    let lock = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../served-spec.lock.json");
    conveyor_actions::lock::check(&document, &lock).expect(
        "served-spec.lock.json must match the served document: run `--print-openapi --write-lock`",
    );
}

struct EndpointFixture {
    running: support::Running,
    _pg: support::Pg,
    model_id: String,
    element_a: String,
    element_b: String,
    relationship: Value,
    view_id: String,
    object_a: String,
    object_b: String,
    connection: Value,
}

/// A model with A→B (realization), one view holding both objects, and one connection drawing it.
async fn endpoint_fixture() -> EndpointFixture {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "models.create",
            "dev:alice",
            json!({"title": "Endpoints", "language": "archimate", "language_version": "3.2"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "models.create: {body}");
    let model_id = id_of(output(&body), "id");

    let mut elements = Vec::new();
    for (kind, name) in [
        ("application_component", "API"),
        ("application_service", "Serve"),
    ] {
        let (status, body) = running
            .invoke(
                "model_elements.create",
                "dev:alice",
                json!({"model_id": model_id, "kind": kind, "name": name}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "model_elements.create({kind}): {body}");
        elements.push(id_of(output(&body), "id"));
    }
    let (element_a, element_b) = (elements[0].clone(), elements[1].clone());

    let (status, body) = running
        .invoke(
            "model_relationships.create",
            "dev:alice",
            json!({
                "model_id": model_id,
                "kind": "realization",
                "source_id": element_a,
                "target_id": element_b,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "model_relationships.create: {body}");
    let relationship = output(&body).clone();

    let (status, body) = running
        .invoke(
            "model_views.create",
            "dev:alice",
            json!({"model_id": model_id, "kind": "archimate_view", "name": "Overview"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "model_views.create: {body}");
    let view_id = id_of(output(&body), "id");

    let mut objects = Vec::new();
    for (position, element) in elements.iter().enumerate() {
        let (status, body) = running
            .invoke(
                "view_objects.create",
                "dev:alice",
                json!({
                    "view_id": view_id,
                    "element_id": element,
                    "bounds": {"x": 40 + 260 * position, "y": 40, "w": 220, "h": 80},
                    "position": position,
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "view_objects.create: {body}");
        objects.push(id_of(output(&body), "id"));
    }
    let (object_a, object_b) = (objects[0].clone(), objects[1].clone());

    let (status, body) = running
        .invoke(
            "view_connections.create",
            "dev:alice",
            json!({
                "view_id": view_id,
                "relationship_id": id_of(&relationship, "id"),
                "source_object_id": object_a,
                "target_object_id": object_b,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "view_connections.create: {body}");
    let connection = output(&body).clone();

    EndpointFixture {
        running,
        _pg: pg,
        model_id,
        element_a,
        element_b,
        relationship,
        view_id,
        object_a,
        object_b,
        connection,
    }
}

// @verify=endpoint-rel-success
#[tokio::test]
async fn relationship_endpoints() {
    let f = endpoint_fixture().await;
    let (status, body) = f
        .running
        .invoke(
            "model_relationships.update",
            "dev:alice",
            json!({
                "id": id_of(&f.relationship, "id"),
                "source_id": f.element_b,
                "target_id": f.element_a,
            }),
            Some(&if_match(&f.relationship)),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "model_relationships.update: {body}");
    let updated = output(&body);
    assert_eq!(updated["source_id"], f.element_b.as_str());
    assert_eq!(updated["target_id"], f.element_a.as_str());
    assert!(
        updated["version"].as_i64() > f.relationship["version"].as_i64(),
        "the version must advance: {updated}"
    );

    // The new graph is validated by the model, not just written.
    let (status, body) = f
        .running
        .invoke(
            "models.validate",
            "dev:alice",
            json!({"id": f.model_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "models.validate: {body}");
    assert_eq!(
        output(&body)["content_hash"].as_str().map(str::len),
        Some(64),
        "the validation's dedupe key is the new graph hash: {body}"
    );
}

// @verify=endpoint-rel-foreign
#[tokio::test]
async fn relationship_endpoints_foreign() {
    let f = endpoint_fixture().await;
    let (status, body) = f
        .running
        .invoke(
            "models.create",
            "dev:alice",
            json!({"title": "Elsewhere", "language": "archimate", "language_version": "3.2"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "models.create(other): {body}");
    let other_model = id_of(output(&body), "id");
    let (status, body) = f
        .running
        .invoke(
            "model_elements.create",
            "dev:alice",
            json!({"model_id": other_model, "kind": "application_component", "name": "Elsewhere"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "model_elements.create(other): {body}");
    let foreign = id_of(output(&body), "id");

    let (status, body) = f
        .running
        .invoke(
            "model_relationships.update",
            "dev:alice",
            json!({"id": id_of(&f.relationship, "id"), "source_id": foreign}),
            Some(&if_match(&f.relationship)),
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "a foreign element must be refused: {body}");

    let (status, body) = f
        .running
        .invoke(
            "model_relationships.list",
            "dev:alice",
            json!({"model_id": f.model_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let row = output(&body)["items"]
        .as_array()
        .expect("items")
        .iter()
        .find(|row| row["id"] == json!(id_of(&f.relationship, "id")))
        .expect("the relationship still exists");
    assert_eq!(row["source_id"], f.element_a.as_str());
    assert_eq!(row["target_id"], f.element_b.as_str());
    assert_eq!(row["version"], f.relationship["version"]);
}

// @verify=endpoint-rel-stale
#[tokio::test]
async fn relationship_endpoints_stale() {
    let f = endpoint_fixture().await;
    let (status, body) = f
        .running
        .invoke(
            "model_relationships.update",
            "dev:alice",
            json!({
                "id": id_of(&f.relationship, "id"),
                "source_id": f.element_b,
                "target_id": f.element_a,
            }),
            Some("\"999\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 412, "a stale If-Match must refuse: {body}");

    let (status, body) = f
        .running
        .invoke(
            "model_relationships.list",
            "dev:alice",
            json!({"model_id": f.model_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let row = output(&body)["items"]
        .as_array()
        .expect("items")
        .iter()
        .find(|row| row["id"] == json!(id_of(&f.relationship, "id")))
        .expect("the relationship still exists");
    assert_eq!(row["source_id"], f.element_a.as_str());
    assert_eq!(row["target_id"], f.element_b.as_str());
    assert_eq!(row["version"], f.relationship["version"]);
}

// @verify=endpoint-conn-success
#[tokio::test]
async fn connection_endpoints() {
    let f = endpoint_fixture().await;
    let (status, before) = f
        .running
        .invoke(
            "models.render",
            "dev:alice",
            json!({"model_id": f.model_id, "view_id": f.view_id, "format": "svg"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "models.render(before): {before}");
    let before_sha = output(&before)["content_sha256"]
        .as_str()
        .map(str::to_owned);

    let (status, body) = f
        .running
        .invoke(
            "view_connections.update",
            "dev:alice",
            json!({
                "id": id_of(&f.connection, "id"),
                "source_object_id": f.object_b,
                "target_object_id": f.object_a,
            }),
            Some(&if_match(&f.connection)),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "view_connections.update: {body}");
    let updated = output(&body);
    assert_eq!(updated["source_object_id"], f.object_b.as_str());
    assert_eq!(updated["target_object_id"], f.object_a.as_str());
    assert!(
        updated["version"].as_i64() > f.connection["version"].as_i64(),
        "the version must advance: {updated}"
    );

    // The render reads the connection row, so the bytes must change with the direction.
    let (status, after) = f
        .running
        .invoke(
            "models.render",
            "dev:alice",
            json!({"model_id": f.model_id, "view_id": f.view_id, "format": "svg"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "models.render(after): {after}");
    let after_sha = output(&after)["content_sha256"].as_str().map(str::to_owned);
    assert_ne!(
        before_sha, after_sha,
        "a render of the view must draw the re-pointed connection"
    );
}

// @verify=endpoint-conn-foreign
#[tokio::test]
async fn connection_endpoints_foreign() {
    let f = endpoint_fixture().await;
    let (status, body) = f
        .running
        .invoke(
            "model_views.create",
            "dev:alice",
            json!({"model_id": f.model_id, "kind": "archimate_view", "name": "Other"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "model_views.create(other): {body}");
    let other_view = id_of(output(&body), "id");
    let (status, body) = f
        .running
        .invoke(
            "view_objects.create",
            "dev:alice",
            json!({
                "view_id": other_view,
                "element_id": f.element_a,
                "bounds": {"x": 0, "y": 0, "w": 10, "h": 10},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "view_objects.create(other): {body}");
    let foreign_object = id_of(output(&body), "id");

    let (status, body) = f
        .running
        .invoke(
            "view_connections.update",
            "dev:alice",
            json!({"id": id_of(&f.connection, "id"), "source_object_id": foreign_object}),
            Some(&if_match(&f.connection)),
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 422,
        "an object from another view must be refused: {body}"
    );

    // A new object cannot be parented to an object in another view either.
    let (status, body) = f
        .running
        .invoke(
            "view_objects.create",
            "dev:alice",
            json!({
                "view_id": f.view_id,
                "element_id": f.element_b,
                "parent_object_id": foreign_object,
                "bounds": {"x": 0, "y": 0, "w": 10, "h": 10},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 422,
        "a parent object from another view must be refused: {body}"
    );
    assert!(
        body.to_string().contains("belongs to a different view"),
        "the refusal must name the cross-view parent: {body}"
    );

    // A refused update wrote nothing, so the original version is still current.
    let (status, body) = f
        .running
        .invoke(
            "view_connections.update",
            "dev:alice",
            json!({
                "id": id_of(&f.connection, "id"),
                "source_object_id": f.object_b,
                "target_object_id": f.object_a,
            }),
            Some(&if_match(&f.connection)),
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 200,
        "the refused update must not have advanced the version: {body}"
    );
}
