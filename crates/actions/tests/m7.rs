//! M7 — Cutover and decommission: retirement probes, signed drop entries, and absence proofs.
//!
//! @verify=M7-MATRIX Every surface has a probe (caller, replacement, probe result)
//! @verify=M7-PROBE A probe proves the replacement works
//! @verify=M7-DROP A retirement is signed and the service is retired
//! @verify=M7-ABSENCE Absence is proven (live probe records not-found)
//! @verify=M7-CALLER-MATRIX Every w2v-estate service and old application names its recorded live
//! caller, a conveyor replacement, its probe and a typed probe result
//! @verify=M7-DROP-REGISTER A drop-register entry is signed only after a passing probe, naming the
//! probe result and the owner's decision; an entry whose probe has not passed is refused
//! @verify=M7-LIVE-ABSENCE A live absence probe of a retired destination records not-found and
//! closes its drop-register row, and `tools.probe` no longer walks the retired toolkit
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

use crate::support;

use std::collections::BTreeSet;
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

/// A loopback destination that answers every path with `status` and counts its requests.
async fn status_stub(status: u16) -> (String, Arc<AtomicUsize>) {
    let hits = Arc::new(AtomicUsize::new(0));
    let recorded = Arc::clone(&hits);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the status stub");
    let base = format!(
        "http://{}/",
        listener.local_addr().expect("the status stub address")
    );
    let code = axum::http::StatusCode::from_u16(status).expect("a valid status");
    let app = axum::Router::new().fallback(move || {
        let recorded = Arc::clone(&recorded);
        async move {
            recorded.fetch_add(1, Ordering::SeqCst);
            code
        }
    });
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, hits)
}

/// Read the drop register through the action, returning its entries.
async fn drop_register(running: &support::Running, input: Value) -> Vec<Value> {
    let (status, body) = running
        .invoke("tools.drop_register", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 200, "the drop register: {body}");
    output(&body)["entries"]
        .as_array()
        .expect("the drop register answers its entries")
        .clone()
}

