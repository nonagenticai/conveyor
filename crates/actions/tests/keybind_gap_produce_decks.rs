//! Gap-unit key binding tests (#3410 gap units, gap unit #3413 — produce blueprints, film
//! package, decks and themes).
//!
//! Every unbound closed-unit scenario key of the four reopened closed issues carries a literal
//! `@verify=<KEY>` tag on a dedicated test authored here:
//!
//! * #2064 — `PRB.3.1`: the walk's Studio lists every pane the console's PANES table declares and
//!   opens the captions pane.
//! * #2741 — `PKG-1.1`..`PKG-3.2`: the film-package scenarios, exercised through the superseding
//!   public surfaces (`produce.package`, `produce.scene_plan`, `media.verify_recording`).
//! * #2742 — `DECK-TH.5.1`: the registry and documentation mirrors carry the changed deck schemas.
//! * #2743 — `DT.P3.1`: `analyse.design_tokens` is on every registry mirror.
//!
//! No existing successor test was edited or tagged (strict owner ruling 2026-12-22).
//!
//! `cargo test -p conveyor-actions --test integration keybind_gap_produce_decks`.

use crate::support;

use std::path::{Path, PathBuf};
use std::process::Command;

use base64::Engine as _;
use conveyor_actions::integrations::objects::Objects;
use conveyor_actions::{ActionError, Authority, InvokeRequest};
use conveyor_auth::Role;
use conveyor_store::begin_scoped;
use conveyor_store::document::{NewDocument, create_document_tx};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";
const DEPLOYED_SHA: &str = "0123456789abcdef0123456789abcdef01234567";
const VERIFY_ACTION: &str = "media.verify_recording";

// ── shared helpers ──────────────────────────────────────────────────────────────────────────

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("the repository root")
}

fn read_repo(relative: &str) -> String {
    let path = repo_root().join(relative);
    std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("read {}: {error}", path.display()))
}

fn read_repo_json(relative: &str) -> Value {
    serde_json::from_str(&read_repo(relative))
        .unwrap_or_else(|error| panic!("parse {relative}: {error}"))
}

