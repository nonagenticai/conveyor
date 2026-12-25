//! The timeline render executor, proven end to end through its public API with real ffmpeg.
//!
//! @verify=M5V.4 — a narration track, a music bed and word-timed captions render through
//!   `media.render_timeline`: the 220 Hz bed is measurably lower under the narration than in the
//!   gap, the master measures −14 LUFS ±0.5 with true peak at or below −1 dBTP, the caption track
//!   burns into the picture (white pixels where the background has none) and the same cues export
//!   as SRT.
//! @verify=M5V.6 — a ten-segment render; one clip then changes, and the second plan reuses the
//!   nine unchanged segment artefacts, renders only the changed segment, and produces the final
//!   film from their concatenation.
//! @verify=CMP.P3.1 — the existing render_timeline and composition suites are the #2475
//!   regression evidence: the overlay and still changes leave every pre-existing case green.
//!
//! ffmpeg is the executor's own tool; where the runner has no ffmpeg the end-to-end cases say so
//! and skip, exactly as the music-bed suite does.

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use conveyor_media::common::{CapabilityError, Config, process};
use conveyor_media::timeline;
use conveyor_media::timeline::captions::{self, Format};
use conveyor_media::timeline::plan::{
    CaptionMode, Clip, Cue, Edl, Plan, Segment, Settings, TICKS_PER_SECOND, Track, TrackKind,
    Transform, Transition, Word,
};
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
        "conveyor-timeline-{tag}-{}-{nanos}",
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

/// Place the plan where the runner materialises every declared input: `<work_dir>/inputs/`.
fn write_plan_input(config: &Config, bytes: &[u8]) {
    let inputs = config.work_dir.join("inputs");
    std::fs::create_dir_all(&inputs).expect("create the inputs directory");
    std::fs::write(inputs.join("plan"), bytes).expect("write the plan input");
}

/// A colour clip of `seconds`, no audio, at the project shape.
async fn colour_clip(
    directory: &Path,
    name: &str,
    colour: &str,
    width: u32,
    height: u32,
    fps: u32,
    seconds: f64,
) {
    run(strings(&[
        "-y",
        "-hide_banner",
        "-loglevel",
        "error",
        "-f",
        "lavfi",
        "-i",
        &format!("color=c={colour}:s={width}x{height}:d={seconds}:r={fps}"),
        "-c:v",
        "libx264",
        "-pix_fmt",
        "yuv420p",
        &directory.join(name).display().to_string(),
    ]))
    .await;
}

/// A two-second overlay video: red in its first second, blue in its second, so the source window
/// each segment composes is visible in the pixels.
async fn two_tone_clip(directory: &Path, name: &str, width: u32, height: u32, fps: u32) {
    run(strings(&[
        "-y",
        "-hide_banner",
        "-loglevel",
        "error",
        "-f",
        "lavfi",
        "-i",
        &format!("color=c=0xff0000:s={width}x{height}:d=1:r={fps}"),
        "-f",
        "lavfi",
        "-i",
        &format!("color=c=0x0000ff:s={width}x{height}:d=1:r={fps}"),
        "-filter_complex",
        "[0:v][1:v]concat=n=2:v=1:a=0",
        "-c:v",
        "libx264",
        "-pix_fmt",
        "yuv420p",
        &directory.join(name).display().to_string(),
    ]))
    .await;
}

/// Narration: a 1 kHz tone at 0.25 amplitude, silent in [0.7, 1.3), two seconds long.
async fn narration(directory: &Path, name: &str) {
    run(strings(&[
        "-y",
        "-hide_banner",
        "-loglevel",
        "error",
        "-f",
        "lavfi",
        "-i",
        "sine=frequency=1000:duration=2:sample_rate=48000",
        "-af",
        "volume='0.25*if(between(t,0.7,1.3),0,1)':eval=frame",
        "-ar",
        "48000",
        "-ac",
        "2",
        &directory.join(name).display().to_string(),
    ]))
    .await;
}

/// A two-second 220 Hz bed at +12 dB: far enough from the 1 kHz narration for a band pass to
/// isolate it, and loud enough that a duck of many dB is measurable.
async fn music_bed(directory: &Path, name: &str) {
    run(strings(&[
        "-y",
        "-hide_banner",
        "-loglevel",
        "error",
        "-f",
        "lavfi",
        "-i",
        "sine=frequency=220:duration=2:sample_rate=48000",
        "-af",
        "volume=12dB",
        "-ar",
        "48000",
        "-ac",
        "2",
        &directory.join(name).display().to_string(),
    ]))
    .await;
}

/// The mean level of the 220 Hz band in `[start, end)`; the window is trimmed inside the graph
/// (an output `-ss`/`-t` dilutes the measurement after `volumedetect`).
async fn band_mean_volume(path: &Path, start: f64, end: f64) -> f64 {
    let filter = format!(
        "atrim=start={start}:end={end},\
         bandpass=f=220:width_type=h:width=60,bandpass=f=220:width_type=h:width=60,\
         volumedetect"
    );
    let finished = process::run(
        "ffmpeg",
        &strings(&[
            "-hide_banner",
            "-i",
            &path.display().to_string(),
            "-af",
            &filter,
            "-f",
            "null",
            "-",
        ]),
    )
    .await
    .expect("ffmpeg runs");
    assert!(finished.ok(), "measuring {path:?}: {}", finished.tail());
    let line = finished
        .stderr
        .lines()
        .find(|line| line.contains("mean_volume:"))
        .unwrap_or_else(|| panic!("volumedetect reports no mean_volume: {}", finished.stderr));
    line.split("mean_volume:")
        .nth(1)
        .and_then(|rest| rest.split_whitespace().next())
        .and_then(|value| value.parse::<f64>().ok())
        .unwrap_or_else(|| panic!("cannot parse mean_volume from {line:?}"))
}

