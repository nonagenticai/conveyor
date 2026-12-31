//! The delivered ArchiMate models load through the model actions, pass the product's validation and
//! carry what their work packages promised (conveyor#3151, #3119, #3115, #3111, #3121).
//!
//! Each test also breaks the stored model once, so the check it relies on is seen to refuse.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::support;

use conveyor_domain::model::{ModelSnapshot, SnapshotElement};
use conveyor_domain::profile::for_language;
use conveyor_domain::validate::{Finding, FindingCode, Severity, check};
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

const STRATEGY: &str =
    include_str!("../../../docs/architecture/programme/models/programme_strategy.archimate.json");
const TARGET: &str = include_str!(
    "../../../docs/conveyor-strategy-architecture-2026-12-19/05-model/conveyor-target.archimate.json"
);
const PLATEAU: &str =
    include_str!("../../../docs/architecture/conveyor-plateau/models/plateau_hld.archimate.json");
const BUSINESS: &str =
    include_str!("../../../docs/architecture/conveyor-strategy/models/business_hld.archimate.json");
const GOAL_SERVICE_VIEW: &str = include_str!(
    "../../../docs/conveyor-strategy-architecture-2026-12-19/05-model/KPI-HEATMAP-VIEW.md"
);

fn text<'a>(value: &'a Value, field: &str) -> &'a str {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
}

fn uuid(value: &Value, field: &str) -> Uuid {
    Uuid::parse_str(text(value, field)).unwrap_or_else(|error| panic!("{field}: {error}: {value}"))
}

/// The key a delivered element carries into the product.
fn key(element: &SnapshotElement) -> &str {
    text(&element.meta, "key")
}

struct Loaded {
    pg: support::Pg,
    running: support::Running,
    seeded: support::Seeded,
    model_id: Uuid,
    version: i64,
    /// Delivered element key to stored id.
    elements: BTreeMap<String, Uuid>,
}

impl Loaded {
    async fn call(&self, action: &str, input: Value, if_match: Option<&str>, want: u16) -> Value {
        call(&self.running, action, input, if_match, want).await
    }

    /// The stored graph, as the validator and the model actions read it.
    async fn snapshot(&self) -> ModelSnapshot {
        let mut tx = conveyor_store::begin_scoped(&self.pg.runtime, self.seeded.tenant)
            .await
            .expect("scope the read");
        conveyor_store::model::load_snapshot_tx(&mut tx, self.seeded.tenant, self.model_id)
            .await
            .expect("read the stored model")
    }

    /// Break the stored model: remove one relationship between two delivered elements.
    async fn unlink(&self, source: &str, target: &str) {
        let removed = sqlx::query(
            "DELETE FROM model_relationship
              WHERE tenant_id = $1 AND model_id = $2 AND source_id = $3 AND target_id = $4",
        )
        .bind(self.seeded.tenant_id)
        .bind(self.model_id)
        .bind(self.elements[source])
        .bind(self.elements[target])
        .execute(&self.pg.super_pool)
        .await
        .expect("remove a relationship")
        .rows_affected();
        assert_eq!(removed, 1, "one {source} to {target} relationship");
    }
}

async fn call(
    running: &support::Running,
    action: &str,
    input: Value,
    if_match: Option<&str>,
    want: u16,
) -> Value {
    let (status, body) = running
        .invoke(action, TOKEN, input, if_match, None, None)
        .await;
    assert_eq!(status, want, "{action}: {body}");
    body.get("output").unwrap_or(&body).clone()
}

/// Load a delivered model into a fresh tenant, one action call per element and relationship.
async fn load(document: &str) -> Loaded {
    let document: Value = serde_json::from_str(document).expect("a delivered model");
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let model = call(
        &running,
        "models.create",
        json!({
            "title": document["title"],
            "description": document["description"],
            "language": document["language"],
            "language_version": document["language_version"],
        }),
        None,
        201,
    )
    .await;
    let model_id = uuid(&model, "id");

    let mut elements = BTreeMap::new();
    for element in document["elements"].as_array().expect("elements") {
        let created = call(
            &running,
            "model_elements.create",
            json!({
                "model_id": model_id,
                "kind": element["kind"],
                "name": element["name"],
                "documentation": element["documentation"],
                "meta": element["meta"],
            }),
            None,
            201,
        )
        .await;
        let earlier = elements.insert(text(element, "key").to_owned(), uuid(&created, "id"));
        assert!(earlier.is_none(), "a repeated element key: {element}");
    }
    let relationships = document["relationships"].as_array().expect("relationships");
    for relationship in relationships {
        call(
            &running,
            "model_relationships.create",
            json!({
                "model_id": model_id,
                "kind": relationship["kind"],
                "source_id": elements[text(relationship, "source")],
                "target_id": elements[text(relationship, "target")],
                "meta": relationship["meta"],
            }),
            None,
            201,
        )
        .await;
    }

    let loaded = Loaded {
        pg,
        running,
        seeded,
        model_id,
        version: model["version"].as_i64().expect("the model version"),
        elements,
    };
    let stored = loaded.snapshot().await;
    assert_eq!(stored.elements.len(), loaded.elements.len());
    assert_eq!(stored.relationships.len(), relationships.len());
    loaded
}

