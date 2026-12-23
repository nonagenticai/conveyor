//! R19-A of the research capability (conveyor#3423): action-layer hardening from the
//! adversarial audit — rights `store: false` enforced on `research.source_resolve` /
//! `research.source_capture`; locator validation before the `research.web_capture` side effect;
//! publication policy read fail-closed; year range checked before the i32 cast; repo capture
//! omission reported instead of silent.
//!
//! `cargo test -p conveyor-actions --test integration research_r19`.
//!
//! @verify=R19.1 `research.source_resolve` and `research.source_capture` refuse rights
//! `{"store": false}` with 409 `rights_denied`; `research.source_capture` refuses an empty
//! locator object with 422 before invoking `research.web_capture`.
//! @verify=R19.2 `research.source_resolve` ignores a discovered publication year outside
//! 1000..=9999 (no i64->i32 wrap) and records the source with no year.
//! @verify=R19.3 `research.repo_capture` lists a matched file whose read fails in
//! `omitted_paths` and reports `truncated: true`; a malformed `publication.role_authorities`
//! entry fails the sign-off decision closed instead of skipping the authority check.

use crate::support;

use std::sync::Arc;
use std::sync::Mutex as StdMutex;

use axum::Router;
use axum::extract::State;
use axum::response::{IntoResponse, Response};
use base64::Engine as _;
use conveyor_domain::compare::content_hash;
use serde_json::{Value, json};
use uuid::Uuid;

const ALICE: &str = "dev:alice";
const DISCOVERY_URL: &str = "CONVEYOR_EXTERNAL_DISCOVERY_URL";
/// A full 40-hex commit SHA: `repo_read` refuses anything shorter.
const COMMIT: &str = "a1b2c3d4e5f60718293a4b5c6d7e8f9012345678";

/// One test at a time: the discovery/github stub URLs are process-global.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

// ── discovery-backed fixture (source_resolve / source_capture) ───────────────────────────────

async fn malformed_year_answer() -> Response {
    (
        axum::http::StatusCode::OK,
        axum::Json(json!({
            "title": "A work with a wrapped year",
            "authors": [{"name": "A. Author"}],
            "year": 4_294_968_296_i64,
            "type": "article",
            "identifiers": {"doi": "10.1000/xyz"}
        })),
    )
        .into_response()
}

struct DiscoveryFixture {
    pg: support::Pg,
    seeded: support::Seeded,
    running: support::Running,
}

impl DiscoveryFixture {
    async fn new(slug: &str) -> DiscoveryFixture {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, slug, "alice", "Alice").await;
        let app = Router::new().route(
            "/api/discovery/papers/read",
            axum::routing::post(malformed_year_answer),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the discovery stub");
        let addr = listener.local_addr().expect("stub addr");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        support::set_env(DISCOVERY_URL, &format!("http://{addr}"));
        let running = support::Running::start(&pg).await;
        DiscoveryFixture {
            pg,
            seeded,
            running,
        }
    }

    async fn invoke(&self, action: &str, input: Value) -> (u16, Value) {
        self.running
            .invoke(action, ALICE, input, None, None, None)
            .await
    }
}

/// @verify=R19.1 a `store: false` rights snapshot refuses `research.source_resolve` and
/// `research.source_capture` with 409 rights_denied before any row is written.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn source_actions_refuse_a_store_false_rights_snapshot() {
    let _serial = SERIAL.lock().await;
    let fixture = DiscoveryFixture::new("research-r19-rights").await;

    let (status, body) = fixture
        .invoke(
            "research.source_resolve",
            json!({
                "identifier": "https://example.org/denied",
                "rights": {"store": false}
            }),
        )
        .await;
    assert_eq!(status, 409, "store:false source_resolve refused: {body}");
    assert_eq!(body["type"], json!("rights_denied"), "{body}");
    let sources: i64 =
        sqlx::query_scalar("SELECT count(*) FROM research_source WHERE tenant_id = $1")
            .bind(fixture.seeded.tenant_id)
            .fetch_one(&fixture.pg.super_pool)
            .await
            .expect("count sources");
    assert_eq!(sources, 0, "no source row was written");

    let hash = "ab".repeat(32);
    let document_id: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, kind, title, content_hash, body)
         VALUES ($1, 'report', 'Store-denied capture', $2, 'one two') RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(&hash)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed the document");
    let (status, body) = fixture
        .invoke(
            "research.source_capture",
            json!({
                "document_id": document_id,
                "locators": [{"page": 1}],
                "rights": {"store": false}
            }),
        )
        .await;
    assert_eq!(status, 409, "store:false source_capture refused: {body}");
    assert_eq!(body["type"], json!("rights_denied"), "{body}");
    let evidence: i64 =
        sqlx::query_scalar("SELECT count(*) FROM research_evidence WHERE tenant_id = $1")
            .bind(fixture.seeded.tenant_id)
            .fetch_one(&fixture.pg.super_pool)
            .await
            .expect("count evidence");
    assert_eq!(evidence, 0, "no evidence row was written");
}

