//! #2748 — `produce.package`: manifest derivation, drift refusals, secret scan and deterministic
//! ZIP export, proved through the real invocation surface and the existing process executor.
//!
//! `cargo test -p conveyor-actions --test produce_package`.

use crate::support;

use std::collections::BTreeSet;

use base64::Engine as _;
use conveyor_produce::package::sha256_hex;
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";
const DEPLOYED_SHA: &str = "0123456789abcdef0123456789abcdef01234567";
const PROCEDURE_KEY: &str = "merqi.demo_package.assemble";
const PROCESS_KEY: &str = "merqi.demo_package.assemble.process";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn first_error(body: &Value) -> &Value {
    body["errors"]
        .as_array()
        .and_then(|rows| rows.first())
        .unwrap_or_else(|| panic!("no field error in {body}"))
}

/// The committed produce/procedure seed the assembly procedure and process binding come from.
fn seed_document() -> Value {
    let root = env!("CARGO_MANIFEST_DIR");
    let path = format!("{root}/../../seed/content-produce-procedures.json");
    let raw = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("read {path}: {error}"));
    serde_json::from_str(&raw).unwrap_or_else(|error| panic!("parse {path}: {error}"))
}

/// The seeded `merqi.demo_package.assemble` procedure row.
fn seeded_assembly_procedure() -> Value {
    let document = seed_document();
    document["procedures"]
        .as_array()
        .expect("the seed's procedures array")
        .iter()
        .find(|row| row["key"] == json!(PROCEDURE_KEY))
        .unwrap_or_else(|| {
            panic!(
                "seed/content-produce-procedures.json has no {} procedure",
                PROCEDURE_KEY
            )
        })
        .clone()
}

/// The seeded process binding for the assembly procedure.
fn seeded_assembly_process() -> Value {
    let document = seed_document();
    document["stages"]
        .as_array()
        .expect("the seed's stages array")
        .iter()
        .find(|row| row["key"] == json!(PROCESS_KEY))
        .unwrap_or_else(|| {
            panic!(
                "seed/content-produce-procedures.json has no {} process binding",
                PROCESS_KEY
            )
        })
        .clone()
}

fn encode_base64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

fn decode_base64(encoded: &str) -> Vec<u8> {
    base64::engine::general_purpose::STANDARD
        .decode(encoded.trim())
        .expect("base64 decodes")
}

fn png_bytes() -> Vec<u8> {
    vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 13]
}

fn tiny_mp4() -> Vec<u8> {
    let mut bytes = vec![0x00, 0x00, 0x00, 0x18];
    bytes.extend_from_slice(b"ftypisom");
    bytes.extend_from_slice(&[0x00, 0x00, 0x02, 0x00]);
    bytes
}

fn u16_at(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes(bytes[at..at + 2].try_into().expect("two bytes"))
}

fn u32_at(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(bytes[at..at + 4].try_into().expect("four bytes"))
}

/// Read the stored entries back out of a deterministic ZIP archive.
fn read_zip(bytes: &[u8]) -> Vec<(String, Vec<u8>)> {
    let mut entries = Vec::new();
    let mut at = 0;
    while at + 30 <= bytes.len() && &bytes[at..at + 4] == b"PK\x03\x04" {
        assert_eq!(u16_at(bytes, at + 8), 0, "entries are stored, not deflated");
        let crc = u32_at(bytes, at + 14);
        let size = u32_at(bytes, at + 18) as usize;
        let name_len = u16_at(bytes, at + 26) as usize;
        let extra_len = u16_at(bytes, at + 28) as usize;
        let name_start = at + 30;
        let data_start = name_start + name_len + extra_len;
        let data_end = data_start + size;
        assert!(data_end <= bytes.len(), "truncated entry");
        let name = String::from_utf8(bytes[name_start..name_start + name_len].to_vec())
            .expect("entry name is UTF-8");
        let data = bytes[data_start..data_end].to_vec();
        assert_eq!(
            conveyor_zipstore::crc32(&data),
            crc,
            "CRC matches for {name}"
        );
        entries.push((name, data));
        at = data_end;
    }
    assert!(
        at + 4 <= bytes.len(),
        "central directory follows the entries"
    );
    assert_eq!(
        &bytes[at..at + 4],
        b"PK\x01\x02",
        "central directory follows the local entries"
    );
    entries
}

