//! #1725 P7.2 — the asset, QC and delivery phases execute, and the blueprint ledger closes.
//!
//! The asset phases reuse the registered `webscraper.scrape_bulk` and `media_discovery.search`
//! (owner decision 2026-12-07); `produce.qc` judges a completed probe job's evidence;
//! `produce.deliver` writes one export manifest document with its first revision. The last test
//! loads the committed blueprints against the live registry and asserts the six S9 rows are gone.
//!
//! The fixture is the one `media_discovery_tools.rs` established: a fresh Postgres, a seeded
//! tenant, one counting destination stub, the webscraper's environment URL and the tenant's
//! canonical `media_discovery` row + sealed `media_discovery.token`. The stub is the instrument
//! for "the declaration reached its path".

use crate::support;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::response::IntoResponse as _;
use conveyor_store as store;
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

/// One test at a time: the destination base URLs are process-global.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

const WEBSCRAPER_URL: &str = "CONVEYOR_EXTERNAL_WEBSCRAPER_URL";

/// A destination stub that counts every request and names the path it was given.
struct Stub {
    base: String,
    hits: Arc<AtomicUsize>,
}

async fn answer(
    axum::extract::State(hits): axum::extract::State<Arc<AtomicUsize>>,
    uri: axum::http::Uri,
) -> impl axum::response::IntoResponse {
    hits.fetch_add(1, Ordering::SeqCst);
    (
        axum::http::StatusCode::OK,
        axum::Json(json!({"stub": true, "path": uri.path()})),
    )
        .into_response()
}

impl Stub {
    async fn start() -> Stub {
        let hits = Arc::new(AtomicUsize::new(0));
        let app = axum::Router::new()
            .fallback(axum::routing::any(answer))
            .with_state(hits.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the destination stub");
        let addr = listener.local_addr().expect("stub addr");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Stub {
            base: format!("http://{addr}"),
            hits,
        }
    }

    fn hits(&self) -> usize {
        self.hits.load(Ordering::SeqCst)
    }
}

struct Fixture {
    pg: support::Pg,
    seeded: support::Seeded,
    stub: Stub,
    running: support::Running,
}

impl Fixture {
    async fn new() -> Fixture {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
        let stub = Stub::start().await;
        support::set_env(WEBSCRAPER_URL, &stub.base);
        support::register_service_endpoint(&pg, seeded.tenant, "media_discovery", &stub.base, None)
            .await;
        let running = support::Running::start(&pg).await;
        Fixture {
            pg,
            seeded,
            stub,
            running,
        }
    }

    async fn invoke(&self, action: &str, input: Value) -> (u16, Value) {
        self.running
            .invoke(action, "dev:alice", input, None, None, None)
            .await
    }

    /// Seal the tenant's canonical `media_discovery.token` credential.
    async fn seal_media_token(&self) {
        let mut tx = begin_scoped(&self.pg.runtime, self.seeded.tenant)
            .await
            .expect("scoped tx");
        store::secret::create_secret_tx(
            &mut tx,
            self.seeded.tenant,
            "media_discovery.token",
            b"parity-media-tenant-token",
            "tenant",
        )
        .await
        .expect("seal the media_discovery token");
        tx.commit().await.expect("commit the media token");
    }

