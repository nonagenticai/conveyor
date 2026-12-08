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
