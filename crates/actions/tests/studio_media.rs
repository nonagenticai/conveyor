//! #1749 M5V `@verify=M5V.1` (`docs/plans/merqi/M5V/video-editor-design.md` §3–§4, §11 W1/W3).
//!
//! W1 (stored-document half): a `video_project` card opens with exactly one revision-1
//! `studio.timeline/1` document, the document is canonical and structurally valid, and a second
//! tenant reads neither the card nor the timeline. The second test proves the one-timeline-per-card
//! rule (`409 timeline_exists`).
//!
//! W3 (media half): a stored document and a web URL each import as a media document, each is
//! probed by a `media.probe_video` ledger row (a video also enqueues its proxy and waveform), the
//! bin lists both, and the second tenant reads neither the bin nor the documents.
//!
//! `cargo test -p conveyor-actions --test studio_media -- --nocapture`.

#[path = "support/mod.rs"]
mod support;

use base64::Engine as _;
use conveyor_actions::{Authority, InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

struct Fixture {
    pg: support::Pg,
    alice: support::Seeded,
    bob: support::Seeded,
    board_id: Uuid,
    list_id: Uuid,
}

async fn fixture() -> Fixture {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let bob = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, 'M5V', 'M5V')
         RETURNING id",
    )
    .bind(alice.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the project");
    let board_id: Uuid = sqlx::query_scalar(
        "INSERT INTO board (tenant_id, project_id, name, position)
         VALUES ($1, $2, 'Board', 0) RETURNING id",
    )
    .bind(alice.tenant_id)
    .bind(project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the board");
    let list_id: Uuid = sqlx::query_scalar(
        "INSERT INTO list (tenant_id, board_id, name, position, kind)
         VALUES ($1, $2, 'Active', 0, 'active') RETURNING id",
    )
    .bind(alice.tenant_id)
    .bind(board_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the lane");
    Fixture {
        pg,
        alice,
        bob,
        board_id,
        list_id,
    }
}

fn request(seeded: &support::Seeded, action: &str, input: Value) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: seeded.user_id,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: Authority::Role,
        request_id: Some(format!("rid-{action}")),
        trace_id: Some(format!("trace-{action}")),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None,
    }
}