    /// One completed `media.probe_video` job in the shape the executor reports.
    async fn seed_probe_job(&self) -> Uuid {
        let mut tx = begin_scoped(&self.pg.runtime, self.seeded.tenant)
            .await
            .expect("scoped tx");
        let job_id: Uuid = sqlx::query_scalar(
            "INSERT INTO job (tenant_id, kind, dedupe_key, status, payload)
             VALUES ($1, 'media.probe_video', 'm5v-qc-fixture', 'succeeded', '{}'::jsonb)
             RETURNING id",
        )
        .bind(self.seeded.tenant.as_uuid())
        .fetch_one(&mut *tx)
        .await
        .expect("insert the probe job");
        let result = json!({
            "duration_seconds": 12.5,
            "size_bytes": 1234,
            "format_name": "mov,mp4,m4a,3gp,3g2,mj2",
            "streams": [
                {"codec_type": "video", "codec_name": "h264", "width": 1920, "height": 1080},
                {"codec_type": "audio", "codec_name": "aac"}
            ]
        });
        sqlx::query(
            "INSERT INTO runner_run
                 (tenant_id, job_id, attempt, image, namespace, job_name, instruction, status, result)
             VALUES ($1, $2, 1, 'm5v-test', 'parity', 'm5v-qc', '{}'::jsonb, 'reported', $3)",
        )
        .bind(self.seeded.tenant.as_uuid())
        .bind(job_id)
        .bind(&result)
        .execute(&mut *tx)
        .await
        .expect("insert the probe attempt");
        tx.commit().await.expect("commit the probe job");
        job_id
    }

    /// One active document the delivery manifest can name.
    async fn seed_document(&self) -> Uuid {
        let mut tx = begin_scoped(&self.pg.runtime, self.seeded.tenant)
            .await
            .expect("scoped tx");
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO document (tenant_id, kind, title, status, meta)
             VALUES ($1, 'document', 'M5V delivery source', 'active',
                     '{\"content_type\":\"video/mp4\",\"size_bytes\":42}'::jsonb)
             RETURNING id",
        )
        .bind(self.seeded.tenant.as_uuid())
        .fetch_one(&mut *tx)
        .await
        .expect("insert the delivery document");
        tx.commit().await.expect("commit the delivery document");
        id
    }

    /// The stored manifest body and its revision count, read in the tenant's scope.
    async fn manifest_body_and_revisions(&self, id: Uuid) -> (String, i64) {
        let mut tx = begin_scoped(&self.pg.runtime, self.seeded.tenant)
            .await
            .expect("scoped tx");
        let body: String =
            sqlx::query_scalar("SELECT body FROM document WHERE id = $1 AND tenant_id = $2")
                .bind(id)
                .bind(self.seeded.tenant.as_uuid())
                .fetch_one(&mut *tx)
                .await
                .expect("read the manifest body");
        let revisions: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM revision
              WHERE tenant_id = $1 AND entity_type = 'document' AND entity_id = $2",
        )
        .bind(self.seeded.tenant.as_uuid())
        .bind(id)
        .fetch_one(&mut *tx)
        .await
        .expect("count the manifest revisions");
        (body, revisions)
    }
}

/// The action a blueprint phase names.
fn phase_action<'a>(
    blueprints: &'a [conveyor_produce::manifest::Blueprint],
    key: &str,
    id: &str,
) -> &'a str {
    blueprints
        .iter()
        .find(|blueprint| blueprint.key == key)
        .unwrap_or_else(|| panic!("blueprint {key} is committed"))
        .phases
        .iter()
        .find(|phase| phase.id == id)
        .unwrap_or_else(|| panic!("blueprint {key} phase {id} is committed"))
        .action
        .as_str()
}

