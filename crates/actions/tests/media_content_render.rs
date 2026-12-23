//! CONTENT WP2 (conveyor#2943) — `media.render_mermaid` and the extended `media.render_html`.
//!
//! `@verify=contentwp2.1` `mermaid_and_html_render_extensions`: Mermaid source becomes one static
//! SVG through the pinned renderer version with renderer version, sha256, width and height, no
//! egress by default and no script or external reference; `media.render_html` accepts
//! `device_scale_factor` 1–3, `full_page`, `clip` and `omit_background` within pixel and byte
//! caps, and an out-of-range scale, an unbounded clip or a render over a cap is refused typed.
//!
//! Run with `conveyor-actions --test media_content_render`.

use crate::support;

use conveyor_actions::media::{
    MERMAID_CLI_VERSION, MERMAID_DEFAULT_HEIGHT, MERMAID_DEFAULT_WIDTH, MERMAID_RENDERER_NAME,
    RENDER_MERMAID,
};
use conveyor_media::browser::render::{
    MAX_RENDER_BYTES, MAX_RENDER_PIXELS, RenderClip, enforce_render_byte_cap,
    validate_render_budget,
};
use serde_json::{Value, json};

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn field_error(body: &Value, field: &str, code: &str) -> bool {
    body["errors"]
        .as_array()
        .map(|errors| {
            errors
                .iter()
                .any(|entry| entry["field"] == json!(field) && entry["code"] == json!(code))
        })
        .unwrap_or(false)
}

async fn source_document(running: &support::Running, title: &str, body: &str) -> String {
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
    output(&response)["id"]
        .as_str()
        .expect("the source document id")
        .to_owned()
}

async fn latest_job_payload(
    pg: &support::Pg,
    tenant: conveyor_domain::TenantId,
    kind: &str,
) -> Value {
    let mut tx = conveyor_store::begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scoped job read");
    let (payload,): (Value,) =
        sqlx::query_as("SELECT payload FROM job WHERE kind = $1 ORDER BY created_at DESC LIMIT 1")
            .bind(kind)
            .fetch_one(&mut *tx)
            .await
            .expect("the action enqueued a job");
    tx.commit().await.expect("commit");
    payload
}