async fn upload_document(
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

struct Fixture {
    pg: support::Pg,
    seeded: support::Seeded,
    running: support::Running,
    corpus_doc: String,
    scenes_doc: String,
    env_doc: String,
    readiness_doc: String,
    shared_doc: String,
    png_doc: String,
    mp4_doc: String,
}

impl Fixture {
    async fn new() -> Fixture {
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
        let corpus_doc =
            upload_document(&running, "Selector corpus", "application/json", &corpus).await;
        let scenes_doc = upload_document(
            &running,
            "Scene list",
            "text/markdown",
            b"# Scenes\n\nTwo films with recorded operator and reviewer scenes.\n",
        )
        .await;
        let env_doc = upload_document(
            &running,
            "Demo environment",
            "text/markdown",
            b"# Environment\n\nPublic demo URL https://demo.example.com/watch\n",
        )
        .await;
        let readiness_doc = upload_document(
            &running,
            "Readiness notes",
            "text/markdown",
            b"# Readiness\n\nThree of four selectors are proven and one is pending.\n",
        )
        .await;
        let shared_doc = upload_document(
            &running,
            "Conveyor notes",
            "text/markdown",
            b"# Conveyor notes\n\nRole names: operator, reviewer. Demo identities: Alice Demo.\n",
        )
        .await;
        let png_doc = upload_document(&running, "Hero image", "image/png", &png_bytes()).await;
        let mp4_doc = upload_document(&running, "Demo clip", "video/mp4", &tiny_mp4()).await;
        Fixture {
            pg,
            seeded,
            running,
            corpus_doc,
            scenes_doc,
            env_doc,
            readiness_doc,
            shared_doc,
            png_doc,
            mp4_doc,
        }
    }

    fn package_input(&self) -> Value {
        json!({
            "name": "demo-package",
            "version": "1.0.0",
            "date": "2026-12-15",
            "target_duration_seconds": 210,
            "live_url": "https://demo.example.com/watch",
            "deployed_sha": DEPLOYED_SHA,
            "selector_totals": {"total": 4, "proven": 3, "pending": 1},
            "selector_corpus_document": self.corpus_doc,
            "films": [
                {
                    "key": "ops",
                    "persona": "Operations lead",
                    "role": "operator",
                    "title": "Operations walkthrough",
                    "duration_seconds": 120,
                    "scenes": [
                        {"id": "ops-1", "title": "Sign in", "status": "proven", "duration_seconds": 30},
                        {"id": "ops-2", "title": "Create a payment", "status": "pending", "duration_seconds": 50},
                        {"id": "ops-3", "title": "Confirm receipt", "status": "proven", "duration_seconds": 40}
                    ]
                },
                {
                    "key": "finance",
                    "persona": "Finance lead",
                    "role": "reviewer",
                    "title": "Finance review",
                    "duration_seconds": 90,
                    "scenes": [
                        {"id": "fin-1", "title": "Review ledger", "status": "proven", "duration_seconds": 40},
                        {"id": "fin-2", "title": "Approve close", "status": "pending", "duration_seconds": 50}
                    ]
                }
            ],
            "file_map": [
                {"path": "environment/environment.md", "document_id": self.env_doc},
                {"path": "technical/readiness.md", "document_id": self.readiness_doc},
                {"path": "scenes/scenes.md", "document_id": self.scenes_doc},
                {"path": "assets/hero.png", "document_id": self.png_doc},
                {"path": "assets/demo.mp4", "document_id": self.mp4_doc}
            ],
            "shared_files": [
                {"path": "conveyor/README.md", "document_id": self.shared_doc}
            ],
            "gaps": [
                {"key": "G-1", "summary": "One chapter caption pending", "severity": "medium", "owner": "content", "status": "open"}
            ],
            "owner_actions": [
                {"key": "OA-1", "action": "Approve the readiness narrative", "owner": "owner", "due": "2026-12-20", "status": "open"}
            ],
            "consumer_order": [
                "environment/environment.md",
                "technical/readiness.md",
                "scenes/scenes.md"
            ],
            "readiness": {
                "status": "ready",
                "reasons": ["3 of 4 selectors proven; 1 pending", "all scenes have a recorded action"],
                "deployed_sha": DEPLOYED_SHA
            },
            "e2e": {
                "status": "passed",
                "checks": ["login flow recorded", "captions burned in"],
                "notes": "Demo identities only"
            },
            "next_version": {
                "title": "Next version",
                "items": ["Dutch narration", "browser-less publish"]
            }
        })
    }

    async fn invoke_package(&self, input: Value) -> (u16, Value) {
        self.running
            .invoke("produce.package", TOKEN, input, None, None, None)
            .await
    }

    async fn document_get(&self, id: &str) -> Value {
        let (status, body) = self
            .running
            .invoke("documents.get", TOKEN, json!({"id": id}), None, None, None)
            .await;
        assert_eq!(status, 200, "documents.get {id}: {body}");
        output(&body).clone()
    }

    async fn download_bytes(&self, id: &str) -> (Value, Vec<u8>) {
        let (status, body) = self
            .running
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
        let out = output(&body).clone();
        let bytes = decode_base64(
            out["content_base64"]
                .as_str()
                .unwrap_or_else(|| panic!("content_base64 in {out}")),
        );
        (out, bytes)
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

    /// Publish one seeded procedure SOP and return its id.
    async fn publish_seed_sop(
        &self,
        key: &str,
        title: &str,
        description: &str,
        step: &Value,
    ) -> String {
        let (status, body) = self
            .running
            .invoke(
                "procedures.create",
                TOKEN,
                json!({
                    "key": key,
                    "title": title,
                    "description": description,
                    "definition_of_ready": {},
                    "definition_of_done": {},
                    "acceptance_criteria": step["acceptance_criteria"],
                    "inspection": step["inspection"],
                    "outputs": step["outputs"],
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "procedures.create {key}: {body}");
        let procedure_id = output(&body)["id"]
            .as_str()
            .expect("procedure id")
            .to_owned();
        let (status, body) = self
            .running
            .invoke(
                "procedures.publish",
                TOKEN,
                json!({"procedure_id": procedure_id}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "procedures.publish {key}: {body}");
        procedure_id
    }

    /// Publish the seeded assembly procedure and its executable process binding through the
    /// existing actions. Neither definition is built in the test: both come from
    /// `seed/content-produce-procedures.json`.
    async fn publish_assembly(&self) -> String {
        let procedure = seeded_assembly_procedure();
        let procedure_step = procedure["steps"]
            .as_array()
            .and_then(|steps| steps.first())
            .expect("the seeded procedure carries its produce.package step");
        let procedure_id = self
            .publish_seed_sop(
                procedure["key"].as_str().expect("seeded procedure key"),
                procedure["title"].as_str().expect("seeded procedure title"),
                procedure["description"].as_str().unwrap_or_default(),
                procedure_step,
            )
            .await;

        let process = seeded_assembly_process();
        let process_key = process["key"].as_str().expect("seeded process key");
        let seed_steps = process["steps"]
            .as_array()
            .expect("the seeded process carries its steps");
        let mut steps = Vec::with_capacity(seed_steps.len());
        for (index, step) in seed_steps.iter().enumerate() {
            let sop_id = if index == 0 {
                procedure_id.clone()
            } else {
                let key = format!("{process_key}.sop{}", index + 1);
                self.publish_seed_sop(&key, &key, "", step).await
            };
            steps.push(json!({
                "kind": "computed",
                "action": step["action"],
                "procedure_id": sop_id,
                "input_template": step["input_template"],
                "outputs": step["outputs"],
                "on_result": "fail",
                "max_attempts": 1
            }));
        }
        let (status, body) = self
            .running
            .invoke(
                "processes.create",
                TOKEN,
                json!({
                    "key": process_key,
                    "title": process["title"],
                    "description": process["description"],
                    "steps": steps,
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "processes.create {process_key}: {body}");
        let process_id = output(&body)["id"].as_str().expect("process id").to_owned();
        let (status, body) = self
            .running
            .invoke(
                "processes.publish",
                TOKEN,
                json!({"process_id": process_id}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "processes.publish {process_key}: {body}");
        procedure_id
    }

    async fn create_card(&self) -> String {
        let (status, created) = self
            .running
            .invoke(
                "projects.create",
                TOKEN,
                json!({
                    "title": format!("Demo package {}", Uuid::now_v7().simple()),
                    "project_type_code": "delivery",
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "{created}");
        let project = output(&created)["id"]
            .as_str()
            .expect("project id")
            .to_owned();
        let (status, view) = self
            .running
            .invoke(
                "projects.get",
                TOKEN,
                json!({"id": project}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "{view}");
        let board = output(&view)["boards"][0]["id"]
            .as_str()
            .expect("board id")
            .to_owned();
        let (status, board_view) = self
            .running
            .invoke("boards.get", TOKEN, json!({"id": board}), None, None, None)
            .await;
        assert_eq!(status, 200, "{board_view}");
        let lane = output(&board_view)["lists"]
            .as_array()
            .expect("lists")
            .iter()
            .find(|row| row["list"]["kind"] == json!("active"))
            .map(|row| row["list"]["id"].as_str().expect("list id").to_owned())
            .unwrap_or_else(|| panic!("no active lane in {board_view}"));
        let (status, created) = self
            .running
            .invoke(
                "cards.create",
                TOKEN,
                json!({
                    "board_id": board,
                    "list_id": lane,
                    "name": format!("Card {}", Uuid::now_v7().simple()),
                    "card_type_code": "feature",
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "{created}");
        output(&created)["id"].as_str().expect("card id").to_owned()
    }

    async fn start_run(&self, card: &str, inputs: Value) -> Uuid {
        let (status, body) = self
            .running
            .invoke(
                "process_runs.start",
                TOKEN,
                json!({"card_id": card, "process_key": PROCESS_KEY, "inputs": inputs}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "process_runs.start: {body}");
        output(&body)["id"]
            .as_str()
            .expect("run id")
            .parse()
            .expect("run uuid")
    }

    async fn execute(&self, run: Uuid, position: i32) -> Result<(), String> {
        conveyor_actions::process::step::execute_step(
            &self.pg.runtime,
            self.seeded.tenant,
            "conveyor",
            run,
            position,
            1,
        )
        .await
        .map_err(|failure| failure.message)
    }

    async fn step_row(
        &self,
        run: Uuid,
        position: i32,
    ) -> (Option<String>, String, Value, Option<String>) {
        let mut tx = begin_scoped(&self.pg.runtime, self.seeded.tenant)
            .await
            .expect("scoped tx");
        let row: (Option<String>, String, Value, Option<String>) = sqlx::query_as(
            "SELECT action, status, output, error FROM run_step
              WHERE tenant_id = $1 AND run_id = $2 AND position = $3 AND attempt = 1",
        )
        .bind(self.seeded.tenant_id)
        .bind(run)
        .bind(position)
        .fetch_one(&mut *tx)
        .await
        .expect("run_step row");
        tx.commit().await.expect("commit");
        row
    }

    async fn run_status(&self, run: Uuid) -> String {
        let mut tx = begin_scoped(&self.pg.runtime, self.seeded.tenant)
            .await
            .expect("scoped tx");
        let status: String =
            sqlx::query_scalar("SELECT status FROM run WHERE tenant_id = $1 AND id = $2")
                .bind(self.seeded.tenant_id)
                .bind(run)
                .fetch_one(&mut *tx)
                .await
                .expect("run row");
        tx.commit().await.expect("commit");
        status
    }
}

// @verify=PKG.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn manifest_derives_films_status_counts_file_map_gaps_and_order() {
    let fixture = Fixture::new().await;
    let input = fixture.package_input();
    let (status, body) = fixture.invoke_package(input.clone()).await;
    assert_eq!(status, 200, "{body}");
    let out = output(&body).clone();
    let manifest_id = out["manifest_document_id"]
        .as_str()
        .unwrap_or_else(|| panic!("manifest id in {out}"));
    let manifest_doc = fixture.document_get(manifest_id).await;
    assert_eq!(manifest_doc["kind"], json!("export"));
    assert_eq!(manifest_doc["category"], json!("package-manifest"));
    let manifest_body = manifest_doc["body"]
        .as_str()
        .unwrap_or_else(|| panic!("manifest body in {manifest_doc}"));
    let actual_hash = sha256_hex(manifest_body.as_bytes());
    assert_eq!(manifest_doc["content_hash"], json!(actual_hash));
    assert_eq!(out["manifest_content_hash"], json!(actual_hash));
    let manifest: Value = serde_json::from_str(manifest_body).expect("manifest JSON");

    assert_eq!(manifest["schema"], json!("conveyor.package/1"));
    assert_eq!(manifest["name"], json!("demo-package"));
    assert_eq!(manifest["version"], json!("1.0.0"));
    assert_eq!(manifest["date"], json!("2026-12-15"));
    assert_eq!(manifest["target_duration_seconds"], json!(210));
    assert_eq!(
        manifest["live_url"],
        json!("https://demo.example.com/watch")
    );
    assert_eq!(manifest["deployed_sha"], json!(DEPLOYED_SHA));
    assert_eq!(
        manifest["selector_corpus_document"],
        json!(fixture.corpus_doc)
    );
    assert_eq!(
        manifest["selector_totals"],
        json!({"total": 4, "proven": 3, "pending": 1})
    );

    let films = manifest["films"].as_array().expect("films");
    assert_eq!(films.len(), 2);
    assert_eq!(films[0]["key"], json!("ops"));
    assert_eq!(films[0]["persona"], json!("Operations lead"));
    assert_eq!(films[0]["role"], json!("operator"));
    assert_eq!(films[0]["title"], json!("Operations walkthrough"));
    assert_eq!(films[0]["duration_seconds"], json!(120));
    let scenes = films[0]["scenes"].as_array().expect("scenes");
    assert_eq!(scenes.len(), 3);
    let statuses: Vec<&str> = scenes
        .iter()
        .map(|scene| scene["status"].as_str().expect("scene status"))
        .collect();
    assert_eq!(statuses, vec!["proven", "pending", "proven"]);
    assert_eq!(
        films[0]["status_summary"],
        json!({"pending": 1, "proven": 2})
    );
    assert_eq!(
        films[1]["status_summary"],
        json!({"pending": 1, "proven": 1})
    );
    assert_eq!(films[1]["scenes"].as_array().expect("scenes").len(), 2);

    let file_map = manifest["file_map"].as_array().expect("file_map");
    assert_eq!(
        file_map.len(),
        6,
        "five file-map entries plus the one shared file"
    );
    let expectations = [
        (
            "environment/environment.md",
            fixture.env_doc.as_str(),
            false,
        ),
        (
            "technical/readiness.md",
            fixture.readiness_doc.as_str(),
            false,
        ),
        ("scenes/scenes.md", fixture.scenes_doc.as_str(), false),
        ("assets/hero.png", fixture.png_doc.as_str(), false),
        ("assets/demo.mp4", fixture.mp4_doc.as_str(), false),
        ("conveyor/README.md", fixture.shared_doc.as_str(), true),
    ];
    for (path, document_id, shared) in expectations {
        let entry = file_map
            .iter()
            .find(|entry| entry["path"] == json!(path))
            .unwrap_or_else(|| panic!("missing file-map entry {path} in {manifest}"));
        assert_eq!(entry["document_id"], json!(document_id));
        assert_eq!(entry["shared"], json!(shared));
        let stored = fixture.document_get(document_id).await;
        assert_eq!(entry["content_hash"], stored["content_hash"]);
        assert_eq!(entry["size_bytes"], stored["size_bytes"]);
        assert!(entry["size_bytes"].as_i64().expect("size") > 0);
    }
    assert_eq!(manifest["shared_files"], json!(["conveyor/README.md"]));
    assert_eq!(manifest["gaps"][0]["key"], json!("G-1"));
    assert_eq!(manifest["owner_actions"][0]["key"], json!("OA-1"));
    assert_eq!(manifest["consumer_order"], input["consumer_order"]);
    assert_eq!(manifest["readiness"]["status"], json!("ready"));
    assert_eq!(manifest["e2e"]["status"], json!("passed"));
    assert_eq!(manifest["next_version"]["title"], json!("Next version"));
    assert_eq!(manifest["scan"]["findings"], json!([]));

    let index_id = out["index_document_id"]
        .as_str()
        .unwrap_or_else(|| panic!("index id in {out}"));
    let index_doc = fixture.document_get(index_id).await;
    let index_body = index_doc["body"]
        .as_str()
        .unwrap_or_else(|| panic!("index body in {index_doc}"));
    assert!(index_body.contains("demo-package 1.0.0"));
    let index_hash = sha256_hex(index_body.as_bytes());
    assert_eq!(index_doc["content_hash"], json!(index_hash));
    assert_eq!(out["index_content_hash"], json!(index_hash));
}

// @verify=PKG.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cross_artifact_drift_is_refused_by_name() {
    let fixture = Fixture::new().await;
    let base = fixture.package_input();
    let before = fixture.document_count().await;

    // A selector count that disagrees with the corpus.
    let mut input = base.clone();
    input["selector_totals"]["proven"] = json!(2);
    let (status, body) = fixture.invoke_package(input).await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(first_error(&body)["field"], json!("selector_totals"));
    assert_eq!(first_error(&body)["code"], json!("selector_count_mismatch"));
    assert_eq!(fixture.document_count().await, before);

    // A missing file-map document.
    let mut input = base.clone();
    input["file_map"][0]["document_id"] = json!(Uuid::now_v7().to_string());
    let (status, body) = fixture.invoke_package(input).await;
    assert_eq!(status, 422, "{body}");
    let error = first_error(&body);
    assert_eq!(error["field"], json!("file_map[0].document_id"));
    assert_eq!(error["code"], json!("missing_document"));
    assert!(
        error["detail"]
            .as_str()
            .expect("detail")
            .contains("environment/environment.md"),
        "{error}"
    );
    assert_eq!(fixture.document_count().await, before);

    // A scene status outside its film's declared summary.
    let mut input = base.clone();
    input["films"][0]["status_summary"] = json!({"proven": 2});
    let (status, body) = fixture.invoke_package(input).await;
    assert_eq!(status, 422, "{body}");
    let error = first_error(&body);
    assert_eq!(error["field"], json!("films[0].status_summary.pending"));
    assert_eq!(error["code"], json!("status_summary_mismatch"));
    assert_eq!(fixture.document_count().await, before);

    // A readiness reason citing a stale selector count.
    let mut input = base.clone();
    input["readiness"]["reasons"] = json!(["2 of 4 selectors proven; 1 pending"]);
    let (status, body) = fixture.invoke_package(input).await;
    assert_eq!(status, 422, "{body}");
    let error = first_error(&body);
    assert_eq!(error["field"], json!("readiness.reasons[0]"));
    assert_eq!(error["code"], json!("stale_count"));
    assert!(
        error["detail"]
            .as_str()
            .expect("detail")
            .contains("2 of 4 selectors"),
        "{error}"
    );
    assert_eq!(fixture.document_count().await, before);

    // A file-map path escaping the package root.
    let mut input = base.clone();
    input["file_map"][0]["path"] = json!("../escape.md");
    let (status, body) = fixture.invoke_package(input).await;
    assert_eq!(status, 422, "{body}");
    let error = first_error(&body);
    assert_eq!(error["field"], json!("file_map[0].path"));
    assert_eq!(error["code"], json!("path_escape"));
    assert!(
        error["detail"]
            .as_str()
            .expect("detail")
            .contains("../escape.md"),
        "{error}"
    );
    assert_eq!(fixture.document_count().await, before);
    assert_eq!(fixture.package_document_count().await, 0);
}

// @verify=PKG.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn secret_or_private_refs_refuse_the_package() {
    let fixture = Fixture::new().await;
    let cases = [
        (
            "technical/password.md",
            "The admin password: hunter2 is for the demo",
            "secret",
            "password_literal",
        ),
        (
            "technical/cookie.md",
            "Cookie: sessionid=abc123def456 for the demo session",
            "secret",
            "session_cookie",
        ),
        (
            "technical/host.md",
            "The database runs at postgres.internal:5432 for the demo",
            "private_reference",
            "private_hostname",
        ),
    ];
    for (path, content, category, rule) in cases {
        let doc_id =
            upload_document(&fixture.running, path, "text/markdown", content.as_bytes()).await;
        let before = fixture.document_count().await;
        let mut input = fixture.package_input();
        input["file_map"]
            .as_array_mut()
            .expect("file_map")
            .push(json!({"path": path, "document_id": doc_id}));
        let (status, body) = fixture.invoke_package(input).await;
        assert_eq!(status, 422, "{body}");
        assert_eq!(body["type"], json!("package_scan_failed"), "{body}");
        let errors = body["errors"].as_array().expect("errors");
        let finding = errors
            .iter()
            .find(|row| row["field"] == json!(path))
            .unwrap_or_else(|| panic!("no finding names {path}: {body}"));
        assert_eq!(finding["code"], json!(category), "{finding}");
        let detail = finding["detail"].as_str().expect("detail");
        assert!(detail.contains(rule), "detail names rule {rule}: {detail}");
        assert!(
            !detail.contains("hunter2"),
            "the secret value is never echoed: {detail}"
        );
        assert_eq!(
            fixture.document_count().await,
            before,
            "a refused package writes no document"
        );
        assert_eq!(
            fixture.package_document_count().await,
            0,
            "no manifest, package document or archive is written"
        );
    }
}

// @verify=PKG.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn clean_package_passes_the_scan_with_zero_findings() {
    let fixture = Fixture::new().await;
    let input = fixture.package_input();
    assert_eq!(input["live_url"], json!("https://demo.example.com/watch"));
    let (status, body) = fixture.invoke_package(input).await;
    assert_eq!(status, 200, "{body}");
    let out = output(&body).clone();
    assert_eq!(out["scan_findings"], json!(0));
    let manifest_doc = fixture
        .document_get(out["manifest_document_id"].as_str().expect("manifest id"))
        .await;
    let manifest: Value =
        serde_json::from_str(manifest_doc["body"].as_str().expect("manifest body"))
            .expect("manifest JSON");
    assert_eq!(manifest["scan"]["findings"], json!([]));
    assert!(
        manifest["scan"]["scanned_entries"]
            .as_u64()
            .expect("scanned entries")
            >= 8,
        "{manifest}"
    );
    for field in [
        "manifest_document_id",
        "index_document_id",
        "zip_document_id",
        "delivery_manifest_document_id",
    ] {
        let id = out[field]
            .as_str()
            .unwrap_or_else(|| panic!("{field} in {out}"));
        let doc = fixture.document_get(id).await;
        assert_eq!(doc["status"], json!("active"), "{field} is active: {doc}");
    }
}

// @verify=PKG.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn zip_export_matches_the_file_map_and_downloads_by_hash() {
    let fixture = Fixture::new().await;
    let input = fixture.package_input();
    let (status, first) = fixture.invoke_package(input.clone()).await;
    assert_eq!(status, 200, "{first}");
    let (status, second) = fixture.invoke_package(input).await;
    assert_eq!(status, 200, "{second}");
    let out1 = output(&first).clone();
    let out2 = output(&second).clone();

    let manifest_doc = fixture
        .document_get(out1["manifest_document_id"].as_str().expect("manifest id"))
        .await;
    let manifest: Value =
        serde_json::from_str(manifest_doc["body"].as_str().expect("manifest body"))
            .expect("manifest JSON");
    let file_map = manifest["file_map"].as_array().expect("file_map");
    let types: Vec<&str> = file_map
        .iter()
        .map(|entry| entry["content_type"].as_str().expect("content_type"))
        .collect();
    assert!(types.contains(&"text/markdown"), "{types:?}");
    assert!(types.contains(&"image/png"), "{types:?}");
    assert!(types.contains(&"video/mp4"), "{types:?}");

    let mut first_bytes: Option<Vec<u8>> = None;
    for (export, out) in [&out1, &out2].into_iter().enumerate() {
        let zip_id = out["zip_document_id"].as_str().expect("zip id");
        let zip_doc = fixture.document_get(zip_id).await;
        assert_eq!(zip_doc["kind"], json!("export"));
        assert_eq!(zip_doc["category"], json!("package-archive"));
        assert_eq!(zip_doc["content_type"], json!("application/zip"));
        assert_eq!(zip_doc["content_hash"], out["zip_content_hash"]);
        assert_eq!(zip_doc["size_bytes"], out["zip_size_bytes"]);

        let (download, bytes) = fixture.download_bytes(zip_id).await;
        assert_eq!(download["content_type"], json!("application/zip"));
        assert_eq!(download["content_hash"], out["zip_content_hash"]);
        assert_eq!(download["byte_len"], out["zip_size_bytes"]);
        assert_eq!(
            sha256_hex(&bytes),
            out["zip_content_hash"].as_str().expect("hash")
        );

        let entries = read_zip(&bytes);
        let names: Vec<&str> = entries.iter().map(|(name, _)| name.as_str()).collect();
        let paths: Vec<&str> = file_map
            .iter()
            .map(|entry| entry["path"].as_str().expect("path"))
            .collect();
        assert_eq!(
            names, paths,
            "unzipping yields exactly the manifest file-map entries"
        );
        for ((name, data), entry) in entries.iter().zip(file_map.iter()) {
            assert_eq!(
                sha256_hex(data),
                entry["content_hash"].as_str().expect("content hash"),
                "bytes of {name} match its recorded hash"
            );
            assert_eq!(
                i64::try_from(data.len()).expect("len"),
                entry["size_bytes"].as_i64().expect("size"),
                "bytes of {name} match its recorded size"
            );
        }
        if export == 0 {
            first_bytes = Some(bytes);
        } else {
            assert_eq!(
                sha256_hex(&bytes),
                sha256_hex(first_bytes.as_deref().expect("first export")),
                "both exports produce the same zip sha256"
            );
            assert_eq!(out2["zip_content_hash"], out1["zip_content_hash"]);
        }
    }

    let delivery_doc = fixture
        .document_get(
            out1["delivery_manifest_document_id"]
                .as_str()
                .expect("delivery manifest id"),
        )
        .await;
    assert_eq!(delivery_doc["category"], json!("delivery-manifest"));
    let delivery: Value =
        serde_json::from_str(delivery_doc["body"].as_str().expect("delivery body"))
            .expect("delivery manifest JSON");
    assert_eq!(delivery["schema"], json!("conveyor.delivery/1"));
    assert_eq!(delivery["source_hash"], out1["delivery_source_hash"]);
    let entries = delivery["entries"].as_array().expect("entries");
    let ids: BTreeSet<&str> = entries
        .iter()
        .map(|entry| entry["document_id"].as_str().expect("document_id"))
        .collect();
    for expected in [
        out1["manifest_document_id"].as_str().expect("manifest id"),
        out1["index_document_id"].as_str().expect("index id"),
        out1["zip_document_id"].as_str().expect("zip id"),
        fixture.corpus_doc.as_str(),
        fixture.env_doc.as_str(),
        fixture.png_doc.as_str(),
        fixture.mp4_doc.as_str(),
        fixture.shared_doc.as_str(),
    ] {
        assert!(
            ids.contains(expected),
            "delivery manifest names {expected}: {delivery}"
        );
    }
    let zip_entry = entries
        .iter()
        .find(|entry| entry["document_id"] == out1["zip_document_id"])
        .expect("the zip is in the delivery manifest");
    assert_eq!(zip_entry["content_type"], json!("application/zip"));
    assert_eq!(zip_entry["content_hash"], out1["zip_content_hash"]);
    for entry in entries {
        assert_eq!(entry["status"], json!("active"));
    }
}

// @verify=PKG.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn oversized_or_mismatched_archive_is_refused_honestly() {
    let fixture = Fixture::new().await;

    // The application/zip allowlist accepts valid zip bytes and stores them with their hash.
    let small_zip =
        conveyor_zipstore::archive(&[("hello.txt", b"hello".as_slice())]).expect("small zip");
    let zip_doc_id = upload_document(
        &fixture.running,
        "A valid zip",
        "application/zip",
        &small_zip,
    )
    .await;
    let zip_doc = fixture.document_get(&zip_doc_id).await;
    assert_eq!(zip_doc["content_type"], json!("application/zip"));
    assert_eq!(zip_doc["content_hash"], json!(sha256_hex(&small_zip)));
    let (_, downloaded) = fixture.download_bytes(&zip_doc_id).await;
    assert_eq!(downloaded, small_zip);

    // A zip declared with mismatched magic bytes is refused before storage.
    let (status, body) = fixture
        .running
        .invoke(
            "documents.create",
            TOKEN,
            json!({
                "title": "Not a zip",
                "content_type": "application/zip",
                "content_base64": encode_base64(b"not a zip file"),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 415, "mismatched zip magic is refused: {body}");

    // #3059 P4: the package archive cap is aligned with the 256 MiB media artefact cap, so a
    // >10 MiB package (two 5.3 MB files) is accepted now; the ceiling itself is checked purely
    // at the boundary without allocating 256 MiB in the test.
    let big_a = upload_document(
        &fixture.running,
        "Huge A",
        "text/plain",
        &vec![b'a'; 5_300_000],
    )
    .await;
    let big_b = upload_document(
        &fixture.running,
        "Huge B",
        "text/plain",
        &vec![b'b'; 5_300_000],
    )
    .await;
    let mut input = fixture.package_input();
    input["file_map"] = json!([
        {"path": "huge/a.txt", "document_id": big_a},
        {"path": "huge/b.txt", "document_id": big_b}
    ]);
    input["shared_files"] = json!([]);
    let (status, body) = fixture.invoke_package(input).await;
    assert_eq!(
        status, 200,
        "a >10 MiB package is under the aligned cap: {body}"
    );
    assert!(
        body["output"]["zip_size_bytes"]
            .as_i64()
            .is_some_and(|size| size > 10 * 1024 * 1024),
        "the archive is larger than the old 10 MiB document cap: {body}"
    );
    assert_eq!(
        fixture.package_document_count().await,
        4,
        "manifest, index, archive and delivery manifest were written"
    );
    assert!(!conveyor_produce::package::archive_too_large(
        conveyor_produce::package::MAX_PACKAGE_BYTES
    ));
    assert!(conveyor_produce::package::archive_too_large(
        conveyor_produce::package::MAX_PACKAGE_BYTES + 1
    ));
}

// @verify=PKG.7
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn package_assembly_procedure_runs_end_to_end() {
    let fixture = Fixture::new().await;
    let input = fixture.package_input();
    let procedure_id = fixture.publish_assembly().await;

    let card = fixture.create_card().await;
    let run = fixture.start_run(&card, input.clone()).await;
    fixture
        .execute(run, 1)
        .await
        .unwrap_or_else(|error| panic!("step 1: {error}"));
    let (action, status, first_output, error) = fixture.step_row(run, 1).await;
    assert_eq!(
        action.as_deref(),
        Some("produce.package"),
        "the step names its action: {error:?}"
    );
    assert_eq!(status, "succeeded", "{error:?}");
    for field in [
        "manifest_document_id",
        "manifest_content_hash",
        "index_document_id",
        "index_content_hash",
        "zip_document_id",
        "zip_content_hash",
        "delivery_manifest_document_id",
        "delivery_source_hash",
    ] {
        assert!(
            first_output[field]
                .as_str()
                .is_some_and(|value| !value.is_empty()),
            "step output names {field}: {first_output}"
        );
    }
    assert_eq!(fixture.run_status(run).await, "succeeded");

    let manifest = fixture
        .document_get(
            first_output["manifest_document_id"]
                .as_str()
                .expect("manifest id"),
        )
        .await;
    assert_eq!(
        manifest["content_hash"],
        first_output["manifest_content_hash"]
    );
    let delivery = fixture
        .document_get(
            first_output["delivery_manifest_document_id"]
                .as_str()
                .expect("delivery id"),
        )
        .await;
    assert_eq!(delivery["category"], json!("delivery-manifest"));
    let zip = fixture
        .document_get(first_output["zip_document_id"].as_str().expect("zip id"))
        .await;
    assert_eq!(zip["content_hash"], first_output["zip_content_hash"]);

    let (status, before_proc) = fixture
        .running
        .invoke(
            "procedures.get",
            TOKEN,
            json!({"key": PROCEDURE_KEY}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{before_proc}");
    let before_proc = output(&before_proc).clone();
    assert_eq!(before_proc["id"], json!(procedure_id));
    assert_eq!(before_proc["version"], json!(1));

    // A second run with the same inputs reuses the published procedure and produces identical
    // package bytes.
    let card2 = fixture.create_card().await;
    let run2 = fixture.start_run(&card2, input).await;
    fixture
        .execute(run2, 1)
        .await
        .unwrap_or_else(|error| panic!("step 1 second run: {error}"));
    let (_, status, second_output, error) = fixture.step_row(run2, 1).await;
    assert_eq!(status, "succeeded", "{error:?}");
    assert_eq!(
        second_output["zip_content_hash"], first_output["zip_content_hash"],
        "same inputs produce identical zip bytes"
    );
    assert_ne!(
        second_output["zip_document_id"], first_output["zip_document_id"],
        "each export stores its own document"
    );
    let (status, after_proc) = fixture
        .running
        .invoke(
            "procedures.get",
            TOKEN,
            json!({"key": PROCEDURE_KEY}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{after_proc}");
    let after_proc = output(&after_proc).clone();
    assert_eq!(after_proc["id"], before_proc["id"]);
    assert_eq!(after_proc["version"], before_proc["version"]);
    let (status, process) = fixture
        .running
        .invoke(
            "processes.get",
            TOKEN,
            json!({"key": PROCESS_KEY}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{process}");
    assert_eq!(output(&process)["version"], json!(1));
}

// @verify=PKG.8
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn failing_procedure_step_leaves_no_partial_delivery() {
    let fixture = Fixture::new().await;
    fixture.publish_assembly().await;
    let card = fixture.create_card().await;
    let mut input = fixture.package_input();
    input["file_map"][0]["document_id"] = json!(Uuid::now_v7().to_string());
    let before = fixture.document_count().await;

    let run = fixture.start_run(&card, input).await;
    fixture
        .execute(run, 1)
        .await
        .unwrap_or_else(|error| panic!("a refused step is recorded, not a run failure: {error}"));
    let (action, status, _output, error) = fixture.step_row(run, 1).await;
    assert_eq!(
        action.as_deref(),
        Some("produce.package"),
        "the failing step is named: {error:?}"
    );
    assert_eq!(status, "failed", "{error:?}");
    let error = error.expect("the failed step records its error");
    assert!(
        error.contains("produce.package"),
        "error names the failing action: {error}"
    );
    assert!(
        error.contains("missing_document"),
        "error names the refusal: {error}"
    );
    assert!(
        error.contains("environment/environment.md"),
        "error names the offending entry: {error}"
    );
    assert_eq!(fixture.run_status(run).await, "failed");
    assert_eq!(
        fixture.document_count().await,
        before,
        "a failed step writes no document"
    );
    assert_eq!(
        fixture.package_document_count().await,
        0,
        "no zip document or delivery manifest is stored for the failed run"
    );
}

// @verify=DI-1.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn seeded_demo_package_assembly_procedure_runs_end_to_end() {
    // Both definitions come from the committed seed, not from this test.
    let procedure = seeded_assembly_procedure();
    let process = seeded_assembly_process();
    assert_eq!(procedure["key"], json!(PROCEDURE_KEY));
    assert_eq!(process["key"], json!(PROCESS_KEY));
    assert_eq!(
        process["steps"][0]["action"],
        json!("produce.package"),
        "the seeded process binding calls produce.package"
    );

    let fixture = Fixture::new().await;
    let input = fixture.package_input();
    let procedure_id = fixture.publish_assembly().await;

    let (status, body) = fixture
        .running
        .invoke(
            "procedures.get",
            TOKEN,
            json!({"key": PROCEDURE_KEY}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        output(&body)["id"],
        json!(procedure_id),
        "the seeded procedure is the published one"
    );

    let card = fixture.create_card().await;
    let run = fixture.start_run(&card, input).await;
    fixture
        .execute(run, 1)
        .await
        .unwrap_or_else(|error| panic!("seeded step 1: {error}"));
    let (action, status, out, error) = fixture.step_row(run, 1).await;
    assert_eq!(
        action.as_deref(),
        Some("produce.package"),
        "the seeded step names its action: {error:?}"
    );
    assert_eq!(status, "succeeded", "{error:?}");
    assert_eq!(fixture.run_status(run).await, "succeeded");

    // The seeded step produces the manifest, the delivery manifest and the ZIP export.
    let manifest_id = out["manifest_document_id"]
        .as_str()
        .unwrap_or_else(|| panic!("manifest document id in {out}"));
    let delivery_id = out["delivery_manifest_document_id"]
        .as_str()
        .unwrap_or_else(|| panic!("delivery manifest document id in {out}"));
    let zip_id = out["zip_document_id"]
        .as_str()
        .unwrap_or_else(|| panic!("zip document id in {out}"));

    let manifest = fixture.document_get(manifest_id).await;
    assert_eq!(manifest["category"], json!("package-manifest"));
    assert_eq!(manifest["content_hash"], out["manifest_content_hash"]);

    let delivery = fixture.document_get(delivery_id).await;
    assert_eq!(delivery["category"], json!("delivery-manifest"));
    let delivery_body: Value = serde_json::from_str(
        delivery["body"]
            .as_str()
            .expect("the delivery manifest body is JSON"),
    )
    .expect("the delivery manifest parses");
    assert_eq!(delivery_body["schema"], json!("conveyor.delivery/1"));
    assert_eq!(delivery_body["source_hash"], out["delivery_source_hash"]);

    let zip = fixture.document_get(zip_id).await;
    assert_eq!(zip["category"], json!("package-archive"));
    assert_eq!(zip["content_type"], json!("application/zip"));
    assert_eq!(zip["content_hash"], out["zip_content_hash"]);
    let (_, zip_bytes) = fixture.download_bytes(zip_id).await;
    assert_eq!(
        sha256_hex(&zip_bytes),
        out["zip_content_hash"].as_str().expect("hash")
    );
    let entries = read_zip(&zip_bytes);
    assert!(
        !entries.is_empty(),
        "the ZIP export carries the package file map"
    );
}
