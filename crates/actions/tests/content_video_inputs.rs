//! CONTENT WP4 (conveyor#2944) — the `content.video_input_pack/1` manifest and M5V hand-off.
//!
//! `@verify=contentwp4.10` `pack_handoff_without_render`: the pack references the brief, script,
//! storyboard, narration/VO, captions, music and audio, an asset manifest with source and render
//! sha256 and the `studio.timeline_*` hand-off; an incomplete pack with a missing referenced
//! input is refused naming the missing reference; the channel exposes no video-rendering action
//! and creates no render output; open units #2433, #2738, #2746, #2711 and #2935 are adopted and
//! referenced, not duplicated.
//!
//! Run with `conveyor-actions --test content_video_inputs`.

use crate::support;

use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

async fn compose(running: &support::Running, title: &str, body: &str, meta: Value) -> String {
    let (status, response) = running
        .invoke(
            "documents.compose",
            TOKEN,
            json!({"title": title, "body": body, "meta": meta}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "documents.compose {title}: {response}");
    output(&response)["id"]
        .as_str()
        .expect("composed id")
        .to_owned()
}

// @verify=contentwp4.10
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pack_handoff_without_render() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let brief = compose(&running, "Video brief", "# Video brief\n", json!({})).await;
    let script = compose(&running, "Video script", "# Script\n", json!({})).await;
    let storyboard = compose(&running, "Storyboard", "# Storyboard\n", json!({})).await;
    let narration = compose(&running, "Narration/VO", "# Narration\n", json!({})).await;
    let captions = compose(
        &running,
        "Captions",
        "1\n00:00:00,000 --> 00:00:02,000\nHello\n",
        json!({}),
    )
    .await;
    let music = compose(&running, "Music", "# Music cue\n", json!({})).await;
    let audio = compose(&running, "Audio", "# Audio mix\n", json!({})).await;
    let timeline = compose(&running, "Studio timeline", "# Timeline\n", json!({})).await;
    let asset_doc = compose(&running, "Storyboard panel", "# Panel\n", json!({})).await;
    let source_sha = "a".repeat(64);
    let render_sha = "b".repeat(64);
    let before =
        sqlx::query_scalar::<_, i64>("SELECT count(*)::bigint FROM document WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count documents");
    let input = json!({
        "brief_document_id": brief,
        "script_document_id": script,
        "storyboard_document_id": storyboard,
        "narration_document_ids": [narration],
        "caption_document_ids": [captions],
        "music_document_ids": [music],
        "audio_document_ids": [audio],
        "asset_manifest": [{
            "asset_id": "panel-1",
            "document_id": asset_doc,
            "source_sha256": source_sha,
            "render_sha256": render_sha,
            "role": "panel"
        }],
        "timeline_document_id": timeline,
        "title": "Demo film input pack"
    });

    let (status, built) = running
        .invoke(
            "content.video_input_pack",
            TOKEN,
            input.clone(),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "content.video_input_pack: {built}");
    let out = output(&built);
    assert_eq!(out["schema"], json!("content.video_input_pack/1"));
    assert_eq!(out["created"], json!(true));
    assert_eq!(out["renders"], json!(false));
    assert_eq!(out["render_action"], Value::Null);
    assert_eq!(out["render_outputs"], json!([]));
    assert_eq!(out["brief_document_id"], json!(brief));
    assert_eq!(out["script_document_id"], json!(script));
    assert_eq!(out["storyboard_document_id"], json!(storyboard));
    assert_eq!(out["narration_document_ids"], json!([narration]));
    assert_eq!(out["caption_document_ids"], json!([captions]));
    assert_eq!(out["music_document_ids"], json!([music]));
    assert_eq!(out["audio_document_ids"], json!([audio]));
    assert_eq!(out["adopted_issues"], json!([2433, 2738, 2746, 2711, 2935]));
    let manifest = out["asset_manifest"].as_array().expect("asset manifest");
    assert_eq!(manifest.len(), 1);
    assert_eq!(manifest[0]["asset_id"], json!("panel-1"));
    assert_eq!(manifest[0]["source_sha256"], json!(source_sha));
    assert_eq!(manifest[0]["render_sha256"], json!(render_sha));
    assert_eq!(manifest[0]["document_id"], json!(asset_doc));
    let handoff = &out["timeline_handoff"];
    assert_eq!(handoff["owner"], json!("M5V"));
    assert_eq!(handoff["action_prefix"], json!("studio.timeline_*"));
    assert_eq!(handoff["document_id"], json!(timeline));
    assert_eq!(handoff["renders"], json!(false));
    let actions: Vec<&str> = handoff["actions"]
        .as_array()
        .expect("timeline actions")
        .iter()
        .map(|action| action.as_str().expect("action name"))
        .collect();
    assert!(actions.contains(&"studio.timeline_create"), "{actions:?}");
    assert!(actions.contains(&"studio.timeline_apply"), "{actions:?}");
    assert!(actions.contains(&"studio.timeline_get"), "{actions:?}");
    assert!(
        actions.contains(&"studio.timeline_revisions"),
        "{actions:?}"
    );

    // The pack is one stored document; no render output document was created.
    let after =
        sqlx::query_scalar::<_, i64>("SELECT count(*)::bigint FROM document WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count documents");
    assert_eq!(after, before + 1, "only the pack document is created");
    let pack_id = out["document_id"].as_str().expect("pack document id");
    let (status, stored) = running
        .invoke(
            "documents.get",
            TOKEN,
            json!({"id": pack_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "documents.get pack: {stored}");
    let stored_pack = &output(&stored)["meta"]["video_input_pack"];
    assert_eq!(stored_pack["schema"], json!("content.video_input_pack/1"));
    assert_eq!(stored_pack["renders"], json!(false));
    assert_eq!(stored_pack["brief"]["document_id"], json!(brief));
    assert_eq!(stored_pack["script"]["document_id"], json!(script));
    assert_eq!(stored_pack["storyboard"]["document_id"], json!(storyboard));
    assert_eq!(stored_pack["narration"]["document_ids"], json!([narration]));
    assert_eq!(stored_pack["captions"]["document_ids"], json!([captions]));
    assert_eq!(stored_pack["music"]["document_ids"], json!([music]));
    assert_eq!(stored_pack["audio"]["document_ids"], json!([audio]));
    assert_eq!(
        stored_pack["timeline_handoff"]["action_prefix"],
        json!("studio.timeline_*")
    );

    // Deterministic repeat adopts the same pack document.
    let (status, repeat) = running
        .invoke(
            "content.video_input_pack",
            TOKEN,
            input.clone(),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "repeat pack: {repeat}");
    assert_eq!(output(&repeat)["created"], json!(false));
    assert_eq!(output(&repeat)["document_id"], out["document_id"]);

    // Incomplete packs refuse naming the missing reference.
    let mut incomplete = input.clone();
    incomplete["caption_document_ids"] = json!([]);
    let (status, refused) = running
        .invoke(
            "content.video_input_pack",
            TOKEN,
            incomplete,
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "missing captions refused: {refused}");
    assert_eq!(refused["errors"][0]["field"], json!("caption_document_ids"));
    assert_eq!(refused["errors"][0]["code"], json!("missing_reference"));
    assert!(
        refused["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("captions")
    );

    let missing_id = Uuid::now_v7();
    let mut incomplete = input.clone();
    incomplete["script_document_id"] = json!(missing_id);
    let (status, refused) = running
        .invoke(
            "content.video_input_pack",
            TOKEN,
            incomplete,
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "missing script document refused: {refused}");
    assert_eq!(refused["errors"][0]["field"], json!("script_document_id"));
    assert_eq!(refused["errors"][0]["code"], json!("missing_reference"));
    assert!(
        refused["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("script")
    );

    let mut incomplete = input.clone();
    incomplete["asset_manifest"][0]["render_sha256"] = json!("");
    let (status, refused) = running
        .invoke(
            "content.video_input_pack",
            TOKEN,
            incomplete,
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "missing render sha refused: {refused}");
    assert_eq!(
        refused["errors"][0]["field"],
        json!("asset_manifest[0].render_sha256")
    );
    assert_eq!(refused["errors"][0]["code"], json!("missing_hash"));

    // No video-rendering action is exposed by this channel.
    let registry = conveyor_actions::registry::registry();
    for name in registry.names() {
        if name.starts_with("content.") && name.contains("video") {
            assert_eq!(
                name, "content.video_input_pack",
                "no video-rendering action may be exposed: {name}"
            );
        }
    }
    assert!(registry.get("content.video_render").is_none());
    assert!(registry.get("content.video_produce").is_none());
    running.shutdown().await;
}