// @verify=contentwp2.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn mermaid_and_html_render_extensions() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    // The registry exposes the pinned Mermaid renderer and the unchanged HTML renderer.
    let registry = conveyor_actions::registry::registry();
    let mermaid_spec = registry
        .get("media.render_mermaid")
        .expect("media.render_mermaid is registered");
    assert_eq!(mermaid_spec.effect.as_str(), "write");
    assert_eq!(mermaid_spec.scope_names(), vec!["capabilities:write"]);
    assert!(registry.get("media.render_html").is_some());
    assert_eq!(RENDER_MERMAID, "media.render_mermaid");
    assert_eq!(
        MERMAID_RENDERER_NAME,
        conveyor_media::browser::mermaid::RENDERER_NAME
    );
    assert_eq!(
        MERMAID_CLI_VERSION,
        conveyor_media::browser::mermaid::RENDERER_VERSION
    );

    // Mermaid source document → one enqueued static-SVG job.
    let source = "graph TD\n  A[Start] --> B[Render]\n";
    let document_id = source_document(&running, "Mermaid source", source).await;
    let (status, body) = running
        .invoke(
            "media.render_mermaid",
            TOKEN,
            json!({"source_document_id": document_id, "name": "diagram"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "media.render_mermaid: {body}");
    assert_eq!(output(&body)["kind"], json!("media.render_mermaid"));

    let payload = latest_job_payload(&pg, seeded.tenant, "media.render_mermaid").await;
    assert_eq!(
        payload["params"]["renderer_version"],
        json!(MERMAID_CLI_VERSION)
    );
    assert_eq!(payload["params"]["renderer"], json!(MERMAID_RENDERER_NAME));
    assert_eq!(payload["params"]["output_format"], json!("svg"));
    assert_eq!(payload["params"]["allow_network"], json!(false));
    assert_eq!(payload["params"]["source"], json!(source));
    assert_eq!(
        payload["params"]["width"],
        json!(MERMAID_DEFAULT_WIDTH),
        "{payload}"
    );
    assert_eq!(
        payload["params"]["height"],
        json!(MERMAID_DEFAULT_HEIGHT),
        "{payload}"
    );
    let outputs = payload["outputs"].as_array().expect("declared outputs");
    assert_eq!(outputs.len(), 1, "{payload}");
    assert_eq!(outputs[0]["name"], json!("diagram.svg"));
    assert_eq!(outputs[0]["content_type"], json!("image/svg+xml"));
    // The envelope deserialises through the dispatcher's own type.
    let envelope: conveyor_domain::runner::JobEnvelope =
        serde_json::from_value(payload).expect("the dispatcher reads this payload");
    assert_eq!(envelope.outputs.len(), 1);

    // No egress by default: allow_network=true is refused typed before a job exists.
    let (status, refused) = running
        .invoke(
            "media.render_mermaid",
            TOKEN,
            json!({"source": source, "allow_network": true}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert!(
        field_error(&refused, "allow_network", "egress_not_permitted"),
        "{refused}"
    );
    // Unsafe Mermaid source is refused typed too.
    let (status, unsafe_source) = running
        .invoke(
            "media.render_mermaid",
            TOKEN,
            json!({"source": "graph TD\n  A[\"<script>alert(1)</script>\"]\n"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{unsafe_source}");
    assert!(
        field_error(&unsafe_source, "source", "unsafe_mermaid_source"),
        "{unsafe_source}"
    );

    // The sealed static SVG carries renderer version, sha256, width and height; script and
    // external references are refused.
    let static_svg = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"320\" height=\"200\" viewBox=\"0 0 320 200\"><rect width=\"320\" height=\"200\" fill=\"#ffffff\"/><text x=\"16\" y=\"32\">A to B</text></svg>";
    let sealed = conveyor_media::browser::mermaid::seal_static_svg(static_svg, 960, 600)
        .expect("static SVG seals");
    assert_eq!(sealed.renderer_name, MERMAID_RENDERER_NAME);
    assert_eq!(sealed.renderer_version, MERMAID_CLI_VERSION);
    assert_eq!(sealed.width, 320);
    assert_eq!(sealed.height, 200);
    assert_eq!(
        sealed.sha256,
        conveyor_actions::spec::sha256_hex(static_svg.as_bytes())
    );
    assert_eq!(sealed.bytes, static_svg.len());
    let script_error = conveyor_media::browser::mermaid::seal_static_svg(
        "<svg xmlns=\"http://www.w3.org/2000/svg\"><script>alert(1)</script></svg>",
        960,
        600,
    )
    .expect_err("script SVG refused");
    assert!(
        script_error.to_string().contains("svg_script"),
        "{script_error}"
    );
    let external_error = conveyor_media::browser::mermaid::seal_static_svg(
        "<svg xmlns=\"http://www.w3.org/2000/svg\"><image href=\"https://evil.example/x.png\"/></svg>",
        960,
        600,
    )
    .expect_err("external SVG refused");
    assert!(
        external_error
            .to_string()
            .contains("svg_external_reference"),
        "{external_error}"
    );

    // Extended media.render_html: scale 1–3, full_page, clip and omit_background within caps.
    let (status, rendered) = running
        .invoke(
            "media.render_html",
            TOKEN,
            json!({
                "html": "<p>extended render</p>",
                "format": "png",
                "width": 400,
                "height": 300,
                "device_scale_factor": 2,
                "full_page": true,
                "clip": {"x": 0, "y": 0, "width": 200, "height": 100},
                "omit_background": true
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "extended media.render_html: {rendered}");
    assert_eq!(output(&rendered)["kind"], json!("media.render_html"));
    let payload = latest_job_payload(&pg, seeded.tenant, "media.render_html").await;
    assert_eq!(payload["params"]["device_scale_factor"], json!(2.0));
    assert_eq!(payload["params"]["full_page"], json!(true));
    assert_eq!(payload["params"]["omit_background"], json!(true));
    assert_eq!(payload["params"]["clip"]["width"], json!(200.0));
    assert_eq!(payload["outputs"][0]["content_type"], json!("image/png"));

    // Out-of-range scale, unbounded clip and pixel cap are refused with typed errors.
    let (status, bad_scale) = running
        .invoke(
            "media.render_html",
            TOKEN,
            json!({"html": "<p>x</p>", "format": "png", "device_scale_factor": 3.5}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{bad_scale}");
    assert!(
        field_error(&bad_scale, "device_scale_factor", "out_of_range"),
        "{bad_scale}"
    );

    let (status, bad_clip) = running
        .invoke(
            "media.render_html",
            TOKEN,
            json!({
                "html": "<p>x</p>",
                "format": "png",
                "clip": {"x": 0, "y": 0, "width": 100000, "height": 100}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{bad_clip}");
    assert!(
        field_error(&bad_clip, "clip", "unbounded_clip"),
        "{bad_clip}"
    );

    let (status, over_pixels) = running
        .invoke(
            "media.render_html",
            TOKEN,
            json!({
                "html": "<p>x</p>",
                "format": "png",
                "width": 16384,
                "height": 16384,
                "device_scale_factor": 3
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{over_pixels}");
    assert!(
        field_error(&over_pixels, "width", "pixel_cap_exceeded"),
        "{over_pixels}"
    );
    // The byte cap refuses a render past the limit with the same typed error family.
    let over_bytes = enforce_render_byte_cap(MAX_RENDER_BYTES + 1).expect_err("byte cap");
    assert_eq!(over_bytes.code, "byte_cap_exceeded");
    assert_eq!(MAX_RENDER_PIXELS * 4, MAX_RENDER_BYTES as u64);
    assert!(validate_render_budget(1280, 720, 3.0, None).is_ok());
    let clip_ok = RenderClip {
        x: 0.0,
        y: 0.0,
        width: 320.0,
        height: 180.0,
    };
    assert!(validate_render_budget(1280, 720, 2.0, Some(&clip_ok)).is_ok());
    running.shutdown().await;
}
