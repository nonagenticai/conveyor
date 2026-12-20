//! #2119 MEDIA/DELIVERABLE — the narrated-video deliverable (AUD.P1.1 / AUD.P2.1).
//!
//! A completed media video job (`media.compile_video`, `media.record_browser`, ...) stores its
//! rendered `video/mp4` artefact as a runner artefact. `produce.deliver` resolves a listed id that
//! is not a stored document as such a succeeded media job, materialises the artefact as an active
//! tenant `document` (object key, hash, size and content type on the row) and names that document
//! in the stored delivery manifest. The doc comment deliberately avoids a `@verify=` tag: the
//! audit-family scenarios are already bound in `audit_family.rs` and a second binding would make
//! the id ambiguous.

#[path = "support/mod.rs"]
mod support;

use base64::Engine as _;
use conveyor_store::runner::{ArtefactRow, Inserted, NewRun};
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

/// A minimal ISO-BMFF video the document store's `video/mp4` allowlist accepts (`ftyp` at 4..8).
fn mp4_bytes() -> Vec<u8> {
    let mut bytes = vec![0u8; 32];
    bytes[4..8].copy_from_slice(b"ftyp");
    bytes[8..12].copy_from_slice(b"isom");
    bytes
}

/// A 44-byte WAV header with no samples: the shape the document store accepts for `audio/wav`.
fn wav_bytes() -> Vec<u8> {
    let mut bytes = Vec::with_capacity(44);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&36u32.to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes()); // PCM
    bytes.extend_from_slice(&1u16.to_le_bytes()); // mono
    bytes.extend_from_slice(&24_000u32.to_le_bytes());
    bytes.extend_from_slice(&48_000u32.to_le_bytes()); // byte rate
    bytes.extend_from_slice(&2u16.to_le_bytes()); // block align
    bytes.extend_from_slice(&16u16.to_le_bytes()); // bits
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&0u32.to_le_bytes());
    bytes
}

fn base64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

struct Fixture {
    pg: support::Pg,
    seeded: support::Seeded,
    running: support::Running,
}