fn uuid_of(body: &Value, field: &str) -> Uuid {
    body["output"][field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {body}"))
        .parse()
        .expect("a uuid")
}

async fn invoke_as(
    fx: &Fixture,
    actor: &support::Seeded,
    action: &str,
    input: Value,
) -> Result<conveyor_actions::InvokeOutcome, conveyor_actions::ActionError> {
    invoke(
        &fx.pg.runtime,
        registry(),
        actor.tenant,
        request(actor, action, input),
    )
    .await
}

/// `@verify=M5V.1` (stored-document half): one project opens with one revision-1 timeline, and
/// the second tenant reads neither row.
#[tokio::test(flavor = "multi_thread")]
async fn a_video_project_opens_with_one_revision_one_timeline_and_is_tenant_isolated() {
    let fx = fixture().await;
    let created = invoke_as(
        &fx,
        &fx.alice,
        "studio.project_create",
        json!({
            "board_id": fx.board_id,
            "list_id": fx.list_id,
            "name": "Launch film",
            "description": "A 60-second launch cut",
        }),
    )
    .await
    .expect("studio.project_create succeeds");
    assert_eq!(created.status, 201, "{:?}", created.body);
    let card_id = uuid_of(&created.body, "card_id");
    let timeline_id = uuid_of(&created.body, "timeline_document_id");
    assert_eq!(
        created.body["output"]["version"], 1,
        "the timeline is created at revision 1: {:?}",
        created.body
    );

    // The project read returns the card, its settings, the timeline pointer and an empty bin.
    let project = invoke_as(
        &fx,
        &fx.alice,
        "studio.project_get",
        json!({"card_id": card_id}),
    )
    .await
    .expect("studio.project_get succeeds");
    let output = &project.body["output"];
    assert_eq!(output["card"]["id"], card_id.to_string());
    assert_eq!(output["card"]["card_type_code"], "video_project");
    assert_eq!(output["card"]["settings"]["schema"], "studio.project/1");
    assert_eq!(output["timeline"]["id"], timeline_id.to_string());
    assert_eq!(output["timeline"]["version"], 1);
    assert_eq!(output["role"], "admin");
    assert_eq!(output["media"], json!([]), "no media is imported in W1");
    assert!(output["last_render"].is_null());

    // The timeline read returns the canonical body at revision 1.
    let timeline = invoke_as(
        &fx,
        &fx.alice,
        "studio.timeline_get",
        json!({"document_id": timeline_id}),
    )
    .await
    .expect("studio.timeline_get succeeds");
    let output = &timeline.body["output"];
    assert_eq!(output["version"], 1);
    assert_eq!(output["revision_seq"], 1);
    assert_eq!(output["named_versions"], json!([]));
    assert_eq!(output["body"]["schema"], "studio.timeline/1");
    assert_eq!(output["body"]["timebase"]["ticks_per_second"], 90000);
    assert_eq!(
        output["body"]["timebase"]["frame_rate"],
        json!([30000, 1001])
    );
    assert_eq!(output["body"]["duration_ticks"], 0);
    let tracks = output["body"]["tracks"]
        .as_array()
        .expect("the body carries a track array");
    assert_eq!(tracks.len(), 5, "the standard preset's five tracks");

    // Exactly one revision is written, at seq 1, and the body on the row is the canonical text.
    let mut tx = begin_scoped(&fx.pg.owner, fx.alice.tenant)
        .await
        .expect("scope the revision count");
    let revisions: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM revision
          WHERE tenant_id = $1 AND entity_type = 'document' AND entity_id = $2",
    )
    .bind(fx.alice.tenant_id)
    .bind(timeline_id)
    .fetch_one(&mut *tx)
    .await
    .expect("count the timeline revisions");
    let (body, category): (String, String) =
        sqlx::query_as("SELECT body, category FROM document WHERE tenant_id = $1 AND id = $2")
            .bind(fx.alice.tenant_id)
            .bind(timeline_id)
            .fetch_one(&mut *tx)
            .await
            .expect("read the timeline row");
    tx.commit().await.expect("commit the revision count");
    assert_eq!(revisions, 1, "one created revision at seq 1");
    assert_eq!(category, "timeline");
    let parsed: Value = serde_json::from_str(&body).expect("the stored body parses");
    assert_eq!(parsed["schema"], "studio.timeline/1");
    assert_eq!(
        body,
        conveyor_domain::compare::canonical_json(&parsed),
        "the body is stored as canonical JSON"
    );

    // Tenant isolation: the second tenant reads neither the project nor the timeline.
    let project_refusal = invoke_as(
        &fx,
        &fx.bob,
        "studio.project_get",
        json!({"card_id": card_id}),
    )
    .await
    .expect_err("another tenant cannot read the project");
    assert_eq!(project_refusal.status, 404, "{project_refusal:?}");
    let timeline_refusal = invoke_as(
        &fx,
        &fx.bob,
        "studio.timeline_get",
        json!({"document_id": timeline_id}),
    )
    .await
    .expect_err("another tenant cannot read the timeline");
    assert_eq!(timeline_refusal.status, 404, "{timeline_refusal:?}");
}

/// The project owns exactly one active timeline: a second create is refused `timeline_exists`.
#[tokio::test(flavor = "multi_thread")]
async fn a_second_timeline_on_the_same_project_is_refused() {
    let fx = fixture().await;
    let created = invoke_as(
        &fx,
        &fx.alice,
        "studio.project_create",
        json!({
            "board_id": fx.board_id,
            "list_id": fx.list_id,
            "name": "One timeline",
        }),
    )
    .await
    .expect("studio.project_create succeeds");
    let card_id = uuid_of(&created.body, "card_id");
    let refusal = invoke_as(
        &fx,
        &fx.alice,
        "studio.timeline_create",
        json!({"card_id": card_id}),
    )
    .await
    .expect_err("a second active timeline is refused");
    assert_eq!(refusal.status, 409, "{refusal:?}");
    assert_eq!(refusal.code, "timeline_exists", "{refusal:?}");
}

// ── W3: the media half of M5V.1 ───────────────────────────────────────────────────────────

