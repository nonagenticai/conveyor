//! conveyor#1820 U2 — the tenant music library and the run's one attached bed, through the real
//! action surface (`docs/plans/08-W2V-GAP-REGISTER.md` U2; `docs/plans/w2v-gap/issues/
//! U2-music-library.md` P1–P2).
//!
//! `cargo test -p conveyor-actions --test music_library -- --nocapture`.
//!
//! P1.1 a registered track carries the document, the attestation and the acting user, and the
//! library is tenant-scoped; P1.2 a missing attestation is a typed refusal that writes no row;
//! P2.1 an attach records the track id and the attestation snapshot against the run; P2.2
//! another tenant's track cannot be attached. P3's action half — the compile carries the attached
//! bed as a declared `inputs/music` input and never echoes the run id — is proved here; the media
//! executor's own read of that input is not.

#[path = "support/mod.rs"]
mod support;

use conveyor_auth::Role;
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

/// A 44-byte WAV header with no samples. `documents.create` checks the RIFF/WAVE magic; the
/// library action checks the stored `meta.content_type`, so this is the smallest honest audio
/// document the upload path accepts.
fn wav() -> Vec<u8> {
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
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

fn uuid_of(value: &Value) -> Uuid {
    value
        .as_str()
        .map(|raw| Uuid::parse_str(raw).expect("the id is a uuid"))
        .expect("the id is a string")
}

fn request(action: &str, actor: Uuid, input: Value) -> conveyor_actions::InvokeRequest {
    conveyor_actions::InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: actor,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: conveyor_actions::Authority::Role,
        request_id: Some(format!("rid-{action}")),
        trace_id: Some("trace-music".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None,
    }
}

/// The real action surface, as an admin user. Returns the action output (`body.output`) and
/// fails on anything but a `200`.
async fn call(pg: &support::Pg, seeded: &support::Seeded, action: &str, input: Value) -> Value {
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(action, seeded.user_id, input),
    )
    .await
    .unwrap_or_else(|error| panic!("{action}: {} {}", error.status, error.detail));
    assert_eq!(outcome.status, 200, "{action}: {}", outcome.body);
    outcome.body["output"].clone()
}

/// Upload a WAV through `documents.create` and return the document id.
async fn upload(pg: &support::Pg, seeded: &support::Seeded) -> Uuid {
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            "documents.create",
            seeded.user_id,
            json!({
                "title": "closing bed take one",
                "content_type": "audio/wav",
                "content_base64": base64(&wav()),
            }),
        ),
    )
    .await
    .expect("documents.create");
    assert_eq!(outcome.status, 201, "{}", outcome.body);
    uuid_of(&outcome.body["output"]["id"])
}

/// The attestation text every test records; the same string must come back from register, list
/// and attach, because the attachment is a snapshot of the library claim.
const ATTESTATION: &str =
    "Cleared under the podcast master agreement PO-9912; rights verified by ACME legal.";

/// A project and a plain run for `seeded`; the leanest parent chain that satisfies
/// `insert_run_tx` without minting board/card rows the attach path never reads.
async fn seed_run(pg: &support::Pg, seeded: &support::Seeded, key: &str) -> Uuid {
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name)
         VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(key)
    .bind(format!("music run {key}"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed project");
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the run fixture");
    let run = conveyor_store::run::insert_run_tx(
        &mut tx,
        seeded.tenant,
        &conveyor_store::run::NewRun::new(project, None),
    )
    .await
    .expect("insert the run");
    tx.commit().await.expect("commit the run");
    run.id
}

// @verify=music-library-1
/// P1.1 — registration records the asset, the attestation and the acting user; the library is
/// listed only for the owning tenant.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn register_requires_attestation() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let document = upload(&pg, &alice).await;

    let track = call(
        &pg,
        &alice,
        "music.register",
        json!({"document": document, "title": "Closing bed", "attestation": ATTESTATION}),
    )
    .await;
    let track_id = uuid_of(&track["id"]);
    assert_eq!(
        uuid_of(&track["document"]),
        document,
        "the track names its document"
    );
    assert_eq!(track["attestation"], json!(ATTESTATION));
    assert_eq!(
        uuid_of(&track["created_by"]),
        alice.user_id,
        "the acting user is recorded"
    );

    let list = call(&pg, &alice, "music.list", json!({})).await;
    let tracks = list["tracks"].as_array().expect("the tracks array");
    assert_eq!(tracks.len(), 1, "the library lists the registered track");
    assert_eq!(uuid_of(&tracks[0]["id"]), track_id);
    assert_eq!(tracks[0]["attestation"], json!(ATTESTATION));

    // The library is tenant-scoped: dev-b's empty list is the cross-tenant read refusal.
    let bob = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let other = call(&pg, &bob, "music.list", json!({})).await;
    assert_eq!(
        other["tracks"].as_array().map(Vec::len),
        Some(0),
        "another tenant's library must not see dev-a's track"
    );
}

