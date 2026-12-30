//! #1591 (0136) — the guide's plan artefacts, the plan↔benefit-profile binding and the
//! benefit-on-benefit dependency edge.
//!
//! The six plan kinds bind `@verify=plan-kinds` and `@verify=plan-kind-vocabulary`; the binding
//! binds `@verify=plan-benefit-bind` and `@verify=plan-approval-requires-binding`; the benefits
//! map edges bind `@verify=benefit-dependency-roundtrip` and `@verify=benefit-cycle-refused`.
//! The unit's acceptance command is
//! `cargo-guard.py test -p conveyor-actions --test benefit_structures`.

use crate::support;

use std::str::FromStr;

use conveyor_domain::AssetKind;
use serde_json::{Value, json};

const TOKEN: &str = "dev:alice";

/// The six plan kinds the 2016 workshop guide pairs with its strategies (slides 41–48).
const PLAN_KINDS: [&str; 6] = [
    "information_plan",
    "communications_plan",
    "quality_plan",
    "resource_plan",
    "programme_plan",
    "preparation_plan",
];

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

async fn create_programme(running: &support::Running, name: &str) -> String {
    let (status, body) = running
        .invoke(
            "programmes.create",
            TOKEN,
            json!({"name": name}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

/// The BCM owner is a real `job_catalogue` row; §8.3 refuses a profile without one.
async fn owner_job(pg: &support::Pg, seeded: &support::Seeded) -> uuid::Uuid {
    let industry: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO industry (tenant_id, key, name) VALUES ($1, 'software', 'Software')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("industry");
    sqlx::query_scalar(
        "INSERT INTO job_catalogue (tenant_id, job_key, industry_id, title)
         VALUES ($1, 'bcm', $2, 'Benefit owner') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(industry)
    .fetch_one(&pg.super_pool)
    .await
    .expect("job")
}

/// Create one complete benefit profile (the four measurement fields are mandatory).
async fn create_benefit(
    running: &support::Running,
    programme: &str,
    reference: &str,
    owner: uuid::Uuid,
) -> String {
    let (status, body) = running
        .invoke(
            "benefits.create",
            TOKEN,
            json!({
                "programme_id": programme,
                "reference": reference,
                "description": format!("{reference} benefit"),
                "category": "delivery",
                "objectives": ["deliver the measured improvement"],
                "observable_outcome": "the measured outcome improves",
                "kpis": ["cycle time"],
                "baseline": {"value": 14, "measured_at": "2026-11-01"},
                "target": {"value": 8},
                "measurement_method": "card and run timestamps, weekly",
                "cost": {"realization": "the existing delivery loop"},
                "capabilities": ["delivery"],
                "preconditions": ["the delivery loop keeps running"],
                "risks": ["the measurement stops"],
                "owner_job_id": owner,
                "benefit_owner_job_id": owner,
                "operational_area": "delivery",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

/// Compose one governed asset and return the inserted record.
async fn compose(running: &support::Running, kind: &str, title: &str) -> Value {
    let (status, body) = running
        .invoke(
            "governed_assets.compose",
            TOKEN,
            json!({"kind": kind, "title": title}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    output(&body).clone()
}

/// The plan's bound profile ids, as `governed_assets.get` returns them.
async fn bound_ids(running: &support::Running, asset: &str) -> Vec<String> {
    let (status, body) = running
        .invoke(
            "governed_assets.get",
            TOKEN,
            json!({"id": asset}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    output(&body)["benefit_profile_ids"]
        .as_array()
        .map(|ids| {
            ids.iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

/// `@verify=plan-kinds` — every guide-named plan composes, lists and parses back.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn plan_kinds() {
    let (_pg, running, _seeded) = fixture().await;

    for kind in PLAN_KINDS {
        let asset = compose(&running, kind, &format!("The {kind}")).await;
        assert_eq!(text(&asset, "kind"), kind, "{asset}");
        assert_eq!(
            AssetKind::from_str(kind).map(|parsed| parsed.as_str()),
            Ok(kind),
            "the domain must parse {kind}"
        );
    }

    let (status, body) = running
        .invoke(
            "governed_assets.list",
            TOKEN,
            json!({"limit": 50}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let items = output(&body)["items"]
        .as_array()
        .unwrap_or_else(|| panic!("the list has no items: {body}"));
    for kind in PLAN_KINDS {
        assert!(
            items.iter().any(|item| item["kind"] == kind),
            "the list is missing {kind}: {body}"
        );
    }
}

/// `@verify=plan-kind-vocabulary` — the database CHECK and the domain set are exactly equal.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn plan_kind_vocabulary() {
    let (pg, _running, _seeded) = fixture().await;

    let definition: String = sqlx::query_scalar(
        "SELECT pg_get_constraintdef(oid) FROM pg_constraint
          WHERE conname = 'governed_asset_kind_check'",
    )
    .fetch_one(&pg.super_pool)
    .await
    .expect("the governed_asset kind CHECK exists");

    // The CHECK is `kind = ANY (ARRAY['requirement', ...])`; the single-quoted runs are the
    // vocabulary. A kind is lowercase snake_case, so a quoted fragment that is not is skipped.
    let mut checked: Vec<String> = definition
        .split('\'')
        .skip(1)
        .step_by(2)
        .filter(|value| {
            !value.is_empty() && value.chars().all(|c| c.is_ascii_lowercase() || c == '_')
        })
        .map(str::to_owned)
        .collect();
    checked.sort_unstable();

    let mut expected: Vec<String> = AssetKind::ALL
        .iter()
        .map(|kind| kind.as_str().to_owned())
        .collect();
    expected.sort_unstable();

    assert_eq!(
        checked, expected,
        "the database CHECK and AssetKind::ALL must be the same set"
    );
}

/// `@verify=plan-benefit-bind` — a plan binds to two profiles; removing one leaves exactly the
/// other.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn plan_benefit_bind() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "MSP plan binding programme").await;
    let owner = owner_job(&pg, &seeded).await;
    let b2 = create_benefit(&running, &programme, "B2", owner).await;
    let b5 = create_benefit(&running, &programme, "B5", owner).await;
    let plan = compose(
        &running,
        "benefits_realization_plan",
        "The benefits realization plan",
    )
    .await;
    let plan_id = text(&plan, "id");

    for profile in [&b2, &b5] {
        let (status, body) = running
            .invoke(
                "governed_assets.bind_benefit",
                TOKEN,
                json!({"governed_asset_id": plan_id, "benefit_profile_id": profile}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "{body}");
    }
    let mut bound = bound_ids(&running, &plan_id).await;
    bound.sort();
    let mut both = vec![b2.clone(), b5.clone()];
    both.sort();
    assert_eq!(bound, both, "both profiles must be bound");

    let (status, body) = running
        .invoke(
            "governed_assets.unbind_benefit",
            TOKEN,
            json!({"governed_asset_id": plan_id, "benefit_profile_id": b2}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 204, "{body}");
    assert_eq!(
        bound_ids(&running, &plan_id).await,
        vec![b5],
        "exactly the remaining binding is returned"
    );
}

/// `@verify=plan-approval-requires-binding` — an unbound realization plan cannot be approved;
/// binding it opens the gate, and the refusal left it submitted.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn plan_approval_requires_binding() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "MSP approval programme").await;
    let owner = owner_job(&pg, &seeded).await;
    let b4 = create_benefit(&running, &programme, "B4", owner).await;
    let plan = compose(
        &running,
        "benefits_realization_plan",
        "The unbound realization plan",
    )
    .await;
    let plan_id = text(&plan, "id");

    let (status, body) = running
        .invoke(
            "governed_assets.submit",
            TOKEN,
            json!({"id": plan_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    let (status, body) = running
        .invoke(
            "governed_assets.approve",
            support::REVIEWER,
            json!({"id": plan_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["errors"][0]["field"], "benefit_profile", "{body}");
    assert_eq!(
        body["errors"][0]["code"], "benefit_profile_required",
        "{body}"
    );

    let (status, body) = running
        .invoke(
            "governed_assets.get",
            TOKEN,
            json!({"id": plan_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        output(&body)["status"],
        "in_review",
        "a refused approval leaves the plan submitted"
    );

    let (status, body) = running
        .invoke(
            "governed_assets.bind_benefit",
            TOKEN,
            json!({"governed_asset_id": plan_id, "benefit_profile_id": b4}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let (status, body) = running
        .invoke(
            "governed_assets.approve",
            support::REVIEWER,
            json!({"id": plan_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(text(output(&body), "status"), "approved", "{body}");
}

/// `@verify=benefit-dependency-roundtrip` — B5 depends on B1; the list has that edge and does
/// not imply the reverse.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn benefit_dependency_roundtrip() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "MSP benefits map programme").await;
    let owner = owner_job(&pg, &seeded).await;
    let b1 = create_benefit(&running, &programme, "B1", owner).await;
    let b5 = create_benefit(&running, &programme, "B5", owner).await;

    let (status, body) = running
        .invoke(
            "benefits.dependency_add",
            TOKEN,
            json!({"programme_id": programme, "benefit_id": b5, "depends_on_id": b1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");

    let (status, body) = running
        .invoke(
            "benefits.dependency_list",
            TOKEN,
            json!({"programme_id": programme}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let items = output(&body)["items"]
        .as_array()
        .unwrap_or_else(|| panic!("the list has no items: {body}"));
    assert_eq!(items.len(), 1, "{body}");
    assert_eq!(items[0]["benefit_id"], b5, "{body}");
    assert_eq!(items[0]["depends_on_id"], b1, "{body}");
    assert!(
        !items
            .iter()
            .any(|edge| edge["benefit_id"] == b1 && edge["depends_on_id"] == b5),
        "the reverse edge must not be implied: {body}"
    );
}

/// `@verify=benefit-cycle-refused` — B1 depending on B5 after B5 depends on B1 is refused and
/// writes no row.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn benefit_cycle_refused() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "MSP cycle programme").await;
    let owner = owner_job(&pg, &seeded).await;
    let b1 = create_benefit(&running, &programme, "B1", owner).await;
    let b5 = create_benefit(&running, &programme, "B5", owner).await;

    let (status, body) = running
        .invoke(
            "benefits.dependency_add",
            TOKEN,
            json!({"programme_id": programme, "benefit_id": b5, "depends_on_id": b1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");

    let (status, body) = running
        .invoke(
            "benefits.dependency_add",
            TOKEN,
            json!({"programme_id": programme, "benefit_id": b1, "depends_on_id": b5}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(
        body["errors"][0]["code"], "benefit_dependency_cycle",
        "{body}"
    );

    let (status, body) = running
        .invoke(
            "benefits.dependency_list",
            TOKEN,
            json!({"programme_id": programme}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let items = output(&body)["items"]
        .as_array()
        .unwrap_or_else(|| panic!("the list has no items: {body}"));
    assert_eq!(items.len(), 1, "a refused edge writes no row: {body}");
}
