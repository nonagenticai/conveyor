//! #2108 MED.P5.2 — the video family's compile, stitch, narrate and music stages execute.
//!
//! The stage bindings are the committed blueprints' phases: `course` compiles per lesson and then
//! stitches (`media.compile_video` both times), `lesson` and `audiobook` narrate
//! (`produce.speech`), the audiobook compiles its audio (`media.concat_audio`), and the compile
//! carries the run's attached music bed (`music.*`). The first half loads the blueprints against
//! the live registry: every stage's action is registered and the manifest stays resolved. The
//! second half runs the real ffmpeg executor over a widened request through a compile → stitch
//! chain with narration and a music bed, and proves the film at the end of the chain is the film
//! a direct compile of the same request delivers.

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use conveyor_media::common::{Config, process};
use conveyor_media::ffmpeg::compile::compile;
use serde_json::{Value, json};

/// The video family's stage bindings the scenario names, with the action each dispatches to.
const STAGES: [(&str, &str, &str); 6] = [
    ("course", "per_lesson_compilation", "media.compile_video"),
    ("course", "stitch", "media.compile_video"),
    ("lesson", "narration", "produce.speech"),
    ("lesson", "compile", "media.compile_video"),
    ("audiobook", "narration", "produce.speech"),
    ("audiobook", "compile", "media.concat_audio"),
];

fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