// @verify=music-library-2
/// P1.2 — an empty attestation is a typed 422 that names the field, and nothing is written.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn register_without_attestation_refused() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let document = upload(&pg, &alice).await;

    let error = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        alice.tenant,
        request(
            "music.register",
            alice.user_id,
            json!({"document": document, "title": "Closing bed", "attestation": ""}),
        ),
    )
    .await
    .expect_err("a track without an attestation must refuse");

    assert_eq!(error.status, 422, "{}", error.detail);
    let problem = error.problem(None, None);
    assert!(
        problem.to_string().contains("attestation"),
        "the problem document names the missing attestation: {problem}"
    );

    // The count runs INSIDE the tenant's scope: under FORCE RLS an unscoped count is 0 for
    // every tenant, so an unscoped assertion would pass whether or not the row was written.
    let mut tx = begin_scoped(&pg.runtime, alice.tenant)
        .await
        .expect("scope dev-a");
    let count: (i64,) = sqlx::query_as("SELECT count(*) FROM music_track")
        .fetch_one(&mut *tx)
        .await
        .expect("count dev-a's music rows");
    tx.commit().await.expect("commit");
    assert_eq!(count.0, 0, "the refused registration must not write a row");
}

// @verify=music-library-3
/// P2.1 — the attach records the track id and the attestation that authorised it, attributed to
/// the acting user.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn attach_records_provenance() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let document = upload(&pg, &alice).await;
    let track = call(
        &pg,
        &alice,
        "music.register",
        json!({"document": document, "title": "Closing bed", "attestation": ATTESTATION}),
    )
    .await;
    let track_id = uuid_of(&track["id"]);
    let run = seed_run(&pg, &alice, "MUSIC-P2").await;

    let attached = call(
        &pg,
        &alice,
        "music.attach",
        json!({"run_id": run, "track_id": track_id}),
    )
    .await;
    assert_eq!(uuid_of(&attached["run_id"]), run);
    assert_eq!(uuid_of(&attached["track"]["id"]), track_id);
    assert_eq!(attached["attestation"], json!(ATTESTATION));
    assert_eq!(
        uuid_of(&attached["attached_by"]),
        alice.user_id,
        "the attacher is recorded"
    );

    let mut tx = begin_scoped(&pg.runtime, alice.tenant)
        .await
        .expect("scope dev-a");
    let stored: (Uuid, String, Uuid) = sqlx::query_as(
        "SELECT track_id, attestation, attached_by FROM music_attachment WHERE run_id = $1",
    )
    .bind(run)
    .fetch_one(&mut *tx)
    .await
    .expect("the attachment row");
    // The join the compile read will use: the attachment's snapshot and the track's document
    // resolve together, so P3 needs no second statement.
    let (attachment, stored_track) =
        conveyor_store::music::music_attachment_for_run_tx(&mut tx, alice.tenant, run)
            .await
            .expect("the attached-bed read")
            .expect("the run carries the bed");
    tx.commit().await.expect("commit");
    assert_eq!(stored.0, track_id, "the row carries the track");
    assert_eq!(
        stored.1, ATTESTATION,
        "the row snapshots the attestation text"
    );
    assert_eq!(stored.2, alice.user_id, "the row carries the attacher");
    assert_eq!(
        attachment.track_id, track_id,
        "the read names the bed's track"
    );
    assert_eq!(
        attachment.attestation, ATTESTATION,
        "the read carries the snapshot"
    );
    assert_eq!(stored_track.id, track_id, "the join resolves the track");
    assert_eq!(
        stored_track.document_id, document,
        "the join resolves the track's document"
    );
}

// @verify=music-library-4
/// P2.2 — dev-b cannot attach dev-a's track: the foreign id reads as absent, and dev-b's run
/// carries no bed afterwards.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn attach_cross_tenant_denied() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let bob = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let document = upload(&pg, &alice).await;
    let track = call(
        &pg,
        &alice,
        "music.register",
        json!({"document": document, "title": "Closing bed", "attestation": ATTESTATION}),
    )
    .await;
    let track_id = uuid_of(&track["id"]);
    let bob_run = seed_run(&pg, &bob, "MUSIC-P2B").await;

    let error = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        bob.tenant,
        request(
            "music.attach",
            bob.user_id,
            json!({"run_id": bob_run, "track_id": track_id}),
        ),
    )
    .await
    .expect_err("a foreign track must read as not found");

    assert_eq!(error.status, 404, "{}", error.detail);
    assert_eq!(error.code, "not_found");

    let mut tx = begin_scoped(&pg.runtime, bob.tenant)
        .await
        .expect("scope dev-b");
    let count: (i64,) = sqlx::query_as("SELECT count(*) FROM music_attachment WHERE run_id = $1")
        .bind(bob_run)
        .fetch_one(&mut *tx)
        .await
        .expect("count dev-b's attachments");
    tx.commit().await.expect("commit");
    assert_eq!(count.0, 0, "the refused attach must not write a row");
}

/// The payload of the newest `media.compile_video` job in `seeded`'s tenant. The calls in the
/// test below are sequential, and `job.id` is uuidv7, so `id DESC` breaks a same-instant tie in
/// insertion order.
async fn latest_compile_payload(pg: &support::Pg, seeded: &support::Seeded) -> Value {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let (payload,): (Value,) = sqlx::query_as(
        "SELECT payload FROM job WHERE kind = 'media.compile_video'
          ORDER BY created_at DESC, id DESC LIMIT 1",
    )
    .fetch_one(&mut *tx)
    .await
    .expect("the compile enqueued a job");
    tx.commit().await.expect("commit");
    payload
}