/// The latest toolkit row's status, read from the register surface.
async fn toolkit_status(running: &support::Running, key: &str) -> String {
    let (status, body) = running
        .invoke(
            "toolkits.list",
            TOKEN,
            json!({"page": {"limit": 200}}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "the toolkit register: {body}");
    output(&body)["items"]
        .as_array()
        .expect("the toolkit register's items")
        .iter()
        .find(|row| row["key"] == key)
        .unwrap_or_else(|| panic!("the toolkit {key} is in the register: {body}"))["status"]
        .as_str()
        .expect("the toolkit row's status")
        .to_owned()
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

/// @verify=M7-CALLER-MATRIX — the w2v caller probe matrix names the recorded live caller, a
/// conveyor replacement, its probe and a typed probe result for every w2v-estate service and old
/// application in the M1 disposition register.
///
/// The matrix is read from `tools.caller_matrix`'s own output. Every row's `caller` is a recorded
/// live caller (the w2v orchestrator or an old application), asserted distinct from the toolkit's
/// destination alias (`destination`/`toolkit`); every row names a replacement and a probe path;
/// and `probe_result` is in the closed vocabulary `live | unreachable | unconfigured` with at
/// least one of each exercised by a live loopback stub (200), a failing stub (500) and an unset
/// destination. The stubs' hit counters prove one bounded HTTP request per stubbed row.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn m7_caller_matrix() {
    let _serial = SERIAL.lock().await;
    let (pg, running, seeded) = fixture().await;
    publish_catalogue(&running).await;

    // Every destination the seed names starts unset, so the unconfigured rows are deterministic
    // whatever the host environment carries; three are then pointed at loopback stubs.
    for key in [
        "WEBSCRAPER",
        "MEDIA_DISCOVERY",
        "UNLIMITED_SVG",
        "INFERENCE",
        "CONVEYOR_WEB",
        "IMAGE_GEN",
        "YOUTUBE",
        "CODING",
        "TTS",
        "ASR",
        "SCIENTIFIC",
        "VIDEO_GEN",
        "SALES_APP",
        "MARKETING_APP",
        "GROWTH_APP",
        "TWENTY_CRM",
    ] {
        support::unset_env(&format!("CONVEYOR_EXTERNAL_{key}_URL"));
    }
    let (live_base, live_hits) = destination_stub().await;
    let (broken_base, broken_hits) = status_stub(500).await;
    support::set_env("CONVEYOR_EXTERNAL_WEBSCRAPER_URL", &live_base);
    support::set_env(CODING_URL, &live_base);
    // media_discovery is a canonical BYO service: its destination is the tenant row (no env).
    support::register_service_endpoint(&pg, seeded.tenant, "media_discovery", &broken_base, None)
        .await;
    let (status, matrix) = running
        .invoke("tools.caller_matrix", TOKEN, json!({}), None, None, None)
        .await;
    support::unset_env("CONVEYOR_EXTERNAL_WEBSCRAPER_URL");
    support::unset_env(CODING_URL);
    assert_eq!(status, 200, "the caller matrix: {matrix}");

    let out = output(&matrix);
    assert!(
        !text(out, "measured").is_empty(),
        "the matrix records its measurement date: {matrix}"
    );
    let rows = out["rows"].as_array().expect("the matrix rows");
    let recorded_callers = [
        "w2v-orchestrator",
        "sales-application",
        "marketing-application",
        "growth-application",
        "twenty-crm",
    ];
    let mut register_ids = BTreeSet::new();
    let mut live_rows = 0usize;
    let mut unreachable_rows = 0usize;
    let mut unconfigured_rows = 0usize;
    for row in rows {
        let register_id = text(row, "register_id");
        assert!(
            register_ids.insert(register_id.clone()),
            "the register row {register_id} appears once: {matrix}"
        );
        let caller = text(row, "caller");
        let destination = text(row, "destination");
        let toolkit = text(row, "toolkit");
        let replacement = text(row, "replacement");
        let probe = text(row, "probe");
        let result = text(row, "probe_result");
        assert!(
            !text(row, "surface").is_empty(),
            "the row names the surface: {row}"
        );
        assert!(
            recorded_callers.contains(&caller.as_str()),
            "the caller is a recorded live caller, not a destination alias: {row}"
        );
        assert_ne!(
            caller, destination,
            "the caller column is the recorded live caller, not the toolkit destination alias: {row}"
        );
        assert_ne!(
            caller, toolkit,
            "the caller column is not the toolkit key: {row}"
        );
        assert!(
            !replacement.is_empty(),
            "every row names its conveyor replacement: {row}"
        );
        assert_eq!(probe, "/health", "the row names its health probe: {row}");
        match result.as_str() {
            "live" => {
                live_rows += 1;
                assert_eq!(row["http_status"].as_i64(), Some(200), "{row}");
                assert!(row["latency_ms"].is_number(), "the probe timed: {row}");
            }
            "unreachable" => {
                unreachable_rows += 1;
                assert_eq!(row["http_status"].as_i64(), Some(500), "{row}");
                assert!(row["detail"].is_string(), "the refusal names why: {row}");
            }
            "unconfigured" => {
                unconfigured_rows += 1;
                assert!(row.get("http_status").is_none(), "{row}");
                let detail = text(row, "detail");
                assert!(
                    detail.contains("CONVEYOR_EXTERNAL_")
                        || detail.contains("no tenant registration exists"),
                    "the unconfigured row names the missing destination: {row}"
                );
            }
            other => panic!("the probe result is a closed vocabulary word, got {other:?}: {row}"),
        }
    }
    for id in [
        "CI-D16",
        "CI-D17",
        "CI-D18",
        "CI-D19",
        "CI-D20",
        "CI-D21",
        "CI-D22",
        "CI-D23",
        "CI-D24",
        "CI-D25",
        "CI-D26",
        "CI-D27",
        "CI-D28",
        "CI-D29",
        "CI-D30",
        "D4-SALES",
        "D4-MARKETING",
        "D4-GROWTH",
        "D4-TWENTY",
    ] {
        assert!(
            register_ids.contains(id),
            "the matrix covers {id}: {matrix}"
        );
    }
    assert!(live_rows >= 2, "the live stub proved live rows: {matrix}");
    assert!(
        unreachable_rows >= 1,
        "the failing stub proved unreachable rows: {matrix}"
    );
    assert!(
        unconfigured_rows >= 1,
        "unset destinations stay typed: {matrix}"
    );

    let stubbed_live = rows
        .iter()
        .filter(|row| row["destination"] == "webscraper" || row["destination"] == "coding")
        .count();
    let stubbed_broken = rows
        .iter()
        .filter(|row| row["destination"] == "media_discovery")
        .count();
    assert_eq!(
        live_hits.load(Ordering::SeqCst),
        stubbed_live,
        "one bounded probe per row against the live stub"
    );
    assert_eq!(
        broken_hits.load(Ordering::SeqCst),
        stubbed_broken,
        "one bounded probe per row against the failing stub"
    );
}

/// @verify=M7-DROP-REGISTER — a separate signed drop-register entry is recorded only after the
/// service's retirement probe has passed, naming the probe result and the owner's decision; a
/// drop entry whose probe has not passed is refused without retiring the service.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn m7_drop_register() {
    let _serial = SERIAL.lock().await;
    let (pg, running, seeded) = fixture().await;
    publish_catalogue(&running).await;
    let decision = owner_decision(&pg, &seeded).await;

    // No recorded probe: the drop is refused without a drop entry or a status change.
    let (status, refused) = running
        .invoke(
            "tools.drop_sign",
            TOKEN,
            json!({"toolkit_key": CODING, "decision_ref": decision}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        "probe_not_passed",
        "a drop without a passing probe is refused, typed: {refused}"
    );
    assert!(
        drop_register(&running, json!({})).await.is_empty(),
        "a refused drop writes no drop-register entry"
    );
    assert_eq!(
        toolkit_status(&running, CODING).await,
        "published",
        "a refused drop does not retire the service"
    );

    // A recorded unreachable probe is not passing either.
    let (broken_base, _) = status_stub(500).await;
    support::set_env(CODING_URL, &broken_base);
    let (status, probe) = running
        .invoke(
            "tools.probe",
            TOKEN,
            json!({"toolkit": CODING}),
            None,
            None,
            None,
        )
        .await;
    support::unset_env(CODING_URL);
    assert_eq!(status, 200, "{probe}");
    assert_eq!(
        output(&probe)["toolkits"][0]["probe"],
        "unreachable",
        "{probe}"
    );
    let (status, refused) = running
        .invoke(
            "tools.drop_sign",
            TOKEN,
            json!({"toolkit_key": CODING, "decision_ref": decision}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(output(&refused)["type"], "probe_not_passed", "{refused}");
    assert!(drop_register(&running, json!({})).await.is_empty());
    assert_eq!(toolkit_status(&running, CODING).await, "published");

    // A live probe passes; the owner decision is still validated.
    let (base, hits) = destination_stub().await;
    support::set_env(CODING_URL, &base);
    let (status, probe) = running
        .invoke(
            "tools.probe",
            TOKEN,
            json!({"toolkit": CODING}),
            None,
            None,
            None,
        )
        .await;
    support::unset_env(CODING_URL);
    assert_eq!(status, 200, "{probe}");
    assert_eq!(output(&probe)["toolkits"][0]["probe"], "live", "{probe}");
    assert_eq!(hits.load(Ordering::SeqCst), 1, "one bounded health request");

    let (status, refused) = running
        .invoke(
            "tools.drop_sign",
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
        "a drop without its owner decision is refused, typed: {refused}"
    );
    assert!(drop_register(&running, json!({})).await.is_empty());

    // Signed: a separate drop-register entry records the service, passing probe and decision,
    // and the toolkit is retired in the same transaction.
    let (status, signed) = running
        .invoke(
            "tools.drop_sign",
            TOKEN,
            json!({"toolkit_key": CODING, "decision_ref": decision}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "the signed drop: {signed}");
    let entry = output(&signed);
    assert_eq!(entry["toolkit_key"], CODING, "{signed}");
    assert_eq!(entry["decision_ref"], json!(decision), "{signed}");
    assert_eq!(entry["probe_result"], "live", "{signed}");
    assert_eq!(entry["probe_http_status"].as_i64(), Some(200), "{signed}");
    assert_eq!(entry["status"], "signed", "{signed}");
    assert!(entry["id"].is_string(), "{signed}");
    assert!(entry["signed_at"].is_string(), "{signed}");

    let entries = drop_register(&running, json!({"toolkit_key": CODING})).await;
    assert_eq!(entries.len(), 1, "the register carries the signed entry");
    assert_eq!(entries[0]["id"], entry["id"], "the entry is read back");
    assert_eq!(entries[0]["status"], "signed");
    assert_eq!(entries[0]["decision_ref"], json!(decision));
    assert_eq!(entries[0]["probe_result"], "live");
    assert_eq!(
        toolkit_status(&running, CODING).await,
        "retired",
        "the service is retired with its signed drop entry"
    );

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

/// @verify=M7-LIVE-ABSENCE — a live absence probe of a retired destination records not-found and
/// closes its drop-register row, and `tools.probe` no longer walks the retired toolkit.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn m7_live_absence() {
    let _serial = SERIAL.lock().await;
    let (pg, running, seeded) = fixture().await;
    publish_catalogue(&running).await;

    // Record a live probe and sign the drop entry.
    let (base, _) = destination_stub().await;
    support::set_env(CODING_URL, &base);
    let (status, probe) = running
        .invoke(
            "tools.probe",
            TOKEN,
            json!({"toolkit": CODING}),
            None,
            None,
            None,
        )
        .await;
    support::unset_env(CODING_URL);
    assert_eq!(status, 200, "{probe}");
    assert_eq!(output(&probe)["toolkits"][0]["probe"], "live", "{probe}");
    let decision = owner_decision(&pg, &seeded).await;
    let (status, signed) = running
        .invoke(
            "tools.drop_sign",
            TOKEN,
            json!({"toolkit_key": CODING, "decision_ref": decision}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "the signed drop: {signed}");
    assert_eq!(output(&signed)["status"], "signed", "{signed}");

    // `tools.probe` no longer walks the retired toolkit: named, it is the typed unknown refusal;
    // in the catalogue walk, it is absent.
    let (status, refused) = running
        .invoke(
            "tools.probe",
            TOKEN,
            json!({"toolkit": CODING}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        "action-invalid-input",
        "{refused}"
    );
    assert_eq!(
        output(&refused)["errors"][0]["field"],
        "toolkit",
        "{refused}"
    );
    assert_eq!(
        output(&refused)["errors"][0]["code"],
        "unknown",
        "{refused}"
    );
    let (status, walked) = running
        .invoke(
            "tools.probe",
            TOKEN,
            json!({"dry_run": true}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{walked}");
    assert!(
        output(&walked)["toolkits"]
            .as_array()
            .expect("the probe rows")
            .iter()
            .all(|row| row["key"] != CODING),
        "the retired toolkit is no longer walked: {walked}"
    );

    // Unset destination: a typed unconfigured refusal leaving the entry signed.
    let (status, refused) = running
        .invoke(
            "tools.absence_probe",
            TOKEN,
            json!({"toolkit_key": CODING}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        "destination_unconfigured",
        "an unset retired destination is a typed refusal: {refused}"
    );
    let entries = drop_register(&running, json!({"toolkit_key": CODING})).await;
    assert_eq!(entries[0]["status"], "signed");

    // A destination still serving 2xx refuses to close the row and leaves it signed.
    let (serving_base, serving_hits) = status_stub(200).await;
    support::set_env(CODING_URL, &serving_base);
    let (status, refused) = running
        .invoke(
            "tools.absence_probe",
            TOKEN,
            json!({"toolkit_key": CODING}),
            None,
            None,
            None,
        )
        .await;
    support::unset_env(CODING_URL);
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        "destination_still_serving",
        "a still-serving destination is a typed refusal: {refused}"
    );
    assert_eq!(
        serving_hits.load(Ordering::SeqCst),
        1,
        "one bounded GET for the absence probe"
    );
    let entries = drop_register(&running, json!({"toolkit_key": CODING})).await;
    assert_eq!(entries[0]["status"], "signed", "the row stays signed");
    assert!(entries[0].get("closed_at").is_none());

    // Destination gone: the 404 records not_found and closes the drop-register row.
    let (absent_base, absent_hits) = status_stub(404).await;
    support::set_env(CODING_URL, &absent_base);
    let (status, closed) = running
        .invoke(
            "tools.absence_probe",
            TOKEN,
            json!({"toolkit_key": CODING}),
            None,
            None,
            None,
        )
        .await;
    support::unset_env(CODING_URL);
    assert_eq!(status, 200, "the live absence probe: {closed}");
    let entry = output(&closed);
    assert_eq!(entry["status"], "closed", "{closed}");
    assert_eq!(entry["absence_result"], "not_found", "{closed}");
    assert_eq!(entry["absence_http_status"].as_i64(), Some(404), "{closed}");
    assert!(entry["absence_probed_at"].is_string(), "{closed}");
    assert!(entry["closed_at"].is_string(), "{closed}");
    assert_eq!(
        absent_hits.load(Ordering::SeqCst),
        1,
        "one bounded GET for the absence probe"
    );

    let entries = drop_register(&running, json!({"toolkit_key": CODING})).await;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0]["status"], "closed");
    assert_eq!(entries[0]["absence_result"], "not_found");
    assert!(entries[0]["closed_at"].is_string());
}