impl Fixture {
    async fn new() -> Fixture {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
        conveyor_store::seed::catalogue(&pg.owner)
            .await
            .expect("the catalogue seed");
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

    /// Store one active tenant document through the public `documents.create` path.
    async fn create_document(&self, title: &str, content_type: &str, bytes: &[u8]) -> String {
        let (status, body) = self
            .invoke(
                "documents.create",
                json!({
                    "title": title,
                    "content_type": content_type,
                    "content_base64": base64(bytes),
                }),
            )
            .await;
        assert_eq!(status, 201, "documents.create: {body}");
        body["output"]["id"]
            .as_str()
            .expect("the document id")
            .to_owned()
    }
}

/// The newest job a phase enqueued: its id and the executor kind the action named.
async fn newest_job(pg: &support::Pg, kind: &str) -> Option<Uuid> {
    sqlx::query_scalar("SELECT id FROM job WHERE kind = $1 ORDER BY created_at DESC LIMIT 1")
        .bind(kind)
        .fetch_optional(&pg.super_pool)
        .await
        .expect("read the job ledger")
}

/// Complete one media job the way the runner does, with an optional stored artefact.
///
/// The sequence is the production one through the store's own APIs: claim the job (fenced lease),
/// begin the attempt, insert the artefact the pod uploaded, record the executor result (which
/// also lands the capability result document on `job.payload.result`), finish the attempt, and
/// finish the job. `artefact` is `(name, sha256, bytes)`; when `None`, the attempt stored nothing.
async fn complete_media_job(
    pg: &support::Pg,
    seeded: &support::Seeded,
    kind: &str,
    job_id: Uuid,
    artefact: Option<(&str, &str, i64)>,
) -> Option<String> {
    let kinds = [kind];
    let claimed =
        conveyor_store::jobs::claim_with(&pg.runtime, seeded.tenant, 60, Some(kinds.as_slice()))
            .await
            .expect("claim the media job")
            .unwrap_or_else(|| panic!("{kind} job {job_id} is due"));
    assert_eq!(
        claimed.id, job_id,
        "the claimed job is the one the action enqueued"
    );
    let attempt = claimed.attempts;
    let lease_token = claimed.lease_token.expect("the claim holds a lease token");
    let run = conveyor_store::runner::begin(
        &pg.runtime,
        seeded.tenant,
        &NewRun {
            job_id,
            attempt,
            image: "registry.invalid/conveyor-media:test",
            namespace: "conveyor-runners",
            job_name: "audit-media-deliver",
            instruction: json!({"schema": "runner/v1", "job_id": job_id, "attempt": attempt}),
        },
    )
    .await
    .expect("begin the attempt")
    .expect("a fresh (job, attempt) inserts");

    let object_key = match artefact {
        Some((name, sha256, bytes)) => {
            let object_key = format!("tenant/{}/jobs/{job_id}/{attempt}/{name}", seeded.tenant_id);
            let inserted = conveyor_store::runner::insert_artefact(
                &pg.runtime,
                seeded.tenant,
                run.id,
                &ArtefactRow {
                    name: name.to_owned(),
                    sha256: sha256.to_owned(),
                    bytes,
                    content_type: "video/mp4".to_owned(),
                    object_key: object_key.clone(),
                },
            )
            .await
            .expect("insert the video artefact");
            assert_eq!(inserted, Inserted::New);
            Some(object_key)
        }
        None => None,
    };

    let artefacts: Vec<Value> = match artefact {
        Some((name, sha256, bytes)) => vec![json!({
            "name": name,
            "sha256": sha256,
            "bytes": bytes,
            "content_type": "video/mp4",
        })],
        None => Vec::new(),
    };
    let result = json!({
        "schema": "runner/v1",
        "job_id": job_id,
        "attempt": attempt,
        "status": "succeeded",
        "error": null,
        "artefacts": artefacts,
        "metrics": {},
        "result": {
            "status": "completed",
            "output": artefact.map(|(name, _, _)| name),
            "content_type": "video/mp4",
            "sha256": artefact.map(|(_, sha256, _)| sha256),
            "bytes": artefact.map(|(_, _, bytes)| bytes),
        },
        "started_at": "2026-12-14T00:00:00Z",
        "finished_at": "2026-12-14T00:00:01Z",
    });
    assert!(
        conveyor_store::runner::record_result(&pg.runtime, seeded.tenant, job_id, attempt, &result)
            .await
            .expect("record the attempt result")
    );
    assert!(
        conveyor_store::runner::finish(&pg.runtime, seeded.tenant, run.id, "succeeded")
            .await
            .expect("finish the attempt")
    );
    assert!(
        conveyor_store::jobs::finish_succeeded(&pg.runtime, seeded.tenant, job_id, lease_token)
            .await
            .expect("finish the job")
    );
    object_key
}

/// Complete a job through the store's result channel, as the test harness does for a media job
/// with no runner attempt: `jobs::record_result` lands the result on `payload.result` and the job
/// row is marked succeeded.
async fn complete_job_result(
    pg: &support::Pg,
    seeded: &support::Seeded,
    job_id: Uuid,
    result: Value,
) {
    conveyor_store::jobs::record_result(&pg.runtime, seeded.tenant, job_id, result)
        .await
        .expect("the result is recorded on the job");
    sqlx::query("UPDATE job SET status = 'succeeded', updated_at = now() WHERE id = $1")
        .bind(job_id)
        .execute(&pg.super_pool)
        .await
        .expect("the job is finished");
}

/// The stored document rows of one manifest entry, read from the superuser pool.
async fn document_row(
    pg: &support::Pg,
    tenant_id: Uuid,
    id: Uuid,
) -> (String, String, Option<String>, Option<String>, Value) {
    let row: (String, String, Option<String>, Option<String>, Value) = sqlx::query_as(
        "SELECT kind, status, object_key, content_hash, meta
           FROM document WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant_id)
    .bind(id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the stored document row");
    row
}

// AUD.P1.1 / AUD.P2.1 (narrated-video deliverable): the compiled video is a stored document that
// the delivery manifest names.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_compiled_video_is_stored_as_a_deliverable_document() {
    let fixture = Fixture::new().await;
    let source = fixture
        .create_document("Audit source clip", "video/mp4", &mp4_bytes())
        .await;
    let findings = fixture
        .create_document(
            "SEO audit findings",
            "text/plain",
            b"The SEO findings name their evidence sources.",
        )
        .await;

    // ── the compile row enqueues one media.compile_video job ───────────────────────────────
    let (status, compiled) = fixture
        .invoke(
            "media.compile_video",
            json!({
                "documents": {"clip.mp4": source},
                "shots": [{
                    "id": "clip",
                    "seconds": 1.5,
                    "video_url": "inputs/clip.mp4",
                }],
                "name": "seo-audit.mp4",
                "width": 640,
                "height": 360,
            }),
        )
        .await;
    assert_eq!(status, 200, "media.compile_video: {compiled}");
    let job_id = compiled["output"]["job_id"]
        .as_str()
        .expect("the compile job id")
        .parse::<Uuid>()
        .expect("a uuid");
    assert_eq!(
        newest_job(&fixture.pg, "media.compile_video").await,
        Some(job_id),
        "the compile action enqueued the job"
    );

    // ── the compile job result is recorded with its stored video/mp4 artefact ──────────────
    let sha256 = "ab".repeat(32);
    let bytes = 4096_i64;
    let object_key = complete_media_job(
        &fixture.pg,
        &fixture.seeded,
        "media.compile_video",
        job_id,
        Some(("seo-audit.mp4", sha256.as_str(), bytes)),
    )
    .await
    .expect("the compile attempt stored its video artefact");

    // ── produce.deliver stores the video document and names it in the manifest ────────────
    let (status, delivered) = fixture
        .invoke(
            "produce.deliver",
            json!({
                "documents": [findings.clone(), job_id],
                "title": "SEO audit delivery",
            }),
        )
        .await;
    assert_eq!(status, 200, "produce.deliver: {delivered}");
    let manifest_id: Uuid = delivered["output"]["manifest_document_id"]
        .as_str()
        .expect("the manifest document id")
        .parse()
        .expect("a uuid");
    let entries = delivered["output"]["entries"]
        .as_array()
        .expect("the manifest entries");
    assert_eq!(entries.len(), 2, "{delivered}");
    assert_eq!(
        entries[0]["document_id"],
        json!(findings),
        "the existing document stays the first entry: {delivered}"
    );
    let video_entry = entries
        .iter()
        .find(|entry| entry["content_type"] == json!("video/mp4"))
        .unwrap_or_else(|| panic!("no video/mp4 entry in the delivery: {delivered}"));
    assert_eq!(video_entry["status"], json!("active"), "{video_entry}");
    assert_eq!(
        video_entry["title"],
        json!("Compiled video seo-audit.mp4"),
        "{video_entry}"
    );
    assert_eq!(video_entry["content_hash"], json!(sha256), "{video_entry}");
    assert_eq!(video_entry["size_bytes"], json!(bytes), "{video_entry}");
    let video_document_id: Uuid = video_entry["document_id"]
        .as_str()
        .expect("the video document id")
        .parse()
        .expect("a uuid");

    // The stored tenant video document names the artefact's bytes and its job provenance.
    let (kind, status, stored_key, content_hash, meta) =
        document_row(&fixture.pg, fixture.seeded.tenant_id, video_document_id).await;
    assert_eq!(kind, "document");
    assert_eq!(status, "active");
    assert_eq!(
        stored_key.as_deref(),
        Some(object_key.as_str()),
        "the document addresses the runner's stored object"
    );
    assert_eq!(content_hash.as_deref(), Some(sha256.as_str()));
    assert_eq!(meta["content_type"], json!("video/mp4"));
    assert_eq!(meta["size_bytes"], json!(bytes));
    assert_eq!(meta["sha256"], json!(sha256));
    assert_eq!(meta["job_id"], json!(job_id.to_string()));
    assert_eq!(meta["job_kind"], json!("media.compile_video"));
    assert_eq!(meta["artefact"], json!("seo-audit.mp4"));
    assert_eq!(meta["action"], json!("produce.deliver"));

    // The stored delivery document's body names the compiled video document id in its entries.
    let (body, manifest_kind, category): (String, String, Option<String>) = sqlx::query_as(
        "SELECT body, kind, category FROM document WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(manifest_id)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("the stored manifest document");
    assert_eq!(manifest_kind, "export");
    assert_eq!(category.as_deref(), Some("delivery-manifest"));
    let manifest: Value = serde_json::from_str(&body).expect("the manifest body is JSON");
    assert_eq!(manifest["schema"], json!("conveyor.delivery/1"));
    let manifest_entries = manifest["entries"]
        .as_array()
        .expect("the manifest body entries");
    assert_eq!(manifest_entries.len(), 2, "{manifest}");
    assert!(
        manifest_entries.iter().any(|entry| entry["document_id"]
            == json!(video_document_id.to_string())
            && entry["content_type"] == json!("video/mp4")),
        "the deliverable document names the compiled video id: {manifest}"
    );

    // A second delivery of the same job reuses the stored video document rather than duplicating
    // it, so the manifest keeps pointing at the one deliverable.
    let (status, again) = fixture
        .invoke(
            "produce.deliver",
            json!({
                "documents": [job_id],
                "title": "SEO audit delivery (repeat)",
            }),
        )
        .await;
    assert_eq!(status, 200, "repeat produce.deliver: {again}");
    let repeat_entries = again["output"]["entries"]
        .as_array()
        .expect("the repeat entries");
    assert_eq!(repeat_entries.len(), 1, "{again}");
    assert_eq!(
        repeat_entries[0]["document_id"],
        json!(video_document_id),
        "the compiled video document is reused: {again}"
    );
}

// AUD.P1.1 / AUD.P2.1 (narrated-video deliverable): a recorded browser video follows the same
// document path, and a job-only delivery (no pre-existing document) is valid.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_recorded_browser_video_is_stored_as_a_deliverable_document() {
    let fixture = Fixture::new().await;

    let (status, recorded) = fixture
        .invoke(
            "media.record_browser",
            json!({
                "html": "<p>audit walkthrough</p>",
                "duration_ms": 1000,
                "width": 1280,
                "height": 720,
                "part_id": "audit-broll",
            }),
        )
        .await;
    assert_eq!(status, 200, "media.record_browser: {recorded}");
    let job_id = recorded["output"]["job_id"]
        .as_str()
        .expect("the recording job id")
        .parse::<Uuid>()
        .expect("a uuid");
    assert_eq!(
        newest_job(&fixture.pg, "media.record_browser").await,
        Some(job_id),
        "the record action enqueued the job"
    );

    let sha256 = "cd".repeat(32);
    let bytes = 2048_i64;
    let object_key = complete_media_job(
        &fixture.pg,
        &fixture.seeded,
        "media.record_browser",
        job_id,
        Some(("audit-broll.mp4", sha256.as_str(), bytes)),
    )
    .await
    .expect("the recording attempt stored its video artefact");

    let (status, delivered) = fixture
        .invoke(
            "produce.deliver",
            json!({
                "documents": [job_id],
                "title": "Recorded audit delivery",
            }),
        )
        .await;
    assert_eq!(status, 200, "produce.deliver: {delivered}");
    let entries = delivered["output"]["entries"]
        .as_array()
        .expect("the manifest entries");
    assert_eq!(entries.len(), 1, "{delivered}");
    assert_eq!(
        entries[0]["content_type"],
        json!("video/mp4"),
        "{delivered}"
    );
    assert_eq!(
        entries[0]["title"],
        json!("Recorded video audit-broll.mp4"),
        "{delivered}"
    );
    let video_document_id: Uuid = entries[0]["document_id"]
        .as_str()
        .expect("the video document id")
        .parse()
        .expect("a uuid");

    let (kind, status, stored_key, content_hash, meta) =
        document_row(&fixture.pg, fixture.seeded.tenant_id, video_document_id).await;
    assert_eq!(kind, "document");
    assert_eq!(status, "active");
    assert_eq!(stored_key.as_deref(), Some(object_key.as_str()));
    assert_eq!(content_hash.as_deref(), Some(sha256.as_str()));
    assert_eq!(meta["content_type"], json!("video/mp4"));
    assert_eq!(meta["job_id"], json!(job_id.to_string()));
    assert_eq!(meta["job_kind"], json!("media.record_browser"));

    // The narration mux row joins the stored video and the spoken audio into the narrated video;
    // deliver stores and names that film the same way.
    let audio = fixture
        .create_document("Audit narration", "audio/wav", &wav_bytes())
        .await;
    let audio_id = audio.parse::<Uuid>().expect("the audio document id");
    let (status, muxed) = fixture
        .invoke(
            "media.mux_video",
            json!({
                "video_document": video_document_id,
                "audio_document": audio_id,
                "output_name": "audit-narrated.mp4",
            }),
        )
        .await;
    assert_eq!(status, 200, "media.mux_video: {muxed}");
    let mux_job = muxed["output"]["job_id"]
        .as_str()
        .expect("the mux job id")
        .parse::<Uuid>()
        .expect("a uuid");
    let narrated_sha = "ef".repeat(32);
    complete_media_job(
        &fixture.pg,
        &fixture.seeded,
        "media.mux_video",
        mux_job,
        Some(("audit-narrated.mp4", narrated_sha.as_str(), 8192)),
    )
    .await
    .expect("the mux attempt stored its video artefact");

    let (status, narrated) = fixture
        .invoke(
            "produce.deliver",
            json!({
                "documents": [mux_job],
                "title": "Narrated audit delivery",
            }),
        )
        .await;
    assert_eq!(status, 200, "produce.deliver (mux): {narrated}");
    let entries = narrated["output"]["entries"]
        .as_array()
        .expect("the narrated manifest entries");
    assert_eq!(entries.len(), 1, "{narrated}");
    assert_eq!(
        entries[0]["title"],
        json!("Narrated video audit-narrated.mp4"),
        "{narrated}"
    );
    assert_eq!(entries[0]["content_type"], json!("video/mp4"), "{narrated}");
    let narrated_id: Uuid = entries[0]["document_id"]
        .as_str()
        .expect("the narrated video document id")
        .parse()
        .expect("a uuid");
    let (kind, status, _, content_hash, meta) =
        document_row(&fixture.pg, fixture.seeded.tenant_id, narrated_id).await;
    assert_eq!(kind, "document");
    assert_eq!(status, "active");
    assert_eq!(content_hash.as_deref(), Some(narrated_sha.as_str()));
    assert_eq!(meta["job_kind"], json!("media.mux_video"));
    assert_eq!(meta["job_id"], json!(mux_job.to_string()));
}

/// A job that has not succeeded, or whose attempt stored no video artefact, is refused with a
/// typed 422 and writes neither a video document nor a manifest.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_pending_or_artefactless_job_refuses_the_delivery() {
    let fixture = Fixture::new().await;