/// P3 — the compile carries the run's attached bed as a declared `inputs/music` input and keeps
/// the run id out of the executor params; a run with no attachment carries no music at all.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn compile_carries_the_attached_bed() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let document = upload(&pg, &alice).await;
    let track = call(
        &pg,
        &alice,
        "music.register",
        json!({"document": document, "title": "Closing bed", "attestation": ATTESTATION}),
    )
    .await;
    let track_id = uuid_of(&track["id"]);
    let track_document = uuid_of(&track["document"]);
    let run = seed_run(&pg, &alice, "MUSIC-P3").await;
    call(
        &pg,
        &alice,
        "music.attach",
        json!({"run_id": run, "track_id": track_id}),
    )
    .await;

    let compiled = call(
        &pg,
        &alice,
        "media.compile_video",
        json!({"run_id": run, "shots": [{"id": "s1", "seconds": 1.0}]}),
    )
    .await;
    assert_eq!(compiled["kind"], json!("media.compile_video"));

    let payload = latest_compile_payload(&pg, &alice).await;
    assert_eq!(
        payload["params"]["music"]["url"],
        json!("inputs/music"),
        "the executor is told the bed's work-directory path: {payload}"
    );
    assert!(
        payload["params"].get("run_id").is_none(),
        "the run id must not leak into the executor params: {payload}"
    );
    let music = payload["inputs"]
        .as_array()
        .expect("the declared inputs")
        .iter()
        .find(|input| input["name"] == json!("music"))
        .unwrap_or_else(|| panic!("no input is named music: {payload}"));
    assert_eq!(
        uuid_of(&music["document_id"]),
        track_document,
        "the music input downloads the track's document: {payload}"
    );

    // A run with no attached bed: the same compile carries neither the param nor the input.
    let bare_run = seed_run(&pg, &alice, "MUSIC-P3-BARE").await;
    call(
        &pg,
        &alice,
        "media.compile_video",
        json!({"run_id": bare_run, "shots": [{"id": "s1", "seconds": 1.0}]}),
    )
    .await;
    let payload = latest_compile_payload(&pg, &alice).await;
    assert!(
        payload["params"].get("music").is_none(),
        "an unattached run carries no bed: {payload}"
    );
    assert!(
        !payload["inputs"]
            .as_array()
            .is_some_and(|inputs| inputs.iter().any(|input| input["name"] == json!("music"))),
        "an unattached run declares no music input: {payload}"
    );
}

/// P3 — `music` is the attached bed's reserved input name. A caller document of the same name
/// is refused by name, never silently overridden: two sources cannot claim one download slot.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_callers_music_input_is_reserved() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let document = upload(&pg, &alice).await;
    let track = call(
        &pg,
        &alice,
        "music.register",
        json!({"document": document, "title": "Closing bed", "attestation": ATTESTATION}),
    )
    .await;
    let run = seed_run(&pg, &alice, "MUSIC-P3-RESERVED").await;
    call(
        &pg,
        &alice,
        "music.attach",
        json!({"run_id": run, "track_id": uuid_of(&track["id"])}),
    )
    .await;

    let error = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        alice.tenant,
        request(
            "media.compile_video",
            alice.user_id,
            json!({
                "run_id": run,
                "shots": [{"id": "s1", "seconds": 1.0}],
                "documents": {"music": document},
            }),
        ),
    )
    .await
    .expect_err("a caller-named music document must be refused when the bed claims the name");

    assert_eq!(error.status, 422, "{}", error.detail);
    let problem = error.problem(None, None).to_string();
    assert!(
        problem.contains("reserved"),
        "the refusal names the reserved name: {problem}"
    );
    assert!(
        problem.contains("documents"),
        "the refusal names the field: {problem}"
    );

    // The reservation is a property of the action, not of this run's attachment: the same
    // caller document on a BEDLESS run (and with no run at all) is refused too, so the name can
    // never arrive at the executor from a caller in any request shape.
    for input in [
        json!({"shots": [{"id": "s1", "seconds": 1.0}], "documents": {"music": document}}),
        json!({
            "run_id": seed_run(&pg, &alice, "MUSIC-P3-BARE").await,
            "shots": [{"id": "s1", "seconds": 1.0}],
            "documents": {"music": document},
        }),
    ] {
        let error = conveyor_actions::invoke(
            &pg.runtime,
            conveyor_actions::registry(),
            alice.tenant,
            request("media.compile_video", alice.user_id, input),
        )
        .await
        .expect_err("the reserved name is refused even without a bed");
        assert_eq!(error.status, 422, "{}", error.detail);
        assert!(
            error.problem(None, None).to_string().contains("reserved"),
            "the refusal names the reserved name: {}",
            error.detail
        );
    }
}

// ── conveyor#2434: the library lifecycle (upload, update, delete, audition, manifest) ───────

