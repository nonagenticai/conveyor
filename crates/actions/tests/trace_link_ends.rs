//! C-U2 — `trace_link` admits 19 end types (the 18 C-U2 ends plus `architecture_contract`,
//! conveyor#3153 P2) and carries optional citation metadata (R-17).
//!
//! `cargo test -p conveyor-actions --test trace_link_ends`.
//!
//! scenario id CU2.1 `model_element_to_benefit_profile_traces_and_traceability_counts_it`: a
//! published model's outcome element traces to a benefit profile with `realises`, and
//! `models.traceability` counts the outgoing edge.
//! scenario id CU2.2 `end_types_admit_the_nineteen_ends_with_their_tables`: `END_TYPES` holds 19 end
//! types including the eight new ones and `architecture_contract`, and every new end resolves
//! through its table.
//! scenario id CU2.3 `foreign_missing_and_unknown_ends_are_refused_without_a_row`: a foreign or
//! missing end is 404, an unknown type is 422 naming the allowed end types, and no row is written.
//! scenario id CU2.4 `capability_strategy_set_and_campaign_trace_to_model_elements`: capability,
//! strategy set and campaign edges round-trip; list reads the element from both directions.
//! scenario id CU2.5 `existing_governed_asset_trace_links_are_unchanged`: a pre-change
//! `governed_asset -> card` row reads back unchanged with the default `{}` metadata.
//! scenario id CU2.6 `trace_link_meta_round_trips_through_create_and_list`: `meta` round-trips
//! unchanged, the migration adds the nullable column with default `'{}'`, and no
//! `architecture_artifact_entry` end exists.

use crate::support;

use conveyor_actions::{ActionError, Precondition};
use conveyor_auth::Role;
use serde_json::{Value, json};
use uuid::Uuid;

/// The action surface, as an admin user, with no precondition. A success is asserted.
async fn call(
    pg: &support::Pg,
    seeded: &support::Seeded,
    action: &str,
    input: Value,
) -> Result<Value, ActionError> {
    call_with(pg, seeded, action, input, None).await
}

/// The action surface with an optional `If-Match` precondition.
async fn call_with(
    pg: &support::Pg,
    seeded: &support::Seeded,
    action: &str,
    input: Value,
    precondition: Option<Precondition>,
) -> Result<Value, ActionError> {
    conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        conveyor_actions::InvokeRequest {
            credential_alias: None,
            action: action.to_owned(),
            input,
            precondition,
            idempotency_key: None,
            approval_id: None,
            actor_id: seeded.user_id,
            actor_kind: "user".to_owned(),
            role: Role::Admin,
            policy: Default::default(),
            authority: conveyor_actions::Authority::Role,
            request_id: Some(format!("rid-trace-{action}")),
            trace_id: None,
            depth: 0,
            app_key: "conveyor-test".to_owned(),
            usage: None,
        },
    )
    .await
    .map(|outcome| {
        assert!(
            matches!(outcome.status, 200 | 201),
            "{action}: {}",
            outcome.body
        );
        outcome.body["output"].clone()
    })
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

fn version_of(value: &Value) -> i64 {
    value.as_i64().expect("a version integer")
}

/// A fresh tenant with the shared dev principal.
async fn fixture() -> (support::Pg, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    (pg, seeded)
}

/// Create and publish an ArchiMate 3.2 model carrying the named elements.
async fn published_model(
    pg: &support::Pg,
    seeded: &support::Seeded,
    elements: &[(&str, &str)],
) -> (String, Vec<Uuid>) {
    let model = call(
        pg,
        seeded,
        "models.create",
        json!({
            "title": format!("Trace ends model {}", Uuid::now_v7().simple()),
            "language": "archimate",
            "language_version": "3.2",
        }),
    )
    .await
    .expect("models.create");
    let model_id = text(&model, "id");
    let version = version_of(&model["version"]);
    let mut ids = Vec::new();
    for (kind, name) in elements {
        let element = call(
            pg,
            seeded,
            "model_elements.create",
            json!({"model_id": model_id, "kind": kind, "name": name}),
        )
        .await
        .expect("model_elements.create");
        ids.push(Uuid::parse_str(&text(&element, "id")).expect("element id"));
    }
    call_with(
        pg,
        seeded,
        "models.publish",
        json!({"id": model_id}),
        Some(Precondition::Version(version)),
    )
    .await
    .expect("models.publish");
    (model_id, ids)
}

