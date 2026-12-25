//! #1976 DS4 — one `decks.animate` invocation renders one motion page per slide, enqueues one
//! `media.produce_video` animation job per slide, polls them to one deadline, stores each clip
//! and assembles the clips into one video.
//!
//! The composer is a detached handler: it holds the pool, never the invocation transaction, so it
//! can enqueue runner jobs and read their completion back while a worker finishes each one. The
//! stub below is that worker's minimum: it turns every composed media job into a succeeded attempt
//! carrying the `video/mp4` artefact the job declared — and, in the degradation test, fails the
//! first animated clip so the still fallback has to run.
//!
//! Invocations go through `conveyor_actions::invoke` with `Authority::Internal`, the detached
//! arm's only door, exactly as the workflow engine dispatches a step.

use crate::support;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use conveyor_actions::invoke::{Authority, InvokeRequest};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

/// The fixture's environment is process-global; the tests run one at a time, as the sibling
/// media suites do.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

const ACTION: &str = "decks.animate";
const PRODUCE_KIND: &str = "media.produce_video";
const COMPILE_KIND: &str = "media.compile_video";
const MUX_KIND: &str = "media.mux_video";

/// A two-slide deck: a title card and a bullets card, both of which the page writer renders
/// without any image file.
fn deck() -> Value {
    json!({
        "title": "Deck animation",
        "slides": [
            {"layout": "title", "title": "Opening", "subtitle": "synthetic"},
            {"layout": "bullets", "title": "Findings", "bullets": ["one", "two", "three"]},
        ],
    })
}

fn request(seeded: &support::Seeded, input: Value) -> InvokeRequest {
    InvokeRequest {
        action: ACTION.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: seeded.user_id,
        actor_kind: "service".to_owned(),
        role: conveyor_auth::Role::KataExecutor,
        policy: Default::default(),
        authority: Authority::Internal,
        request_id: Some("deck-animate".to_owned()),
        trace_id: None,
        depth: 0,
        app_key: "conveyor".to_owned(),
        usage: None,
        credential_alias: None,
    }
}

/// How the stub worker treats the composed media jobs it finds.
#[derive(Clone, Copy)]
enum Stub {
    /// Every composed job succeeds with its declared `video/mp4` artefact.
    Succeeds,
    /// The first `media.produce_video` job fails; the still fallback and everything after it
    /// succeeds.
    FailsTheFirstClip,
}