/// The design-pack coverage index (`docs/design/data/coverage.json`) is a build output: a clean
/// checkout (the checks-shard job) carries no built pack. Derive it from the tracked sources with
/// the same generator the design-pack build runs, serializing concurrent test processes on a
/// lock file.
fn design_pack_coverage() -> String {
    let root = repo_root();
    let path = root.join("docs/design/data/coverage.json");
    if !path.is_file() {
        let lock = root.join("docs/design/data/.coverage-build.lock");
        for _ in 0..1200 {
            match std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&lock)
            {
                Ok(_) => {
                    let output = Command::new("python3")
                        .args(["-I", "scripts/build-coverage.py"])
                        .current_dir(&root)
                        .output()
                        .expect("run scripts/build-coverage.py");
                    let _ = std::fs::remove_file(&lock);
                    assert!(
                        output.status.success(),
                        "scripts/build-coverage.py exited {:?}\nstdout:\n{}\nstderr:\n{}",
                        output.status.code(),
                        String::from_utf8_lossy(&output.stdout),
                        String::from_utf8_lossy(&output.stderr)
                    );
                    break;
                }
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                    if path.is_file() {
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(50));
                }
                Err(error) => panic!("lock {}: {error}", lock.display()),
            }
        }
    }
    // Another process may be mid-write when the file first appears; retry the parse briefly.
    for _ in 0..100 {
        if let Ok(text) = std::fs::read_to_string(&path)
            && serde_json::from_str::<Value>(&text).is_ok()
        {
            return text;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    panic!("docs/design/data/coverage.json was not written by scripts/build-coverage.py");
}

/// The snapshot-derived design-pack config exists only when a design pack is installed; a clean
/// checks-shard checkout carries tracked inputs only, so the tracked mirrors are authoritative
/// there and the snapshot mirror is asserted when the pack is present.
fn design_pack_config() -> Option<String> {
    std::fs::read_to_string(repo_root().join("docs/design/data/config.json")).ok()
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn encode_base64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

fn decode_base64(text: &str) -> Vec<u8> {
    base64::engine::general_purpose::STANDARD
        .decode(text.trim())
        .expect("standard padded base64")
}

fn png_bytes() -> Vec<u8> {
    decode_base64(
        "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNkYAAAAAYAAjCB0C8AAAAASUVORK5CYII=",
    )
}

fn tiny_mp4() -> Vec<u8> {
    let mut bytes = vec![0x00, 0x00, 0x00, 0x18];
    bytes.extend_from_slice(b"ftypisom");
    bytes.extend_from_slice(&[0x00, 0x00, 0x02, 0x00]);
    bytes
}

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

async fn upload(
    running: &support::Running,
    title: &str,
    content_type: &str,
    bytes: &[u8],
) -> String {
    let (status, body) = running
        .invoke(
            "documents.create",
            TOKEN,
            json!({
                "title": title,
                "content_type": content_type,
                "content_base64": encode_base64(bytes),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "documents.create {title}: {body}");
    output(&body)["id"]
        .as_str()
        .unwrap_or_else(|| panic!("document id in {body}"))
        .to_owned()
}

async fn document_get(running: &support::Running, id: &str) -> Value {
    let (status, body) = running
        .invoke("documents.get", TOKEN, json!({"id": id}), None, None, None)
        .await;
    assert_eq!(status, 200, "documents.get {id}: {body}");
    output(&body).clone()
}

async fn download_bytes(running: &support::Running, id: &str) -> Vec<u8> {
    let (status, body) = running
        .invoke(
            "documents.download",
            TOKEN,
            json!({"id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "documents.download {id}: {body}");
    decode_base64(
        output(&body)["content_base64"]
            .as_str()
            .unwrap_or_else(|| panic!("content_base64 in {body}")),
    )
}

// ── #2064 PRB.3.1 — the walk Studio lists every console pane and opens captions ────────────

fn next_quoted(text: &str, cursor: &mut usize) -> Option<String> {
    let bytes = text.as_bytes();
    let mut index = *cursor;
    while index < bytes.len() {
        if bytes[index] == b'"' {
            let start = index + 1;
            let mut end = start;
            while end < bytes.len() && bytes[end] != b'"' {
                end += 1;
            }
            if end >= bytes.len() {
                return None;
            }
            *cursor = end + 1;
            return Some(text[start..end].to_owned());
        }
        index += 1;
    }
    *cursor = index;
    None
}

/// Parse the PANES table (`(slug, label, &[actions])` in Rust or `[slug, label, [actions]]` in
/// JS) into its entries, in declaration order.
fn parse_panes(table: &str, entry_open: u8) -> Vec<(String, String, Vec<String>)> {
    let bytes = table.as_bytes();
    let mut panes = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] != entry_open {
            index += 1;
            continue;
        }
        let mut cursor = index + 1;
        while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() {
            cursor += 1;
        }
        if cursor >= bytes.len() || bytes[cursor] != b'"' {
            index += 1;
            continue;
        }
        let slug = next_quoted(table, &mut cursor).expect("pane slug");
        let label = next_quoted(table, &mut cursor).expect("pane label");
        while cursor < bytes.len() && bytes[cursor] != b'[' {
            cursor += 1;
        }
        assert!(cursor < bytes.len(), "pane {slug} has no action list");
        cursor += 1;
        let mut actions = Vec::new();
        loop {
            let mut scan = cursor;
            let mut quote = None;
            while scan < bytes.len() && bytes[scan] != b']' {
                if bytes[scan] == b'"' {
                    quote = Some(scan);
                    break;
                }
                scan += 1;
            }
            match quote {
                Some(start) => {
                    cursor = start;
                    actions.push(next_quoted(table, &mut cursor).expect("pane action"));
                }
                None => {
                    while cursor < bytes.len() && bytes[cursor] != b']' {
                        cursor += 1;
                    }
                    cursor += 1;
                    break;
                }
            }
        }
        panes.push((slug, label, actions));
        index = cursor;
    }
    panes
}

fn shell_panes(source: &str) -> Vec<(String, String, Vec<String>)> {
    let start = source
        .find("pub const PANES")
        .expect("the console declares PANES");
    let rest = &source[start..];
    let open = rest.find("= [").expect("the PANES initializer") + 3;
    let body = &rest[open..];
    let close = body.find("];").expect("the PANES terminator");
    parse_panes(&body[..close], b'(')
}

fn walk_panes(source: &str) -> Vec<(String, String, Vec<String>)> {
    let start = source
        .find("const PANES = [")
        .expect("the walk declares PANES");
    let rest = &source[start..];
    let open = rest.find('[').expect("the PANES initializer") + 1;
    let body = &rest[open..];
    let close = body.find("];").expect("the PANES terminator");
    parse_panes(&body[..close], b'[')
}

/// PRB.3.1 — the game client's Studio lists every pane the console's PANES table declares (a
/// manifest granting `media.captions`, `music.list` and `review.inbox` reaches the captions,
/// music and reviews panes) and `/studio/captions` opens the captions pane.
// @verify=PRB.3.1
#[test]
fn prb_3_1_walk_studio_lists_console_panes_and_opens_captions() {
    let console_source = read_repo("apps/web/src/screens/studio/shell.rs");
    let walk_source = read_repo("apps/walk/src/destinations/studio.js");

    let console = shell_panes(&console_source);
    let walk = walk_panes(&walk_source);
    assert!(
        console.len() >= 9,
        "the console's Studio declares at least nine panes: {console:?}"
    );
    assert_eq!(
        walk, console,
        "the walk's Studio PANES table mirrors the console's PANES table (slug, label, actions)"
    );

    let captions = console
        .iter()
        .find(|(slug, _, _)| slug == "captions")
        .expect("the captions pane is declared");
    assert_eq!(captions.1, "Captions");
    assert!(
        captions.2.iter().any(|action| action == "media.captions"),
        "the captions pane opens with media.captions: {captions:?}"
    );
    for (slug, action) in [("music", "music.list"), ("reviews", "review.inbox")] {
        let pane = console
            .iter()
            .find(|(candidate, _, _)| candidate == slug)
            .unwrap_or_else(|| panic!("pane {slug} is declared"));
        assert!(
            pane.2.iter().any(|candidate| candidate == action),
            "pane {slug} opens with {action}: {pane:?}"
        );
    }

    // Every pane action is a registered action, so a manifest granting them is meaningful.
    let registry = conveyor_actions::registry();
    for (slug, _, actions) in &console {
        assert!(!actions.is_empty(), "pane {slug} names an opening action");
        for action in actions {
            assert!(
                registry.get(action).is_some(),
                "pane {slug} action {action} is registered"
            );
        }
    }
    for action in ["media.captions", "music.list", "review.inbox"] {
        assert!(
            registry.get(action).is_some(),
            "the granted action {action} is registered"
        );
    }

    // The walk destination renders the overview table over PANES, marks ungranted panes
    // unavailable, and routes `/studio/:tool` to the pane whose h1 is its PANES label.
    assert!(
        walk_source.contains(r#""data-testid": "studio-overview""#),
        "the overview renders its PANES table"
    );
    assert!(
        walk_source.contains(r#""data-testid": `studio-tab-${slug}`"#),
        "the overview renders a tab per PANES entry"
    );
    assert!(
        walk_source.contains("(unavailable)"),
        "ungranted panes are marked unavailable"
    );
    assert!(
        walk_source.contains("const tool = ctx.params?.tool ?? \"\""),
        "the destination reads the :tool route parameter"
    );
    assert!(
        walk_source.contains("return tool ? detail(ctx, tool) : list(ctx);"),
        "the overview and pane routes dispatch on :tool"
    );
    assert!(
        walk_source.contains("PANES.find(([slug]) => slug === tool)"),
        "the pane route resolves the pane from PANES"
    );
    assert!(
        walk_source.contains(r#"el("h1", { text: pane ? pane[1] : "Content studio" })"#),
        "the opened pane's h1 is its PANES label (Captions for /studio/captions)"
    );
}

// ── #2741 PKG-1.1..PKG-3.2 — film package manifest, verification and export ─────────────────

/// One film with its per-scene durations, statuses and derived duration.
fn film_with_scenes(key: &str, persona: &str, role: &str, title: &str, durations: &[u32]) -> Value {
    let scenes: Vec<Value> = durations
        .iter()
        .enumerate()
        .map(|(index, seconds)| {
            json!({
                "id": format!("{key}-{}", index + 1),
                "title": format!("Scene {}", index + 1),
                "status": if index % 3 == 0 { "pending" } else { "proven" },
                "duration_seconds": seconds,
            })
        })
        .collect();
    let total: u32 = durations.iter().sum();
    json!({
        "key": key,
        "persona": persona,
        "role": role,
        "title": title,
        "duration_seconds": total,
        "scenes": scenes,
    })
}

struct PackageFixture {
    pg: support::Pg,
    seeded: support::Seeded,
    running: support::Running,
    corpus_doc: String,
}

impl PackageFixture {
    async fn new() -> PackageFixture {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
        conveyor_store::seed::catalogue(&pg.owner)
            .await
            .expect("the catalogue seed");
        let running = support::Running::start(&pg).await;
        let corpus = serde_json::to_vec(&json!({
            "selectors": [
                {"id": "SEL-1", "status": "proven"},
                {"id": "SEL-2", "status": "proven"},
                {"id": "SEL-3", "status": "proven"},
                {"id": "SEL-4", "status": "pending"}
            ]
        }))
        .expect("selector corpus JSON");
        let corpus_doc = upload(&running, "Selector corpus", "application/json", &corpus).await;
        PackageFixture {
            pg,
            seeded,
            running,
            corpus_doc,
        }
    }

    fn base_input(&self) -> Value {
        json!({
            "name": "demo-package",
            "version": "1.0.0",
            "date": "2026-12-15",
            "target_duration_seconds": 120,
            "live_url": "https://demo.example.com/watch",
            "deployed_sha": DEPLOYED_SHA,
            "selector_totals": {"total": 4, "proven": 3, "pending": 1},
            "selector_corpus_document": self.corpus_doc,
            "films": [{
                "key": "ops",
                "persona": "Operations lead",
                "role": "operator",
                "title": "Operations walkthrough",
                "duration_seconds": 120,
                "scenes": [
                    {"id": "ops-1", "title": "Sign in", "status": "proven", "duration_seconds": 60},
                    {"id": "ops-2", "title": "Confirm receipt", "status": "proven", "duration_seconds": 60}
                ]
            }],
            "file_map": [],
            "shared_files": [],
            "gaps": [],
            "owner_actions": [],
            "consumer_order": [],
            "readiness": {"status": "ready", "reasons": [], "deployed_sha": DEPLOYED_SHA},
            "e2e": {"status": "passed", "checks": [], "notes": "Demo identities only"},
            "next_version": {"title": "Next version", "items": []}
        })
    }

    async fn invoke_package(&self, input: Value) -> (u16, Value) {
        self.running
            .invoke("produce.package", TOKEN, input, None, None, None)
            .await
    }

    async fn document_get(&self, id: &str) -> Value {
        document_get(&self.running, id).await
    }

    async fn document_count(&self) -> i64 {
        sqlx::query_scalar("SELECT count(*) FROM document WHERE tenant_id = $1")
            .bind(self.seeded.tenant_id)
            .fetch_one(&self.pg.super_pool)
            .await
            .expect("count documents")
    }

    async fn package_document_count(&self) -> i64 {
        sqlx::query_scalar(
            "SELECT count(*) FROM document
              WHERE tenant_id = $1
                AND category IN ('package-manifest', 'package-index', 'package-archive', 'delivery-manifest')",
        )
        .bind(self.seeded.tenant_id)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("count package documents")
    }
}

/// PKG-1.1 — the stored manifest lists each film's persona, role and scenes (three films with
/// 8, 6 and 5 scenes whose seconds sum to 75), the file-label to document-id map and the
/// package metadata.
// @verify=PKG-1.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pkg_1_1_film_manifest_lists_scenes_file_references_and_totals() {
    let fixture = PackageFixture::new().await;
    let storyboard = upload(
        &fixture.running,
        "Storyboard",
        "application/json",
        br#"{"film":"storyboard","scenes":[]}"#,
    )
    .await;
    let speech = upload(
        &fixture.running,
        "Speech",
        "text/markdown",
        b"# Speech script\n\nWelcome to the demo.\n",
    )
    .await;
    let shots = upload(
        &fixture.running,
        "Shots",
        "application/json",
        br#"{"shots":["B1","B2"]}"#,
    )
    .await;
    let video = upload(&fixture.running, "Demo video", "video/mp4", &tiny_mp4()).await;

    let mut input = fixture.base_input();
    input["target_duration_seconds"] = json!(75);
    input["films"] = json!([
        film_with_scenes(
            "ops",
            "Operations lead",
            "operator",
            "Operations walkthrough",
            &[4, 4, 4, 4, 4, 4, 3, 3],
        ),
        film_with_scenes(
            "finance",
            "Finance lead",
            "reviewer",
            "Finance review",
            &[5, 4, 4, 4, 4, 4],
        ),
        film_with_scenes(
            "growth",
            "Growth lead",
            "producer",
            "Growth tour",
            &[4, 4, 4, 4, 4],
        ),
    ]);
    input["file_map"] = json!([
        {"path": "assets/storyboard.json", "document_id": storyboard},
        {"path": "assets/speech.md", "document_id": speech},
        {"path": "assets/shots.json", "document_id": shots},
        {"path": "assets/demo.mp4", "document_id": video},
    ]);

    let (status, body) = fixture.invoke_package(input).await;
    assert_eq!(status, 200, "{body}");
    let out = output(&body).clone();
    let manifest_id = out["manifest_document_id"]
        .as_str()
        .unwrap_or_else(|| panic!("manifest id in {out}"));
    let manifest_doc = fixture.document_get(manifest_id).await;
    let manifest: Value = serde_json::from_str(
        manifest_doc["body"]
            .as_str()
            .unwrap_or_else(|| panic!("manifest body in {manifest_doc}")),
    )
    .expect("manifest JSON");

    assert_eq!(manifest["schema"], json!("conveyor.package/1"));
    assert_eq!(manifest["name"], json!("demo-package"));
    assert_eq!(manifest["version"], json!("1.0.0"));
    assert_eq!(manifest["date"], json!("2026-12-15"));
    assert_eq!(manifest["target_duration_seconds"], json!(75));

    let films = manifest["films"].as_array().expect("films array");
    assert_eq!(films.len(), 3, "three films are listed");
    let counts = [8usize, 6, 5];
    let mut scene_seconds_total: u64 = 0;
    for (film, expected_count) in films.iter().zip(counts) {
        let scenes = film["scenes"].as_array().expect("film scenes");
        assert_eq!(scenes.len(), expected_count, "{} scene count", film["key"]);
        let film_seconds: u64 = scenes
            .iter()
            .map(|scene| {
                scene["duration_seconds"]
                    .as_u64()
                    .expect("each scene carries its seconds")
            })
            .sum();
        assert_eq!(
            film_seconds,
            film["duration_seconds"].as_u64().expect("film duration"),
            "{} scenes sum to the film duration",
            film["key"]
        );
        scene_seconds_total += film_seconds;
    }
    assert_eq!(
        scene_seconds_total, 75,
        "the scenes across the three films sum to 75 seconds"
    );
    assert_eq!(films[0]["persona"], json!("Operations lead"));
    assert_eq!(films[0]["role"], json!("operator"));
    assert_eq!(films[1]["persona"], json!("Finance lead"));
    assert_eq!(films[1]["role"], json!("reviewer"));
    assert_eq!(films[2]["persona"], json!("Growth lead"));
    assert_eq!(films[2]["role"], json!("producer"));

    let file_map = manifest["file_map"].as_array().expect("file_map array");
    assert_eq!(file_map.len(), 4);
    for (path, document_id) in [
        ("assets/storyboard.json", storyboard.as_str()),
        ("assets/speech.md", speech.as_str()),
        ("assets/shots.json", shots.as_str()),
        ("assets/demo.mp4", video.as_str()),
    ] {
        let entry = file_map
            .iter()
            .find(|entry| entry["path"] == json!(path))
            .unwrap_or_else(|| panic!("missing file-map entry {path} in {manifest}"));
        assert_eq!(
            entry["document_id"],
            json!(document_id),
            "{path} maps its label to the document id"
        );
        let stored = fixture.document_get(document_id).await;
        assert_eq!(
            entry["content_hash"], stored["content_hash"],
            "{path} records the stored document hash"
        );
    }
}

/// PKG-1.2 — a film whose scenes do not sum to its duration or with duplicate scene ids is
/// refused with a field-scoped code naming the film and scene, and nothing is stored.
///
/// The superseding film-package manifest is `produce.package` (#2748); scene-id uniqueness and
/// the scene-seconds-equal-duration rule are enforced by `produce.scene_plan` (#2746) before any
/// document is written.
// @verify=PKG-1.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pkg_1_2_scene_total_and_duplicate_scene_ids_are_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let mut duplicate = scene_plan_input();
    duplicate["films"][0]["scenes"][1]["id"] = json!("SC-01");
    let error: ActionError = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        scene_plan_request(&seeded, duplicate),
    )
    .await
    .expect_err("a duplicate scene id is refused");
    assert_eq!(error.status, 422, "{error:?}");
    let entry = error
        .errors
        .iter()
        .find(|entry| entry.code == "duplicate_scene_id")
        .unwrap_or_else(|| panic!("no duplicate_scene_id refusal in {:?}", error.errors));
    assert_eq!(entry.field, "films.planner.scenes.SC-01.id");
    assert!(entry.detail.contains("SC-01"), "{}", entry.detail);

    let mut wrong_sum = scene_plan_input();
    wrong_sum["films"][0]["scenes"][1]["target_seconds"] = json!(20);
    let error: ActionError = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        scene_plan_request(&seeded, wrong_sum),
    )
    .await
    .expect_err("a wrong scene duration sum is refused");
    assert_eq!(error.status, 422, "{error:?}");
    let entry = error
        .errors
        .iter()
        .find(|entry| entry.code == "duration_mismatch")
        .unwrap_or_else(|| panic!("no duration_mismatch refusal in {:?}", error.errors));
    assert_eq!(entry.field, "films.planner.target_seconds");
    assert!(entry.detail.contains("planner"), "{}", entry.detail);
    assert!(entry.detail.contains("50"), "{}", entry.detail);
    assert!(entry.detail.contains("60"), "{}", entry.detail);

    let documents: i64 = sqlx::query_scalar("SELECT count(*) FROM document WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count documents");
    assert_eq!(
        documents, 0,
        "no manifest or scene document is stored on either refusal"
    );
}

fn scene_plan_request(seeded: &support::Seeded, input: Value) -> InvokeRequest {
    InvokeRequest {
        action: "produce.scene_plan".to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: seeded.user_id,
        actor_kind: "service".to_owned(),
        role: Role::KataExecutor,
        policy: Default::default(),
        authority: Authority::Internal,
        request_id: Some("keybind-produce-decks".to_owned()),
        trace_id: None,
        depth: 0,
        app_key: "conveyor".to_owned(),
        usage: None,
        credential_alias: None,
    }
}

fn scene_plan_input() -> Value {
    json!({
        "films": [{
            "persona": "planner",
            "role": "Planner",
            "title": "Planner demo",
            "target_seconds": 60,
            "scenes": [
                {
                    "id": "SC-01",
                    "target_seconds": 30,
                    "url": "https://app.example/start",
                    "capability": "planning.orders",
                    "actions": [
                        "I open \"https://app.example/start\"",
                        "I expect to see \"Orders\""
                    ],
                    "selectors": ["start-button"],
                    "expected_state": "Orders visible",
                    "status": "gherkin_ready"
                },
                {
                    "id": "SC-02",
                    "target_seconds": 30,
                    "url": "https://app.example/orders",
                    "capability": "planning.confirm",
                    "actions": [
                        "I click \"#confirm\"",
                        "I expect to see \"Confirmed\""
                    ],
                    "selectors": ["confirm-button"],
                    "expected_state": "Order confirmed",
                    "status": "gherkin_ready"
                }
            ]
        }],
        "selectors": [
            {"id": "start-button", "selector": "#start", "status": "proven"},
            {"id": "confirm-button", "selector": "#confirm", "status": "proven"}
        ]
    })
}

/// PKG-1.3 — a file reference to an unknown or inactive document id is refused with a
/// field-scoped code naming the file label, and no manifest is stored.
// @verify=PKG-1.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pkg_1_3_unknown_or_inactive_document_is_refused_by_file_label() {
    let fixture = PackageFixture::new().await;
    let inactive = upload(
        &fixture.running,
        "Inactive notes",
        "text/plain",
        b"inactive fixture\n",
    )
    .await;
    sqlx::query("UPDATE document SET status = 'deleted' WHERE tenant_id = $1 AND id = $2")
        .bind(fixture.seeded.tenant_id)
        .bind(Uuid::parse_str(&inactive).expect("inactive document uuid"))
        .execute(&fixture.pg.super_pool)
        .await
        .expect("mark the document inactive");

    let unknown = Uuid::now_v7().to_string();
    let mut input = fixture.base_input();
    input["file_map"] = json!([{"path": "assets/unknown.md", "document_id": unknown}]);
    let (status, body) = fixture.invoke_package(input).await;
    assert_eq!(status, 422, "{body}");
    let errors = body["errors"].as_array().expect("field errors");
    let error = errors
        .iter()
        .find(|error| error["code"] == "missing_document")
        .unwrap_or_else(|| panic!("no missing_document refusal: {body}"));
    assert_eq!(error["field"], json!("file_map[0].document_id"));
    assert!(
        error["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("assets/unknown.md"),
        "the refusal names the file label: {error}"
    );
    assert_eq!(
        fixture.package_document_count().await,
        0,
        "no manifest is stored for an unknown document"
    );

    let mut input = fixture.base_input();
    input["file_map"] = json!([{"path": "assets/inactive.md", "document_id": inactive}]);
    let (status, body) = fixture.invoke_package(input).await;
    assert_eq!(status, 422, "{body}");
    let errors = body["errors"].as_array().expect("field errors");
    let error = errors
        .iter()
        .find(|error| error["code"] == "not_active")
        .unwrap_or_else(|| panic!("no not_active refusal: {body}"));
    assert_eq!(error["field"], json!("file_map[0].document_id"));
    assert!(
        error["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("assets/inactive.md"),
        "the refusal names the file label: {error}"
    );
    assert_eq!(
        fixture.package_document_count().await,
        0,
        "no manifest is stored for an inactive document"
    );
}

// ── #2741 PKG-2.1..PKG-2.3 — artifact verification through media.verify_recording ───────────

struct VerifyFixture {
    pg: support::Pg,
    seeded: support::Seeded,
    running: support::Running,
}

impl VerifyFixture {
    async fn new() -> VerifyFixture {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
        let running = support::Running::start(&pg).await;
        VerifyFixture {
            pg,
            seeded,
            running,
        }
    }

    async fn invoke_verify(&self, input: Value) -> (u16, Value) {
        self.running
            .invoke(VERIFY_ACTION, TOKEN, input, None, None, None)
            .await
    }
}

async fn report_count(pg: &support::Pg, tenant_id: Uuid) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM document
          WHERE tenant_id = $1 AND meta ->> 'action' = $2 AND kind = 'report'",
    )
    .bind(tenant_id)
    .bind(VERIFY_ACTION)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count verification reports")
}

fn scene_ids() -> Vec<String> {
    let mut ids = Vec::new();
    for index in 1..=8 {
        ids.push(format!("B{index}"));
    }
    for index in 0..=6 {
        ids.push(format!("P{index}"));
    }
    for index in 1..=5 {
        ids.push(format!("E{index}"));
    }
    ids
}

fn marks_document(ids: &[String]) -> Vec<u8> {
    let entries: Vec<Value> = ids
        .iter()
        .enumerate()
        .map(|(index, id)| {
            json!({
                "chapter": index / 4,
                "key": id,
                "at_seconds": 1.0 + index as f64 * 0.1,
            })
        })
        .collect();
    serde_json::to_vec(&entries).expect("marks JSON")
}

fn expected_marks(ids: &[String]) -> Value {
    Value::Array(
        ids.iter()
            .enumerate()
            .map(|(index, id)| {
                json!({
                    "key": id,
                    "at_seconds": 1.0 + index as f64 * 0.1,
                })
            })
            .collect(),
    )
}

fn clean_probe() -> Value {
    json!({
        "streams": [
            {
                "index": 0,
                "codec_type": "video",
                "codec_name": "h264",
                "profile": "High",
                "pix_fmt": "yuv420p",
                "width": 1920,
                "height": 1080,
                "display_aspect_ratio": "16:9",
                "avg_frame_rate": "30/1",
                "r_frame_rate": "30/1",
                "duration": "4.000000"
            },
            {
                "index": 1,
                "codec_type": "audio",
                "codec_name": "aac",
                "sample_rate": "48000",
                "channels": 2,
                "duration": "4.000000"
            },
            {
                "index": 2,
                "codec_type": "subtitle",
                "codec_name": "mov_text",
                "duration": "4.000000",
                "tags": {"language": "nld"}
            }
        ],
        "format": {
            "format_name": "mov,mp4,m4a,3gp,3g2,mj2",
            "duration": "4.000000"
        }
    })
}

/// PKG-2.1 — a complete package (marks B1-B8, P0-P6, E1-E5; a screenshot for every scene id;
/// the 1920x1080 h264 High yuv420p 30 fps AAC 48 kHz stereo mov_text nld probe; JSON documents
/// that parse) passes every verification check with zero failures.
// @verify=PKG-2.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pkg_2_1_complete_package_passes_every_verification_check() {
    let fx = VerifyFixture::new().await;
    let ids = scene_ids();
    let film = upload(&fx.running, "film", "video/mp4", &tiny_mp4()).await;
    let captions = upload(
        &fx.running,
        "captions",
        "application/x-subrip",
        b"1\n00:00:00,000 --> 00:00:02,000\nWelcome to the demo\n",
    )
    .await;
    let marks = upload(
        &fx.running,
        "marks",
        "application/json",
        &marks_document(&ids),
    )
    .await;
    let selector = upload(
        &fx.running,
        "selector evidence",
        "application/json",
        json!({
            "pages": [{"id": "home", "url": "https://demo.example.com", "title": "Home"}],
            "rows": [{"id": "heading", "status": "proven_live", "match_count": 1}]
        })
        .to_string()
        .as_bytes(),
    )
    .await;
    let mut screenshots = Vec::new();
    for id in &ids {
        let document = upload(
            &fx.running,
            &format!("screenshot {id}"),
            "image/png",
            &png_bytes(),
        )
        .await;
        screenshots.push(json!({"name": id, "document": document}));
    }

    let input = json!({
        "film_document": film,
        "captions_document": captions,
        "marks_document": marks,
        "selector_evidence_document": selector,
        "screenshots": screenshots,
        "expected_marks": expected_marks(&ids),
        "expected_screenshots": ids.clone(),
        "expected_duration_seconds": 4.0,
        "probe_evidence": clean_probe()
    });
    let (status, body) = fx.invoke_verify(input).await;
    assert_eq!(status, 200, "{body}");
    let out = output(&body);
    assert_eq!(out["verdict"], json!("pass"), "{body}");
    assert_eq!(out["findings"], json!([]), "{body}");
    assert_eq!(out["scan_findings"], json!(0), "{body}");
    assert_eq!(out["probe_source"], json!("supplied"), "{body}");
    assert_eq!(out["duration_seconds"], json!(4.0), "{body}");

    let report_id = out["report_document_id"]
        .as_str()
        .unwrap_or_else(|| panic!("report document id in {out}"));
    let report_bytes = download_bytes(&fx.running, report_id).await;
    let report: Value = serde_json::from_slice(&report_bytes).expect("report JSON");
    assert_eq!(report["schema"], json!("conveyor.verify_recording/1"));
    assert_eq!(report["verdict"], json!("pass"));
    assert_eq!(report["findings"], json!([]), "zero failures: {report}");
    assert_eq!(report["scan"]["findings"], json!(0), "{report}");
    assert_eq!(report["shape"]["width"], json!(1920), "{report}");
    assert_eq!(report["shape"]["height"], json!(1080), "{report}");
    assert_eq!(report["shape"]["fps"], json!(30.0), "{report}");
    assert_eq!(report["shape"]["video_codec"], json!("h264"), "{report}");
    assert_eq!(report["shape"]["video_profile"], json!("High"), "{report}");
    assert_eq!(report["shape"]["pix_fmt"], json!("yuv420p"), "{report}");
    assert_eq!(report["shape"]["audio_codec"], json!("aac"), "{report}");
    assert_eq!(
        report["shape"]["audio_sample_rate"],
        json!(48000),
        "{report}"
    );
    assert_eq!(report["shape"]["audio_channels"], json!(2), "{report}");
    assert_eq!(
        report["shape"]["subtitle_codec"],
        json!("mov_text"),
        "{report}"
    );
    assert_eq!(report_count(&fx.pg, fx.seeded.tenant_id).await, 1);
}

/// PKG-2.2 — a missing mark key E5, a missing screenshot B6 and a probe reporting 25 fps are
/// reported by name against 30 fps, and the package is refused as not ready.
// @verify=PKG-2.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pkg_2_2_missing_mark_screenshot_and_bad_video_shape_are_reported_by_name() {
    let fx = VerifyFixture::new().await;
    let ids = scene_ids();
    let film = upload(&fx.running, "film", "video/mp4", &tiny_mp4()).await;
    let present_marks: Vec<String> = ids
        .iter()
        .filter(|id| id.as_str() != "E5")
        .cloned()
        .collect();
    let marks = upload(
        &fx.running,
        "marks",
        "application/json",
        &marks_document(&present_marks),
    )
    .await;
    let selector = upload(
        &fx.running,
        "selector evidence",
        "application/json",
        json!({"pages": [{"id": "home", "url": "https://demo.example.com"}]})
            .to_string()
            .as_bytes(),
    )
    .await;
    let mut screenshots = Vec::new();
    for id in ids.iter().filter(|id| id.as_str() != "B6") {
        let document = upload(
            &fx.running,
            &format!("screenshot {id}"),
            "image/png",
            &png_bytes(),
        )
        .await;
        screenshots.push(json!({"name": id, "document": document}));
    }
    let mut probe = clean_probe();
    probe["streams"][0]["avg_frame_rate"] = json!("25/1");
    probe["streams"][0]["r_frame_rate"] = json!("25/1");

    let input = json!({
        "film_document": film,
        "marks_document": marks,
        "selector_evidence_document": selector,
        "screenshots": screenshots,
        "expected_marks": expected_marks(&ids),
        "expected_screenshots": ids.clone(),
        "expected_duration_seconds": 4.0,
        "probe_evidence": probe
    });
    let (status, body) = fx.invoke_verify(input).await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], json!("missing_mark"), "{body}");
    let errors = body["errors"].as_array().expect("field errors");
    assert!(
        errors.iter().any(|error| {
            error["code"] == "missing_mark"
                && error["field"] == "marks.E5"
                && error["detail"].as_str().unwrap_or_default().contains("E5")
        }),
        "the report names missing mark E5: {body}"
    );
    assert!(
        errors.iter().any(|error| {
            error["code"] == "missing_screenshot"
                && error["field"] == "screenshots.B6"
                && error["detail"].as_str().unwrap_or_default().contains("B6")
        }),
        "the report names missing screenshot B6: {body}"
    );
    assert!(
        errors.iter().any(|error| {
            error["code"] == "malformed_shape" && error["field"] == "shape.fps" && {
                let detail = error["detail"].as_str().unwrap_or_default();
                detail.contains("expected 30 fps") && detail.contains("found 25")
            }
        }),
        "the report names video fps 25 against 30: {body}"
    );
    assert_eq!(
        report_count(&fx.pg, fx.seeded.tenant_id).await,
        0,
        "a refused package writes no verification report"
    );
}

