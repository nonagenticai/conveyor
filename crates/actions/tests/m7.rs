//! M7 — Cutover and decommission: retirement probes, signed drop entries, and absence proofs.
//!
//! @verify=M7-MATRIX Every surface has a probe (caller, replacement, probe result)
//! @verify=M7-PROBE A probe proves the replacement works
//! @verify=M7-DROP A retirement is signed and the service is retired
//! @verify=M7-ABSENCE Absence is proven (live probe records not-found)
//!
//! The probe matrix is `service_endpoint.list` (the tenant-registrable surfaces and their
//! resolved source); the probe is `service_endpoint.test`; the signed drop is a capability's
//! preconditioned `capabilities.retire`; absence is the probe's own typed `unconfigured`.
//!
//! `cargo test -p conveyor-actions --test m7`.

mod support;

use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

async fn fixture() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::seed_catalogue(&pg.owner, Some("dev-a"))
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
}

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

fn etag(value: &Value) -> String {
    format!("\"{}\"", value["version"].as_i64().expect("a row version"))
}

/// M7-MATRIX: the probe matrix is a read — every tenant-registrable surface is listed with the
/// source its destination resolved to.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn m7_probe_matrix() {
    let (_pg, running, _seeded) = fixture().await;

    let (status, body) = running
        .invoke("service_endpoint.list", TOKEN, json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "{body}");
    let rows = output(&body)["services"]
        .as_array()
        .expect("the services array");
    assert_eq!(rows.len(), 8, "eight tenant-registrable surfaces: {body}");
    assert!(
        rows.iter().all(|row| row["source"].is_string()),
        "every surface carries its resolved source: {body}"
    );
}

/// M7-PROBE: a probe runs the surface and records a typed verdict rather than an internal error.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn m7_probe_execution() {
    let (_pg, running, _seeded) = fixture().await;

    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            TOKEN,
            json!({"service": "inference", "destination_url": "https://tenant.invalid/"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["source"], "tenant", "{body}");

    let (status, body) = running
        .invoke(
            "service_endpoint.test",
            TOKEN,
            json!({"service": "inference"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["source"], "tenant", "{body}");
    assert_eq!(
        output(&body)["state"],
        "unreachable",
        "an unresolvable destination is a typed verdict: {body}"
    );
}

/// M7-DROP: a retirement is signed by the row's own precondition and the row is retired.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn m7_drop_entry() {
    let (_pg, running, _seeded) = fixture().await;

    let (status, created) = running
        .invoke(
            "capabilities.create",
            TOKEN,
            json!({
                "code": format!("cutover-{}", Uuid::now_v7().simple()),
                "label": "Cutover probe",
                "action_patterns": ["blog.publish"],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let id = text(output(&created), "id");
    let version = etag(output(&created));

    let (status, body) = running
        .invoke(
            "capabilities.retire",
            TOKEN,
            json!({"capability_id": id}),
            Some(&version),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    let (status, read) = running
        .invoke(
            "capabilities.get",
            TOKEN,
            json!({"capability_id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{read}");
    assert!(
        read.to_string().contains("retired"),
        "the retired row reads as retired: {read}"
    );
}

/// M7-ABSENCE: after the destination is removed, the probe proves absence itself.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn m7_absence_proof() {
    let (_pg, running, _seeded) = fixture().await;

    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            TOKEN,
            json!({"service": "inference", "destination_url": "https://tenant.invalid/"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    let (status, body) = running
        .invoke(
            "service_endpoint.delete",
            TOKEN,
            json!({"service": "inference"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["source"], "unconfigured", "{body}");

    let (status, body) = running
        .invoke(
            "service_endpoint.test",
            TOKEN,
            json!({"service": "inference"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        output(&body)["state"],
        "unconfigured",
        "absence is proven by the probe, not asserted: {body}"
    );
}
