//! @verify=P9.5.1 — the live YouTube leg: one video up, made unlisted, then retracted.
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
//! At `issue/2116` (2026-12-11) none of the four is supplied, so the scenario is **NOT-RUN**:
//! the test fails naming the first absent variable, which is the honest record, never a pass.
//! The issue carries `acceptance-blocked-by` for the owner's credential; the main channel is
//! never the subject (open question 1: a dedicated test channel).
//!
//! The upload is the same provider call the upload worker performs (`videos.insert`); the
//! privacy and retract legs are the registered actions through the real router. After each leg
//! the test reads the video back with `videos.list?part=status`, so "holds the requested
//! privacy" and "absent after retract" are provider facts, not inferences from a 2xx.

mod support;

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
                    "Uploaded, made unlisted and retracted by the #2116 acceptance proof.".into(),
                ),
                privacy: "private".into(),
                tags: vec!["conveyor".into(), "acceptance".into()],
                content_type: "video/mp4".into(),
                bytes,
            },
        )
        .await
        .expect("the live videos.insert");
    assert!(!video_id.is_empty(), "the provider returned no video id");

    // 3. Make it unlisted through the registered action, then read the provider's own state.
    let (status, body) = running
        .invoke(
            "youtube.privacy",
            "dev:alice",
            json!({"video_id": video_id, "privacy": "unlisted"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "youtube.privacy: {body}");
    assert_eq!(body["output"]["privacy"], "unlisted", "{body}");
    let state = provider
        .video_state(&token, &video_id)
        .await
        .expect("the live status read")
        .expect("the video exists after the privacy change");
    assert_eq!(
        state.privacy, "unlisted",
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
        "youtube_live: video_id={video_id} privacy=unlisted retracted=true tenant={}",
        seeded.tenant
    );

    running.shutdown().await;
}