/// @verify=P6.3.1 — the render manifest is a stored delivery document with its first revision.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_asset_qc_and_delivery_phases_execute() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    fixture.seal_media_token().await;

    // ── the asset phases reuse the existing actions and reach their declared paths ─────────
    let (status, body) = fixture
        .invoke(
            "webscraper.scrape_bulk",
            json!({"urls": ["https://example.com/page"]}),
        )
        .await;
    assert_eq!(status, 200, "scrape_bulk: {body}");
    assert_eq!(body["output"]["path"], "/api/scrape/bulk", "{body}");

    let (status, body) = fixture
        .invoke(
            "media_discovery.search",
            json!({"query": "stable shot ids"}),
        )
        .await;
    assert_eq!(status, 200, "media_discovery.search: {body}");
    assert_eq!(body["output"]["path"], "/api/search", "{body}");
    assert_eq!(fixture.stub.hits(), 2, "both calls reached the one stub");

    // ── QC: a completed probe passes the caller's requirements ────────────────────────────
    let job_id = fixture.seed_probe_job().await;
    let (status, body) = fixture
        .invoke(
            "produce.qc",
            json!({
                "jobs": [job_id],
                "requirements": {
                    "min_duration_s": 9.0,
                    "max_duration_s": 30.0,
                    "width": 1920,
                    "height": 1080,
                    "require_audio": true
                }
            }),
        )
        .await;
    assert_eq!(status, 200, "produce.qc: {body}");
    assert_eq!(body["output"]["verdict"], "pass", "{body}");
    assert_eq!(body["output"]["findings"], json!([]), "{body}");

    // An unknown job is a 200 fail with a finding — never a 5xx.
    let (status, body) = fixture
        .invoke(
            "produce.qc",
            json!({"jobs": [Uuid::nil()], "requirements": {}}),
        )
        .await;
    assert_eq!(status, 200, "produce.qc missing job: {body}");
    assert_eq!(body["output"]["verdict"], "fail", "{body}");
    assert_eq!(
        body["output"]["findings"][0]["code"], "evidence_unavailable",
        "{body}"
    );

    // ── delivery: one export manifest document, with its first revision ──────────────────
    let source = fixture.seed_document().await;
    let (status, body) = fixture
        .invoke(
            "produce.deliver",
            json!({"documents": [source], "title": "M5V phase probe"}),
        )
        .await;
    assert_eq!(status, 200, "produce.deliver: {body}");
    let manifest_id: Uuid = body["output"]["manifest_document_id"]
        .as_str()
        .expect("manifest id")
        .parse()
        .expect("manifest id is a uuid");
    let (stored, revisions) = fixture.manifest_body_and_revisions(manifest_id).await;
    assert_eq!(revisions, 1, "the manifest has its created revision");
    let manifest: Value = serde_json::from_str(&stored).expect("manifest body is JSON");
    assert_eq!(manifest["schema"], "conveyor.delivery/1");
    assert_eq!(manifest["entries"][0]["document_id"], source.to_string());
    assert_eq!(manifest["entries"][0]["content_type"], "video/mp4");

    // ── the committed blueprints resolve every row: S9's six and S11's nine ──────────────
    let names = conveyor_actions::registry().names();
    let loaded = conveyor_produce::manifest::load_all(&names).expect("the blueprints load");
    assert_eq!(loaded.unresolved.len(), 0, "{:?}", loaded.unresolved);
    for key in ["generic", "action_reel", "promo"] {
        assert_eq!(
            phase_action(&loaded.blueprints, key, "source_ingest"),
            "webscraper.scrape_bulk",
            "{key}"
        );
        assert_eq!(
            phase_action(&loaded.blueprints, key, "asset_search"),
            "media_discovery.search",
            "{key}"
        );
    }
    for key in ["web_design", "web_design_v2"] {
        assert_eq!(
            phase_action(&loaded.blueprints, key, "deliver"),
            "produce.deliver",
            "{key}"
        );
        assert_eq!(
            phase_action(&loaded.blueprints, key, "redesign"),
            "produce.redesign",
            "{key}"
        );
    }
    // S11's analysis family, as the website blueprints name it.
    assert_eq!(
        phase_action(&loaded.blueprints, "app_review", "inspect"),
        "analyse.inspect"
    );
    assert_eq!(
        phase_action(&loaded.blueprints, "app_review", "analyse"),
        "analyse.assess"
    );
    for key in ["cro_audit", "growth_bundle", "seo_audit", "website_review"] {
        assert_eq!(
            phase_action(&loaded.blueprints, key, "analyse"),
            "analyse.assess",
            "{key}"
        );
    }
    assert_eq!(
        phase_action(&loaded.blueprints, "audit_video", "extract_frames"),
        "analyse.extract_frames"
    );
}