/// The count of near-white pixels in one horizontal band of one frame.
async fn white_pixels(path: &Path, at_seconds: f64, width: u32, height: u32, y: u32) -> usize {
    let crop = format!("crop={width}:{height}:0:{y}");
    let finished = process::run(
        "ffmpeg",
        &strings(&[
            "-hide_banner",
            "-loglevel",
            "error",
            "-i",
            &path.display().to_string(),
            "-ss",
            &format!("{at_seconds}"),
            "-frames:v",
            "1",
            "-vf",
            &crop,
            "-pix_fmt",
            "gray",
            "-f",
            "rawvideo",
            "-",
        ]),
    )
    .await
    .expect("ffmpeg runs");
    assert!(finished.ok(), "extracting a frame: {}", finished.tail());
    finished.stdout.iter().filter(|pixel| **pixel > 200).count()
}

fn cue() -> Cue {
    let start = TICKS_PER_SECOND / 5; // 0.2 s
    let end = TICKS_PER_SECOND * 9 / 5; // 1.8 s
    Cue {
        id: Some("cue_01".to_string()),
        start_ticks: start,
        end_ticks: end,
        text: "A finished cut needs one record.".to_string(),
        words: vec![
            Word {
                text: "A".to_string(),
                start_ticks: start,
                end_ticks: start + 4_000,
            },
            Word {
                text: "finished".to_string(),
                start_ticks: start + 4_000,
                end_ticks: start + 20_000,
            },
            Word {
                text: "cut".to_string(),
                start_ticks: start + 20_000,
                end_ticks: start + 40_000,
            },
            Word {
                text: "needs".to_string(),
                start_ticks: start + 40_000,
                end_ticks: start + 60_000,
            },
            Word {
                text: "one".to_string(),
                start_ticks: start + 60_000,
                end_ticks: start + 80_000,
            },
            Word {
                text: "record.".to_string(),
                start_ticks: start + 80_000,
                end_ticks: end,
            },
        ],
    }
}

fn clip(source: &str, seconds: u64) -> Clip {
    Clip {
        source: source.to_string(),
        source_in_ticks: 0,
        source_out_ticks: Some(seconds * TICKS_PER_SECOND),
        start_ticks: 0,
        speed: None,
        fit: None,
        transform: None,
        opacity: None,
        volume: 1.0,
        fade_in_ticks: 0,
        fade_out_ticks: 0,
        transition_in: None,
        duck_under: None,
        duck_db: None,
    }
}

fn segment(index: u32, edl: Edl, settings: &Settings, seconds: u64) -> Segment {
    Segment {
        index,
        start_ticks: index as u64 * seconds * TICKS_PER_SECOND,
        end_ticks: (index as u64 + 1) * seconds * TICKS_PER_SECOND,
        key: Plan::segment_key(settings, &edl).expect("the segment key"),
        cached_input: None,
        transition_in: None,
        edl,
    }
}

/// A continuous 440 Hz tone of `seconds`, so a segment has audio to master.
async fn tone(directory: &Path, name: &str, seconds: f64) {
    run(strings(&[
        "-y",
        "-hide_banner",
        "-loglevel",
        "error",
        "-f",
        "lavfi",
        "-i",
        &format!("sine=frequency=440:duration={seconds}:sample_rate=48000"),
        "-af",
        "volume=0.2",
        "-ar",
        "48000",
        "-ac",
        "2",
        &directory.join(name).display().to_string(),
    ]))
    .await;
}

/// A one-frame still image of `colour` at the given shape.
async fn still_image(directory: &Path, name: &str, colour: &str, width: u32, height: u32) {
    run(strings(&[
        "-y",
        "-hide_banner",
        "-loglevel",
        "error",
        "-f",
        "lavfi",
        "-i",
        &format!("color=c={colour}:s={width}x{height}:d=1:r=1"),
        "-frames:v",
        "1",
        &directory.join(name).display().to_string(),
    ]))
    .await;
}

/// The RGB of one pixel of the frame at `at_seconds`.
async fn pixel(path: &Path, at_seconds: f64, x: u32, y: u32) -> [u8; 3] {
    let finished = process::run(
        "ffmpeg",
        &strings(&[
            "-hide_banner",
            "-loglevel",
            "error",
            "-i",
            &path.display().to_string(),
            "-ss",
            &format!("{at_seconds}"),
            "-frames:v",
            "1",
            "-vf",
            // Convert before cropping: ffmpeg 9 rejects a 1x1 crop on a 4:2:0 YUV frame.
            &format!("format=rgb24,crop=1:1:{x}:{y}"),
            "-pix_fmt",
            "rgb24",
            "-f",
            "rawvideo",
            "-",
        ]),
    )
    .await
    .expect("ffmpeg runs");
    assert!(finished.ok(), "sampling {path:?}: {}", finished.tail());
    assert!(finished.stdout.len() >= 3, "the sample carries RGB bytes");
    [finished.stdout[0], finished.stdout[1], finished.stdout[2]]
}

/// Write `plan` as the reserved input and render it at final quality.
async fn render_plan(
    config: &Config,
    plan: &serde_json::Value,
    name: &str,
) -> Result<serde_json::Value, CapabilityError> {
    let bytes = serde_json::to_vec(plan).expect("the plan serialises");
    write_plan_input(config, &bytes);
    let digest = {
        use sha2::{Digest, Sha256};
        let digest = Sha256::digest(&bytes);
        digest
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    };
    timeline::render_timeline(
        &json!({
            "plan": {"document_id": "00000000-0000-4000-8000-000000000247", "sha256": digest},
            "settings": {"name": name},
            "quality": "final",
        }),
        config,
    )
    .await
}

