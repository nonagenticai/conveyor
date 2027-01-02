//! `media.run_gherkin` — a Gherkin feature executed natively against one page.
//!
//! ADR 0007 §1 absorbs `frontend_test_runner_service` as **one native kind**: the feature document
//! is the request, the image's own Chromium is the runner, and no Node, Playwright or package
//! download is involved. The captured reference executed an arbitrary Playwright ZIP; its drop
//! table (`contract/frontend_test_runner_service/README.md`) replaces `package_url`/`bdd_job_id`
//! with the feature text and drops the suite/recording knobs.
//!
//! ## One session, driven over CDP
//!
//! A scenario launches its own headless Chromium (`--remote-debugging-port=0`, a fresh profile),
//! attaches one page target and runs **every step of that scenario over that session**: the page
//! is opened once, interactions are real browser input, and an assertion reads the live DOM after
//! the steps before it. The client is [`super::cdp::Session`] — no Node, no Playwright, no package
//! download.
//!
//! A step whose text is outside the table below is **refused by name** with [`code::STEP`]
//! (`step_not_supported`), naming the step, rather than imitated or quietly skipped. A test that
//! passes because its click never ran is worse than one that refuses. A selector that matches no
//! element fails its step with a typed error naming the step — never a silent no-op.
//! `Background:` steps run before every scenario on one shared browser context, and every Gherkin
//! construct outside `Feature:`/`Background:`/`Scenario:`/steps is a malformed feature (`Invalid`,
//! with the line number).
//!
//! Text assertions are **substring matches on the dumped DOM** (`Runtime.evaluate`
//! `document.documentElement.outerHTML`), not a rendered-text extraction: text split across
//! elements is not seen, and a word that also appears in the page's own `<script>` source is found
//! whether or not it is rendered. Selectors are one form only: `#id`, `.class`, `tag`,
//! `[attr=value]`, `role=<role>[name="<text>"]`, `text="<text>"`, `label="<text>"`, `testid=<id>`.
//! Accessible locators resolve against the live page through the shared `steps.rs` locator engine;
//! an ambiguous match is refused with [`code::SELECTOR_AMBIGUOUS`], and a compound selector
//! (`div > p`, `article:has(h1)`, `h1, h2`, `:nth-child(...)`) with [`code::SELECTOR`].
//!
//! ## Steps
//!
//! | step | meaning |
//! |---|---|
//! | `I open <url>` / `I visit <url>` | load the page under test |
//! | `I click "<selector>"` | click the element |
//! | `I type "<text>" into "<selector>"` | type into the focused element (appends) |
//! | `I scroll down <pixels>` / `I scroll up <pixels>` | one wheel event on the page |
//! | `I hover "<selector>"` | move the pointer to the element's centre |
//! | `I upload "<path>" into "<selector>"` | set a file input's files |
//! | `I select "<value>" from "<selector>"` | select an option by value or label |
//! | `I set the viewport to <width> x <height>` | override the viewport |
//! | `I wait for "<selector>" [within <ms> ms]` | wait for a matching element |
//! | `I wait for text "<text>" [within <ms> ms]` | wait for the page text |
//! | `I mark "<key>"` | record a mark in the scenario report |
//! | `I expect to see "<text>"` / `the page contains "<text>"` | the DOM contains the text |
//! | `I expect not to see "<text>"` | the DOM does not contain the text |
//! | `I expect the title to be "<title>"` / `the title is "<title>"` | exact `<title>` |
//! | `I expect the page to have a "<selector>" element` | an element matches the selector |
//! | `I expect no "<selector>" element` | no element matches the selector |
//!
//! Step keywords (`Given|When|Then|And|*`) and step text are matched case-insensitively; quoted
//! arguments keep their case. Tags (`@smoke`) and `#` comments are ignored.
//!
//! ## Request and result
//!
//! | field | meaning |
//! |---|---|
//! | `feature` | the Gherkin document |
//! | `scenario` | run only the scenario with this name; absent runs every scenario |
//! | `target_url` | the page under test: `file://`, or `http(s)://` with `allow_network: true` |
//! | `timeout_per_test_ms` | 1000–600000, default 30000; the per-test ceiling, raised to the scenario's own step bounds when those add up to more |
//! | `retries` | 0–10, default 0; re-runs a failed scenario |
//! | `screenshot_on_failure` | write `<scenario>.png` into `out_dir` when a scenario (still) fails |
//! | `trace_on_failure` | write `<scenario>.json` — the step list and page URL — when a scenario (still) fails |
//! | `allow_network` | the deployment's permission to reach `http(s)` URLs |
//! | `video` | record the run's frames to `<out_dir>/video.mp4` (H.264, yuv420p, faststart) |
//! | `marks` | add a top-level `marks` array aggregating every scenario's marks against the video timeline |
//!
//! A scenario runs its steps in order on one session; the first step that needs the page loads
//! `target_url`, and a navigation step replaces it. Assertions read **one dump per batch**: the
//! first assertion after a step that changed the page takes the dump, and that batch's assertions
//! share it. A navigation step is itself such a boundary, so its verdict is whether the page
//! loaded.
//!
//! The screenshot and trace names are slugified, so a scenario name can never escape `out_dir`.
//!
//! `target_url` and every navigation URL may be `file://` unconditionally; an `http(s)` URL needs
//! `allow_network: true`, otherwise [`code::EGRESS_DENIED`] — the `media.record_browser`
//! convention. A media pod has no egress unless the deployment granted it for this kind.
//!
//! The result document is `{feature, target_url, scenarios, passed, failed, exit_status}`, where
//! `feature` is the `Feature:` name, `exit_status` is 0 when every scenario passed and 1 otherwise,
//! and each scenario is `{name, status, steps, duration_ms, trace?, marks?}` with each step
//! `{text, status, detail}` (`status` is `"passed"` or `"failed"`). `trace` is the trace file's
//! name and is present only when a failed scenario wrote one; `marks` is present when the
//! scenario emitted marks. When `video` is true the report also carries `video: "video.mp4"` and
//! `<out_dir>/video.mp4` holds the encoded run; when `marks` is true the report carries a
//! top-level `marks` array of `{scenario, key, at_seconds}` against the feature video timeline.
//!
//! A login `otp` block with a sealed Base32 `totp_secret` is answered by generating the RFC 6238
//! code at submit time; an `otp` block without one needs a human answer and is still refused with
//! [`code::LOGIN_OTP`].

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};

use serde_json::{Map, Value, json};
use tokio::process::{Child, Command};

use crate::browser::cdp::Session;
use crate::browser::poll;
use crate::browser::steps;
use crate::common::{CapabilityError, Config, process};

/// The kind slug this module implements.
pub const KIND: &str = "media.run_gherkin";

/// The stable refusal codes. Each names one capability this port does not serve, so a caller can
/// branch on the code instead of reading a sentence.
pub mod code {
    pub const STEP: &str = "step_not_supported";
    /// Kept for compatibility; `Background:` is now executed before each scenario.
    pub const BACKGROUND: &str = "background_not_supported";
    pub const SELECTOR: &str = "selector_not_supported";
    /// An accessible locator matched more than one element, or its grammar is ambiguous.
    pub const SELECTOR_AMBIGUOUS: &str = "selector_ambiguous";
    pub const EGRESS_DENIED: &str = "egress_denied";
    pub const BROWSER: &str = "browser_not_available";
    /// The selected scenario failed: a permanent verdict, never retried.
    pub const SCENARIO_FAILED: &str = "scenario_failed";
    /// The request named a scenario the feature does not contain.
    pub const SCENARIO_UNKNOWN: &str = "scenario_unknown";
    /// The sealed session document is missing or unreadable.
    pub const SESSION_UNREADABLE: &str = "session_unreadable";
    /// The sealed session document is not a valid storageState payload.
    pub const SESSION_MALFORMED: &str = "session_malformed";
    /// The browser accepted the session but could not apply it.
    pub const SESSION_UNAPPLIED: &str = "session_unapplied";
    /// The sealed login document is missing or unreadable.
    pub const LOGIN_UNREADABLE: &str = "login_unreadable";
    /// The sealed login document is not a valid login payload.
    pub const LOGIN_MALFORMED: &str = "login_malformed";
    /// The login flow could not complete.
    pub const LOGIN_FAILED: &str = "login_failed";
    /// A login that declares an interactive (human-answered) OTP challenge is refused: this
    /// runner has no human-answer gate. A TOTP login carrying `otp.totp_secret` is served.
    pub const LOGIN_OTP: &str = "login_otp_not_supported";
}

/// The browser binary. The image installs Chromium at `/usr/bin/chromium`; a developer box points
/// this at whatever Chrome it has, and may fall through to a stock installation.
const CHROME_ENV: &str = "CHROME_BIN";
const CHROME_DEFAULT: &str = "/usr/bin/chromium";
const CHROME_DEVELOPER: &str = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";

/// The captured default and range of `timeout_per_test_ms`.
const DEFAULT_TIMEOUT_MS: u64 = 30_000;
const TIMEOUT_MIN_MS: u64 = 1_000;
const TIMEOUT_MAX_MS: u64 = 600_000;
/// The captured range of `retries`.
const RETRIES_MAX: u64 = 10;

/// The failure screenshot's viewport. The request carries no viewport for this kind, so the
/// screenshot takes the renderer's default.
const SCREENSHOT_WIDTH: u32 = 1280;
const SCREENSHOT_HEIGHT: u32 = 720;

/// The fixed cadence of a recorded feature video: captured stills are expanded into consecutive
/// frames by their timestamps.
const VIDEO_FPS: u32 = 10;
/// The H.264 quality factor for the recorded feature video.
const VIDEO_CRF: u32 = 23;

/// Execute one Gherkin run.
pub async fn run(params: &Value, config: &Config) -> Result<Value, CapabilityError> {
    let options = Options::parse(params)?;
    let mut feature = parse(&options.feature)?;
    // A named scenario is the run: filter before any URL check, so an unrelated scenario's
    // navigation cannot refuse a request that named a different one. A name the feature does not
    // contain is refused by name — never a zero-scenario "pass".
    if let Some(name) = options.scenario.as_deref() {
        feature.scenarios.retain(|scenario| scenario.name == name);
        if feature.scenarios.is_empty() {
            return Err(CapabilityError::refused(
                code::SCENARIO_UNKNOWN,
                format!("scenario {name:?} is not in the feature"),
            ));
        }
    }

    // Refuse an un-granted remote URL before any browser process starts: a DNS error at Chromium
    // would read like a transient fault, not like the policy it is.
    check_url(
        "target_url",
        &options.target_url,
        options.allow_network,
        None,
    )?;
    for step in feature.background.iter().chain(
        feature
            .scenarios
            .iter()
            .flat_map(|scenario| scenario.steps.iter()),
    ) {
        match &step.action {
            Action::Open(url) => check_url(
                "navigation step",
                url,
                options.allow_network,
                Some(step.line),
            )?,
            Action::PollHttp { url, .. } => {
                check_url("poll step", url, options.allow_network, Some(step.line))?
            }
            _ => {}
        }
    }

    // The sealed session and login documents are read once, before any browser opens, and their
    // files are deleted on read. Their payloads never enter an error, a log line or the report.
    let session = match options.session.as_deref() {
        Some(name) => Some(StorageState::load(&config.work_dir, name)?),
        None => None,
    };
    let login = match options.login.as_deref() {
        Some(name) => Some(LoginDoc::load(&config.work_dir, name)?),
        None => None,
    };
    if let Some(session) = &session
        && !options.allow_network
        && !session.origins.is_empty()
    {
        return Err(CapabilityError::refused(
            code::EGRESS_DENIED,
            "a session origin (localStorage) needs network egress to load its origin; pass \
             allow_network: true only when the deployment grants this kind egress",
        ));
    }
    if let Some(login) = &login {
        check_url("login url", &login.url, options.allow_network, None)?;
    }

    // A video was asked for, so the encoder must be present before any browser work starts; a
    // run without `video` never requires ffmpeg.
    if options.video && !process::available("ffmpeg") {
        return Err(CapabilityError::ToolMissing {
            tool: "ffmpeg".to_string(),
            source: std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "video output was requested but ffmpeg is not installed",
            ),
        });
    }
    let mut video = if options.video {
        Some(VideoRecorder::new(&config.work_dir)?)
    } else {
        None
    };

    let browser = Browser::new(config, options.timeout_ms, options.viewport)?;
    std::fs::create_dir_all(&config.out_dir).map_err(|error| {
        CapabilityError::Failed(format!("cannot create {:?}: {error}", config.out_dir))
    })?;

    // One browser context (one profile, one CDP session) is shared by every scenario in the
    // feature; the session and login are applied to it once, before the first scenario runs.
    let mut shared = Shared::new(session, login);
    if shared.needs_prepare() {
        shared.prepare(&browser).await?;
    }

    let mut scenarios = Vec::with_capacity(feature.scenarios.len());
    let run_started = Instant::now();
    for scenario in &feature.scenarios {
        let mut result = run_with_retries(
            scenario,
            &feature.background,
            &options.target_url,
            &browser,
            &mut shared,
            options.retries,
            options.allow_network,
            &config.out_dir,
            &mut video,
            run_started,
        )
        .await;
        if result.status == Status::Failed && options.screenshot_on_failure {
            let output = config.out_dir.join(format!("{}.png", slug(&scenario.name)));
            if let Err(error) = browser.screenshot(&result.last_url, &output).await {
                // The verdict is already "failed"; a screenshot that cannot be written must not
                // mask it, but it must not vanish silently either.
                tracing::warn!(
                    scenario = %scenario.name,
                    path = %output.display(),
                    "screenshot_on_failure could not write the screenshot: {error}"
                );
            }
        }
        if result.status == Status::Failed && options.trace_on_failure {
            let name = format!("{}.json", slug(&scenario.name));
            let output = config.out_dir.join(&name);
            match write_trace(&output, &result) {
                Ok(()) => result.trace = Some(name),
                // Same rule as the screenshot: the verdict stands, and the missing trace is
                // reported rather than swallowed.
                Err(error) => tracing::warn!(
                    scenario = %scenario.name,
                    path = %output.display(),
                    "trace_on_failure could not write the trace: {error}"
                ),
            }
        }
        scenarios.push(result);
    }

    let video_name = if let Some(recorder) = video.as_ref() {
        encode_video(recorder, options.viewport, &config.out_dir).await?;
        Some("video.mp4".to_string())
    } else {
        None
    };
    let feature_marks = options.marks.then(|| {
        scenarios
            .iter()
            .flat_map(|scenario| {
                scenario.marks.iter().map(|mark| FeatureMark {
                    scenario: scenario.name.clone(),
                    key: mark.key.clone(),
                    at_seconds: round_seconds(scenario.run_offset_seconds + mark.at_seconds),
                })
            })
            .collect::<Vec<_>>()
    });
    let failed_names: Vec<String> = scenarios
        .iter()
        .filter(|scenario| scenario.status == Status::Failed)
        .map(|scenario| scenario.name.clone())
        .collect();
    let failed = failed_names.len();
    let report = report(
        &feature.name,
        &options.target_url,
        scenarios,
        video_name.as_deref(),
        feature_marks,
    );

    // The report is the job's durable product; write it before the verdict so even a failed run
    // leaves the per-scenario detail on disk. The runner uploads it on failure too, so the
    // artefact is not the verdict by itself — the attempt's status is (a succeeded attempt
    // carrying this report is what means every selected scenario passed).
    let path = config.out_dir.join("report.json");
    let bytes = serde_json::to_vec_pretty(&report)
        .map_err(|error| CapabilityError::Failed(format!("cannot encode {path:?}: {error}")))?;
    std::fs::write(&path, bytes)
        .map_err(|error| CapabilityError::Failed(format!("cannot write {path:?}: {error}")))?;

    // A failed scenario is a permanent verdict, not a transient fault: `Refused` is never
    // retried, so the job ends failed. The runner still uploads this report on the failure path
    // (every declared output that exists), so the attempt says what failed — while the
    // attempt's status, not the report, remains the verdict.
    if failed > 0 {
        return Err(CapabilityError::refused(
            code::SCENARIO_FAILED,
            format!("{failed} scenario(s) failed: {}", failed_names.join(", ")),
        ));
    }
    Ok(report)
}

/// The run's per-scenario report. Pure so the shape is testable without a browser.
fn report(
    feature: &str,
    target_url: &str,
    scenarios: Vec<ScenarioResult>,
    video: Option<&str>,
    marks: Option<Vec<FeatureMark>>,
) -> Value {
    let passed = scenarios
        .iter()
        .filter(|scenario| scenario.status == Status::Passed)
        .count();
    let failed = scenarios.len() - passed;
    let mut document = json!({
        "feature": feature,
        "target_url": target_url,
        "scenarios": scenarios,
        "passed": passed,
        "failed": failed,
        "exit_status": if failed == 0 { 0 } else { 1 },
    });
    if let Some(video) = video {
        document["video"] = json!(video);
    }
    if let Some(marks) = marks {
        document["marks"] = json!(marks);
    }
    document
}

// ── the request ─────────────────────────────────────────────────────────────────────────────

/// The validated request fields this kind serves.
struct Options {
    feature: String,
    /// The one scenario to run, by its exact name; absent means every scenario in the feature.
    scenario: Option<String>,
    target_url: String,
    timeout_ms: u64,
    retries: u64,
    screenshot_on_failure: bool,
    trace_on_failure: bool,
    allow_network: bool,
    /// A work-directory file holding a Playwright `storageState` JSON applied once per feature.
    session: Option<String>,
    /// A work-directory file holding the login document driven once per feature.
    login: Option<String>,
    /// The browser viewport; defaults to the documented 1280×720.
    viewport: (u32, u32),
    /// Record the run's frames to `<out_dir>/video.mp4` and name it in the report.
    video: bool,
    /// Add a top-level `marks` array aggregating every scenario's marks against the video.
    marks: bool,
}

