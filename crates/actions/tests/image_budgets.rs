//! #571 — a budget that waits on a shared host must outlast that host.
//!
//! The mini fleet serves the estate's image, speech and transcription work, and it serves ONE job
//! at a time. So a caller's budget is not the work: it is the work plus whatever is queued ahead of
//! it. Measured 2026-11-22: a 50-step 512² render took **647 s** on the image host and the host
//! answered `200`, but the action's 600 s budget had already expired, so the engine abandoned a
//! render that had been performed and metered. The host's own ceiling is 900 s, which is why the
//! property below is `budget > ceiling` rather than a remembered number.
//!
//! The second test pins the budgets that deliberately do NOT move. Several of them are bounded by
//! another schema (the tool version's `1..=1500` and the agent row's `timeout_secs 1..=1500`) or by
//! S09 §5.5's read/write rule; raising those here would make an action's budget unreachable and
//! contradict the contract that caps the caller. A later "double everything" pass has to argue with
//! this test instead of silently crossing those caps. The image action's 1,500 s budget covers the
//! shared GPU lock wait, the idle-park wake and the engine ceiling, and both the direct path and
//! the toolkit broker now carry it.

use conveyor_actions::registry::registry;
use conveyor_actions::toolkits::manifest::TOOL_TIMEOUT_SECS_CAP;

/// The image host's own worst case, from the serving configuration (a 900 s request ceiling).
const IMAGE_HOST_CEILING_MS: u32 = 900_000;

fn budget(name: &str) -> u32 {
    registry()
        .get(name)
        .unwrap_or_else(|| panic!("{name} is not registered"))
        .timeout_ms
}

/// P1–P3: the three hosts the estate shares, and the judgement call that runs on one of them.
#[test]
fn every_shared_host_budget_outlasts_its_host() {
    assert_eq!(
        budget("media.generate_image"),
        1_500_000,
        "a render is the host's 900 s ceiling plus the 120 s GPU lock wait and the 300 s idle-park wake"
    );
    assert!(
        budget("media.generate_image") > IMAGE_HOST_CEILING_MS,
        "the render budget must exceed the host's own {}ms ceiling, or the engine gives up on a \
         render the host will still complete",
        IMAGE_HOST_CEILING_MS
    );
    assert_eq!(
        budget("produce.speech"),
        1_200_000,
        "narration shares the render's host and its queue"
    );
    assert_eq!(
        budget("media.transcribe"),
        600_000,
        "transcription shares the same queue"
    );
    assert_eq!(
        budget("laya.judge"),
        3_000,
        "SPEC_V2 §10.2: the conveyor→laya seam's hard budget is 3 s"
    );
}

/// P4: the budgets a schema or S09 §5.5 bounds stay where their bound puts them.
///
/// @verify=imagegen-default-step-admissible
/// @verify=imagegen-default-step-live
/// @verify=imagegen-broker-timeout-1500
/// @verify=timeout-tools-call-margin
///
/// The `imagegen-default-step-live` receipt is deployment-gated: the tag binds the admissibility
/// predicate a default-step call depends on (both budgets outlast the host), while the recorded
/// live call is carried as NOT-RUN in #2312's Definition of done with its deployment prerequisite.
#[test]
fn a_budget_never_exceeds_the_cap_its_own_callers_enforce() {
    // The tool version's own timeout is 1..=1,500 s (migrations/0269), and the broker carries the
    // same bound: a 50-step image_gen render (measured 647 s, host ceiling 900 s) is reachable on
    // the toolkit path with the same 1,500 s budget as the direct action path.
    // tools.call/resume sit 60 s above the 1,500 s nested action budget (#3563).
    assert_eq!(budget("tools.call"), 1_560_000);
    assert_eq!(budget("tools.resume"), 1_560_000);
    assert_eq!(TOOL_TIMEOUT_SECS_CAP, 1_500);
    // S10 §5.5's accepted bound: the copilot's model call is 60 s.
    assert_eq!(budget("completions.create"), 60_000);
    // The agent row's `timeout_secs` cap is now 1500 (#3563); the workflow loop's
    // `inference.chat` keeps its own 1200 s budget, so its caller's timeout remains reachable.
    assert_eq!(budget("inference.chat"), 1_200_000);
    // S09 §5.5: an external read is 5 s, a dispatch is 30 s.
    assert_eq!(budget("retrieval.query"), 5_000);
    assert_eq!(budget("coding_jobs.get"), 5_000);
    assert_eq!(budget("coding_jobs.create"), 30_000);
}

/// The studio, storyboard and video actions that can wait on the image host carry its full
/// worst-case budget: 1,500 s = 120 s lock wait + 300 s park wake + 900 s engine, with margin.
///
/// @verify=timeout-media-actions-1500
#[test]
fn media_actions_survive_the_image_host_worst_case() {
    for action in [
        "studio.media_generate",
        "studio.clip_regenerate",
        "studio.clip_renarrate",
        "storyboards.panel_image",
        "media.generate_video",
    ] {
        assert_eq!(
            budget(action),
            1_500_000,
            "{action}: the action budget must cover the 1,320 s image-host worst case"
        );
    }
}

/// OCR and vision callers wait longer than the hosts they call: the OCR host's 900 s ceiling
/// and the GPU text host's 420 s worst case, each plus margin.
///
/// @verify=timeout-ocr-vision-callers
#[test]
fn ocr_and_vision_callers_outlast_their_hosts() {
    assert!(
        budget("analyse.ocr") >= 1_080_000,
        "analyse.ocr waits past the 900 s OCR host (+60 s margin)"
    );
    assert!(
        budget("analyse.vision") >= 540_000,
        "analyse.vision waits past the 420 s text host (+60 s margin)"
    );
}