/// The `@verify=M5V.4` case: narration, music and captions mix to the loudness contract.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn narration_music_and_captions_meet_the_contract() {
    if !process::available("ffmpeg") {
        eprintln!("ffmpeg not installed; skipping the end-to-end case");
        return;
    }
    let config = scratch("mix");
    colour_clip(&config.work_dir, "plate.mp4", "0x101010", 640, 360, 30, 2.0).await;
    narration(&config.work_dir, "voice.wav").await;
    music_bed(&config.work_dir, "bed.wav").await;

    let settings = Settings {
        width: 640,
        height: 360,
        fps: 30,
        sample_rate: 48_000,
        name: Some("mix.mp4".to_string()),
        // This case's captions carry word timing and prove the word-by-word burn path.
        caption_mode: CaptionMode::Word,
        ..Settings::default()
    };
    let edl = Edl {
        tracks: vec![
            Track {
                kind: TrackKind::Video,
                muted: false,
                hidden: false,
                clips: vec![clip("plate.mp4", 2)],
            },
            Track {
                kind: TrackKind::Audio,
                muted: false,
                hidden: false,
                clips: vec![clip("voice.wav", 2)],
            },
            Track {
                kind: TrackKind::Music,
                muted: false,
                hidden: false,
                clips: vec![Clip {
                    volume: 0.25, // the bed sits 12 dB under unity and ducks further
                    duck_under: Some("audio".to_string()),
                    duck_db: Some(-12.0),
                    ..clip("bed.wav", 2)
                }],
            },
        ],
        captions: vec![cue()],
    };
    let plan = json!({
        "schema": "studio.render-plan/1",
        "settings": settings,
        "sources": [
            {"name": "plate.mp4"},
            {"name": "voice.wav"},
            {"name": "bed.wav"}
        ],
        "segments": [{
            "index": 0,
            "start_ticks": 0,
            "end_ticks": 2 * TICKS_PER_SECOND,
            "key": Plan::segment_key(&settings, &edl).expect("key"),
            "edl": edl,
        }],
    });
    let plan_bytes = serde_json::to_vec(&plan).expect("the plan serialises");
    let plan_sha = {
        use sha2::{Digest, Sha256};
        let digest = Sha256::digest(&plan_bytes);
        digest
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    };
    write_plan_input(&config, &plan_bytes);

    let params = json!({
        "plan": {"document_id": "00000000-0000-4000-8000-000000000174", "sha256": plan_sha},
        "settings": {"name": "mix.mp4"},
        "quality": "final",
    });
    let result = timeline::render_timeline(&params, &config)
        .await
        .expect("the timeline renders");
    assert_eq!(result["status"], json!("completed"));
    assert_eq!(result["quality"], json!("final"));
    let output = config.out_dir.join("mix.mp4");
    assert!(output.is_file(), "the render lands in out_dir");

    // Ducking: the bed rests in the narration's gap and dips while the narration speaks.
    let resting = band_mean_volume(&output, 0.85, 1.15).await;
    let ducked = band_mean_volume(&output, 0.30, 0.65).await;
    eprintln!("music bed under narration: resting {resting:.1} dB, ducked {ducked:.1} dB");
    assert!(
        resting - ducked >= 4.0,
        "the bed must duck at least 4 dB under the narration: resting {resting:.1} dB, \
         ducked {ducked:.1} dB"
    );

    // Loudness contract: −14 LUFS ±0.5, true peak ≤ −1 dBTP.
    let loudness = timeline::audio::measure(&output)
        .await
        .expect("the delivered film measures");
    eprintln!(
        "master: {:.1} LUFS integrated, {:.1} dBTP",
        loudness.integrated_lufs, loudness.true_peak_db
    );
    assert!(
        (loudness.integrated_lufs + 14.0).abs() <= 0.5,
        "the master is {:.1} LUFS, not −14 ±0.5",
        loudness.integrated_lufs
    );
    assert!(
        loudness.true_peak_db <= -1.0,
        "the master peaks at {:.1} dBTP, above the −1 dBTP ceiling",
        loudness.true_peak_db
    );

    // Burn-in: the lower third carries white caption pixels; the upper band does not.
    let bottom = white_pixels(&output, 0.5, 640, 120, 240).await;
    let top = white_pixels(&output, 0.5, 640, 120, 0).await;
    eprintln!("caption burn-in: bottom band {bottom} white pixels, top band {top}");
    assert!(
        bottom >= 20 && bottom > top * 10 + 20,
        "the caption must burn into the lower third: bottom {bottom}, top {top}"
    );

    // Sidecar: the same cues export as SRT.
    let cues = vec![cue()];
    let export = timeline::export_captions(&json!({"cues": cues, "format": "srt"}), &config)
        .await
        .expect("the cues export");
    assert_eq!(export["output"], json!("captions.srt"));
    let srt = std::fs::read_to_string(config.out_dir.join("captions.srt")).expect("srt written");
    assert!(
        srt.contains("A finished cut needs one record."),
        "the SRT carries the cue text: {srt}"
    );
    assert!(
        srt.contains("00:00:00,200 --> 00:00:01,800"),
        "the SRT carries the cue timing: {srt}"
    );
    // The VTT form is the same cues with the VTT header and separator.
    let vtt = captions::export(&cues, Format::Vtt);
    assert!(vtt.starts_with("WEBVTT"), "{vtt}");

    // The document path: the runner materialises a caption document in `<work_dir>/inputs/`.
    std::fs::create_dir_all(config.work_dir.join("inputs")).expect("create the inputs directory");
    std::fs::write(
        config.work_dir.join("inputs/captions"),
        serde_json::to_vec(&cues).expect("the cue array serialises"),
    )
    .expect("write the caption input");
    let documented = timeline::export_captions(
        &json!({"document_id": "00000000-0000-4000-8000-000000000001", "format": "vtt"}),
        &config,
    )
    .await
    .expect("the caption document exports");
    assert_eq!(documented["output"], json!("captions.vtt"));
    let documented_vtt =
        std::fs::read_to_string(config.out_dir.join("captions.vtt")).expect("the vtt is written");
    assert!(documented_vtt.starts_with("WEBVTT"), "{documented_vtt}");
}