/// A minimal runner worker: every composed job becomes a succeeded attempt whose single
/// `runner_artefact` is the `video/mp4` file the job's instruction declared, or — in the failure
/// mode — the first clip job becomes `failed` with a recorded error.
///
/// It reads and writes through the superuser pool, so the rows it writes are exactly the ones the
/// composer's tenant-scoped reads (`store::jobs::get`, `store::runner::*`) must find.
fn spawn_worker(pg: &support::Pg, tenant_id: Uuid, stub: Stub) -> tokio::task::JoinHandle<()> {
    let pool = pg.super_pool.clone();
    let clips = Arc::new(AtomicUsize::new(0));
    tokio::spawn(async move {
        loop {
            let jobs: Vec<(Uuid, String, String)> = sqlx::query_as(
                "SELECT id, kind,
                        coalesce(payload -> 'outputs' -> 0 ->> 'name', 'produce.mp4')
                   FROM job
                  WHERE tenant_id = $1
                    AND status IN ('pending', 'running')
                    AND kind IN ($2, $3, $4)
                  ORDER BY created_at, id",
            )
            .bind(tenant_id)
            .bind(PRODUCE_KIND)
            .bind(COMPILE_KIND)
            .bind(MUX_KIND)
            .fetch_all(&pool)
            .await
            .expect("the stub reads the composed jobs");
            for (job_id, kind, name) in jobs {
                if matches!(stub, Stub::FailsTheFirstClip)
                    && kind == PRODUCE_KIND
                    && clips.fetch_add(1, Ordering::SeqCst) == 0
                {
                    sqlx::query(
                        "UPDATE job
                            SET status = 'failed',
                                last_error = 'the stub clip failed',
                                updated_at = now()
                          WHERE id = $1",
                    )
                    .bind(job_id)
                    .execute(&pool)
                    .await
                    .expect("the stub fails the first clip");
                    continue;
                }
                finish_with_artefact(&pool, tenant_id, job_id, &name).await;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
    })
}

/// Mark one job succeeded with a stored `video/mp4` artefact, in one transaction: the composer
/// reads the job, then the attempt, then the artefact, so all three land together.
async fn finish_with_artefact(pool: &PgPool, tenant_id: Uuid, job_id: Uuid, name: &str) {
    let mut tx = pool.begin().await.expect("the stub's transaction");
    let run_id: Uuid = sqlx::query_scalar(
        "INSERT INTO runner_run
             (tenant_id, job_id, attempt, image, namespace, job_name, instruction, status)
         VALUES ($1, $2, 1, 'stub-media', 'stub', 'stub-job', '{}'::jsonb, 'succeeded')
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(job_id)
    .fetch_one(&mut *tx)
    .await
    .expect("the stub's succeeded attempt");
    sqlx::query(
        "INSERT INTO runner_artefact
             (tenant_id, run_id, name, sha256, bytes, content_type, object_key)
         VALUES ($1, $2, $3, $4, 4096, 'video/mp4', $5)",
    )
    .bind(tenant_id)
    .bind(run_id)
    .bind(name)
    // The schema's own shape: 64 lowercase hex characters.
    .bind("ab".repeat(32))
    .bind(format!("tenant/{tenant_id}/jobs/{job_id}/1/{name}"))
    .execute(&mut *tx)
    .await
    .expect("the stub's stored artefact");
    sqlx::query(
        "UPDATE job SET status = 'succeeded', last_error = NULL, updated_at = now() WHERE id = $1",
    )
    .bind(job_id)
    .execute(&mut *tx)
    .await
    .expect("the stub finishes the job");
    tx.commit().await.expect("the stub commits the finish");
}

/// Every composed job, in creation order, with the payload the dispatcher reads.
async fn composed_jobs(pool: &PgPool, tenant_id: Uuid) -> Vec<(String, String, Value)> {
    sqlx::query_as(
        "SELECT kind, status, payload
           FROM job
          WHERE tenant_id = $1 AND kind IN ($2, $3, $4)
          ORDER BY created_at, id",
    )
    .bind(tenant_id)
    .bind(PRODUCE_KIND)
    .bind(COMPILE_KIND)
    .bind(MUX_KIND)
    .fetch_all(pool)
    .await
    .expect("the composed jobs")
}

// @verify=DECKMOTION.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn one_invocation_renders_stores_and_assembles_every_slide() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    // The declaration the unit fixes: an internal, spending, tenant-scoped action whose budget
    // covers the whole chain, dispatched through the detached arm.
    let spec = conveyor_actions::registry()
        .get(ACTION)
        .expect("decks.animate is registered");
    assert_eq!(spec.kind, conveyor_actions::ActionKind::Internal);
    assert_eq!(spec.effect.as_str(), "spend");
    assert_eq!(spec.timeout_ms, 900_000);
    assert!(
        matches!(spec.handler, conveyor_actions::HandlerRef::Detached(_)),
        "the composer must hold the pool, not an invocation transaction"
    );

    let worker = spawn_worker(&pg, seeded.tenant_id, Stub::Succeeds);
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            &seeded,
            json!({
                "deck": deck(),
                "motion": {
                    "style": "editorial",
                    "project_id": "deck-animate-test",
                    "fps": 24,
                    "width": 1280,
                    "height": 720,
                },
                "slide_durations_ms": [1500, 2500],
                "output_name": "deck.mp4",
            }),
        ),
    )
    .await
    .expect("the composer succeeds");
    worker.abort();

    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let output = &outcome.body["output"];
    let clip_ids: Vec<Uuid> = output["clip_document_ids"]
        .as_array()
        .expect("clip_document_ids")
        .iter()
        .map(|id| Uuid::parse_str(id.as_str().expect("a clip id")).expect("a UUID"))
        .collect();
    assert_eq!(clip_ids.len(), 2, "one clip per slide: {}", outcome.body);
    let video_id = output["video_document_id"]
        .as_str()
        .and_then(|id| Uuid::parse_str(id).ok())
        .expect("the assembled video document id");
    assert!(
        output["degraded_slides"]
            .as_array()
            .is_some_and(Vec::is_empty),
        "nothing degraded: {}",
        outcome.body
    );

    // The returned plan hash is the motion plan's own identity, recomputed here from the same
    // deck, style, seed and durations.
    let model: conveyor_deck::Deck = serde_json::from_value(deck()).expect("the deck model");
    let plan = conveyor_motion::plan_deck(
        &model,
        conveyor_motion::Style::Editorial,
        conveyor_motion::stable_seed("deck-animate-test"),
        &[1500, 2500],
    )
    .expect("the plan");
    assert_eq!(
        output["plan_hash"],
        json!(conveyor_motion::plan_hash(&plan)),
        "the returned plan hash"
    );

    // Every stored clip and the assembled video are active documents naming the runner's bytes.
    let documents: Vec<(Uuid, String, String, String, String)> = sqlx::query_as(
        "SELECT id, kind, status, object_key, content_hash
           FROM document WHERE tenant_id = $1 ORDER BY created_at, id",
    )
    .bind(seeded.tenant_id)
    .fetch_all(&pg.super_pool)
    .await
    .expect("the stored documents");
    assert_eq!(documents.len(), 3, "two clips and the video: {documents:?}");
    for (id, kind, status, object_key, hash) in &documents {
        assert_eq!((kind.as_str(), status.as_str()), ("document", "active"));
        assert_eq!(hash.len(), 64, "document {id} carries its bytes' sha256");
        assert!(
            object_key.starts_with(&format!("tenant/{}/jobs/", seeded.tenant_id)),
            "document {id} names the object the runner stored: {object_key}"
        );
    }
    let stored: Vec<Uuid> = documents.iter().map(|document| document.0).collect();
    for clip in &clip_ids {
        assert!(stored.contains(clip), "clip {clip} is stored");
    }
    assert!(stored.contains(&video_id), "the assembled video is stored");

    // Exactly the composed jobs, in order: one clip per slide, then the assembly.
    let jobs = composed_jobs(&pg.super_pool, seeded.tenant_id).await;
    let kinds: Vec<&str> = jobs.iter().map(|job| job.0.as_str()).collect();
    assert_eq!(
        kinds,
        [PRODUCE_KIND, PRODUCE_KIND, COMPILE_KIND],
        "clips in slide order, then the compile"
    );
    assert!(jobs.iter().all(|job| job.1 == "succeeded"), "{jobs:?}");

    // Each clip job carries its slide's page, real duration and the caller's canvas.
    for (index, (part_id, duration_ms)) in [("slide-0001", 1500_u64), ("slide-0002", 2500)]
        .iter()
        .enumerate()
    {
        let params = &jobs[index].2["params"];
        assert_eq!(params["part_id"], json!(part_id));
        assert_eq!(params["duration_ms"], json!(duration_ms));
        assert_eq!(params["fps"], json!(24));
        assert_eq!(params["width"], json!(1280));
        assert_eq!(params["height"], json!(720));
        let html = params["html"].as_str().expect("the slide's page");
        assert!(
            html.contains("window.render = function (t_ms)"),
            "slide {part_id} carries the motion page: {html}"
        );
        assert!(
            !html.contains("http://") && !html.contains("https://"),
            "the page is self-contained: {html}"
        );
    }

    // The compile consumes the two stored clips, in slide order, on a 1.5 s / 2.5 s timeline.
    let compile = &jobs[2].2;
    let inputs = compile["inputs"].as_array().expect("the compile's inputs");
    assert_eq!(inputs.len(), 2, "{compile}");
    let clips: Vec<(String, Uuid)> = inputs
        .iter()
        .map(|input| {
            (
                input["name"].as_str().expect("an input name").to_owned(),
                Uuid::parse_str(input["document_id"].as_str().expect("an input id"))
                    .expect("a UUID"),
            )
        })
        .collect();
    assert_eq!(clips[0].0, "clip-0001.mp4");
    assert_eq!(
        clips[0].1, clip_ids[0],
        "the first input is the first slide"
    );
    assert_eq!(clips[1].0, "clip-0002.mp4");
    assert_eq!(clips[1].1, clip_ids[1]);

    let shots = compile["params"]["shots"].as_array().expect("the shots");
    assert_eq!(shots.len(), 2, "{compile}");
    assert_eq!(shots[0]["id"], json!("clip-0001"));
    assert_eq!(shots[0]["video_url"], json!("inputs/clip-0001.mp4"));
    assert_eq!(shots[0]["seconds"], json!(1.5));
    assert_eq!(shots[1]["id"], json!("clip-0002"));
    assert_eq!(shots[1]["video_url"], json!("inputs/clip-0002.mp4"));
    assert_eq!(shots[1]["seconds"], json!(2.5));
    assert_eq!(compile["params"]["cadence"], json!(24));
    assert_eq!(compile["params"]["width"], json!(1280));
    assert_eq!(compile["params"]["height"], json!(720));
    assert_eq!(compile["params"]["name"], json!("deck.mp4"));

    // The assembled document is backed by the compile's own artefact.
    let video_key: String =
        sqlx::query_scalar("SELECT object_key FROM document WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(video_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the assembled document");
    assert!(
        video_key.ends_with("/deck.mp4"),
        "the video names the compile artefact: {video_key}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_failed_clip_degrades_to_a_still_and_is_named() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let worker = spawn_worker(&pg, seeded.tenant_id, Stub::FailsTheFirstClip);
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            &seeded,
            json!({
                "deck": deck(),
                "slide_durations_ms": [1200, 900],
                "fallback": "still",
            }),
        ),
    )
    .await
    .expect("the composer degrades instead of failing");
    worker.abort();

    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let output = &outcome.body["output"];
    assert_eq!(
        output["degraded_slides"],
        json!([1]),
        "the first slide is named by its 1-based number: {}",
        outcome.body
    );
    let clip_ids = output["clip_document_ids"]
        .as_array()
        .expect("clip_document_ids");
    assert_eq!(clip_ids.len(), 2, "both slides still yield a clip");
    assert!(
        output["video_document_id"].is_string(),
        "the assembled video is still produced: {}",
        outcome.body
    );

    // The failed animated clip, the still that replaced it, the second slide's clip and the
    // assembly: four jobs, in creation order.
    let jobs = composed_jobs(&pg.super_pool, seeded.tenant_id).await;
    let kinds: Vec<&str> = jobs.iter().map(|job| job.0.as_str()).collect();
    let statuses: Vec<&str> = jobs.iter().map(|job| job.1.as_str()).collect();
    assert_eq!(
        kinds,
        [PRODUCE_KIND, PRODUCE_KIND, PRODUCE_KIND, COMPILE_KIND],
        "{jobs:?}"
    );
    assert_eq!(
        statuses,
        ["failed", "succeeded", "succeeded", "succeeded"],
        "the first animated clip failed; the still and the rest succeeded"
    );

    // The still replacement is a produce_video job for the SAME slide and duration, whose page is
    // the settled still (no render script).
    let still = &jobs[2].2["params"];
    assert_eq!(still["part_id"], json!("slide-0001-still"));
    assert_eq!(still["duration_ms"], json!(1200));
    let html = still["html"].as_str().expect("the still's page");
    assert!(
        !html.contains("window.render"),
        "the fallback is a still page: {html}"
    );

    // The first clip document is backed by the still job's own artefact.
    let first_clip = Uuid::parse_str(clip_ids[0].as_str().expect("a clip id")).expect("a UUID");
    let still_job: Uuid = sqlx::query_scalar(
        "SELECT id FROM job
          WHERE tenant_id = $1 AND kind = $2
            AND payload -> 'params' ->> 'part_id' = 'slide-0001-still'",
    )
    .bind(seeded.tenant_id)
    .bind(PRODUCE_KIND)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the still job");
    let key: String =
        sqlx::query_scalar("SELECT object_key FROM document WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(first_clip)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the degraded clip's document");
    assert!(
        key.contains(&format!("/jobs/{still_job}/")),
        "the degraded clip names the still job's artefact: {key}"
    );
}