/// @verify=R19.1 an empty locator object is refused 422 before `research.web_capture` is
/// invoked (no document is created) and before any document-path evidence is written.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn source_capture_validates_locators_before_the_capture_side_effect() {
    let _serial = SERIAL.lock().await;
    let fixture = DiscoveryFixture::new("research-r19-locators").await;

    let (status, body) = fixture
        .invoke(
            "research.source_capture",
            json!({
                "url": "https://example.org/a",
                "locators": [{}]
            }),
        )
        .await;
    assert_eq!(
        status, 422,
        "an empty locator is refused before the capture: {body}"
    );
    assert_eq!(body["errors"][0]["field"], json!("locators"), "{body}");
    assert_eq!(body["errors"][0]["code"], json!("invalid_value"), "{body}");
    let documents: i64 = sqlx::query_scalar("SELECT count(*) FROM document WHERE tenant_id = $1")
        .bind(fixture.seeded.tenant_id)
        .fetch_one(&fixture.pg.super_pool)
        .await
        .expect("count documents");
    assert_eq!(documents, 0, "no capture document was created");

    let hash = "cd".repeat(32);
    let document_id: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, kind, title, content_hash, body)
         VALUES ($1, 'report', 'Locator-checked document', $2, 'one two three') RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(&hash)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed the document");
    let (status, body) = fixture
        .invoke(
            "research.source_capture",
            json!({
                "document_id": document_id,
                "locators": [{"page": 1}, {}]
            }),
        )
        .await;
    assert_eq!(
        status, 422,
        "a mixed locator list with an empty object is refused whole: {body}"
    );
    assert_eq!(body["errors"][0]["field"], json!("locators"), "{body}");
    let evidence: i64 =
        sqlx::query_scalar("SELECT count(*) FROM research_evidence WHERE tenant_id = $1")
            .bind(fixture.seeded.tenant_id)
            .fetch_one(&fixture.pg.super_pool)
            .await
            .expect("count evidence");
    assert_eq!(
        evidence, 0,
        "no evidence row was written for a refused locator"
    );
}

/// @verify=R19.2 a discovery year outside 1000..=9999 (4294968296 would wrap to 1000 as i32)
/// is not accepted: the source is registered with no publication year.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn read_discovery_work_ignores_an_out_of_range_year() {
    let _serial = SERIAL.lock().await;
    let fixture = DiscoveryFixture::new("research-r19-year").await;

    let (status, body) = fixture
        .invoke(
            "research.source_resolve",
            json!({"identifier": "doi:10.1000/xyz"}),
        )
        .await;
    assert_eq!(status, 200, "source_resolve: {body}");
    let out = output(&body);
    assert_eq!(out["status"], json!("resolved"), "{body}");
    assert_eq!(
        out["source"]["year"],
        Value::Null,
        "the wrapped year is not recorded: {body}"
    );
    let year: Option<i32> =
        sqlx::query_scalar("SELECT year FROM research_source WHERE tenant_id = $1")
            .bind(fixture.seeded.tenant_id)
            .fetch_one(&fixture.pg.super_pool)
            .await
            .expect("read the source year");
    assert_eq!(year, None, "no wrapped year is stored");
}

// ── github-backed fixture (repo_capture) ───────────────────────────────────────────────────────

type FileTable = Arc<StdMutex<Vec<(&'static str, &'static [u8])>>>;

#[derive(Clone)]
struct RepoStub {
    files: FileTable,
}

