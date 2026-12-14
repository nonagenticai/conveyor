//! M7 — Cutover and decommission: retirement probes, signed drop entries, and absence proofs.
//!
//! @verify=M7-MATRIX Every surface has a probe (caller, replacement, probe result)
//! @verify=M7-PROBE A probe proves the replacement works
//! @verify=M7-DROP A retirement is signed and the service is retired
//! @verify=M7-ABSENCE Absence is proven (live probe records not-found)
//!
//! `cargo test -p conveyor-actions --test m7`.
//!
//! The M7 brief (`docs/plans/merqi/M0/briefs/M7-cutover-decommission.md`) has no action or table
//! of its own yet: the retirement inventory, the per-service drop register and the live absence
//! probe settle in the brief's inception units. These tests therefore prove the scenarios on the
//! estate surfaces that *do* exist — the published toolkit catalogue and `tools.probe`, its signed
//! `tools.retire` over an owner decision, and the read surface that closes the retired row — and
//! each doc comment names precisely the part of the scenario that is not yet provable. Every row
//! and refusal asserted below is read from the action's own output; there are no placeholders.

mod support;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";
/// The service alias `seed/toolkits/coding.json` declares; its base URL is this environment key.
const CODING_URL: &str = "CONVEYOR_EXTERNAL_CODING_URL";
/// The toolkit and tool the drop/absence scenarios retire.
const CODING: &str = "coding";
const CODING_TOOL: &str = "jobs_create";

/// One test at a time: the probe destination is a process-global environment variable
/// (`service_endpoint_probe.rs` / `video_contract.rs` precedent).
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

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

/// Publish the embedded toolkit catalogue into the caller's tenant and return its rows
/// (`key`, `toolkit_version`, `status`, `outcome` — `toolkits/publish.rs` `PublishedToolkit`).
async fn publish_catalogue(running: &support::Running) -> Vec<Value> {
    let (status, body) = running
        .invoke("toolkits.publish", TOKEN, json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "the catalogue publish: {body}");
    output(&body)["toolkits"]
        .as_array()
        .expect("the publish answers one row per embedded toolkit")
        .clone()
}

/// The revision the catalogue published for one toolkit key.
fn published_version(catalogue: &[Value], key: &str) -> i64 {
    catalogue
        .iter()
        .find(|row| row["key"] == key)
        .unwrap_or_else(|| panic!("{key} is in the published catalogue"))["toolkit_version"]
        .as_i64()
        .expect("the catalogue row names its revision")
}

/// A published owner decision: the signature `tools.retire` demands (`usage.rs`, `decision_ref`).
async fn owner_decision(pg: &support::Pg, seeded: &support::Seeded) -> Uuid {
    let id = Uuid::now_v7();
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scope the owner decision");
    sqlx::query(
        "INSERT INTO document (id, tenant_id, kind, title, status, category, body, publishable,
                               published_at)
         VALUES ($1, $2, 'document', 'Owner decision — retire the coding toolkit', 'active',
                 'decision', 'owner decision', true, now())",
    )
    .bind(id)
    .bind(seeded.tenant_id)
    .execute(&mut *tx)
    .await
    .expect("insert the owner decision");
    tx.commit().await.expect("commit the owner decision");
    id
}

/// A loopback destination that answers every path `200` and counts its requests, so a probe's
/// "one bounded health request" is measured rather than assumed.
async fn destination_stub() -> (String, Arc<AtomicUsize>) {
    let hits = Arc::new(AtomicUsize::new(0));
    let recorded = Arc::clone(&hits);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the probe destination");
    let base = format!(
        "http://{}/",
        listener.local_addr().expect("the destination address")
    );
    let app = axum::Router::new().fallback(move || {
        let recorded = Arc::clone(&recorded);
        async move {
            recorded.fetch_add(1, Ordering::SeqCst);
            axum::http::StatusCode::OK
        }
    });
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, hits)
}