/// A complete RIFF/WAVE file: 16-bit mono PCM at `byte_rate` bytes/s carrying `data_len`
/// bytes of samples (so the duration is `data_len / byte_rate` seconds).
fn wav_of(data_len: usize, byte_rate: u32) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(44 + data_len);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&((36 + data_len) as u32).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes()); // PCM
    bytes.extend_from_slice(&1u16.to_le_bytes()); // mono
    bytes.extend_from_slice(&24_000u32.to_le_bytes());
    bytes.extend_from_slice(&byte_rate.to_le_bytes());
    bytes.extend_from_slice(&2u16.to_le_bytes());
    bytes.extend_from_slice(&16u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&(data_len as u32).to_le_bytes());
    bytes.resize(44 + data_len, 0);
    bytes
}

/// Two MPEG1 Layer III frames at 128 kbps / 44.1 kHz (417 bytes each; 2 × 1152 samples).
fn mp3() -> Vec<u8> {
    let mut frame = vec![0u8; 417];
    frame[0] = 0xff;
    frame[1] = 0xfb;
    frame[2] = 0x90;
    frame[3] = 0x00;
    let mut bytes = frame.clone();
    bytes.extend_from_slice(&frame);
    bytes
}

/// A FLAC stream whose STREAMINFO says 48 kHz / 96,000 samples (2 seconds).
fn flac() -> Vec<u8> {
    let mut bytes = b"fLaC".to_vec();
    bytes.extend_from_slice(&[0x00, 0x00, 0x00, 0x22]);
    let mut body = [0u8; 34];
    body[10] = 0x0b;
    body[11] = 0xb8;
    body[12] = 0x00;
    body[13] = 0x00;
    body[14..18].copy_from_slice(&96_000u32.to_be_bytes());
    bytes.extend_from_slice(&body);
    bytes
}

fn ogg_page(granule: i64, segments: &[u8], body: &[u8]) -> Vec<u8> {
    let mut page = Vec::new();
    page.extend_from_slice(b"OggS");
    page.push(0);
    page.push(0);
    page.extend_from_slice(&granule.to_le_bytes());
    page.extend_from_slice(&1u32.to_le_bytes());
    page.extend_from_slice(&0u32.to_le_bytes());
    page.extend_from_slice(&0u32.to_le_bytes());
    page.push(segments.len() as u8);
    page.extend_from_slice(segments);
    page.extend_from_slice(body);
    page
}

/// An Ogg Vorbis stream: an 8 kHz identification header and a last granule of 16,000 samples
/// (2 seconds).
fn ogg() -> Vec<u8> {
    let mut ident = Vec::from(*b"\x01vorbis");
    ident.extend_from_slice(&0u32.to_le_bytes());
    ident.push(1);
    ident.extend_from_slice(&8_000u32.to_le_bytes());
    let mut bytes = ogg_page(0, &[ident.len() as u8], &ident);
    bytes.extend_from_slice(&ogg_page(16_000, &[0], &[]));
    bytes
}

const MUSIC_CATEGORIES: [&str; 4] = ["music", "ambient", "accent", "transition"];

/// Upload one track as `seeded` through the real action surface; 201 Created is the success.
#[allow(clippy::too_many_arguments)]
async fn upload_track(
    pg: &support::Pg,
    seeded: &support::Seeded,
    bytes: &[u8],
    title: &str,
    category: &str,
    description: &str,
    slug: Option<&str>,
    attestation: &str,
) -> Value {
    let mut input = json!({
        "content_base64": base64(bytes),
        "title": title,
        "category": category,
        "description": description,
        "attestation": attestation,
    });
    if let Some(slug) = slug {
        input["slug"] = json!(slug);
    }
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request("music.upload", seeded.user_id, input),
    )
    .await
    .unwrap_or_else(|error| panic!("music.upload: {} {}", error.status, error.detail));
    assert_eq!(outcome.status, 201, "music.upload: {}", outcome.body);
    outcome.body["output"].clone()
}

async fn music_track_count(pg: &support::Pg, seeded: &support::Seeded) -> i64 {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the tenant");
    let (count,): (i64,) = sqlx::query_as("SELECT count(*) FROM music_track")
        .fetch_one(&mut *tx)
        .await
        .expect("count the tenant's music rows");
    tx.commit().await.expect("commit");
    count
}

async fn document_count(pg: &support::Pg, seeded: &support::Seeded) -> i64 {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the tenant");
    let (count,): (i64,) = sqlx::query_as("SELECT count(*) FROM document")
        .fetch_one(&mut *tx)
        .await
        .expect("count the tenant's documents");
    tx.commit().await.expect("commit");
    count
}

async fn list_tracks(pg: &support::Pg, seeded: &support::Seeded) -> Value {
    call(pg, seeded, "music.list", json!({})).await
}

fn track_by_id(list: &Value, id: Uuid) -> &Value {
    list["tracks"]
        .as_array()
        .expect("the tracks array")
        .iter()
        .find(|track| uuid_of(&track["id"]) == id)
        .expect("the library lists the track")
}

// @verify=MUS.P1.1
/// P1.1 — an attested upload registers a categorized track: the stored document, the sniffed
/// container, the measured duration and bytes, and `rights_attested_by` naming the caller.
/// All four containers are sniffed from their bytes and measured.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn upload_attested_track() {
    upload_attested_track_case().await;
}