impl Options {
    fn parse(params: &Value) -> Result<Self, CapabilityError> {
        let map = params
            .as_object()
            .ok_or_else(|| CapabilityError::Invalid("params must be a JSON object".to_string()))?;

        // The refusal pass runs before anything else, so a dropped Playwright knob is named even
        // when the rest of the request is incomplete.
        for key in map.keys() {
            match key.as_str() {
                "feature"
                | "scenario"
                // conveyor#1693: the card that dispatched the job, carried for the close gate's
                // binding; the executor itself matches on the scenario name, never the card.
                | "card_id"
                | "target_url"
                | "timeout_per_test_ms"
                | "retries"
                | "screenshot_on_failure"
                | "trace_on_failure"
                | "allow_network"
                | "session"
                | "session_secret"
                | "login"
                | "login_secret"
                | "viewport"
                | "set_viewport"
                | "video"
                | "marks" => {}
                other => {
                    return Err(CapabilityError::Invalid(format!(
                        "unknown parameter {other:?}"
                    )));
                }
            }
        }

        let viewport = optional_viewport(map)?.unwrap_or((SCREENSHOT_WIDTH, SCREENSHOT_HEIGHT));
        Ok(Self {
            feature: required_string(map, "feature")?,
            scenario: optional_string(map, "scenario")?,
            target_url: required_string(map, "target_url")?,
            timeout_ms: bounded_integer(
                map,
                "timeout_per_test_ms",
                DEFAULT_TIMEOUT_MS,
                TIMEOUT_MIN_MS,
                TIMEOUT_MAX_MS,
            )?,
            retries: bounded_integer(map, "retries", 0, 0, RETRIES_MAX)?,
            screenshot_on_failure: optional_bool(map, "screenshot_on_failure")?,
            trace_on_failure: optional_bool(map, "trace_on_failure")?,
            allow_network: optional_bool(map, "allow_network")?,
            session: optional_string(map, "session")?,
            login: optional_string(map, "login")?,
            viewport,
            video: optional_bool(map, "video")?,
            marks: optional_bool(map, "marks")?,
        })
    }
}

/// The optional `viewport`/`set_viewport` block: `{width, height}` in even pixels.
fn optional_viewport(map: &Map<String, Value>) -> Result<Option<(u32, u32)>, CapabilityError> {
    let viewport = map.get("viewport").filter(|value| !value.is_null());
    let alias = map.get("set_viewport").filter(|value| !value.is_null());
    let value = match (viewport, alias) {
        (Some(_), Some(_)) => {
            return Err(CapabilityError::Invalid(
                "pass at most one of viewport and set_viewport".to_string(),
            ));
        }
        (None, None) => return Ok(None),
        (Some(value), None) | (None, Some(value)) => value,
    };
    let object = value.as_object().ok_or_else(|| {
        CapabilityError::Invalid("viewport must be an object {width, height}".to_string())
    })?;
    for key in object.keys() {
        if !matches!(key.as_str(), "width" | "height") {
            return Err(CapabilityError::Invalid(format!(
                "unknown viewport field {key:?}"
            )));
        }
    }
    let width = viewport_dimension(object, "width", 7680)?;
    let height = viewport_dimension(object, "height", 4320)?;
    Ok(Some((width, height)))
}

fn viewport_dimension(
    map: &Map<String, Value>,
    key: &str,
    max: u32,
) -> Result<u32, CapabilityError> {
    let raw = map.get(key).and_then(Value::as_u64).ok_or_else(|| {
        CapabilityError::Invalid(format!(
            "viewport.{key} is required and must be a non-negative integer"
        ))
    })?;
    let value = u32::try_from(raw)
        .map_err(|_| CapabilityError::Invalid(format!("viewport.{key} is out of range")))?;
    if value < 2 || !value.is_multiple_of(2) || value > max {
        return Err(CapabilityError::Invalid(format!(
            "viewport.{key} must be an even integer in [2, {max}]"
        )));
    }
    Ok(value)
}

fn required_string(map: &Map<String, Value>, key: &str) -> Result<String, CapabilityError> {
    match map.get(key) {
        Some(Value::String(value)) => Ok(value.clone()),
        Some(_) => Err(CapabilityError::Invalid(format!("{key} must be a string"))),
        None => Err(CapabilityError::Invalid(format!("{key} is required"))),
    }
}

fn optional_string(map: &Map<String, Value>, key: &str) -> Result<Option<String>, CapabilityError> {
    match map.get(key).filter(|value| !value.is_null()) {
        None => Ok(None),
        Some(Value::String(value)) => Ok(Some(value.clone())),
        Some(_) => Err(CapabilityError::Invalid(format!("{key} must be a string"))),
    }
}

fn optional_bool(map: &Map<String, Value>, key: &str) -> Result<bool, CapabilityError> {
    match map.get(key).filter(|value| !value.is_null()) {
        None => Ok(false),
        Some(Value::Bool(value)) => Ok(*value),
        Some(_) => Err(CapabilityError::Invalid(format!("{key} must be a boolean"))),
    }
}

fn bounded_integer(
    map: &Map<String, Value>,
    key: &str,
    default: u64,
    min: u64,
    max: u64,
) -> Result<u64, CapabilityError> {
    let Some(value) = map.get(key).filter(|value| !value.is_null()) else {
        return Ok(default);
    };
    let number = value
        .as_u64()
        .ok_or_else(|| CapabilityError::Invalid(format!("{key} must be a non-negative integer")))?;
    if !(min..=max).contains(&number) {
        return Err(CapabilityError::Invalid(format!(
            "{key} must be between {min} and {max}, not {number}"
        )));
    }
    Ok(number)
}

/// A `file://` URL is always allowed; an `http(s)` URL needs the deployment's explicit grant.
fn check_url(
    label: &str,
    url: &str,
    allow_network: bool,
    line: Option<usize>,
) -> Result<(), CapabilityError> {
    let prefix = line
        .map(|line| format!("line {line}: "))
        .unwrap_or_default();
    if poll::has_template(url) {
        poll::validate_template(url).map_err(|error| {
            CapabilityError::Invalid(format!("{prefix}{label} {url:?}: {error}"))
        })?;
        if !allow_network {
            return Err(CapabilityError::refused(
                code::EGRESS_DENIED,
                format!(
                    "{prefix}{label} {url:?} is a URL template that resolves at run time and \
                     needs network egress; pass allow_network: true only when the deployment \
                     grants this kind egress"
                ),
            ));
        }
        return Ok(());
    }
    if let Some(path) = url.strip_prefix("file://") {
        if path.is_empty() {
            return Err(CapabilityError::Invalid(format!(
                "{prefix}{label} needs a path after file://"
            )));
        }
        return Ok(());
    }
    if url.starts_with("http://") || url.starts_with("https://") {
        if !allow_network {
            return Err(CapabilityError::refused(
                code::EGRESS_DENIED,
                format!(
                    "{prefix}{label} {url:?} needs network egress; pass allow_network: true only \
                     when the deployment grants this kind egress"
                ),
            ));
        }
        return Ok(());
    }
    Err(CapabilityError::Invalid(format!(
        "{prefix}{label} {url:?} must start with 'file://', 'http://' or 'https://'"
    )))
}

// ── the feature document ────────────────────────────────────────────────────────────────────

struct Feature {
    name: String,
    line: usize,
    background: Vec<Step>,
    scenarios: Vec<Scenario>,
}

struct Scenario {
    name: String,
    line: usize,
    steps: Vec<Step>,
}

struct Step {
    /// The whole trimmed step line, as the result document reports it.
    text: String,
    line: usize,
    action: Action,
}

enum Action {
    Open(String),
    /// A selector already validated against the vocabulary's subset.
    Click(Selector),
    Type {
        selector: Selector,
        text: String,
    },
    /// Pixels, positive is down.
    Scroll(i64),
    Hover(Selector),
    Upload {
        selector: Selector,
        path: String,
    },
    Select {
        selector: Selector,
        value: String,
    },
    SetViewport {
        width: u32,
        height: u32,
    },
    WaitForSelector {
        selector: Selector,
        timeout_ms: Option<u64>,
    },
    WaitForText {
        text: String,
        timeout_ms: Option<u64>,
    },
    Mark(String),
    Assert(Assertion),
    /// Read-only HTTP GET polled until the condition matches or the timeout elapses.
    PollHttp {
        url: String,
        until_text: Option<String>,
        until_jsonpath: Option<String>,
        interval_ms: u64,
        timeout_ms: u64,
    },
    /// Extract a capture group from the last poll/captured body into the scenario's variable table.
    ExtractRegex {
        pattern: String,
        variable: String,
    },
    /// Store the live page HTML as `<name>.html` in the run's output directory.
    CaptureDocument {
        name: String,
    },
}

enum Assertion {
    See(String),
    NotSee(String),
    Title(String),
    Has(Selector),
    HasNot(Selector),
}

/// Parse the feature text, refusing every construct this runner cannot execute.
fn parse(document: &str) -> Result<Feature, CapabilityError> {
    let mut feature: Option<Feature> = None;
    let mut current: Option<Scenario> = None;
    let mut in_background = false;

    for (index, raw) in document.lines().enumerate() {
        let number = index + 1;
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with('@') {
            continue;
        }
        if let Some(name) = line.strip_prefix("Feature:") {
            if feature.is_some() {
                return Err(malformed(
                    number,
                    "a feature document has exactly one Feature: line",
                ));
            }
            let name = name.trim();
            if name.is_empty() {
                return Err(malformed(number, "Feature: needs a name"));
            }
            feature = Some(Feature {
                name: name.to_string(),
                line: number,
                background: Vec::new(),
                scenarios: Vec::new(),
            });
            continue;
        }
        if line.starts_with("Background:") {
            let Some(feature) = feature.as_mut() else {
                return Err(malformed(number, "Background: appears before any Feature:"));
            };
            if !feature.background.is_empty()
                || !feature.scenarios.is_empty()
                || current.is_some()
                || in_background
            {
                return Err(malformed(
                    number,
                    "a feature has one Background: before its scenarios",
                ));
            }
            in_background = true;
            continue;
        }
        if let Some(name) = line.strip_prefix("Scenario:") {
            let name = name.trim();
            if name.is_empty() {
                return Err(malformed(number, "Scenario: needs a name"));
            }
            let Some(feature) = feature.as_mut() else {
                return Err(malformed(number, "Scenario: appears before any Feature:"));
            };
            if in_background {
                if feature.background.is_empty() {
                    return Err(malformed(number, "Background: needs at least one step"));
                }
                in_background = false;
            }
            close_scenario(current.take(), feature)?;
            current = Some(Scenario {
                name: name.to_string(),
                line: number,
                steps: Vec::new(),
            });
            continue;
        }
        if let Some(text) = step_text(line) {
            if feature.is_none() {
                return Err(malformed(number, "a step appears before any Feature:"));
            }
            let action = compile_step(text, number)?;
            let step = Step {
                text: line.to_string(),
                line: number,
                action,
            };
            if in_background {
                feature
                    .as_mut()
                    .expect("feature presence was checked above")
                    .background
                    .push(step);
            } else {
                let Some(scenario) = current.as_mut() else {
                    return Err(malformed(number, "a step appears before any Scenario:"));
                };
                scenario.steps.push(step);
            }
            continue;
        }
        return Err(malformed(
            number,
            format!("not a line this runner understands: {line:?}"),
        ));
    }

    if in_background && feature.as_ref().is_some_and(|f| f.background.is_empty()) {
        return Err(malformed(1, "Background: needs at least one step"));
    }
    if let Some(scenario) = current.take() {
        let Some(feature) = feature.as_mut() else {
            return Err(malformed(1, "the document has no Feature: line"));
        };
        close_scenario(Some(scenario), feature)?;
    }
    let Some(feature) = feature else {
        return Err(malformed(1, "the document has no Feature: line"));
    };
    if feature.scenarios.is_empty() {
        return Err(malformed(
            feature.line,
            format!("feature {:?} has no scenarios", feature.name),
        ));
    }
    Ok(feature)
}

/// A scenario with no steps would pass without asserting anything.
fn close_scenario(
    scenario: Option<Scenario>,
    feature: &mut Feature,
) -> Result<(), CapabilityError> {
    if let Some(scenario) = scenario {
        if scenario.steps.is_empty() {
            return Err(malformed(
                scenario.line,
                format!("scenario {:?} has no steps", scenario.name),
            ));
        }
        feature.scenarios.push(scenario);
    }
    Ok(())
}

/// The text after a step keyword, or `None` when the line is not a step.
fn step_text(line: &str) -> Option<&str> {
    for keyword in ["Given", "When", "Then", "And", "*"] {
        if let Some(rest) = line.strip_prefix(keyword)
            && (rest.is_empty() || rest.chars().next().is_some_and(char::is_whitespace))
        {
            return Some(rest.trim());
        }
    }
    None
}

/// Compile the one supported vocabulary, matched case-insensitively on the step text.
fn compile_step(text: &str, line: usize) -> Result<Action, CapabilityError> {
    let text = text.trim();
    if text.is_empty() {
        return Err(malformed(line, "a step needs text"));
    }
    let lower = text.to_ascii_lowercase();

    // The open/visit URL may be a `{{variable}}` template, resolved per scenario.
    for prefix in ["i open ", "i visit "] {
        if lower.starts_with(prefix) {
            let url = unquote(text[prefix.len()..].trim());
            if url.is_empty() {
                return Err(malformed(line, "the navigation step needs a URL"));
            }
            return Ok(Action::Open(url.to_string()));
        }
    }

    if let Some(argument) = quoted_argument(text, &lower, "i click ", "") {
        return interaction_step(line, argument, Action::Click);
    }
    if let Some(argument) = quoted_argument(text, &lower, "i hover ", "") {
        return interaction_step(line, argument, Action::Hover);
    }
    if let Some((typed, selector)) = quoted_pair(text, &lower, "i type ", " into ") {
        if typed.is_empty() {
            return Err(malformed(line, "the type step needs text"));
        }
        Ok(Action::Type {
            selector: require_selector(line, selector)?,
            text: typed.to_string(),
        })
    } else if lower.starts_with("i type ") {
        Err(malformed(
            line,
            "the type step is 'I type \"<text>\" into \"<selector>\"'",
        ))
    } else if lower.starts_with("i scroll ") {
        let amount = scroll_amount(&lower).ok_or_else(|| {
            malformed(
                line,
                "the scroll step is 'I scroll down <pixels>' or 'I scroll up <pixels>'",
            )
        })?;
        Ok(Action::Scroll(amount))
    } else if let Some((path, selector)) = quoted_pair(text, &lower, "i upload ", " into ") {
        if path.trim().is_empty() {
            return Err(malformed(line, "the upload step needs a file path"));
        }
        Ok(Action::Upload {
            selector: require_selector(line, selector)?,
            path: path.to_string(),
        })
    } else if lower.starts_with("i upload ") {
        Err(malformed(
            line,
            "the upload step is 'I upload \"<path>\" into \"<selector>\"'",
        ))
    } else if let Some((value, selector)) = quoted_pair(text, &lower, "i select ", " from ")
        .or_else(|| quoted_pair(text, &lower, "i select ", " in "))
    {
        if value.is_empty() {
            return Err(malformed(line, "the select step needs an option value"));
        }
        Ok(Action::Select {
            selector: require_selector(line, selector)?,
            value: value.to_string(),
        })
    } else if lower.starts_with("i select ") {
        Err(malformed(
            line,
            "the select step is 'I select \"<value>\" from \"<selector>\"'",
        ))
    } else if lower.starts_with("i set the viewport ") || lower.starts_with("i set viewport ") {
        let (width, height) = viewport_size(&lower).ok_or_else(|| {
            malformed(
                line,
                "the viewport step is 'I set the viewport to <width> x <height>' with even \
                 pixels in [2, 7680] x [2, 4320]",
            )
        })?;
        Ok(Action::SetViewport { width, height })
    } else if lower.starts_with("i wait for ") {
        wait_for_step(text, &lower, line)
    } else if lower.starts_with("i poll http ") {
        poll_http_step(text, &lower, line)
    } else if let Some((pattern, variable)) =
        quoted_pair(text, &lower, "i extract regex ", " into ")
    {
        if pattern.is_empty() {
            return Err(malformed(line, "the extract regex step needs a pattern"));
        }
        if !poll::is_variable_name(variable) {
            return Err(malformed(
                line,
                "the extract regex variable must match ^[A-Za-z_][A-Za-z0-9_]*$",
            ));
        }
        poll::validate_regex(pattern)
            .map_err(|error| malformed(line, format!("the extract regex pattern: {error}")))?;
        Ok(Action::ExtractRegex {
            pattern: pattern.to_string(),
            variable: variable.to_string(),
        })
    } else if lower.starts_with("i extract regex ") {
        Err(malformed(
            line,
            "the extract step is 'I extract regex \"<pattern>\" into \"<variable>\"'",
        ))
    } else if let Some(argument) = quoted_argument(text, &lower, "i capture document ", "") {
        poll::validate_capture_name(argument)
            .map_err(|error| malformed(line, format!("the capture document name {error}")))?;
        Ok(Action::CaptureDocument {
            name: argument.to_string(),
        })
    } else if lower.starts_with("i capture document ") {
        Err(malformed(
            line,
            "the capture step is 'I capture document \"<name>\"'",
        ))
    } else if let Some(argument) = quoted_argument(text, &lower, "i mark ", "") {
        if argument.is_empty() {
            return Err(malformed(line, "the mark step needs a key"));
        }
        Ok(Action::Mark(argument.to_string()))
    } else if lower.starts_with("i mark ") {
        Err(malformed(line, "the mark step is 'I mark \"<key>\"'"))
    } else if let Some(action) = assertion_step(text, &lower, line)? {
        Ok(action)
    } else {
        Err(CapabilityError::refused(
            code::STEP,
            format!(
                "line {line}: the step '{text}' is not supported; the vocabulary is navigation, \
                 click, type, scroll, hover, upload, select, set viewport, wait for, mark and the \
                 documented assertions"
            ),
        ))
    }
}

/// `I set the viewport to 1280 x 720` (or `1280x720`): even pixels within the documented bounds.
fn viewport_size(lower: &str) -> Option<(u32, u32)> {
    let rest = lower
        .strip_prefix("i set the viewport to ")
        .or_else(|| lower.strip_prefix("i set viewport to "))?
        .trim()
        .replace('×', "x");
    let (width, height) = if let Some((width, height)) = rest.split_once('x') {
        (width.trim(), height.trim())
    } else {
        let mut parts = rest.split_whitespace();
        let width = parts.next()?;
        let height = parts.next()?;
        if parts.next().is_some() {
            return None;
        }
        (width, height)
    };
    let width: u32 = width.parse().ok()?;
    let height: u32 = height.parse().ok()?;
    (width >= 2
        && height >= 2
        && width.is_multiple_of(2)
        && height.is_multiple_of(2)
        && width <= 7680
        && height <= 4320)
        .then_some((width, height))
}