/// A 16-byte ISO-BMFF header: the `ftyp` box at bytes 4..8 is what a stored `video/mp4` is
/// verified by.
fn tiny_mp4() -> Vec<u8> {
    let mut bytes = vec![0x00, 0x00, 0x00, 0x18];
    bytes.extend_from_slice(b"ftypisom");
    bytes.extend_from_slice(&[0x00, 0x00, 0x02, 0x00]);
    bytes
}

fn base64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

/// The job rows of one kind, oldest first, as the dispatcher reads them.
async fn job_payloads(
    pg: &support::Pg,
    tenant: conveyor_domain::TenantId,
    kind: &str,
) -> Vec<Value> {
    let mut tx = begin_scoped(&pg.runtime, tenant).await.expect("scope jobs");
    let rows: Vec<(Value,)> = sqlx::query_as(
        "SELECT payload FROM job WHERE tenant_id = $1 AND kind = $2 ORDER BY created_at, id",
    )
    .bind(tenant.as_uuid())
    .bind(kind)
    .fetch_all(&mut *tx)
    .await
    .expect("read the job rows");
    tx.commit().await.expect("commit the job read");
    rows.into_iter().map(|(payload,)| payload).collect()
}

/// A one-route HTTP stub answering the imported URL with video/mp4 bytes.
struct UrlStub {
    base: String,
    hits: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    task: tokio::task::JoinHandle<()>,
}

impl UrlStub {
    async fn start() -> UrlStub {
        Self::start_with("video/mp4").await
    }

    async fn start_with(content_type: &'static str) -> UrlStub {
        use std::sync::Arc;
        use std::sync::atomic::AtomicUsize;

        let hits = Arc::new(AtomicUsize::new(0));
        let recorder = hits.clone();
        let app = axum::Router::new().fallback(move || {
            let recorder = recorder.clone();
            async move {
                recorder.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                (
                    [(axum::http::header::CONTENT_TYPE, content_type)],
                    tiny_mp4(),
                )
            }
        });
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the URL stub");
        let addr = listener.local_addr().expect("URL stub address");
        let task = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        UrlStub {
            base: format!("http://{addr}"),
            hits,
            task,
        }
    }
}

impl Drop for UrlStub {
    fn drop(&mut self) {
        self.task.abort();
    }
}

/// One media document's stored facts.
struct StoredMedia {
    card_id: Option<Uuid>,
    category: Option<String>,
    status: String,
    content_hash: Option<String>,
    object_key: Option<String>,
    meta: Value,
}