/// Upload a JSON-labelled document whose bytes do not parse by storing the bytes in the object
/// backend and inserting the row directly (`documents.create` refuses invalid JSON bytes).
async fn upload_malformed_json(
    pg: &support::Pg,
    seeded: &support::Seeded,
    title: &str,
    bytes: &[u8],
) -> String {
    let content_hash = sha256_hex(bytes);
    let objects = Objects::from_env().expect("the test object backend");
    let id = Uuid::now_v7();
    let key = conveyor_actions::integrations::objects::key_for(seeded.tenant_id, id, &content_hash);
    objects
        .put(&key, bytes.to_vec().into())
        .await
        .expect("store the malformed JSON bytes");
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the malformed document write");
    create_document_tx(
        &mut tx,
        seeded.tenant,
        &NewDocument {
            id,
            project_id: None,
            card_id: None,
            parent_document_id: None,
            kind: "document".to_owned(),
            title: title.to_owned(),
            status: "active".to_owned(),
            object_key: Some(key),
            content_hash: Some(content_hash),
            body: None,
            external_ref: None,
            meta: json!({
                "content_type": "application/json",
                "size_bytes": bytes.len() as i64,
            }),
            publishable: false,
            category: None,
            unit: None,
            created_by: None,
            updated_by: None,
        },
    )
    .await
    .expect("create the malformed JSON document row");
    tx.commit().await.expect("commit the malformed document");
    id.to_string()
}