/// The `@verify=M5V.6` case: one changed clip re-renders one of ten segments.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn one_changed_clip_rerenders_only_its_segment() {
    if !process::available("ffmpeg") {
        eprintln!("ffmpeg not installed; skipping the end-to-end case");
        return;
    }
    let config = scratch("segments");
    // Ten one-second segments; segment 4 changes colour (and so its key) between the renders.
    for index in 0..10 {
        let colour = if index == 4 { "0x303030" } else { "0x101010" };
        colour_clip(
            &config.work_dir,
            &format!("plate-{index}.mp4"),
            colour,
            320,
            180,
            30,
            1.0,
        )
        .await;
    }
    colour_clip(
        &config.work_dir,
        "plate-4b.mp4",
        "0x808080",
        320,
        180,
        30,
        1.0,
    )
    .await;
    // A one-second narration per segment so every segment carries audio.
    run(strings(&[
        "-y",
        "-hide_banner",
        "-loglevel",
        "error",
        "-f",
        "lavfi",
        "-i",
        "sine=frequency=440:duration=1:sample_rate=48000",
        "-af",
        "volume=0.2",
        "-ar",
        "48000",
        "-ac",
        "2",
        &config.work_dir.join("tone.wav").display().to_string(),
    ]))
    .await;

    let settings = Settings {
        width: 320,
        height: 180,
        fps: 30,
        sample_rate: 48_000,
        name: Some("first.mp4".to_string()),
        caption_mode: CaptionMode::Cue,
        ..Settings::default()
    };
    let build_edl = |source: &str| Edl {
        tracks: vec![
            Track {
                kind: TrackKind::Video,
                muted: false,
                hidden: false,
                clips: vec![clip(source, 1)],
            },
            Track {
                kind: TrackKind::Audio,
                muted: false,
                hidden: false,
                clips: vec![clip("tone.wav", 1)],
            },
        ],
        captions: vec![],
    };
    let mut segments: Vec<Segment> = (0..10)
        .map(|index| {
            segment(
                index,
                build_edl(&format!("plate-{index}.mp4")),
                &settings,
                1,
            )
        })
        .collect();
    let plan = json!({
        "schema": "studio.render-plan/1",
        "settings": settings,
        "sources": (0..10).map(|i| json!({"name": format!("plate-{i}.mp4")}))
            .chain([json!({"name": "tone.wav"})])
            .collect::<Vec<_>>(),
        "segments": segments,
    });
    let plan_bytes = serde_json::to_vec(&plan).expect("the plan serialises");
    let plan_sha = {
        use sha2::{Digest, Sha256};
        let digest = Sha256::digest(&plan_bytes);
        digest
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    };
    write_plan_input(&config, &plan_bytes);
    let params = json!({
        "plan": {"document_id": "00000000-0000-4000-8000-000000000174", "sha256": plan_sha},
        "settings": {"name": "first.mp4"},
        "quality": "final",
    });
    let first = timeline::render_timeline(&params, &config)
        .await
        .expect("the first render runs");
    assert_eq!(first["status"], json!("completed"));
    assert_eq!(first["rendered"], json!([0, 1, 2, 3, 4, 5, 6, 7, 8, 9]));
    assert_eq!(first["reused"], json!([]));
    let first_output = config.out_dir.join("first.mp4");
    assert!(first_output.is_file(), "the first film lands");
    // Every plan segment also lands in `out_dir`, because the runner stores only what the job
    // declared and those stored artefacts are the next render's cache.
    for index in 0..10 {
        assert!(
            config
                .out_dir
                .join(format!("segment-{index}.mp4"))
                .is_file(),
            "segment {index} lands in out_dir"
        );
    }

    // Change one clip: segment 4's source becomes the grey plate, changing exactly its key.
    let mut second_settings = settings.clone();
    second_settings.name = Some("second.mp4".to_string());
    segments[4] = segment(4, build_edl("plate-4b.mp4"), &second_settings, 1);
    let mut reused_segments = segments.clone();
    // The runner materialises a declared cached input in `<work_dir>/inputs/`; the first render's
    // stored artefact is copied there to stand in for the next job's fetched cache input.
    std::fs::create_dir_all(config.work_dir.join("inputs")).expect("create the inputs directory");
    for (index, segment) in reused_segments.iter_mut().enumerate() {
        if index != 4 {
            let name = format!("segment-{index}.mp4");
            std::fs::copy(
                config.out_dir.join(&name),
                config.work_dir.join("inputs").join(&name),
            )
            .expect("the first render's artefact is the cache hit");
            segment.cached_input = Some(name);
        }
    }
    let second_plan = json!({
        "schema": "studio.render-plan/1",
        "settings": second_settings,
        "sources": (0..10).map(|i| json!({"name": format!("plate-{i}.mp4")}))
            .chain([
                json!({"name": "plate-4b.mp4"}),
                json!({"name": "tone.wav"}),
            ])
            .collect::<Vec<_>>(),
        "segments": reused_segments,
    });
    let second_bytes = serde_json::to_vec(&second_plan).expect("the plan serialises");
    let second_sha = {
        use sha2::{Digest, Sha256};
        let digest = Sha256::digest(&second_bytes);
        digest
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    };
    write_plan_input(&config, &second_bytes);
    let second = timeline::render_timeline(
        &json!({
            "plan": {"document_id": "00000000-0000-4000-8000-000000000174", "sha256": second_sha},
            "quality": "final",
            "settings": {"name": "second.mp4"},
        }),
        &config,
    )
    .await
    .expect("the second render runs");

    assert_eq!(
        second["rendered"],
        json!([4]),
        "only the changed segment renders"
    );
    assert_eq!(
        second["reused"],
        json!([0, 1, 2, 3, 5, 6, 7, 8, 9]),
        "the nine unchanged segments are reused"
    );
    let output = config.out_dir.join("second.mp4");
    assert!(output.is_file(), "the second film lands");
    assert!(
        (second["duration_seconds"].as_f64().unwrap_or_default() - 10.0).abs() < 0.25,
        "the concatenated film spans all ten segments: {}",
        second["duration_seconds"]
    );
    assert_ne!(
        first["sha256"], second["sha256"],
        "the changed clip changes the delivered film"
    );
}