async fn upload_attested_track_case() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let wav_bytes = wav_of(16_000, 16_000); // one second at 16,000 bytes/s
    let wav = upload_track(
        &pg,
        &alice,
        &wav_bytes,
        "Closing bed",
        "ambient",
        "A warm bed",
        Some("closing_bed"),
        ATTESTATION,
    )
    .await;
    assert_eq!(wav["sound_id"], json!("tenant_closing_bed"));
    assert_eq!(wav["category"], json!("ambient"));
    assert_eq!(wav["description"], json!("A warm bed"));
    assert_eq!(wav["content_type"], json!("audio/wav"));
    assert_eq!(wav["format"], json!("wav"));
    assert_eq!(wav["bytes"], json!(wav_bytes.len() as i64));
    assert_eq!(uuid_of(&wav["rights_attested_by"]), alice.user_id);
    assert_eq!(wav["attestation"], json!(ATTESTATION));
    let duration = wav["duration_s"].as_f64().expect("a duration");
    assert!(
        (duration - 1.0).abs() < 1e-6,
        "the measured wav duration: {duration}"
    );

    // Every other accepted container is sniffed from its own bytes and measured.
    let mp3 = upload_track(
        &pg,
        &alice,
        &mp3(),
        "Mp3 bed",
        "music",
        "",
        Some("mp3_bed"),
        ATTESTATION,
    )
    .await;
    assert_eq!(mp3["format"], json!("mp3"));
    assert_eq!(mp3["content_type"], json!("audio/mpeg"));
    let want_mp3 = 2.0 * 1152.0 / 44_100.0;
    let got_mp3 = mp3["duration_s"].as_f64().expect("a duration");
    assert!(
        (got_mp3 - want_mp3).abs() < 1e-6,
        "the measured mp3 duration: {got_mp3}"
    );

    let ogg_track = upload_track(
        &pg,
        &alice,
        &ogg(),
        "Ogg bed",
        "accent",
        "",
        Some("ogg_bed"),
        ATTESTATION,
    )
    .await;
    assert_eq!(ogg_track["format"], json!("ogg"));
    assert_eq!(ogg_track["content_type"], json!("audio/ogg"));
    let got_ogg = ogg_track["duration_s"].as_f64().expect("a duration");
    assert!(
        (got_ogg - 2.0).abs() < 1e-6,
        "the measured ogg duration: {got_ogg}"
    );

    let flac_track = upload_track(
        &pg,
        &alice,
        &flac(),
        "Flac bed",
        "transition",
        "",
        Some("flac_bed"),
        ATTESTATION,
    )
    .await;
    assert_eq!(flac_track["format"], json!("flac"));
    assert_eq!(flac_track["content_type"], json!("audio/flac"));
    let got_flac = flac_track["duration_s"].as_f64().expect("a duration");
    assert!(
        (got_flac - 2.0).abs() < 1e-6,
        "the measured flac duration: {got_flac}"
    );

    // The library lists every uploaded track with its category and container.
    let list = list_tracks(&pg, &alice).await;
    let tracks = list["tracks"].as_array().expect("the tracks array");
    assert_eq!(tracks.len(), 4, "all four tracks are listed");
    let listed = track_by_id(&list, uuid_of(&wav["id"]));
    assert_eq!(listed["category"], json!("ambient"));
    assert_eq!(listed["content_type"], json!("audio/wav"));
    assert_eq!(uuid_of(&listed["document"]), uuid_of(&wav["document"]));
}

// @verify=MUS.P1.2
/// P1.2 — an upload without a rights attestation is refused on the field and writes no document
/// or track row.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn upload_without_attestation_refused() {
    upload_without_attestation_refused_case().await;
}

async fn upload_without_attestation_refused_case() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let documents_before = document_count(&pg, &alice).await;

    let error = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        alice.tenant,
        request(
            "music.upload",
            alice.user_id,
            json!({
                "content_base64": base64(&wav_of(16_000, 16_000)),
                "title": "Closing bed",
                "category": "music",
                "attestation": "   ",
            }),
        ),
    )
    .await
    .expect_err("an upload without an attestation must refuse");
    assert_eq!(error.status, 422, "{}", error.detail);
    let problem = error.problem(None, None).to_string();
    assert!(
        problem.contains("attestation"),
        "the refusal names the attestation field: {problem}"
    );
    assert_eq!(
        music_track_count(&pg, &alice).await,
        0,
        "no track row is written"
    );
    assert_eq!(
        document_count(&pg, &alice).await,
        documents_before,
        "no document is stored"
    );
}