/// `I wait for "<selector>" [within <ms> ms]` or `I wait for text "<text>" [within <ms> ms]`.
fn wait_for_step(text: &str, lower: &str, line: usize) -> Result<Action, CapabilityError> {
    let (main_lower, timeout_ms) = match lower.rfind(" within ") {
        Some(index) if lower.ends_with(" ms") => {
            let raw = lower[index + " within ".len()..lower.len() - 3].trim();
            let ms: u64 = raw.parse().map_err(|_| {
                malformed(
                    line,
                    "the wait step timeout is 'within <milliseconds> ms' (1–600000)",
                )
            })?;
            if !(1..=600_000).contains(&ms) {
                return Err(malformed(
                    line,
                    "the wait step timeout must be an integer in [1, 600000] ms",
                ));
            }
            (&lower[..index], Some(ms))
        }
        _ => (lower, None),
    };
    let main_text = &text[..main_lower.len()];
    if let Some(_rest) = main_lower.strip_prefix("i wait for text ") {
        let argument = raw_quoted_argument(main_text, "i wait for text ")
            .ok_or_else(|| malformed(line, "the wait step is 'I wait for text \"<text>\"'"))?;
        if argument.is_empty() {
            return Err(malformed(line, "the wait step's text is empty"));
        }
        return Ok(Action::WaitForText {
            text: argument.to_string(),
            timeout_ms,
        });
    }
    let argument = raw_quoted_argument(main_text, "i wait for ").ok_or_else(|| {
        malformed(
            line,
            "the wait step is 'I wait for \"<selector>\"' or 'I wait for text \"<text>\"'",
        )
    })?;
    Ok(Action::WaitForSelector {
        selector: require_selector(line, argument)?,
        timeout_ms,
    })
}

/// `I poll http "<url>" until text "<text>"` or `until jsonpath "<expr>"`, with optional
/// `every <ms> ms` and `within <ms> ms` clauses (defaults 500 ms / 30000 ms).
fn poll_http_step(text: &str, lower: &str, line: usize) -> Result<Action, CapabilityError> {
    let prefix = "i poll http ";
    if !lower.starts_with(prefix) {
        return Err(malformed(
            line,
            "the poll step is 'I poll http \"<url>\" until text \"<text>\" [every <ms> ms] \
             [within <ms> ms]'",
        ));
    }
    let rest = text[prefix.len()..].trim_start();
    let (url, after) = parse_quoted_prefix(rest).ok_or_else(|| {
        malformed(
            line,
            "the poll step is 'I poll http \"<url>\" until text \"<text>\"'",
        )
    })?;
    if url.trim().is_empty() {
        return Err(malformed(line, "the poll step needs a URL"));
    }
    let after = after.trim_start();
    let after_lower = after.to_ascii_lowercase();
    let (condition_is_text, condition_input) = if after_lower.starts_with("until text ") {
        (true, &after["until text ".len()..])
    } else if after_lower.starts_with("until jsonpath ") {
        (false, &after["until jsonpath ".len()..])
    } else {
        return Err(malformed(
            line,
            "the poll step needs 'until text \"<text>\"' or 'until jsonpath \"<path>\"'",
        ));
    };
    let (condition, tail) = parse_quoted_prefix(condition_input.trim_start())
        .ok_or_else(|| malformed(line, "the poll step's until condition is a quoted string"))?;
    if condition.is_empty() {
        return Err(malformed(line, "the poll step's until condition is empty"));
    }
    let mut interval_ms = 500u64;
    let mut timeout_ms = 30_000u64;
    let tokens: Vec<&str> = tail.split_whitespace().collect();
    let mut index = 0;
    while index < tokens.len() {
        let word = tokens[index].to_ascii_lowercase();
        let target = match word.as_str() {
            "every" => "every",
            "within" => "within",
            _ => {
                return Err(malformed(
                    line,
                    "the poll clauses are 'every <ms> ms' and 'within <ms> ms'",
                ));
            }
        };
        let number = tokens
            .get(index + 1)
            .copied()
            .ok_or_else(|| malformed(line, "the poll clause needs '<ms> ms' after it"))?;
        let unit = tokens
            .get(index + 2)
            .map(|unit| unit.to_ascii_lowercase())
            .unwrap_or_default();
        if unit != "ms" {
            return Err(malformed(line, "the poll clause duration is '<ms> ms'"));
        }
        let value: u64 = number
            .parse()
            .map_err(|_| malformed(line, "the poll clause duration must be an integer"))?;
        if !(1..=600_000).contains(&value) {
            return Err(malformed(
                line,
                "the poll clause duration must be an integer in [1, 600000] ms",
            ));
        }
        if target == "every" {
            interval_ms = value;
        } else {
            timeout_ms = value;
        }
        index += 3;
    }
    let (until_text, until_jsonpath) = if condition_is_text {
        (Some(condition), None)
    } else {
        (None, Some(condition))
    };
    Ok(Action::PollHttp {
        url,
        until_text,
        until_jsonpath,
        interval_ms,
        timeout_ms,
    })
}

/// The quoted argument after a case-insensitive prefix, keeping the caller's case.
fn raw_quoted_argument<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    let rest = text[prefix.len()..].trim();
    rest.strip_prefix('"')
        .and_then(|inner| inner.strip_suffix('"'))
}

/// The assertion half of the vocabulary, or `None` when the text names no assertion.
fn assertion_step(text: &str, lower: &str, line: usize) -> Result<Option<Action>, CapabilityError> {
    if let Some(argument) = quoted_argument(text, lower, "i expect to see ", "") {
        return text_assertion(line, argument, Assertion::See).map(Some);
    }
    if let Some(argument) = quoted_argument(text, lower, "the page contains ", "") {
        return text_assertion(line, argument, Assertion::See).map(Some);
    }
    if let Some(argument) = quoted_argument(text, lower, "i expect not to see ", "") {
        return text_assertion(line, argument, Assertion::NotSee).map(Some);
    }
    if let Some(argument) = quoted_argument(text, lower, "i expect the title to be ", "") {
        return text_assertion(line, argument, Assertion::Title).map(Some);
    }
    if let Some(argument) = quoted_argument(text, lower, "the title is ", "") {
        return text_assertion(line, argument, Assertion::Title).map(Some);
    }
    if let Some(argument) = quoted_argument(text, lower, "i expect the page to have a ", " element")
    {
        return selector_step(line, argument, Assertion::Has).map(Some);
    }
    if let Some(argument) = quoted_argument(text, lower, "i expect no ", " element") {
        return selector_step(line, argument, Assertion::HasNot).map(Some);
    }
    Ok(None)
}

/// `I scroll down 200`, `I scroll up 200 px`: pixels, positive down.
fn scroll_amount(lower: &str) -> Option<i64> {
    let (sign, rest) = if let Some(rest) = lower.strip_prefix("i scroll down ") {
        (1i64, rest)
    } else {
        (-1i64, lower.strip_prefix("i scroll up ")?)
    };
    let rest = rest.trim();
    let rest = rest
        .strip_suffix(" pixels")
        .or_else(|| rest.strip_suffix(" px"))
        .unwrap_or(rest);
    let amount: i64 = rest.trim().parse().ok()?;
    (amount > 0).then_some(sign * amount)
}

fn interaction_step(
    line: usize,
    argument: &str,
    make: fn(Selector) -> Action,
) -> Result<Action, CapabilityError> {
    if argument.is_empty() {
        return Err(malformed(line, "the interaction step needs a selector"));
    }
    Ok(make(require_selector(line, argument)?))
}

fn text_assertion(
    line: usize,
    argument: &str,
    make: fn(String) -> Assertion,
) -> Result<Action, CapabilityError> {
    if argument.is_empty() {
        return Err(malformed(line, "the step's quoted argument is empty"));
    }
    Ok(Action::Assert(make(argument.to_string())))
}

fn selector_step(
    line: usize,
    argument: &str,
    make: fn(Selector) -> Assertion,
) -> Result<Action, CapabilityError> {
    Ok(Action::Assert(make(require_selector(line, argument)?)))
}

/// The vocabulary's one selector form, shared by assertion and interaction steps: `#id`,
/// `.class`, `tag`, `[attr=value]`, `role=<role>[name="<text>"]`, `text="<text>"`,
/// `label="<text>"`, `testid=<id>`. Compound and ambiguous forms are refused by name.
fn require_selector(line: usize, argument: &str) -> Result<Selector, CapabilityError> {
    if argument.is_empty() {
        return Err(malformed(line, "the element step needs a selector"));
    }
    match parse_selector_classified(argument) {
        Ok(selector) => Ok(selector),
        Err(SelectorErrorKind::Ambiguous) => Err(CapabilityError::refused(
            code::SELECTOR_AMBIGUOUS,
            format!(
                "line {line}: selector {argument:?} is ambiguous; use one selector form with \
                 quoted accessible values (role=<role>[name=\"<text>\"], text=\"<text>\", \
                 label=\"<text>\", testid=<id>)"
            ),
        )),
        Err(SelectorErrorKind::Unsupported) => Err(CapabilityError::refused(
            code::SELECTOR,
            format!(
                "line {line}: selector {argument:?} is outside the supported subset (#id, .class, \
                 tag, [attr=value], role=<role>[name=\"<text>\"], text=\"<text>\", \
                 label=\"<text>\", testid=<id>); every step uses one selector form, so a compound \
                 selector is refused rather than resolved by the browser"
            ),
        )),
    }
}

/// Parse one selector for the selector probe with this module's one-selector-form grammar.
///
/// Returns the shared `steps::Locator` the probe resolves against the live page. A compound or
/// presence-only selector is refused with `selector_not_supported`; an unquoted accessible
/// locator with `selector_ambiguous`. The refusal happens before any browser starts, and the
/// probe's action validation calls the same function.
pub fn probe_locator(text: &str) -> Result<steps::Locator, CapabilityError> {
    match parse_selector_classified(text) {
        Ok(selector) => Ok(selector.locator()),
        Err(SelectorErrorKind::Ambiguous) => Err(CapabilityError::refused(
            code::SELECTOR_AMBIGUOUS,
            format!(
                "selector {text:?} is ambiguous; use one selector form with quoted accessible \
                 values (role=<role>[name=\"<text>\"], text=\"<text>\", label=\"<text>\", \
                 testid=<id>)"
            ),
        )),
        Err(SelectorErrorKind::Unsupported) => Err(CapabilityError::refused(
            code::SELECTOR,
            format!(
                "selector {text:?} is outside the supported subset (#id, .class, tag, \
                 [attr=value], role=<role>[name=\"<text>\"], text=\"<text>\", label=\"<text>\", \
                 testid=<id>); every step uses one selector form, so a compound selector is \
                 refused rather than resolved by the browser"
            ),
        )),
    }
}

/// The quoted argument of a step, where the step is `prefix` + `"` + argument + `"` + `after`.
/// `lower` is the ASCII-lowercased step text, so matching is case-insensitive while the returned
/// slice keeps the caller's case.
fn quoted_argument<'a>(text: &'a str, lower: &str, prefix: &str, after: &str) -> Option<&'a str> {
    let rest = lower.strip_prefix(prefix)?;
    let rest = rest.strip_prefix('"')?;
    let rest = rest.strip_suffix(after)?;
    rest.strip_suffix('"')?;
    let start = prefix.len() + 1;
    let end = text.len() - after.len() - 1;
    Some(&text[start..end])
}

/// The two quoted arguments of a step shaped `prefix + "<first>" + separator + "<second>"`.
/// `lower` is the ASCII-lowercased step text, so matching is case-insensitive while the returned
/// slices keep the caller's case. A quote inside the first argument is kept: the split is the
/// first closing quote that is followed by the separator.
fn quoted_pair<'a>(
    text: &'a str,
    lower: &str,
    prefix: &str,
    separator: &str,
) -> Option<(&'a str, &'a str)> {
    let rest = lower.strip_prefix(prefix)?;
    rest.strip_prefix('"')?;
    let body = text[prefix.len()..].strip_prefix('"')?;
    let mut search = 0;
    while let Some(found) = body[search..].find('"') {
        let close = search + found;
        let after = &body[close + 1..];
        if after.len() >= separator.len()
            && after.as_bytes()[..separator.len()].eq_ignore_ascii_case(separator.as_bytes())
        {
            let tail = &after[separator.len()..];
            if let Some(tail) = tail
                .strip_prefix('"')
                .and_then(|tail| tail.strip_suffix('"'))
                && !tail.is_empty()
            {
                return Some((&body[..close], tail));
            }
        }
        search = close + 1;
    }
    None
}

fn unquote(value: &str) -> &str {
    for quote in ['"', '\''] {
        if let Some(inner) = value
            .strip_prefix(quote)
            .and_then(|rest| rest.strip_suffix(quote))
        {
            return inner;
        }
    }
    value
}

fn malformed(line: usize, message: impl std::fmt::Display) -> CapabilityError {
    CapabilityError::Invalid(format!("line {line}: {message}"))
}

// ── selectors and the dumped DOM ────────────────────────────────────────────────────────────

#[derive(Debug)]
enum Selector {
    Id(String),
    Class(String),
    Tag(String),
    Attribute { name: String, value: String },
    Role { role: String, name: Option<String> },
    Text(String),
    Label(String),
    TestId(String),
}

impl Selector {
    /// The selector as the caller wrote it, for a failure detail and for the shared locator
    /// grammar (`steps::Locator::parse`).
    fn text(&self) -> String {
        match self {
            Self::Id(id) => format!("#{id}"),
            Self::Class(class) => format!(".{class}"),
            Self::Tag(tag) => tag.clone(),
            Self::Attribute { name, value } => format!("[{name}={value}]"),
            Self::Role { role, name } => match name {
                Some(name) => format!("role={role}[name=\"{name}\"]"),
                None => format!("role={role}"),
            },
            Self::Text(text) => format!("text=\"{text}\""),
            Self::Label(label) => format!("label=\"{label}\""),
            Self::TestId(id) => format!("testid={id}"),
        }
    }

    /// Whether the selector is an accessible locator resolved through the page's DOM rather than
    /// handed to the browser's CSS engine.
    fn is_accessible(&self) -> bool {
        matches!(
            self,
            Self::Role { .. } | Self::Text(_) | Self::Label(_) | Self::TestId(_)
        )
    }

    /// The shared `steps.rs` locator for this selector.
    fn locator(&self) -> steps::Locator {
        match self {
            Self::Id(id) => steps::Locator::Css(format!("#{id}")),
            Self::Class(class) => steps::Locator::Css(format!(".{class}")),
            Self::Tag(tag) => steps::Locator::Css(tag.clone()),
            Self::Attribute { name, value } => steps::Locator::Css(css_attribute(name, value)),
            Self::Role { role, name } => steps::Locator::Role {
                role: role.clone(),
                name: name.clone(),
            },
            Self::Text(text) => steps::Locator::Text(text.clone()),
            Self::Label(label) => steps::Locator::Label(label.clone()),
            Self::TestId(id) => steps::Locator::TestId(id.clone()),
        }
    }

    /// Resolve the selector to a CSS selector the CDP input helpers can drive. Accessible
    /// locators are resolved uniquely (an ambiguous match is refused with `selector_ambiguous`).
    async fn resolve(&self, session: &mut Session, step: &str) -> Result<String, CapabilityError> {
        match self.locator() {
            steps::Locator::Css(css) => Ok(css),
            other => other.resolve_unique(session, step).await,
        }
    }

    /// How many elements the selector matches on the live page.
    async fn count(&self, session: &mut Session, step: &str) -> Result<usize, CapabilityError> {
        self.locator().count(session, step).await
    }
}

fn css_attribute(name: &str, value: &str) -> String {
    if !value.is_empty()
        && value
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.' | ':'))
    {
        format!("[{name}={value}]")
    } else {
        let escaped = value.replace('\\', "\\\\").replace('"', "\\\"");
        format!("[{name}=\"{escaped}\"]")
    }
}

#[derive(Clone, Copy)]
enum SelectorErrorKind {
    Unsupported,
    Ambiguous,
}

/// The original `Option`-returning parser, kept for callers that only need acceptance.
#[allow(dead_code)]
fn parse_selector(text: &str) -> Option<Selector> {
    parse_selector_classified(text).ok()
}

/// One selector form only: `#id`, `.class`, `tag`, `[attr=value]`,
/// `role=<role>[name="<text>"]`, `text="<text>"`, `label="<text>"`, `testid=<id>`.
fn parse_selector_classified(text: &str) -> Result<Selector, SelectorErrorKind> {
    if text.is_empty() || has_unquoted_whitespace(text) {
        return Err(SelectorErrorKind::Unsupported);
    }
    if let Some(rest) = text.strip_prefix("role=") {
        return parse_role_selector(rest);
    }
    if let Some(rest) = text.strip_prefix("text=") {
        return parse_quoted_locator(rest).map(Selector::Text);
    }
    if let Some(rest) = text.strip_prefix("label=") {
        return parse_quoted_locator(rest).map(Selector::Label);
    }
    if let Some(rest) = text.strip_prefix("testid=") {
        let value = if rest.starts_with('"') || rest.starts_with('\'') {
            let (value, tail) = parse_quoted_prefix(rest).ok_or(SelectorErrorKind::Unsupported)?;
            if !tail.trim().is_empty() {
                return Err(SelectorErrorKind::Unsupported);
            }
            value
        } else {
            rest.to_string()
        };
        if value.is_empty() {
            return Err(SelectorErrorKind::Unsupported);
        }
        if value
            .chars()
            .any(|ch| ch.is_whitespace() || matches!(ch, '=' | '[' | ']' | '"' | '\''))
        {
            return Err(SelectorErrorKind::Unsupported);
        }
        return Ok(Selector::TestId(value));
    }
    if let Some(id) = text.strip_prefix('#') {
        return simple_name(id)
            .then(|| Selector::Id(id.to_string()))
            .ok_or(SelectorErrorKind::Unsupported);
    }
    if let Some(class) = text.strip_prefix('.') {
        return simple_name(class)
            .then(|| Selector::Class(class.to_string()))
            .ok_or(SelectorErrorKind::Unsupported);
    }
    if let Some(inner) = text
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
    {
        let (name, value) = inner
            .split_once('=')
            .ok_or(SelectorErrorKind::Unsupported)?;
        let name = name.trim();
        let value = value.trim();
        if !attribute_name(name) {
            return Err(SelectorErrorKind::Unsupported);
        }
        let value = attribute_value(value).ok_or(SelectorErrorKind::Unsupported)?;
        return Ok(Selector::Attribute {
            name: name.to_ascii_lowercase(),
            value: value.to_string(),
        });
    }
    if tag_name(text) {
        Ok(Selector::Tag(text.to_ascii_lowercase()))
    } else {
        Err(SelectorErrorKind::Unsupported)
    }
}

