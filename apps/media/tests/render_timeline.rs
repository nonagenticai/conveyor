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
//!
//! ffmpeg is the executor's own tool; where the runner has no ffmpeg the end-to-end cases say so
//! and skip, exactly as the music-bed suite does.

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use conveyor_media::common::{Config, process};
use conveyor_media::timeline;
use conveyor_media::timeline::captions::{self, Format};
use conveyor_media::timeline::plan::{
    Clip, Cue, Edl, Plan, Segment, Settings, TICKS_PER_SECOND, Track, TrackKind, Word,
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
        edl,
    }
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
    let delivered = timeline::audio::master(&film, &mastered, &config)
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