// @verify=DECKMOTION.7
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn every_refusal_is_typed_and_enqueues_nothing() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let many_slides = json!({
        "title": "Too many",
        "slides": (0..25)
            .map(|index| json!({"layout": "title", "title": format!("slide {index}")}))
            .collect::<Vec<_>>(),
    });
    let empty_bullets = json!({
        "title": "Broken",
        "slides": [{"layout": "bullets", "title": "none", "bullets": []}],
    });
    let escaping_image = json!({
        "title": "Escaping",
        "slides": [{"layout": "image", "title": null, "image": "../escape.png", "caption": null}],
    });
    let missing_image = json!({
        "title": "Missing",
        "slides": [{"layout": "image", "title": null, "image": "deck-animate-does-not-exist.png", "caption": null}],
    });

    let mut refusals: Vec<(Value, &str, &str)> = vec![
        (
            json!({"deck": deck(), "base": "/etc"}),
            "base",
            "invalid_value",
        ),
        (json!({"deck": many_slides}), "deck", "too_many_slides"),
        (json!({"deck": empty_bullets}), "deck", "empty_bullets"),
        (
            json!({"deck": escaping_image}),
            "deck",
            "image_escapes_base",
        ),
        (json!({"deck": missing_image}), "deck", "image_missing"),
        (
            json!({"deck": deck(), "slide_durations_ms": [1000, 2000, 3000]}),
            "slide_durations_ms",
            "duration_count",
        ),
        (
            json!({"deck": deck(), "slide_durations_ms": [50]}),
            "slide_durations_ms",
            "invalid_value",
        ),
        (
            json!({"deck": deck(), "motion": {"seed": 3, "project_id": "p"}}),
            "motion.seed",
            "one_of",
        ),
        (
            json!({"deck": deck(), "motion": {"fps": 0}}),
            "motion.fps",
            "invalid_value",
        ),
        (
            json!({"deck": deck(), "motion": {"width": 63}}),
            "motion.width",
            "invalid_value",
        ),
        (
            json!({"deck": deck(), "motion": {"brand": {"accent": "orange"}}}),
            "motion.brand.accent",
            "invalid_value",
        ),
        (
            json!({"deck": deck(), "assemble": false, "output_name": "deck.mp4"}),
            "output_name",
            "invalid_value",
        ),
        (
            json!({"deck": deck(), "output_name": "../deck.mp4"}),
            "output_name",
            "invalid_value",
        ),
        (
            json!({
                "deck": deck(),
                "assemble": false,
                "narration": {"audio_document": Uuid::now_v7().to_string()},
            }),
            "narration",
            "invalid_value",
        ),
    ];

    // #1802 owns the mux leg: on a build without `media.mux_video` the narration is refused up
    // front with the typed code, never silently dropped.
    if conveyor_actions::registry().get(MUX_KIND).is_none() {
        refusals.push((
            json!({
                "deck": deck(),
                "narration": {"audio_document": Uuid::now_v7().to_string()},
            }),
            "narration",
            "mux_unavailable",
        ));
    }

    for (input, field, code) in refusals {
        let error = conveyor_actions::invoke(
            &pg.runtime,
            conveyor_actions::registry(),
            seeded.tenant,
            request(&seeded, input.clone()),
        )
        .await
        .expect_err("the input is refused");
        assert_eq!(error.status, 422, "{input}: {error:?}");
        assert_eq!(
            error.errors[0].field, field,
            "{input}: {}",
            error.errors[0].detail
        );
        assert_eq!(error.errors[0].code, code, "{input}: {error:?}");
    }

    let jobs: i64 = sqlx::query_scalar("SELECT count(*) FROM job WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count the jobs");
    assert_eq!(jobs, 0, "a refusal enqueues nothing");
    let documents: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM document WHERE tenant_id = $1 AND meta ->> 'action' = $2",
    )
    .bind(seeded.tenant_id)
    .bind(ACTION)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the documents");
    assert_eq!(documents, 0, "a refusal writes no document");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_direct_http_and_mcp_caller_is_the_same_typed_403() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    // The composer is the engine's own step: a direct HTTP caller is the detached arm's 403,
    // with the same typed code on /mcp.
    let (status, refused) = running
        .invoke(
            ACTION,
            "dev:alice",
            json!({"deck": deck()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 403, "{refused}");
    assert_eq!(refused["type"], "internal_action", "{refused}");

    let mut mcp = support::Mcp::connect(&running, "dev:alice").await;
    let result = mcp
        .call("decks_animate", json!({"deck": deck()}), None)
        .await;
    assert_eq!(
        result["isError"],
        json!(true),
        "MCP must report the refusal: {result}"
    );
    assert_eq!(
        result["structuredContent"]["type"],
        json!("internal_action"),
        "the same typed refusal as HTTP: {result}"
    );

    running.shutdown().await;
}

fn request_for(seeded: &support::Seeded, action: &str, input: Value) -> InvokeRequest {
    let mut invocation = request(seeded, input);
    invocation.action = action.to_owned();
    invocation
}

/// A complete theme profile with colours and a font distinct from the motion page defaults.
fn theme_profile() -> Value {
    json!({
        "name": "Brand",
        "palette": {
            "background": "#101418",
            "surface": "#1A2026",
            "border": "#2D3640",
            "text": "#EEEEEE",
            "muted": "#8FA3B8",
            "accent": "#01689B",
            "accent_strong": "#004F78",
            "accent_soft": "#E5F0F6"
        },
        "font_family": "IBM Plex Sans",
        "radius": 8
    })
}

fn themed_deck() -> Value {
    json!({
        "title": "Themed deck",
        "slides": [
            {"layout": "title", "title": "Opening", "subtitle": "synthetic"},
            {"layout": "bullets", "title": "Agenda", "bullets": ["one", "two"]}
        ],
    })
}

/// The stored `.thmx` archive's theme XML, extracted by decoding the inline base64 response.
fn standalone_theme_xml(body: &Value) -> String {
    use base64::Engine as _;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(
            body["output"]["base64"]
                .as_str()
                .expect("the inline thmx base64"),
        )
        .expect("the thmx base64 decodes");
    String::from_utf8_lossy(&bytes).into_owned()
}

/// An in-force earned auto waiver for `decks.render` in the seeded tenant, so the standalone
/// deck writer comparison keeps its subject while the WP-M6 D3 gate reads the tenant policy.
async fn allow_decks_render(pg: &support::Pg, tenant: conveyor_domain::TenantId) {
    let mut tx = conveyor_store::scope::begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the decks.render approval policy");
    conveyor_store::approval_policy::set(
        &mut tx,
        tenant,
        &conveyor_store::approval_policy::ApprovalPolicy {
            action: "decks.render".to_owned(),
            approval: conveyor_store::approval_policy::ApprovalRequirement::Waived,
            self_approval: conveyor_store::approval_policy::SelfApproval::Forbidden,
            approver_kind: conveyor_domain::development::ApproverKind::Auto,
            conditions: json!({"max_reverts": 0}),
            expires_at: Some(chrono::Utc::now() + chrono::Duration::days(1)),
            required_decisions: 1,
        },
        None,
    )
    .await
    .expect("seed the decks.render waiver");
    tx.commit().await.expect("commit the decks.render waiver");
}

/// Invoke `decks.animate` over the stub worker and return the two generated motion pages.
async fn animate_pages(pg: &support::Pg, seeded: &support::Seeded, input: Value) -> Vec<String> {
    let before = composed_jobs(&pg.super_pool, seeded.tenant_id).await.len();
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(seeded, input),
    )
    .await
    .expect("the composed deck animates");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let jobs = composed_jobs(&pg.super_pool, seeded.tenant_id).await;
    let pages: Vec<String> = jobs[before..]
        .iter()
        .filter_map(|(_, _, payload)| payload["params"]["html"].as_str().map(str::to_owned))
        .collect();
    assert_eq!(pages.len(), 2, "one motion page per slide: {jobs:?}");
    pages
}

