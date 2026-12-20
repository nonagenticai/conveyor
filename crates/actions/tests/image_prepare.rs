//! `media.prepare_image` (#2744): crop and split a stored PNG/JPEG screenshot into image
//! documents, downscale/re-encode to a bound, refuse invalid input by field, and prove
//! deterministic output.
//!
//! The action is synchronous: these tests upload a source image through `documents.create`,
//! invoke the action through the real HTTP route and read the stored output documents back from
//! the document store and the test object backend.

#[path = "support/mod.rs"]
mod support;

use base64::Engine as _;
use conveyor_actions::integrations::objects::Objects;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use uuid::Uuid;

const PREPARE_IMAGE: &str = "media.prepare_image";

fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// A deterministic per-pixel pattern whose channels vary with `(x, y)`, so a cropped or split
/// region can be compared against its exact source pixels.
fn patterned_rgba(width: u32, height: u32) -> Vec<u8> {
    let mut out = Vec::with_capacity(width as usize * height as usize * 4);
    for y in 0..height {
        for x in 0..width {
            out.push(((x * 7 + y * 3) % 256) as u8);
            out.push(((y * 5 + 11) % 256) as u8);
            out.push(((x * 13 + y * 17) % 256) as u8);
            out.push(255);
        }
    }
    out
}

/// A deterministic pseudo-random RGBA buffer: PNG compresses a screenshot of noise poorly while
/// the downscaled q30 JPEG is far smaller, which is what the bound scenario measures.
fn noise_rgba(width: u32, height: u32) -> Vec<u8> {
    let mut state = 0x9e37_79b9_7f4a_7c15_u64;
    let mut out = Vec::with_capacity(width as usize * height as usize * 4);
    for _ in 0..(width as usize * height as usize) {
        for _ in 0..3 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            out.push((state >> 24) as u8);
        }
        out.push(255);
    }
    out
}

fn png_fixture(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
    conveyor_media::image::encode_rgba_png(width, height, rgba).expect("the PNG fixture encodes")
}

