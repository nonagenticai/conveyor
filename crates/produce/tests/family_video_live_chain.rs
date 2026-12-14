//! Static contract for the live video-chain acceptance script (conveyor#2118, VID.P10.1).
//!
//! `scripts/ci/tests/video_chain_live.py` is the executable proof of VID.P10.1: it drives the
//! deployed actions surface through record → edit → publish and measures the export. It is
//! deployment-gated and exits 77 without the four `CONVEYOR_*` variables, so CI cannot run it
//! live; this test proves the script this PR ships is valid Python and carries every step the
//! scenario's `When` clause names plus the measured thresholds. The live run's result is the
//! scenario's Definition-of-done evidence on the issue and the pull request.

const SCRIPT_PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../scripts/ci/tests/video_chain_live.py"
);

/// conveyor#2118 VID.P10.1: the live chain script compiles and names every step and threshold.
#[test]
// @verify=VID.P10.1 conveyor#2118: the live chain script is valid Python and names every studio step and measured threshold the scenario requires.
fn the_live_chain_script_names_every_step_and_measured_threshold() {
    let script = std::fs::read_to_string(SCRIPT_PATH)
        .expect("scripts/ci/tests/video_chain_live.py is part of the tree");
    let syntax = std::process::Command::new("python3")
        .args([
            "-I",
            "-c",
            "import ast, pathlib, sys; ast.parse(pathlib.Path(sys.argv[1]).read_text(encoding='utf-8'))",
            SCRIPT_PATH,
        ])
        .status()
        .expect("python3 is available to the test runner");
    assert!(
        syntax.success(),
        "the live chain script must be valid Python (`python3 -I -c ast.parse`)"
    );
    for marker in [
        "media.record_browser",
        "media.render_html",
        "studio.project_create",
        "studio.media_import",
        "studio.media_generate",
        "studio.timeline_apply",
        "studio.caption_transcribe",
        "studio.caption_update",
        "studio.render_start",
        "studio.render_status",
        "studio.render_finalize",
        "sys.exit(77)",
    ] {
        assert!(
            script.contains(marker),
            "the live chain script must name `{marker}`"
        );
    }
    for threshold in [
        "\"duration\"",
        "\"streams\"",
        "\"blank_frames\"",
        "\"scene_means\"",
        "\"scene_changes\"",
        "\"loudness\"",
        "\"true_peak\"",
        "\"caption_cues\"",
        "\"caption_phrase_level\"",
        "\"size\"",
    ] {
        assert!(
            script.contains(threshold),
            "the live chain script must assert `{threshold}`"
        );
    }
}
