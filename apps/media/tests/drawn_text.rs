//! Drawn text and callouts, proven through the crate's public API with a real ffmpeg.
//!
//! @verify=MED.P2.2 — a solid card draws its `description`, a shot's `overlays` draw at their
//!   declared time and anchor, and the captured callouts (`badge`/`label`) draw at their declared
//!   onset and mapped position; a request that still asks for the out-of-v1 karaoke caption
//!   variant is refused by name.
//!
//! The compile renders one card shot whose description, overlay title and two callouts all draw
//! into the same encode, so a frame before an element's onset and a frame after it differ only by
//! the elements that became due. Frames are decoded as RGB24 and the declared pixels counted.

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use conveyor_media::common::{Config, process};
use conveyor_media::ffmpeg::compile::compile;
use serde_json::json;

fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

fn scratch(tag: &str) -> Config {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or_default();
    let base = std::env::temp_dir().join(format!(
        "conveyor-media-drawn-{tag}-{}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(base.join("work")).expect("create the work directory");
    std::fs::create_dir_all(base.join("out")).expect("create the out directory");
    Config {
        service: "conveyor-media-test".to_owned(),
        work_dir: base.join("work"),
        out_dir: base.join("out"),
    }
}

/// A decoded RGB24 frame of the 320x180 canvas.
async fn frame_rgb(path: &Path, at_seconds: f64) -> Vec<u8> {
    let finished = process::run(
        "ffmpeg",
        &strings(&[
            "-hide_banner",
            "-loglevel",
            "error",
            "-ss",
            &format!("{at_seconds:.3}"),
            "-i",
            &path.display().to_string(),
            "-frames:v",
            "1",
            "-an",
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgb24",
            "-",
        ]),
    )
    .await
    .expect("ffmpeg runs");
    assert!(finished.ok(), "decoding a frame: {}", finished.tail());
    assert!(
        finished.stdout.len() >= 320 * 180 * 3,
        "a 320x180 rgb24 frame decodes to at least {} bytes, got {}",
        320 * 180 * 3,
        finished.stdout.len()
    );
    finished.stdout
}

fn pixel(rgb: &[u8], x: usize, y: usize) -> (u8, u8, u8) {
    let offset = (y * 320 + x) * 3;
    (rgb[offset], rgb[offset + 1], rgb[offset + 2])
}

/// Pixels inside a rectangle matching a predicate.
fn count_in(
    rgb: &[u8],
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
    test: fn((u8, u8, u8)) -> bool,
) -> usize {
    let mut count = 0;
    for y in y0..y1.min(180) {
        for x in x0..x1.min(320) {
            if test(pixel(rgb, x, y)) {
                count += 1;
            }
        }
    }
    count
}

/// The brand amber the callout badge/label and the synthetic cursor draw (`#F5A623`).
fn is_amber(pixel: (u8, u8, u8)) -> bool {
    pixel.0 > 150 && (90..=210).contains(&pixel.1) && pixel.2 < 100
}

/// A white drawn glyph.
fn is_white(pixel: (u8, u8, u8)) -> bool {
    pixel.0 > 170 && pixel.1 > 170 && pixel.2 > 170
}

/// The lime overlay title (`0x00FF00`).
fn is_lime(pixel: (u8, u8, u8)) -> bool {
    pixel.1 > 140 && pixel.0 < 120 && pixel.2 < 120
}

// @verify=MED.P2.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_text_card_overlay_and_callout_render() {
    if !(process::available("ffmpeg") && process::available("ffprobe")) {
        eprintln!("ffmpeg/ffprobe not installed; skipping the end-to-end case");
        return;
    }
    let config = scratch("card");
    let params = json!({
        "name": "drawn.mp4",
        "width": 320,
        "height": 180,
        "cadence": 30,
        "shots": [{
            "id": "card",
            "seconds": 1.0,
            "description": "CARD",
            "overlays": [{
                "text": "TITLE",
                "color": "lime",
                "start": 0.2,
                "position": "top-left"
            }],
            "callouts": [
                {"at": 0.3, "type": "badge", "bbox": [40, 100, 120, 50], "label": "1"},
                {"at": 0.3, "type": "label", "bbox": [40, 100, 120, 50], "label": "CLICK"}
            ]
        }]
    });
    let result = compile(&params, &config)
        .await
        .expect("the drawn-text compile renders");
    assert_eq!(result["status"], json!("completed"));
    let output = config.out_dir.join("drawn.mp4");
    assert!(output.is_file(), "the drawn film lands in out_dir");

    let before = frame_rgb(&output, 0.1).await;
    let during = frame_rgb(&output, 0.5).await;

    // The solid card's description draws in the centre from the first frame.
    let description = count_in(&before, 100, 60, 220, 120, is_white);
    eprintln!("description white pixels: {description}");
    assert!(
        description > 40,
        "the card's `description` must draw (found {description} white pixels)"
    );

    // The overlay title is due at 0.2s and absent before it, at its declared top-left anchor.
    let title_before = count_in(&before, 60, 40, 220, 100, is_lime);
    let title_during = count_in(&during, 60, 40, 220, 100, is_lime);
    eprintln!("overlay lime pixels: before {title_before}, during {title_during}");
    assert_eq!(
        title_before, 0,
        "the overlay must not draw before its start"
    );
    assert!(
        title_during > 20,
        "the overlay must draw at its declared time and anchor (found {title_during})"
    );

    // The badge is a tinted marker at the callout's mapped top-left corner from 0.3s.
    let badge_before = count_in(&before, 35, 95, 70, 125, is_amber);
    let badge_during = count_in(&during, 35, 95, 70, 125, is_amber);
    eprintln!("badge amber pixels: before {badge_before}, during {badge_during}");
    assert_eq!(badge_before, 0, "the badge must not draw before its onset");
    assert!(
        badge_during > 40,
        "the badge must draw at the mapped bbox corner (found {badge_during})"
    );

    // The label copy draws under the callout's bbox, in white on the tinted box.
    let label_before = count_in(&before, 30, 145, 200, 178, is_white);
    let label_during = count_in(&during, 30, 145, 200, 178, is_white);
    eprintln!("callout label white pixels: before {label_before}, during {label_during}");
    assert_eq!(label_before, 0, "the label must not draw before its onset");
    assert!(
        label_during > 10,
        "the label must draw at its declared position (found {label_during})"
    );

    // A request that still asks for the unimplemented karaoke variant keeps its named refusal.
    let karaoke = json!({
        "shots": [{"id": "s1", "seconds": 1.0}],
        "captions_karaoke": true
    });
    let error = compile(&karaoke, &config)
        .await
        .expect_err("karaoke is declared out of v1");
    assert!(
        error.to_string().contains("captions_not_supported"),
        "the unimplemented caption variant is refused by name: {error}"
    );
}
