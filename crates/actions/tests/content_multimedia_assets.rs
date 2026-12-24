//! CONTENT WP2 (conveyor#2943) — shared figure/asset plan and checks for stills, audio and decks.
//!
//! `@verify=contentwp2.6` `shared_asset_plan_and_checks`: stills, audio and decks use the shared
//! `content.figure_plan/1` and its checks over the existing `produce.still`,
//! `media.generate_image`, `media.generate_svg`, `produce.speech`, `media.*` audio actions and
//! `decks.render`; each asset records source/render sha256, alt or caption, dimensions or
//! duration and provenance; public-link, licence and provenance checks apply equally; and deck
//! theme tokens and Office export remain owned by #2742 and are not implemented here.
//!
//! Run with `conveyor-actions --test content_multimedia_assets`.

use crate::support;

use conveyor_actions::content::figures::{
    AssetFigureIn, FIGURE_CHECK_CHECKLIST_VERSION, FIGURE_PLAN_SCHEMA, FigureProvenance,
    RendererInfo, shared_asset_plan,
};
use serde_json::{Value, json};

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn sha256(text: &str) -> String {
    conveyor_actions::spec::sha256_hex(text.as_bytes())
}

async fn compose(running: &support::Running, title: &str, body: &str) -> (String, String) {
    let (status, response) = running
        .invoke(
            "documents.compose",
            TOKEN,
            json!({"title": title, "body": body, "meta": {}}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "documents.compose {title}: {response}");
    (
        output(&response)["id"]
            .as_str()
            .expect("composed document id")
            .to_owned(),
        sha256(body),
    )
}

// @verify=contentwp2.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn shared_asset_plan_and_checks() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    // The existing multimedia actions are unchanged and still registered.
    let registry = conveyor_actions::registry::registry();
    for action in [
        "produce.still",
        "media.generate_image",
        "media.generate_svg",
        "produce.speech",
        "media.captions",
        "media.concat_audio",
        "decks.render",
    ] {
        assert!(
            registry.get(action).is_some(),
            "{action} must remain registered"
        );
    }
    // Deck theme tokens and Office export stay with #2742: no content.* action implements them.
    let deck_actions: Vec<&str> = registry
        .names()
        .into_iter()
        .filter(|name| name.starts_with("decks."))
        .collect();
    assert_eq!(deck_actions.len(), 4, "{deck_actions:?}");
    for name in registry.names() {
        if name.starts_with("content.") {
            let lower = name.to_ascii_lowercase();
            assert!(
                !["deck", "theme", "office", "thmx", "potx"]
                    .iter()
                    .any(|needle| lower.contains(needle)),
                "{name} would take deck theme/Office export from #2742"
            );
        }
    }
    // The existing still action still enqueues its render job.
    let (status, still_job) = running
        .invoke(
            "produce.still",
            TOKEN,
            json!({"title": "Intro still", "subtitle": "Shared asset", "width": 1280, "height": 720}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "produce.still: {still_job}");
    assert_eq!(output(&still_job)["kind"], json!("media.render_html"));

    // Source and render documents for the still, audio and deck assets.
    let (still_src, still_src_sha) = compose(&running, "Still source", "# Still source\n").await;
    let still_render_body = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"1280\" height=\"720\"><rect width=\"1280\" height=\"720\" fill=\"#ffffff\"/></svg>";
    let (still_render, still_render_sha) =
        compose(&running, "Still render", still_render_body).await;
    let (audio_src, audio_src_sha) =
        compose(&running, "Audio script", "# Narration script\n").await;
    let (audio_render, audio_render_sha) =
        compose(&running, "Audio render", "audio render bytes placeholder").await;
    let (deck_src, deck_src_sha) = compose(&running, "Deck outline", "# Deck outline\n").await;
    let (deck_render, deck_render_sha) =
        compose(&running, "Deck render", "deck render bytes placeholder").await;
    let (svg_src, svg_src_sha) = compose(&running, "Diagram source", "graph TD\n  A --> B\n").await;
    let svg_render_body = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"640\" height=\"360\"><rect width=\"640\" height=\"360\" fill=\"#ffffff\"/></svg>";
    let (svg_render, svg_render_sha) = compose(&running, "Diagram render", svg_render_body).await;

    let plan = shared_asset_plan(vec![
        AssetFigureIn {
            id: "still-intro".to_owned(),
            kind: "image".to_owned(),
            source_document_id: Some(still_src.clone()),
            source_sha256: Some(still_src_sha),
            render_document_id: Some(still_render.clone()),
            render_sha256: Some(still_render_sha),
            render_path: Some("assets/still-intro.svg".to_owned()),
            alt: Some("Title card reading Intro still".to_owned()),
            caption: Some("Intro still".to_owned()),
            width: Some(1280),
            height: Some(720),
            renderer: Some(RendererInfo {
                name: "produce.still".to_owned(),
                version: "1".to_owned(),
            }),
            provenance: Some(FigureProvenance {
                origin: "own_page".to_owned(),
                source_note: Some("static card".to_owned()),
            }),
            action: Some("produce.still".to_owned()),
            ..Default::default()
        },
        AssetFigureIn {
            id: "diagram-shared".to_owned(),
            kind: "svg".to_owned(),
            source_document_id: Some(svg_src),
            source_sha256: Some(svg_src_sha),
            render_document_id: Some(svg_render),
            render_sha256: Some(svg_render_sha),
            alt: Some("A two-node diagram".to_owned()),
            caption: Some("Shared diagram".to_owned()),
            width: Some(640),
            height: Some(360),
            renderer: Some(RendererInfo {
                name: "media.generate_svg".to_owned(),
                version: "1".to_owned(),
            }),
            provenance: Some(FigureProvenance {
                origin: "diagram_source".to_owned(),
                source_note: Some("diagram source".to_owned()),
            }),
            action: Some("media.generate_svg".to_owned()),
            ..Default::default()
        },
        AssetFigureIn {
            id: "audio-intro".to_owned(),
            kind: "audio".to_owned(),
            source_document_id: Some(audio_src),
            source_sha256: Some(audio_src_sha),
            render_document_id: Some(audio_render),
            render_sha256: Some(audio_render_sha),
            alt: Some("Narration intro".to_owned()),
            caption: Some("Intro narration".to_owned()),
            duration_ms: Some(12_000),
            renderer: Some(RendererInfo {
                name: "produce.speech".to_owned(),
                version: "1".to_owned(),
            }),
            provenance: Some(FigureProvenance {
                origin: "own_page".to_owned(),
                source_note: Some("narrated from the script".to_owned()),
            }),
            action: Some("produce.speech".to_owned()),
            ..Default::default()
        },
        AssetFigureIn {
            id: "deck-overview".to_owned(),
            kind: "deck".to_owned(),
            source_document_id: Some(deck_src),
            source_sha256: Some(deck_src_sha),
            render_document_id: Some(deck_render),
            render_sha256: Some(deck_render_sha),
            alt: Some("Overview deck slides".to_owned()),
            caption: Some("Overview deck".to_owned()),
            width: Some(1920),
            height: Some(1080),
            renderer: Some(RendererInfo {
                name: "decks.render".to_owned(),
                version: "1".to_owned(),
            }),
            provenance: Some(FigureProvenance {
                origin: "own_page".to_owned(),
                source_note: Some("deck authored from the outline".to_owned()),
            }),
            action: Some("decks.render".to_owned()),
            ..Default::default()
        },
    ]);
    assert_eq!(plan.schema, FIGURE_PLAN_SCHEMA);
    assert_eq!(plan.figures.len(), 4);
    for figure in &plan.figures {
        assert!(
            figure
                .source_sha256
                .as_deref()
                .is_some_and(|sha| sha.len() == 64),
            "{figure:?}"
        );
        assert!(
            figure
                .render_sha256
                .as_deref()
                .is_some_and(|sha| sha.len() == 64),
            "{figure:?}"
        );
        assert!(
            figure.alt.is_some() || figure.caption.is_some(),
            "{figure:?}"
        );
        let has_dimensions = figure.width.is_some_and(|value| value > 0)
            && figure.height.is_some_and(|value| value > 0);
        assert!(has_dimensions || figure.duration_ms.is_some(), "{figure:?}");
        assert!(figure.provenance.is_some(), "{figure:?}");
    }
    let plan_value = serde_json::to_value(&plan).expect("the plan serialises");

    // Store the plan and run the shared figure check.
    let (status, response) = running
        .invoke(
            "documents.compose",
            TOKEN,
            json!({
                "title": "Shared asset plan",
                "body": "# Shared asset plan\n",
                "meta": {"figure_plan": plan_value.clone()}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "compose plan: {response}");
    let plan_id = output(&response)["id"]
        .as_str()
        .expect("plan id")
        .to_owned();
    let (status, check) = running
        .invoke(
            "content.figure_check",
            TOKEN,
            json!({"figure_plan_document_id": plan_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "figure_check assets: {check}");
    let checked = output(&check);
    assert_eq!(checked["ok"], json!(true), "{checked}");
    assert_eq!(checked["findings"], json!([]));
    assert_eq!(checked["checked"], json!(4));
    assert_eq!(
        checked["checklist_version"],
        json!(FIGURE_CHECK_CHECKLIST_VERSION)
    );

    // Public-link and licence checks apply equally to the multimedia assets.
    let (status, links) = running
        .invoke(
            "content.public_link_check",
            TOKEN,
            json!({
                "links": [
                    {"kind": "repo", "label": "Conveyor", "url": "https://github.com/nonagenticai/conveyor"},
                    {"kind": "internal", "label": "Audio", "href": "/assets/audio-intro.mp3"}
                ],
                "repository_chips": ["nonagenticai/conveyor"],
                "repository_metadata": [
                    {"repository": "nonagenticai/conveyor", "private": false, "fork": false, "license": "MIT"}
                ]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "public_link_check assets: {links}");
    assert_eq!(output(&links)["ok"], json!(true), "{links}");
    let (status, private_asset) = running
        .invoke(
            "content.public_link_check",
            TOKEN,
            json!({
                "repository_chips": ["acme/private-audio"],
                "repository_metadata": [
                    {"repository": "acme/private-audio", "private": true, "fork": false, "license": "MIT"}
                ]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{private_asset}");
    assert_eq!(output(&private_asset)["ok"], json!(false));
    assert!(
        output(&private_asset)["findings"]
            .as_array()
            .expect("findings")
            .iter()
            .any(|finding| finding["code"] == json!("private_repository"))
    );
    let (status, bad_licence) = running
        .invoke(
            "content.public_link_check",
            TOKEN,
            json!({
                "repository_chips": ["acme/audio"],
                "repository_metadata": [
                    {"repository": "acme/audio", "private": false, "fork": false, "license": "GPL-3.0"}
                ]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{bad_licence}");
    assert_eq!(output(&bad_licence)["ok"], json!(false));
    assert!(
        output(&bad_licence)["findings"]
            .as_array()
            .expect("findings")
            .iter()
            .any(|finding| finding["code"] == json!("license_not_allowlisted"))
    );

    // Provenance checks apply equally: a still as data_dashboard captioned live UI, and audio as a
    // design mock labelled a product screenshot.
    let mut mislabelled = plan_value.clone();
    mislabelled["figures"][0]["provenance"] = json!({"origin": "data_dashboard"});
    mislabelled["figures"][0]["caption"] = json!("Live product UI of the dashboard");
    mislabelled["figures"][2]["provenance"] =
        json!({"origin": "design_mock", "source_note": "design mock"});
    mislabelled["figures"][2]["caption"] = json!("Product screenshot of the portal");
    let (status, provenance) = running
        .invoke(
            "content.figure_check",
            TOKEN,
            json!({"figure_plan": mislabelled}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "asset provenance: {provenance}");
    let provenance_out = output(&provenance);
    assert_eq!(provenance_out["ok"], json!(false), "{provenance_out}");
    let findings = provenance_out["findings"].as_array().expect("findings");
    for block_id in ["still-intro", "audio-intro"] {
        assert!(
            findings.iter().any(|finding| {
                finding["rule"] == json!("figure.provenance")
                    && finding["code"] == json!("provenance_mislabeled")
                    && finding["block_id"] == json!(block_id)
            }),
            "missing provenance finding for {block_id}: {provenance_out}"
        );
    }

    // The shared deterministic copy check also reads multimedia captions/scripts.
    let (status, copy) = running
        .invoke(
            "content.copy_check",
            TOKEN,
            json!({
                "content_plan": {
                    "blocks": [
                        {"id": "audio-intro", "kind": "audio", "body": "Read crates/actions/src/lib.rs first."}
                    ]
                }
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "copy_check asset: {copy}");
    assert_eq!(output(&copy)["ok"], json!(false));
    assert!(
        output(&copy)["findings"]
            .as_array()
            .expect("findings")
            .iter()
            .any(|finding| finding["rule"] == json!("copy.private_path")
                && finding["block_id"] == json!("audio-intro"))
    );
    running.shutdown().await;
}
