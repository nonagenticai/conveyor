//! #1595 P9 — the architectural runway: non-functional requirements and the enabler trace.
//!
//! `cargo test -p conveyor-actions --test runway`.
//!
//! @verify=SAFE-P9.1 `nfr_profile_roundtrip`: a non-functional requirement carries its ISO/IEC 25010
//! quality attribute, target and measurement on exactly one scope; it round-trips through the
//! action surface and a stale `If-Match` writes nothing.
//! @verify=SAFE-P9.2 `enabler_artifact_trace`: an enabler feature traces to the architecture artefact
//! it builds, and the edge resolves from both ends.

#[path = "support/mod.rs"]
mod support;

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
            request_id: Some(format!("rid-{action}")),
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

fn uuid_of(value: &Value) -> Uuid {
    value
        .as_str()
        .expect("a uuid string")
        .parse()
        .expect("uuid")
}

fn version_of(value: &Value) -> i64 {
    value.as_i64().expect("a version integer")
}

struct Runway {
    pg: support::Pg,
    seeded: support::Seeded,
    programme: Uuid,
    /// The enabler feature (an `enabler_kind` row) the trace test links from.
    enabler: Uuid,
}

/// A tenant with a programme, one ART and one architecture enabler.
async fn fixture() -> Runway {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name, owner_user_id)
         VALUES ($1, 'SAFe runway programme', $2) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("programme");
    let tranche: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche (tenant_id, programme_id, number, name)
         VALUES ($1, $2, 1, 'ART One') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(programme)
    .fetch_one(&pg.super_pool)
    .await
    .expect("tranche");
    let enabler: Uuid = sqlx::query_scalar(
        "INSERT INTO feature (tenant_id, tranche_id, key, name, enabler_kind)
         VALUES ($1, $2, 'enabler-arch', 'Platform hardening', 'architecture') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(tranche)
    .fetch_one(&pg.super_pool)
    .await
    .expect("enabler feature");
    Runway {
        pg,
        seeded,
        programme,
        enabler,
    }
}

#[tokio::test]
async fn nfr_profile_roundtrip() {
    let Runway {
        pg,
        seeded,
        programme,
        ..
    } = fixture().await;

    let created = call(
        &pg,
        &seeded,
        "nonfunctional_requirements.create",
        json!({
            "key": "NFR-SEC-1",
            "name": "Encryption at rest",
            "description": "Every tenant volume is encrypted at rest.",
            "quality_attribute": "security",
            "target": "AES-256 on every volume holding tenant data",
            "measurement": "a quarterly storage audit samples every volume",
            "programme_id": programme,
        }),
    )
    .await
    .expect("create the NFR");
    assert_eq!(created["key"], "NFR-SEC-1");
    assert_eq!(created["quality_attribute"], "security");
    assert_eq!(created["status"], "proposed");
    assert_eq!(created["programme_id"], json!(programme.to_string()));
    assert!(created["project_id"].is_null(), "{created}");
    assert!(created["feature_id"].is_null(), "{created}");
    let id = uuid_of(&created["id"]);
    let version = version_of(&created["version"]);

    // Read it back through the action: attribute, target and measurement survive.
    let read = call(
        &pg,
        &seeded,
        "nonfunctional_requirements.get",
        json!({"id": id}),
    )
    .await
    .expect("read the NFR");
    assert_eq!(
        read["target"],
        "AES-256 on every volume holding tenant data"
    );
    assert_eq!(
        read["measurement"],
        "a quarterly storage audit samples every volume"
    );

    // Accept it with If-Match; the row moves one version.
    let accepted = call_with(
        &pg,
        &seeded,
        "nonfunctional_requirements.update",
        json!({"id": id, "status": "accepted"}),
        Some(Precondition::Version(version)),
    )
    .await
    .expect("accept the NFR");
    assert_eq!(accepted["status"], "accepted");
    assert_eq!(version_of(&accepted["version"]), version + 1);

    // A stale If-Match writes nothing.
    let stale = call_with(
        &pg,
        &seeded,
        "nonfunctional_requirements.update",
        json!({"id": id, "target": "AES-128"}),
        Some(Precondition::Version(version)),
    )
    .await
    .expect_err("a stale If-Match is refused");
    assert_eq!(stale.status, 412, "{}", stale.detail);

    // The mutations announced themselves on the outbox: one changed row per mutation, so the
    // create and the accept give this NFR exactly two.
    let announced: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM event
          WHERE tenant_id = $1 AND type = 'nonfunctional_requirement.changed'
            AND aggregate_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the outbox rows");
    assert_eq!(announced, 2, "one event per mutation (create + update)");

    // A scope id from another tenant is a 404, never a cross-tenant reference.
    let other_tenant: Uuid = sqlx::query_scalar(
        "INSERT INTO tenant (slug, name) VALUES ('runway-other', 'Other tenant') RETURNING id",
    )
    .fetch_one(&pg.super_pool)
    .await
    .expect("other tenant");
    let other_programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name) VALUES ($1, 'Other programme') RETURNING id",
    )
    .bind(other_tenant)
    .fetch_one(&pg.super_pool)
    .await
    .expect("other programme");
    let cross = call(
        &pg,
        &seeded,
        "nonfunctional_requirements.create",
        json!({
            "key": "NFR-X-3", "name": "Cross tenant", "quality_attribute": "security",
            "target": "t", "measurement": "m", "programme_id": other_programme,
        }),
    )
    .await
    .expect_err("a scope outside the tenant is refused");
    assert_eq!(cross.status, 404, "{}", cross.detail);

    // The list narrows by scope and by attribute.
    let listed = call(
        &pg,
        &seeded,
        "nonfunctional_requirements.list",
        json!({"programme_id": programme, "quality_attribute": "security"}),
    )
    .await
    .expect("list the NFRs");
    let items = listed["items"].as_array().expect("items");
    assert_eq!(items.len(), 1, "{listed}");
    assert_eq!(items[0]["id"], json!(id.to_string()));
    let none = call(
        &pg,
        &seeded,
        "nonfunctional_requirements.list",
        json!({"quality_attribute": "usability"}),
    )
    .await
    .expect("list by another attribute");
    assert!(none["items"].as_array().expect("items").is_empty());

    // Exactly one scope: zero and two are both refused, naming `scope`.
    let unscoped = call(
        &pg,
        &seeded,
        "nonfunctional_requirements.create",
        json!({
            "key": "NFR-SEC-2", "name": "Unscoped", "quality_attribute": "security",
            "target": "t", "measurement": "m",
        }),
    )
    .await
    .expect_err("a scope is required");
    assert_eq!(unscoped.status, 422, "{}", unscoped.detail);
    assert!(
        unscoped.errors.iter().any(|error| error.field == "scope"),
        "{}",
        unscoped.detail
    );
    let two = call(
        &pg,
        &seeded,
        "nonfunctional_requirements.create",
        json!({
            "key": "NFR-SEC-3", "name": "Two scopes", "quality_attribute": "security",
            "target": "t", "measurement": "m",
            "programme_id": programme, "project_id": Uuid::now_v7(),
        }),
    )
    .await
    .expect_err("exactly one scope is required");
    assert_eq!(two.status, 422, "{}", two.detail);
    assert!(
        two.errors.iter().any(|error| error.field == "scope"),
        "{}",
        two.detail
    );

    // The attribute vocabulary and the non-blank target are closed.
    let attribute = call(
        &pg,
        &seeded,
        "nonfunctional_requirements.create",
        json!({
            "key": "NFR-X-1", "name": "Vibes", "quality_attribute": "vibes",
            "target": "t", "measurement": "m", "programme_id": programme,
        }),
    )
    .await
    .expect_err("an unknown attribute is refused");
    assert_eq!(attribute.status, 422, "{}", attribute.detail);
    assert!(
        attribute
            .errors
            .iter()
            .any(|error| error.field == "quality_attribute"),
        "{}",
        attribute.detail
    );
    let blank = call(
        &pg,
        &seeded,
        "nonfunctional_requirements.create",
        json!({
            "key": "NFR-X-2", "name": "No target", "quality_attribute": "security",
            "target": "   ", "measurement": "m", "programme_id": programme,
        }),
    )
    .await
    .expect_err("a blank target is refused");
    assert_eq!(blank.status, 422, "{}", blank.detail);
    assert!(
        blank.errors.iter().any(|error| error.field == "target"),
        "{}",
        blank.detail
    );

    // Whitespace-only content is blank: a single tab is not a target.
    let tabbed = call(
        &pg,
        &seeded,
        "nonfunctional_requirements.create",
        json!({
            "key": "NFR-X-4", "name": "Tab target", "quality_attribute": "security",
            "target": "\t", "measurement": "m", "programme_id": programme,
        }),
    )
    .await
    .expect_err("a tab-only target is refused");
    assert_eq!(tabbed.status, 422, "{}", tabbed.detail);
    assert!(
        tabbed.errors.iter().any(|error| error.field == "target"),
        "{}",
        tabbed.detail
    );
}