// @verify=MUS.P1.3
/// P1.3 — bytes that are not accepted audio, or exceed the cap, are refused naming the field,
/// and no document or track row is written.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn upload_bad_audio_refused() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let documents_before = document_count(&pg, &alice).await;

    // A file whose bytes are not MP3, WAV, OGG or FLAC while the caller claims a title and
    // category: the bytes decide.
    let error = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        alice.tenant,
        request(
            "music.upload",
            alice.user_id,
            json!({
                "content_base64": base64(b"this is not an audio container at all"),
                "title": "Fake audio",
                "category": "music",
                "attestation": ATTESTATION,
            }),
        ),
    )
    .await
    .expect_err("non-audio bytes must refuse");
    assert_eq!(error.status, 422, "{}", error.detail);
    let problem = error.problem(None, None).to_string();
    assert!(
        problem.contains("content_base64"),
        "the refusal names the bytes field: {problem}"
    );
    assert!(problem.contains("MP3, WAV, OGG or FLAC"), "{problem}");

    // A complete WAV whose data chunk is over the 10 MiB document/music cap.
    let cap = 10 * 1024 * 1024usize;
    let mut oversized = wav_of(0, 16_000);
    oversized.resize(cap + 1, 0);
    let error = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        alice.tenant,
        request(
            "music.upload",
            alice.user_id,
            json!({
                "content_base64": base64(&oversized),
                "title": "Too big",
                "category": "music",
                "attestation": ATTESTATION,
            }),
        ),
    )
    .await
    .expect_err("an over-cap upload must refuse");
    assert_eq!(error.status, 422, "{}", error.detail);
    let problem = error.problem(None, None).to_string();
    assert!(
        problem.contains("content_base64"),
        "the refusal names the bytes field: {problem}"
    );

    assert_eq!(
        music_track_count(&pg, &alice).await,
        0,
        "no track row is written"
    );
    assert_eq!(
        document_count(&pg, &alice).await,
        documents_before,
        "no document is stored"
    );
}

// @verify=MUS.P2.1
/// P2.1 — an attested change moves the track and its current claim while a run's attach read
/// keeps the claim it snapshotted.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn update_attested_change() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let track = upload_track(
        &pg,
        &alice,
        &wav_of(16_000, 16_000),
        "Closing bed",
        "music",
        "first description",
        Some("closing_bed"),
        ATTESTATION,
    )
    .await;
    let track_id = uuid_of(&track["id"]);
    let run = seed_run(&pg, &alice, "MUSIC-UPD").await;
    call(
        &pg,
        &alice,
        "music.attach",
        json!({"run_id": run, "track_id": track_id}),
    )
    .await;

    const NEW_CLAIM: &str = "Category changed to ambient by Alice under agreement X; fresh claim.";
    let updated = call(
        &pg,
        &alice,
        "music.update",
        json!({
            "track_id": track_id,
            "category": "ambient",
            "description": "second description",
            "attestation": NEW_CLAIM,
        }),
    )
    .await;
    assert_eq!(updated["category"], json!("ambient"));
    assert_eq!(updated["description"], json!("second description"));
    assert_eq!(updated["attestation"], json!(NEW_CLAIM));
    assert_eq!(uuid_of(&updated["rights_attested_by"]), alice.user_id);

    let list = list_tracks(&pg, &alice).await;
    let listed = track_by_id(&list, track_id);
    assert_eq!(listed["category"], json!("ambient"));
    assert_eq!(listed["attestation"], json!(NEW_CLAIM));

    // The run that already attached the track keeps the old claim it snapshotted.
    let mut tx = begin_scoped(&pg.runtime, alice.tenant)
        .await
        .expect("scope dev-a");
    let (attachment, stored_track) =
        conveyor_store::music::music_attachment_for_run_tx(&mut tx, alice.tenant, run)
            .await
            .expect("the attached-bed read")
            .expect("the run carries the bed");
    tx.commit().await.expect("commit");
    assert_eq!(
        attachment.attestation, ATTESTATION,
        "the snapshot is unchanged"
    );
    assert_eq!(
        stored_track.attestation, NEW_CLAIM,
        "the library row carries the new claim"
    );
}

// @verify=MUS.P2.2
/// P2.2 — a change without an attestation is refused on the field and leaves the track's
/// category and former attestation intact.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn update_without_attestation_refused() {
    update_without_attestation_refused_case().await;
}

async fn update_without_attestation_refused_case() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let track = upload_track(
        &pg,
        &alice,
        &wav_of(16_000, 16_000),
        "Closing bed",
        "music",
        "first description",
        Some("closing_bed"),
        ATTESTATION,
    )
    .await;
    let track_id = uuid_of(&track["id"]);

    let error = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        alice.tenant,
        request(
            "music.update",
            alice.user_id,
            json!({"track_id": track_id, "category": "ambient", "attestation": ""}),
        ),
    )
    .await
    .expect_err("a change without an attestation must refuse");
    assert_eq!(error.status, 422, "{}", error.detail);
    let problem = error.problem(None, None).to_string();
    assert!(
        problem.contains("attestation"),
        "the refusal names the attestation field: {problem}"
    );

    let list = list_tracks(&pg, &alice).await;
    let listed = track_by_id(&list, track_id);
    assert_eq!(
        listed["category"],
        json!("music"),
        "the category is unchanged"
    );
    assert_eq!(
        listed["attestation"],
        json!(ATTESTATION),
        "the claim is unchanged"
    );
}

