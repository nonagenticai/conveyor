//! R15-B of the research capability (conveyor#3423): `research.repo_capture` — the composite
//! that materialises `research.repo_snapshot` / `research.repo_read` into one hash-pinned
//! `document` + `research_source` + `research_evidence` per matched file.
//!
//! `cargo test -p conveyor-actions --test integration research_repo_capture`.
//!
//! @verify=R15.2 `research.repo_capture` snapshots a branch, reads each matched file at the
//! pinned commit inside the existing `docs/` allow-list and writes one document, source and
//! evidence per file with the commit/path/blob locator and rights snapshot; a path outside the
//! allow-list, or a protocol version of another project, is refused with a typed 422.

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

const TOKEN: &str = "dev:alice";
/// A full 40-hex commit SHA: `repo_read` refuses anything shorter (a branch is a moving ref).
const COMMIT: &str = "a1b2c3d4e5f60718293a4b5c6d7e8f9012345678";

/// One test at a time: `CONVEYOR_GITHUB_API_BASE` is process-global.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

type FileTable = Arc<StdMutex<Vec<(&'static str, &'static [u8])>>>;

#[derive(Clone)]
struct Stub {
    files: FileTable,
}

async fn stub_handler(State(stub): State<Stub>, request: axum::extract::Request) -> Response {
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
                    {"path": "docs/guide.md", "type": "blob", "sha": "blob-guide"},
                    {"path": "src/main.rs", "type": "blob", "sha": "blob-main"}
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

struct Fixture {
    pg: support::Pg,
    seeded: support::Seeded,
    running: support::Running,
}

impl Fixture {
    async fn new(slug: &str) -> Fixture {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, slug, "alice", "Alice").await;
        let stub = Stub {
            files: Arc::new(StdMutex::new(vec![
                ("docs/blog/sources.toml", b"# sources\n".as_slice()),
                ("docs/guide.md", b"# guide\n".as_slice()),
            ])),
        };
        let app = Router::new().fallback(stub_handler).with_state(stub);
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
        Fixture {
            pg,
            seeded,
            running,
        }
    }

    async fn invoke(&self, action: &str, input: Value) -> (u16, Value) {
        self.running
            .invoke(action, TOKEN, input, None, None, None)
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

/// @verify=R15.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn repo_capture_materialises_docs_evidence_and_refuses_outside_paths() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new("research-repo-capture").await;
    let project = fixture.seed_project("repo-capture").await;
    let other_project = fixture.seed_project("other-project").await;
    let version = fixture.seed_protocol_version(project, "repo-capture").await;
    let other_version = fixture
        .seed_protocol_version(other_project, "other-project")
        .await;

    // A path outside the docs/ allow-list is refused before any read.
    let (status, body) = fixture
        .invoke(
            "research.repo_capture",
            json!({
                "project_id": project,
                "protocol_version_id": version,
                "repo": "o/r",
                "paths": ["src/main.rs"]
            }),
        )
        .await;
    assert_eq!(status, 422, "a path outside docs/ is refused: {body}");
    assert!(
        body.to_string().contains("invalid_value"),
        "the refusal names the invalid value: {body}"
    );

    // A protocol version of another project is refused.
    let (status, body) = fixture
        .invoke(
            "research.repo_capture",
            json!({
                "project_id": project,
                "protocol_version_id": other_version,
                "repo": "o/r"
            }),
        )
        .await;
    assert_eq!(
        status, 422,
        "a protocol version of another project is refused: {body}"
    );

    // R16-B: empty paths match the whole docs/ allow-list subtree (docs/**); src/main.rs is
    // still never matched or read.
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
    assert_eq!(status, 200, "research.repo_capture: {body}");
    let out = output(&body);
    assert_eq!(out["status"], "captured", "{out}");
    assert_eq!(out["commit"], COMMIT);
    assert_eq!(out["count"], 2, "the whole docs/ subtree materialises");
    let entries = out["entries"].as_array().expect("entries");
    assert_eq!(entries.len(), 2);
    assert!(
        entries.iter().any(|entry| entry["path"] == "docs/guide.md"),
        "a docs/ path outside the six blog registers is matched by default: {entries:?}"
    );
    let sources_entry = entries
        .iter()
        .find(|entry| entry["path"] == "docs/blog/sources.toml")
        .expect("the sources register is captured");
    assert_eq!(
        sources_entry["locator"],
        format!("{COMMIT}:docs/blog/sources.toml")
    );
    let evidence_id = sources_entry["evidence_id"]
        .as_str()
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .expect("evidence id");
    let document_id = sources_entry["document_id"]
        .as_str()
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .expect("document id");

    // The evidence reads back with the pinned document hash and the default rights snapshot.
    let (status, body) = fixture
        .invoke("research.evidence_get", json!({"evidence_id": evidence_id}))
        .await;
    assert_eq!(status, 200, "the captured evidence reads: {body}");
    let evidence = output(&body);
    assert_eq!(evidence["document_id"], json!(document_id));
    assert_eq!(
        evidence["locator"],
        format!("{COMMIT}:docs/blog/sources.toml")
    );
    assert_eq!(evidence["selector"]["path"], "docs/blog/sources.toml");
    assert_eq!(evidence["selector"]["commit"], COMMIT);
    assert_eq!(evidence["rights"]["default_display"], "internal");
    assert_eq!(evidence["rights"]["export"], true);

    // Explicit paths keep their exact-pattern behaviour (one named register only).
    let (status, body) = fixture
        .invoke(
            "research.repo_capture",
            json!({
                "project_id": project,
                "protocol_version_id": version,
                "repo": "o/r",
                "paths": ["docs/blog/sources.toml"]
            }),
        )
        .await;
    assert_eq!(status, 200, "explicit-path repo_capture: {body}");
    let explicit = output(&body);
    assert_eq!(
        explicit["count"], 1,
        "only the named path matches: {explicit}"
    );
    assert_eq!(
        explicit["entries"][0]["path"], "docs/blog/sources.toml",
        "{explicit}"
    );

    // A repo that resolves no branch is a typed absence, not an error or an empty capture.
    let (status, body) = fixture
        .invoke(
            "research.repo_capture",
            json!({
                "project_id": project,
                "protocol_version_id": version,
                "repo": "o/r",
                "ref_name": "missing-branch"
            }),
        )
        .await;
    assert_eq!(status, 200, "an unknown branch is a typed absence: {body}");
    assert_eq!(output(&body)["status"], "unavailable", "{body}");
}

/// Create a research profile, activate its version and pin the project to it.
async fn pin_profile(fixture: &Fixture, project: Uuid, key: &str, definition: Value) {
    let (status, body) = fixture
        .invoke(
            "research.profile_create",
            json!({"key": key, "name": format!("R17 profile {key}")}),
        )
        .await;
    assert_eq!(status, 201, "profile_create {key}: {body}");
    let profile_id = output(&body)["id"].as_str().expect("profile id").to_owned();
    let (status, body) = fixture
        .invoke(
            "research.profile_version",
            json!({"profile_id": profile_id, "definition": definition}),
        )
        .await;
    assert_eq!(status, 201, "profile_version {key}: {body}");
    let version_id = output(&body)["id"].as_str().expect("version id").to_owned();
    let (status, body) = fixture
        .invoke(
            "research.profile_activate",
            json!({"version_id": version_id}),
        )
        .await;
    assert_eq!(status, 200, "profile_activate {key}: {body}");
    let (status, body) = fixture
        .invoke(
            "research.profile_pin",
            json!({"project_id": project, "version_id": version_id}),
        )
        .await;
    assert_eq!(status, 200, "profile_pin {key}: {body}");
}

/// @verify=R17.2 a repository capture is typed `repo`, held to the pinned profile's
/// `source_kinds` vocabulary, inherits the profile's rights defaults and refuses a `store: false`
/// snapshot before any row is written.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn repo_capture_honours_the_pinned_profile_kind_and_rights() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new("research-repo-capture-profile").await;
    let project = fixture.seed_project("repo-capture-profile").await;
    let version = fixture
        .seed_protocol_version(project, "repo-capture-profile")
        .await;

    // The legacy un-pinned default path stays (no profile: kind `repo` is in the global union).
    // A profile that allows `repo` and forbids export frames the captured source and evidence.
    pin_profile(
        &fixture,
        project,
        "r17-repo-allowed",
        json!({
            "field": "custom",
            "source_kinds": ["repo"],
            "rights": {
                "default_display": "internal",
                "store": true,
                "process": true,
                "export": false,
                "redistribute": false
            }
        }),
    )
    .await;
    let (status, body) = fixture
        .invoke(
            "research.repo_capture",
            json!({
                "project_id": project,
                "protocol_version_id": version,
                "repo": "o/r",
                "paths": ["docs/blog/sources.toml"]
            }),
        )
        .await;
    assert_eq!(status, 200, "pinned repo-allowed capture: {body}");
    let entries = output(&body)["entries"].as_array().expect("entries");
    let source_id = entries[0]["source_id"]
        .as_str()
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .expect("source id");
    let kind: String =
        sqlx::query_scalar("SELECT kind FROM research_source WHERE tenant_id = $1 AND id = $2")
            .bind(fixture.seeded.tenant_id)
            .bind(source_id)
            .fetch_one(&fixture.pg.super_pool)
            .await
            .expect("the captured source kind");
    assert_eq!(kind, "repo", "repo captures are typed `repo`");
    let evidence_id = entries[0]["evidence_id"]
        .as_str()
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .expect("evidence id");
    let (status, body) = fixture
        .invoke("research.evidence_get", json!({"evidence_id": evidence_id}))
        .await;
    assert_eq!(status, 200, "evidence_get: {body}");
    assert_eq!(
        output(&body)["rights"]["export"],
        json!(false),
        "the pinned profile's rights default frames the capture: {body}"
    );

    // A profile that does not declare `repo` refuses the capture.
    let project_no_repo = fixture.seed_project("repo-capture-no-repo").await;
    let version_no_repo = fixture
        .seed_protocol_version(project_no_repo, "repo-capture-no-repo")
        .await;
    pin_profile(
        &fixture,
        project_no_repo,
        "r17-repo-forbidden",
        json!({"field": "custom", "source_kinds": ["paper"]}),
    )
    .await;
    let (status, body) = fixture
        .invoke(
            "research.repo_capture",
            json!({
                "project_id": project_no_repo,
                "protocol_version_id": version_no_repo,
                "repo": "o/r",
                "paths": ["docs/blog/sources.toml"]
            }),
        )
        .await;
    assert_eq!(
        status, 422,
        "a profile without the repo source kind refuses the capture: {body}"
    );
    assert_eq!(body["errors"][0]["code"], json!("invalid_value"), "{body}");

    // A profile whose rights deny storage refuses the capture with 409 rights_denied.
    let project_no_store = fixture.seed_project("repo-capture-no-store").await;
    let version_no_store = fixture
        .seed_protocol_version(project_no_store, "repo-capture-no-store")
        .await;
    pin_profile(
        &fixture,
        project_no_store,
        "r17-repo-no-store",
        json!({
            "field": "custom",
            "source_kinds": ["repo"],
            "rights": {
                "default_display": "internal",
                "store": false,
                "process": false,
                "export": false,
                "redistribute": false
            }
        }),
    )
    .await;
    let (status, body) = fixture
        .invoke(
            "research.repo_capture",
            json!({
                "project_id": project_no_store,
                "protocol_version_id": version_no_store,
                "repo": "o/r",
                "paths": ["docs/blog/sources.toml"]
            }),
        )
        .await;
    assert_eq!(
        status, 409,
        "a store: false profile refuses the capture: {body}"
    );
    assert_eq!(body["type"], json!("rights_denied"), "{body}");
}

/// R18-B — the capture never truncates silently: the answer reports the total allow-list
/// matches before the limit, the truncation flag and the omitted paths in snapshot order.
///
/// @verify=R18.2 a repo capture limited to 1 of 2 allow-list matches reports total_matched=2,
/// truncated=true and names the omitted path (the disallowed `src/` path is never counted).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn repo_capture_reports_truncation_and_omitted_paths() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new("research-repo-capture-limit").await;
    let project = fixture.seed_project("repo-capture-limit").await;
    let version = fixture
        .seed_protocol_version(project, "repo-capture-limit")
        .await;
    let (status, body) = fixture
        .invoke(
            "research.repo_capture",
            json!({
                "project_id": project,
                "protocol_version_id": version,
                "repo": "o/r",
                "limit": 1
            }),
        )
        .await;
    assert_eq!(status, 200, "limited capture: {body}");
    let out = output(&body);
    assert_eq!(out["count"], json!(1));
    assert_eq!(out["total_matched"], json!(2));
    assert_eq!(out["truncated"], json!(true));
    assert_eq!(out["omitted_paths"], json!(["docs/guide.md"]));
}