/// One card row (with its project, board, list and card type) in the seeded tenant.
async fn seed_card(pg: &support::Pg, seeded: &support::Seeded) -> Uuid {
    let suffix = Uuid::now_v7().simple().to_string();
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name)
         VALUES ($1, $2, 'Trace ends project') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("trace-{suffix}"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("project");
    let board: Uuid = sqlx::query_scalar(
        "INSERT INTO board (tenant_id, project_id, name)
         VALUES ($1, $2, 'Trace ends board') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("board");
    let list: Uuid = sqlx::query_scalar(
        "INSERT INTO list (tenant_id, board_id, name, position, kind)
         VALUES ($1, $2, 'Active', 1, 'active') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(board)
    .fetch_one(&pg.super_pool)
    .await
    .expect("list");
    let card_type: Uuid = sqlx::query_scalar(
        "INSERT INTO card_type (tenant_id, code, label)
         VALUES ($1, $2, 'Trace card') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("trace_{suffix}"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("card type");
    sqlx::query_scalar(
        "INSERT INTO card (tenant_id, board_id, list_id, card_type_id, name, position)
         VALUES ($1, $2, $3, $4, 'Trace card', 1) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(board)
    .bind(list)
    .bind(card_type)
    .fetch_one(&pg.super_pool)
    .await
    .expect("card")
}

/// One row in each operational table the new end types name (except model_element).
struct OperationalEnds {
    programme: Uuid,
    benefit_profile: Uuid,
    capability: Uuid,
    value_stream: Uuid,
    nonfunctional_requirement: Uuid,
    strategy_set: Uuid,
    campaign: Uuid,
}

async fn seed_operational_ends(pg: &support::Pg, seeded: &support::Seeded) -> OperationalEnds {
    let suffix = Uuid::now_v7().simple().to_string();
    let programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name, owner_user_id)
         VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("Trace ends programme {suffix}"))
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("programme");
    let portfolio: Uuid =
        sqlx::query_scalar("SELECT portfolio_id FROM programme WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(programme)
            .fetch_one(&pg.super_pool)
            .await
            .expect("programme portfolio");
    let benefit_profile: Uuid = sqlx::query_scalar(
        "INSERT INTO benefit_profile (tenant_id, programme_id, reference)
         VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(programme)
    .bind(format!("B-{suffix}"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("benefit_profile");
    let capability: Uuid = sqlx::query_scalar(
        "INSERT INTO capability (tenant_id, code, label, status)
         VALUES ($1, $2, 'Trace capability', 'active') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("TRACE-{}", &suffix[..8]))
    .fetch_one(&pg.super_pool)
    .await
    .expect("capability");
    let value_stream: Uuid = sqlx::query_scalar(
        "INSERT INTO value_stream (tenant_id, portfolio_id, key, name)
         VALUES ($1, $2, $3, 'Trace value stream') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(portfolio)
    .bind(format!("vs-{suffix}"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("value_stream");
    let nonfunctional_requirement: Uuid = sqlx::query_scalar(
        "INSERT INTO nonfunctional_requirement
             (tenant_id, programme_id, key, name, quality_attribute, target, measurement)
         VALUES ($1, $2, $3, 'Trace NFR', 'security', 'no leak', 'scan') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(programme)
    .bind(format!("NFR-TRACE-{suffix}"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("nonfunctional_requirement");
    let strategy = call(
        pg,
        seeded,
        "strategy.set_create",
        json!({
            "subject": "conveyor",
            "title": format!("Trace strategy set {suffix}"),
        }),
    )
    .await
    .expect("strategy.set_create");
    let strategy_set = Uuid::parse_str(&text(&strategy, "id")).expect("strategy set id");
    let campaign: Uuid = sqlx::query_scalar(
        "INSERT INTO campaign (tenant_id, name, accountable_seat)
         VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("Trace campaign {suffix}"))
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("campaign");
    OperationalEnds {
        programme,
        benefit_profile,
        capability,
        value_stream,
        nonfunctional_requirement,
        strategy_set,
        campaign,
    }
}

async fn trace_link_count(pg: &support::Pg, tenant: Uuid) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM trace_link WHERE tenant_id = $1")
        .bind(tenant)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count trace links")
}

/// scenario id CU2.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn model_element_to_benefit_profile_traces_and_traceability_counts_it() {
    let (pg, seeded) = fixture().await;
    let (model_id, elements) =
        published_model(&pg, &seeded, &[("outcome", "Customer outcome")]).await;
    let element_id = elements[0];

    let programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name, owner_user_id)
         VALUES ($1, 'Outcome programme', $2) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("programme");
    let benefit: Uuid = sqlx::query_scalar(
        "INSERT INTO benefit_profile (tenant_id, programme_id, reference)
         VALUES ($1, $2, 'B-OUTCOME-1') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(programme)
    .fetch_one(&pg.super_pool)
    .await
    .expect("benefit_profile");

    let link = call(
        &pg,
        &seeded,
        "trace_links.create",
        json!({
            "from_type": "model_element",
            "from_id": element_id,
            "to_type": "benefit_profile",
            "to_id": benefit,
            "kind": "realises",
        }),
    )
    .await
    .expect("trace_links.create model_element -> benefit_profile");
    assert_eq!(link["from_type"], "model_element");
    assert_eq!(link["to_type"], "benefit_profile");
    assert_eq!(link["kind"], "realises");
    assert_eq!(link["meta"], json!({}), "meta defaults to an empty object");

    let trace = call(
        &pg,
        &seeded,
        "models.traceability",
        json!({"model_id": model_id}),
    )
    .await
    .expect("models.traceability");
    let element = trace["elements"]
        .as_array()
        .expect("traceability elements")
        .iter()
        .find(|row| row["element_id"] == element_id.to_string())
        .unwrap_or_else(|| panic!("the outcome element is in the report: {trace}"));
    assert_eq!(element["kind"], "outcome");
    assert_eq!(element["outgoing"], 1, "one outgoing edge: {trace}");
    assert_eq!(element["incoming"], 0, "{trace}");
    assert_eq!(trace["untraced"], 0, "{trace}");
}

/// scenario id CU2.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn end_types_admit_the_nineteen_ends_with_their_tables() {
    use conveyor_store::trace_link::END_TYPES;

    let new_ends = [
        "model_element",
        "benefit_profile",
        "programme",
        "capability",
        "value_stream",
        "nonfunctional_requirement",
        "strategy_set",
        "campaign",
    ];
    assert_eq!(
        END_TYPES.len(),
        19,
        "END_TYPES holds 19 ends: {END_TYPES:?}"
    );
    for end in new_ends {
        assert!(END_TYPES.contains(&end), "{end} is admitted: {END_TYPES:?}");
    }
    assert!(
        END_TYPES.contains(&"architecture_contract"),
        "architecture_contract is admitted: {END_TYPES:?}"
    );
    for legacy in [
        "governed_asset",
        "card",
        "project",
        "document",
        "feature",
        "architecture_artifact",
        "run",
        "step",
        "artefact",
        "evidence",
    ] {
        assert!(
            END_TYPES.contains(&legacy),
            "{legacy} is kept: {END_TYPES:?}"
        );
    }

    let (pg, seeded) = fixture().await;
    let (_model_id, elements) =
        published_model(&pg, &seeded, &[("capability", "Bound capability")]).await;
    let ends = seed_operational_ends(&pg, &seeded).await;
    let card = seed_card(&pg, &seeded).await;
    let pairs: [(&str, Uuid); 8] = [
        ("model_element", elements[0]),
        ("benefit_profile", ends.benefit_profile),
        ("programme", ends.programme),
        ("capability", ends.capability),
        ("value_stream", ends.value_stream),
        ("nonfunctional_requirement", ends.nonfunctional_requirement),
        ("strategy_set", ends.strategy_set),
        ("campaign", ends.campaign),
    ];
    for (index, (end_type, end_id)) in pairs.iter().enumerate() {
        // Alternate the direction so both the `from` and the `to` end resolve through end_table.
        let input = if index % 2 == 0 {
            json!({
                "from_type": end_type,
                "from_id": end_id,
                "to_type": "card",
                "to_id": card,
            })
        } else {
            json!({
                "from_type": "card",
                "from_id": card,
                "to_type": end_type,
                "to_id": end_id,
            })
        };
        let created = call(&pg, &seeded, "trace_links.create", input)
            .await
            .unwrap_or_else(|error| panic!("{end_type} endpoint refused: {}", error.detail));
        if index % 2 == 0 {
            assert_eq!(created["from_type"], *end_type);
        } else {
            assert_eq!(created["to_type"], *end_type);
        }
    }
}

/// scenario id CU2.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn foreign_missing_and_unknown_ends_are_refused_without_a_row() {
    let (pg, seeded) = fixture().await;
    let (_model_id, elements) =
        published_model(&pg, &seeded, &[("outcome", "Refused outcome")]).await;
    let element_id = elements[0];

    // A second tenant's benefit profile is foreign to this caller.
    let other = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let other_programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name, owner_user_id)
         VALUES ($1, 'Other programme', $2) RETURNING id",
    )
    .bind(other.tenant_id)
    .bind(other.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("other programme");
    let other_benefit: Uuid = sqlx::query_scalar(
        "INSERT INTO benefit_profile (tenant_id, programme_id, reference)
         VALUES ($1, $2, 'B-FOREIGN-1') RETURNING id",
    )
    .bind(other.tenant_id)
    .bind(other_programme)
    .fetch_one(&pg.super_pool)
    .await
    .expect("other benefit profile");

    let foreign = call(
        &pg,
        &seeded,
        "trace_links.create",
        json!({
            "from_type": "model_element",
            "from_id": element_id,
            "to_type": "benefit_profile",
            "to_id": other_benefit,
        }),
    )
    .await
    .expect_err("a foreign end id is refused");
    assert_eq!(foreign.status, 404, "{}", foreign.detail);
    assert_eq!(foreign.code, "not_found", "{}", foreign.detail);
    assert!(
        foreign.detail.contains("to end")
            && foreign.detail.contains("does not exist in this tenant"),
        "the refusal names the foreign end: {}",
        foreign.detail
    );
    assert_eq!(trace_link_count(&pg, seeded.tenant_id).await, 0);

    let missing = call(
        &pg,
        &seeded,
        "trace_links.create",
        json!({
            "from_type": "model_element",
            "from_id": element_id,
            "to_type": "benefit_profile",
            "to_id": Uuid::now_v7(),
        }),
    )
    .await
    .expect_err("a missing end id is refused");
    assert_eq!(missing.status, 404, "{}", missing.detail);
    assert_eq!(trace_link_count(&pg, seeded.tenant_id).await, 0);

    let unknown = call(
        &pg,
        &seeded,
        "trace_links.create",
        json!({
            "from_type": "architecture_artifact_entry",
            "from_id": element_id,
            "to_type": "card",
            "to_id": Uuid::now_v7(),
        }),
    )
    .await
    .expect_err("an unknown end type is refused");
    assert_eq!(unknown.status, 422, "{}", unknown.detail);
    assert_eq!(unknown.code, "action-invalid-input");
    let invalid = unknown
        .errors
        .iter()
        .find(|error| error.field == "from_type")
        .unwrap_or_else(|| {
            panic!(
                "the refusal names from_type: {} errors",
                unknown.errors.len()
            )
        });
    assert_eq!(invalid.code, "invalid_value");
    for allowed in [
        "model_element",
        "benefit_profile",
        "programme",
        "capability",
        "value_stream",
        "nonfunctional_requirement",
        "strategy_set",
        "campaign",
    ] {
        assert!(
            invalid.detail.contains(allowed),
            "the unknown-type refusal lists {allowed}: {}",
            invalid.detail
        );
    }
    assert!(
        invalid
            .detail
            .contains("is not a trace end type; expected one of"),
        "{}",
        invalid.detail
    );
    assert_eq!(trace_link_count(&pg, seeded.tenant_id).await, 0);
}

/// scenario id CU2.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn capability_strategy_set_and_campaign_trace_to_model_elements() {
    let (pg, seeded) = fixture().await;
    let (_model_id, elements) = published_model(
        &pg,
        &seeded,
        &[
            ("capability", "Customer capability"),
            ("course_of_action", "Customer course of action"),
        ],
    )
    .await;
    let capability_element = elements[0];
    let course_of_action = elements[1];
    let ends = seed_operational_ends(&pg, &seeded).await;

    let capability_edge = call(
        &pg,
        &seeded,
        "trace_links.create",
        json!({
            "from_type": "capability",
            "from_id": ends.capability,
            "to_type": "model_element",
            "to_id": capability_element,
            "kind": "traces",
        }),
    )
    .await
    .expect("capability -> model_element traces");
    assert_eq!(capability_edge["kind"], "traces");

    let strategy_edge = call(
        &pg,
        &seeded,
        "trace_links.create",
        json!({
            "from_type": "strategy_set",
            "from_id": ends.strategy_set,
            "to_type": "model_element",
            "to_id": course_of_action,
            "kind": "realises",
        }),
    )
    .await
    .expect("strategy_set -> course_of_action realises");
    assert_eq!(strategy_edge["kind"], "realises");

    let campaign_edge = call(
        &pg,
        &seeded,
        "trace_links.create",
        json!({
            "from_type": "campaign",
            "from_id": ends.campaign,
            "to_type": "model_element",
            "to_id": course_of_action,
            "kind": "realises",
        }),
    )
    .await
    .expect("campaign -> course_of_action realises");
    assert_eq!(campaign_edge["kind"], "realises");

    // Both read directions on the capability edge: by the row and by the element.
    let from_row = call(
        &pg,
        &seeded,
        "trace_links.list",
        json!({"from_type": "capability", "from_id": ends.capability}),
    )
    .await
    .expect("list by the capability row");
    let from_items = from_row["items"].as_array().expect("items");
    assert_eq!(from_items.len(), 1, "{from_row}");
    assert_eq!(from_items[0]["to_id"], capability_element.to_string());

    let to_element = call(
        &pg,
        &seeded,
        "trace_links.list",
        json!({"to_type": "model_element", "to_id": capability_element}),
    )
    .await
    .expect("list by the capability element");
    let to_items = to_element["items"].as_array().expect("items");
    assert_eq!(to_items.len(), 1, "{to_element}");
    assert_eq!(to_items[0]["id"], from_items[0]["id"]);

    let coa_edges = call(
        &pg,
        &seeded,
        "trace_links.list",
        json!({"to_type": "model_element", "to_id": course_of_action}),
    )
    .await
    .expect("list by the course_of_action element");
    let coa_items = coa_edges["items"].as_array().expect("items");
    assert_eq!(coa_items.len(), 2, "{coa_edges}");
    let sources: Vec<&str> = coa_items
        .iter()
        .map(|row| row["from_type"].as_str().expect("from_type"))
        .collect();
    assert!(
        sources.contains(&"strategy_set") && sources.contains(&"campaign"),
        "{coa_edges}"
    );
}

/// scenario id CU2.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn existing_governed_asset_trace_links_are_unchanged() {
    let (pg, seeded) = fixture().await;
    let card = seed_card(&pg, &seeded).await;
    let suffix = Uuid::now_v7().simple().to_string();
    let asset: Uuid = sqlx::query_scalar(
        "INSERT INTO governed_asset (tenant_id, kind, key, title)
         VALUES ($1, 'requirement', $2, 'Existing requirement') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("existing-{suffix}"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("governed_asset");

    // A row written the way the prior release wrote it: the meta column is not named.
    let (link_id, created_at): (Uuid, chrono::DateTime<chrono::Utc>) = sqlx::query_as(
        "INSERT INTO trace_link (tenant_id, from_type, from_id, to_type, to_id, kind)
         VALUES ($1, 'governed_asset', $2, 'card', $3, 'traces')
         RETURNING id, created_at",
    )
    .bind(seeded.tenant_id)
    .bind(asset)
    .bind(card)
    .fetch_one(&pg.super_pool)
    .await
    .expect("pre-change trace_link row");

    let listed = call(
        &pg,
        &seeded,
        "trace_links.list",
        json!({"from_type": "governed_asset", "from_id": asset}),
    )
    .await
    .expect("trace_links.list");
    let items = listed["items"].as_array().expect("items");
    assert_eq!(items.len(), 1, "{listed}");
    let row = &items[0];
    assert_eq!(row["id"], link_id.to_string());
    assert_eq!(row["from_type"], "governed_asset");
    assert_eq!(row["from_id"], asset.to_string());
    assert_eq!(row["to_type"], "card");
    assert_eq!(row["to_id"], card.to_string());
    assert_eq!(row["kind"], "traces");
    assert_eq!(
        row["meta"],
        json!({}),
        "the default '{{}}' metadata reads back: {row}"
    );
    let listed_created =
        chrono::DateTime::parse_from_rfc3339(row["created_at"].as_str().expect("created_at"))
            .expect("RFC 3339 created_at")
            .with_timezone(&chrono::Utc);
    assert_eq!(listed_created, created_at);
}

/// scenario id CU2.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn trace_link_meta_round_trips_through_create_and_list() {
    use conveyor_store::trace_link::END_TYPES;

    let (pg, seeded) = fixture().await;
    let card = seed_card(&pg, &seeded).await;
    let suffix = Uuid::now_v7().simple().to_string();
    let asset: Uuid = sqlx::query_scalar(
        "INSERT INTO governed_asset (tenant_id, kind, key, title)
         VALUES ($1, 'requirement', $2, 'Meta requirement') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("meta-{suffix}"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("governed_asset");

    let meta = json!({
        "citation": {"document": "PF-1 v5", "section": "AP-11", "entry_uid": "AP-11"},
        "note": "R-17 citation detail",
    });
    let created = call(
        &pg,
        &seeded,
        "trace_links.create",
        json!({
            "from_type": "governed_asset",
            "from_id": asset,
            "to_type": "card",
            "to_id": card,
            "kind": "traces",
            "meta": meta,
        }),
    )
    .await
    .expect("trace_links.create with meta");
    assert_eq!(created["meta"], meta, "create returns meta unchanged");

    let listed = call(
        &pg,
        &seeded,
        "trace_links.list",
        json!({"from_type": "governed_asset", "from_id": asset}),
    )
    .await
    .expect("trace_links.list");
    let items = listed["items"].as_array().expect("items");
    assert_eq!(items.len(), 1, "{listed}");
    assert_eq!(
        items[0]["meta"], meta,
        "list returns meta unchanged: {listed}"
    );

    // Absent meta is the empty object, and a non-object is refused at the edge.
    let defaulted = call(
        &pg,
        &seeded,
        "trace_links.create",
        json!({
            "from_type": "governed_asset",
            "from_id": asset,
            "to_type": "card",
            "to_id": card,
            "kind": "realises",
        }),
    )
    .await
    .expect("trace_links.create without meta");
    assert_eq!(defaulted["meta"], json!({}));
    let non_object = call(
        &pg,
        &seeded,
        "trace_links.create",
        json!({
            "from_type": "governed_asset",
            "from_id": asset,
            "to_type": "card",
            "to_id": card,
            "kind": "derives",
            "meta": "not an object",
        }),
    )
    .await
    .expect_err("meta must be an object");
    assert_eq!(non_object.status, 422, "{}", non_object.detail);
    assert!(
        non_object
            .errors
            .iter()
            .any(|error| error.field == "meta" && error.code == "invalid_value"),
        "the refusal names meta: {}",
        non_object.detail
    );

    // Migration 0233: the column is nullable with default '{}'.
    let (nullable, default): (String, Option<String>) = sqlx::query_as(
        "SELECT is_nullable, column_default FROM information_schema.columns
          WHERE table_schema = 'public' AND table_name = 'trace_link' AND column_name = 'meta'",
    )
    .fetch_one(&pg.super_pool)
    .await
    .expect("trace_link.meta column");
    assert_eq!(nullable, "YES", "trace_link.meta is nullable");
    let default = default.unwrap_or_default();
    assert!(
        default.contains("'{}'") && default.to_ascii_lowercase().contains("jsonb"),
        "trace_link.meta defaults to '{{}}'::jsonb: {default}"
    );

    // No architecture_artifact_entry trace end is added (R-17/D-8).
    assert!(!END_TYPES.contains(&"architecture_artifact_entry"));
    let entry = call(
        &pg,
        &seeded,
        "trace_links.create",
        json!({
            "from_type": "architecture_artifact_entry",
            "from_id": Uuid::now_v7(),
            "to_type": "card",
            "to_id": card,
        }),
    )
    .await
    .expect_err("architecture_artifact_entry is not a trace end");
    assert_eq!(entry.status, 422, "{}", entry.detail);
}