// @verify=MUS.P2.3
/// P2.3 — delete retires the track at once, an existing attach still resolves, and a foreign
/// delete reads exactly as a missing id.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn delete_retires_track_keeps_attach() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let bob = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let track = upload_track(
        &pg,
        &alice,
        &wav_of(16_000, 16_000),
        "Closing bed",
        "music",
        "",
        Some("closing_bed"),
        ATTESTATION,
    )
    .await;
    let track_id = uuid_of(&track["id"]);
    let run = seed_run(&pg, &alice, "MUSIC-DEL").await;
    call(
        &pg,
        &alice,
        "music.attach",
        json!({"run_id": run, "track_id": track_id}),
    )
    .await;

    let retired = call(&pg, &alice, "music.delete", json!({"track_id": track_id})).await;
    assert_eq!(uuid_of(&retired["id"]), track_id);
    assert_eq!(retired["retired"], json!(true));

    // The library no longer offers the track.
    let list = list_tracks(&pg, &alice).await;
    assert!(
        list["tracks"]
            .as_array()
            .is_some_and(|tracks| tracks.iter().all(|t| uuid_of(&t["id"]) != track_id)),
        "a retired track leaves the list at once"
    );

    // The run's attach read still returns the track and its snapshotted attestation.
    let mut tx = begin_scoped(&pg.runtime, alice.tenant)
        .await
        .expect("scope dev-a");
    let (attachment, stored_track) =
        conveyor_store::music::music_attachment_for_run_tx(&mut tx, alice.tenant, run)
            .await
            .expect("the attached-bed read")
            .expect("the run still carries the bed");
    tx.commit().await.expect("commit");
    assert_eq!(attachment.track_id, track_id);
    assert_eq!(
        attachment.attestation, ATTESTATION,
        "the snapshot still resolves"
    );
    assert_eq!(stored_track.id, track_id);

    // A foreign delete answers exactly as a missing id does.
    let foreign = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        bob.tenant,
        request("music.delete", bob.user_id, json!({"track_id": track_id})),
    )
    .await
    .expect_err("a foreign track must read as not found");
    let missing = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        bob.tenant,
        request(
            "music.delete",
            bob.user_id,
            json!({"track_id": Uuid::now_v7()}),
        ),
    )
    .await
    .expect_err("a missing track must read as not found");
    assert_eq!(foreign.status, 404, "{}", foreign.detail);
    assert_eq!(foreign.status, missing.status);
    assert_eq!(foreign.code, missing.code);
}

// @verify=MUS.P3.1
/// P3.1 — audition serves the caller's live track (whole or a requested range) and answers a
/// foreign id exactly as a missing id.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn content_audition_tenant_gated() {
    content_audition_tenant_gated_case().await;
}

async fn content_audition_tenant_gated_case() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let bob = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let bytes = wav_of(256, 16_000);
    let track = upload_track(
        &pg,
        &alice,
        &bytes,
        "Closing bed",
        "music",
        "",
        Some("closing_bed"),
        ATTESTATION,
    )
    .await;
    let track_id = uuid_of(&track["id"]);
    // The second tenant holds a registered track of its own: each tenant reads its own bytes
    // and the other's id reads exactly as a missing id does.
    let bob_bytes = wav_of(128, 16_000);
    let bob_track = upload_track(
        &pg,
        &bob,
        &bob_bytes,
        "Bob's bed",
        "ambient",
        "",
        Some("bob_bed"),
        ATTESTATION,
    )
    .await;
    let bob_track_id = uuid_of(&bob_track["id"]);
    let own = call(
        &pg,
        &bob,
        "music.content",
        json!({"track_id": bob_track_id}),
    )
    .await;
    assert_eq!(
        own["content_type"],
        json!("audio/wav"),
        "each tenant reads its own track"
    );
    assert_eq!(own["total_bytes"], json!(bob_bytes.len() as i64));

    let whole = call(&pg, &alice, "music.content", json!({"track_id": track_id})).await;
    assert_eq!(whole["content_type"], json!("audio/wav"));
    assert_eq!(whole["total_bytes"], json!(bytes.len() as i64));
    assert_eq!(whole["byte_len"], json!(bytes.len() as i64));
    let decoded = {
        use base64::Engine as _;
        base64::engine::general_purpose::STANDARD
            .decode(whole["content_base64"].as_str().expect("base64"))
            .expect("the bytes decode")
    };
    assert_eq!(decoded, bytes, "the whole file is served");

    let ranged = call(
        &pg,
        &alice,
        "music.content",
        json!({"track_id": track_id, "range": "bytes=0-43"}),
    )
    .await;
    assert_eq!(ranged["range"], json!("bytes=0-43"));
    assert_eq!(ranged["byte_len"], json!(44));
    assert_eq!(ranged["total_bytes"], json!(bytes.len() as i64));
    let head = {
        use base64::Engine as _;
        base64::engine::general_purpose::STANDARD
            .decode(ranged["content_base64"].as_str().expect("base64"))
            .expect("the range decodes")
    };
    assert_eq!(head, &bytes[..44], "the requested range is served");

    let foreign = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        bob.tenant,
        request("music.content", bob.user_id, json!({"track_id": track_id})),
    )
    .await
    .expect_err("a foreign track must read as not found");
    let missing = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        bob.tenant,
        request(
            "music.content",
            bob.user_id,
            json!({"track_id": Uuid::now_v7()}),
        ),
    )
    .await
    .expect_err("a missing track must read as not found");
    assert_eq!(foreign.status, 404, "{}", foreign.detail);
    assert_eq!(foreign.status, missing.status);
    assert_eq!(foreign.code, missing.code);
}