    // A pending job is refused before anything is stored.
    let (status, compiled) = fixture
        .invoke(
            "media.compile_video",
            json!({
                "shots": [{"id": "one", "seconds": 1.0}],
                "name": "pending.mp4",
            }),
        )
        .await;
    assert_eq!(status, 200, "media.compile_video: {compiled}");
    let pending = compiled["output"]["job_id"]
        .as_str()
        .expect("the job id")
        .parse::<Uuid>()
        .expect("a uuid");
    let (status, refused) = fixture
        .invoke("produce.deliver", json!({"documents": [pending]}))
        .await;
    assert_eq!(status, 422, "pending job: {refused}");
    assert_eq!(
        refused["errors"][0]["field"],
        json!("documents"),
        "{refused}"
    );
    assert_eq!(
        refused["errors"][0]["code"],
        json!("not_succeeded"),
        "{refused}"
    );

    // A succeeded recording job whose attempt stored no artefact is refused by code. A different
    // kind keeps the pending compile job above unclaimed.
    let (status, recorded) = fixture
        .invoke(
            "media.record_browser",
            json!({
                "html": "<p>empty recording</p>",
                "duration_ms": 1000,
                "width": 1280,
                "height": 720,
                "part_id": "empty-broll",
            }),
        )
        .await;
    assert_eq!(status, 200, "media.record_browser: {recorded}");
    let empty = recorded["output"]["job_id"]
        .as_str()
        .expect("the job id")
        .parse::<Uuid>()
        .expect("a uuid");
    assert!(
        complete_media_job(
            &fixture.pg,
            &fixture.seeded,
            "media.record_browser",
            empty,
            None,
        )
        .await
        .is_none(),
        "the artefactless attempt stored no object"
    );
    let (status, refused) = fixture
        .invoke("produce.deliver", json!({"documents": [empty]}))
        .await;
    assert_eq!(status, 422, "artefactless job: {refused}");
    assert_eq!(
        refused["errors"][0]["code"],
        json!("no_video_artefact"),
        "{refused}"
    );