/// The `@verify=CMP.P1.1` case: a final segment draws an overlay clip at its declared opacity in
/// its translated transform box, and the base picture stays visible outside that box.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn overlay_track_composes_final() {
    if !process::available("ffmpeg") {
        eprintln!("ffmpeg not installed; skipping the end-to-end case");
        return;
    }
    let config = scratch("overlay-final");
    colour_clip(&config.work_dir, "base.mp4", "0x00a000", 320, 180, 30, 2.0).await;
    still_image(&config.work_dir, "badge.png", "0xff0000", 320, 180).await;
    tone(&config.work_dir, "tone.wav", 2.0).await;

    let settings = Settings {
        width: 320,
        height: 180,
        fps: 30,
        sample_rate: 48_000,
        name: Some("overlay.mp4".to_string()),
        caption_mode: CaptionMode::Cue,
        ..Settings::default()
    };
    let mut badge = clip("badge.png", 2);
    badge.transform = Some(Transform {
        x: 0.25,
        y: -0.25,
        scale: 0.5,
        rotation_deg: 0.0,
    });
    badge.opacity = Some(0.5);
    let edl = Edl {
        tracks: vec![
            Track {
                kind: TrackKind::Video,
                muted: false,
                hidden: false,
                clips: vec![clip("base.mp4", 2)],
            },
            Track {
                kind: TrackKind::Overlay,
                muted: false,
                hidden: false,
                clips: vec![badge],
            },
            Track {
                kind: TrackKind::Audio,
                muted: false,
                hidden: false,
                clips: vec![clip("tone.wav", 2)],
            },
        ],
        captions: vec![],
    };
    let plan = json!({
        "schema": "studio.render-plan/1",
        "settings": settings,
        "sources": [
            {"name": "base.mp4"},
            {"name": "badge.png"},
            {"name": "tone.wav"}
        ],
        "segments": [segment(0, edl, &settings, 2)],
    });
    let result = render_plan(&config, &plan, "overlay.mp4")
        .await
        .expect("the final render composes the overlay");
    assert_eq!(result["status"], json!("completed"));
    let output = config.out_dir.join("overlay.mp4");
    // A half-size box at 320x180 is 160x90; x=+0.25 and y=-0.25 place it at (160, 0).
    let inside = pixel(&output, 1.0, 240, 45).await;
    let outside = pixel(&output, 1.0, 80, 45).await;
    eprintln!("overlay box {inside:?}, base {outside:?}");
    assert!(
        inside[0] > 100 && inside[0] < 180 && (50..120).contains(&inside[1]) && inside[2] < 60,
        "the half-opaque red overlay is blended in its translated box: {inside:?}"
    );
    assert!(
        outside[1] > 120 && outside[0] < 80 && outside[2] < 60,
        "the green base picture is visible where the untranslated box would have been: {outside:?}"
    );
    let corner = pixel(&output, 1.0, 10, 10).await;
    assert!(
        corner[1] > 120 && corner[0] < 80 && corner[2] < 60,
        "the base picture is visible outside the overlay box: {corner:?}"
    );
}

/// The `@verify=CMP.P1.2` case: a video overlay crossing a segment cut contributes its own source
/// window to each segment, so the joined film advances through the overlay continuously.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn overlay_spans_segment_boundary() {
    if !process::available("ffmpeg") {
        eprintln!("ffmpeg not installed; skipping the end-to-end case");
        return;
    }
    let config = scratch("overlay-boundary");
    colour_clip(&config.work_dir, "base.mp4", "0x00a000", 320, 180, 30, 1.0).await;
    two_tone_clip(&config.work_dir, "swatch.mp4", 320, 180, 30).await;
    tone(&config.work_dir, "tone.wav", 1.0).await;

    let settings = Settings {
        width: 320,
        height: 180,
        fps: 30,
        sample_rate: 48_000,
        name: Some("boundary.mp4".to_string()),
        caption_mode: CaptionMode::Cue,
        ..Settings::default()
    };
    // A two-second overlay window across two one-second segments: each segment must compose the
    // half of the overlay its own window covers.
    let swatch = clip("swatch.mp4", 2);
    let edl = Edl {
        tracks: vec![
            Track {
                kind: TrackKind::Video,
                muted: false,
                hidden: false,
                clips: vec![clip("base.mp4", 1)],
            },
            Track {
                kind: TrackKind::Overlay,
                muted: false,
                hidden: false,
                clips: vec![swatch],
            },
            Track {
                kind: TrackKind::Audio,
                muted: false,
                hidden: false,
                clips: vec![clip("tone.wav", 1)],
            },
        ],
        captions: vec![],
    };
    let segments = vec![
        segment(0, edl.clone(), &settings, 1),
        segment(1, edl, &settings, 1),
    ];
    let plan = json!({
        "schema": "studio.render-plan/1",
        "settings": settings,
        "sources": [
            {"name": "base.mp4"},
            {"name": "swatch.mp4"},
            {"name": "tone.wav"}
        ],
        "segments": segments,
    });
    let result = render_plan(&config, &plan, "boundary.mp4")
        .await
        .expect("both segments compose their window of the overlay");
    assert!(
        (result["duration_seconds"].as_f64().unwrap_or_default() - 2.0).abs() < 0.25,
        "the joined film spans both segments: {}",
        result["duration_seconds"]
    );
    let output = config.out_dir.join("boundary.mp4");
    let first = pixel(&output, 0.5, 160, 90).await;
    let second = pixel(&output, 1.5, 160, 90).await;
    eprintln!("overlay windows: first {first:?}, second {second:?}");
    assert!(
        first[0] > 150 && first[2] < 100,
        "the first segment shows the overlay's first second: {first:?}"
    );
    assert!(
        second[2] > 150 && second[0] < 100,
        "the second segment shows the overlay's second second: {second:?}"
    );
}