/// PKG-2.3 — a text document carrying a password assignment fails the secret scan and a
/// JSON-labelled document that does not parse fails the JSON-parse check; the findings name the
/// offending documents (by request field / scan entry bound to their uploaded document ids), the
/// secret value is never echoed, and no report is written.
// @verify=PKG-2.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pkg_2_3_secret_and_malformed_json_findings_are_reported_for_their_documents() {
    let fx = VerifyFixture::new().await;
    let film = upload(&fx.running, "film", "video/mp4", &tiny_mp4()).await;
    let secret_doc = upload(
        &fx.running,
        "notes.txt",
        "text/plain",
        b"The admin password: hunter2 is for the demo\n",
    )
    .await;
    let malformed_doc = upload_malformed_json(
        &fx.pg,
        &fx.seeded,
        "selector evidence",
        b"{this is not json",
    )
    .await;

    let input = json!({
        "film_document": film,
        "selector_evidence_document": malformed_doc,
        "expected_files": {"notes.txt": secret_doc},
        "expected_duration_seconds": 4.0,
        "probe_evidence": clean_probe()
    });
    let (status, body) = fx.invoke_verify(input).await;
    assert_eq!(status, 422, "{body}");
    let errors = body["errors"].as_array().expect("field errors");
    assert!(
        errors.iter().any(|error| {
            error["code"] == "secret"
                && error["field"] == "scan.notes.txt"
                && error["detail"]
                    .as_str()
                    .unwrap_or_default()
                    .contains("password_literal")
        }),
        "the secret scan fails naming the text document: {body}"
    );
    assert!(
        errors.iter().any(|error| {
            error["code"] == "invalid_file"
                && error["field"] == "selector_evidence_document"
                && error["detail"]
                    .as_str()
                    .unwrap_or_default()
                    .contains("not valid JSON")
        }),
        "the JSON parse check fails naming the JSON-labelled document: {body}"
    );
    assert!(
        !body.to_string().contains("hunter2"),
        "the secret value is never echoed: {body}"
    );
    assert_eq!(
        report_count(&fx.pg, fx.seeded.tenant_id).await,
        0,
        "a refused verification writes no report document"
    );
}