// @verify=MUS.P3.2
/// P3.2 — the library read declares the four categories, the accepted containers and the size
/// cap, and every listed track carries exactly one of the four categories.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn list_categories_and_limits() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;

    for category in MUSIC_CATEGORIES {
        let title = format!("Bed {category}");
        let slug = format!("bed_{category}");
        upload_track(
            &pg,
            &alice,
            &wav_of(16_000, 16_000),
            &title,
            category,
            "",
            Some(&slug),
            ATTESTATION,
        )
        .await;
    }

    let list = list_tracks(&pg, &alice).await;
    let tracks = list["tracks"].as_array().expect("the tracks array");
    assert_eq!(tracks.len(), 4);
    for track in tracks {
        let category = track["category"].as_str().expect("a category");
        assert!(
            MUSIC_CATEGORIES.contains(&category),
            "a track carries exactly one of the four categories: {category}"
        );
    }
    for category in MUSIC_CATEGORIES {
        assert!(
            tracks
                .iter()
                .any(|track| track["category"] == json!(category)),
            "the category {category} is represented"
        );
    }

    let limits = &list["limits"];
    assert_eq!(
        limits["max_bytes"],
        json!(10 * 1024 * 1024),
        "the size cap is declared"
    );
    assert_eq!(limits["max_description_length"], json!(500));
    let categories: Vec<&str> = limits["categories"]
        .as_array()
        .expect("the categories")
        .iter()
        .filter_map(|value| value.as_str())
        .collect();
    assert_eq!(categories.len(), 4);
    for category in MUSIC_CATEGORIES {
        assert!(categories.contains(&category), "limits name {category}");
    }
    let formats: Vec<&str> = limits["formats"]
        .as_array()
        .expect("the formats")
        .iter()
        .filter_map(|entry| entry["format"].as_str())
        .collect();
    assert_eq!(formats, ["mp3", "wav", "ogg", "flac"]);
    let wav_format = limits["formats"]
        .as_array()
        .expect("the formats")
        .iter()
        .find(|entry| entry["format"] == json!("wav"))
        .expect("the wav container is declared");
    assert_eq!(wav_format["content_type"], json!("audio/wav"));
    assert_eq!(wav_format["extension"], json!("wav"));
}

// @verify=MUS.P3.3
/// P3.3 — the manifest shows committed writes only and cannot shadow the built-in catalogue:
/// a refused change leaves no row, and every tenant catalogue id carries the `tenant_` prefix.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn manifest_committed_writes_only() {
    manifest_committed_writes_only_case().await;
}

async fn manifest_committed_writes_only_case() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;

    // A slug that names a built-in-looking id still lands under the tenant prefix.
    let track = upload_track(
        &pg,
        &alice,
        &wav_of(16_000, 16_000),
        "Ambient bed",
        "ambient",
        "before",
        Some("music_001"),
        ATTESTATION,
    )
    .await;
    let track_id = uuid_of(&track["id"]);
    assert_eq!(track["sound_id"], json!("tenant_music_001"));
    let before = list_tracks(&pg, &alice).await;
    assert_eq!(before["tracks"].as_array().map(Vec::len), Some(1));

    // A refused update (no attestation) commits nothing and adds no row.
    let error = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        alice.tenant,
        request(
            "music.update",
            alice.user_id,
            json!({"track_id": track_id, "category": "music", "attestation": ""}),
        ),
    )
    .await
    .expect_err("the update without an attestation must refuse");
    assert_eq!(error.status, 422, "{}", error.detail);

    let after = list_tracks(&pg, &alice).await;
    assert_eq!(
        after["tracks"].as_array().map(Vec::len),
        Some(1),
        "no refused row appears"
    );
    let listed = track_by_id(&after, track_id);
    assert_eq!(
        listed["category"],
        json!("ambient"),
        "the refused change did not land"
    );
    assert_eq!(listed["description"], json!("before"));

    // The manifest's ids are all tenant-prefixed, so a built-in catalogue id still resolves to
    // the built-in catalogue and never to a tenant row.
    for track in after["tracks"].as_array().expect("the tracks array") {
        let sound_id = track["sound_id"].as_str().expect("a catalogue id");
        assert!(
            sound_id.starts_with("tenant_"),
            "every tenant catalogue id carries the tenant prefix: {sound_id}"
        );
    }
}

// @verify=RUP-MEDIA.3 — the chunk's binding: upload and mutation require an attested rights record.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn music_upload_requires_attestation() {
    upload_attested_track_case().await;
    upload_without_attestation_refused_case().await;
    update_without_attestation_refused_case().await;
}

// @verify=RUP-MEDIA.4 — the chunk's binding: the categorised manifest and audition path.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn music_manifest_and_audition() {
    manifest_committed_writes_only_case().await;
    content_audition_tenant_gated_case().await;
}