/// The `@verify=CMP.P1.3` case: an overlay the final compositor cannot draw is refused by name
/// and no output is written.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn overlay_final_unsupported_refused() {
    if !process::available("ffmpeg") {
        eprintln!("ffmpeg not installed; skipping the end-to-end case");
        return;
    }
    let config = scratch("overlay-unsupported");
    colour_clip(&config.work_dir, "base.mp4", "0x00a000", 320, 180, 30, 1.0).await;
    still_image(&config.work_dir, "badge.png", "0xff0000", 320, 180).await;
    tone(&config.work_dir, "tone.wav", 1.0).await;

    let settings = Settings {
        width: 320,
        height: 180,
        fps: 30,
        sample_rate: 48_000,
        name: Some("rotated.mp4".to_string()),
        caption_mode: CaptionMode::Cue,
        ..Settings::default()
    };
    let mut badge = clip("badge.png", 1);
    badge.transform = Some(Transform {
        x: 0.0,
        y: 0.0,
        scale: 0.5,
        rotation_deg: 45.0,
    });
    let edl = Edl {
        tracks: vec![
            Track {
                kind: TrackKind::Video,
                muted: false,
                hidden: false,
                clips: vec![clip("base.mp4", 1)],
            },
            Track {
                kind: TrackKind::Overlay,
                muted: false,
                hidden: false,
                clips: vec![badge],
            },
            Track {
                kind: TrackKind::Audio,
                muted: false,
                hidden: false,
                clips: vec![clip("tone.wav", 1)],
            },
        ],
        captions: vec![],
    };
    let plan = json!({
        "schema": "studio.render-plan/1",
        "settings": settings,
        "sources": [
            {"name": "base.mp4"},
            {"name": "badge.png"},
            {"name": "tone.wav"}
        ],
        "segments": [segment(0, edl, &settings, 1)],
    });
    let error = render_plan(&config, &plan, "rotated.mp4")
        .await
        .expect_err("a rotated overlay is refused");
    assert!(
        error.to_string().contains("overlay_final_not_supported"),
        "{error}"
    );
    assert!(
        !config.out_dir.join("rotated.mp4").exists(),
        "no output is written"
    );
}

/// A rotated video-track clip is refused by name through the public renderer, so the final
/// compositor never silently drops the rotation the timeline declared (CMP.P1.3's contract,
/// extended to the video track).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn video_rotation_unsupported_refused() {
    if !process::available("ffmpeg") {
        eprintln!("ffmpeg not installed; skipping the end-to-end case");
        return;
    }
    let config = scratch("video-unsupported");
    colour_clip(&config.work_dir, "base.mp4", "0x00a000", 320, 180, 30, 1.0).await;
    tone(&config.work_dir, "tone.wav", 1.0).await;

    let settings = Settings {
        width: 320,
        height: 180,
        fps: 30,
        sample_rate: 48_000,
        name: Some("rotated-video.mp4".to_string()),
        caption_mode: CaptionMode::Cue,
        ..Settings::default()
    };
    let mut base = clip("base.mp4", 1);
    base.transform = Some(Transform {
        x: 0.0,
        y: 0.0,
        scale: 1.0,
        rotation_deg: 45.0,
    });
    let edl = Edl {
        tracks: vec![
            Track {
                kind: TrackKind::Video,
                muted: false,
                hidden: false,
                clips: vec![base],
            },
            Track {
                kind: TrackKind::Audio,
                muted: false,
                hidden: false,
                clips: vec![clip("tone.wav", 1)],
            },
        ],
        captions: vec![],
    };
    let plan = json!({
        "schema": "studio.render-plan/1",
        "settings": settings,
        "sources": [
            {"name": "base.mp4"},
            {"name": "tone.wav"}
        ],
        "segments": [segment(0, edl, &settings, 1)],
    });
    let error = render_plan(&config, &plan, "rotated-video.mp4")
        .await
        .expect_err("a rotated video-track clip is refused");
    assert!(
        error.to_string().contains("video_rotation_unsupported"),
        "{error}"
    );
    assert!(
        !config.out_dir.join("rotated-video.mp4").exists(),
        "no output is written"
    );
}

/// The `@verify=CMP.P2.1` case: a three-second still image between two video clips fills its
/// window and the film keeps its declared duration.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn still_image_holds_duration() {
    if !process::available("ffmpeg") {
        eprintln!("ffmpeg not installed; skipping the end-to-end case");
        return;
    }
    let config = scratch("still-holds");
    colour_clip(&config.work_dir, "plate.mp4", "0x0000c0", 320, 180, 30, 1.0).await;
    still_image(&config.work_dir, "slide.png", "0xffe000", 320, 180).await;
    tone(&config.work_dir, "tone.wav", 5.0).await;

    let settings = Settings {
        width: 320,
        height: 180,
        fps: 30,
        sample_rate: 48_000,
        name: Some("stills.mp4".to_string()),
        caption_mode: CaptionMode::Cue,
        ..Settings::default()
    };
    let mut slide = clip("slide.png", 3);
    slide.start_ticks = TICKS_PER_SECOND; // the slide opens the second second
    let edl = Edl {
        tracks: vec![
            Track {
                kind: TrackKind::Video,
                muted: false,
                hidden: false,
                clips: vec![clip("plate.mp4", 1), slide, clip("plate.mp4", 1)],
            },
            Track {
                kind: TrackKind::Audio,
                muted: false,
                hidden: false,
                clips: vec![clip("tone.wav", 5)],
            },
        ],
        captions: vec![],
    };
    let plan = json!({
        "schema": "studio.render-plan/1",
        "settings": settings,
        "sources": [
            {"name": "plate.mp4"},
            {"name": "slide.png"},
            {"name": "tone.wav"}
        ],
        "segments": [segment(0, edl, &settings, 5)],
    });
    let result = render_plan(&config, &plan, "stills.mp4")
        .await
        .expect("the still image holds its window");
    assert!(
        (result["duration_seconds"].as_f64().unwrap_or_default() - 5.0).abs() < 0.1,
        "the film keeps the clip's declared duration: {}",
        result["duration_seconds"]
    );
    let output = config.out_dir.join("stills.mp4");
    let first = pixel(&output, 0.5, 160, 90).await;
    let held = pixel(&output, 2.5, 160, 90).await;
    let last = pixel(&output, 4.5, 160, 90).await;
    eprintln!("stills: first {first:?}, held {held:?}, last {last:?}");
    assert!(
        first[2] > 100 && first[0] < 100,
        "the first video clip leads: {first:?}"
    );
    assert!(
        held[0] > 150 && held[1] > 150 && held[2] < 100,
        "the slide fills its three-second window: {held:?}"
    );
    assert!(
        last[2] > 100 && last[0] < 100,
        "the video clip resumes after the slide: {last:?}"
    );
}