/// A quoted accessible value; an unquoted non-empty value is refused as ambiguous.
fn parse_quoted_locator(rest: &str) -> Result<String, SelectorErrorKind> {
    if rest.is_empty() {
        return Err(SelectorErrorKind::Unsupported);
    }
    if !rest.starts_with('"') && !rest.starts_with('\'') {
        return Err(SelectorErrorKind::Ambiguous);
    }
    let (value, tail) = parse_quoted_prefix(rest).ok_or(SelectorErrorKind::Unsupported)?;
    if !tail.trim().is_empty() || value.is_empty() {
        return Err(SelectorErrorKind::Unsupported);
    }
    Ok(value)
}

fn parse_role_selector(rest: &str) -> Result<Selector, SelectorErrorKind> {
    if rest.is_empty() {
        return Err(SelectorErrorKind::Unsupported);
    }
    let (role_part, bracket) = match rest.find('[') {
        Some(open) => (&rest[..open], Some(&rest[open..])),
        None => (rest, None),
    };
    let role_part = role_part.trim();
    if role_part.is_empty()
        || !role_part
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_')
    {
        return Err(SelectorErrorKind::Unsupported);
    }
    let name = match bracket {
        None => None,
        Some(bracket) => {
            let inner = bracket
                .strip_prefix('[')
                .and_then(|inner| inner.strip_suffix(']'))
                .ok_or(SelectorErrorKind::Unsupported)?;
            let encoded = inner
                .strip_prefix("name=")
                .ok_or(SelectorErrorKind::Unsupported)?
                .trim_start();
            if encoded.is_empty() {
                return Err(SelectorErrorKind::Unsupported);
            }
            if !encoded.starts_with('"') && !encoded.starts_with('\'') {
                return Err(SelectorErrorKind::Ambiguous);
            }
            let (value, tail) =
                parse_quoted_prefix(encoded).ok_or(SelectorErrorKind::Unsupported)?;
            if !tail.trim().is_empty() || value.is_empty() {
                return Err(SelectorErrorKind::Unsupported);
            }
            Some(value)
        }
    };
    Ok(Selector::Role {
        role: role_part.to_ascii_lowercase(),
        name,
    })
}

/// Parse a single- or double-quoted prefix, honouring backslash escapes; returns the unescaped
/// value and the remaining text.
fn parse_quoted_prefix(input: &str) -> Option<(String, &str)> {
    let quote = input.chars().next()?;
    if quote != '"' && quote != '\'' {
        return None;
    }
    let body = &input[quote.len_utf8()..];
    let mut value = String::new();
    let mut escaped = false;
    for (index, ch) in body.char_indices() {
        if escaped {
            value.push(ch);
            escaped = false;
            continue;
        }
        if ch == '\\' {
            escaped = true;
            continue;
        }
        if ch == quote {
            return Some((value, &body[index + ch.len_utf8()..]));
        }
        value.push(ch);
    }
    None
}

/// Whether `text` has whitespace outside a quoted value (compound selector).
fn has_unquoted_whitespace(text: &str) -> bool {
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for ch in text.chars() {
        if escaped {
            escaped = false;
            continue;
        }
        if ch == '\\' && quote.is_some() {
            escaped = true;
            continue;
        }
        match quote {
            Some(open) => {
                if ch == open {
                    quote = None;
                }
            }
            None => {
                if ch == '"' || ch == '\'' {
                    quote = Some(ch);
                } else if ch.is_whitespace() {
                    return true;
                }
            }
        }
    }
    false
}

fn simple_name(text: &str) -> bool {
    !text.is_empty()
        && text.chars().all(|character| {
            character.is_ascii_alphanumeric() || character == '-' || character == '_'
        })
}

fn tag_name(text: &str) -> bool {
    let mut characters = text.chars();
    characters
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic())
        && characters.all(|character| character.is_ascii_alphanumeric() || character == '-')
}

fn attribute_name(text: &str) -> bool {
    let mut characters = text.chars();
    characters
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic() || first == '_' || first == ':')
        && characters.all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | ':' | '.')
        })
}

fn attribute_value(text: &str) -> Option<&str> {
    for quote in ['"', '\''] {
        if let Some(inner) = text
            .strip_prefix(quote)
            .and_then(|rest| rest.strip_suffix(quote))
        {
            return (!inner.is_empty()).then_some(inner);
        }
    }
    if text.is_empty()
        || text.chars().any(|character| {
            character.is_whitespace() || matches!(character, '"' | '\'' | ']' | '=')
        })
    {
        return None;
    }
    Some(text)
}

fn selector_matches(selector: &Selector, dom: &str) -> bool {
    elements(dom).iter().any(|element| match selector {
        Selector::Id(id) => element
            .attributes
            .iter()
            .any(|(name, value)| name == "id" && value == id),
        Selector::Class(class) => element.attributes.iter().any(|(name, value)| {
            name == "class" && value.split_whitespace().any(|token| token == class)
        }),
        Selector::Tag(tag) => element.tag == *tag,
        Selector::Attribute { name, value } => element
            .attributes
            .iter()
            .any(|(attribute, found)| attribute == name && found == value),
        // Accessible locators are evaluated against the live page, not the dumped DOM scanner.
        Selector::Role { .. } | Selector::Text(_) | Selector::Label(_) | Selector::TestId(_) => {
            false
        }
    })
}

/// One start tag from the dumped DOM.
struct Element {
    tag: String,
    attributes: Vec<(String, String)>,
}

/// A minimal start-tag scanner: enough to answer the selector subset without an HTML parser
/// dependency. Comments, doctypes, processing instructions and closing tags are skipped.
fn elements(dom: &str) -> Vec<Element> {
    let bytes = dom.as_bytes();
    let mut elements = Vec::new();
    let mut index = 0usize;

    while let Some(relative) = dom[index..].find('<') {
        let start = index + relative;
        let rest = &dom[start..];
        if rest.starts_with("<!--") {
            index = rest.find("-->").map_or(dom.len(), |end| start + end + 3);
            continue;
        }
        if rest.starts_with("</") || rest.starts_with("<!") || rest.starts_with("<?") {
            index = rest.find('>').map_or(dom.len(), |end| start + end + 1);
            continue;
        }

        let name_start = start + 1;
        let mut cursor = name_start;
        while cursor < bytes.len()
            && !bytes[cursor].is_ascii_whitespace()
            && !matches!(bytes[cursor], b'>' | b'/')
        {
            cursor += 1;
        }
        if cursor == name_start {
            // A stray `<`: step past it so the scan always progresses.
            index = name_start;
            continue;
        }
        let tag = dom[name_start..cursor].to_ascii_lowercase();
        let mut attributes: Vec<(String, String)> = Vec::new();

        loop {
            while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() {
                cursor += 1;
            }
            if cursor >= bytes.len() {
                break;
            }
            match bytes[cursor] {
                b'>' => {
                    cursor += 1;
                    break;
                }
                b'/' => {
                    cursor += 1;
                    continue;
                }
                _ => {}
            }

            let name_start = cursor;
            while cursor < bytes.len()
                && !bytes[cursor].is_ascii_whitespace()
                && !matches!(bytes[cursor], b'=' | b'>' | b'/')
            {
                cursor += 1;
            }
            if cursor == name_start {
                cursor += 1;
                continue;
            }
            let name = dom[name_start..cursor].to_ascii_lowercase();
            while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() {
                cursor += 1;
            }

            let mut value = String::new();
            if cursor < bytes.len() && bytes[cursor] == b'=' {
                cursor += 1;
                while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() {
                    cursor += 1;
                }
                if cursor < bytes.len() && matches!(bytes[cursor], b'"' | b'\'') {
                    let quote = bytes[cursor];
                    cursor += 1;
                    let value_start = cursor;
                    while cursor < bytes.len() && bytes[cursor] != quote {
                        cursor += 1;
                    }
                    value.push_str(&dom[value_start..cursor]);
                    if cursor < bytes.len() {
                        cursor += 1;
                    }
                } else {
                    let value_start = cursor;
                    while cursor < bytes.len()
                        && !bytes[cursor].is_ascii_whitespace()
                        && !matches!(bytes[cursor], b'>' | b'/')
                    {
                        cursor += 1;
                    }
                    value.push_str(&dom[value_start..cursor]);
                }
            }
            attributes.push((name, value));
        }

        elements.push(Element { tag, attributes });
        index = cursor;
    }
    elements
}

/// The document's own `<title>` text.
fn page_title(dom: &str) -> Option<String> {
    let lower = dom.to_ascii_lowercase();
    let start = lower.find("<title")?;
    let open = start + lower[start..].find('>')? + 1;
    let close = open + lower[open..].find("</title")?;
    Some(dom[open..close].trim().to_string())
}

// ── the browser ────────────────────────────────────────────────────────────────────────────

/// The image's own Chromium, one fresh profile per launch.
struct Browser {
    binary: String,
    timeout: Duration,
    profiles: PathBuf,
    width: u32,
    height: u32,
}

impl Browser {
    fn new(
        config: &Config,
        timeout_ms: u64,
        viewport: (u32, u32),
    ) -> Result<Self, CapabilityError> {
        let binary = chrome_binary().ok_or_else(|| {
            CapabilityError::refused(
                code::BROWSER,
                "no Chromium or Chrome binary was found; set CHROME_BIN",
            )
        })?;
        std::fs::create_dir_all(&config.work_dir).map_err(|error| {
            CapabilityError::Failed(format!("cannot create {:?}: {error}", config.work_dir))
        })?;
        Ok(Self {
            binary: binary.to_string_lossy().into_owned(),
            timeout: Duration::from_millis(timeout_ms),
            profiles: config.work_dir.join("gherkin-profiles"),
            width: viewport.0,
            height: viewport.1,
        })
    }

    /// A profile directory no other launch uses: two scenarios never share browser state.
    fn next_profile(&self) -> Result<PathBuf, CapabilityError> {
        static NEXT_PROFILE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        std::fs::create_dir_all(&self.profiles).map_err(|error| {
            CapabilityError::Failed(format!("cannot create {:?}: {error}", self.profiles))
        })?;
        Ok(self.profiles.join(format!(
            "{}-{}",
            std::process::id(),
            NEXT_PROFILE.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        )))
    }

    /// The flags the CDP session adds to its fixed headless set: a fixed viewport, so a click's
    /// viewport coordinates mean the same thing in every run.
    fn headless_args(&self) -> Vec<String> {
        vec![format!("--window-size={},{}", self.width, self.height)]
    }

    async fn screenshot(&self, url: &str, output: &Path) -> Result<(), CapabilityError> {
        let finished = self
            .launch(
                vec![
                    format!("--window-size={},{}", self.width, self.height),
                    format!("--screenshot={}", output.display()),
                ],
                url,
            )
            .await?;
        if !finished.ok() {
            return Err(CapabilityError::Failed(format!(
                "the browser failed to screenshot {url:?}: {}",
                finished.tail()
            )));
        }
        let bytes = std::fs::read(output).map_err(|error| {
            CapabilityError::Failed(format!(
                "the browser reported success but wrote no screenshot at {output:?}: {error}"
            ))
        })?;
        if bytes.is_empty() {
            return Err(CapabilityError::Failed(format!(
                "the browser wrote an empty screenshot at {output:?}"
            )));
        }
        Ok(())
    }

    async fn launch(
        &self,
        extra: Vec<String>,
        url: &str,
    ) -> Result<process::Finished, CapabilityError> {
        // A profile per invocation is what keeps two Chromium launches independent; it also means
        // a scenario never inherits state from the one before it (the `render.rs` measurement).
        let profile = self.next_profile()?;
        let mut args: Vec<String> = vec![
            "--headless=new".to_string(),
            "--disable-gpu".to_string(),
            "--no-sandbox".to_string(),
            "--no-first-run".to_string(),
            "--disable-extensions".to_string(),
            "--hide-scrollbars".to_string(),
            "--disable-dev-shm-usage".to_string(),
            format!("--user-data-dir={}", profile.display()),
            // `--virtual-time-budget=0` never expires (the trap `render.rs` records), so the
            // per-test timeout is also the page's settling budget.
            format!("--virtual-time-budget={}", self.timeout.as_millis()),
        ];
        args.extend(extra);
        crate::browser::append_chrome_keychain_args(&mut args);
        args.push(url.to_string());
        let finished = run_bounded(&self.binary, &args, self.timeout).await;
        // Best effort: a profile that cannot be removed is scratch bytes in the job's emptyDir,
        // never a reason to fail a run that already produced its verdict.
        let _ = std::fs::remove_dir_all(&profile);
        finished
    }
}

/// The browser this process drives: `CHROME_BIN`, then the image's Chromium, then a developer
/// box's stock Chrome. A configured path that does not exist is not a browser; it falls through
/// to the candidates rather than failing the launch. `None` is the "no browser is installed"
/// refusal.
fn chrome_binary() -> Option<PathBuf> {
    std::env::var_os(CHROME_ENV)
        .map(PathBuf::from)
        .into_iter()
        .chain([
            PathBuf::from(CHROME_DEFAULT),
            PathBuf::from(CHROME_DEVELOPER),
        ])
        .find(|candidate| candidate.is_file())
}

/// One tool invocation bounded by the request's per-test ceiling, not by [`process::TOOL_TIMEOUT`]
/// (the captured range reaches 600 s).
async fn run_bounded(
    tool: &str,
    args: &[String],
    timeout: Duration,
) -> Result<process::Finished, CapabilityError> {
    let mut command = Command::new(tool);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    let child = command
        .spawn()
        .map_err(|source| CapabilityError::ToolMissing {
            tool: tool.to_string(),
            source,
        })?;
    let output = match tokio::time::timeout(timeout, child.wait_with_output()).await {
        Ok(Ok(output)) => output,
        Ok(Err(error)) => {
            return Err(CapabilityError::Failed(format!(
                "{tool} could not be waited on: {error}"
            )));
        }
        Err(_) => {
            return Err(CapabilityError::Failed(format!(
                "the browser exceeded its {} ms per-test ceiling",
                timeout.as_millis()
            )));
        }
    };
    Ok(process::Finished {
        status: output.status,
        stdout: output.stdout,
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    })
}

// ── executing a scenario ───────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
enum Status {
    Passed,
    Failed,
}

#[derive(serde::Serialize)]
struct StepResult {
    text: String,
    status: Status,
    detail: String,
}

#[derive(serde::Serialize)]
struct ScenarioResult {
    name: String,
    status: Status,
    steps: Vec<StepResult>,
    duration_ms: u64,
    /// The trace file's name in `out_dir`, when a failed scenario wrote one.
    #[serde(skip_serializing_if = "Option::is_none")]
    trace: Option<String>,
    /// Marks emitted by `I mark "<key>"` steps, in wall-clock seconds from the scenario start.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    marks: Vec<MarkResult>,
    /// The last URL the scenario loaded, so a failure screenshot shows what the test saw.
    #[serde(skip)]
    last_url: String,
    /// The scenario attempt's start offset from the feature video start, in seconds.
    #[serde(skip)]
    run_offset_seconds: f64,
}

#[derive(serde::Serialize)]
struct MarkResult {
    key: String,
    at_seconds: f64,
}

/// One mark aggregated across the feature run, against the feature video timeline.
#[derive(serde::Serialize)]
struct FeatureMark {
    scenario: String,
    key: String,
    at_seconds: f64,
}

struct CapturedFrame {
    path: PathBuf,
    at_seconds: f64,
}

/// Frames captured during a feature run, plus the work-directory slots for encoding them.
struct VideoRecorder {
    frames_dir: PathBuf,
    sequence_dir: PathBuf,
    frames: Vec<CapturedFrame>,
}

impl VideoRecorder {
    fn new(work_dir: &Path) -> Result<Self, CapabilityError> {
        let frames_dir = work_dir.join("gherkin-video-frames");
        let sequence_dir = work_dir.join("gherkin-video-sequence");
        for dir in [&frames_dir, &sequence_dir] {
            let _ = std::fs::remove_dir_all(dir);
            std::fs::create_dir_all(dir).map_err(|error| {
                CapabilityError::Failed(format!("cannot create {dir:?}: {error}"))
            })?;
        }
        Ok(Self {
            frames_dir,
            sequence_dir,
            frames: Vec::new(),
        })
    }

    async fn capture(&mut self, browser: &Browser, shared: &mut Shared, run_started: Instant) {
        let path = self
            .frames_dir
            .join(format!("frame-{:06}.png", self.frames.len()));
        let outcome = match shared.live(browser).await {
            Ok(live) => live.session.screenshot(&path).await,
            Err(error) => Err(error),
        };
        match outcome {
            Ok(()) => self.frames.push(CapturedFrame {
                path,
                at_seconds: round_seconds(run_started.elapsed().as_secs_f64()),
            }),
            Err(error) => tracing::warn!(
                path = %path.display(),
                "a video frame could not be captured: {error}"
            ),
        }
    }
}

async fn capture_frame(
    video: &mut Option<VideoRecorder>,
    browser: &Browser,
    shared: &mut Shared,
    run_started: Instant,
) {
    if let Some(video) = video.as_mut() {
        video.capture(browser, shared, run_started).await;
    }
}

/// Whether a step can change what the page shows, so its frame is captured before and after.
fn action_changes_page(action: &Action) -> bool {
    matches!(
        action,
        Action::Open(_)
            | Action::Click(_)
            | Action::Type { .. }
            | Action::Scroll(_)
            | Action::Hover(_)
            | Action::Upload { .. }
            | Action::Select { .. }
            | Action::SetViewport { .. }
            | Action::WaitForSelector { .. }
            | Action::WaitForText { .. }
    )
}