async fn repo_stub(State(stub): State<RepoStub>, request: axum::extract::Request) -> Response {
    let path = request.uri().path().to_owned();
    let (status, body) = match path.as_str() {
        "/repos/o/r/git/ref/heads/main" => {
            (200, json!({"object": {"sha": COMMIT, "type": "commit"}}))
        }
        p if p == format!("/repos/o/r/git/commits/{COMMIT}") => {
            (200, json!({"tree": {"sha": "tree-1"}}))
        }
        "/repos/o/r/git/trees/tree-1" => (
            200,
            json!({
                "truncated": false,
                "tree": [
                    {"path": "docs/blog/sources.toml", "type": "blob", "sha": "blob-sources"},
                    {"path": "docs/guide.md", "type": "blob", "sha": "blob-guide"}
                ]
            }),
        ),
        p if p.starts_with("/repos/o/r/contents/") => {
            let file_path = p.trim_start_matches("/repos/o/r/contents/");
            let guard = stub.files.lock().expect("stub files");
            if let Some((_, bytes)) = guard.iter().find(|(candidate, _)| *candidate == file_path) {
                let content = base64::engine::general_purpose::STANDARD.encode(bytes);
                (
                    200,
                    json!({
                        "type": "file",
                        "path": file_path,
                        "sha": format!("blob-{}", file_path.replace('/', "-")),
                        "encoding": "base64",
                        "content": content,
                    }),
                )
            } else {
                (404, json!({"message": "Not Found"}))
            }
        }
        _ => (404, json!({"message": "no stub route", "path": path})),
    };
    (
        axum::http::StatusCode::from_u16(status).expect("status"),
        axum::Json(body),
    )
        .into_response()
}

struct RepoFixture {
    pg: support::Pg,
    seeded: support::Seeded,
    running: support::Running,
}

