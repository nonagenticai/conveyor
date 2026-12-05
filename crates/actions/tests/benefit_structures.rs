//! T10 — the plan↔benefit-profile binding and benefit-on-benefit dependencies
//! (SPEC_V2 §8.3, D62; migrations 0134).
//!
//! Each test goes through the served action surface against real Postgres. The properties:
//!
//! * the six guide-named `*_plan` kinds are legal in the database CHECK, the domain
//!   `AssetKind` and the governed-assets actions;
//! * a plan names the benefit profiles it schedules, and `governed_assets.get` returns exactly
//!   the remaining bindings after one is removed;
//! * a `benefits_realization_plan` with no bound profile is refused at approval, and the plan
//!   stays submitted;
//! * a benefit-on-benefit dependency is stored and read, and a cycle is refused in the same
//!   transaction with no row written.

mod support;

use std::str::FromStr;

use conveyor_domain::{AssetKind, AssetStatus};
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

/// The six plan kinds the MSP pair adds beside each strategy.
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

async fn create_programme(running: &support::Running) -> String {
    let (status, body) = running
        .invoke(
            "programmes.create",
            TOKEN,
            json!({"name": format!("Benefits {}", Uuid::now_v7().simple())}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

/// A benefit profile row, as the measurement record the plan schedules.
async fn create_profile(pg: &support::Pg, seeded: &support::Seeded, programme: &str) -> String {
    sqlx::query_scalar(
        "INSERT INTO benefit_profile (tenant_id, programme_id, reference)
         VALUES ($1, $2, $3) RETURNING id::text",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(programme).expect("programme uuid"))
    .bind(format!("B-{}", Uuid::now_v7().simple()))
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert a benefit profile")
}

async fn compose(running: &support::Running, kind: &str, title: &str) -> (u16, Value) {
    running
        .invoke(
            "governed_assets.compose",
            TOKEN,
            json!({"kind": kind, "title": title}),
            None,
            None,
            None,
        )
        .await
}

async fn bind(running: &support::Running, asset: &str, profile: &str) -> (u16, Value) {
    running
        .invoke(
            "governed_assets.benefit_bind",
            TOKEN,
            json!({"asset_id": asset, "benefit_profile_id": profile}),
            None,
            None,
            None,
        )
        .await
}

/// Every `*_plan` kind composes, reads back with its kind, and filters the generic list.
/// @verify=plan-kinds
#[tokio::test(flavor = "multi_thread")]
async fn plan_kinds() {
    let (_pg, running, _seeded) = fixture().await;

    for kind in PLAN_KINDS {
        let title = format!("Plan {kind}");
        let (status, body) = compose(&running, kind, &title).await;
        assert_eq!(status, 201, "{kind}: {body}");
        assert_eq!(text(output(&body), "kind"), kind, "{kind}: {body}");
        assert_eq!(text(output(&body), "status"), "draft", "{kind}: {body}");

        let (status, list) = running
            .invoke(
                "governed_assets.list",
                TOKEN,
                json!({"kind": kind, "limit": 50}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "{kind}: {list}");
        let items = output(&list)["items"].as_array().expect("items[]");
        assert_eq!(
            items.len(),
            1,
            "the kind filter narrows the page: {kind}: {list}"
        );
        assert_eq!(text(&items[0], "kind"), kind, "{kind}: {list}");
    }
}

/// The domain vocabulary and the database CHECK carry exactly the same set, and every kind
/// round-trips through `as_str`/`FromStr`.
/// @verify=plan-kind-vocabulary
#[tokio::test(flavor = "multi_thread")]
async fn plan_kind_vocabulary() {
    let (pg, _running, _seeded) = fixture().await;

    let definition: String = sqlx::query_scalar(
        "SELECT pg_get_constraintdef(oid) FROM pg_constraint
          WHERE conname = 'governed_asset_kind_check'",
    )
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the governed-asset kind CHECK");
    assert!(
        definition.contains("information_plan") && definition.contains("preparation_plan"),
        "the CHECK must carry the six plan kinds: {definition}"
    );

    let mut from_check: Vec<String> = definition
        .split('\'')
        .skip(1)
        .step_by(2)
        .map(str::to_owned)
        .collect();
    from_check.sort();
    let mut from_domain: Vec<String> = AssetKind::ALL
        .iter()
        .map(|kind| kind.as_str().to_owned())
        .collect();
    from_domain.sort();
    assert_eq!(
        from_check, from_domain,
        "the CHECK and AssetKind::ALL must agree"
    );

    for kind in AssetKind::ALL {
        let round_trip = AssetKind::from_str(kind.as_str()).expect("the kind parses back");
        assert_eq!(round_trip, kind, "{} must round-trip", kind.as_str());
    }
    for kind in PLAN_KINDS {
        assert!(
            AssetKind::from_str(kind)
                .expect("the plan kind parses")
                .is_plan(),
            "{kind} must be a plan kind"
        );
    }
}

/// A plan binds to two profiles, one binding is removed, and `get` returns exactly one.
/// @verify=plan-benefit-bind
#[tokio::test(flavor = "multi_thread")]
async fn plan_benefit_bind() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running).await;
    let profile_a = create_profile(&pg, &seeded, &programme).await;
    let profile_b = create_profile(&pg, &seeded, &programme).await;

    let (status, body) = compose(&running, "benefits_realization_plan", "Realization plan").await;
    assert_eq!(status, 201, "{body}");
    let plan = text(output(&body), "id");

    for profile in [&profile_a, &profile_b] {
        let (status, body) = bind(&running, &plan, profile).await;
        assert_eq!(status, 201, "{body}");
        assert_eq!(text(output(&body), "asset_id"), plan, "{body}");
        assert_eq!(
            text(output(&body), "benefit_profile_id"),
            *profile,
            "{body}"
        );
    }

    let (status, detail) = running
        .invoke(
            "governed_assets.get",
            TOKEN,
            json!({"id": plan}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{detail}");
    let bindings = output(&detail)["benefit_profiles"]
        .as_array()
        .expect("benefit_profiles[]");
    assert_eq!(bindings.len(), 2, "{detail}");

    let removed = text(&bindings[0], "id");
    // #283: the unbind is destructive; the gate names the binding it removes.
    let (status, body) = running
        .invoke_gated(
            &pg,
            seeded.tenant,
            "governed_assets.benefit_unbind",
            TOKEN,
            json!({"id": removed}),
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    let (status, detail) = running
        .invoke(
            "governed_assets.get",
            TOKEN,
            json!({"id": plan}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{detail}");
    let bindings = output(&detail)["benefit_profiles"]
        .as_array()
        .expect("benefit_profiles[]");
    assert_eq!(bindings.len(), 1, "{detail}");
    assert_ne!(text(&bindings[0], "id"), removed, "{detail}");
}

/// A realization plan with no bound profile is refused at approval; binding one lets it pass.
/// @verify=plan-approval-requires-binding
#[tokio::test(flavor = "multi_thread")]
async fn plan_approval_requires_binding() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running).await;
    let profile = create_profile(&pg, &seeded, &programme).await;

    let (status, body) = compose(&running, "benefits_realization_plan", "Unbound plan").await;
    assert_eq!(status, 201, "{body}");
    let plan = text(output(&body), "id");

    let (status, body) = running
        .invoke(
            "governed_assets.submit",
            TOKEN,
            json!({"id": plan}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    let (status, body) = running
        .invoke(
            "governed_assets.approve",
            TOKEN,
            json!({"id": plan}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "an unbound plan must be refused: {body}");
    assert_eq!(body["errors"][0]["field"], "benefit_profile", "{body}");
    assert_eq!(body["errors"][0]["code"], "required", "{body}");

    let (status, detail) = running
        .invoke(
            "governed_assets.get",
            TOKEN,
            json!({"id": plan}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{detail}");
    assert_eq!(
        text(output(&detail), "status"),
        AssetStatus::InReview.as_str(),
        "a refused approval leaves the plan submitted: {detail}"
    );

    let (status, body) = bind(&running, &plan, &profile).await;
    assert_eq!(status, 201, "{body}");
    let (status, body) = running
        .invoke(
            "governed_assets.approve",
            TOKEN,
            json!({"id": plan}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "a bound plan approves: {body}");
    assert_eq!(text(output(&body), "status"), "approved", "{body}");
}

/// A dependency is stored and read; the reverse is not implied.
/// @verify=benefit-dependency-roundtrip
#[tokio::test(flavor = "multi_thread")]
async fn benefit_dependency_roundtrip() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running).await;
    let b1 = create_profile(&pg, &seeded, &programme).await;
    let b5 = create_profile(&pg, &seeded, &programme).await;

    let (status, body) = running
        .invoke(
            "benefits.dependency_link",
            TOKEN,
            json!({
                "programme_id": programme,
                "from_benefit_id": b5,
                "to_benefit_id": b1,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(text(output(&body), "from_benefit_id"), b5, "{body}");

    let (status, list) = running
        .invoke(
            "benefits.dependency_list",
            TOKEN,
            json!({"programme_id": programme}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{list}");
    let edges = output(&list)["items"].as_array().expect("items[]");
    assert_eq!(edges.len(), 1, "{list}");
    assert_eq!(text(&edges[0], "from_benefit_id"), b5, "{list}");
    assert_eq!(text(&edges[0], "to_benefit_id"), b1, "{list}");
}

/// A cycle is refused with no row written.
/// @verify=benefit-cycle-refused
#[tokio::test(flavor = "multi_thread")]
async fn benefit_cycle_refused() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running).await;
    let b1 = create_profile(&pg, &seeded, &programme).await;
    let b5 = create_profile(&pg, &seeded, &programme).await;

    let (status, body) = running
        .invoke(
            "benefits.dependency_link",
            TOKEN,
            json!({
                "programme_id": programme,
                "from_benefit_id": b5,
                "to_benefit_id": b1,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");

    let (status, body) = running
        .invoke(
            "benefits.dependency_link",
            TOKEN,
            json!({
                "programme_id": programme,
                "from_benefit_id": b1,
                "to_benefit_id": b5,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "a cycle must be refused: {body}");
    assert_eq!(
        body["errors"][0]["code"], "benefit_dependency_cycle",
        "{body}"
    );

    let (status, list) = running
        .invoke(
            "benefits.dependency_list",
            TOKEN,
            json!({"programme_id": programme}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{list}");
    let edges = output(&list)["items"].as_array().expect("items[]");
    assert_eq!(edges.len(), 1, "a refused cycle writes no row: {list}");
}