    // An id that names neither a document nor a job keeps the original not_found refusal.
    let (status, refused) = fixture
        .invoke("produce.deliver", json!({"documents": [Uuid::now_v7()]}))
        .await;
    assert_eq!(status, 422, "unknown id: {refused}");
    assert_eq!(
        refused["errors"][0]["code"],
        json!("not_found"),
        "{refused}"
    );

    // No manifest and no video document were written by the refusals.
    let (exports, video_documents): (i64, i64) = sqlx::query_as(
        "SELECT
            count(*) FILTER (WHERE kind = 'export'),
            count(*) FILTER (WHERE meta ->> 'job_id' IS NOT NULL)
           FROM document WHERE tenant_id = $1",
    )
    .bind(fixture.seeded.tenant_id)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("count the tenant's documents");
    assert_eq!(exports, 0, "a refused delivery writes no manifest");
    assert_eq!(video_documents, 0, "a refused delivery stores no video");
}

/// A compile job whose result document was recorded through `jobs::record_result` (no runner
/// attempt row, the `complete_job` fixture shape) still yields a stored video document: the
/// result's output, sha256, bytes and content type are the artefact's identity, and the document
/// addresses the runner's upload-path key for the job's first attempt.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_recorded_compile_result_without_a_runner_attempt_stores_the_video_document() {
    let fixture = Fixture::new().await;
    let (status, compiled) = fixture
        .invoke(
            "media.compile_video",
            json!({
                "shots": [{"id": "clip", "seconds": 1.5}],
                "name": "result-only.mp4",
            }),
        )
        .await;
    assert_eq!(status, 200, "media.compile_video: {compiled}");
    let job_id = compiled["output"]["job_id"]
        .as_str()
        .expect("the compile job id")
        .parse::<Uuid>()
        .expect("a uuid");
    let sha256 = "12".repeat(32);
    let bytes = 1234_i64;
    complete_job_result(
        &fixture.pg,
        &fixture.seeded,
        job_id,
        json!({
            "status": "completed",
            "output": "result-only.mp4",
            "content_type": "video/mp4",
            "bytes": bytes,
            "sha256": sha256.clone(),
        }),
    )
    .await;

    let (status, delivered) = fixture
        .invoke(
            "produce.deliver",
            json!({
                "documents": [job_id],
                "title": "Result-only delivery",
            }),
        )
        .await;
    assert_eq!(status, 200, "produce.deliver: {delivered}");
    let entries = delivered["output"]["entries"]
        .as_array()
        .expect("the manifest entries");
    assert_eq!(entries.len(), 1, "{delivered}");
    assert_eq!(
        entries[0]["content_type"],
        json!("video/mp4"),
        "{delivered}"
    );
    assert_eq!(
        entries[0]["title"],
        json!("Compiled video result-only.mp4"),
        "{delivered}"
    );
    let video_id: Uuid = entries[0]["document_id"]
        .as_str()
        .expect("the video document id")
        .parse()
        .expect("a uuid");
    let (kind, status, object_key, content_hash, meta) =
        document_row(&fixture.pg, fixture.seeded.tenant_id, video_id).await;
    assert_eq!(kind, "document");
    assert_eq!(status, "active");
    let expected_key = format!(
        "tenant/{}/jobs/{job_id}/1/result-only.mp4",
        fixture.seeded.tenant_id
    );
    assert_eq!(object_key.as_deref(), Some(expected_key.as_str()));
    assert_eq!(content_hash.as_deref(), Some(sha256.as_str()));
    assert_eq!(meta["content_type"], json!("video/mp4"));
    assert_eq!(meta["size_bytes"], json!(bytes));
    assert_eq!(meta["job_id"], json!(job_id.to_string()));
    assert_eq!(meta["job_kind"], json!("media.compile_video"));
}
