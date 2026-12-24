//! @verify=P9.5.1 @verify=PUB.P1.1 @verify=PUB.P2.1 @verify=PUB.P3.1 @verify=PUB.P3.2
//! @verify=PUB.P4.1 — the live YouTube leg: one private upload, `private` read back at the
//! provider, then retracted. #2442 completes #2116's NOT-RUN live scenario.
//!
//! `#[ignore]`: this test publishes to a **real** channel. It needs the owner's Google OAuth
//! client, a completed consent for the dedicated test channel, and a small sample video:
//!
//! | variable | what it is |
//! |---|---|
//! | `YOUTUBE_LIVE_CLIENT_ID` | the Google OAuth client id |
//! | `YOUTUBE_LIVE_CLIENT_SECRET` | that client's secret (write-only; never printed) |
//! | `YOUTUBE_LIVE_REFRESH_TOKEN` | the grant for the dedicated test channel (never printed) |
//! | `YOUTUBE_LIVE_VIDEO_PATH` | a small, real `video/mp4` on this machine |
//!
//! Run with `cargo nextest run -p conveyor-actions --test youtube_live -- --ignored`.
//!
//! At `issue/2116` (2026-12-11) none of the four was supplied, so the scenario was **NOT-RUN**:
//! the test fails naming the first absent variable, which is the honest record, never a pass.
//! #2442 (2026-12-13) supplies the owner's recorded grant and runs the leg live; the main
//! channel is never the subject (open question 1: a dedicated test channel).
//!
//! The upload is the same provider call the upload worker performs (`videos.insert`); the
//! privacy and retract legs are the registered actions through the real router. After each leg
//! the test reads the video back with `videos.list?part=status`, so "holds the requested
//! privacy" and "absent after retract" are provider facts, not inferences from a 2xx.

use crate::support;

use conveyor_actions::integrations::youtube::GoogleTokenProvider;
use conveyor_actions::youtube::{UploadRequest, YouTubeProvider, access_token};
use serde_json::json;

/// One required live input, or the exact NOT-RUN reason.
fn required(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| {
        panic!(
            "youtube_live: NOT-RUN — {name} is not set. P9.5.1 needs the owner's Google OAuth \
             client (YOUTUBE_LIVE_CLIENT_ID, YOUTUBE_LIVE_CLIENT_SECRET), a consent for the \
             dedicated test channel (YOUTUBE_LIVE_REFRESH_TOKEN) and a small sample video \
             (YOUTUBE_LIVE_VIDEO_PATH). See issue #2116 acceptance-blocked-by."
        )
    })
}

// The name is historical (#2116 names it in its Verify lines): the run now sets and reads back
// `private` at the provider (#2442 P3.1).
#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs the owner's Google OAuth client, consent and a sample video (YOUTUBE_LIVE_*)"]
async fn one_video_is_uploaded_made_unlisted_and_retracted() {
    // Read every input BEFORE starting a database, so an absent credential is the whole failure
    // and no half-built fixture is mistaken for a missing service.
    let client_id = required("YOUTUBE_LIVE_CLIENT_ID");
    let client_secret = required("YOUTUBE_LIVE_CLIENT_SECRET");
    let refresh_token = required("YOUTUBE_LIVE_REFRESH_TOKEN");
    let video_path = required("YOUTUBE_LIVE_VIDEO_PATH");
    let bytes = std::fs::read(&video_path)
        .unwrap_or_else(|error| panic!("youtube_live: cannot read {video_path}: {error}"));
    assert!(
        !bytes.is_empty(),
        "youtube_live: {video_path} holds no bytes"
    );

    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    // 1. The migration door: the grant is proven by one live refresh, then sealed. No response
    // may echo either secret.
    let (status, imported) = running
        .invoke(
            "youtube.token_import",
            "dev:alice",
            json!({
                "client_id": &client_id,
                "client_secret": &client_secret,
                "refresh_token": &refresh_token,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "youtube.token_import: {imported}");
    assert_eq!(imported["output"]["refresh_token_set"], true);
    let echoed = imported.to_string();
    assert!(
        !echoed.contains(&client_secret) && !echoed.contains(&refresh_token),
        "the import response echoed a sealed value"
    );

    // 1b. The registered status action reports the imported connection (#2442 P1).
    let (status, body) = running
        .invoke("youtube.status", "dev:alice", json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "youtube.status: {body}");
    assert_eq!(body["output"]["connected"], true, "youtube.status: {body}");

    // 2. Refresh through the same provider the worker uses, then upload one video.
    let provider = GoogleTokenProvider::new();
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scope the tenant");
    let token = access_token(&mut tx, &provider, seeded.tenant)
        .await
        .expect("the stored grant refreshes against Google")
        .expect("the import stored a connection");
    tx.commit().await.expect("commit the token read");

    let video_id = provider
        .upload(
            &token,
            UploadRequest {
                title: format!(
                    "conveyor acceptance proof {} (retracted)",
                    uuid::Uuid::now_v7().simple()
                ),
                description: Some(
                    "Uploaded, kept private and retracted by the #2442 acceptance proof.".into(),
                ),
                privacy: "private".into(),
                tags: vec!["conveyor".into(), "acceptance".into()],
                publish_at: None,
                category_id: None,
                made_for_kids: None,
                notify_subscribers: None,
                content_type: "video/mp4".into(),
                bytes,
            },
        )
        .await
        .expect("the live videos.insert");
    assert!(!video_id.is_empty(), "the provider returned no video id");

    // 3. Keep it private through the registered action, then read the provider's own state.
    let (status, body) = running
        .invoke(
            "youtube.privacy",
            "dev:alice",
            json!({"video_id": video_id, "privacy": "private"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "youtube.privacy: {body}");
    assert_eq!(body["output"]["privacy"], "private", "{body}");
    let state = provider
        .video_state(&token, &video_id)
        .await
        .expect("the live status read")
        .expect("the video exists after the privacy change");
    assert_eq!(
        state.privacy, "private",
        "the provider reports the requested privacy"
    );

    // 4. Retract through the registered action, then prove absence at the provider.
    let (status, body) = running
        .invoke(
            "youtube.retract",
            "dev:alice",
            json!({"video_id": video_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "youtube.retract: {body}");
    assert_eq!(body["output"]["retracted"], true, "{body}");
    assert_eq!(
        provider
            .video_state(&token, &video_id)
            .await
            .expect("the live status read after retract"),
        None,
        "the video must be absent after the retraction"
    );

    // The provider id is the evidence. The tenant id names the channel's owner; neither secret
    // is printed.
    eprintln!(
        "youtube_live: video_id={video_id} privacy=private retracted=true tenant={}",
        seeded.tenant
    );

    running.shutdown().await;
}