/// The `@verify=CMP.P2.2` case: a still image with a zero timeline window is refused by name
/// through the public renderer, on the video track and on an overlay track, and the error names
/// the clip.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn still_image_requires_duration() {
    if !process::available("ffmpeg") {
        eprintln!("ffmpeg not installed; skipping the end-to-end case");
        return;
    }
    let config = scratch("still-requires");
    still_image(&config.work_dir, "slide.png", "0xffe000", 320, 180).await;

    let settings = Settings {
        width: 320,
        height: 180,
        fps: 30,
        sample_rate: 48_000,
        name: Some("still-video.mp4".to_string()),
        caption_mode: CaptionMode::Cue,
        ..Settings::default()
    };
    let video_edl = Edl {
        tracks: vec![Track {
            kind: TrackKind::Video,
            muted: false,
            hidden: false,
            clips: vec![clip("slide.png", 0)], // source_out == source_in: a zero window
        }],
        captions: vec![],
    };
    let plan = json!({
        "schema": "studio.render-plan/1",
        "settings": settings,
        "sources": [{"name": "slide.png"}],
        "segments": [segment(0, video_edl, &settings, 1)],
    });
    let error = render_plan(&config, &plan, "still-video.mp4")
        .await
        .expect_err("a video-track image clip with no declared duration is refused");
    assert!(
        error.to_string().contains("still_clip_duration_required"),
        "{error}"
    );
    assert!(
        error.to_string().contains("slide.png"),
        "the error names the clip: {error}"
    );
    assert!(
        !config.out_dir.join("still-video.mp4").exists(),
        "no output is written"
    );

    // The same rule covers an overlay-track still, refused before any compositing runs.
    let overlay_settings = Settings {
        name: Some("still-overlay.mp4".to_string()),
        ..settings
    };
    let overlay_edl = Edl {
        tracks: vec![Track {
            kind: TrackKind::Overlay,
            muted: false,
            hidden: false,
            clips: vec![clip("slide.png", 0)],
        }],
        captions: vec![],
    };
    let plan = json!({
        "schema": "studio.render-plan/1",
        "settings": overlay_settings,
        "sources": [{"name": "slide.png"}],
        "segments": [segment(0, overlay_edl, &overlay_settings, 1)],
    });
    let error = render_plan(&config, &plan, "still-overlay.mp4")
        .await
        .expect_err("an overlay-track image clip with no declared duration is refused");
    assert!(
        error.to_string().contains("still_clip_duration_required"),
        "{error}"
    );
    assert!(
        error.to_string().contains("slide.png"),
        "the error names the clip: {error}"
    );
    assert!(
        !config.out_dir.join("still-overlay.mp4").exists(),
        "no output is written"
    );
}

/// The `@verify=AUD.P2.1` case: a 2.187 s high-crest narration muxed over a three-second plate
/// masters to −14 LUFS ±0.5 with true peak at or below −1 dBTP.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_short_peaky_narration_masters_to_the_contract() {
    // @verify=AUD.P2.1
    if !process::available("ffmpeg") {
        eprintln!("ffmpeg not installed; skipping the audio-master case");
        return;
    }
    let config = scratch("master");
    colour_clip(&config.work_dir, "plate.mp4", "0x101010", 320, 180, 30, 3.0).await;
    // High-crest narration: three short word-like bursts over a quiet floor in 2.187 s — the
    // short, peaky shape dynamic-mode loudnorm refused to settle on.
    run(strings(&[
        "-y",
        "-hide_banner",
        "-loglevel",
        "error",
        "-f",
        "lavfi",
        "-i",
        "sine=frequency=1000:duration=2.187:sample_rate=48000",
        "-af",
        "volume='0.7*if(between(t,0.2,0.35)+between(t,0.9,1.05)+between(t,1.6,1.75),1,0)':eval=frame",
        "-ar",
        "48000",
        "-ac",
        "2",
        &config.work_dir.join("voice.wav").display().to_string(),
    ]))
    .await;
    let film = config.work_dir.join("film.mp4");
    run(strings(&[
        "-y",
        "-hide_banner",
        "-loglevel",
        "error",
        "-i",
        &config.work_dir.join("plate.mp4").display().to_string(),
        "-i",
        &config.work_dir.join("voice.wav").display().to_string(),
        "-map",
        "0:v:0",
        "-map",
        "1:a:0",
        "-c:v",
        "copy",
        "-c:a",
        "aac",
        "-b:a",
        "192k",
        "-ar",
        "48000",
        "-ac",
        "2",
        &film.display().to_string(),
    ]))
    .await;

    let mastered = config.out_dir.join("mastered.mp4");
    let delivered = timeline::audio::master(&film, &mastered, &config, 3.0)
        .await
        .expect("the short, high-crest film masters");
    eprintln!(
        "short high-crest master: {:.2} LUFS integrated, {:.2} dBTP",
        delivered.integrated_lufs, delivered.true_peak_db
    );
    assert!(mastered.is_file(), "the master lands in out_dir");
    assert!(
        (delivered.integrated_lufs + 14.0).abs() <= 0.5,
        "the master is {:.2} LUFS, not −14 ±0.5",
        delivered.integrated_lufs
    );
    assert!(
        delivered.true_peak_db <= -1.0,
        "the master peaks at {:.2} dBTP, above the −1 dBTP ceiling",
        delivered.true_peak_db
    );
}