/// The error findings of the product's validation, as the validation worker computes them.
fn errors(snapshot: &ModelSnapshot) -> Vec<Finding> {
    let profile = for_language(&snapshot.model.language, &snapshot.model.language_version)
        .expect("the model's profile");
    check(snapshot, profile, &HashMap::new())
        .into_iter()
        .filter(|finding| finding.severity == Severity::Error)
        .collect()
}

/// Every stored relationship of one kind, as its two elements.
fn related<'a>(
    snapshot: &'a ModelSnapshot,
    kind: &'a str,
) -> impl Iterator<Item = (&'a SnapshotElement, &'a SnapshotElement)> {
    snapshot
        .relationships
        .iter()
        .filter(move |relationship| relationship.kind == kind)
        .map(|relationship| {
            (
                snapshot.element(relationship.source_id).expect("a source"),
                snapshot.element(relationship.target_id).expect("a target"),
            )
        })
}

/// @verify=ARCHPK.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_delivered_strategy_model_is_complete_and_publishes() {
    let model = load(STRATEGY).await;
    assert_eq!(errors(&model.snapshot().await), vec![]);

    let read = json!({ "model_id": model.model_id });
    let trace = model
        .call("models.traceability", read.clone(), None, 200)
        .await;
    let counts = &trace["bindings"]["element_counts"];
    assert_eq!(counts["missing_keys"], json!([]), "{counts}");
    assert_eq!(counts["complete"], json!(true), "{counts}");

    let published = model
        .call(
            "models.publish",
            json!({ "id": model.model_id }),
            Some(&format!("\"{}\"", model.version)),
            201,
        )
        .await;
    assert_eq!(
        text(&published, "content_hash"),
        model.snapshot().await.content_hash(),
        "the published hash is not the hash of the delivered graph"
    );

    // Break it: without C-24 the product names the missing capability.
    sqlx::query("DELETE FROM model_element WHERE tenant_id = $1 AND id = $2")
        .bind(model.seeded.tenant_id)
        .bind(model.elements["c-24"])
        .execute(&model.pg.super_pool)
        .await
        .expect("remove C-24");
    let trace = model.call("models.traceability", read, None, 200).await;
    let counts = &trace["bindings"]["element_counts"];
    assert_eq!(counts["missing_keys"], json!(["c-24"]), "{counts}");
    assert_eq!(counts["complete"], json!(false), "{counts}");
}

/// The goals one step away from OUT-04 in the product's impact read.
async fn goals_of_out_04(model: &Loaded) -> BTreeSet<Uuid> {
    let impact = model
        .call(
            "models.impact",
            json!({ "model_id": model.model_id, "element_id": model.elements["out-04"] }),
            None,
            200,
        )
        .await;
    impact["impacted"]
        .as_array()
        .expect("the impacted elements")
        .iter()
        .filter(|item| item["distance"] == 1 && item["kind"] == "goal")
        .map(|item| uuid(item, "element_id"))
        .collect()
}

/// @verify=ARCHPK.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_delivered_outcome_keeps_both_goal_edges() {
    let model = load(TARGET).await;
    let snapshot = model.snapshot().await;
    assert_eq!(errors(&snapshot), vec![]);
    let realized: BTreeSet<&str> = related(&snapshot, "realization")
        .filter(|(source, target)| key(source) == "out-04" && target.kind == "goal")
        .map(|(_, target)| key(target))
        .collect();
    assert_eq!(realized, BTreeSet::from(["go-01", "go-04"]));

    let (go_01, go_04) = (model.elements["go-01"], model.elements["go-04"]);
    assert_eq!(
        goals_of_out_04(&model).await,
        BTreeSet::from([go_01, go_04])
    );

    model.unlink("out-04", "go-01").await;
    assert_eq!(goals_of_out_04(&model).await, BTreeSet::from([go_04]));
}