fn assert_theme_page(page: &str) {
    for needle in [
        "#101418",
        "#1A2026",
        "#2D3640",
        "#EEEEEE",
        "#8FA3B8",
        "#01689B",
        "#004F78",
        "#E5F0F6",
        "rgba(1,104,155,0.32)",
        "font-family:\"IBM Plex Sans\",sans-serif",
        "border-radius:8px",
    ] {
        assert!(
            page.contains(needle),
            "the motion page carries {needle}: {page}"
        );
    }
    assert!(
        !page.contains("#0b0f14"),
        "the default background was overridden: {page}"
    );
}

fn assert_theme_xml(xml: &str) {
    assert!(
        xml.contains("typeface=\"IBM Plex Sans\""),
        "the standalone deck theme names the profile font: {xml}"
    );
    for hex in ["101418", "EEEEEE", "8FA3B8", "01689B"] {
        assert!(
            xml.contains(&format!("val=\"{hex}\"")),
            "the standalone deck theme carries {hex}: {xml}"
        );
    }
}

/// DI-5.5 — a named, inline and stored design-theme profile resolve in `decks.animate` exactly
/// as the standalone deck writer resolves them: named keeps the fixed palette (and clears a
/// deck theme), inline and stored profiles apply the profile's colours and font family to every
/// motion page, and unknown names, invalid profiles and non-theme documents are refused by field.
// @verify=DI-5.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn theme_profile_matches_standalone_deck() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    allow_decks_render(&pg, seeded.tenant).await;
    let running = support::Running::start(&pg).await;
    let worker = spawn_worker(&pg, seeded.tenant_id, Stub::Succeeds);

    // The standalone deck writer's inline resolution: the same profile becomes theme1.xml.
    let standalone = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request_for(
            &seeded,
            "decks.render",
            json!({
                "deck": themed_deck(),
                "format": "thmx",
                "theme": theme_profile(),
            }),
        ),
    )
    .await
    .expect("the standalone deck renders with the inline theme");
    assert_eq!(standalone.status, 200, "{}", standalone.body);
    assert_theme_xml(&standalone_theme_xml(&standalone.body));

    // Named `conveyor`: the fixed palette and default font, clearing a deck-embedded theme.
    // The embedded profile is deliberately invalid so only an implementation that really clears
    // it before the deck model validates can succeed (the motion page never reads `deck.theme`).
    let mut deck_with_invalid_theme = themed_deck();
    deck_with_invalid_theme["theme"] = json!({"palette": {"background": "#101418"}});
    let refused = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            &seeded,
            json!({
                "deck": deck_with_invalid_theme,
                "assemble": false,
                "slide_durations_ms": [1000, 1000],
            }),
        ),
    )
    .await
    .expect_err("without an action theme the deck's invalid embedded theme is refused");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert_eq!(refused.errors[0].code, "invalid_theme", "{refused:?}");

    let standalone_named = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request_for(
            &seeded,
            "decks.render",
            json!({
                "deck": deck_with_invalid_theme,
                "format": "pptx",
                "theme": "conveyor",
            }),
        ),
    )
    .await
    .expect("the standalone deck writer clears the deck theme for a named theme");
    assert_eq!(
        standalone_named.status, 200,
        "the standalone deck writer clears the deck theme for a named theme: {}",
        standalone_named.body
    );

    let pages = animate_pages(
        &pg,
        &seeded,
        json!({
            "deck": deck_with_invalid_theme,
            "theme": "conveyor",
            "assemble": false,
            "slide_durations_ms": [1000, 1000],
        }),
    )
    .await;
    for page in &pages {
        assert!(
            page.contains("#0b0f14"),
            "named conveyor keeps the fixed background: {page}"
        );
        assert!(
            page.contains("#59c2ff"),
            "named conveyor keeps the fixed accent: {page}"
        );
        assert!(
            page.contains("font-family:system-ui,-apple-system,\"Segoe UI\",sans-serif"),
            "named conveyor keeps the fixed font stack: {page}"
        );
        assert!(
            !page.contains("#101418"),
            "the named theme clears the deck's embedded theme: {page}"
        );
    }

    // Inline profile on the action theme: colours and font family reach every slide page.
    let pages = animate_pages(
        &pg,
        &seeded,
        json!({
            "deck": themed_deck(),
            "theme": theme_profile(),
            "assemble": false,
            "slide_durations_ms": [1000, 1000],
        }),
    )
    .await;
    for page in &pages {
        assert_theme_page(page);
    }

    // A stored design-theme document, wrapped with its provenance as the analysis unit stores
    // it; the standalone writer and decks.animate resolve it identically.
    let design_theme = json!({
        "profile": theme_profile(),
        "provenance": {"source": "test"},
    })
    .to_string();
    let encoded = {
        use base64::Engine as _;
        base64::engine::general_purpose::STANDARD.encode(design_theme.as_bytes())
    };
    let (status, body) = running
        .invoke(
            "documents.create",
            "dev:alice",
            json!({
                "title": "Brand design theme",
                "content_type": "application/json",
                "meta": {"kind": "design-theme"},
                "content_base64": encoded,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let theme_document_id = body["output"]["id"]
        .as_str()
        .expect("the stored design-theme document id")
        .to_owned();

    let standalone = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request_for(
            &seeded,
            "decks.render",
            json!({
                "deck": themed_deck(),
                "format": "thmx",
                "theme": {"document_id": theme_document_id},
            }),
        ),
    )
    .await
    .expect("the standalone deck renders with the stored theme document");
    assert_eq!(standalone.status, 200, "{}", standalone.body);
    assert_theme_xml(&standalone_theme_xml(&standalone.body));

    let pages = animate_pages(
        &pg,
        &seeded,
        json!({
            "deck": themed_deck(),
            "theme": {"document_id": theme_document_id},
            "assemble": false,
            "slide_durations_ms": [1000, 1000],
        }),
    )
    .await;
    for page in &pages {
        assert_theme_page(page);
    }

    // An action inline profile overrides a deck-embedded theme on every page.
    let mut embedded = theme_profile();
    embedded["palette"]["background"] = json!("#000000");
    embedded["font_family"] = json!("Embedded Sans");
    let mut deck_with_embedded = themed_deck();
    deck_with_embedded["theme"] = embedded;
    let pages = animate_pages(
        &pg,
        &seeded,
        json!({
            "deck": deck_with_embedded,
            "theme": theme_profile(),
            "assemble": false,
            "slide_durations_ms": [1000, 1000],
        }),
    )
    .await;
    for page in &pages {
        assert_theme_page(page);
        assert!(
            !page.contains("#000000") && !page.contains("Embedded Sans"),
            "the action theme overrides the deck-embedded profile: {page}"
        );
    }

    // Fetch failures for a stored theme document keep the standalone writer's refusal: a missing
    // document is 404 `not_found`, never rewritten to 422 `not_a_theme`.
    let missing_theme = uuid::Uuid::new_v4();
    let standalone_missing = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request_for(
            &seeded,
            "decks.render",
            json!({
                "deck": themed_deck(),
                "format": "pptx",
                "theme": {"document_id": missing_theme},
            }),
        ),
    )
    .await
    .expect_err("the standalone writer refuses a missing theme document");
    let animate_missing = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            &seeded,
            json!({
                "deck": themed_deck(),
                "theme": {"document_id": missing_theme},
                "assemble": false,
            }),
        ),
    )
    .await
    .expect_err("decks.animate refuses a missing theme document like the standalone writer");
    assert_eq!(
        animate_missing.status, standalone_missing.status,
        "the same fetch refusal status: animate {animate_missing:?}, standalone {standalone_missing:?}"
    );
    assert_eq!(
        animate_missing.code, standalone_missing.code,
        "the same fetch refusal code: animate {animate_missing:?}, standalone {standalone_missing:?}"
    );
    assert_eq!(
        animate_missing.status, 404,
        "a missing theme document is resource_not_found: {animate_missing:?}"
    );
    assert_eq!(animate_missing.code, "not_found", "{animate_missing:?}");

    // Refusals match the standalone theme resolution's field and codes.
    let bad_document = {
        use base64::Engine as _;
        base64::engine::general_purpose::STANDARD.encode(r#"{"nonsense": true}"#.as_bytes())
    };
    let (status, body) = running
        .invoke(
            "documents.create",
            "dev:alice",
            json!({
                "title": "Not a theme",
                "content_type": "application/json",
                "content_base64": bad_document,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let bad_document_id = body["output"]["id"]
        .as_str()
        .expect("the non-theme document id")
        .to_owned();
    for (theme, code) in [
        (json!("neon"), "unsupported"),
        (
            json!({"palette": {"background": "#101418"}}),
            "invalid_theme",
        ),
        (json!({"document_id": bad_document_id}), "not_a_theme"),
    ] {
        let error = conveyor_actions::invoke(
            &pg.runtime,
            conveyor_actions::registry(),
            seeded.tenant,
            request(
                &seeded,
                json!({
                    "deck": themed_deck(),
                    "theme": theme,
                    "assemble": false,
                }),
            ),
        )
        .await
        .expect_err("the invalid theme is refused by field");
        assert_eq!(error.status, 422, "{theme}: {error:?}");
        assert_eq!(error.errors[0].field, "theme", "{theme}: {error:?}");
        assert_eq!(error.errors[0].code, code, "{theme}: {error:?}");
    }

    worker.abort();
    running.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn animation_metadata_changes_the_plan_and_the_rendered_pages() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let worker = spawn_worker(&pg, seeded.tenant_id, Stub::Succeeds);
    let animated_deck = json!({
        "title": "Deck animation",
        "slides": [
            {"layout": "title", "title": "Opening", "subtitle": "synthetic"},
            {"layout": "bullets", "title": "Findings", "bullets": ["one", "two", "three"]},
        ],
        "animation": {
            "animations": {
                "slide_2": [{
                    "shape": "body",
                    "type": "wipe",
                    "trigger": "on_click",
                    "duration_ms": 400,
                    "delay_ms": 100,
                    "order": 1,
                    "direction": "left"
                }]
            },
            "transitions": {
                "slide_2": {"type": "fade", "duration_ms": 500}
            }
        }
    });
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            &seeded,
            json!({
                "deck": animated_deck.clone(),
                "motion": {"style": "editorial", "seed": 7},
                "slide_durations_ms": [1500, 2500],
                "assemble": false,
            }),
        ),
    )
    .await
    .expect("the animated deck composes");
    worker.abort();
    assert_eq!(outcome.status, 200, "{}", outcome.body);

    let model: conveyor_deck::Deck = serde_json::from_value(animated_deck).expect("the deck model");
    let plan =
        conveyor_motion::plan_deck(&model, conveyor_motion::Style::Editorial, 7, &[1500, 2500])
            .expect("the animated plan");
    assert_eq!(
        outcome.body["output"]["plan_hash"],
        json!(conveyor_motion::plan_hash(&plan)),
        "the returned plan hash includes the deck animation"
    );
    let plain: conveyor_deck::Deck = serde_json::from_value(deck()).expect("the plain model");
    let plain_plan =
        conveyor_motion::plan_deck(&plain, conveyor_motion::Style::Editorial, 7, &[1500, 2500])
            .expect("the plain plan");
    assert_ne!(
        outcome.body["output"]["plan_hash"],
        json!(conveyor_motion::plan_hash(&plain_plan)),
        "animation changes the plan identity"
    );

    let jobs = composed_jobs(&pg.super_pool, seeded.tenant_id).await;
    let pages: Vec<String> = jobs
        .iter()
        .filter_map(|(_, _, payload)| payload["params"]["html"].as_str().map(str::to_owned))
        .collect();
    assert_eq!(pages.len(), 2, "{jobs:?}");
    let bullet_page = &pages[1];
    assert!(
        bullet_page.contains("data-role=\"bullet\" data-mark=\"100\""),
        "{bullet_page}"
    );
    assert!(bullet_page.contains("data-dur=\"400\""), "{bullet_page}");
    assert!(
        bullet_page.contains("data-effect=\"wipe\""),
        "{bullet_page}"
    );
    assert!(
        bullet_page.contains("data-direction=\"left\""),
        "{bullet_page}"
    );
    assert!(
        bullet_page.contains("\"transition\": {\"kind\":\"fade\",\"duration_ms\":500}"),
        "{bullet_page}"
    );
}