// ── #2741 PKG-3.1..PKG-3.2 — verified package export through produce.package ────────────────

/// PKG-3.1 — a package with a zero-failure verification report and documents for the film,
/// captions, deck, screenshot and timing exports a delivery manifest listing every package
/// document with its content hash, including the package manifest and verification report.
// @verify=PKG-3.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pkg_3_1_verified_package_exports_delivery_manifest() {
    let fixture = PackageFixture::new().await;
    let film = upload(&fixture.running, "film", "video/mp4", &tiny_mp4()).await;
    let captions = upload(
        &fixture.running,
        "captions",
        "application/x-subrip",
        b"1\n00:00:00,000 --> 00:00:02,000\nWelcome to the demo\n",
    )
    .await;
    let deck = upload(
        &fixture.running,
        "deck",
        "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        b"PK\x03\x04deck-package-bytes",
    )
    .await;
    let screenshot = upload(&fixture.running, "screenshot", "image/png", &png_bytes()).await;
    let timing = upload(
        &fixture.running,
        "timing",
        "application/json",
        br#"{"chapters":[{"seconds":2.0},{"seconds":2.0}]}"#,
    )
    .await;
    let verification_report = upload(
        &fixture.running,
        "verification report",
        "application/json",
        br#"{"schema":"conveyor.verify_recording/1","verdict":"pass","findings":[]}"#,
    )
    .await;

    let mut input = fixture.base_input();
    input["file_map"] = json!([
        {"path": "film/demo.mp4", "document_id": film},
        {"path": "captions/demo.srt", "document_id": captions},
        {"path": "deck/demo.pptx", "document_id": deck},
        {"path": "screenshots/home.png", "document_id": screenshot},
        {"path": "timing/demo.timing.json", "document_id": timing},
        {"path": "verification/report.json", "document_id": verification_report},
    ]);
    let (status, body) = fixture.invoke_package(input).await;
    assert_eq!(status, 200, "{body}");
    let out = output(&body).clone();

    let delivery_id = out["delivery_manifest_document_id"]
        .as_str()
        .unwrap_or_else(|| panic!("delivery manifest id in {out}"));
    let delivery_doc = fixture.document_get(delivery_id).await;
    assert_eq!(delivery_doc["category"], json!("delivery-manifest"));
    let delivery: Value = serde_json::from_str(
        delivery_doc["body"]
            .as_str()
            .unwrap_or_else(|| panic!("delivery manifest body in {delivery_doc}")),
    )
    .expect("delivery manifest JSON");
    assert_eq!(delivery["schema"], json!("conveyor.delivery/1"));
    assert_eq!(delivery["source_hash"], out["delivery_source_hash"]);

    let entries = delivery["entries"].as_array().expect("delivery entries");
    let expected_ids = [
        (
            "package manifest",
            out["manifest_document_id"].as_str().expect("manifest id"),
        ),
        (
            "package index",
            out["index_document_id"].as_str().expect("index id"),
        ),
        (
            "package archive",
            out["zip_document_id"].as_str().expect("zip id"),
        ),
        ("selector corpus", fixture.corpus_doc.as_str()),
        ("film", film.as_str()),
        ("captions", captions.as_str()),
        ("deck", deck.as_str()),
        ("screenshot", screenshot.as_str()),
        ("timing", timing.as_str()),
        ("verification report", verification_report.as_str()),
    ];
    for (label, document_id) in expected_ids {
        let entry = entries
            .iter()
            .find(|entry| entry["document_id"] == json!(document_id))
            .unwrap_or_else(|| panic!("delivery manifest misses the {label} document: {delivery}"));
        assert_eq!(
            entry["status"],
            json!("active"),
            "{label} is active in the delivery manifest"
        );
        let stored = fixture.document_get(document_id).await;
        assert_eq!(
            entry["content_hash"], stored["content_hash"],
            "{label} hash matches the stored document"
        );
    }
    let report_entry = entries
        .iter()
        .find(|entry| entry["document_id"] == json!(verification_report))
        .expect("the verification report is in the delivery manifest");
    let report_doc = fixture.document_get(&verification_report).await;
    assert_eq!(
        report_entry["content_hash"], report_doc["content_hash"],
        "the zero-failure verification report is listed with its hash"
    );
}