/// @verify=ARCHPK.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_delivered_plateau_model_is_legal_under_the_profile() {
    let model = load(PLATEAU).await;
    let snapshot = model.snapshot().await;
    assert_eq!(errors(&snapshot), vec![]);

    let tranches: Vec<&SnapshotElement> = snapshot
        .elements
        .iter()
        .filter(|element| element.kind == "plateau" && key(element).starts_with("p-tranche-"))
        .collect();
    assert_eq!(tranches.len(), 17, "one plateau per planned tranche");
    for tranche in tranches {
        let triggers = related(&snapshot, "triggering")
            .filter(|(source, target)| {
                source.kind == "implementation_event" && target.id == tranche.id
            })
            .count();
        assert_eq!(triggers, 1, "the events that start {}", tranche.name);
        let parents = related(&snapshot, "aggregation")
            .filter(|(source, target)| source.kind == "plateau" && target.id == tranche.id)
            .count();
        assert_eq!(parents, 1, "the plateaus that hold {}", tranche.name);
    }

    // Break it: a plateau may not aggregate a work package.
    let work_package = snapshot
        .elements
        .iter()
        .find(|element| element.kind == "work_package")
        .expect("a delivered work package");
    let illegal = model
        .call(
            "model_relationships.create",
            json!({
                "model_id": model.model_id,
                "kind": "aggregation",
                "source_id": model.elements["p-tranche-00"],
                "target_id": work_package.id,
            }),
            None,
            201,
        )
        .await;
    let found: Vec<_> = errors(&model.snapshot().await)
        .into_iter()
        .map(|finding| (finding.code, finding.relationship_id))
        .collect();
    assert_eq!(
        found,
        vec![(
            FindingCode::IllegalRelationshipEndpoints,
            Some(uuid(&illegal, "id"))
        )]
    );
}

/// Each capability with the number of elements of `kind` that realize it.
fn realizers<'a>(snapshot: &'a ModelSnapshot, kind: &str) -> BTreeMap<&'a str, usize> {
    let mut counts: BTreeMap<&str, usize> = snapshot
        .elements
        .iter()
        .filter(|element| element.kind == "capability")
        .map(|element| (key(element), 0))
        .collect();
    for (source, target) in related(snapshot, "realization") {
        if source.kind == kind && target.kind == "capability" {
            *counts.entry(key(target)).or_default() += 1;
        }
    }
    counts
}

/// The capabilities are the fixed list C-01 to C-24; the model carries no active state.
///
/// @verify=ARCHPK.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_delivered_business_model_covers_every_active_capability() {
    let model = load(BUSINESS).await;
    let snapshot = model.snapshot().await;
    assert_eq!(errors(&snapshot), vec![]);

    let codes: Vec<String> = (1..=24).map(|n| format!("c-{n:02}")).collect();
    let once: BTreeMap<&str, usize> = codes.iter().map(|code| (code.as_str(), 1)).collect();
    assert_eq!(realizers(&snapshot, "business_service"), once);
    assert_eq!(realizers(&snapshot, "business_function"), once);
    for kind in [
        "business_actor",
        "business_role",
        "business_process",
        "business_object",
    ] {
        assert!(
            snapshot.elements.iter().any(|element| element.kind == kind),
            "the business layer has no {kind}"
        );
    }

    // Break it: a capability that loses its service is no longer covered.
    let service = related(&snapshot, "realization")
        .find(|(source, target)| source.kind == "business_service" && key(target) == "c-01")
        .map(|(source, _)| key(source).to_owned())
        .expect("the service of C-01");
    model.unlink(&service, "c-01").await;
    let broken = model.snapshot().await;
    assert_eq!(realizers(&broken, "business_service")["c-01"], 0);
}

/// Goal to services: a service serves a goal when it realizes a capability that names the goal.
fn derived_view(snapshot: &ModelSnapshot) -> BTreeMap<String, BTreeSet<String>> {
    let mut view: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (service, capability) in related(snapshot, "realization") {
        if service.kind != "business_service" || capability.kind != "capability" {
            continue;
        }
        for goal in capability.meta["goals"].as_array().expect("the goals") {
            view.entry(goal.as_str().expect("a goal key").to_uppercase())
                .or_default()
                .insert(key(service).to_uppercase());
        }
    }
    view
}

/// The delivered matrix: the rows ``| `GO-nn` | name | `BS-nn`, … |`` of the view document.
fn delivered_view() -> BTreeMap<String, BTreeSet<String>> {
    GOAL_SERVICE_VIEW
        .lines()
        .filter(|line| line.starts_with("| `GO-"))
        .map(|line| {
            let columns: Vec<&str> = line.split('|').map(str::trim).collect();
            let services = columns[3]
                .split(',')
                .map(|service| service.trim().trim_matches('`').to_owned())
                .collect();
            (columns[1].trim_matches('`').to_owned(), services)
        })
        .collect()
}

/// @verify=ARCHPK.7
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_goal_service_view_matches_the_delivered_model() {
    let delivered = delivered_view();
    let goals: Vec<String> = (1..=12).map(|n| format!("GO-{n:02}")).collect();
    assert!(delivered.keys().eq(goals.iter()), "{delivered:?}");

    let model = load(BUSINESS).await;
    let snapshot = model.snapshot().await;
    assert_eq!(derived_view(&snapshot), delivered);

    // Break it: the view follows the stored model, not the document.
    model.unlink("bs-15", "c-15").await;
    let broken = derived_view(&model.snapshot().await);
    assert_ne!(broken, delivered);
    assert!(!broken.contains_key("GO-10"), "only BS-15 serves GO-10");
}