async fn stored_media(
    pg: &support::Pg,
    tenant: conveyor_domain::TenantId,
    id: Uuid,
) -> StoredMedia {
    let mut tx = begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the row");
    let (card_id, category, status, content_hash, object_key, meta): (
        Option<Uuid>,
        Option<String>,
        String,
        Option<String>,
        Option<String>,
        Value,
    ) = sqlx::query_as(
        "SELECT card_id, category, status, content_hash, object_key, meta
           FROM document WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .fetch_one(&mut *tx)
    .await
    .expect("read the media row");
    tx.commit().await.expect("commit the row read");
    StoredMedia {
        card_id,
        category,
        status,
        content_hash,
        object_key,
        meta,
    }
}

/// `@verify=M5V.1` (media half): a stored document and a web URL each import as a media document,
/// each is probed by a ledger job (the video also gets its proxy and waveform), the bin lists both,
/// and a second tenant reads neither the bin nor the documents.
#[tokio::test(flavor = "multi_thread")]
async fn a_stored_document_and_a_web_url_each_import_and_probe_and_stay_tenant_isolated() {
    let fx = fixture().await;
    let created = invoke_as(
        &fx,
        &fx.alice,
        "studio.project_create",
        json!({"board_id": fx.board_id, "list_id": fx.list_id, "name": "Launch film"}),
    )
    .await
    .expect("studio.project_create succeeds");
    let card_id = uuid_of(&created.body, "card_id");

    // The stored document the bin will ingest.
    let source = invoke_as(
        &fx,
        &fx.alice,
        "documents.create",
        json!({
            "title": "Camera A",
            "content_type": "video/mp4",
            "content_base64": base64(&tiny_mp4()),
        }),
    )
    .await
    .expect("documents.create succeeds");
    assert_eq!(source.status, 201, "{:?}", source.body);
    let source_id = uuid_of(&source.body, "id");

    // One import from a stored document...
    let from_document = invoke_as(
        &fx,
        &fx.alice,
        "studio.media_import",
        json!({
            "card_id": card_id,
            "source": {"document_id": source_id},
            "title": "Camera A",
            "role": "media",
        }),
    )
    .await
    .expect("studio.media_import accepts a stored document");
    assert_eq!(from_document.status, 201, "{:?}", from_document.body);
    let document_media_id = uuid_of(&from_document.body, "document_id");
    assert_eq!(
        from_document.body["output"]["probe"]["kind"],
        json!("media.probe_video")
    );
    assert!(
        from_document.body["output"]["probe"]["job_id"].is_string(),
        "the probe job is named: {:?}",
        from_document.body
    );
    assert!(
        from_document.body["output"]["proxy_job_id"].is_string(),
        "a video import enqueues its proxy: {:?}",
        from_document.body
    );

    // ...and one from a web URL.
    let stub = UrlStub::start().await;
    let from_url = invoke_as(
        &fx,
        &fx.alice,
        "studio.media_import",
        json!({
            "card_id": card_id,
            "source": {"url": format!("{}/clip.mp4", stub.base)},
            "title": "B-roll",
            "role": "media",
        }),
    )
    .await
    .expect("studio.media_import accepts a web URL");
    assert_eq!(from_url.status, 201, "{:?}", from_url.body);
    let url_media_id = uuid_of(&from_url.body, "document_id");
    assert_eq!(
        stub.hits.load(std::sync::atomic::Ordering::SeqCst),
        1,
        "the URL was fetched once"
    );
    assert_ne!(document_media_id, url_media_id);

    // Both rows are media documents linked to the project card, with the bytes' hash.
    let hash = source.body["output"]["content_hash"]
        .as_str()
        .expect("the stored source was hashed")
        .to_owned();
    for (id, source_label) in [(document_media_id, "upload"), (url_media_id, "url_ingest")] {
        let row = stored_media(&fx.pg, fx.alice.tenant, id).await;
        assert_eq!(row.card_id, Some(card_id), "the row is linked to the card");
        assert_eq!(row.category.as_deref(), Some("media"));
        assert_eq!(row.status, "active");
        assert_eq!(row.content_hash.as_deref(), Some(hash.as_str()));
        assert!(row.object_key.is_some(), "the media document has bytes");
        assert_eq!(row.meta["studio"]["role"], json!("media"));
        assert_eq!(row.meta["studio"]["source"], json!(source_label));
        assert_eq!(row.meta["content_type"], json!("video/mp4"));
    }

    // The bin lists both, newest first, and the W1 project read sees them too.
    let listed = invoke_as(
        &fx,
        &fx.alice,
        "studio.media_list",
        json!({"card_id": card_id, "role": "media", "limit": 50}),
    )
    .await
    .expect("studio.media_list succeeds");
    let items = listed.body["output"]["items"]
        .as_array()
        .unwrap_or_else(|| panic!("the bin is a page: {:?}", listed.body));
    assert_eq!(items.len(), 2, "{:?}", listed.body);
    let sources: Vec<&str> = items
        .iter()
        .filter_map(|item| item["source"].as_str())
        .collect();
    assert!(sources.contains(&"upload"), "{sources:?}");
    assert!(sources.contains(&"url_ingest"), "{sources:?}");
    for item in items {
        assert_eq!(item["role"], json!("media"));
        assert_eq!(item["content_type"], json!("video/mp4"));
        assert_eq!(item["content_hash"], json!(hash));
    }
    let project = invoke_as(
        &fx,
        &fx.alice,
        "studio.project_get",
        json!({"card_id": card_id}),
    )
    .await
    .expect("studio.project_get succeeds");
    assert_eq!(
        project.body["output"]["media"].as_array().map(Vec::len),
        Some(2)
    );

    // Each import is probed by a real ledger row over the stored document; the video also gets
    // its §6.3 proxy and waveform jobs.
    let probes = job_payloads(&fx.pg, fx.alice.tenant, "media.probe_video").await;
    assert_eq!(probes.len(), 2, "{probes:?}");
    let mut probed: Vec<String> = probes
        .iter()
        .map(|payload| {
            assert_eq!(payload["params"]["input"], json!("media.mp4"));
            payload["inputs"][0]["document_id"]
                .as_str()
                .expect("the probe declares its input document")
                .to_owned()
        })
        .collect();
    probed.sort();
    let mut expected = vec![document_media_id.to_string(), url_media_id.to_string()];
    expected.sort();
    assert_eq!(probed, expected);
    for kind in ["media.proxy", "media.waveform"] {
        let jobs = job_payloads(&fx.pg, fx.alice.tenant, kind).await;
        assert_eq!(jobs.len(), 2, "{kind}: {jobs:?}");
        assert_eq!(jobs[0]["params"]["source"], json!("media.mp4"), "{kind}");
        assert_eq!(
            jobs[0]["inputs"][0]["content_type"],
            json!("video/mp4"),
            "{kind}"
        );
    }

    // The second tenant reads neither the bin nor the imported documents.
    let refused = invoke_as(
        &fx,
        &fx.bob,
        "studio.media_list",
        json!({"card_id": card_id, "limit": 50}),
    )
    .await
    .expect_err("another tenant cannot list this bin");
    assert_eq!(refused.status, 404, "{refused:?}");
    for media_id in [document_media_id, url_media_id] {
        let refused = invoke_as(&fx, &fx.bob, "documents.get", json!({"id": media_id}))
            .await
            .expect_err("another tenant cannot read a media document");
        assert_eq!(refused.status, 404, "{refused:?}");
    }
    let refused = invoke_as(
        &fx,
        &fx.bob,
        "studio.media_import",
        json!({
            "card_id": card_id,
            "source": {"document_id": source_id},
            "title": "Stolen",
            "role": "media",
        }),
    )
    .await
    .expect_err("another tenant cannot import into this card");
    assert_eq!(refused.status, 404, "{refused:?}");
}

/// A non-media source document is the caller's 422, never a stored asset the executor cannot read.
#[tokio::test(flavor = "multi_thread")]
async fn a_non_media_source_document_is_refused() {
    let fx = fixture().await;
    let created = invoke_as(
        &fx,
        &fx.alice,
        "studio.project_create",
        json!({"board_id": fx.board_id, "list_id": fx.list_id, "name": "Refusals"}),
    )
    .await
    .expect("studio.project_create succeeds");
    let card_id = uuid_of(&created.body, "card_id");
    let text = invoke_as(
        &fx,
        &fx.alice,
        "documents.create",
        json!({
            "title": "A note",
            "content_type": "text/plain",
            "content_base64": base64(b"not media"),
        }),
    )
    .await
    .expect("documents.create succeeds");
    let text_id = uuid_of(&text.body, "id");
    let refused = invoke_as(
        &fx,
        &fx.alice,
        "studio.media_import",
        json!({
            "card_id": card_id,
            "source": {"document_id": text_id},
            "title": "A note",
            "role": "media",
        }),
    )
    .await
    .expect_err("a text document is not a media asset");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert_eq!(refused.code, "action-invalid-input");
    // A URL answer that is not a media type is refused the same way, and no document lands.
    let stub = UrlStub::start_with("text/plain").await;
    let refused = invoke_as(
        &fx,
        &fx.alice,
        "studio.media_import",
        json!({
            "card_id": card_id,
            "source": {"url": format!("{}/page", stub.base)},
            "title": "A page",
            "role": "media",
        }),
    )
    .await
    .expect_err("a text/plain URL answer is not a media asset");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert_eq!(refused.code, "action-invalid-input");
    let listed = invoke_as(
        &fx,
        &fx.alice,
        "studio.media_list",
        json!({"card_id": card_id, "limit": 50}),
    )
    .await
    .expect("studio.media_list succeeds");
    assert_eq!(
        listed.body["output"]["items"].as_array().map(Vec::len),
        Some(0),
        "no refused import leaves a row: {:?}",
        listed.body
    );
}