/// PKG-3.2 — export of a package whose verification failed is refused naming the failures, and
/// no delivery manifest is stored.
///
/// The superseding export is `produce.package` (#2748); its validation and secret scan are the
/// verification step, and a failed verification refuses the export before any document is
/// written.
// @verify=PKG-3.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pkg_3_2_export_of_a_failed_verification_is_refused() {
    let fixture = PackageFixture::new().await;
    let first = upload(
        &fixture.running,
        "secret notes",
        "text/markdown",
        b"The admin password: hunter2 is for the demo\n",
    )
    .await;
    let second = upload(
        &fixture.running,
        "cookie notes",
        "text/markdown",
        b"Cookie: sessionid=abc123def456 for the demo session\n",
    )
    .await;
    let mut input = fixture.base_input();
    input["file_map"] = json!([
        {"path": "notes/password.md", "document_id": first},
        {"path": "notes/cookie.md", "document_id": second}
    ]);
    let before = fixture.document_count().await;
    let (status, body) = fixture.invoke_package(input).await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], json!("package_scan_failed"), "{body}");
    let errors = body["errors"].as_array().expect("field errors");
    let fields: Vec<&str> = errors
        .iter()
        .filter_map(|error| error["field"].as_str())
        .collect();
    assert!(
        fields.contains(&"notes/password.md"),
        "the first verification failure is named: {body}"
    );
    assert!(
        fields.contains(&"notes/cookie.md"),
        "the second verification failure is named: {body}"
    );
    assert!(
        errors.len() >= 2,
        "both verification failures are reported: {body}"
    );
    assert!(
        body["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("2 secret or private-reference finding(s)"),
        "the refusal names the failure count: {body}"
    );
    assert_eq!(
        fixture.package_document_count().await,
        0,
        "no manifest, archive or delivery manifest is stored"
    );
    assert_eq!(
        fixture.document_count().await,
        before,
        "no export document is written for the refused package"
    );
    let delivery: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM document WHERE tenant_id = $1 AND category = 'delivery-manifest'",
    )
    .bind(fixture.seeded.tenant_id)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("count delivery manifests");
    assert_eq!(delivery, 0, "no delivery manifest is stored");
}