async fn create_document(
    running: &support::Running,
    title: &str,
    content_type: &str,
    bytes: &[u8],
) -> String {
    let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
    let (status, body) = running
        .invoke(
            "documents.create",
            "dev:alice",
            json!({
                "title": title,
                "content_type": content_type,
                "content_base64": encoded,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "documents.create: {body}");
    body["output"]["id"]
        .as_str()
        .expect("the document id")
        .to_owned()
}

async fn prepare(running: &support::Running, input: Value) -> (u16, Value) {
    running
        .invoke(PREPARE_IMAGE, "dev:alice", input, None, None, None)
        .await
}

#[derive(sqlx::FromRow)]
struct DocumentRow {
    object_key: Option<String>,
    content_hash: Option<String>,
    meta: Value,
}

async fn document_row(pg: &support::Pg, id: &str) -> DocumentRow {
    let uuid = Uuid::parse_str(id).expect("a uuid document id");
    sqlx::query_as::<_, DocumentRow>(
        "SELECT object_key, content_hash, meta FROM document WHERE id = $1",
    )
    .bind(uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the stored document row")
}

async fn stored_bytes(pg: &support::Pg, id: &str) -> Vec<u8> {
    let row = document_row(pg, id).await;
    let key = row.object_key.expect("the row addresses stored bytes");
    let objects = Objects::from_env().expect("the test object backend");
    objects
        .get(&key)
        .await
        .expect("the stored object bytes")
        .to_vec()
}

async fn document_count(pg: &support::Pg) -> i64 {
    sqlx::query_scalar::<_, i64>("SELECT count(*) FROM document")
        .fetch_one(&pg.super_pool)
        .await
        .expect("the document count")
}

fn assert_region_matches(
    source_rgba: &[u8],
    source_width: u32,
    region_x: u32,
    region_y: u32,
    region_w: u32,
    region_h: u32,
    decoded_rgba: &[u8],
) {
    let span = (region_w * 4) as usize;
    assert_eq!(
        decoded_rgba.len(),
        span * region_h as usize,
        "the decoded region has the expected pixel count"
    );
    for row in 0..region_h {
        let src_at = (((region_y + row) * source_width + region_x) * 4) as usize;
        let dst_at = (row * region_w * 4) as usize;
        assert_eq!(
            &source_rgba[src_at..src_at + span],
            &decoded_rgba[dst_at..dst_at + span],
            "row {row} differs from the source region"
        );
    }
}

/// @verify=IMG-PREP.1.1 — a crop rectangle stores one image document with the rectangle's
/// dimensions and the exact source pixels, and the result names its id, dimensions, byte count
/// and sha256.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn crop_produces_the_requested_region() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (width, height) = (40u32, 30u32);
    let source_rgba = patterned_rgba(width, height);
    let source_png = png_fixture(width, height, &source_rgba);
    let source_id = create_document(&running, "Screenshot", "image/png", &source_png).await;

    let (crop_x, crop_y, crop_w, crop_h) = (5u32, 4u32, 12u32, 8u32);
    let (status, body) = prepare(
        &running,
        json!({
            "document_id": source_id,
            "crop": {"x": crop_x, "y": crop_y, "width": crop_w, "height": crop_h},
        }),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let output = &body["output"];
    assert_eq!(
        output["source_document_id"].as_str(),
        Some(source_id.as_str()),
        "{body}"
    );
    assert_eq!(output["source_width"], json!(width));
    assert_eq!(output["source_height"], json!(height));
    assert_eq!(output["format"], "png");

    let outputs = output["outputs"].as_array().expect("the output list");
    assert_eq!(outputs.len(), 1, "{body}");
    let result = &outputs[0];
    assert_eq!(result["width"], json!(crop_w));
    assert_eq!(result["height"], json!(crop_h));
    assert_eq!(result["content_type"], "image/png");
    assert_eq!(result["region"]["x"], json!(crop_x));
    assert_eq!(result["region"]["y"], json!(crop_y));
    let document_id = result["document_id"]
        .as_str()
        .expect("the output document id");
    let reported_size = result["size_bytes"].as_u64().expect("the byte count");
    let reported_sha = result["sha256"].as_str().expect("the sha256");

    let row = document_row(&pg, document_id).await;
    assert_eq!(row.meta["content_type"], "image/png");
    assert_eq!(
        row.meta["source_document_id"].as_str(),
        Some(source_id.as_str())
    );
    assert_eq!(row.meta["region"]["x"], json!(crop_x));
    assert_eq!(row.meta["region"]["y"], json!(crop_y));

    let bytes = stored_bytes(&pg, document_id).await;
    assert_eq!(bytes.len() as u64, reported_size);
    assert_eq!(sha256(&bytes), reported_sha);
    assert_eq!(row.content_hash.as_deref(), Some(reported_sha));

    let (decoded_w, decoded_h, decoded_rgba) =
        conveyor_media::image::decode_rgba(&bytes).expect("the stored output is a PNG");
    assert_eq!((decoded_w, decoded_h), (crop_w, crop_h));
    assert_region_matches(
        &source_rgba,
        width,
        crop_x,
        crop_y,
        crop_w,
        crop_h,
        &decoded_rgba,
    );
}

/// @verify=IMG-PREP.1.2 — a horizontal split at 1130 px of a 2045 px tall screenshot stores two
/// documents of 1130 px and 915 px, each holding its own region of the source pixels.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn split_produces_top_and_bottom_regions() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (width, height) = (6u32, 2045u32);
    let source_rgba = patterned_rgba(width, height);
    let source_png = png_fixture(width, height, &source_rgba);
    let source_id = create_document(&running, "Tall screenshot", "image/png", &source_png).await;

    let (status, body) = prepare(
        &running,
        json!({
            "document_id": source_id,
            "split": {"axis": "horizontal", "at": 1130},
        }),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let outputs = body["output"]["outputs"]
        .as_array()
        .expect("the output list");
    assert_eq!(outputs.len(), 2, "{body}");

    let expected = [(1130u32, 0u32), (915u32, 1130u32)];
    let mut document_ids = Vec::new();
    for (index, (expected_height, expected_y)) in expected.into_iter().enumerate() {
        let result = &outputs[index];
        assert_eq!(result["width"], json!(width), "{body}");
        assert_eq!(result["height"], json!(expected_height), "{body}");
        assert_eq!(result["region"]["y"], json!(expected_y), "{body}");
        assert_eq!(result["content_type"], "image/png");
        let document_id = result["document_id"]
            .as_str()
            .expect("the output document id");
        let bytes = stored_bytes(&pg, document_id).await;
        let (decoded_w, decoded_h, decoded_rgba) =
            conveyor_media::image::decode_rgba(&bytes).expect("the stored region is a PNG");
        assert_eq!((decoded_w, decoded_h), (width, expected_height));
        assert_region_matches(
            &source_rgba,
            width,
            0,
            expected_y,
            width,
            expected_height,
            &decoded_rgba,
        );
        document_ids.push(document_id.to_owned());
    }
    assert_ne!(document_ids[0], document_ids[1], "two distinct documents");
}

/// @verify=IMG-PREP.1.3 — an out-of-bounds or zero-area crop, a zero-area split and a
/// non-image source are 422 refusals naming the crop/split/document field, and store no document.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn out_of_bounds_crop_and_non_image_source_are_refused() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (width, height) = (20u32, 10u32);
    let source_rgba = patterned_rgba(width, height);
    let source_png = png_fixture(width, height, &source_rgba);
    let source_id = create_document(&running, "Small screenshot", "image/png", &source_png).await;
    let text_id = create_document(
        &running,
        "Not an image",
        "text/plain",
        b"this is not an image",
    )
    .await;

    let before = document_count(&pg).await;
    let cases = [
        (
            json!({"document_id": source_id, "crop": {"x": 15, "y": 0, "width": 10, "height": 5}}),
            "crop",
        ),
        (
            json!({"document_id": source_id, "crop": {"x": 0, "y": 0, "width": 0, "height": 5}}),
            "crop",
        ),
        (
            json!({"document_id": source_id, "crop": {"x": 0, "y": 0, "width": 5, "height": 0}}),
            "crop",
        ),
        (
            json!({"document_id": source_id, "split": {"axis": "horizontal", "at": 0}}),
            "split",
        ),
        (json!({"document_id": text_id}), "document_id"),
        (
            json!({
                "document_id": text_id,
                "crop": {"x": 0, "y": 0, "width": 1, "height": 1},
            }),
            "document_id",
        ),
    ];
    for (input, field) in cases {
        let (status, body) = prepare(&running, input.clone()).await;
        assert_eq!(status, 422, "{input}: {body}");
        let errors = body["errors"].as_array().expect("a field error list");
        assert!(
            errors
                .iter()
                .any(|error| error["field"].as_str() == Some(field)),
            "{input}: expected a refusal naming {field}: {body}"
        );
    }
    assert_eq!(
        document_count(&pg).await,
        before,
        "a refused preparation stores no document"
    );
}

/// @verify=IMG-PREP.2.1 — a screenshot wider than 720 px downscales to the width bound as a
/// JPEG with its aspect ratio preserved and fewer bytes than the source PNG.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn downscaled_jpeg_fits_the_width_bound() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (width, height) = (960u32, 540u32);
    let source_rgba = noise_rgba(width, height);
    let source_png = png_fixture(width, height, &source_rgba);
    let source_id = create_document(&running, "Wide screenshot", "image/png", &source_png).await;

    let (status, body) = prepare(
        &running,
        json!({
            "document_id": source_id,
            "max_width": 720,
            "format": "jpeg",
            "quality": 30,
        }),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let output = &body["output"];
    assert_eq!(output["format"], "jpeg", "{body}");
    let outputs = output["outputs"].as_array().expect("the output list");
    assert_eq!(outputs.len(), 1, "{body}");
    let result = &outputs[0];
    let out_width = result["width"].as_u64().expect("the width");
    let out_height = result["height"].as_u64().expect("the height");
    assert!(out_width <= 720, "width {out_width} exceeds the bound");
    assert_eq!(out_width, 720, "{body}");
    assert!(out_height > 0);
    assert_eq!(
        out_width * u64::from(height),
        out_height * u64::from(width),
        "aspect ratio is preserved: {body}"
    );
    assert_eq!(result["content_type"], "image/jpeg");
    let reported_size = result["size_bytes"].as_u64().expect("the byte count");
    assert!(
        reported_size < source_png.len() as u64,
        "the JPEG ({reported_size} bytes) is smaller than the source PNG ({} bytes)",
        source_png.len()
    );

    let document_id = result["document_id"]
        .as_str()
        .expect("the output document id");
    let row = document_row(&pg, document_id).await;
    assert_eq!(row.meta["content_type"], "image/jpeg");
    let bytes = stored_bytes(&pg, document_id).await;
    assert_eq!(bytes.len() as u64, reported_size);
    assert!(
        bytes.starts_with(&[0xff, 0xd8, 0xff]),
        "the stored bytes are a JPEG"
    );
    let (decoded_w, decoded_h, _) =
        conveyor_media::image::decode_rgba(&bytes).expect("the stored output is a JPEG");
    assert_eq!(
        (u64::from(decoded_w), u64::from(decoded_h)),
        (out_width, out_height)
    );
}

/// @verify=IMG-PREP.2.2 — zero bounds, an unsupported output format and out-of-range qualities
/// are 422 refusals naming the field, and store no document.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn invalid_bound_format_and_quality_are_refused() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (width, height) = (20u32, 10u32);
    let source_rgba = patterned_rgba(width, height);
    let source_png = png_fixture(width, height, &source_rgba);
    let source_id = create_document(&running, "Screenshot", "image/png", &source_png).await;

    let before = document_count(&pg).await;
    let cases = [
        (
            json!({"document_id": source_id, "max_width": 0}),
            "max_width",
        ),
        (
            json!({"document_id": source_id, "max_height": 0}),
            "max_height",
        ),
        (
            json!({"document_id": source_id, "format": "webp"}),
            "format",
        ),
        (
            json!({"document_id": source_id, "format": "jpeg", "quality": 0}),
            "quality",
        ),
        (
            json!({"document_id": source_id, "format": "jpeg", "quality": 101}),
            "quality",
        ),
    ];
    for (input, field) in cases {
        let (status, body) = prepare(&running, input.clone()).await;
        assert_eq!(status, 422, "{input}: {body}");
        let errors = body["errors"].as_array().expect("a field error list");
        assert!(
            errors
                .iter()
                .any(|error| error["field"].as_str() == Some(field)),
            "{input}: expected a refusal naming {field}: {body}"
        );
    }
    assert_eq!(
        document_count(&pg).await,
        before,
        "a refused preparation stores no document"
    );
}

/// @verify=IMG-PREP.2.3 — the same source document and options prepared twice store identical
/// bytes, dimensions and sha256.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn preparation_is_deterministic() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (width, height) = (320u32, 200u32);
    let source_rgba = noise_rgba(width, height);
    let source_png = png_fixture(width, height, &source_rgba);
    let source_id = create_document(&running, "Screenshot", "image/png", &source_png).await;

    let input = json!({
        "document_id": source_id,
        "max_width": 180,
        "format": "jpeg",
        "quality": 40,
    });
    let (first_status, first_body) = prepare(&running, input.clone()).await;
    assert_eq!(first_status, 200, "{first_body}");
    let (second_status, second_body) = prepare(&running, input).await;
    assert_eq!(second_status, 200, "{second_body}");

    let first = &first_body["output"]["outputs"][0];
    let second = &second_body["output"]["outputs"][0];
    for key in ["width", "height", "size_bytes", "sha256", "content_type"] {
        assert_eq!(
            first[key], second[key],
            "{key} differs: {first_body} / {second_body}"
        );
    }
    assert_eq!(
        first_body["output"]["format"],
        second_body["output"]["format"]
    );

    let first_id = first["document_id"]
        .as_str()
        .expect("the first document id");
    let second_id = second["document_id"]
        .as_str()
        .expect("the second document id");
    assert_ne!(first_id, second_id, "each call stores its own document");
    let first_bytes = stored_bytes(&pg, first_id).await;
    let second_bytes = stored_bytes(&pg, second_id).await;
    assert_eq!(first_bytes, second_bytes, "the stored bytes are identical");
    assert_eq!(sha256(&first_bytes), first["sha256"].as_str().unwrap());
}

/// @verify=IMG-PREP.3.2 — an unknown input member is a 422 refusal naming the member, and
/// stores no document.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn unknown_member_is_refused() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (width, height) = (20u32, 10u32);
    let source_rgba = patterned_rgba(width, height);
    let source_png = png_fixture(width, height, &source_rgba);
    let source_id = create_document(&running, "Screenshot", "image/png", &source_png).await;

    let before = document_count(&pg).await;
    let (status, body) = prepare(
        &running,
        json!({"document_id": source_id, "unexpected_member": 1}),
    )
    .await;
    assert_eq!(status, 422, "{body}");
    let errors = body["errors"].as_array().expect("a field error list");
    assert!(
        errors
            .iter()
            .any(|error| error["field"].as_str() == Some("unexpected_member")),
        "the refusal names the unknown member: {body}"
    );
    assert_eq!(
        document_count(&pg).await,
        before,
        "an unknown member stores no document"
    );
}