impl RepoFixture {
    async fn new(slug: &str) -> RepoFixture {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, slug, "alice", "Alice").await;
        let stub = RepoStub {
            // `docs/guide.md` is listed by the tree but its content read returns 404.
            files: Arc::new(StdMutex::new(vec![(
                "docs/blog/sources.toml",
                b"# sources\n".as_slice(),
            )])),
        };
        let app = Router::new().fallback(repo_stub).with_state(stub);
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind github stub");
        let addr = listener.local_addr().expect("addr");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        support::set_env("CONVEYOR_GITHUB_API_BASE", &format!("http://{addr}"));
        let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
            .await
            .expect("scoped tx");
        conveyor_store::secret::create_secret_tx(
            &mut tx,
            seeded.tenant,
            "github.token",
            b"test-github-token",
            "tenant",
        )
        .await
        .expect("seal the github token");
        tx.commit().await.expect("commit secret");
        let running = support::Running::start(&pg).await;
        RepoFixture {
            pg,
            seeded,
            running,
        }
    }

    async fn invoke(&self, action: &str, input: Value) -> (u16, Value) {
        self.running
            .invoke(action, ALICE, input, None, None, None)
            .await
    }

    async fn seed_project(&self, key: &str) -> Uuid {
        let programme: Uuid = sqlx::query_scalar(
            "INSERT INTO programme (tenant_id, name) VALUES ($1, $2) RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .bind(format!("Programme {key}"))
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("seed programme");
        sqlx::query_scalar(
            "INSERT INTO project (tenant_id, key, name, programme_id)
             VALUES ($1, $2, 'Research project', $3) RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .bind(key)
        .bind(programme)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("seed project")
    }

    async fn seed_protocol_version(&self, project: Uuid, key: &str) -> Uuid {
        let protocol_id: Uuid = sqlx::query_scalar(
            "INSERT INTO research_protocol (tenant_id, key, title, project_id)
             VALUES ($1, $2, 'Research protocol', $3) RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .bind(key)
        .bind(project)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("seed protocol");
        let definition = json!({"question": "Does the repository document the claim?"});
        sqlx::query_scalar(
            "INSERT INTO research_protocol_version
                 (tenant_id, protocol_id, version_no, definition, content_hash, status)
             VALUES ($1, $2, 1, $3, $4, 'draft') RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .bind(protocol_id)
        .bind(&definition)
        .bind(content_hash(&definition))
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("seed protocol version")
    }
}

/// @verify=R19.3 a matched file whose read fails is reported in `omitted_paths` and the
/// capture reports `truncated: true` instead of omitting it silently.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn repo_capture_reports_a_failed_read_as_omitted() {
    let _serial = SERIAL.lock().await;
    let fixture = RepoFixture::new("research-r19-repo-capture").await;
    let project = fixture.seed_project("repo-capture-r19").await;
    let version = fixture
        .seed_protocol_version(project, "repo-capture-r19")
        .await;

    let (status, body) = fixture
        .invoke(
            "research.repo_capture",
            json!({
                "project_id": project,
                "protocol_version_id": version,
                "repo": "o/r"
            }),
        )
        .await;
    assert_eq!(status, 200, "repo_capture: {body}");
    let out = output(&body);
    assert_eq!(out["status"], "captured", "{out}");
    assert_eq!(out["count"], 1, "the readable file materialises: {out}");
    assert_eq!(out["total_matched"], 2, "both docs/ files matched: {out}");
    assert_eq!(
        out["truncated"],
        json!(true),
        "an omitted matched file sets truncated: {out}"
    );
    assert_eq!(
        out["omitted_paths"],
        json!(["docs/guide.md"]),
        "the failed read is named in omitted_paths: {out}"
    );
    assert_eq!(
        out["entries"].as_array().expect("entries").len(),
        1,
        "{out}"
    );
}

// ── activation-backed fixture (output sign-off decision) ─────────────────────────────────────

struct ActivationFixture {
    pg: support::Pg,
    seeded: support::Seeded,
    project_id: Uuid,
    protocol_version_id: Uuid,
    running: support::Running,
}

impl ActivationFixture {
    async fn new_for(consumer: &str) -> ActivationFixture {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
        conveyor_store::seed_organisation::seed_research_activation(
            &pg.super_pool,
            "dev-a",
            consumer,
        )
        .await
        .expect("activate the research consumer");
        let project_key = format!("research-{consumer}");
        let project_id: Uuid =
            sqlx::query_scalar("SELECT id FROM project WHERE tenant_id = $1 AND key = $2")
                .bind(seeded.tenant_id)
                .bind(&project_key)
                .fetch_one(&pg.super_pool)
                .await
                .expect("the starter research project");
        let protocol_key = format!("research-{consumer}-protocol");
        let protocol_version_id: Uuid = sqlx::query_scalar(
            "SELECT v.id FROM research_protocol_version v
               JOIN research_protocol p ON p.tenant_id = v.tenant_id AND p.id = v.protocol_id
              WHERE v.tenant_id = $1 AND p.key = $2
              ORDER BY v.version_no ASC LIMIT 1",
        )
        .bind(seeded.tenant_id)
        .bind(&protocol_key)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the starter protocol version");
        let running = support::Running::start(&pg).await;
        ActivationFixture {
            pg,
            seeded,
            project_id,
            protocol_version_id,
            running,
        }
    }

    async fn invoke(&self, action: &str, input: Value) -> (u16, Value) {
        self.running
            .invoke(action, ALICE, input, None, None, None)
            .await
    }
}

/// Seed one compiled research output row under `project_id` / `protocol_version_id`.
async fn seed_compiled_output(
    pg: &support::Pg,
    tenant: Uuid,
    project_id: Uuid,
    protocol_version_id: Uuid,
    key: &str,
) -> (Uuid, String) {
    let document_id: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, title, content_hash)
         VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(tenant)
    .bind(format!("Output artifact {key}"))
    .bind(content_hash(&json!({"artifact": key})))
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed output document");
    let asset_id: Uuid = sqlx::query_scalar(
        "INSERT INTO governed_asset (tenant_id, kind, key, title)
         VALUES ($1, 'publication', $2, 'Published research output') RETURNING id",
    )
    .bind(tenant)
    .bind(key)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed governed asset");
    let snapshot = json!({"schema": "conveyor.research.output_snapshot/1", "key": key});
    let snapshot_hash = content_hash(&snapshot);
    let artifact_hash = content_hash(&json!({"artifact": key}));
    let documents = json!({
        "json": {"document_id": document_id, "content_hash": artifact_hash},
        "html": {"document_id": document_id, "content_hash": artifact_hash},
        "csv": {"document_id": document_id, "content_hash": artifact_hash},
    });
    let manifest = json!({
        "schema": "conveyor.research.output_manifest/1",
        "snapshot_hash": snapshot_hash,
        "artifact_hash": artifact_hash,
        "documents": {"json": artifact_hash, "html": artifact_hash, "csv": artifact_hash},
    });
    let manifest_hash = content_hash(&manifest);
    let output_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_output
             (tenant_id, project_id, protocol_version_id, snapshot, snapshot_hash,
              template_name, status, documents, artifact_hash, manifest, manifest_hash,
              governed_asset_id, created_by_kind)
         VALUES ($1, $2, $3, $4, $5, 'default', 'compiled', $6, $7, $8, $9, $10, 'user')
         RETURNING id",
    )
    .bind(tenant)
    .bind(project_id)
    .bind(protocol_version_id)
    .bind(&snapshot)
    .bind(&snapshot_hash)
    .bind(&documents)
    .bind(&artifact_hash)
    .bind(&manifest)
    .bind(&manifest_hash)
    .bind(asset_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed compiled output");
    (output_id, artifact_hash)
}

/// @verify=R19.3 a present-but-malformed `publication.role_authorities` entry makes the
/// sign-off decision fail closed (422 invalid_value) instead of skipping the authority check.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn malformed_publication_role_authorities_fails_the_signoff_closed() {
    let _serial = SERIAL.lock().await;
    let fixture = ActivationFixture::new_for("ahtapol").await;
    let tenant = fixture.seeded.tenant_id;

    // A new profile pinned to a version whose `role_authorities.clinical` is not an action name
    // (seeded directly: a malformed definition is refused at create time, so this is drift).
    let (status, body) = fixture
        .invoke(
            "research.profile_create",
            json!({"key": "malformed-publication", "name": "Malformed publication"}),
        )
        .await;
    assert_eq!(status, 201, "profile_create: {body}");
    let profile_id: Uuid = output(&body)["id"]
        .as_str()
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .expect("profile id");
    let definition = json!({
        "publication": {
            "dual_control": false,
            "signoff": ["clinical"],
            "role_authorities": {"clinical": 42}
        }
    });
    let version_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_profile_version
             (tenant_id, profile_id, version_no, definition, content_hash, status,
              activated_by, activated_at)
         VALUES ($1, $2, 1, $3, $4, 'active', $5, now()) RETURNING id",
    )
    .bind(tenant)
    .bind(profile_id)
    .bind(&definition)
    .bind(content_hash(&definition))
    .bind(fixture.seeded.user_id)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed the malformed profile version");
    let (status, body) = fixture
        .invoke(
            "research.profile_pin",
            json!({"project_id": fixture.project_id, "version_id": version_id}),
        )
        .await;
    assert_eq!(status, 200, "profile_pin: {body}");

    let (output_id, artifact_hash) = seed_compiled_output(
        &fixture.pg,
        tenant,
        fixture.project_id,
        fixture.protocol_version_id,
        "r19-malformed",
    )
    .await;
    let approval_id: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status, meta)
         VALUES ($1, 'research.output.signoff', 'signoff', 'pending',
                 jsonb_build_object('target', 'research_output/' || $2::text,
                                    'role', 'clinical', 'artifact_hash', $3))
         RETURNING id",
    )
    .bind(tenant)
    .bind(output_id)
    .bind(&artifact_hash)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed the pending sign-off approval");

    let (status, body) = fixture
        .running
        .invoke(
            "approvals.decide",
            "dev:reviewer",
            json!({"approval_id": approval_id, "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 422,
        "malformed publication policy fails closed: {body}"
    );
    assert_eq!(body["type"], json!("invalid_value"), "{body}");
    assert!(
        body.to_string().contains("role_authorities"),
        "the refusal names the malformed block: {body}"
    );
    let status_col: String =
        sqlx::query_scalar("SELECT status FROM approval WHERE tenant_id = $1 AND id = $2")
            .bind(tenant)
            .bind(approval_id)
            .fetch_one(&fixture.pg.super_pool)
            .await
            .expect("read approval status");
    assert_eq!(status_col, "pending", "the approval was not decided");
}