// ── #2742 DECK-TH.5.1 and #2743 DT.P3.1 — action-schema mirrors ─────────────────────────────

fn slice_struct<'a>(source: &'a str, marker: &str) -> &'a str {
    let start = source
        .find(marker)
        .unwrap_or_else(|| panic!("missing {marker}"));
    let rest = &source[start..];
    let end = rest.find("\n}").expect("the struct's closing brace");
    &rest[..end]
}

fn run_registry_invariants_check() -> String {
    let root = repo_root();
    let output = Command::new("python3")
        .args([
            "-I",
            "scripts/check-registry-invariants.py",
            "--root",
            ".",
            "--check",
        ])
        .current_dir(&root)
        .output()
        .expect("run scripts/check-registry-invariants.py");
    assert!(
        output.status.success(),
        "check-registry-invariants.py --check failed ({:?}):\n{}\n{}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(
        stdout.contains("actions consistent across EXPECTED"),
        "the registry invariants check reports the mirrors consistent: {stdout}"
    );
    stdout
}

/// DECK-TH.5.1 — the theme, format and stored-output members are on the deck actions, the
/// registry invariants check reports no diff, and every mirror names `decks.render` and
/// `media.generate_deck`.
// @verify=DECK-TH.5.1
#[test]
fn deck_th_5_1_registry_and_documentation_mirrors_carry_the_changed_deck_schemas() {
    let _invariants = run_registry_invariants_check();

    let deck_source = read_repo("crates/actions/src/deck.rs");
    let render_in = slice_struct(&deck_source, "pub struct DeckRenderIn");
    assert!(
        render_in.contains("pub theme: Option<ThemeInput>"),
        "decks.render carries the theme member: {render_in}"
    );
    assert!(
        render_in.contains("pub format: DeckFormat"),
        "decks.render carries the format member: {render_in}"
    );
    assert!(
        render_in.contains("pub destination: DeckDestination"),
        "decks.render carries the stored-output member: {render_in}"
    );
    assert!(
        render_in.contains("#[serde(rename = \"as\", default)]"),
        "the stored-output member is the `as` field: {render_in}"
    );
    let generate_in = slice_struct(&deck_source, "pub struct GenerateDeckIn");
    assert!(
        generate_in.contains("pub theme: Option<ThemeInput>"),
        "media.generate_deck carries the theme member: {generate_in}"
    );
    assert!(
        generate_in.contains("pub formats: Option<Vec<GenerateDeckFormat>>"),
        "media.generate_deck carries its format list: {generate_in}"
    );
    let format_start = deck_source
        .find("pub enum DeckFormat")
        .expect("the DeckFormat enum");
    let format_rest = &deck_source[format_start..];
    let format_end = format_rest.find('}').expect("DeckFormat closing brace");
    let format_enum = &format_rest[..format_end];
    assert!(
        format_enum.contains("Thmx") && format_enum.contains("Potx"),
        "the format enum carries thmx and potx: {format_enum}"
    );
    assert!(
        deck_source.contains("Self::Thmx => \"thmx\""),
        "the thmx wire name is declared"
    );
    assert!(
        deck_source.contains("Self::Potx => \"potx\""),
        "the potx wire name is declared"
    );

    let registry = read_repo("crates/actions/tests/registry.rs");
    let parity = read_repo("crates/actions/tests/parity_http_mcp.rs");
    let lock = read_repo_json("served-spec.lock.json");
    let operations = lock["operations"]
        .as_object()
        .expect("served-spec.lock.json operations");
    let actions = read_repo_json("docs/design/data/actions.json");
    let action_names: Vec<&str> = actions["actions"]
        .as_array()
        .expect("docs/design/data/actions.json actions")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    let coverage = design_pack_coverage();
    let config = design_pack_config();
    for action in ["decks.render", "media.generate_deck"] {
        assert!(
            registry.contains(&format!("\"{action}\"")),
            "the registry test list names {action}"
        );
        assert!(
            parity.contains(action),
            "the HTTP/MCP parity surface names {action}"
        );
        let operation = format!("POST /api/actions/{action}/invocations");
        assert!(
            operations.keys().any(|key| key.as_str() == operation),
            "served-spec.lock.json names {operation}"
        );
        assert!(
            action_names.contains(&action),
            "docs/design/data/actions.json names {action}"
        );
        assert!(
            coverage.contains(&format!("\"action:{action}\"")),
            "the design-pack coverage index names {action}"
        );
        if let Some(config) = &config {
            assert!(
                config.contains(&format!("\"{action}\"")),
                "the design-pack config names {action}"
            );
        }
    }
}