/// Expand the captured stills into a fixed-fps frame sequence by their timestamps and encode it.
async fn encode_video(
    recorder: &VideoRecorder,
    viewport: (u32, u32),
    out_dir: &Path,
) -> Result<(), CapabilityError> {
    if recorder.frames.is_empty() {
        return Err(CapabilityError::Failed(
            "video was requested but no frames were captured".to_string(),
        ));
    }
    if !process::available("ffmpeg") {
        return Err(CapabilityError::ToolMissing {
            tool: "ffmpeg".to_string(),
            source: std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "video output was requested but ffmpeg is not installed",
            ),
        });
    }
    // Timestamps are relative to the run start, so frame 0 also covers the time before the first
    // still was taken; the timeline and the aggregated marks share that same zero.
    let fps = f64::from(VIDEO_FPS);
    let mut slot = 0u64;
    for (index, frame) in recorder.frames.iter().enumerate() {
        let start = ((frame.at_seconds * fps).round() as u64).max(slot);
        let next_seconds = recorder
            .frames
            .get(index + 1)
            .map(|next| next.at_seconds)
            .unwrap_or(frame.at_seconds + 1.0 / fps);
        let end = ((next_seconds * fps).round() as u64).max(start + 1);
        for _ in start..end {
            let target = recorder.sequence_dir.join(format!("frame-{slot:05}.png"));
            std::fs::copy(&frame.path, &target).map_err(|error| {
                CapabilityError::Failed(format!(
                    "cannot write the video frame sequence at {target:?}: {error}"
                ))
            })?;
            slot += 1;
        }
    }
    let (width, height) = viewport;
    let output = out_dir.join("video.mp4");
    let pattern = recorder.sequence_dir.join("frame-%05d.png");
    let pattern_text = pattern.display().to_string();
    let output_text = output.display().to_string();
    let fps_text = VIDEO_FPS.to_string();
    let scale = format!("scale={width}:{height},setsar=1");
    let crf_text = VIDEO_CRF.to_string();
    let args: Vec<String> = vec![
        "-y".to_string(),
        "-hide_banner".to_string(),
        "-loglevel".to_string(),
        "error".to_string(),
        "-framerate".to_string(),
        fps_text.clone(),
        "-i".to_string(),
        pattern_text,
        "-vf".to_string(),
        scale,
        "-r".to_string(),
        fps_text,
        "-c:v".to_string(),
        "libx264".to_string(),
        "-preset".to_string(),
        "veryfast".to_string(),
        "-crf".to_string(),
        crf_text,
        "-pix_fmt".to_string(),
        "yuv420p".to_string(),
        "-movflags".to_string(),
        "+faststart".to_string(),
        output_text,
    ];
    let finished = process::run("ffmpeg", &args).await?;
    if !finished.ok() {
        return Err(CapabilityError::Failed(format!(
            "ffmpeg could not encode the feature video {output:?}: {}",
            finished.tail()
        )));
    }
    let bytes = std::fs::metadata(&output)
        .map(|meta| meta.len())
        .unwrap_or(0);
    if bytes == 0 {
        return Err(CapabilityError::Failed(format!(
            "ffmpeg reported success but wrote no video at {output:?}"
        )));
    }
    Ok(())
}

/// Round a wall-clock value to milliseconds, matching the mark report's precision.
fn round_seconds(seconds: f64) -> f64 {
    (seconds * 1000.0).round() / 1000.0
}

impl ScenarioResult {
    /// The scenario's own ceiling fired. Every step is reported failed: the browser was killed
    /// mid-run, so no step's outcome is a verdict.
    fn timed_out(scenario: &Scenario, target_url: &str, timeout: Duration) -> Self {
        let detail = format!(
            "the scenario exceeded its {} ms per-test ceiling",
            timeout.as_millis()
        );
        Self {
            name: scenario.name.clone(),
            status: Status::Failed,
            steps: scenario
                .steps
                .iter()
                .map(|step| StepResult {
                    text: step.text.clone(),
                    status: Status::Failed,
                    detail: detail.clone(),
                })
                .collect(),
            duration_ms: timeout.as_millis() as u64,
            trace: None,
            marks: Vec::new(),
            last_url: target_url.to_string(),
            run_offset_seconds: 0.0,
        }
    }
}

/// The trace document: the step list with each step's status, and the page the scenario ended on.
fn write_trace(output: &Path, result: &ScenarioResult) -> Result<(), String> {
    let document = json!({
        "scenario": &result.name,
        "status": result.status,
        "url": &result.last_url,
        "steps": &result.steps,
    });
    let body = serde_json::to_string_pretty(&document).map_err(|error| error.to_string())?;
    std::fs::write(output, body).map_err(|error| format!("{}: {error}", output.display()))
}

/// How much time each step may spend on its own CDP round trips beyond a declared wait bound.
const STEP_OVERHEAD_MS: u64 = 250;

/// The bound one step declares for itself, in milliseconds. A step that declares none (a click,
/// an assertion, a mark) adds 0: its work is covered by the per-test allowance.
fn step_bound_ms(action: &Action, default_wait_ms: u64) -> u64 {
    match action {
        Action::Open(_) => crate::browser::cdp::LOAD_TIMEOUT.as_millis() as u64,
        Action::WaitForSelector { timeout_ms, .. } | Action::WaitForText { timeout_ms, .. } => {
            timeout_ms.unwrap_or(default_wait_ms)
        }
        Action::PollHttp { timeout_ms, .. } => *timeout_ms,
        _ => 0,
    }
}

/// The longest one scenario attempt may run: the scenario's own step bounds (the navigation
/// bound, every wait's bound, every poll's bound) plus a per-step allowance, never less than the
/// request's per-test ceiling. A ceiling below the sum cancels a step before its own bound can
/// report, turning a slow wait into "the scenario exceeded its ceiling" (#4790).
fn scenario_ceiling(scenario: &Scenario, background: &[Step], per_test: Duration) -> Duration {
    let default_wait_ms = per_test.as_millis() as u64;
    let mut bounds_ms: u64 = 0;
    let mut steps: u64 = 0;
    for step in background.iter().chain(scenario.steps.iter()) {
        steps = steps.saturating_add(1);
        bounds_ms = bounds_ms.saturating_add(step_bound_ms(&step.action, default_wait_ms));
    }
    let ceiling_ms = bounds_ms
        .saturating_add(steps.saturating_mul(STEP_OVERHEAD_MS))
        .max(default_wait_ms);
    Duration::from_millis(ceiling_ms)
}

/// A failed scenario is re-run `retries` more times; the final attempt is the reported verdict.
#[allow(clippy::too_many_arguments)]
async fn run_with_retries(
    scenario: &Scenario,
    background: &[Step],
    target_url: &str,
    browser: &Browser,
    shared: &mut Shared,
    retries: u64,
    allow_network: bool,
    out_dir: &Path,
    video: &mut Option<VideoRecorder>,
    run_started: Instant,
) -> ScenarioResult {
    let mut attempt = 0;
    loop {
        // The scenario is the browser run now: the request's per-test ceiling bounds the whole
        // attempt, raised to the scenario's own step bounds so a wait is reported at its bound.
        let run_offset_seconds = round_seconds(run_started.elapsed().as_secs_f64());
        let ceiling = scenario_ceiling(scenario, background, browser.timeout);
        let result = match tokio::time::timeout(
            ceiling,
            run_scenario(
                scenario,
                background,
                target_url,
                browser,
                shared,
                allow_network,
                out_dir,
                video,
                run_started,
                run_offset_seconds,
            ),
        )
        .await
        {
            Ok(result) => result,
            Err(_) => ScenarioResult::timed_out(scenario, target_url, ceiling),
        };
        if result.status == Status::Passed || attempt >= retries {
            return result;
        }
        attempt += 1;
    }
}

#[allow(clippy::too_many_arguments)]
async fn run_scenario(
    scenario: &Scenario,
    background: &[Step],
    target_url: &str,
    browser: &Browser,
    shared: &mut Shared,
    allow_network: bool,
    out_dir: &Path,
    video: &mut Option<VideoRecorder>,
    run_started: Instant,
    run_offset_seconds: f64,
) -> ScenarioResult {
    let started = Instant::now();
    let mut steps = Vec::with_capacity(background.len() + scenario.steps.len());
    let mut page = Page::new(target_url, browser.timeout);
    let mut marks = Vec::new();
    let mut variables: poll::Variables = poll::Variables::new();
    let mut last_poll_body: Option<String> = None;
    let mut last_document_body: Option<String> = None;
    capture_frame(video, browser, shared, run_started).await;

    for step in background.iter().chain(scenario.steps.iter()) {
        let capture_around = video.is_some() && action_changes_page(&step.action);
        if capture_around {
            capture_frame(video, browser, shared, run_started).await;
        }
        let result = match &step.action {
            Action::Open(url) => match crate::browser::poll::interpolate(url, &variables) {
                Err(error) => StepResult {
                    text: step.text.clone(),
                    status: Status::Failed,
                    detail: error.to_string(),
                },
                Ok(resolved) => {
                    match check_url("navigation step", &resolved, allow_network, Some(step.line)) {
                        Err(error) => StepResult {
                            text: step.text.clone(),
                            status: Status::Failed,
                            detail: error.to_string(),
                        },
                        Ok(()) => match page.navigate(browser, shared, &resolved).await {
                            Ok(()) => StepResult {
                                text: step.text.clone(),
                                status: Status::Passed,
                                detail: format!("loaded {resolved}"),
                            },
                            Err(error) => StepResult {
                                text: step.text.clone(),
                                status: Status::Failed,
                                detail: load_failure(&error),
                            },
                        },
                    }
                }
            },
            Action::Click(selector) => {
                let outcome = page.click(browser, shared, selector).await;
                interaction(
                    &step.text,
                    format!("clicked {:?}", selector.text()),
                    outcome,
                )
            }
            Action::Type { selector, text } => {
                let outcome = page.type_text(browser, shared, selector, text).await;
                // Never echo the typed text: a real feature types passwords through this step.
                interaction(
                    &step.text,
                    format!(
                        "typed {} characters into {:?}",
                        text.chars().count(),
                        selector.text()
                    ),
                    outcome,
                )
            }
            Action::Scroll(dy) => {
                let outcome = page.scroll(browser, shared, *dy).await;
                interaction(&step.text, format!("scrolled by {dy} px"), outcome)
            }
            Action::Hover(selector) => {
                let outcome = page.hover(browser, shared, selector).await;
                interaction(
                    &step.text,
                    format!("hovered {:?}", selector.text()),
                    outcome,
                )
            }
            Action::Upload { selector, path } => {
                let outcome = page.upload(browser, shared, selector, path).await;
                interaction(
                    &step.text,
                    format!("uploaded {path:?} into {:?}", selector.text()),
                    outcome,
                )
            }
            Action::Select { selector, value } => {
                let outcome = page.select(browser, shared, selector, value).await;
                interaction(
                    &step.text,
                    format!("selected {value:?} in {:?}", selector.text()),
                    outcome,
                )
            }
            Action::SetViewport { width, height } => {
                let outcome = page.set_viewport(browser, shared, *width, *height).await;
                interaction(&step.text, format!("viewport {width}x{height}"), outcome)
            }
            Action::WaitForSelector {
                selector,
                timeout_ms,
            } => {
                let outcome = page
                    .wait_for_selector(browser, shared, selector, *timeout_ms)
                    .await;
                interaction(
                    &step.text,
                    format!("matched {:?}", selector.text()),
                    outcome,
                )
            }
            Action::WaitForText { text, timeout_ms } => {
                let outcome = page.wait_for_text(browser, shared, text, *timeout_ms).await;
                interaction(&step.text, format!("found {text:?}"), outcome)
            }
            Action::Mark(key) => {
                let at_seconds = round_seconds(started.elapsed().as_secs_f64());
                marks.push(MarkResult {
                    key: key.clone(),
                    at_seconds,
                });
                StepResult {
                    text: step.text.clone(),
                    status: Status::Passed,
                    detail: format!("marked {key:?} at {at_seconds}s"),
                }
            }
            Action::PollHttp {
                url,
                until_text,
                until_jsonpath,
                interval_ms,
                timeout_ms,
            } => {
                let outcome = match crate::browser::poll::interpolate(url, &variables) {
                    Err(error) => Err(error),
                    Ok(resolved) => {
                        let policy = poll::NetworkPolicy::from_flags(allow_network, false);
                        let request = poll::PollRequest {
                            url: &resolved,
                            until_jsonpath: until_jsonpath.as_deref(),
                            until_text: until_text.as_deref(),
                            interval_ms: *interval_ms,
                            timeout_ms: *timeout_ms,
                        };
                        poll::poll_http(&request, &policy).await
                    }
                };
                match outcome {
                    Ok(outcome) => {
                        let detail = format!(
                            "polled {} (HTTP {}, {} attempt(s))",
                            outcome.url, outcome.status, outcome.attempts
                        );
                        last_poll_body = Some(outcome.body);
                        StepResult {
                            text: step.text.clone(),
                            status: Status::Passed,
                            detail,
                        }
                    }
                    Err(error) => StepResult {
                        text: step.text.clone(),
                        status: Status::Failed,
                        detail: error.to_string(),
                    },
                }
            }
            Action::ExtractRegex { pattern, variable } => {
                let source = last_document_body.as_deref().or(last_poll_body.as_deref());
                match source {
                    None => StepResult {
                        text: step.text.clone(),
                        status: Status::Failed,
                        detail: "extract_regex: no poll response or captured document is available"
                            .to_string(),
                    },
                    Some(body) => match poll::extract_regex(body, pattern, None) {
                        Ok(value) => {
                            variables.insert(variable.clone(), value);
                            StepResult {
                                text: step.text.clone(),
                                status: Status::Passed,
                                detail: format!("bound variable {variable:?}"),
                            }
                        }
                        Err(error) => StepResult {
                            text: step.text.clone(),
                            status: Status::Failed,
                            detail: error.to_string(),
                        },
                    },
                }
            }
            Action::CaptureDocument { name } => match page.dom(browser, shared).await {
                Err(error) => StepResult {
                    text: step.text.clone(),
                    status: Status::Failed,
                    detail: load_failure(&error),
                },
                Ok(html) => {
                    let html = html.to_string();
                    match poll::write_capture(name, &html, out_dir) {
                        Ok(document) => {
                            last_document_body = Some(html);
                            StepResult {
                                text: step.text.clone(),
                                status: Status::Passed,
                                detail: format!(
                                    "captured {} ({} bytes)",
                                    document.file, document.bytes
                                ),
                            }
                        }
                        Err(error) => StepResult {
                            text: step.text.clone(),
                            status: Status::Failed,
                            detail: error.to_string(),
                        },
                    }
                }
            },
            Action::Assert(assertion) => match assertion {
                Assertion::Has(selector) if selector.is_accessible() => {
                    match page.selector_count(browser, shared, selector).await {
                        Ok(0) => StepResult {
                            text: step.text.clone(),
                            status: Status::Failed,
                            detail: format!("no element matches {}", selector.text()),
                        },
                        Ok(1) => StepResult {
                            text: step.text.clone(),
                            status: Status::Passed,
                            detail: "ok".to_string(),
                        },
                        Ok(count) => StepResult {
                            text: step.text.clone(),
                            status: Status::Failed,
                            detail: format!(
                                "{}: {} elements matched {}",
                                code::SELECTOR_AMBIGUOUS,
                                count,
                                selector.text()
                            ),
                        },
                        Err(error) => StepResult {
                            text: step.text.clone(),
                            status: Status::Failed,
                            detail: load_failure(&error),
                        },
                    }
                }
                Assertion::HasNot(selector) if selector.is_accessible() => {
                    match page.selector_count(browser, shared, selector).await {
                        Ok(0) => StepResult {
                            text: step.text.clone(),
                            status: Status::Passed,
                            detail: "ok".to_string(),
                        },
                        Ok(count) => StepResult {
                            text: step.text.clone(),
                            status: Status::Failed,
                            detail: format!(
                                "an element matches {} ({count} matched)",
                                selector.text()
                            ),
                        },
                        Err(error) => StepResult {
                            text: step.text.clone(),
                            status: Status::Failed,
                            detail: load_failure(&error),
                        },
                    }
                }
                _ => match page.dom(browser, shared).await {
                    Ok(dom) => evaluate(&step.text, assertion, dom),
                    Err(error) => StepResult {
                        text: step.text.clone(),
                        status: Status::Failed,
                        detail: load_failure(&error),
                    },
                },
            },
        };
        if capture_around {
            capture_frame(video, browser, shared, run_started).await;
        }
        steps.push(result);
    }
    capture_frame(video, browser, shared, run_started).await;

    let failed = steps.iter().any(|step| step.status == Status::Failed);
    ScenarioResult {
        name: scenario.name.clone(),
        status: if failed {
            Status::Failed
        } else {
            Status::Passed
        },
        steps,
        duration_ms: started.elapsed().as_millis() as u64,
        trace: None,
        marks,
        last_url: page.target_url,
        run_offset_seconds,
    }
}

fn interaction(text: &str, detail: String, outcome: Result<(), CapabilityError>) -> StepResult {
    match outcome {
        Ok(()) => StepResult {
            text: text.to_string(),
            status: Status::Passed,
            detail,
        },
        Err(error) => StepResult {
            text: text.to_string(),
            status: Status::Failed,
            detail: error.to_string(),
        },
    }
}

// ── the page under test ────────────────────────────────────────────────────────────────────

/// One feature's shared browser context: one child process, one CDP session and one profile,
/// reused by every scenario so cookies and localStorage persist across scenarios.
struct Shared {
    live: Option<Live>,
    /// Why the browser could not be started.
    unavailable: Option<String>,
    /// The sealed session applied once before the first scenario.
    session: Option<StorageState>,
    /// The sealed login driven once before the first scenario.
    login: Option<LoginDoc>,
}

impl Shared {
    fn new(session: Option<StorageState>, login: Option<LoginDoc>) -> Self {
        Self {
            live: None,
            unavailable: None,
            session,
            login,
        }
    }

    fn needs_prepare(&self) -> bool {
        self.session.is_some() || self.login.is_some()
    }

    async fn live(&mut self, browser: &Browser) -> Result<&mut Live, CapabilityError> {
        if let Some(reason) = &self.unavailable {
            return Err(CapabilityError::Failed(reason.clone()));
        }
        if self.live.is_none() {
            match Live::launch(browser).await {
                Ok(live) => self.live = Some(live),
                Err(error) => {
                    self.unavailable = Some(error.to_string());
                    return Err(error);
                }
            }
        }
        Ok(self.live.as_mut().expect("the session was just launched"))
    }

    /// Launch the shared browser and apply the sealed session and login to it once.
    async fn prepare(&mut self, browser: &Browser) -> Result<(), CapabilityError> {
        let session = self.session.take();
        let login = self.login.take();
        let live = self.live(browser).await?;
        if let Some(session) = &session {
            session.apply(&mut live.session).await?;
        }
        if let Some(login) = &login {
            login.drive(&mut live.session).await?;
        }
        Ok(())
    }
}

/// One scenario's page state within the shared browser context.
struct Page {
    /// The page the scenario last asked for; `target_url` until a navigation step names another.
    target_url: String,
    loaded: bool,
    /// The reason the current page could not be loaded; cleared by a new navigation step.
    load_error: Option<String>,
    /// The dump taken after the last step that changed the page.
    dom: Option<String>,
    /// The default wait bound for `wait_for` steps.
    timeout: Duration,
}

