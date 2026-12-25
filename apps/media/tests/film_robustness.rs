// @verify=UNBLOCK.3
//! Film input robustness through the public timeline API with a real ffmpeg.
//!
//! @verify=UNBLOCK.3 — a film with silent audio, a GIF still chapter and a clip shorter than its
//! declared seconds renders to a valid MP4 whose streams and duration match the plan, and its
//! probe evidence matches the `media.verify_recording` acceptance shape for a burn-in film.
//!
//! The verification half of the scenario is also exercised end to end in
//! `crates/actions/tests/verify_recording.rs` (with supplied `probe_evidence` and
//! `caption_mode: "burn_in"`), because the pure judge lives in `conveyor-produce` and this crate
//! does not depend on it. This test proves the film the verifier receives: silent AAC 48 kHz
//! stereo, exact declared duration with the short clip frozen and the GIF held, burn-in captions
//! with no subtitle stream, and 1920x1080/30 fps/H.264 High/yuv420p shape.

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use conveyor_media::common::{Config, process};
use conveyor_media::timeline;
use conveyor_media::timeline::plan::{
    CaptionMode, Clip, Cue, Edl, Plan, Segment, Settings, SourceRef, TICKS_PER_SECOND, Track,
    TrackKind,
};
use serde_json::{Value, json};

fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