/// DT.P3.1 — `analyse.design_tokens` is registered as an internal action with a closed input
/// schema, the registry invariants check passes, and every mirror names it.
// @verify=DT.P3.1
#[test]
fn dt_p3_1_design_tokens_action_is_on_every_registry_mirror() {
    let _invariants = run_registry_invariants_check();

    let source = read_repo("crates/actions/src/analysis/design_tokens.rs");
    let marker = "name = \"analyse.design_tokens\"";
    let name_at = source
        .find(marker)
        .expect("the analyse.design_tokens action registration");
    let attr_start = source[..name_at]
        .rfind("#[crate::action(")
        .expect("the crate::action attribute");
    let rest = &source[attr_start..];
    let attr_end = rest
        .find(")]")
        .map(|index| index + 2)
        .expect("the action attribute close");
    let registration = &rest[..attr_end];
    assert!(registration.contains(marker));
    assert!(
        registration.contains("kind = \"internal\""),
        "registered as an internal action: {registration}"
    );
    assert!(
        registration.contains("scopes = [\"documents:read\", \"documents:write\"]"),
        "registered with its document scopes: {registration}"
    );
    let struct_in = slice_struct(&source, "pub struct AnalyseDesignTokensIn");
    for member in [
        "pub document_ids: Vec<Uuid>",
        "pub entry_url: Option<String>",
        "pub name: Option<String>",
    ] {
        assert!(
            struct_in.contains(member),
            "the closed input schema carries {member}: {struct_in}"
        );
    }

    let registry = read_repo("crates/actions/tests/registry.rs");
    let parity = read_repo("crates/actions/tests/parity_http_mcp.rs");
    let lock = read_repo_json("served-spec.lock.json");
    let operations = lock["operations"]
        .as_object()
        .expect("served-spec.lock.json operations");
    let actions = read_repo_json("docs/design/data/actions.json");
    let action_names: Vec<&str> = actions["actions"]
        .as_array()
        .expect("docs/design/data/actions.json actions")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    let coverage = design_pack_coverage();
    let config = design_pack_config();

    assert!(
        registry.contains("\"analyse.design_tokens\""),
        "the registry test list names analyse.design_tokens"
    );
    assert!(
        parity.contains("analyse.design_tokens"),
        "the HTTP/MCP parity surface names analyse.design_tokens"
    );
    let operation = "POST /api/actions/analyse.design_tokens/invocations";
    assert!(
        operations.keys().any(|key| key.as_str() == operation),
        "served-spec.lock.json names {operation}"
    );
    assert!(
        action_names.contains(&"analyse.design_tokens"),
        "docs/design/data/actions.json names analyse.design_tokens"
    );
    assert!(
        coverage.contains("\"action:analyse.design_tokens\""),
        "the design-pack coverage index names analyse.design_tokens"
    );
    if let Some(config) = &config {
        assert!(
            config.contains("\"analyse.design_tokens\""),
            "the design-pack config names analyse.design_tokens"
        );
    }
}