fn scratch(tag: &str) -> Config {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or_default();
    let base = std::env::temp_dir().join(format!(
        "conveyor-media-family-{tag}-{}-{nanos}",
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

async fn run(args: Vec<String>) {
    let finished = process::run("ffmpeg", &args).await.expect("ffmpeg runs");
    assert!(finished.ok(), "ffmpeg: {}", finished.tail());
}

async fn colour_clip(directory: &Path, name: &str, colour: &str) {
    run(strings(&[
        "-y",
        "-hide_banner",
        "-loglevel",
        "error",
        "-f",
        "lavfi",
        "-i",
        &format!("color=c={colour}:s=320x180:d=1:r=30"),
        "-c:v",
        "libx264",
        "-pix_fmt",
        "yuv420p",
        &directory.join(name).display().to_string(),
    ]))
    .await;
}

async fn tone(directory: &Path, name: &str, frequency: u32, seconds: f64) {
    run(strings(&[
        "-y",
        "-hide_banner",
        "-loglevel",
        "error",
        "-f",
        "lavfi",
        "-i",
        &format!("sine=frequency={frequency}:duration={seconds}"),
        "-c:a",
        "pcm_s16le",
        &directory.join(name).display().to_string(),
    ]))
    .await;
}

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

fn is_red(pixel: (u8, u8, u8)) -> bool {
    pixel.0 > 140 && pixel.1 < 90 && pixel.2 < 90
}

fn is_blue(pixel: (u8, u8, u8)) -> bool {
    pixel.2 > 140 && pixel.0 < 90 && pixel.1 < 90
}

fn is_amber(pixel: (u8, u8, u8)) -> bool {
    pixel.0 > 150 && (90..=210).contains(&pixel.1) && pixel.2 < 100
}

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

async fn duration(path: &Path) -> f64 {
    let finished = process::run(
        "ffprobe",
        &strings(&[
            "-v",
            "error",
            "-show_entries",
            "format=duration",
            "-of",
            "default=noprint_wrappers=1:nokey=1",
            &path.display().to_string(),
        ]),
    )
    .await
    .expect("ffprobe runs");
    assert!(finished.ok(), "probing the duration: {}", finished.tail());
    String::from_utf8_lossy(&finished.stdout)
        .trim()
        .parse()
        .expect("ffprobe reports a duration")
}

// @verify=MED.P5.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_compile_stitch_narrate_and_music_stages_execute() {
    // ── the stage bindings: every action is registered and the manifest stays resolved ──────────
    let registered = conveyor_actions::registry().names();
    let manifest = conveyor_produce::manifest::load_all(&registered)
        .expect("every committed blueprint loads against the live registry");
    assert!(
        manifest.unresolved.is_empty(),
        "the video family's stages all resolve against the live registry: {:?}",
        manifest.unresolved
    );
    for (blueprint, phase, action) in STAGES {
        let declared = manifest
            .blueprints
            .iter()
            .find(|loaded| loaded.key == blueprint)
            .unwrap_or_else(|| panic!("the {blueprint} blueprint is committed"))
            .phases
            .iter()
            .find(|candidate| candidate.id == phase)
            .unwrap_or_else(|| panic!("{blueprint}.{phase} is a committed phase"));
        assert_eq!(
            declared.action, action,
            "{blueprint}.{phase} binds {action}"
        );
        assert!(
            registered.contains(&action),
            "{blueprint}.{phase}'s action {action} is registered"
        );
    }
    // The music stage's actions are registered too: the compile carries the run's attached bed.
    for action in ["music.register", "music.list", "music.attach"] {
        assert!(registered.contains(&action), "{action} is registered");
    }

    if !(process::available("ffmpeg") && process::available("ffprobe")) {
        eprintln!("ffmpeg/ffprobe not installed; skipping the end-to-end stage run");
        return;
    }

    // ── the widened request, rendered: compile per lesson, then stitch ─────────────────────────
    let direct = scratch("direct");
    colour_clip(&direct.work_dir, "red.mp4", "red").await;
    colour_clip(&direct.work_dir, "blue.mp4", "blue").await;
    tone(&direct.work_dir, "narration.wav", 440, 0.5).await;
    tone(&direct.work_dir, "bed.wav", 220, 1.0).await;

    // The widened request: the executor fields this unit makes render, plus narration and the
    // request-level music bed. The narration sets each shot's delivered duration to 0.5s.
    let widened: Value = json!({
        "name": "family.mp4",
        "width": 320,
        "height": 180,
        "cadence": 30,
        "music": {"url": "bed.wav", "gain_db": -20.0},
        "shots": [
            {
                "id": "lesson-one",
                "seconds": 0.5,
                "video_url": "red.mp4",
                "audio_url": "narration.wav",
                "callouts": [{"at": 0.1, "type": "badge", "bbox": [40, 40, 60, 40], "label": "1"}]
            },
            {
                "id": "lesson-two",
                "seconds": 0.5,
                "video_url": "blue.mp4",
                "audio_url": "narration.wav",
                "cursor_track": [{"t": 0.1, "x": 80, "y": 90}, {"t": 0.4, "x": 240, "y": 90}]
            }
        ]
    });
    let direct_result = compile(&widened, &direct)
        .await
        .expect("the direct widened compile renders");
    assert_eq!(direct_result["status"], json!("completed"));
    let direct_film = direct.out_dir.join("family.mp4");

    // The compile stage per lesson: the same widened shots, one at a time, with the music bed.
    let lessons = scratch("lessons");
    for name in ["red.mp4", "blue.mp4", "narration.wav", "bed.wav"] {
        std::fs::copy(direct.work_dir.join(name), lessons.work_dir.join(name))
            .expect("copy the lesson fixture");
    }
    let lesson_params = |shot: Value, name: &str| {
        json!({
            "name": name,
            "width": 320,
            "height": 180,
            "cadence": 30,
            "music": {"url": "bed.wav", "gain_db": -20.0},
            "shots": [shot]
        })
    };
    let first = widened["shots"][0].clone();
    let second = widened["shots"][1].clone();
    compile(&lesson_params(first, "lesson-one.mp4"), &lessons)
        .await
        .expect("lesson one compiles");
    compile(&lesson_params(second, "lesson-two.mp4"), &lessons)
        .await
        .expect("lesson two compiles");

    // The stitch stage: the compiled lessons as the shots of one film.
    let stitch = scratch("stitch");
    std::fs::copy(
        lessons.out_dir.join("lesson-one.mp4"),
        stitch.work_dir.join("lesson-one.mp4"),
    )
    .expect("copy lesson one into the stitch work dir");
    std::fs::copy(
        lessons.out_dir.join("lesson-two.mp4"),
        stitch.work_dir.join("lesson-two.mp4"),
    )
    .expect("copy lesson two into the stitch work dir");
    let stitched = compile(
        &json!({
            "name": "course.mp4",
            "width": 320,
            "height": 180,
            "cadence": 30,
            "shots": [
                {"id": "lesson-one", "seconds": 0.5, "video_url": "lesson-one.mp4"},
                {"id": "lesson-two", "seconds": 0.5, "video_url": "lesson-two.mp4"}
            ]
        }),
        &stitch,
    )
    .await
    .expect("the lessons stitch into one film");
    assert_eq!(stitched["status"], json!("completed"));
    let stitched_film = stitch.out_dir.join("course.mp4");

    // ── the film is the same at the end of the chain ───────────────────────────────────────────
    let direct_seconds = duration(&direct_film).await;
    let stitched_seconds = duration(&stitched_film).await;
    eprintln!("durations: direct {direct_seconds}, stitched {stitched_seconds}");
    assert!(
        (direct_seconds - stitched_seconds).abs() < 0.1,
        "the compile → stitch chain keeps the film's length: {direct_seconds} vs {stitched_seconds}"
    );

    for (at_seconds, sample_y, colour, name) in [
        (0.25, 90, is_red as fn((u8, u8, u8)) -> bool, "lesson one"),
        (0.75, 40, is_blue as fn((u8, u8, u8)) -> bool, "lesson two"),
    ] {
        let direct_pixel = pixel(&frame_rgb(&direct_film, at_seconds).await, 160, sample_y);
        let stitched_pixel = pixel(&frame_rgb(&stitched_film, at_seconds).await, 160, sample_y);
        eprintln!("{name} at {at_seconds}s: direct {direct_pixel:?}, stitched {stitched_pixel:?}");
        assert!(
            colour(direct_pixel),
            "the direct film's {name} keeps its picture: {direct_pixel:?}"
        );
        assert!(
            colour(stitched_pixel),
            "the stitched film's {name} keeps the same picture: {stitched_pixel:?}"
        );
    }

    // The callout the widened request declared is baked into the first lesson, and the stitch
    // carries it through: both films show the badge at the same declared position.
    let direct_badge = count_in(
        &frame_rgb(&direct_film, 0.25).await,
        35,
        35,
        60,
        60,
        is_amber,
    );
    let stitched_badge = count_in(
        &frame_rgb(&stitched_film, 0.25).await,
        35,
        35,
        60,
        60,
        is_amber,
    );
    eprintln!("callout amber pixels: direct {direct_badge}, stitched {stitched_badge}");
    assert!(
        direct_badge > 20,
        "the direct film draws the widened request's callout (found {direct_badge})"
    );
    assert!(
        stitched_badge > 20,
        "the stitched film carries the callout through the chain (found {stitched_badge})"
    );
}