impl Page {
    fn new(target_url: &str, timeout: Duration) -> Self {
        Self {
            target_url: target_url.to_string(),
            loaded: false,
            load_error: None,
            dom: None,
            timeout,
        }
    }

    async fn navigate(
        &mut self,
        browser: &Browser,
        shared: &mut Shared,
        url: &str,
    ) -> Result<(), CapabilityError> {
        self.target_url = url.to_string();
        self.loaded = true;
        self.load_error = None;
        self.dom = None;
        shared.unavailable = None;
        let outcome = match shared.live(browser).await {
            Ok(live) => live.session.navigate(url).await,
            Err(error) => Err(error),
        };
        self.load_error = outcome.as_ref().err().map(|error| error.to_string());
        outcome
    }

    async fn ensure_loaded(
        &mut self,
        browser: &Browser,
        shared: &mut Shared,
    ) -> Result<(), CapabilityError> {
        if let Some(reason) = &self.load_error {
            return Err(CapabilityError::Failed(reason.clone()));
        }
        if !self.loaded {
            let url = self.target_url.clone();
            self.navigate(browser, shared, &url).await?;
        }
        Ok(())
    }

    /// The live DOM for this batch. A dump is taken once per change; every assertion after the
    /// same change reads it, which is what makes the outcome independent of how many assertions a
    /// scenario writes.
    async fn dom(
        &mut self,
        browser: &Browser,
        shared: &mut Shared,
    ) -> Result<&str, CapabilityError> {
        if self.dom.is_none() {
            self.ensure_loaded(browser, shared).await?;
            let dump = {
                let live = shared.live(browser).await?;
                live.session.dump_dom().await?
            };
            self.dom = Some(dump);
        }
        Ok(self.dom.as_deref().expect("the dump was just taken"))
    }

    async fn click(
        &mut self,
        browser: &Browser,
        shared: &mut Shared,
        selector: &Selector,
    ) -> Result<(), CapabilityError> {
        self.ensure_loaded(browser, shared).await?;
        self.dom = None;
        let live = shared.live(browser).await?;
        let css = selector.resolve(&mut live.session, "click").await?;
        live.session.click(&css).await
    }

    async fn type_text(
        &mut self,
        browser: &Browser,
        shared: &mut Shared,
        selector: &Selector,
        text: &str,
    ) -> Result<(), CapabilityError> {
        self.ensure_loaded(browser, shared).await?;
        self.dom = None;
        let live = shared.live(browser).await?;
        let css = selector.resolve(&mut live.session, "type").await?;
        live.session.type_text(&css, text).await
    }

    async fn scroll(
        &mut self,
        browser: &Browser,
        shared: &mut Shared,
        dy: i64,
    ) -> Result<(), CapabilityError> {
        self.ensure_loaded(browser, shared).await?;
        self.dom = None;
        shared.live(browser).await?.session.scroll(dy).await
    }

    async fn hover(
        &mut self,
        browser: &Browser,
        shared: &mut Shared,
        selector: &Selector,
    ) -> Result<(), CapabilityError> {
        self.ensure_loaded(browser, shared).await?;
        self.dom = None;
        let live = shared.live(browser).await?;
        let css = selector.resolve(&mut live.session, "hover").await?;
        live.session.hover(&css).await
    }

    async fn upload(
        &mut self,
        browser: &Browser,
        shared: &mut Shared,
        selector: &Selector,
        path: &str,
    ) -> Result<(), CapabilityError> {
        self.ensure_loaded(browser, shared).await?;
        self.dom = None;
        let live = shared.live(browser).await?;
        let css = selector.resolve(&mut live.session, "upload").await?;
        live.session.upload(&css, Path::new(path)).await
    }

    async fn select(
        &mut self,
        browser: &Browser,
        shared: &mut Shared,
        selector: &Selector,
        value: &str,
    ) -> Result<(), CapabilityError> {
        self.ensure_loaded(browser, shared).await?;
        self.dom = None;
        let live = shared.live(browser).await?;
        let css = selector.resolve(&mut live.session, "select").await?;
        select_option(&mut live.session, &css, value).await
    }

    async fn set_viewport(
        &mut self,
        browser: &Browser,
        shared: &mut Shared,
        width: u32,
        height: u32,
    ) -> Result<(), CapabilityError> {
        let live = shared.live(browser).await?;
        live.session
            .call(
                "Emulation.setDeviceMetricsOverride",
                json!({
                    "width": width,
                    "height": height,
                    "deviceScaleFactor": 1,
                    "mobile": false,
                }),
            )
            .await
            .map(|_| ())
    }

    async fn selector_count(
        &mut self,
        browser: &Browser,
        shared: &mut Shared,
        selector: &Selector,
    ) -> Result<usize, CapabilityError> {
        self.ensure_loaded(browser, shared).await?;
        let live = shared.live(browser).await?;
        selector.count(&mut live.session, "assertion").await
    }

    async fn wait_for_selector(
        &mut self,
        browser: &Browser,
        shared: &mut Shared,
        selector: &Selector,
        timeout_ms: Option<u64>,
    ) -> Result<(), CapabilityError> {
        self.ensure_loaded(browser, shared).await?;
        let timeout = Duration::from_millis(timeout_ms.unwrap_or(self.timeout.as_millis() as u64));
        let end = Instant::now() + timeout;
        let timed_out = || {
            CapabilityError::Failed(format!(
                "wait_for: no element matched {:?} within {} ms",
                selector.text(),
                timeout.as_millis()
            ))
        };
        loop {
            // Each CDP evaluate is bounded by the step's own remaining bound, not TOOL_TIMEOUT:
            // a wedged renderer fails this wait at its bound instead of the scenario ceiling.
            let budget = end
                .saturating_duration_since(Instant::now())
                .max(Duration::from_millis(50));
            let count = {
                let live = shared.live(browser).await?;
                match tokio::time::timeout(budget, selector.count(&mut live.session, "wait_for"))
                    .await
                {
                    Ok(result) => result?,
                    Err(_) => return Err(timed_out()),
                }
            };
            if count == 1 || (count > 0 && !selector.is_accessible()) {
                return Ok(());
            }
            if count > 1 && selector.is_accessible() {
                return Err(CapabilityError::refused(
                    code::SELECTOR_AMBIGUOUS,
                    format!(
                        "wait_for: the locator matched {count} elements; use a more specific \
                         locator"
                    ),
                ));
            }
            if Instant::now() >= end {
                return Err(timed_out());
            }
            let remaining = end.saturating_duration_since(Instant::now());
            tokio::time::sleep(remaining.min(Duration::from_millis(50))).await;
        }
    }

    async fn wait_for_text(
        &mut self,
        browser: &Browser,
        shared: &mut Shared,
        text: &str,
        timeout_ms: Option<u64>,
    ) -> Result<(), CapabilityError> {
        self.ensure_loaded(browser, shared).await?;
        let timeout = Duration::from_millis(timeout_ms.unwrap_or(self.timeout.as_millis() as u64));
        let script = format!(
            "(() => {{ const body = document.body ? (document.body.innerText || '') : ''; return body.toLowerCase().includes({}.toLowerCase()); }})()",
            js_string_literal(text)
        );
        let end = Instant::now() + timeout;
        let timed_out = || {
            CapabilityError::Failed(format!(
                "wait_for: the page did not contain {text:?} within {} ms",
                timeout.as_millis()
            ))
        };
        loop {
            // Each CDP evaluate is bounded by the step's own remaining bound, not TOOL_TIMEOUT.
            let budget = end
                .saturating_duration_since(Instant::now())
                .max(Duration::from_millis(50));
            let live = shared.live(browser).await?;
            match tokio::time::timeout(budget, live.session.evaluate(&script, "wait_for_text"))
                .await
            {
                Ok(Ok(value)) if value.as_bool() == Some(true) => return Ok(()),
                Ok(_) => {}
                Err(_) => return Err(timed_out()),
            }
            if Instant::now() >= end {
                return Err(timed_out());
            }
            let remaining = end.saturating_duration_since(Instant::now());
            tokio::time::sleep(remaining.min(Duration::from_millis(50))).await;
        }
    }
}

fn js_string_literal(text: &str) -> String {
    serde_json::to_string(text).unwrap_or_else(|_| "\"\"".to_string())
}

async fn select_option(
    session: &mut Session,
    css: &str,
    value: &str,
) -> Result<(), CapabilityError> {
    let script = format!(
        r#"(() => {{
  const el = document.querySelector({selector});
  if (!el || !el.options) return false;
  const wanted = {value};
  const options = Array.from(el.options);
  const norm = (s) => (s || '').trim().toLowerCase();
  const match =
    options.find((option) => option.value === wanted) ||
    options.find((option) => norm(option.label || option.textContent) === norm(wanted)) ||
    options.find((option) => norm(option.label || option.textContent).includes(norm(wanted)));
  if (!match) return false;
  el.value = match.value;
  el.dispatchEvent(new Event('input', {{ bubbles: true }}));
  el.dispatchEvent(new Event('change', {{ bubbles: true }}));
  return true;
}})()"#,
        selector = js_string_literal(css),
        value = js_string_literal(value),
    );
    let selected = session.evaluate(&script, "select").await?;
    if selected.as_bool() != Some(true) {
        return Err(CapabilityError::Failed(format!(
            "select: no option {value:?} matched in element {css:?}"
        )));
    }
    Ok(())
}

// ── the sealed session and login documents ────────────────────────────────────────────────

/// A validated Playwright `storageState` payload. Never derived `Debug`; no error prints a value.
struct StorageState {
    cookies: Vec<Value>,
    origins: Vec<(String, Vec<(String, String)>)>,
}

impl StorageState {
    fn load(work_dir: &Path, name: &str) -> Result<Self, CapabilityError> {
        let path = process::resolve_input(work_dir, name).map_err(|error| {
            CapabilityError::refused(
                code::SESSION_UNREADABLE,
                format!("the session document is not in the job's work directory: {error}"),
            )
        })?;
        let bytes = std::fs::read(&path).map_err(|error| {
            CapabilityError::refused(
                code::SESSION_UNREADABLE,
                format!("the session document could not be read: {error}"),
            )
        })?;
        let _ = std::fs::remove_file(&path);
        let value: Value = serde_json::from_slice(&bytes).map_err(|error| {
            CapabilityError::refused(
                code::SESSION_MALFORMED,
                format!("the session document is not JSON: {error}"),
            )
        })?;
        Self::parse(&value)
    }

    fn malformed(message: impl Into<String>) -> CapabilityError {
        CapabilityError::refused(code::SESSION_MALFORMED, message)
    }

    fn parse(value: &Value) -> Result<Self, CapabilityError> {
        let map = value
            .as_object()
            .ok_or_else(|| Self::malformed("the session document must be a JSON object"))?;
        for key in map.keys() {
            if !matches!(key.as_str(), "cookies" | "origins") {
                return Err(Self::malformed(format!(
                    "unknown session document field {key:?}"
                )));
            }
        }
        let origins = match map.get("origins") {
            None | Some(Value::Null) => Vec::new(),
            Some(Value::Array(items)) => {
                let mut out = Vec::new();
                for (index, item) in items.iter().enumerate() {
                    let object = item.as_object().ok_or_else(|| {
                        Self::malformed(format!("origin {index} must be a JSON object"))
                    })?;
                    for key in object.keys() {
                        if !matches!(key.as_str(), "origin" | "localStorage") {
                            return Err(Self::malformed(format!(
                                "unknown origin field {key:?} in origin {index}"
                            )));
                        }
                    }
                    let origin = match object.get("origin") {
                        Some(Value::String(origin)) if !origin.is_empty() => origin.clone(),
                        Some(Value::String(_)) => {
                            return Err(Self::malformed(format!(
                                "origin {index} must not be empty"
                            )));
                        }
                        _ => {
                            return Err(Self::malformed(format!("origin {index} has no origin")));
                        }
                    };
                    if !origin.starts_with("http://") && !origin.starts_with("https://") {
                        return Err(Self::malformed(format!(
                            "origin {index} must be an http(s) origin"
                        )));
                    }
                    let mut entries = Vec::new();
                    match object.get("localStorage") {
                        None | Some(Value::Null) => {}
                        Some(Value::Array(list)) => {
                            for (entry_index, entry) in list.iter().enumerate() {
                                let item = entry.as_object().ok_or_else(|| {
                                    Self::malformed(format!(
                                        "origin {index} localStorage entry {entry_index} must be \
                                         an object"
                                    ))
                                })?;
                                for key in item.keys() {
                                    if !matches!(key.as_str(), "name" | "value") {
                                        return Err(Self::malformed(format!(
                                            "unknown localStorage field {key:?} in origin {index} \
                                             entry {entry_index}"
                                        )));
                                    }
                                }
                                let name = match item.get("name") {
                                    Some(Value::String(name)) => name.clone(),
                                    _ => {
                                        return Err(Self::malformed(format!(
                                            "origin {index} localStorage entry {entry_index} has \
                                             no name"
                                        )));
                                    }
                                };
                                let value = match item.get("value") {
                                    Some(Value::String(value)) => value.clone(),
                                    _ => {
                                        return Err(Self::malformed(format!(
                                            "origin {index} localStorage entry {entry_index} has \
                                             no value"
                                        )));
                                    }
                                };
                                entries.push((name, value));
                            }
                        }
                        Some(_) => {
                            return Err(Self::malformed(format!(
                                "origin {index}: localStorage must be a list"
                            )));
                        }
                    }
                    out.push((origin, entries));
                }
                out
            }
            Some(_) => return Err(Self::malformed("origins must be a list")),
        };
        let cookies = match map.get("cookies") {
            None | Some(Value::Null) => Vec::new(),
            Some(Value::Array(items)) => {
                let mut out = Vec::new();
                for (index, item) in items.iter().enumerate() {
                    out.push(Self::cookie(index, item)?);
                }
                out
            }
            Some(_) => return Err(Self::malformed("cookies must be a list")),
        };
        if cookies.is_empty() && origins.is_empty() {
            return Err(Self::malformed("the session document carries no cookies"));
        }
        Ok(Self { cookies, origins })
    }

    fn cookie(index: usize, value: &Value) -> Result<Value, CapabilityError> {
        let map = value
            .as_object()
            .ok_or_else(|| Self::malformed(format!("cookie {index} must be a JSON object")))?;
        for key in map.keys() {
            if !matches!(
                key.as_str(),
                "name"
                    | "value"
                    | "domain"
                    | "url"
                    | "path"
                    | "expires"
                    | "httpOnly"
                    | "secure"
                    | "sameSite"
            ) {
                return Err(Self::malformed(format!(
                    "unknown cookie field {key:?} in cookie {index}"
                )));
            }
        }
        let text = |key: &str| -> Result<Option<String>, CapabilityError> {
            match map.get(key) {
                None | Some(Value::Null) => Ok(None),
                Some(Value::String(text)) => Ok(Some(text.clone())),
                Some(_) => Err(Self::malformed(format!(
                    "cookie {index}: {key} must be a string"
                ))),
            }
        };
        let name = text("name")?
            .filter(|name| !name.is_empty())
            .ok_or_else(|| Self::malformed(format!("cookie {index} has no name")))?;
        let value = text("value")?
            .ok_or_else(|| Self::malformed(format!("cookie {index} has no value")))?;
        let domain = text("domain")?;
        let url = text("url")?;
        if domain.is_none() && url.is_none() {
            return Err(Self::malformed(format!(
                "cookie {index} names neither a domain nor a url"
            )));
        }
        if domain.is_some() && url.is_some() {
            return Err(Self::malformed(format!(
                "cookie {index} names both a domain and a url"
            )));
        }
        let path = text("path")?.unwrap_or_else(|| "/".to_string());
        let expires = match map.get("expires").filter(|value| !value.is_null()) {
            None => now_secs() + 3600,
            Some(value) => {
                let expires = value.as_f64().ok_or_else(|| {
                    Self::malformed(format!("cookie {index}: expires must be a number"))
                })?;
                if expires > 0.0 {
                    expires as i64
                } else {
                    now_secs() + 3600
                }
            }
        };
        let flag = |key: &str| -> Result<bool, CapabilityError> {
            match map.get(key) {
                None | Some(Value::Null) => Ok(false),
                Some(Value::Bool(flag)) => Ok(*flag),
                Some(_) => Err(Self::malformed(format!(
                    "cookie {index}: {key} must be a boolean"
                ))),
            }
        };
        let http_only = flag("httpOnly")?;
        let secure = flag("secure")?;
        let same_site = match text("sameSite")? {
            None => None,
            Some(site) if matches!(site.as_str(), "Strict" | "Lax" | "None") => Some(site),
            Some(_) => {
                return Err(Self::malformed(format!(
                    "cookie {index}: sameSite must be \"Strict\", \"Lax\" or \"None\""
                )));
            }
        };
        let mut object = Map::new();
        object.insert("name".to_string(), json!(name));
        object.insert("value".to_string(), json!(value));
        object.insert("path".to_string(), json!(path));
        object.insert("httpOnly".to_string(), json!(http_only));
        object.insert("secure".to_string(), json!(secure));
        if let Some(domain) = domain {
            object.insert("domain".to_string(), json!(domain));
        }
        if let Some(url) = url {
            object.insert("url".to_string(), json!(url));
        }
        if let Some(site) = same_site {
            object.insert("sameSite".to_string(), json!(site));
        }
        object.insert("expires".to_string(), json!(expires));
        Ok(Value::Object(object))
    }

    async fn apply(&self, session: &mut Session) -> Result<(), CapabilityError> {
        if !self.cookies.is_empty() {
            session
                .call("Storage.setCookies", json!({"cookies": &self.cookies}))
                .await
                .map_err(session_unapplied)?;
        }
        for (origin, entries) in &self.origins {
            session.navigate(origin).await.map_err(session_unapplied)?;
            if entries.is_empty() {
                continue;
            }
            let entries = serde_json::to_string(entries).map_err(|_| {
                CapabilityError::refused(
                    code::SESSION_UNAPPLIED,
                    "the session origins could not be serialised",
                )
            })?;
            let script = format!(
                "(() => {{ const entries = {entries}; for (const [name, value] of entries) {{ localStorage.setItem(name, value); }} return true; }})()"
            );
            session
                .evaluate(&script, "session")
                .await
                .map_err(session_unapplied)?;
        }
        Ok(())
    }
}

fn session_unapplied(_error: CapabilityError) -> CapabilityError {
    CapabilityError::refused(
        code::SESSION_UNAPPLIED,
        "the browser could not apply the session document",
    )
}