#[tokio::test]
async fn enabler_artifact_trace() {
    let Runway {
        pg,
        seeded,
        enabler,
        ..
    } = fixture().await;
    let artifact: Uuid = sqlx::query_scalar(
        "INSERT INTO architecture_artifact
             (tenant_id, phase_code, plateau, artifact_kind, title)
         VALUES ($1, 'b', 'hld', 'catalog', 'Target architecture') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("architecture artefact");

    // An enabler traces to the artefact it builds, with the `realises` edge.
    let created = call(
        &pg,
        &seeded,
        "trace_links.create",
        json!({
            "from_type": "feature",
            "from_id": enabler,
            "to_type": "architecture_artifact",
            "to_id": artifact,
            "kind": "realises",
        }),
    )
    .await
    .expect("trace the enabler to its artefact");
    assert_eq!(created["from_type"], "feature");
    assert_eq!(created["to_type"], "architecture_artifact");
    assert_eq!(created["kind"], "realises");

    // The same edge resolves from both ends.
    let from = call(
        &pg,
        &seeded,
        "trace_links.list",
        json!({"from_type": "feature", "from_id": enabler}),
    )
    .await
    .expect("read the enabler's edges");
    let from_items = from["items"].as_array().expect("items");
    assert_eq!(from_items.len(), 1, "{from}");
    let to = call(
        &pg,
        &seeded,
        "trace_links.list",
        json!({"to_type": "architecture_artifact", "to_id": artifact}),
    )
    .await
    .expect("read the artefact's edges");
    let to_items = to["items"].as_array().expect("items");
    assert_eq!(to_items.len(), 1, "{to}");
    assert_eq!(from_items[0]["id"], to_items[0]["id"]);

    // A type outside the vocabulary is refused, naming the field and the list.
    let unknown = call(
        &pg,
        &seeded,
        "trace_links.create",
        json!({
            "from_type": "service",
            "from_id": enabler,
            "to_type": "architecture_artifact",
            "to_id": artifact,
        }),
    )
    .await
    .expect_err("an unknown end type is refused");
    assert_eq!(unknown.status, 422, "{}", unknown.detail);
    assert!(
        unknown
            .errors
            .iter()
            .any(|error| error.field == "from_type"),
        "{}",
        unknown.detail
    );
}