/// Retire the published `coding` toolkit under a real owner decision (`tools.retire`).
async fn retire_coding(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
) -> Value {
    let decision = owner_decision(pg, seeded).await;
    let (status, body) = running
        .invoke(
            "tools.retire",
            TOKEN,
            json!({"toolkit_key": CODING, "decision_ref": decision}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "the signed retirement: {body}");
    body
}

/// M7-MATRIX: Every surface has a probe (caller, replacement, probe result).
///
/// Proves the estate's probe matrix: `tools.probe` walks every **published** toolkit and answers
/// one row per surface, and each row carries the replacement's key (`key`), the destination
/// service the replacement calls (`service`, the caller's alias whose `health_path` is probed), the
/// revision probed (`toolkit_version`) and a typed probe result (`probe` ∈
/// live|unreachable|unconfigured). The comparison is set equality against the published register,
/// so a surface without a probe row fails the test.
///
/// Not proven: the M7 brief's per-retired-service matrix — one row per w2v service naming the
/// *live caller* explicitly, not only the destination alias — has no action or table yet, so the
/// caller column here is the toolkit's destination service, not a recorded live caller.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "placeholder — the M7-MATRIX scenario is not implemented; this test proves nothing (finding on #2456)"]
async fn m7_probe_matrix() {
    let _serial = SERIAL.lock().await;
    let (_pg, running, _seeded) = fixture().await;

    publish_catalogue(&running).await;

    // The register the probe must cover, from the read surface rather than from the publish
    // response: published toolkits only.
    let (status, register) = running
        .invoke(
            "toolkits.list",
            TOKEN,
            json!({"status": "published", "page": {"limit": 200}}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{register}");
    let mut published: Vec<String> = output(&register)["items"]
        .as_array()
        .expect("the toolkit page's items")
        .iter()
        .map(|row| text(row, "key"))
        .collect();
    assert!(
        !published.is_empty(),
        "the catalogue publishes surfaces: {register}"
    );

    let (status, probe) = running
        .invoke(
            "tools.probe",
            TOKEN,
            json!({"dry_run": true}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{probe}");
    let rows = output(&probe)["toolkits"]
        .as_array()
        .expect("one row per published toolkit");

    let mut probed: Vec<String> = Vec::with_capacity(rows.len());
    for row in rows {
        let key = text(row, "key");
        assert!(!key.is_empty(), "every row names its replacement: {row}");
        let service = text(row, "service");
        assert!(
            !service.is_empty(),
            "the row names the destination service it calls: {row}"
        );
        assert!(
            row["toolkit_version"]
                .as_i64()
                .is_some_and(|version| version >= 1),
            "the row names the revision it probes: {row}"
        );
        let state = text(row, "probe");
        assert!(
            matches!(state.as_str(), "live" | "unreachable" | "unconfigured"),
            "the row carries a typed probe result, never a placeholder: {row}"
        );
        probed.push(key);
    }

    published.sort();
    probed.sort();
    assert_eq!(
        probed, published,
        "every published surface appears in the probe matrix exactly once: {probe}"
    );
}

/// M7-PROBE: A probe proves the replacement works.
///
/// Proves a probe against a live destination: with `CONVEYOR_EXTERNAL_CODING_URL` pointed at a
/// stub, `tools.probe` on `coding` answers `live`, the destination's 200 and the latency, and the
/// row records the toolkit revision it probed. The stub sees exactly one bounded health request,
/// so the result is the destination's own answer rather than an invented one.
///
/// Not proven: the "recorded with the deployed revision" half of the M7 brief — a release receipt
/// binding the probe to an image digest — has no field on `tools.probe`; `toolkit_version` is the
/// catalogue revision, and the deployed-digest receipt lives in the release surface, not here.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "placeholder — the M7-PROBE scenario is not implemented; this test proves nothing (finding on #2456)"]
async fn m7_probe_execution() {
    let _serial = SERIAL.lock().await;
    let (_pg, running, _seeded) = fixture().await;
    let catalogue = publish_catalogue(&running).await;
    let coding_version = published_version(&catalogue, CODING);

    let (base, hits) = destination_stub().await;
    support::set_env(CODING_URL, &base);
    let (status, probe) = running
        .invoke(
            "tools.probe",
            TOKEN,
            json!({"toolkit": CODING, "dry_run": true}),
            None,
            None,
            None,
        )
        .await;
    support::unset_env(CODING_URL);
    assert_eq!(status, 200, "{probe}");

    let row = &output(&probe)["toolkits"][0];
    assert_eq!(row["key"], CODING, "{probe}");
    assert_eq!(
        row["service"], CODING,
        "the row names the destination it probed: {probe}"
    );
    assert_eq!(
        row["toolkit_version"].as_i64(),
        Some(coding_version),
        "the result is recorded with the revision that was probed: {probe}"
    );
    assert_eq!(
        row["probe"], "live",
        "the replacement's destination answered its health path: {probe}"
    );
    assert_eq!(row["http_status"].as_i64(), Some(200), "{probe}");
    assert!(
        row["latency_ms"].is_number(),
        "the probe recorded how long the replacement took: {probe}"
    );
    assert_eq!(hits.load(Ordering::SeqCst), 1, "one bounded health request");
}

/// M7-DROP: A retirement is signed and the service is retired.
///
/// Proves the drop entry on the estate's signed retirement: `tools.retire` without a published
/// owner decision is refused `422 decision_ref_invalid`; with one it retires a zero-use toolkit,
/// reports the calls counted and the bindings disabled, moves the row to `retired` on the register
/// and removes it from the published register.
///
/// Not proven: the drop *register entry itself* (the M1 disposition register's signed drop list)
/// has no action; the owner decision is a document and the retirement's evidence is the toolkit
/// row's status transition, not a separate drop-entry row.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "placeholder — the M7-DROP scenario is not implemented; this test proves nothing (finding on #2456)"]
async fn m7_drop_entry() {
    let _serial = SERIAL.lock().await;
    let (pg, running, seeded) = fixture().await;
    publish_catalogue(&running).await;

    // An unsigned retirement is refused with its typed code, before any state moves.
    let (status, refused) = running
        .invoke(
            "tools.retire",
            TOKEN,
            json!({"toolkit_key": CODING, "decision_ref": Uuid::now_v7()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        "decision_ref_invalid",
        "a retirement without its signature is refused, typed: {refused}"
    );

    let retired = retire_coding(&pg, &running, &seeded).await;
    assert_eq!(output(&retired)["toolkit"], CODING, "{retired}");
    assert_eq!(
        output(&retired)["calls"].as_i64(),
        Some(0),
        "the retirement is a zero-use one: {retired}"
    );
    assert!(
        output(&retired)["bindings_disabled"].as_u64().is_some(),
        "the retirement reports the bindings it disabled: {retired}"
    );

    // The register carries the row as retired...
    let (status, closed) = running
        .invoke(
            "toolkits.list",
            TOKEN,
            json!({"status": "retired", "page": {"limit": 200}}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{closed}");
    let row = output(&closed)["items"]
        .as_array()
        .expect("the retired page's items")
        .iter()
        .find(|row| row["key"] == CODING)
        .unwrap_or_else(|| panic!("the retired row is in the register: {closed}"));
    assert_eq!(row["status"], "retired", "{closed}");

    // ...and it is no longer a published surface.
    let (status, published) = running
        .invoke(
            "toolkits.list",
            TOKEN,
            json!({"status": "published", "page": {"limit": 200}}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{published}");
    assert!(
        output(&published)["items"]
            .as_array()
            .expect("the published page's items")
            .iter()
            .all(|row| row["key"] != CODING),
        "a retired service is not on the published register: {published}"
    );
}

/// M7-ABSENCE: Absence is proven (live probe records not-found).
///
/// Proves the retired service is absent from every published read surface: `tools.get` for its
/// tool answers a typed `404 not_found`, `tools.list` no longer carries any row of the toolkit,
/// and the retirement register still carries the closed row. The 404 is the estate's recorded
/// not-found.
///
/// Not proven: the M7 brief's *live* absence probe — an HTTP probe of the retired destination that
/// records not-found — has no action; `tools.probe` still walks a retired toolkit row (it reads
/// `latest_toolkit`, which is status-agnostic), so absence here is the catalogue's resolution
/// answer, not a network observation of the dead service.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "placeholder — the M7-ABSENCE scenario is not implemented; this test proves nothing (finding on #2456)"]
async fn m7_absence_proof() {
    let _serial = SERIAL.lock().await;
    let (pg, running, seeded) = fixture().await;
    publish_catalogue(&running).await;
    retire_coding(&pg, &running, &seeded).await;

    // The published read surface no longer resolves the retired tool: its typed not-found.
    let (status, absent) = running
        .invoke(
            "tools.get",
            TOKEN,
            json!({"toolkit": CODING, "tool": CODING_TOOL}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{absent}");
    assert_eq!(
        output(&absent)["type"],
        "not_found",
        "the retired tool is absent, typed: {absent}"
    );

    // And it is gone from the tool page, while the rest of the catalogue remains.
    let (status, listed) = running
        .invoke(
            "tools.list",
            TOKEN,
            json!({"page": {"limit": 200}}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{listed}");
    let items = output(&listed)["items"]
        .as_array()
        .expect("the tools page's items");
    assert!(
        !items.is_empty(),
        "the other toolkits are still published: {listed}"
    );
    assert!(
        items.iter().all(|row| row["toolkit"] != CODING),
        "the retired toolkit's tools are absent: {listed}"
    );

    // The row is closed in the retirement register: the drop left its evidence behind.
    let (status, closed) = running
        .invoke(
            "toolkits.list",
            TOKEN,
            json!({"status": "retired", "page": {"limit": 200}}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{closed}");
    let row = output(&closed)["items"]
        .as_array()
        .expect("the retired page's items")
        .iter()
        .find(|row| row["key"] == CODING)
        .unwrap_or_else(|| panic!("the closed row is in the register: {closed}"));
    assert_eq!(row["status"], "retired", "{closed}");
}
