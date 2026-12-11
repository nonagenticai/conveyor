//! The request-level music bed, proven through the crate's public API.
//!
//! @verify=music-library-5 — a compile carrying an attached bed loops it under the film and
//!   sidechain-ducks it beneath the narration: the measured 220 Hz band level under the
//!   speaking half is below the resting half.
//! @verify=music-library-6 — a run without a bed compiles unchanged: a request with no `music`
//!   key and the same request with the captured no-op `music: null` produce byte-identical
//!   streams (compared by stream packet hash, so the container's creation timestamp cannot
//!   decide the answer).
//!
//! The parse, defaults, range and refusal assertions live beside the code in
//! `src/ffmpeg/music.rs::tests`; this file is the executed end-to-end binding. It builds real
//! colour clips, compiles the film with the executor's own `compile`, and reads the output
//! back with ffmpeg.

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
        "conveyor-media-music-{tag}-{}-{nanos}",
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

/// A one-second 320x180 colour clip with no audio track; the compile path substitutes silence,
/// which is the quiet half the bed must stay at full level over.
async fn silent_clip(directory: &Path, name: &str) {
    run(strings(&[
        "-y",
        "-hide_banner",
        "-loglevel",
        "error",
        "-f",
        "lavfi",
        "-i",
        "color=c=red:s=320x180:d=1:r=30",
        "-c:v",
        "libx264",
        "-pix_fmt",
        "yuv420p",
        &directory.join(name).display().to_string(),
    ]))
    .await;
}

/// A one-second colour clip carrying a 1 kHz tone at -12 dBFS: ordinary narration, well over
/// the captured 0.03 key threshold, so the duck must open on it.
async fn narrated_clip(directory: &Path, name: &str) {
    run(strings(&[
        "-y",
        "-hide_banner",
        "-loglevel",
        "error",
        "-f",
        "lavfi",
        "-i",
        "color=c=green:s=320x180:d=1:r=30",
        "-f",
        "lavfi",
        "-i",
        "sine=frequency=1000:duration=1:sample_rate=48000",
        "-af",
        "volume=6dB",
        "-c:v",
        "libx264",
        "-pix_fmt",
        "yuv420p",
        "-c:a",
        "aac",
        "-b:a",
        "128k",
        "-ar",
        "48000",
        "-ac",
        "2",
        "-shortest",
        &directory.join(name).display().to_string(),
    ]))
    .await;
}

/// A two-second 220 Hz bed at -6 dBFS peak: far enough above the film's silence to measure a
/// duck of many dB, and far from the 1 kHz key so a narrow band pass isolates it.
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

/// The mean level of the 220 Hz band in `[start, end)`. The window is trimmed INSIDE the graph:
/// an output `-ss`/`-t` trims after `volumedetect`, so the whole decoded stream dilutes the
/// ducked window (measured: a true 10.9 dB duck read as 2.1 dB). Two cascaded 60 Hz-wide band
/// passes keep the 1 kHz narration out of the measurement; one pass leaks enough of it to swamp
/// the ducked bed.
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

/// Every stream's packet hash, copied out of the container: two outputs with identical streams
/// answer identically regardless of the MP4 muxer's creation timestamp.
async fn stream_hashes(path: &Path) -> String {
    let finished = process::run(
        "ffmpeg",
        &strings(&[
            "-hide_banner",
            "-loglevel",
            "error",
            "-i",
            &path.display().to_string(),
            "-map",
            "0",
            "-c",
            "copy",
            "-f",
            "streamhash",
            "-",
        ]),
    )
    .await
    .expect("ffmpeg runs");
    assert!(finished.ok(), "hashing {path:?}: {}", finished.tail());
    String::from_utf8_lossy(&finished.stdout).into_owned()
}

// @verify=music-library-5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn bed_ducks_under_narration() {
    if !process::available("ffmpeg") {
        eprintln!("ffmpeg not installed; skipping the end-to-end case");
        return;
    }
    let config = scratch("duck");
    silent_clip(&config.work_dir, "a.mp4").await;
    narrated_clip(&config.work_dir, "b.mp4").await;
    music_bed(&config.work_dir, "bed.wav").await;

    let params = json!({
        "name": "music.mp4",
        "shots": [
            {"id": "s1", "seconds": 1, "video_url": "a.mp4"},
            {"id": "s2", "seconds": 1, "video_url": "b.mp4"}
        ],
        "music": {"url": "bed.wav"}
    });
    let result = compile(&params, &config)
        .await
        .expect("a request with a music bed compiles");
    assert_eq!(result["status"], json!("completed"));
    assert_eq!(result["duration_seconds"], json!(2.0));

    let output = config.out_dir.join("music.mp4");
    assert!(output.is_file(), "the mixed film lands in out_dir");

    // Shot 1 is silent narration, so the bed sits at its resting level there; shot 2 carries the
    // 1 kHz tone, which must have pulled the bed down by the default -12 dB duck.
    let resting = band_mean_volume(&output, 0.2, 0.8).await;
    let ducked = band_mean_volume(&output, 1.2, 1.8).await;
    eprintln!("music bed: resting {resting:.1} dB, ducked {ducked:.1} dB");
    assert!(
        resting - ducked >= 4.0,
        "the bed must duck at least 4 dB under narration: resting {resting:.1} dB, \
         ducked {ducked:.1} dB"
    );
}