fn scratch(tag: &str) -> Config {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or_default();
    let base = std::env::temp_dir().join(format!(
        "conveyor-film-robustness-{tag}-{}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(base.join("work/inputs")).expect("create the work inputs");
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

/// A 1920x1080 30 fps H.264 clip of `seconds`, no audio.
async fn make_clip(path: &Path, colour: &str, seconds: f64) {
    run(strings(&[
        "-y",
        "-hide_banner",
        "-loglevel",
        "error",
        "-f",
        "lavfi",
        "-i",
        &format!("color=c={colour}:s=1920x1080:d={seconds}:r=30"),
        "-c:v",
        "libx264",
        "-preset",
        "veryfast",
        "-crf",
        "23",
        "-pix_fmt",
        "yuv420p",
        &path.display().to_string(),
    ]))
    .await;
}

/// A single-frame GIF still (its own container duration is a few hundredths of a second).
async fn make_gif(path: &Path) {
    run(strings(&[
        "-y",
        "-hide_banner",
        "-loglevel",
        "error",
        "-f",
        "lavfi",
        "-i",
        "color=c=0xd94a1e:s=320x180:d=0.04:r=25",
        "-frames:v",
        "1",
        &path.display().to_string(),
    ]))
    .await;
}

async fn probe(path: &Path) -> Value {
    let args = strings(&[
        "-v",
        "error",
        "-print_format",
        "json",
        "-show_format",
        "-show_streams",
        &path.display().to_string(),
    ]);
    let finished = process::run("ffprobe", &args).await.expect("ffprobe runs");
    assert!(finished.ok(), "ffprobe: {}", finished.tail());
    serde_json::from_slice(&finished.stdout).expect("ffprobe emits JSON")
}

/// Whether a frame decodes at `at_seconds` without error.
async fn frame_decodes(path: &Path, at_seconds: f64) -> bool {
    let args = strings(&[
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
    ]);
    let finished = process::run("ffmpeg", &args).await.expect("ffmpeg runs");
    finished.ok() && finished.stdout.len() >= 1920 * 1080 * 3
}

fn clip(source: &str, source_out_ticks: u64) -> Clip {
    Clip {
        source: source.to_owned(),
        source_in_ticks: 0,
        source_out_ticks: Some(source_out_ticks),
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

// @verify=UNBLOCK.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn film_handles_silent_master_gif_and_short_clips() {
    if !(process::available("ffmpeg") && process::available("ffprobe")) {
        eprintln!("ffmpeg/ffprobe not installed; skipping the film robustness case");
        return;
    }
    let config = scratch("silent-gif-short");
    let inputs = config.work_dir.join("inputs");
    // A 0.5 s clip declared as a 1 s chapter: the timeline renderer must freeze-pad the last
    // frame so the segment, and the film, keep the declared duration.
    make_clip(&inputs.join("short.mp4"), "0x1e6fd9", 0.5).await;
    // A single-frame GIF declared as a 1 s still: it must loop for the chapter instead of ending
    // after its own ~0.04 s duration.
    make_gif(&inputs.join("still.gif")).await;

    let one_second = TICKS_PER_SECOND;
    let settings = Settings {
        width: 1920,
        height: 1080,
        fps: 30,
        sample_rate: 48_000,
        name: Some("robust.mp4".to_owned()),
        caption_mode: CaptionMode::Cue,
        master_lufs: -14.0,
        true_peak_db: -1.0,
    };
    let short_edl = Edl {
        tracks: vec![Track {
            kind: TrackKind::Video,
            muted: false,
            hidden: false,
            clips: vec![clip("inputs/short.mp4", one_second)],
        }],
        captions: vec![],
    };
    let gif_edl = Edl {
        tracks: vec![Track {
            kind: TrackKind::Video,
            muted: false,
            hidden: false,
            clips: vec![clip("inputs/still.gif", one_second)],
        }],
        // Burn-in cue on the GIF chapter: the film is a burn-in film with no subtitle stream.
        captions: vec![Cue {
            id: None,
            start_ticks: one_second,
            end_ticks: 2 * one_second,
            text: "Burn-in caption".to_owned(),
            words: vec![],
        }],
    };
    let short_key = Plan::segment_key(&settings, &short_edl).expect("short segment key");
    let gif_key = Plan::segment_key(&settings, &gif_edl).expect("gif segment key");
    let plan = Plan {
        schema: Some("studio.render-plan/1".to_owned()),
        settings: settings.clone(),
        sources: vec![
            SourceRef {
                name: "inputs/short.mp4".to_owned(),
                document_id: None,
                sha256: None,
            },
            SourceRef {
                name: "inputs/still.gif".to_owned(),
                document_id: None,
                sha256: None,
            },
        ],
        segments: vec![
            Segment {
                index: 0,
                start_ticks: 0,
                end_ticks: one_second,
                key: short_key,
                cached_input: None,
                transition_in: None,
                edl: short_edl,
            },
            Segment {
                index: 1,
                start_ticks: one_second,
                end_ticks: 2 * one_second,
                key: gif_key,
                cached_input: None,
                transition_in: None,
                edl: gif_edl,
            },
        ],
    };
    let plan_bytes = serde_json::to_vec(&plan).expect("the plan serialises");
    let plan_sha = {
        use sha2::{Digest, Sha256};
        let digest = Sha256::digest(&plan_bytes);
        digest
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    };
    std::fs::write(inputs.join("plan"), &plan_bytes).expect("write the plan input");

    let params = json!({
        "plan": {"document_id": "00000000-0000-4000-8000-000000000305", "sha256": plan_sha},
        "settings": {"name": "robust.mp4"},
        "quality": "final",
    });
    let result = timeline::render_timeline(&params, &config)
        .await
        .expect("the silent/GIF/short-clip film renders");
    assert_eq!(result["status"], json!("completed"), "{result}");
    assert_eq!(result["quality"], json!("final"), "{result}");
    assert!(
        (result["duration_seconds"].as_f64().expect("duration") - 2.0).abs() < 0.01,
        "the two 1 s chapters last 2 s: {result}"
    );
    // Silent master: success with a clear silent status, never an infinite loudness gain.
    assert_eq!(
        result["loudness"]["silent"],
        json!(true),
        "the silent film reports a silent master: {result}"
    );
    assert!(
        result["loudness"]["integrated_lufs"].is_null()
            && result["loudness"]["true_peak_db"].is_null(),
        "a silent master has no finite loudness number to invent: {result}"
    );

    let output = config.out_dir.join("robust.mp4");
    assert!(output.is_file(), "the film lands in out_dir");
    let measured = timeline::audio::measure(&output)
        .await
        .expect("the silent master measures");
    assert!(
        measured.is_silent(),
        "the delivered audio track is digital silence: {measured:?}"
    );

    let probed = probe(&output).await;
    let streams = probed["streams"].as_array().expect("ffprobe streams");
    let video = streams
        .iter()
        .find(|stream| stream["codec_type"] == json!("video"))
        .unwrap_or_else(|| panic!("a video stream: {probed}"));
    assert_eq!(video["codec_name"], json!("h264"), "{probed}");
    assert_eq!(video["profile"], json!("High"), "{probed}");
    assert_eq!(video["pix_fmt"], json!("yuv420p"), "{probed}");
    assert_eq!(
        (video["width"].as_u64(), video["height"].as_u64()),
        (Some(1920), Some(1080)),
        "{probed}"
    );
    assert_eq!(
        video["avg_frame_rate"],
        json!("30/1"),
        "the film is 30 fps: {probed}"
    );
    let audio = streams
        .iter()
        .find(|stream| stream["codec_type"] == json!("audio"))
        .unwrap_or_else(|| panic!("silent audio stream still exists: {probed}"));
    assert_eq!(audio["codec_name"], json!("aac"), "{probed}");
    assert_eq!(audio["sample_rate"], json!("48000"), "{probed}");
    assert_eq!(audio["channels"], json!(2), "{probed}");
    assert!(
        !streams
            .iter()
            .any(|stream| stream["codec_type"] == json!("subtitle")),
        "burn-in captions leave no separate subtitle stream: {probed}"
    );

    let duration: f64 = probed["format"]["duration"]
        .as_str()
        .expect("the container duration")
        .parse()
        .expect("a numeric duration");
    assert!(
        (duration - 2.0).abs() <= 1.0 / 30.0 + 1e-6,
        "the film lasts {duration} s, expected the declared 2.0 s ±1 frame: {probed}"
    );

    // Both segments extend to their declared end: the short clip holds its last frame at 0.8 s
    // (its source ended at 0.5 s) and the GIF still is still present at 1.5 s (its own file is
    // 0.04 s). A collapsed short clip or GIF would leave no frame there.
    assert!(
        frame_decodes(&output, 0.8).await,
        "the 0.5 s clip declared as 1 s still has a frame at 0.8 s"
    );
    assert!(
        frame_decodes(&output, 1.5).await,
        "the 0.04 s GIF still declared as 1 s still has a frame at 1.5 s"
    );

    let _ = std::fs::remove_dir_all(config.work_dir.parent().unwrap_or(&config.work_dir));
}

/// #3587 — a clip window shorter than its narration-driven segment must fill the segment and the
/// master must keep the declared plan duration, so a multi-chapter film probes at 30 fps.
// @verify=TLPAD.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn short_clip_windows_pad_to_segment_duration_and_exact_plan_duration() {
    if !(process::available("ffmpeg") && process::available("ffprobe")) {
        eprintln!("ffmpeg/ffprobe not installed; skipping the short-window film case");
        return;
    }
    let config = scratch("short-window");
    let inputs = config.work_dir.join("inputs");
    make_clip(&inputs.join("short.mp4"), "0x1e6fd9", 0.5).await;

    let one_second = TICKS_PER_SECOND;
    let half_second = TICKS_PER_SECOND / 2;
    let settings = Settings {
        width: 1920,
        height: 1080,
        fps: 30,
        sample_rate: 48_000,
        name: Some("short-window.mp4".to_owned()),
        caption_mode: CaptionMode::Cue,
        master_lufs: -14.0,
        true_peak_db: -1.0,
    };
    let edl = || Edl {
        tracks: vec![Track {
            kind: TrackKind::Video,
            muted: false,
            hidden: false,
            clips: vec![clip("inputs/short.mp4", half_second)],
        }],
        captions: vec![],
    };
    let first = edl();
    let second = edl();
    let first_key = Plan::segment_key(&settings, &first).expect("first key");
    let second_key = Plan::segment_key(&settings, &second).expect("second key");
    let plan = Plan {
        schema: Some("studio.render-plan/1".to_owned()),
        settings: settings.clone(),
        sources: vec![SourceRef {
            name: "inputs/short.mp4".to_owned(),
            document_id: None,
            sha256: None,
        }],
        segments: vec![
            Segment {
                index: 0,
                start_ticks: 0,
                end_ticks: one_second,
                key: first_key,
                cached_input: None,
                transition_in: None,
                edl: first,
            },
            Segment {
                index: 1,
                start_ticks: one_second,
                end_ticks: 2 * one_second,
                key: second_key,
                cached_input: None,
                transition_in: None,
                edl: second,
            },
        ],
    };
    let plan_bytes = serde_json::to_vec(&plan).expect("plan serialises");
    let plan_sha = {
        use sha2::{Digest, Sha256};
        let digest = Sha256::digest(&plan_bytes);
        digest
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    };
    std::fs::write(inputs.join("plan"), &plan_bytes).expect("write plan input");
    let params = json!({
        "plan": {"document_id": "00000000-0000-4000-8000-000000000358", "sha256": plan_sha},
        "settings": {"name": "short-window.mp4"},
        "quality": "final",
    });
    timeline::render_timeline(&params, &config)
        .await
        .expect("the short-window film renders");

    let output = config.out_dir.join("short-window.mp4");
    let probed = probe(&output).await;
    let streams = probed["streams"].as_array().expect("ffprobe streams");
    let video = streams
        .iter()
        .find(|stream| stream["codec_type"] == json!("video"))
        .unwrap_or_else(|| panic!("a video stream: {probed}"));
    let rate = video["avg_frame_rate"]
        .as_str()
        .unwrap_or_default()
        .split('/')
        .filter_map(|part| part.parse::<f64>().ok())
        .collect::<Vec<_>>();
    let fps = if rate.len() == 2 && rate[1] > 0.0 {
        rate[0] / rate[1]
    } else {
        0.0
    };
    assert!(
        (fps - 30.0).abs() <= 0.01,
        "the film is constant 30 fps, found {fps}: {probed}"
    );
    let duration: f64 = probed["format"]["duration"]
        .as_str()
        .expect("the container duration")
        .parse()
        .expect("a numeric duration");
    assert!(
        (duration - 2.0).abs() <= 1.0 / 30.0 + 1e-6,
        "the film lasts {duration} s, expected the declared 2.0 s ±1 frame: {probed}"
    );
    assert!(
        frame_decodes(&output, 0.9).await,
        "the short clip window holds its last frame through the first segment"
    );
    assert!(
        frame_decodes(&output, 1.9).await,
        "the short clip window holds its last frame through the second segment"
    );
    let _ = std::fs::remove_dir_all(config.work_dir.parent().unwrap_or(&config.work_dir));
}

/// Video presentation timestamps in seconds, sorted.
async fn video_packet_pts(path: &Path) -> Vec<f64> {
    let args = strings(&[
        "-v",
        "error",
        "-select_streams",
        "v:0",
        "-show_entries",
        "packet=pts_time",
        "-of",
        "csv=p=0",
        &path.display().to_string(),
    ]);
    let finished = process::run("ffprobe", &args).await.expect("ffprobe runs");
    assert!(finished.ok(), "ffprobe: {}", finished.tail());
    let mut pts: Vec<f64> = String::from_utf8_lossy(&finished.stdout)
        .lines()
        .filter_map(|line| line.split(',').next())
        .filter_map(|value| value.trim().parse::<f64>().ok())
        .collect();
    pts.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    pts
}

/// #3659 — fractional segment ticks must not accumulate container-duration drift over a
/// multi-segment 30 fps film.
// @verify=render-frame-align.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fractional_segment_durations_keep_the_master_within_one_frame() {
    if !(process::available("ffmpeg") && process::available("ffprobe")) {
        eprintln!("ffmpeg/ffprobe not installed; skipping the fractional-segment case");
        return;
    }
    let config = scratch("fractional-segments");
    let inputs = config.work_dir.join("inputs");
    make_clip(&inputs.join("a.mp4"), "0x1e6fd9", 1.0).await;
    make_clip(&inputs.join("b.mp4"), "0xd94a1e", 1.0).await;
    make_clip(&inputs.join("c.mp4"), "0x2e7d32", 2.0).await;

    let settings = Settings {
        width: 1920,
        height: 1080,
        fps: 30,
        sample_rate: 48_000,
        name: Some("fractional.mp4".to_owned()),
        caption_mode: CaptionMode::Cue,
        master_lufs: -14.0,
        true_peak_db: -1.0,
    };
    let durations = [55_260_u64, 63_702_u64, 128_520_u64];
    let names = ["inputs/a.mp4", "inputs/b.mp4", "inputs/c.mp4"];
    let mut sources = Vec::new();
    let mut segments = Vec::new();
    let mut start = 0_u64;
    for (index, (duration, name)) in durations.iter().zip(names.iter()).enumerate() {
        sources.push(SourceRef {
            name: (*name).to_owned(),
            document_id: None,
            sha256: None,
        });
        let edl = Edl {
            tracks: vec![Track {
                kind: TrackKind::Video,
                muted: false,
                hidden: false,
                clips: vec![clip(*name, *duration)],
            }],
            captions: vec![],
        };
        let key = Plan::segment_key(&settings, &edl).expect("segment key");
        segments.push(Segment {
            index: index as u32,
            start_ticks: start,
            end_ticks: start + duration,
            key,
            cached_input: None,
            transition_in: None,
            edl,
        });
        start += duration;
    }
    let plan = Plan {
        schema: Some("studio.render-plan/1".to_owned()),
        settings: settings.clone(),
        sources,
        segments,
    };
    let plan_bytes = serde_json::to_vec(&plan).expect("plan serialises");
    let plan_sha = {
        use sha2::{Digest, Sha256};
        let digest = Sha256::digest(&plan_bytes);
        digest
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    };
    std::fs::write(inputs.join("plan"), &plan_bytes).expect("write plan input");
    let params = json!({
        "plan": {"document_id": "00000000-0000-4000-8000-0000000003659", "sha256": plan_sha},
        "settings": {"name": "fractional.mp4"},
        "quality": "final",
    });
    timeline::render_timeline(&params, &config)
        .await
        .expect("the fractional-segment film renders");

    let expected: f64 =
        durations.iter().map(|ticks| *ticks as f64).sum::<f64>() / TICKS_PER_SECOND as f64;
    let output = config.out_dir.join("fractional.mp4");
    let probed = probe(&output).await;
    let streams = probed["streams"].as_array().expect("ffprobe streams");
    let video = streams
        .iter()
        .find(|stream| stream["codec_type"] == json!("video"))
        .unwrap_or_else(|| panic!("a video stream: {probed}"));
    let rate = video["avg_frame_rate"]
        .as_str()
        .unwrap_or_default()
        .split('/')
        .filter_map(|part| part.parse::<f64>().ok())
        .collect::<Vec<_>>();
    let fps = if rate.len() == 2 && rate[1] > 0.0 {
        rate[0] / rate[1]
    } else {
        0.0
    };
    assert!(
        (fps - 30.0).abs() <= 0.01,
        "the film is constant 30 fps, found {fps}: {probed}"
    );
    let duration: f64 = probed["format"]["duration"]
        .as_str()
        .expect("the container duration")
        .parse()
        .expect("a numeric duration");
    assert!(
        (duration - expected).abs() <= 1.0 / 30.0 + 1e-6,
        "the film lasts {duration} s, expected {expected} s ±1 frame: {probed}"
    );
    if let Some(audio) = streams
        .iter()
        .find(|stream| stream["codec_type"] == json!("audio"))
        && let Some(audio_duration) = audio["duration"]
            .as_str()
            .and_then(|value| value.parse::<f64>().ok())
    {
        assert!(
            (audio_duration - expected).abs() <= 1.0 / 30.0 + 1e-6,
            "the audio lasts {audio_duration} s, expected {expected} s ±1 frame: {probed}"
        );
    }
    let frames = video_packet_pts(&output).await;
    let expected_frames = (expected * 30.0).round() as usize;
    assert!(
        frames.len().abs_diff(expected_frames) <= 1,
        "the film carries {} frames, expected about {expected_frames}: {probed}",
        frames.len()
    );
    let max_gap = frames
        .windows(2)
        .map(|pair| pair[1] - pair[0])
        .fold(0.0_f64, f64::max);
    assert!(
        max_gap <= 1.0 / 30.0 + 0.002,
        "a frame timestamp gap of {max_gap:.4} s exceeds one 30 fps frame: {frames:?}"
    );
    assert!(
        frame_decodes(&output, 2.6).await,
        "the final segment still decodes near the end of the film"
    );
    let _ = std::fs::remove_dir_all(config.work_dir.parent().unwrap_or(&config.work_dir));
}