fn now_secs() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs() as i64)
        .unwrap_or(0)
}

const LOGIN_DEFAULT_TIMEOUT_MS: u64 = 30_000;
const LOGIN_MAX_TIMEOUT_MS: u64 = 120_000;
/// The cap on an `otp.wait_ms` declaration, matching `record_browser`'s login schema.
const LOGIN_OTP_WAIT_MAX_MS: u64 = 600_000;

/// A validated automated one-time-code challenge. Implements no `Debug`; neither the sealed TOTP
/// secret nor a generated code ever enters an error, log line or result.
struct Otp {
    otp_selector: String,
    /// `None` when the challenge form submits itself once the code is complete.
    submit_selector: Option<String>,
    /// The sealed Base32 RFC 4648 TOTP secret, validated at parse and read at submit time.
    totp_secret: String,
}

impl Otp {
    /// Validate the strict challenge shape and refuse a challenge that needs a human answer.
    fn parse(value: &Value) -> Result<Self, CapabilityError> {
        let Some(map) = value.as_object() else {
            return Err(CapabilityError::refused(
                code::LOGIN_OTP,
                "the login declares an interactive otp challenge; media.run_gherkin only answers \
                 a TOTP challenge carrying otp.totp_secret",
            ));
        };
        for key in map.keys() {
            if !matches!(
                key.as_str(),
                "otp_selector" | "submit_selector" | "wait_ms" | "totp_secret"
            ) {
                return Err(LoginDoc::malformed(format!(
                    "unknown login.otp field {key:?}"
                )));
            }
        }
        let secret = map.get("totp_secret").filter(|value| !value.is_null());
        if secret.is_none() {
            return Err(CapabilityError::refused(
                code::LOGIN_OTP,
                "the login declares an interactive otp challenge; media.run_gherkin does not \
                 answer human-answered otp challenges (supply otp.totp_secret for a TOTP login)",
            ));
        }
        let otp_selector = match map.get("otp_selector") {
            Some(Value::String(text)) if !text.is_empty() => text.clone(),
            Some(Value::String(_)) => {
                return Err(LoginDoc::malformed(
                    "login.otp.otp_selector must not be empty",
                ));
            }
            None | Some(Value::Null) => {
                return Err(LoginDoc::malformed("login.otp.otp_selector is required"));
            }
            Some(_) => {
                return Err(LoginDoc::malformed(
                    "login.otp.otp_selector must be a string",
                ));
            }
        };
        let submit_selector = match map.get("submit_selector") {
            None | Some(Value::Null) => None,
            Some(Value::String(text)) if !text.is_empty() => Some(text.clone()),
            Some(_) => {
                return Err(LoginDoc::malformed(
                    "login.otp.submit_selector must be a non-empty string when present",
                ));
            }
        };
        let totp_secret = match secret.expect("presence checked above") {
            Value::String(text) => {
                // Validate the secret through the shared RFC 4648 base32 decoder; a refusal names
                // the field and never echoes the value.
                super::record::totp_code_at(text, 0).map_err(|_| {
                    LoginDoc::malformed(
                        "login.otp.totp_secret must be a non-empty RFC 4648 base32 secret",
                    )
                })?;
                text.clone()
            }
            _ => {
                return Err(LoginDoc::malformed(
                    "login.otp.totp_secret must be a base32 string",
                ));
            }
        };
        if let Some(wait_ms) = map.get("wait_ms").filter(|value| !value.is_null()) {
            let valid = wait_ms
                .as_u64()
                .is_some_and(|ms| (1..=LOGIN_OTP_WAIT_MAX_MS).contains(&ms));
            if !valid {
                return Err(LoginDoc::malformed(format!(
                    "login.otp.wait_ms must be an integer in [1, {LOGIN_OTP_WAIT_MAX_MS}]"
                )));
            }
        }
        Ok(Self {
            otp_selector,
            submit_selector,
            totp_secret,
        })
    }
}

/// A validated interactive login: the site, the credentials and the selectors. Implements no
/// `Debug`; no error, log or result ever prints the username, password, TOTP secret or code.
struct LoginDoc {
    url: String,
    username: String,
    password: String,
    username_selector: String,
    password_selector: String,
    submit_selector: String,
    success_selector: Option<String>,
    otp: Option<Otp>,
    timeout: Duration,
}

impl LoginDoc {
    fn load(work_dir: &Path, name: &str) -> Result<Self, CapabilityError> {
        let path = process::resolve_input(work_dir, name).map_err(|error| {
            CapabilityError::refused(
                code::LOGIN_UNREADABLE,
                format!("the login document is not in the job's work directory: {error}"),
            )
        })?;
        let bytes = std::fs::read(&path).map_err(|error| {
            CapabilityError::refused(
                code::LOGIN_UNREADABLE,
                format!("the login document could not be read: {error}"),
            )
        })?;
        let _ = std::fs::remove_file(&path);
        let value: Value = serde_json::from_slice(&bytes).map_err(|error| {
            CapabilityError::refused(
                code::LOGIN_MALFORMED,
                format!("the login document is not JSON: {error}"),
            )
        })?;
        Self::parse(&value)
    }

    fn malformed(message: impl Into<String>) -> CapabilityError {
        CapabilityError::refused(code::LOGIN_MALFORMED, message)
    }

    fn parse(value: &Value) -> Result<Self, CapabilityError> {
        let map = value
            .as_object()
            .ok_or_else(|| Self::malformed("the login document must be a JSON object"))?;
        for key in map.keys() {
            if !matches!(
                key.as_str(),
                "url"
                    | "username"
                    | "password"
                    | "username_selector"
                    | "password_selector"
                    | "submit_selector"
                    | "success_selector"
                    | "timeout_ms"
                    | "otp"
            ) {
                return Err(Self::malformed(format!(
                    "unknown login document field {key:?}"
                )));
            }
        }
        let otp = match map.get("otp").filter(|value| !value.is_null()) {
            None => None,
            Some(value) => Some(Otp::parse(value)?),
        };
        let required = |key: &str| -> Result<String, CapabilityError> {
            match map.get(key) {
                Some(Value::String(text)) if !text.is_empty() => Ok(text.clone()),
                Some(Value::String(_)) => Err(Self::malformed(format!("{key} must not be empty"))),
                None | Some(Value::Null) => Err(Self::malformed(format!("{key} is required"))),
                Some(_) => Err(Self::malformed(format!("{key} must be a string"))),
            }
        };
        let url = required("url")?;
        if !url.starts_with("http://") && !url.starts_with("https://") {
            return Err(Self::malformed(
                "url must start with 'http://' or 'https://'",
            ));
        }
        let username = required("username")?;
        let password = required("password")?;
        let username_selector = required("username_selector")?;
        let password_selector = required("password_selector")?;
        let submit_selector = required("submit_selector")?;
        let success_selector = match map.get("success_selector") {
            None | Some(Value::Null) => None,
            Some(Value::String(text)) if !text.is_empty() => Some(text.clone()),
            Some(_) => {
                return Err(Self::malformed(
                    "success_selector must be a non-empty string when present",
                ));
            }
        };
        let timeout_ms = match map.get("timeout_ms").filter(|value| !value.is_null()) {
            None => LOGIN_DEFAULT_TIMEOUT_MS,
            Some(value) => value
                .as_u64()
                .filter(|ms| (1..=LOGIN_MAX_TIMEOUT_MS).contains(ms))
                .ok_or_else(|| {
                    Self::malformed(format!(
                        "timeout_ms must be an integer in [1, {LOGIN_MAX_TIMEOUT_MS}]"
                    ))
                })?,
        };
        Ok(Self {
            url,
            username,
            password,
            username_selector,
            password_selector,
            submit_selector,
            success_selector,
            otp,
            timeout: Duration::from_millis(timeout_ms),
        })
    }

    async fn drive(&self, session: &mut Session) -> Result<(), CapabilityError> {
        session.navigate(&self.url).await.map_err(login_failed)?;
        session
            .wait_for(&self.username_selector, self.timeout)
            .await
            .map_err(login_failed)?;
        session
            .type_text(&self.username_selector, &self.username)
            .await
            .map_err(login_failed)?;
        session
            .type_text(&self.password_selector, &self.password)
            .await
            .map_err(login_failed)?;
        let clicked = session.click(&self.submit_selector).await;
        match &self.otp {
            Some(otp) => self.answer_totp(session, otp, &clicked).await,
            None => self.land(session, clicked).await,
        }
    }

    /// Wait for the success condition after the password submit.
    async fn land(
        &self,
        session: &mut Session,
        clicked: Result<(), CapabilityError>,
    ) -> Result<(), CapabilityError> {
        let landed = self.wait_landed(session).await;
        match landed {
            Ok(()) => Ok(()),
            Err(error) => Err(login_failed(match clicked {
                Err(click) => CapabilityError::Failed(format!(
                    "the submit click reported {click}; the success check then failed: {error}"
                )),
                Ok(()) => error,
            })),
        }
    }

    /// Wait for the success condition: the named selector, or (without one) a page that
    /// navigated off the login URL.
    async fn wait_landed(&self, session: &mut Session) -> Result<(), CapabilityError> {
        match &self.success_selector {
            Some(selector) => session.wait_for(selector, self.timeout).await,
            None => {
                let started = Instant::now();
                loop {
                    if let Ok(url) = session.current_url().await
                        && !url.is_empty()
                        && url != self.url
                    {
                        return Ok(());
                    }
                    if started.elapsed() >= self.timeout {
                        return Err(CapabilityError::refused(
                            code::LOGIN_FAILED,
                            "the login page did not navigate after the submit; supply \
                             success_selector for a page that stays on the same URL",
                        ));
                    }
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
            }
        }
    }

    /// The automated TOTP challenge: wait for the challenge field, generate the RFC 6238 code
    /// from the sealed secret at submit time, enter and submit it, and wait for the landing.
    ///
    /// The secret and the generated code live only in this function's stack frame and never enter
    /// a log line, an error or the result.
    async fn answer_totp(
        &self,
        session: &mut Session,
        otp: &Otp,
        clicked: &Result<(), CapabilityError>,
    ) -> Result<(), CapabilityError> {
        if let Err(error) = session.wait_for(&otp.otp_selector, self.timeout).await {
            let detail = match clicked {
                Err(click) => format!("the submit click reported {click}; "),
                Ok(()) => String::new(),
            };
            return Err(CapabilityError::refused(
                code::LOGIN_FAILED,
                format!(
                    "{detail}the one-time-code challenge did not appear after the password \
                     submit: {error}"
                ),
            ));
        }
        let unix_seconds = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|_| {
                CapabilityError::refused(
                    code::LOGIN_FAILED,
                    "the system clock is before the Unix epoch; a TOTP code cannot be generated",
                )
            })?
            .as_secs();
        let code = super::record::totp_code_at(&otp.totp_secret, unix_seconds).map_err(|_| {
            Self::malformed("login.otp.totp_secret must be a non-empty RFC 4648 base32 secret")
        })?;
        session
            .type_text(&otp.otp_selector, &code)
            .await
            .map_err(|error| {
                CapabilityError::refused(
                    code::LOGIN_FAILED,
                    format!("the one-time code could not be entered: {error}"),
                )
            })?;
        let submitted = match &otp.submit_selector {
            Some(selector) => session.click(selector).await,
            // The challenge form submits itself once the code is complete.
            None => Ok(()),
        };
        match self.wait_landed(session).await {
            Ok(()) => Ok(()),
            Err(error) => Err(CapabilityError::refused(
                code::LOGIN_FAILED,
                match submitted {
                    Err(click) => format!(
                        "the code submit reported {click}; the success check then failed: {error}"
                    ),
                    Ok(()) => format!("the site did not accept the one-time code: {error}"),
                },
            )),
        }
    }
}

fn login_failed(error: CapabilityError) -> CapabilityError {
    CapabilityError::refused(
        code::LOGIN_FAILED,
        format!("the login could not complete: {error}"),
    )
}

/// One feature's browser: the child process, its CDP session, and the profile to remove.
struct Live {
    child: Child,
    session: Session,
    profile: PathBuf,
}

impl Live {
    async fn launch(browser: &Browser) -> Result<Self, CapabilityError> {
        let profile = browser.next_profile()?;
        let (child, session) =
            Session::launch(&browser.binary, &profile, &browser.headless_args()).await?;
        Ok(Self {
            child,
            session,
            profile,
        })
    }
}

impl Drop for Live {
    fn drop(&mut self) {
        let _ = self.child.start_kill();
        // Best effort: a profile that cannot be removed is scratch bytes in the job's emptyDir,
        // never a reason to fail a run that already produced its verdict.
        let _ = std::fs::remove_dir_all(&self.profile);
    }
}

fn load_failure(error: &CapabilityError) -> String {
    format!("the page could not be loaded: {error}")
}

fn evaluate(text: &str, assertion: &Assertion, dom: &str) -> StepResult {
    let failure = match assertion {
        Assertion::See(want) => {
            (!dom.contains(want.as_str())).then(|| format!("the page does not contain {want:?}"))
        }
        Assertion::NotSee(want) => dom
            .contains(want.as_str())
            .then(|| format!("the page contains {want:?}")),
        Assertion::Title(want) => match page_title(dom) {
            Some(found) if found == *want => None,
            Some(found) => Some(format!("expected title {want:?}, found {found:?}")),
            None => Some(format!("the page has no <title>; expected {want:?}")),
        },
        Assertion::Has(selector) => (!selector_matches(selector, dom))
            .then(|| format!("no element matches {}", selector.text())),
        Assertion::HasNot(selector) => selector_matches(selector, dom)
            .then(|| format!("an element matches {}", selector.text())),
    };
    match failure {
        None => StepResult {
            text: text.to_string(),
            status: Status::Passed,
            detail: "ok".to_string(),
        },
        Some(detail) => StepResult {
            text: text.to_string(),
            status: Status::Failed,
            detail,
        },
    }
}