// @verify=music-library-6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn absent_bed_leaves_request_unchanged() {
    if !process::available("ffmpeg") {
        eprintln!("ffmpeg not installed; skipping the end-to-end case");
        return;
    }
    let config = scratch("absent");
    silent_clip(&config.work_dir, "a.mp4").await;

    let without = json!({
        "name": "baseline.mp4",
        "shots": [{"id": "s1", "seconds": 1, "video_url": "a.mp4"}]
    });
    // The captured contract's `None`-equivalent: a request carrying `music: null` must compile
    // exactly as the bedless request does, not merely "also succeed".
    let null = json!({
        "name": "baseline-null.mp4",
        "shots": [{"id": "s1", "seconds": 1, "video_url": "a.mp4"}],
        "music": null
    });
    compile(&without, &config)
        .await
        .expect("the bedless request compiles");
    compile(&null, &config)
        .await
        .expect("music: null is the captured no-op");

    let baseline = config.out_dir.join("baseline.mp4");
    let no_op = config.out_dir.join("baseline-null.mp4");
    assert!(baseline.is_file() && no_op.is_file(), "both outputs land");
    assert_eq!(
        stream_hashes(&baseline).await,
        stream_hashes(&no_op).await,
        "a null bed must leave every output stream identical to the bedless baseline"
    );
}

// @verify=MED.P1.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn measured_knobs_track_the_narration() {
    if !(process::available("ffmpeg") && process::available("ffprobe")) {
        eprintln!("ffmpeg/ffprobe not installed; skipping the end-to-end case");
        return;
    }
    let config = scratch("measured");
    silent_clip(&config.work_dir, "a.mp4").await;
    narrated_clip(&config.work_dir, "b.mp4").await;
    music_bed(&config.work_dir, "bed.wav").await;

    // The bed's gain follows the measured narration: two offsets 12 LU apart must move the
    // resting bed by ~12 dB. A silent substitution of the absolute `gain_db` would leave both
    // renders identical.
    let with_offset = |name: &str, offset: f64| {
        json!({
            "name": name,
            "shots": [
                {"id": "s1", "seconds": 1, "video_url": "a.mp4"},
                {"id": "s2", "seconds": 1, "video_url": "b.mp4"}
            ],
            "music": {
                "url": "bed.wav",
                "fade_in_s": 0.0,
                "fade_out_s": 0.0,
                "music_offset_lu": offset
            }
        })
    };
    compile(&with_offset("offset-6.mp4", 6.0), &config)
        .await
        .expect("music_offset_lu=6 renders");
    compile(&with_offset("offset-18.mp4", 18.0), &config)
        .await
        .expect("music_offset_lu=18 renders");
    let near = band_mean_volume(&config.out_dir.join("offset-6.mp4"), 0.2, 0.8).await;
    let far = band_mean_volume(&config.out_dir.join("offset-18.mp4"), 0.2, 0.8).await;
    eprintln!("measured gain: offset 6 {near:.1} dB, offset 18 {far:.1} dB");
    assert!(
        (near - far - 12.0).abs() <= 2.0,
        "a 12 LU offset difference must move the bed ~12 dB, measured {:.1} dB",
        near - far
    );

    // The duck's open threshold follows the measured narration too: a relative threshold far
    // below the voice opens the duck, one at the voice barely does.
    let with_open = |name: &str, open: f64| {
        json!({
            "name": name,
            "shots": [
                {"id": "s1", "seconds": 1, "video_url": "a.mp4"},
                {"id": "s2", "seconds": 1, "video_url": "b.mp4"}
            ],
            "music": {
                "url": "bed.wav",
                "fade_in_s": 0.0,
                "fade_out_s": 0.0,
                "music_offset_lu": 6.0,
                "duck_open_lu_below_vo": open
            }
        })
    };
    compile(&with_open("open-0.mp4", 0.0), &config)
        .await
        .expect("duck_open_lu_below_vo=0 renders");
    compile(&with_open("open-40.mp4", 40.0), &config)
        .await
        .expect("duck_open_lu_below_vo=40 renders");
    let open_at_voice = band_mean_volume(&config.out_dir.join("open-0.mp4"), 1.2, 1.8).await;
    let open_deep = band_mean_volume(&config.out_dir.join("open-40.mp4"), 1.2, 1.8).await;
    eprintln!("duck threshold: at-voice {open_at_voice:.1} dB, deep-open {open_deep:.1} dB");
    assert!(
        open_at_voice - open_deep >= 4.0,
        "a threshold derived far below the measured voice must duck ~12 dB and one at the voice \
         must barely duck; measured {:.1} dB apart",
        open_at_voice - open_deep
    );
}