/// FILM-X.4 — a plan whose second segment declares a 45 000-tick `transition_in` renders a
/// cross-segment xfade: two 2 s segments overlap to 3.5 s, the midpoint frame blends both
/// pictures and the audio stream is present; invalid transition plans are refused at validation.
// @verify=FILM-X.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cross_segment_xfade_joins_segments() {
    if !process::available("ffmpeg") {
        eprintln!("ffmpeg not installed; skipping the end-to-end case");
        return;
    }
    let config = scratch("xfade");
    colour_clip(&config.work_dir, "blue.mp4", "0x1e6fd9", 320, 180, 30, 2.0).await;
    colour_clip(&config.work_dir, "red.mp4", "0xd94a1e", 320, 180, 30, 2.0).await;
    tone(&config.work_dir, "tone.wav", 2.0).await;

    let settings = Settings {
        width: 320,
        height: 180,
        fps: 30,
        sample_rate: 48_000,
        name: Some("xfade.mp4".to_string()),
        caption_mode: CaptionMode::Cue,
        ..Settings::default()
    };
    let build_edl = |source: &str| Edl {
        tracks: vec![
            Track {
                kind: TrackKind::Video,
                muted: false,
                hidden: false,
                clips: vec![clip(source, 2)],
            },
            Track {
                kind: TrackKind::Audio,
                muted: false,
                hidden: false,
                clips: vec![clip("tone.wav", 2)],
            },
        ],
        captions: vec![],
    };
    let make_segment =
        |index: u32, source: &str, start: u64, transition_in: Option<Transition>| -> Segment {
            let edl = build_edl(source);
            Segment {
                index,
                start_ticks: start,
                end_ticks: start + 2 * TICKS_PER_SECOND,
                key: Plan::segment_key(&settings, &edl).expect("the segment key"),
                cached_input: None,
                transition_in,
                edl,
            }
        };
    let fade = || Transition {
        kind: "fade".to_string(),
        duration_ticks: 45_000,
    };
    let first = make_segment(0, "blue.mp4", 0, None);
    let second = make_segment(1, "red.mp4", 2 * TICKS_PER_SECOND - 45_000, Some(fade()));
    let plan = json!({
        "schema": "studio.render-plan/1",
        "settings": settings.clone(),
        "sources": [
            {"name": "blue.mp4"},
            {"name": "red.mp4"},
            {"name": "tone.wav"}
        ],
        "segments": [first, second],
    });
    let result = render_plan(&config, &plan, "xfade.mp4")
        .await
        .expect("the xfade plan renders");
    assert_eq!(result["status"], json!("completed"));
    assert!(
        (result["duration_seconds"].as_f64().unwrap_or_default() - 3.5).abs() < 0.15,
        "the overlapped render lasts 3.5 s: {}",
        result["duration_seconds"]
    );
    let output = config.out_dir.join("xfade.mp4");
    let first_pixel = pixel(&output, 0.5, 160, 90).await;
    let second_pixel = pixel(&output, 3.0, 160, 90).await;
    let midpoint = pixel(&output, 1.75, 160, 90).await;
    eprintln!(
        "xfade pixels: first {first_pixel:?}, midpoint {midpoint:?}, second {second_pixel:?}"
    );
    assert!(
        first_pixel[2] > 120 && first_pixel[0] < 100,
        "the first segment is blue: {first_pixel:?}"
    );
    assert!(
        second_pixel[0] > 120 && second_pixel[2] < 100,
        "the second segment is red: {second_pixel:?}"
    );
    assert!(
        midpoint[0] > 50 && midpoint[2] > 50,
        "the midpoint frame blends both segments: {midpoint:?}"
    );
    // The joined film carries a decodable audio stream (the two tones crossfaded by 0.5 s).
    let audio = process::run(
        "ffmpeg",
        &strings(&[
            "-hide_banner",
            "-loglevel",
            "error",
            "-i",
            &output.display().to_string(),
            "-map",
            "0:a:0",
            "-f",
            "null",
            "-",
        ]),
    )
    .await
    .expect("ffmpeg runs");
    assert!(
        audio.ok(),
        "the joined film carries a decodable audio stream: {}",
        audio.tail()
    );

    // Validation refusals: a transition on segment 0, an overlap over half the shorter segment,
    // an unknown transition kind, and a transition that does not overlap by its exact duration.
    let sources = json!([
        {"name": "blue.mp4"},
        {"name": "red.mp4"},
        {"name": "tone.wav"}
    ]);
    let cases: Vec<(serde_json::Value, &str)> = vec![
        (
            json!({
                "schema": "studio.render-plan/1",
                "settings": settings.clone(),
                "sources": sources.clone(),
                "segments": [
                    make_segment(0, "blue.mp4", 0, Some(fade())),
                    make_segment(1, "red.mp4", 2 * TICKS_PER_SECOND - 45_000, Some(fade())),
                ],
            }),
            "segment 0 cannot declare a transition_in",
        ),
        (
            json!({
                "schema": "studio.render-plan/1",
                "settings": settings.clone(),
                "sources": sources.clone(),
                "segments": [
                    make_segment(0, "blue.mp4", 0, None),
                    make_segment(
                        1,
                        "red.mp4",
                        2 * TICKS_PER_SECOND - 100_000,
                        Some(Transition {
                            kind: "fade".to_string(),
                            duration_ticks: 100_000,
                        }),
                    ),
                ],
            }),
            "exceeds half the shorter adjacent segment",
        ),
        (
            json!({
                "schema": "studio.render-plan/1",
                "settings": settings.clone(),
                "sources": sources.clone(),
                "segments": [
                    make_segment(0, "blue.mp4", 0, None),
                    make_segment(
                        1,
                        "red.mp4",
                        2 * TICKS_PER_SECOND - 45_000,
                        Some(Transition {
                            kind: "bogus".to_string(),
                            duration_ticks: 45_000,
                        }),
                    ),
                ],
            }),
            "transition_not_supported",
        ),
        (
            json!({
                "schema": "studio.render-plan/1",
                "settings": settings.clone(),
                "sources": sources.clone(),
                "segments": [
                    make_segment(0, "blue.mp4", 0, None),
                    make_segment(1, "red.mp4", 2 * TICKS_PER_SECOND, Some(fade())),
                ],
            }),
            "overlap the previous segment by exactly its duration",
        ),
    ];
    for (index, (plan, expected)) in cases.iter().enumerate() {
        let error = render_plan(&config, plan, &format!("invalid-{index}.mp4"))
            .await
            .expect_err("the invalid transition plan is refused");
        assert!(
            error.to_string().contains(*expected),
            "expected {expected:?} in {error}"
        );
        assert!(
            !config.out_dir.join(format!("invalid-{index}.mp4")).exists(),
            "no output is written for an invalid plan"
        );
    }
}