/// A safe file stem for a failure screenshot: lowercase alphanumerics and single dashes, so a
/// scenario name can never become a path.
fn slug(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for character in name.chars() {
        if character.is_ascii_alphanumeric() {
            out.push(character.to_ascii_lowercase());
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    if out.is_empty() {
        "scenario".to_string()
    } else {
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn completed(name: &str, status: Status) -> ScenarioResult {
        ScenarioResult {
            name: name.to_owned(),
            status,
            steps: Vec::new(),
            duration_ms: 0,
            trace: None,
            marks: Vec::new(),
            last_url: String::new(),
            run_offset_seconds: 0.0,
        }
    }

    #[test]
    fn the_report_names_each_scenario_and_counts_it() {
        let report = report(
            "the feature",
            "file:///tmp/page.html",
            vec![
                completed("passes", Status::Passed),
                completed("fails", Status::Failed),
            ],
            None,
            None,
        );
        assert_eq!(report["feature"], json!("the feature"));
        assert_eq!(report["scenarios"][0]["name"], json!("passes"));
        assert_eq!(report["scenarios"][1]["name"], json!("fails"));
        assert_eq!(report["scenarios"][1]["status"], json!("failed"));
        assert_eq!(report["passed"], json!(1));
        assert_eq!(report["failed"], json!(1));
        assert_eq!(report["exit_status"], json!(1));
    }

    const FIXTURE: &str = r#"<!doctype html>
<html>
  <head><title>Media fixture</title></head>
  <body>
    <h1 id="headline" class="hero big">Hello conveyor</h1>
    <p data-testid="note">A local page.</p>
  </body>
</html>
"#;

    /// The expected word is built at click time (`['cl', 'icked']`), so a passing assertion can
    /// only read the live DOM: the page's own source never contains it.
    const CLICK_PAGE: &str = r#"<!doctype html>
<html>
  <head><title>Click fixture</title></head>
  <body>
    <button id="go">Go</button>
    <p id="out">idle</p>
    <script>
      document.getElementById('go').addEventListener('click', () => {
        document.getElementById('out').textContent = ['cl', 'icked'].join('');
      });
    </script>
  </body>
</html>
"#;

    /// Every observable word is assembled in the page, never written contiguously in the source.
    const INTERACTION_PAGE: &str = r#"<!doctype html>
<html>
  <head><title>Interaction fixture</title></head>
  <body>
    <input id="name">
    <p id="typed">typed: none</p>
    <div id="hover-target">hover target</div>
    <p id="hover">waiting</p>
    <input id="file" type="file">
    <p id="files">files: 0</p>
    <p id="scroll">scrolled: no</p>
    <div style="height: 3000px"></div>
    <script>
      const name = document.getElementById('name');
      name.addEventListener('input', () => {
        document.getElementById('typed').textContent = 'typed: ' + name.value;
      });
      document.getElementById('hover-target').addEventListener('mouseenter', () => {
        document.getElementById('hover').textContent = 'hover' + 'ed';
      });
      document.getElementById('file').addEventListener('change', (event) => {
        document.getElementById('files').textContent = 'files: ' + event.target.files.length;
      });
      window.addEventListener('scroll', () => {
        document.getElementById('scroll').textContent =
          'scrolled: ' + (window.scrollY > 0 ? 'yes' : 'no');
      });
    </script>
  </body>
</html>
"#;

    fn scratch(tag: &str) -> Config {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_nanos())
            .unwrap_or_default();
        let base = std::env::temp_dir().join(format!(
            "conveyor-media-gherkin-{tag}-{}-{nanos}",
            std::process::id()
        ));
        std::fs::create_dir_all(base.join("work")).expect("create the work directory");
        std::fs::create_dir_all(base.join("out")).expect("create the out directory");
        Config {
            service: "conveyor-media-test".to_string(),
            work_dir: base.join("work"),
            out_dir: base.join("out"),
        }
    }

    #[tokio::test]
    async fn a_two_scenario_feature_runs_against_a_local_page() {
        // The only case that needs a browser; every refusal below is decided before one starts.
        assert!(
            chrome_binary().is_some(),
            "precondition failed: missing required tool(s): Chrome/Chromium (set CHROME_BIN or install chromium)"
        );
        let config = scratch("two-scenarios");
        let page = config.work_dir.join("page.html");
        std::fs::write(&page, FIXTURE).expect("write the fixture page");
        let target = format!("file://{}", page.display());
        let feature = format!(
            "@smoke\n# the page under test\nFeature: the local page\n\n  Scenario: the page \
             loads\n    Given I open \"{target}\"\n    Then I expect to see \"Hello conveyor\"\n    \
             And the page contains \"A local page.\"\n    And I expect the title to be \"Media \
             fixture\"\n    And I expect the page to have a \"#headline\" element\n    And I \
             expect the page to have a \"[data-testid=note]\" element\n    And I expect the page \
             to have a \".hero\" element\n\n  Scenario: a missing heading\n    When I visit \
             \"{target}\"\n    Then I expect to see \"Goodbye conveyor\"\n"
        );
        let params = json!({
            "feature": feature,
            "target_url": target.clone(),
            "timeout_per_test_ms": 60000,
            "screenshot_on_failure": true,
        });

        let error = run(&params, &config)
            .await
            .expect_err("a failed scenario fails the run");
        assert!(error.to_string().contains("a missing heading"), "{error}");
        let result: Value = serde_json::from_str(
            &std::fs::read_to_string(config.out_dir.join("report.json"))
                .expect("the report is written"),
        )
        .expect("the report is JSON");

        assert_eq!(result["feature"], json!("the local page"));
        assert_eq!(result["target_url"], json!(target));
        assert_eq!(result["passed"], json!(1));
        assert_eq!(result["failed"], json!(1));
        assert_eq!(result["exit_status"], json!(1));
        assert_eq!(result["scenarios"][0]["name"], json!("the page loads"));
        assert_eq!(result["scenarios"][0]["status"], json!("passed"));
        assert_eq!(result["scenarios"][1]["name"], json!("a missing heading"));
        assert_eq!(result["scenarios"][1]["status"], json!("failed"));
        let detail = result["scenarios"][1]["steps"][1]["detail"]
            .as_str()
            .expect("the failing step has a detail");
        assert!(detail.contains("Goodbye conveyor"), "{detail}");
        assert!(
            config.out_dir.join("a-missing-heading.png").is_file(),
            "a failed scenario writes its screenshot"
        );
        assert!(
            !config.out_dir.join("the-page-loads.png").exists(),
            "a passing scenario writes no screenshot"
        );
    }

    #[tokio::test]
    async fn an_unsupported_step_is_refused_by_name() {
        let feature = "Feature: interactions\n  Scenario: a drag\n    When I drag \"#card\" onto \
                       \"#done\"\n";
        let params = json!({
            "feature": feature,
            "target_url": "file:///tmp/page.html",
        });
        let error = run(&params, &scratch("drag")).await.unwrap_err();
        assert!(error.to_string().contains("step_not_supported"), "{error}");
        assert!(
            error
                .to_string()
                .contains("I drag \"#card\" onto \"#done\""),
            "{error}"
        );
    }

    #[tokio::test]
    async fn an_http_target_without_allow_network_is_refused_by_name() {
        let feature = "Feature: remote\n  Scenario: loads\n    Then I expect to see \"Hello\"\n";
        let params = json!({
            "feature": feature,
            "target_url": "https://example.com/",
        });
        let error = run(&params, &scratch("egress")).await.unwrap_err();
        assert!(error.to_string().contains("egress_denied"), "{error}");
        assert!(error.to_string().contains("target_url"), "{error}");
    }

    #[tokio::test]
    async fn a_compound_selector_is_refused_by_name() {
        let config = scratch("selector");
        for selector in [
            "div > p",
            "article:has(h1)",
            "h1, h2",
            "li:nth-child(2)",
            "div p",
        ] {
            let feature = format!(
                "Feature: selectors\n  Scenario: one\n    Then I expect the page to have a \
                 \"{selector}\" element\n"
            );
            let params = json!({
                "feature": feature,
                "target_url": "file:///tmp/page.html",
            });
            let error = run(&params, &config).await.unwrap_err();
            assert!(
                error.to_string().contains("selector_not_supported"),
                "{selector}: {error}"
            );
            assert!(error.to_string().contains(selector), "{selector}: {error}");
        }
    }

    #[tokio::test]
    async fn a_scenario_name_the_feature_lacks_is_refused_by_name() {
        // The filter runs before any browser starts, so this is a browser-free refusal.
        let config = scratch("missing-scenario");
        let params = json!({
            "feature": "Feature: one\n  Scenario: present\n    Given I open \
                        \"file:///tmp/page.html\"\n    Then I expect to see \"x\"\n",
            "target_url": "file:///tmp/page.html",
            "scenario": "absent",
        });
        let error = run(&params, &config).await.unwrap_err();
        assert!(error.to_string().contains("scenario_unknown"), "{error}");
        assert!(error.to_string().contains("absent"), "{error}");
    }

    #[tokio::test]
    async fn a_malformed_feature_names_the_line() {
        let feature = "Feature: broken\n  Scenario: fine\n    Then I expect to see \"x\"\n  \
                       Scenario Outline: not supported\n    Then I expect to see \"y\"\n";
        let params = json!({
            "feature": feature,
            "target_url": "file:///tmp/page.html",
        });
        let error = run(&params, &scratch("malformed")).await.unwrap_err();
        assert!(error.to_string().contains("line 4"), "{error}");
    }

    #[tokio::test]
    async fn background_steps_are_parsed_and_shared_by_every_scenario() {
        let feature = "Feature: background\n  Background:\n    Given I open \
                       \"file:///tmp/page.html\"\n  @verify=one\n  Scenario: one\n    Then I \
                       expect to see \"x\"\n  @verify=two\n  Scenario: two\n    Then I expect to \
                       see \"y\"\n";
        let parsed = parse(feature).expect("Background: is accepted");
        assert_eq!(parsed.background.len(), 1, "{feature}");
        assert_eq!(parsed.scenarios.len(), 2, "{feature}");
        assert_eq!(parsed.scenarios[0].steps.len(), 1, "{feature}");

        // A feature with a login Background and the new keywords compiles before any browser.
        let keywords = concat!(
            "Feature: keywords\n",
            "  Background:\n",
            "    Given I open \"file:///tmp/login.html\"\n",
            "    When I type \"alice\" into \"#user\"\n",
            "    And I click \"role=button[name=\"Sign in\"]\"\n",
            "  Scenario: scripts\n",
            "    Given I open \"file:///tmp/app.html\"\n",
            "    When I select \"north\" from \"#region\"\n",
            "    And I upload \"/tmp/report.txt\" into \"label=\"Upload\"\"\n",
            "    And I set the viewport to 1280 x 720\n",
            "    And I wait for \"text=\"Ready\"\" within 5000 ms\n",
            "    And I mark \"done\"\n",
            "    Then I expect the page to have a \"testid=email\" element\n",
        );
        let parsed = parse(keywords).expect("the extended keyword vocabulary compiles");
        assert_eq!(parsed.background.len(), 3, "{keywords}");
        assert_eq!(parsed.scenarios[0].steps.len(), 7, "{keywords}");
    }

    #[test]
    fn accessible_selectors_parse_and_ambiguous_forms_are_classified() {
        assert!(matches!(
            parse_selector_classified("role=button[name=\"Volgende oppakken\"]"),
            Ok(Selector::Role { ref role, ref name }) if role.as_str() == "button"
                && name.as_deref() == Some("Volgende oppakken")
        ));
        assert!(matches!(
            parse_selector_classified("text=\"Hello world\""),
            Ok(Selector::Text(ref text)) if text.as_str() == "Hello world"
        ));
        assert!(matches!(
            parse_selector_classified("label=\"Zoekterm\""),
            Ok(Selector::Label(ref label)) if label.as_str() == "Zoekterm"
        ));
        assert!(matches!(
            parse_selector_classified("testid=email"),
            Ok(Selector::TestId(ref id)) if id.as_str() == "email"
        ));
        assert!(matches!(
            parse_selector_classified("text=Hello"),
            Err(SelectorErrorKind::Ambiguous)
        ));
        assert!(matches!(
            parse_selector_classified("label=Name"),
            Err(SelectorErrorKind::Ambiguous)
        ));
        assert!(matches!(
            parse_selector_classified("#a .b"),
            Err(SelectorErrorKind::Unsupported)
        ));
        assert!(matches!(
            parse_selector_classified("div#x"),
            Err(SelectorErrorKind::Unsupported)
        ));
    }

    #[tokio::test]
    async fn a_click_step_changes_the_page_state() {
        assert!(
            chrome_binary().is_some(),
            "precondition failed: missing required tool(s): Chrome/Chromium (set CHROME_BIN or install chromium)"
        );
        let config = scratch("click-step");
        let page = config.work_dir.join("click.html");
        std::fs::write(&page, CLICK_PAGE).expect("write the click page");
        let target = format!("file://{}", page.display());
        let feature = format!(
            "Feature: click\n  Scenario: the button changes the page\n    Given I open \
             \"{target}\"\n    When I click \"#go\"\n    Then I expect to see \"clicked\"\n"
        );
        let params = json!({
            "feature": feature,
            "target_url": target,
            "timeout_per_test_ms": 60000,
        });

        let result = run(&params, &config).await.expect("the run completes");

        assert_eq!(result["passed"], json!(1), "{result}");
        assert_eq!(
            result["scenarios"][0]["steps"][1]["status"],
            json!("passed"),
            "the click itself passes: {result}"
        );
        assert_eq!(
            result["scenarios"][0]["steps"][2]["status"],
            json!("passed"),
            "the assertion sees the click's effect: {result}"
        );
    }

    #[tokio::test]
    async fn the_interaction_vocabulary_runs_over_cdp() {
        assert!(
            chrome_binary().is_some(),
            "precondition failed: missing required tool(s): Chrome/Chromium (set CHROME_BIN or install chromium)"
        );
        let config = scratch("interactions");
        let page = config.work_dir.join("interactions.html");
        std::fs::write(&page, INTERACTION_PAGE).expect("write the interaction page");
        let upload = config.work_dir.join("upload.txt");
        std::fs::write(&upload, "conveyor").expect("write the upload file");
        let target = format!("file://{}", page.display());
        let feature = format!(
            "Feature: interactions\n  Scenario: every interaction reaches the page\n    Given I \
             open \"{target}\"\n    When I type \"conveyor\" into \"#name\"\n    And I hover \
             \"#hover-target\"\n    And I upload \"{upload}\" into \"#file\"\n    And I scroll \
             down 400\n    Then I expect to see \"typed: conveyor\"\n    And I expect to see \
             \"hovered\"\n    And I expect to see \"files: 1\"\n    And I expect to see \
             \"scrolled: yes\"\n",
            upload = upload.display(),
        );
        let params = json!({
            "feature": feature,
            "target_url": target,
            "timeout_per_test_ms": 60000,
        });

        let result = run(&params, &config).await.expect("the run completes");

        assert_eq!(result["passed"], json!(1), "{result}");
        let steps = result["scenarios"][0]["steps"]
            .as_array()
            .expect("the scenario reports its steps");
        for (index, step) in steps.iter().enumerate() {
            assert_eq!(step["status"], json!("passed"), "step {index}: {step}");
        }
    }

    /// The selector is the run: the failing scenario in the same feature is never executed, so
    /// the job succeeds and the report names only the selected scenario (conveyor#1589 P2.1).
    ///
    /// Ignored by default on purpose: this is the only test that executes a selected scenario in
    /// a real browser, and the CI checks shard installs none. It is run explicitly (`--ignored`)
    /// where a Chrome exists; a missing browser then fails the test rather than passing silently.
    #[ignore = "requires a local Chrome (CHROME_BIN); run explicitly with --ignored"]
    #[tokio::test]
    async fn a_named_scenario_is_the_only_one_that_runs() {
        let config = scratch("select-one");
        let page = config.work_dir.join("page.html");
        std::fs::write(&page, FIXTURE).expect("write the fixture page");
        let target = format!("file://{}", page.display());
        let feature = format!(
            "Feature: the local page\n\n  Scenario: the page loads\n    Given I open \
             \"{target}\"\n    Then I expect to see \"Hello conveyor\"\n\n  Scenario: a missing \
             heading\n    When I visit \"{target}\"\n    Then I expect to see \"Goodbye \
             conveyor\"\n"
        );
        let params = json!({
            "feature": feature,
            "scenario": "the page loads",
            "target_url": target,
            "timeout_per_test_ms": 60000,
        });

        let report = run(&params, &config)
            .await
            .expect("the selected scenario passes");

        assert_eq!(report["passed"], json!(1), "{report}");
        assert_eq!(report["failed"], json!(0), "{report}");
        assert_eq!(
            report["scenarios"].as_array().map(Vec::len),
            Some(1),
            "only the named scenario runs: {report}"
        );
        assert_eq!(report["scenarios"][0]["name"], json!("the page loads"));
        assert_eq!(report["scenarios"][0]["status"], json!("passed"));
    }

    /// Card mode's own document executes: the feature is built by the shared domain projection
    /// from a spec the validator parsed — the exact document the action sends — and the real
    /// browser runs the selected scenario and reports it passed (conveyor#1589 P2.1).
    ///
    /// Ignored by default for the same reason as the selector test: the CI checks shard installs
    /// no browser. Run explicitly with `--ignored` where Chrome exists.
    #[ignore = "requires a local Chrome (CHROME_BIN); run explicitly with --ignored"]
    #[tokio::test]
    async fn a_card_specs_selected_scenario_runs_from_the_card_mode_document() {
        let config = scratch("card-mode");
        let page = config.work_dir.join("page.html");
        std::fs::write(&page, FIXTURE).expect("write the fixture page");
        let target = format!("file://{}", page.display());

        // The card's stored feature: two scenarios, one of which the selector names.
        let spec = conveyor_domain::work_package_spec::WorkPackageSpecIn {
            story_persona: "a delivery team".to_owned(),
            story_action: "the executor to run the card's own scenario".to_owned(),
            story_benefit: "the job is bound to the card's spec".to_owned(),
            feature: format!(
                "Feature: the work package\n\n  @verify=V1\n  Scenario: the page loads\n    \
                 Given I open \"{target}\"\n    When I scroll down 10\n    Then I expect to see \
                 \"Hello conveyor\"\n\n  @verify=V2\n  Scenario: a missing heading\n    Given I \
                 open \"{target}\"\n    When I scroll down 10\n    Then I expect to see \
                 \"Goodbye conveyor\"\n"
            ),
            dor: json!({}),
        };
        let scenarios =
            conveyor_domain::work_package_spec::validate(&spec).expect("the card's spec validates");
        let selected = scenarios
            .iter()
            .find(|scenario| scenario.verify == "V1")
            .expect("the selected scenario");
        // The exact document the action sends: the domain projection, not a hand-written one.
        let feature = conveyor_domain::work_package_spec::selected_scenario_feature(selected);

        let params = json!({
            "feature": feature,
            "scenario": selected.name.clone(),
            "target_url": target,
            "timeout_per_test_ms": 60000,
        });
        let report = run(&params, &config)
            .await
            .expect("the card-mode document runs");
        assert_eq!(report["passed"], json!(1), "{report}");
        assert_eq!(report["failed"], json!(0), "{report}");
        assert_eq!(
            report["scenarios"].as_array().map(Vec::len),
            Some(1),
            "the card-mode document carries exactly the selected scenario: {report}"
        );
        assert_eq!(report["scenarios"][0]["name"], json!("the page loads"));
        assert_eq!(report["scenarios"][0]["status"], json!("passed"));
    }

    #[tokio::test]
    async fn a_failed_scenario_writes_its_trace() {
        assert!(
            chrome_binary().is_some(),
            "precondition failed: missing required tool(s): Chrome/Chromium (set CHROME_BIN or install chromium)"
        );
        let config = scratch("trace");
        let page = config.work_dir.join("page.html");
        std::fs::write(&page, FIXTURE).expect("write the fixture page");
        let target = format!("file://{}", page.display());
        let feature = format!(
            "Feature: trace\n  Scenario: a failing assertion\n    Given I open \"{target}\"\n    \
             Then I expect to see \"Goodbye conveyor\"\n"
        );
        let params = json!({
            "feature": feature,
            "target_url": target,
            "timeout_per_test_ms": 60000,
            "trace_on_failure": true,
        });

        let error = run(&params, &config)
            .await
            .expect_err("a failed scenario fails the run");
        assert!(error.to_string().contains("a failing assertion"), "{error}");
        let result: Value = serde_json::from_str(
            &std::fs::read_to_string(config.out_dir.join("report.json"))
                .expect("the report is written"),
        )
        .expect("the report is JSON");

        assert_eq!(result["failed"], json!(1), "{result}");
        let name = result["scenarios"][0]["trace"]
            .as_str()
            .expect("the failed scenario names its trace");
        assert_eq!(name, "a-failing-assertion.json");
        let raw = std::fs::read_to_string(config.out_dir.join(name)).expect("the trace is written");
        let trace: Value = serde_json::from_str(&raw).expect("the trace is JSON");
        assert_eq!(trace["url"], json!(target), "{trace}");
        assert_eq!(trace["steps"][0]["status"], json!("passed"), "{trace}");
        assert_eq!(trace["steps"][1]["status"], json!("failed"), "{trace}");
        assert!(
            trace["steps"][1]["detail"]
                .as_str()
                .unwrap_or_default()
                .contains("Goodbye conveyor"),
            "{trace}"
        );
    }

    #[tokio::test]
    async fn a_selector_that_matches_nothing_names_the_step() {
        assert!(
            chrome_binary().is_some(),
            "precondition failed: missing required tool(s): Chrome/Chromium (set CHROME_BIN or install chromium)"
        );
        let config = scratch("missing-selector");
        let page = config.work_dir.join("page.html");
        std::fs::write(&page, FIXTURE).expect("write the fixture page");
        let target = format!("file://{}", page.display());
        let feature = format!(
            "Feature: a missing selector\n  Scenario: the click finds nothing\n    Given I open \
             \"{target}\"\n    When I click \"#no-such-element\"\n    Then I expect to see \
             \"Hello conveyor\"\n"
        );
        let params = json!({
            "feature": feature,
            "target_url": target,
            "timeout_per_test_ms": 60000,
        });

        let error = run(&params, &config)
            .await
            .expect_err("a failed step fails the run");
        assert!(
            error.to_string().contains("the click finds nothing"),
            "{error}"
        );
        let result: Value = serde_json::from_str(
            &std::fs::read_to_string(config.out_dir.join("report.json"))
                .expect("the report is written"),
        )
        .expect("the report is JSON");

        assert_eq!(result["failed"], json!(1), "{result}");
        let detail = result["scenarios"][0]["steps"][1]["detail"]
            .as_str()
            .expect("the failing click has a detail");
        assert!(detail.contains("click"), "{detail}");
        assert!(detail.contains("#no-such-element"), "{detail}");
        assert_eq!(
            result["scenarios"][0]["steps"][2]["status"],
            json!("passed"),
            "the page is still live after the missing selector: {result}"
        );
    }
}
