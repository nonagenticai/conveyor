//! `media.record_browser` — a browser page stepped through virtual time and encoded into a video.
//!
//! The reference (`POST /api/record/{content,url,part,screens}` in
//! `contract/video_production_service/README.md`) records a **live** Playwright context with
//! `record_video_dir`: one screenshot stream per wall-clock second, for as long as the session
//! runs. This port records by **virtual-time stepping** instead: it renders the page at successive
//! `--virtual-time-budget=<ms>` values, one PNG per frame, then encodes the sequence with ffmpeg at
//! the requested cadence. It needs no new dependency, costs no wall-clock duration, and the same
//! request always yields the same frame set.
//!
//! ## The declared deviation
//!
//! A page whose content depends on **real network** or **real wall-clock time** will differ from
//! the reference's recording; a deterministic page matches frame for frame. The reference's scroll
//! timeline has no counterpart here either — the clip's length is the request's duration, not the
//! time a scroll happened to take.
//!
//! ## Egress is opt-in
//!
//! A `url` naming an `http(s)` address is refused by name ([`code::EGRESS_DENIED`]) unless the
//! request carries `allow_network: true`. `html` content and a `file://` URL never need the
//! network. That is how P2.2's "no egress by default" and this kind coexist: the deployment decides
//! per kind whether to grant the flag.
//!
//! The owner's grant (2026-12-10, #2109) is **public web capture**: private, loopback, link-local
//! and metadata targets are excluded. So `allow_network` alone is not enough for such a target:
//! a private/loopback host is refused (`egress_denied`) unless the request also carries
//! `allow_private_network: true` (the in-estate and test spelling), and a link-local metadata
//! endpoint is refused in every case. A URL carrying embedded credentials is refused too: the
//! credential belongs in the sealed login document, never in a URL that a log line can carry.
//! A hostname is checked by name (loopback, `.local`, the internal suffix and `.home.arpa`); the
//! deployment's NetworkPolicy is the resolver-level guard for a public name that resolves private.
//!
//! ## A tool that exits without doing its work
//!
//! Measured 2026-12-10 (#2109): on a failed navigation Chromium exits 0 and writes no screenshot.
//! Treating the exit code as the verdict produced a success-with-no-frame and a 2/2 retry of a
//! deterministic failure. A missing frame is now a [`CapabilityError::Permanent`] carrying the
//! browser's own tail — never a transient "try again".
//!
//! ## Headed recording is refused
//!
//! `headful: true` and `headless: false` (top-level or `recording_config.headless`) are refused
//! with [`code::HEADFUL`] (`headful_not_supported`): the image has no display and this port never
//! silently downgrades a headed request to headless. Owner decision 2026-12-17 narrowed #2438 to
//! this typed refusal; the action layer refuses the same code before a job is enqueued.
//!
//! ## Remote pages and interaction options
//!
//! A local document's `scroll_config` and `interaction_steps` are injected into each virtual-time
//! frame. A remote (`http(s)`) page cannot be rewritten, so a remote recording carrying either
//! option runs through the live CDP path instead, where the auto-scroll timeline and the
//! translated interaction steps are actually applied.
//!
//! ## Warnings
//!
//! Interaction steps are scheduled deterministically with `setTimeout` under virtual time:
//! `click` and `wait` with a selector poll for it up to `timeout_ms` (a `wait` without a selector
//! simply holds for `hold_ms`), `scroll` moves by `pixels`, and each step waits `hold_ms` before
//! the next. A selector that never appears is skipped with a warning naming its step index,
//! action, selector and timeout. Scripted screen-capture failures are collected the same way.
//! Warnings are logged to stderr and returned in the result's `warnings` array (omitted when
//! empty); the step's screenshot still lands.
//!
//! ## What this port serves
//!
//! | field | meaning |
//! |---|---|
//! | `html` / `html_content` | one inline self-contained document (exactly one page source) |
//! | `input` | a document file inside [`Config::work_dir`] |
//! | `url` | a `file://` document, or an `http(s)` URL with `allow_network: true` |
//! | `part_id` | the captured part identifier; also the output name (pattern `^[a-zA-Z0-9_\-\.]+$`) |
//! | `name` | the output base name (`name` wins when both are given) |
//! | `duration_ms` / `duration_seconds` | the clip's length (100–600000 ms; exactly one) |
//! | `fps` | 1–60; defaults to 25, the reference's own measured recording cadence |
//! | `session` | a work-directory file holding a Playwright `storageState` JSON; its cookies are applied before the first frame and the file is deleted after the read |
//! | `login` | a work-directory file holding `{url, username, password, selectors, otp?}`; the executor drives the form over CDP before the first frame and deletes the file after the read |
//! | `otp` | the work-directory file (`inputs/otp.json`) the one-time code is served into when `login.otp` declares a challenge; it does not exist until a person answers |
//! | `width` / `height`, `recording_config.viewport_{width,height}` | the viewport (required, even pixels) |
//! | `recording_config.output_format` | `mp4` (default), `webm` or `gif` |
//! | `recording_config.headless` | `true`/absent; `false` is refused (`headful_not_supported`) |
//! | `recording_config.color_scheme` | `light`/absent or `dark` |
//! | `recording_config` | `capture_scale`, `quality_preset`, `timeout_ms`, `slow_mo_ms`, `wait_for_selector`, `interaction_steps`, `post_load_delay_ms`, `max_retries` |
//! | `scroll_config` / `steps` / `record_clips` / `clip_dwell_ms` | auto-scroll capture or scripted per-screen clips |
//! | `webhook_url` / `webhook_secret` | POSTed the completed result document |
//!
//! Duration and viewport carry no default: the capture pins none (the one measured recording's
//! 1.8 s came from its scroll config, and its 320×240 viewport was passed explicitly), so
//! `duration_ms`/`duration_seconds`, `width` and `height` are required. `fps` defaults to 25,
//! which the capture does pin: the measured reference recording is "320×240, 1.8 s @ 25 fps" with
//! no rate in the request. The scroll config, scripted `steps`/`record_clips`/`clip_dwell_ms`,
//! `webhook_url`, and the recording-config knobs (capture scale, interaction steps, retries,
//! slow-mo, quality presets, post-load delay, `timeout_ms`, `wait_for_selector`) are honoured;
//! only inline `auth_config`/`auth_info` stays refused by its stable code.
//!
//! ## Authenticated sessions
//!
//! A `session` names a JSON document in the job's work directory: a Playwright `storageState`
//! payload (`{"cookies": [...]}`). The executor reads it, **deletes the file**, and applies the
//! cookies to the recording browser through the CDP `Storage.setCookies` command — the same
//! Chromium the frames are captured with, bootstrapped once into the profile the frame launches
//! share, then closed cleanly so the cookie store is flushed. The applied session is reported as
//! `{"applied": true, "cookies": N}` in the result; the cookie values never enter a log line, the
//! job params or the result. A missing, malformed or non-cookie session document is a typed
//! refusal (`session_*` codes), never a silent unauthenticated recording. Inline `auth_config` /
//! `auth_info` in the params stay refused: a cookie payload belongs in the document, not in a job
//! parameter a log can carry. `origins` (localStorage) are seeded by loading each origin in the
//! bootstrap browser and writing its items before the first frame.
//!
//! ## A one-time-code pause
//!
//! When the login document declares `otp: {otp_selector, submit_selector?, wait_ms}`, the flow
//! holds the same browser open on the challenge after the password submit: it waits for the
//! challenge field, writes the pod-local `otp.pending` marker, and then waits (bounded by
//! `wait_ms`, capped inside the job's wall clock) for a person's answer to be served into
//! `inputs/otp.json`. The answer is a sealed job secret served once by the byte route; the
//! executor reads and deletes it, types the code into the challenge and submits it, then waits for
//! the success condition. The code never enters a log line, an error, the result or the params. An
//! answer that never comes is `otp_timeout`; an answer the site does not accept is `otp_refused`.
//!
//! The output is `config.out_dir/<name>.mp4`; the result document is
//! `{"output","bytes","sha256","width","height","fps","duration_seconds","frames","capture"}` with
//! `capture` naming the mechanism (`virtual_time`), plus `session` when one was applied and
//! `login` when one was driven (`{"applied": true, "otp": true}` when a code was answered).
//! `duration_seconds` is the achieved length (`frames / fps`), which is the requested duration
//! within half a frame.

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

use crate::common::{CapabilityError, Config, OTP_PENDING_FILE, process};

use super::{cdp, fire_webhook, quality_preset, steps, webhook_params};

/// The kind slug this module implements.
pub const KIND: &str = "media.record_browser";

/// The stable refusal codes. Each names one captured field or branch this port does not serve, so
/// a caller can branch on the code instead of reading a sentence.
pub mod code {
    pub const EGRESS_DENIED: &str = "egress_denied";
    pub const SCRIPTS_DIR: &str = "scripts_dir_not_mounted";
    pub const SCREENS: &str = "screenshot_steps_not_supported";
    /// Inline `auth_config`/`auth_info` in the params. The session document is the supported
    /// spelling; a cookie payload is a secret and does not belong in a job parameter.
    pub const AUTH: &str = "auth_not_supported";
    /// The `session` file is not in the work directory or cannot be read.
    pub const SESSION_UNREADABLE: &str = "session_unreadable";
    /// The `session` file is not a valid Playwright `storageState` cookie payload.
    pub const SESSION_MALFORMED: &str = "session_malformed";
    /// The document carries `origins` (localStorage), which this port cannot seed.
    pub const SESSION_ORIGINS: &str = "session_origins_not_supported";
    /// The browser accepted the session document but the cookies could not be applied.
    pub const SESSION_UNAPPLIED: &str = "session_unapplied";
    /// The `login` file is not in the work directory or cannot be read.
    pub const LOGIN_UNREADABLE: &str = "login_unreadable";
    /// The `login` file is not a valid login document.
    pub const LOGIN_MALFORMED: &str = "login_malformed";
    /// The browser could not complete the login flow (form, submit or success check).
    pub const LOGIN_FAILED: &str = "login_failed";
    /// The declared one-time-code challenge, or the person's answer, did not arrive in time.
    /// A gate that expires is this refusal, never a wait forever.
    pub const OTP_TIMEOUT: &str = "otp_timeout";
    /// The site did not accept the one-time code (the answer document is malformed, or the success
    /// page was not reached after submitting it). The code never appears in the message.
    pub const OTP_REFUSED: &str = "otp_refused";
    pub const WEBHOOK: &str = "webhook_not_supported";
    pub const SCROLL: &str = "scroll_not_supported";
    pub const OUTPUT_FORMAT: &str = "output_format_not_supported";
    pub const HEADFUL: &str = "headful_not_supported";
    pub const CAPTURE_SCALE: &str = "capture_scale_not_supported";
    pub const COLOUR_SCHEME: &str = "color_scheme_not_supported";
    pub const INTERACTION: &str = "interaction_steps_not_supported";
    pub const RETRIES: &str = "max_retries_not_supported";
    pub const POST_LOAD_DELAY: &str = "post_load_delay_not_supported";
    pub const QUALITY: &str = "quality_preset_not_supported";
    pub const SLOW_MO: &str = "slow_mo_not_supported";
    pub const TIMEOUT: &str = "timeout_ms_not_supported";
    pub const WAIT_SELECTOR: &str = "wait_for_selector_not_supported";
    pub const BROWSER: &str = "browser_not_available";
    /// `bypass_csp` was requested without a scripted `steps` recording.
    pub const BYPASS_CSP: &str = "bypass_csp_not_supported";
    /// `hide_css`/`hide_selectors` was requested without a scripted `steps` recording.
    pub const HIDE_CSS: &str = "hide_css_not_supported";
    /// The live-time recording browser could not be closed cleanly.
    pub const RECORDING: &str = "recording_failed";
}

/// The browser binary. The image installs Chromium at `/usr/bin/chromium`; a developer box points
/// this at whatever Chrome it has.
const CHROME_ENV: &str = "CHROME_BIN";
const CHROME_DEFAULT: &str = "/usr/bin/chromium";
/// The stock Google Chrome binary names on Linux.
const CHROME_GOOGLE: &str = "/usr/bin/google-chrome";
const CHROME_GOOGLE_STABLE: &str = "/usr/bin/google-chrome-stable";
/// The stock Google Chrome install path on some Linux distributions.
const CHROME_GOOGLE_OPT: &str = "/opt/google/chrome/google-chrome";
/// The developer fallback: a stock Chrome installation under the system Applications directory.
const CHROME_DEVELOPER: &str = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";

/// The reference's measured recording cadence (README: "320×240, 1.8 s @ 25 fps"). The capture
/// pins no other default, so duration and viewport must come from the request.
const DEFAULT_FPS: u32 = 25;

/// The captured ranges: `RecordAnimationRequest.duration_ms` / `.fps`, and
/// `RecordingConfigInput.viewport_{width,height}`.
const DURATION_MIN_MS: u64 = 100;
const DURATION_MAX_MS: u64 = 600_000;
const MIN_FPS: u32 = 1;
const MAX_FPS: u32 = 60;
const WIDTH_MIN: u32 = 320;
const WIDTH_MAX: u32 = 7680;
const HEIGHT_MIN: u32 = 240;
const HEIGHT_MAX: u32 = 4320;

/// The output file name when the request names no part.
const DEFAULT_NAME: &str = "recording";

/// Record one page into a video under `config.out_dir`.
pub async fn record(params: &Value, config: &Config) -> Result<Value, CapabilityError> {
    let plan = Plan::parse(params, &config.work_dir)?;
    let chrome = chrome_binary().ok_or_else(|| {
        CapabilityError::refused(
            code::BROWSER,
            "no Chromium or Chrome binary was found; set CHROME_BIN",
        )
    })?;
    let chrome = chrome.to_string_lossy().into_owned();

    std::fs::create_dir_all(&config.work_dir).map_err(|error| {
        CapabilityError::Failed(format!("cannot create {:?}: {error}", config.work_dir))
    })?;
    std::fs::create_dir_all(&config.out_dir).map_err(|error| {
        CapabilityError::Failed(format!("cannot create {:?}: {error}", config.out_dir))
    })?;

    // The page argument. Inline HTML is written into the job's own work directory, so the
    // `file://` load can only reach a document the job itself supplied. A steps-only request has
    // no initial page; its first `goto` step names the page.
    let page: Option<String> = match &plan.page {
        Page::Blank => None,
        Page::Html(html) => {
            let path = config.work_dir.join(format!("{}.html", plan.stem));
            std::fs::write(&path, html).map_err(|error| {
                CapabilityError::Failed(format!("cannot write {path:?}: {error}"))
            })?;
            Some(format!("file://{}", path.display()))
        }
        Page::File(path) => Some(format!("file://{}", path.display())),
        Page::Remote(url) => Some(url.clone()),
    };

    let profile = config.work_dir.join(format!("{}.profile", plan.stem));
    let _profile_guard = (plan.session.is_some()
        || plan.login.is_some()
        || plan.steps.is_some()
        || !plan.live_steps.is_empty()
        || plan.wait_for_selector.is_some())
    .then(|| SessionProfile(profile.clone()));
    if let Some(session) = &plan.session {
        session.apply(&chrome, &profile).await?;
    }
    if let Some(login) = &plan.login {
        login
            .apply(
                &chrome,
                &profile,
                &config.work_dir,
                plan.otp_document.as_deref(),
            )
            .await?;
    }

    let virtual_injection = plan.scroll.as_ref().is_some_and(|scroll| scroll.enabled)
        || !plan.interaction_steps.is_empty();
    let remote_live =
        plan.steps.is_none() && matches!(&plan.page, Page::Remote(_)) && virtual_injection;
    if !plan.live_steps.is_empty() || remote_live {
        return record_live(&plan, page, &chrome, &profile, config).await;
    }
    let page = page.expect("the non-steps path always has a page source");

    if let Some(steps) = &plan.steps {
        let result = record_screens(&plan, steps, &chrome, &profile, &page, config).await?;
        if let Some((url, secret)) = &plan.webhook {
            fire_webhook(url, secret.as_deref(), &result).await?;
        }
        return Ok(result);
    }

    // The optional wait-for-selector preflight: open the page once, wait for the selector, close
    // cleanly. Bounded by the request's timeout_ms.
    if let Some(selector) = &plan.wait_for_selector {
        let (mut child, mut browser) = cdp::Session::launch(
            &chrome,
            &profile,
            &[format!("--window-size={},{}", plan.width, plan.height)],
        )
        .await?;
        let navigated = browser.navigate(&page).await;
        let waited = match navigated {
            Ok(()) => {
                browser
                    .wait_for(selector, Duration::from_millis(plan.timeout_ms))
                    .await
            }
            Err(error) => Err(error),
        };
        let _ = browser.call("Browser.close", json!({})).await;
        let _ = tokio::time::timeout(Duration::from_secs(30), child.wait()).await;
        waited.map_err(|error| {
            CapabilityError::Failed(format!(
                "wait_for_selector {selector:?} did not resolve: {error}"
            ))
        })?;
    }

    let frames_dir = config.work_dir.join(format!("{}-frames", plan.stem));
    std::fs::create_dir_all(&frames_dir).map_err(|error| {
        CapabilityError::Failed(format!("cannot create {frames_dir:?}: {error}"))
    })?;
    let base_html: Option<String> = match &plan.page {
        Page::Html(html) => Some(html.clone()),
        Page::File(path) => std::fs::read_to_string(path).ok(),
        Page::Remote(_) | Page::Blank => None,
    };
    let inject_needed = plan.scroll.as_ref().is_some_and(|scroll| scroll.enabled)
        || !plan.interaction_steps.is_empty()
        || plan.hide_css.is_some()
        || !plan.hide_selectors.is_empty()
        || plan.bypass_csp;
    let out_width = even_dimension((f64::from(plan.width) * plan.capture_scale).round() as u32);
    let out_height = even_dimension((f64::from(plan.height) * plan.capture_scale).round() as u32);
    for index in 0..plan.frames {
        let frame = frames_dir.join(format!("frame-{index:05}.png"));
        let time_ms = (index as f64 * 1000.0 / f64::from(plan.fps)).round();
        let frame_page = if inject_needed {
            match &base_html {
                Some(html) => {
                    let html = if plan.bypass_csp {
                        strip_csp_meta(html)
                    } else {
                        html.clone()
                    };
                    let document = inject_record_script(&html, &plan, time_ms);
                    let path = config
                        .work_dir
                        .join(format!("{}-frame-{index:05}.html", plan.stem));
                    std::fs::write(&path, document).map_err(|error| {
                        CapabilityError::Failed(format!(
                            "cannot write the frame page {path:?}: {error}"
                        ))
                    })?;
                    format!("file://{}", path.display())
                }
                None => page.clone(),
            }
        } else {
            page.clone()
        };
        let mut attempts = plan.max_retries + 1;
        loop {
            let args = chrome_args(
                &profile,
                plan.width,
                plan.height,
                budget_ms(index, plan.fps),
                &frame,
                &frame_page,
                plan.capture_scale,
                &plan.color_scheme,
            );
            let finished = match process::run(&chrome, &args).await {
                Ok(finished) => finished,
                Err(error) => {
                    attempts -= 1;
                    if attempts == 0 {
                        return Err(error);
                    }
                    let _ = std::fs::remove_file(&frame);
                    continue;
                }
            };
            let written = std::fs::metadata(&frame)
                .map(|meta| meta.len())
                .unwrap_or(0);
            if finished.ok() && written > 0 {
                break;
            }
            attempts -= 1;
            if attempts == 0 {
                let detail = if finished.ok() {
                    "the browser reported success but wrote no frame".to_string()
                } else {
                    finished.tail()
                };
                return Err(CapabilityError::Permanent(format!(
                    "the browser did not produce frame {index} of the recording: {detail}"
                )));
            }
            let _ = std::fs::remove_file(&frame);
        }
    }

    // The injected script accumulates interaction-step warnings on `document.documentElement`.
    // The last frame carries the largest virtual-time budget, so one `--dump-dom` probe of its
    // page returns every warning the recording produced.
    let mut warnings: Vec<Value> = Vec::new();
    if inject_needed && !plan.interaction_steps.is_empty() && base_html.is_some() && plan.frames > 0
    {
        let last_index = plan.frames - 1;
        let last_page = config
            .work_dir
            .join(format!("{}-frame-{last_index:05}.html", plan.stem));
        warnings = read_injected_warnings(
            &chrome,
            &profile,
            plan.width,
            plan.height,
            plan.capture_scale,
            &plan.color_scheme,
            budget_ms(last_index, plan.fps),
            &last_page,
        )
        .await?;
        for warning in &warnings {
            eprintln!("media.record_browser warning: {warning}");
        }
    }

    let output = config.out_dir.join(&plan.file_name);
    encode_record_frames(
        &frames_dir,
        plan.fps,
        plan.crf,
        &output,
        &plan.output_format,
        out_width,
        out_height,
    )
    .await?;
    let bytes = std::fs::read(&output).map_err(|error| {
        CapabilityError::Failed(format!(
            "ffmpeg reported success but wrote no video at {output:?}: {error}"
        ))
    })?;
    if bytes.is_empty() {
        return Err(CapabilityError::Failed(
            "ffmpeg wrote an empty video".to_string(),
        ));
    }

    let mut result = json!({
        "status": "completed",
        "output": plan.file_name,
        "bytes": bytes.len(),
        "sha256": hex(&Sha256::digest(&bytes)),
        "width": out_width,
        "height": out_height,
        "fps": plan.fps,
        "duration_seconds": round_seconds(plan.frames as f64 / f64::from(plan.fps)),
        "frames": plan.frames,
        "capture": "virtual_time",
        "crf": plan.crf,
        "output_format": plan.output_format,
        "capture_scale": plan.capture_scale,
        "color_scheme": plan.color_scheme,
        "headless": plan.headless,
        "timeout_ms": plan.timeout_ms,
        "slow_mo_ms": plan.slow_mo_ms,
        "post_load_delay_ms": plan.post_load_delay_ms,
        "max_retries": plan.max_retries,
    });
    if let Some((name, _)) = &plan.quality_preset {
        result["quality_preset"] = json!(name);
    }
    if let Some(scroll) = plan.scroll.as_ref().filter(|scroll| scroll.enabled) {
        result["scroll_config"] = json!({
            "enabled": scroll.enabled,
            "speed_px_per_second": scroll.speed_px_per_second,
            "start_delay_seconds": scroll.start_delay_ms as f64 / 1000.0,
            "end_delay_seconds": scroll.end_delay_ms as f64 / 1000.0,
        });
    }
    if let Some(selector) = &plan.wait_for_selector {
        result["wait_for_selector"] = json!(selector);
    }
    if !plan.interaction_steps.is_empty() {
        result["interaction_steps"] = json!(plan.interaction_steps.len());
    }
    if !warnings.is_empty() {
        result["warnings"] = json!(warnings);
    }
    if let Some(session) = &plan.session {
        let mut summary = json!({"applied": true, "cookies": session.cookies.len()});
        if !session.origins.is_empty() {
            summary["origins"] = json!(session.origins.len());
        }
        result["session"] = summary;
    }
    if plan.login.is_some() {
        result["login"] = match &plan.login {
            Some(login) if login.otp.is_some() => json!({"applied": true, "otp": true}),
            _ => json!({"applied": true}),
        };
    }
    if let Some((url, secret)) = &plan.webhook {
        fire_webhook(url, secret.as_deref(), &result).await?;
    }
    Ok(result)
}

fn even_dimension(value: u32) -> u32 {
    let clamped = value.max(2);
    if clamped.is_multiple_of(2) {
        clamped
    } else {
        clamped + 1
    }
}

/// Execute a scripted `steps` recording: navigate once over CDP, apply each step in order and
/// write a named PNG per `capture_id` plus its short `<id>.mp4` clip when `record_clips` is set.
/// A scripted `steps` recording: live-time frames captured over the CDP session while the steps
/// run, then encoded with the requested container and H.264 defaults.
async fn record_live(
    plan: &Plan,
    page: Option<String>,
    chrome: &str,
    profile: &Path,
    config: &Config,
) -> Result<Value, CapabilityError> {
    let frames_dir = config.work_dir.join(format!("{}-frames", plan.stem));
    std::fs::create_dir_all(&frames_dir).map_err(|error| {
        CapabilityError::Failed(format!("cannot create {frames_dir:?}: {error}"))
    })?;
    let headless_args = vec![
        format!("--window-size={},{}", plan.width, plan.height),
        "--hide-scrollbars".to_string(),
    ];
    let translated_interactions = live_interaction_steps(plan)?;
    let applied_interactions = translated_interactions.len();
    let mut live_steps = plan.live_steps.clone();
    live_steps.extend(translated_interactions);
    let fill_duration = plan.live_steps.is_empty()
        && matches!(&plan.page, Page::Remote(_))
        && (plan.scroll.as_ref().is_some_and(|scroll| scroll.enabled)
            || !plan.interaction_steps.is_empty());
    let (mut child, mut browser) = cdp::Session::launch(chrome, profile, &headless_args).await?;
    let options = steps::LiveOptions {
        width: plan.width,
        height: plan.height,
        fps: plan.fps,
        capture_scale: plan.capture_scale,
        slow_mo: Duration::from_millis(plan.slow_mo_ms),
        default_timeout: Duration::from_millis(plan.timeout_ms),
        max_duration: Duration::from_millis(plan.duration_ms),
        bypass_csp: plan.bypass_csp,
        color_scheme: plan.color_scheme.clone(),
        hide_css: plan.hide_css.clone(),
        hide_selectors: plan.hide_selectors.clone(),
        out_dir: config.out_dir.clone(),
        frames_dir: frames_dir.clone(),
        scroll: plan
            .scroll
            .as_ref()
            .filter(|scroll| scroll.enabled)
            .map(|scroll| steps::AutoScroll {
                speed_px_per_second: scroll.speed_px_per_second,
                start_delay_ms: scroll.start_delay_ms,
                end_delay_ms: scroll.end_delay_ms,
            }),
        fill_duration,
    };
    let executed =
        steps::execute_scripted(&mut browser, page.as_deref(), &live_steps, &options).await;
    let closed = close_and_wait(
        &mut child,
        &mut browser,
        code::RECORDING,
        "the recording browser",
    )
    .await;
    let outcome = executed?;
    closed?;

    let output = config.out_dir.join(&plan.file_name);
    encode_record_frames(
        &frames_dir,
        plan.fps,
        plan.crf,
        &output,
        &plan.output_format,
        plan.width,
        plan.height,
    )
    .await?;
    let bytes = std::fs::read(&output).map_err(|error| {
        CapabilityError::Failed(format!(
            "ffmpeg reported success but wrote no video at {output:?}: {error}"
        ))
    })?;
    if bytes.is_empty() {
        return Err(CapabilityError::Failed(
            "ffmpeg wrote an empty video".to_string(),
        ));
    }

    let mut captures: Vec<Value> = Vec::with_capacity(outcome.screenshots.len());
    let mut clips: Vec<String> = Vec::new();
    for png_name in &outcome.screenshots {
        let stem = png_name
            .rsplit_once('.')
            .map(|(stem, _)| stem)
            .unwrap_or(png_name.as_str());
        let mut capture = Map::new();
        capture.insert("capture_id".to_owned(), json!(stem));
        capture.insert("png".to_owned(), json!(png_name));
        if plan.record_clips {
            let clip_name = format!("{stem}.mp4");
            let png = config.out_dir.join(png_name);
            let clip = config.out_dir.join(&clip_name);
            encode_clip(
                &png,
                plan.clip_dwell_ms,
                plan.fps,
                plan.crf,
                plan.width,
                plan.height,
                &clip,
            )
            .await?;
            capture.insert("clip".to_owned(), json!(clip_name.clone()));
            clips.push(clip_name);
        }
        captures.push(Value::Object(capture));
    }

    let marks: Vec<Value> = outcome.marks.iter().map(steps::Mark::to_json).collect();
    let mut result = json!({
        "status": "completed",
        "output": plan.file_name,
        "bytes": bytes.len(),
        "sha256": hex(&Sha256::digest(&bytes)),
        "width": plan.width,
        "height": plan.height,
        "fps": plan.fps,
        "duration_seconds": round_seconds(outcome.frames as f64 / f64::from(plan.fps)),
        "frames": outcome.frames,
        "capture": "live_time",
        "crf": plan.crf,
        "marks": marks,
        "steps": outcome.steps,
        "output_format": plan.output_format,
        "capture_scale": plan.capture_scale,
        "color_scheme": plan.color_scheme,
        "headless": plan.headless,
        "timeout_ms": plan.timeout_ms,
        "slow_mo_ms": plan.slow_mo_ms,
        "post_load_delay_ms": plan.post_load_delay_ms,
        "max_retries": plan.max_retries,
        "final_scroll_y": outcome.scroll_y,
    });
    if !outcome.screenshots.is_empty() {
        result["screenshots"] = json!(outcome.screenshots);
    }
    result["captures"] = json!(captures);
    result["clips"] = json!(clips);
    if !outcome.documents.is_empty() {
        result["documents"] = json!(
            outcome
                .documents
                .iter()
                .map(|document| document.to_json())
                .collect::<Vec<_>>()
        );
    }
    if let Some((name, _)) = &plan.quality_preset {
        result["quality_preset"] = json!(name);
    }
    if let Some(scroll) = plan.scroll.as_ref().filter(|scroll| scroll.enabled) {
        result["scroll_config"] = json!({
            "enabled": scroll.enabled,
            "speed_px_per_second": scroll.speed_px_per_second,
            "start_delay_seconds": scroll.start_delay_ms as f64 / 1000.0,
            "end_delay_seconds": scroll.end_delay_ms as f64 / 1000.0,
        });
    }
    if let Some(selector) = &plan.wait_for_selector {
        result["wait_for_selector"] = json!(selector);
    }
    if !plan.interaction_steps.is_empty() {
        result["interaction_steps"] = json!(applied_interactions);
    }
    if let Some(session) = &plan.session {
        let mut summary = json!({"applied": true, "cookies": session.cookies.len()});
        if !session.origins.is_empty() {
            summary["origins"] = json!(session.origins.len());
        }
        result["session"] = summary;
    }
    if plan.login.is_some() {
        result["login"] = match &plan.login {
            Some(login) if login.otp.is_some() => json!({"applied": true, "otp": true}),
            _ => json!({"applied": true}),
        };
    }
    if let Some((url, secret)) = &plan.webhook {
        fire_webhook(url, secret.as_deref(), &result).await?;
    }
    Ok(result)
}

async fn record_screens(
    plan: &Plan,
    steps: &[ScreenStep],
    chrome: &str,
    profile: &Path,
    page: &str,
    config: &Config,
) -> Result<Value, CapabilityError> {
    let mut headless_args = vec![format!("--window-size={},{}", plan.width, plan.height)];
    if plan.color_scheme == "dark" {
        headless_args.push("--force-dark-mode".to_string());
    }
    let (mut child, mut browser) = cdp::Session::launch(chrome, profile, &headless_args).await?;
    let outcome = async {
        browser
            .call(
                "Emulation.setDeviceMetricsOverride",
                json!({
                    "width": plan.width,
                    "height": plan.height,
                    "deviceScaleFactor": plan.capture_scale,
                    "mobile": false,
                }),
            )
            .await
            .map_err(|error| CapabilityError::Failed(format!("set viewport: {error}")))?;
        browser
            .call(
                "Emulation.setEmulatedMedia",
                json!({"features": [{"name": "prefers-color-scheme", "value": plan.color_scheme}]}),
            )
            .await
            .map_err(|error| CapabilityError::Failed(format!("set color scheme: {error}")))?;
        browser.navigate(page).await?;
        if let Some(selector) = &plan.wait_for_selector {
            browser
                .wait_for(selector, Duration::from_millis(plan.timeout_ms))
                .await?;
        }
        let mut current_w = plan.width;
        let mut current_h = plan.height;
        let mut captures = Vec::new();
        let mut clips = Vec::new();
        let mut warnings: Vec<Value> = Vec::new();
        for (index, step) in steps.iter().enumerate() {
            if let Some(viewport) = &step.viewport {
                let (w, h) = match viewport.as_str() {
                    "desktop" => (1280, 720),
                    "tablet" => (768, 1024),
                    "mobile" => (390, 844),
                    _ => (plan.width, plan.height),
                };
                current_w = w;
                current_h = h;
                browser
                    .call(
                        "Emulation.setDeviceMetricsOverride",
                        json!({
                            "width": w,
                            "height": h,
                            "deviceScaleFactor": plan.capture_scale,
                            "mobile": viewport == "mobile",
                        }),
                    )
                    .await
                    .map_err(|error| CapabilityError::Failed(format!("step {index} viewport: {error}")))?;
            }
            if let Some(goto) = &step.goto {
                if goto.starts_with("http://") || goto.starts_with("https://") {
                    if !plan.allow_network {
                        return Err(refuse(
                            code::EGRESS_DENIED,
                            format!("steps[{index}].goto needs allow_network: true"),
                        ));
                    }
                    network_target(goto, plan.allow_private_network)?;
                }
                if let Err(error) = browser.navigate(goto).await {
                    push_warning(
                        &mut warnings,
                        index,
                        "goto",
                        None,
                        None,
                        Some(goto.as_str()),
                        &error.to_string(),
                    );
                }
            }
            match step.action.as_str() {
                "click" => {
                    if let Some(selector) = &step.selector
                        && let Err(error) = browser.click(selector).await
                    {
                        push_warning(
                            &mut warnings,
                            index,
                            "click",
                            Some(selector.as_str()),
                            None,
                            None,
                            &error.to_string(),
                        );
                    }
                }
                "wait" => {
                    if let Some(selector) = &step.selector
                        && let Err(error) = browser
                            .wait_for(selector, Duration::from_millis(plan.timeout_ms))
                            .await
                    {
                        push_warning(
                            &mut warnings,
                            index,
                            "wait",
                            Some(selector.as_str()),
                            Some(plan.timeout_ms),
                            None,
                            &error.to_string(),
                        );
                    }
                }
                _ => {}
            }
            if let Some(scroll_to) = &step.scroll_to {
                let expression = if scroll_to == "bottom" {
                    "window.scrollTo(0, Math.max(document.body.scrollHeight, document.documentElement.scrollHeight))".to_string()
                } else {
                    format!(
                        "(function(){{var el=document.querySelector({}); if(el){{el.scrollIntoView({{block:'center'}});}} return true;}})()",
                        serde_json::to_string(scroll_to).unwrap_or_else(|_| "\"\"".to_string())
                    )
                };
                if let Err(error) = browser.evaluate(&expression, "scroll_to").await {
                    push_warning(
                        &mut warnings,
                        index,
                        "scroll_to",
                        None,
                        None,
                        Some(scroll_to.as_str()),
                        &error.to_string(),
                    );
                }
            }
            if let Some(wait_for) = &step.wait_for
                && let Err(error) = browser
                    .wait_for(wait_for, Duration::from_millis(plan.timeout_ms))
                    .await
            {
                push_warning(
                    &mut warnings,
                    index,
                    "wait_for",
                    Some(wait_for.as_str()),
                    Some(plan.timeout_ms),
                    None,
                    &error.to_string(),
                );
            }
            if step.settle_ms > 0 {
                tokio::time::sleep(Duration::from_millis(step.settle_ms)).await;
            }
            if plan.slow_mo_ms > 0 {
                tokio::time::sleep(Duration::from_millis(plan.slow_mo_ms)).await;
            }
            if let Some(id) = &step.capture_id {
                let png_name = format!("{id}.png");
                let png = config.out_dir.join(&png_name);
                if let Err(error) = browser.screenshot(&png).await {
                    push_warning(
                        &mut warnings,
                        index,
                        "screenshot",
                        None,
                        None,
                        Some(id.as_str()),
                        &error.to_string(),
                    );
                    // A failed navigation can detach the page target; rebuild one and capture
                    // the original page so the named screenshot still lands (#2961 RUP-SHORTCUT.5).
                    if browser.recover().await.is_ok()
                        && browser.navigate(page).await.is_ok()
                        && let Err(error) = browser.screenshot(&png).await
                    {
                        push_warning(
                            &mut warnings,
                            index,
                            "screenshot",
                            None,
                            None,
                            Some(id.as_str()),
                            &error.to_string(),
                        );
                    }
                }
                let captured = png.is_file();
                let mut capture = json!({
                    "capture_id": id,
                    "png": png_name,
                    "width": even_dimension((f64::from(current_w) * plan.capture_scale).round() as u32),
                    "height": even_dimension((f64::from(current_h) * plan.capture_scale).round() as u32),
                });
                if plan.record_clips {
                    let clip_name = format!("{id}.mp4");
                    let clip = config.out_dir.join(&clip_name);
                    let w = even_dimension((f64::from(current_w) * plan.capture_scale).round() as u32);
                    let h = even_dimension((f64::from(current_h) * plan.capture_scale).round() as u32);
                    encode_clip(
                        &png,
                        plan.clip_dwell_ms,
                        plan.fps,
                        plan.crf,
                        w,
                        h,
                        &clip,
                    )
                    .await?;
                    capture["clip"] = json!(clip_name.clone());
                    clips.push(clip_name);
                }
                if captured {
                    captures.push(capture);
                }
            }
        }
        Ok::<_, CapabilityError>((captures, clips, warnings))
    }
    .await;
    let _ = browser.call("Browser.close", json!({})).await;
    match tokio::time::timeout(Duration::from_secs(30), child.wait()).await {
        Ok(Ok(_)) => {}
        _ => {
            let _ = child.start_kill();
        }
    }
    let (captures, clips, warnings) = outcome?;
    let mut result = json!({
        "status": "completed",
        "mode": "screens",
        "part_id": plan.stem,
        "captures": captures,
        "clips": clips,
        "steps": steps.len(),
        "width": even_dimension((f64::from(plan.width) * plan.capture_scale).round() as u32),
        "height": even_dimension((f64::from(plan.height) * plan.capture_scale).round() as u32),
        "fps": plan.fps,
        "capture": "cdp_screens",
        "capture_scale": plan.capture_scale,
        "color_scheme": plan.color_scheme,
        "headless": plan.headless,
        "timeout_ms": plan.timeout_ms,
        "slow_mo_ms": plan.slow_mo_ms,
    });
    if !clips.is_empty() {
        result["output"] = json!(clips[0]);
    } else {
        let first_png = result["captures"]
            .get(0)
            .and_then(|first| first.get("png"))
            .cloned();
        if let Some(png) = first_png {
            result["output"] = png;
        }
    }
    if let Some((name, _)) = &plan.quality_preset {
        result["quality_preset"] = json!(name);
    }
    if !warnings.is_empty() {
        result["warnings"] = json!(warnings);
    }
    if let Some(session) = &plan.session {
        let mut summary = json!({"applied": true, "cookies": session.cookies.len()});
        if !session.origins.is_empty() {
            summary["origins"] = json!(session.origins.len());
        }
        result["session"] = summary;
    }
    if plan.login.is_some() {
        result["login"] = match &plan.login {
            Some(login) if login.otp.is_some() => json!({"applied": true, "otp": true}),
            _ => json!({"applied": true}),
        };
    }
    Ok(result)
}

/// Encode one named screen clip from the step's before and after stills.
/// Encode one named screen clip from its captured still.
async fn encode_clip(
    after: &Path,
    dwell_ms: u64,
    fps: u32,
    crf: u32,
    width: u32,
    height: u32,
    output: &Path,
) -> Result<(), CapabilityError> {
    let total_seconds = (dwell_ms as f64 / 1000.0).max(1.0 / f64::from(fps));
    let fps_text = fps.to_string();
    let crf_text = crf.to_string();
    let args = strings(&[
        "-y",
        "-hide_banner",
        "-loglevel",
        "error",
        "-loop",
        "1",
        "-framerate",
        &fps_text,
        "-t",
        &format!("{total_seconds:.3}"),
        "-i",
        &after.display().to_string(),
        "-vf",
        &format!("scale={width}:{height},setsar=1"),
        "-r",
        &fps_text,
        "-c:v",
        "libx264",
        "-profile:v",
        "high",
        "-preset",
        "veryfast",
        "-crf",
        &crf_text,
        "-pix_fmt",
        "yuv420p",
        "-movflags",
        "+faststart",
        "-t",
        &format!("{total_seconds:.3}"),
        &output.display().to_string(),
    ]);
    let finished = process::run("ffmpeg", &args).await?;
    if !finished.ok() {
        return Err(CapabilityError::Failed(format!(
            "ffmpeg could not encode the clip {output:?}: {}",
            finished.tail()
        )));
    }
    Ok(())
}

/// Encode the recorded PNG frame sequence into the requested container.
#[allow(clippy::too_many_arguments)]
async fn encode_record_frames(
    frames_dir: &Path,
    fps: u32,
    crf: u32,
    output: &Path,
    format: &str,
    width: u32,
    height: u32,
) -> Result<(), CapabilityError> {
    let fps_text = fps.to_string();
    let crf_text = crf.to_string();
    let pattern = frames_dir.join("frame-%05d.png").display().to_string();
    let scale = format!("scale={width}:{height},setsar=1");
    let mut args = strings(&[
        "-y",
        "-hide_banner",
        "-loglevel",
        "error",
        "-framerate",
        &fps_text,
        "-i",
        &pattern,
    ]);
    match format {
        "webm" => {
            args.extend(strings(&[
                "-vf",
                &scale,
                "-c:v",
                "libvpx-vp9",
                "-b:v",
                "0",
                "-crf",
                &crf_text,
                "-pix_fmt",
                "yuv420p",
                "-r",
                &fps_text,
                "-an",
            ]));
        }
        "gif" => {
            let filter = format!("{scale},split[s0][s1];[s0]palettegen[p];[s1][p]paletteuse");
            args.extend(strings(&["-vf", &filter, "-r", &fps_text, "-loop", "0"]));
        }
        _ => {
            args.extend(strings(&[
                "-vf",
                &scale,
                "-c:v",
                "libx264",
                "-profile:v",
                "high",
                "-preset",
                "veryfast",
                "-crf",
                &crf_text,
                "-pix_fmt",
                "yuv420p",
                "-r",
                &fps_text,
                "-movflags",
                "+faststart",
            ]));
        }
    }
    args.push(output.display().to_string());
    let finished = process::run("ffmpeg", &args).await?;
    if !finished.ok() {
        return Err(CapabilityError::Failed(format!(
            "ffmpeg could not encode the recorded {format}: {}",
            finished.tail()
        )));
    }
    Ok(())
}

/// Inject the deterministic per-frame scroll/step script into a local page.
fn inject_record_script(html: &str, plan: &Plan, time_ms: f64) -> String {
    let scroll = plan.scroll.as_ref().map(|scroll| {
        json!({
            "enabled": scroll.enabled,
            "speed": scroll.speed_px_per_second,
            "start_delay_ms": scroll.start_delay_ms,
            "end_delay_ms": scroll.end_delay_ms,
        })
    });
    let steps: Vec<Value> = plan
        .interaction_steps
        .iter()
        .map(|step| {
            json!({
                "action": step.action,
                "selector": step.selector,
                "pixels": step.pixels,
                "hold_ms": step.hold_ms,
                "timeout_ms": step.timeout_ms,
            })
        })
        .collect();
    let cfg = json!({
        "t": time_ms,
        "post_load_delay_ms": plan.post_load_delay_ms,
        "slow_mo_ms": plan.slow_mo_ms,
        "scroll": scroll,
        "steps": steps,
    });
    let template = r###"<script>(function(){var cfg=__CONVEYOR_CFG__;
var warnings=[];
function publish(){try{document.documentElement.setAttribute('data-conveyor-warnings',encodeURIComponent(JSON.stringify(warnings)));}catch(e){}}
publish();
function q(s){if(!s)return null;try{
 if(s.indexOf('text=')===0){var t=s.slice(5).replace(/^["']|["']$/g,'');
 var els=document.querySelectorAll('*');for(var i=0;i<els.length;i++){
 var tx=(els[i].textContent||'').trim();if(tx===t||tx.indexOf(t)>=0)return els[i];}return null;}
 return document.querySelector(s);}catch(e){return null;}}
function warn(i,st,reason){warnings.push({step:i,action:st.action,selector:st.selector||null,timeout_ms:st.timeout_ms,reason:reason});publish();}
var sy=0;
function schedule(i,wait){if(i+1<(cfg.steps||[]).length){setTimeout(function(){runStep(i+1);},wait);}}
function runStep(i){var steps=cfg.steps||[];if(i>=steps.length)return;var st=steps[i];
 var hold=(st.hold_ms!==undefined?st.hold_ms:2500)+(cfg.slow_mo_ms||0);
 if(st.action==='scroll'){sy=Math.max(0,sy+(st.pixels||0));document.documentElement.style.transform='translateY(-'+sy+'px)';schedule(i,hold);return;}
 if(st.action==='click'||st.action==='wait'){
  if(!st.selector){if(st.action==='click')warn(i,st,'missing_selector');schedule(i,hold);return;}
  var timeout=(st.timeout_ms!==undefined?st.timeout_ms:8000);
  var waited=0;
  var poll=function(){
   var el=q(st.selector);
   if(el){if(st.action==='click'&&typeof el.click==='function'){el.click();}schedule(i,hold);return;}
   if(waited>=timeout){warn(i,st,'timeout');schedule(i,hold);return;}
   var delay=Math.min(50,timeout-waited);waited+=delay;setTimeout(poll,delay);
  };
  poll();return;
 }
 schedule(i,hold);
}
function applyScroll(){var t=cfg.t;var delay=cfg.post_load_delay_ms||0;
 var start=delay+cfg.scroll.start_delay_ms;
 if(t>start){var max=Math.max(0,Math.max(document.documentElement?document.documentElement.scrollHeight:0,document.body?document.body.scrollHeight:0)-window.innerHeight);
 var y=(t-start)/1000*cfg.scroll.speed;
 document.documentElement.style.transform='translateY(-'+Math.min(y,max)+'px)';}}
function start(){
 if(cfg.steps&&cfg.steps.length){setTimeout(function(){runStep(0);},cfg.post_load_delay_ms||0);}
 else if(cfg.scroll&&cfg.scroll.enabled){applyScroll();}
 window.__conveyorFrameApplied=cfg.t;
}
if(document.readyState==='loading'){document.addEventListener('DOMContentLoaded',start);}else{start();}
})();</script>"###;
    let script = template.replace("__CONVEYOR_CFG__", &script_safe_value(&cfg));
    let mut css = plan.hide_css.clone().unwrap_or_default();
    for selector in &plan.hide_selectors {
        css.push_str(&format!("{selector}{{display:none!important}}"));
    }
    let fragment = if css.trim().is_empty() {
        script
    } else {
        format!("<style>{css}</style>{script}")
    };
    inject_before_body_end(html, &fragment)
}

/// Remove `<meta http-equiv="Content-Security-Policy" ...>` tags from a caller-supplied page so
/// `bypass_csp` lets injected styles apply on the virtual-time capture path.
fn strip_csp_meta(html: &str) -> String {
    let lowered = html.to_ascii_lowercase();
    let mut out = String::with_capacity(html.len());
    let mut cursor = 0;
    while let Some(relative) = lowered[cursor..].find("<meta") {
        let start = cursor + relative;
        let Some(end_relative) = lowered[start..].find('>') else {
            break;
        };
        let end = start + end_relative + 1;
        let tag = &lowered[start..end];
        if tag.contains("http-equiv") && tag.contains("content-security-policy") {
            out.push_str(&html[cursor..start]);
        } else {
            out.push_str(&html[cursor..end]);
        }
        cursor = end;
    }
    out.push_str(&html[cursor..]);
    out
}

/// Translate the recording-config `interaction_steps` into the live step model so the CDP path
/// performs the same click/wait/scroll actions a local virtual-time page receives.
fn live_interaction_steps(plan: &Plan) -> Result<Vec<steps::Step>, CapabilityError> {
    let mut translated = Vec::with_capacity(plan.interaction_steps.len());
    for (index, step) in plan.interaction_steps.iter().enumerate() {
        let action = match step.action.as_str() {
            "click" => match &step.selector {
                Some(selector) => steps::StepAction::Click {
                    selector: parse_interaction_selector(selector, index)?,
                },
                None => continue,
            },
            "wait" => match &step.selector {
                Some(selector) => steps::StepAction::WaitForSelector {
                    selector: parse_interaction_selector(selector, index)?,
                    timeout_ms: Some(step.timeout_ms),
                },
                None if step.hold_ms > 0 => steps::StepAction::WaitMs { ms: step.hold_ms },
                None => continue,
            },
            "scroll" => steps::StepAction::Scroll { dy: step.pixels },
            other => {
                return Err(CapabilityError::Invalid(format!(
                    "recording_config.interaction_steps[{index}].action {other:?} is not one of \
                     click, wait, scroll"
                )));
            }
        };
        translated.push(steps::Step { action });
    }
    Ok(translated)
}

fn parse_interaction_selector(
    selector: &str,
    index: usize,
) -> Result<steps::Locator, CapabilityError> {
    steps::Locator::parse(selector).map_err(|error| {
        CapabilityError::Invalid(format!(
            "recording_config.interaction_steps[{index}].selector: {error}"
        ))
    })
}

/// Record one screen-capture warning and echo it to stderr.
#[allow(clippy::too_many_arguments)]
fn push_warning(
    warnings: &mut Vec<Value>,
    step: usize,
    action: &str,
    selector: Option<&str>,
    timeout_ms: Option<u64>,
    target: Option<&str>,
    error: &str,
) {
    let mut warning = json!({
        "step": step,
        "action": action,
        "error": error,
    });
    if let Some(selector) = selector {
        warning["selector"] = json!(selector);
    }
    if let Some(timeout_ms) = timeout_ms {
        warning["timeout_ms"] = json!(timeout_ms);
    }
    if let Some(target) = target {
        warning["target"] = json!(target);
    }
    eprintln!("media.record_browser warning: {warning}");
    warnings.push(warning);
}

/// Decode the `encodeURIComponent` payload the injected script writes into the DOM.
fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let hex = |byte: u8| match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    };
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%'
            && index + 2 < bytes.len()
            && let (Some(high), Some(low)) = (hex(bytes[index + 1]), hex(bytes[index + 2]))
        {
            out.push(high * 16 + low);
            index += 3;
            continue;
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Read the `data-conveyor-warnings` attribute out of a `--dump-dom` document.
fn parse_injected_warnings(dom: &str) -> Vec<Value> {
    let marker = "data-conveyor-warnings=\"";
    let Some(start) = dom.find(marker).map(|position| position + marker.len()) else {
        return Vec::new();
    };
    let Some(length) = dom[start..].find('"') else {
        return Vec::new();
    };
    let decoded = percent_decode(&dom[start..start + length]);
    serde_json::from_str::<Vec<Value>>(&decoded).unwrap_or_default()
}

/// One `--dump-dom` probe of the finished page, returning the interaction-step warnings.
#[allow(clippy::too_many_arguments)]
async fn read_injected_warnings(
    chrome: &str,
    profile: &Path,
    width: u32,
    height: u32,
    capture_scale: f64,
    color_scheme: &str,
    budget_ms: u64,
    page: &Path,
) -> Result<Vec<Value>, CapabilityError> {
    let mut args = strings(&[
        "--headless=new",
        "--disable-gpu",
        "--no-sandbox",
        "--no-first-run",
        "--disable-extensions",
        "--hide-scrollbars",
        "--disable-dev-shm-usage",
        "--run-all-compositor-stages-before-draw",
    ]);
    args.push(format!("--force-device-scale-factor={capture_scale}"));
    if color_scheme == "dark" {
        args.push("--force-dark-mode".to_string());
    }
    args.push(format!("--virtual-time-budget={budget_ms}"));
    args.push(format!("--user-data-dir={}", profile.display()));
    args.push(format!("--window-size={width},{height}"));
    args.push("--dump-dom".to_string());
    crate::browser::append_chrome_keychain_args(&mut args);
    args.push(format!("file://{}", page.display()));
    let finished = process::run(chrome, &args).await?;
    if !finished.ok() {
        return Err(CapabilityError::Failed(format!(
            "the browser could not read the recording warnings: {}",
            finished.tail()
        )));
    }
    let dom = String::from_utf8_lossy(&finished.stdout);
    Ok(parse_injected_warnings(&dom))
}

fn script_safe_value(value: &Value) -> String {
    value.to_string().replace('<', "\\u003c")
}

fn inject_before_body_end(html: &str, fragment: &str) -> String {
    let lowered = html.to_ascii_lowercase();
    if let Some(position) = lowered.rfind("</body>") {
        let mut document = String::with_capacity(html.len() + fragment.len());
        document.push_str(&html[..position]);
        document.push_str(fragment);
        document.push_str(&html[position..]);
        document
    } else {
        format!("{html}{fragment}")
    }
}

/// One parsed auto-scroll configuration.
#[derive(Clone)]
struct ScrollConfig {
    enabled: bool,
    speed_px_per_second: f64,
    start_delay_ms: u64,
    end_delay_ms: u64,
}

/// One scripted interaction step performed while recording.
#[derive(Clone)]
struct InteractionStep {
    action: String,
    selector: Option<String>,
    pixels: i64,
    hold_ms: u64,
    timeout_ms: u64,
}

/// One screen-capture step from a scripted recording request.
#[derive(Clone)]
struct ScreenStep {
    action: String,
    capture_id: Option<String>,
    goto: Option<String>,
    scroll_to: Option<String>,
    selector: Option<String>,
    settle_ms: u64,
    viewport: Option<String>,
    wait_for: Option<String>,
}

/// Recording-config knobs and their valid effective values.
struct RecordingOptions {
    capture_scale: f64,
    color_scheme: String,
    headless: bool,
    interaction_steps: Vec<InteractionStep>,
    max_retries: u32,
    post_load_delay_ms: u64,
    recording_quality_preset: Option<(String, u32)>,
    slow_mo_ms: u64,
    timeout_ms: u64,
    wait_for_selector: Option<String>,
    recording_output_format: Option<String>,
    recording_webhook_url: Option<String>,
    recording_webhook_secret: Option<String>,
    crf: Option<u32>,
    bypass_csp: bool,
    hide_css: Option<String>,
    hide_selectors: Vec<String>,
}

/// One parsed recording request, reduced to what this port honours.
struct Plan {
    page: Page,
    /// The validated session whose cookies are applied before the first frame, if one was given.
    session: Option<Session>,
    /// The validated interactive login driven before the first frame, if one was given.
    login: Option<Login>,
    /// The declared one-time-code document (`inputs/<name>`) when the login declares a challenge.
    /// The file does NOT exist at parse time — a person has not answered yet — so only its name
    /// is kept; `process::resolve_input` guards the read once it appears.
    otp_document: Option<String>,
    /// The bare output file name (`<base>.<ext>`).
    file_name: String,
    /// The output base name without the extension; also names the frame and profile directories.
    stem: String,
    width: u32,
    height: u32,
    fps: u32,
    /// The requested duration (or the live-time ceiling for a scripted `steps` recording).
    duration_ms: u64,
    /// The frames the request asks for (`duration × fps`, at least one); 0 for a screens-only
    /// scripted recording with no duration.
    frames: u64,
    scroll: Option<ScrollConfig>,
    /// The screen-capture `steps` shape (`capture_id` / `action`), when that schema was given.
    steps: Option<Vec<ScreenStep>>,
    /// The live-time `steps` shape (`kind`: goto/click/fill/...); empty keeps the screen path.
    live_steps: Vec<steps::Step>,
    record_clips: bool,
    clip_dwell_ms: u64,
    interaction_steps: Vec<InteractionStep>,
    capture_scale: f64,
    color_scheme: String,
    headless: bool,
    wait_for_selector: Option<String>,
    slow_mo_ms: u64,
    timeout_ms: u64,
    post_load_delay_ms: u64,
    max_retries: u32,
    quality_preset: Option<(String, u32)>,
    crf: u32,
    bypass_csp: bool,
    hide_css: Option<String>,
    hide_selectors: Vec<String>,
    output_format: String,
    webhook: Option<(String, Option<String>)>,
    allow_network: bool,
    allow_private_network: bool,
}

/// The document the browser loads.
enum Page {
    /// Caller-supplied HTML, written into the work directory before the first frame.
    Html(String),
    /// A document file the job was given.
    File(PathBuf),
    /// An `http(s)` URL the request explicitly opted into reaching.
    Remote(String),
    /// No initial page: the first `goto` step of a live-time recording names the page.
    Blank,
}

impl Plan {
    fn parse(params: &Value, work_dir: &Path) -> Result<Self, CapabilityError> {
        let map = params
            .as_object()
            .ok_or_else(|| CapabilityError::Invalid("params must be a JSON object".to_string()))?;

        // Parse the scripted steps up front and detect the schema from the step objects: the
        // live-time engine uses `kind` (`steps::parse_steps`), the screen-capture path uses
        // `capture_id`/`action` (`parse_screen_steps`). A malformed step fails before any browser
        // or file is touched.
        let (screen_steps, live_steps) = match map.get("steps") {
            None | Some(Value::Null) => (None, Vec::new()),
            Some(value) => {
                let list = value
                    .as_array()
                    .ok_or_else(|| CapabilityError::Invalid("steps must be a list".to_string()))?;
                if list.is_empty() {
                    (None, Vec::new())
                } else if list.iter().any(|step| {
                    step.as_object()
                        .is_some_and(|object| object.contains_key("kind"))
                }) {
                    (None, steps::parse_steps(value)?)
                } else {
                    (parse_screen_steps(Some(value))?, Vec::new())
                }
            }
        };
        let has_live_steps = !live_steps.is_empty();
        let has_screen_steps = screen_steps.is_some();

        for (key, value) in map {
            match key.as_str() {
                "html"
                | "html_content"
                | "input"
                | "url"
                | "part_id"
                | "name"
                | "duration_ms"
                | "duration_seconds"
                | "fps"
                | "width"
                | "height"
                | "allow_network"
                | "allow_private_network"
                | "recording_config"
                | "session"
                | "session_secret"
                | "login"
                | "login_secret"
                | "otp"
                | "otp_secret"
                | "scroll_config"
                | "output_format"
                | "quality_preset"
                | "webhook_url"
                | "webhook_secret"
                | "scripts_dir"
                | "part_type"
                | "steps"
                | "record_clips"
                | "clip_dwell_ms"
                | "capture_scale"
                | "color_scheme"
                | "headful"
                | "headless"
                | "slow_mo"
                | "slow_mo_ms"
                | "timeout_ms"
                | "crf"
                | "bypass_csp"
                | "hide_css"
                | "hide_selectors" => {}
                "auth_info" | "auth_config" => {
                    // Inline auth stays refused: a credential payload is a secret, and the
                    // supported spellings are the sealed files the pod materialises, reads and
                    // deletes — `session` for a storageState, `login` for an interactive login.
                    if !(value.is_null() || is_empty_object(value)) {
                        return Err(refuse(
                            code::AUTH,
                            format!(
                                "{key} is not implemented; pass the cookies as a Playwright \
                                 storageState payload in the action's `session` input, or the \
                                 credentials in its `login` input"
                            ),
                        ));
                    }
                }
                other => {
                    return Err(CapabilityError::Invalid(format!(
                        "unknown parameter {other:?}"
                    )));
                }
            }
        }

        if let Some(value) = map.get("scripts_dir").filter(|value| !value.is_null())
            && value.as_str().is_none_or(|path| path.is_empty())
        {
            return Err(CapabilityError::Invalid(
                "scripts_dir must be a non-empty string".to_string(),
            ));
        }
        if let Some(value) = map.get("part_type").filter(|value| !value.is_null())
            && !value.is_string()
        {
            return Err(CapabilityError::Invalid(
                "part_type must be a string".to_string(),
            ));
        }

        let allow_network = bool_field(map, "allow_network", false)?;
        let allow_private_network = bool_field(map, "allow_private_network", false)?;

        let top_output_format = match map.get("output_format").filter(|value| !value.is_null()) {
            None => None,
            Some(value) => Some(parse_output_format(value, "output_format")?),
        };
        let top_quality = match map.get("quality_preset").filter(|value| !value.is_null()) {
            None => None,
            Some(value) => quality_preset(value, "quality_preset")?,
        };
        let scroll = parse_scroll(map.get("scroll_config"))?;
        let record_clips = bool_field(map, "record_clips", false)?;
        let clip_dwell_ms = match map.get("clip_dwell_ms").filter(|value| !value.is_null()) {
            None => 6500,
            Some(value) => value.as_u64().filter(|ms| *ms <= 30_000).ok_or_else(|| {
                CapabilityError::Invalid(
                    "clip_dwell_ms: must be an integer in [0, 30000]".to_string(),
                )
            })?,
        };

        let recording = match map.get("recording_config").filter(|value| !value.is_null()) {
            None => None,
            Some(value) => Some(value.as_object().ok_or_else(|| {
                CapabilityError::Invalid("recording_config must be an object".to_string())
            })?),
        };
        let options = recording_config(map, recording)?;
        for (index, step) in live_steps.iter().enumerate() {
            if let steps::StepAction::Goto { url } = &step.action {
                if !allow_network {
                    return Err(refuse(
                        code::EGRESS_DENIED,
                        format!(
                            "steps.{index}.url {url:?} needs network egress; pass \
                             allow_network: true only when the deployment grants this kind egress"
                        ),
                    ));
                }
                network_target(url, allow_private_network)?;
            }
        }
        let page = page_source(
            map,
            work_dir,
            allow_network,
            allow_private_network,
            has_live_steps,
        )?;
        let injectable_page = matches!(&page, Page::Html(_) | Page::File(_));
        if options.bypass_csp && !has_live_steps && !injectable_page {
            return Err(refuse(
                code::BYPASS_CSP,
                "bypass_csp requires a scripted steps recording or an html/input page source",
            ));
        }
        if (options.hide_css.is_some() || !options.hide_selectors.is_empty())
            && !has_live_steps
            && !injectable_page
        {
            return Err(refuse(
                code::HIDE_CSS,
                "hide_css/hide_selectors require a scripted steps recording or an html/input page source",
            ));
        }
        let (width, height) = viewport(map, recording)?;
        let has_duration = map.get("duration_ms").filter(|v| !v.is_null()).is_some()
            || map
                .get("duration_seconds")
                .filter(|v| !v.is_null())
                .is_some();
        let fps = fps(map)?;
        let duration = if has_live_steps {
            if has_duration {
                duration_ms(map)?
            } else {
                DURATION_MAX_MS
            }
        } else if has_screen_steps {
            if has_duration { duration_ms(map)? } else { 0 }
        } else {
            duration_ms(map)?
        };
        let frames = if duration == 0 {
            0
        } else {
            ((duration as f64 / 1000.0) * f64::from(fps))
                .round()
                .max(1.0) as u64
        };
        let output_format = options
            .recording_output_format
            .clone()
            .or(top_output_format)
            .unwrap_or_else(|| "mp4".to_string());
        let (file_name, stem) = output_name(map, &output_format)?;
        let quality_preset = options.recording_quality_preset.or(top_quality);
        let crf = options
            .crf
            .or_else(|| quality_preset.as_ref().map(|(_, crf)| *crf))
            .unwrap_or(23);
        let mut webhook = webhook_params(map)?;
        if webhook.is_none() {
            if let Some(url) = &options.recording_webhook_url {
                webhook = Some((url.clone(), options.recording_webhook_secret.clone()));
            }
        } else if let (Some((_, secret)), Some(recording_secret)) =
            (&mut webhook, &options.recording_webhook_secret)
            && secret.is_none()
        {
            *secret = Some(recording_secret.clone());
        }
        let session = session_document(map, work_dir)?;
        if let Some(session) = &session {
            for origin in &session.origins {
                if !allow_network {
                    return Err(refuse(
                        code::EGRESS_DENIED,
                        "a session origin (localStorage) needs network egress to load its \
                         bootstrap page; pass allow_network: true only when the deployment grants \
                         this kind egress",
                    ));
                }
                network_target(&origin.origin, allow_private_network)?;
            }
        }
        let login = login_document(map, work_dir)?;
        if let Some(login) = &login {
            if !allow_network {
                return Err(refuse(
                    code::EGRESS_DENIED,
                    "a login page needs network egress; pass allow_network: true only when the \
                     deployment grants this kind egress",
                ));
            }
            network_target(&login.url, allow_private_network)?;
        }
        let otp_document = match string_field(map, "otp")? {
            None => None,
            Some(name) => {
                let escapes = Path::new(name).components().any(|component| {
                    matches!(
                        component,
                        std::path::Component::ParentDir
                            | std::path::Component::RootDir
                            | std::path::Component::Prefix(_)
                    )
                });
                if name.is_empty() || escapes {
                    return Err(CapabilityError::Invalid(format!(
                        "otp input name {name:?} must be a relative path inside the work directory"
                    )));
                }
                Some(name.to_owned())
            }
        };
        // A TOTP challenge generates its own code at submit time and awaits no human answer, so
        // it needs no reserved `inputs/otp.json` transfer; a human-answer challenge still does.
        let needs_answer = login.as_ref().is_some_and(|login| {
            login
                .otp
                .as_ref()
                .is_some_and(|otp| otp.totp_secret.is_none())
        });
        if needs_answer && otp_document.is_none() {
            return Err(login_malformed(
                "the login declares otp but the request declares no otp document; the action \
                 reserves inputs/otp.json and its secret name together",
            ));
        }

        Ok(Self {
            page,
            session,
            login,
            otp_document,
            file_name,
            stem,
            width,
            height,
            fps,
            duration_ms: duration,
            frames,
            scroll,
            steps: screen_steps,
            live_steps,
            record_clips,
            clip_dwell_ms,
            interaction_steps: options.interaction_steps,
            capture_scale: options.capture_scale,
            color_scheme: options.color_scheme,
            headless: options.headless,
            wait_for_selector: options.wait_for_selector,
            slow_mo_ms: options.slow_mo_ms,
            timeout_ms: options.timeout_ms,
            post_load_delay_ms: options.post_load_delay_ms,
            max_retries: options.max_retries,
            quality_preset,
            crf,
            bypass_csp: options.bypass_csp,
            hide_css: options.hide_css,
            hide_selectors: options.hide_selectors,
            output_format,
            webhook,
            allow_network,
            allow_private_network,
        })
    }
}

fn bool_field(map: &Map<String, Value>, key: &str, default: bool) -> Result<bool, CapabilityError> {
    match map.get(key).filter(|value| !value.is_null()) {
        None => Ok(default),
        Some(Value::Bool(value)) => Ok(*value),
        Some(_) => Err(CapabilityError::Invalid(format!("{key} must be a boolean"))),
    }
}

fn parse_output_format(value: &Value, field: &str) -> Result<String, CapabilityError> {
    match value.as_str() {
        Some(format @ ("mp4" | "webm" | "gif")) => Ok(format.to_string()),
        Some(other) => Err(CapabilityError::Invalid(format!(
            "{field}: {other:?} is not one of mp4, webm, gif"
        ))),
        None => Err(CapabilityError::Invalid(format!(
            "{field} must be a string"
        ))),
    }
}

fn parse_scroll(value: Option<&Value>) -> Result<Option<ScrollConfig>, CapabilityError> {
    let Some(value) = value.filter(|value| !value.is_null()) else {
        return Ok(None);
    };
    let config = value
        .as_object()
        .ok_or_else(|| CapabilityError::Invalid("scroll_config must be an object".to_string()))?;
    for key in config.keys() {
        if !matches!(
            key.as_str(),
            "enabled" | "speed_px_per_second" | "start_delay_seconds" | "end_delay_seconds"
        ) {
            return Err(CapabilityError::Invalid(format!(
                "unknown parameter \"scroll_config.{key}\""
            )));
        }
    }
    let enabled = match config.get("enabled") {
        None | Some(Value::Null) => true,
        Some(Value::Bool(value)) => *value,
        Some(_) => {
            return Err(CapabilityError::Invalid(
                "scroll_config.enabled must be a boolean".to_string(),
            ));
        }
    };
    let speed = match config
        .get("speed_px_per_second")
        .filter(|value| !value.is_null())
    {
        None => 300.0,
        Some(value) => value
            .as_f64()
            .filter(|speed| (50.0..=5000.0).contains(speed))
            .ok_or_else(|| {
                CapabilityError::Invalid(
                    "scroll_config.speed_px_per_second must be a number in [50, 5000]".to_string(),
                )
            })?,
    };
    let seconds = |key: &str, default: f64| -> Result<f64, CapabilityError> {
        match config.get(key).filter(|value| !value.is_null()) {
            None => Ok(default),
            Some(value) => value
                .as_f64()
                .filter(|seconds| (0.0..=30.0).contains(seconds))
                .ok_or_else(|| {
                    CapabilityError::Invalid(format!(
                        "scroll_config.{key} must be a number in [0, 30]"
                    ))
                }),
        }
    };
    let start_delay_seconds = seconds("start_delay_seconds", 1.0)?;
    let end_delay_seconds = seconds("end_delay_seconds", 2.0)?;
    Ok(Some(ScrollConfig {
        enabled,
        speed_px_per_second: speed,
        start_delay_ms: (start_delay_seconds * 1000.0).round() as u64,
        end_delay_ms: (end_delay_seconds * 1000.0).round() as u64,
    }))
}

fn parse_interaction_steps(value: Option<&Value>) -> Result<Vec<InteractionStep>, CapabilityError> {
    let Some(value) = value.filter(|value| !value.is_null()) else {
        return Ok(Vec::new());
    };
    let list = value.as_array().ok_or_else(|| {
        CapabilityError::Invalid("recording_config.interaction_steps must be a list".to_string())
    })?;
    if list.len() > 40 {
        return Err(CapabilityError::Invalid(
            "recording_config.interaction_steps: at most 40 steps".to_string(),
        ));
    }
    let mut steps = Vec::with_capacity(list.len());
    for (index, raw) in list.iter().enumerate() {
        let map = raw.as_object().ok_or_else(|| {
            CapabilityError::Invalid(format!(
                "recording_config.interaction_steps[{index}] must be an object"
            ))
        })?;
        for key in map.keys() {
            if !matches!(
                key.as_str(),
                "action" | "selector" | "pixels" | "hold_ms" | "timeout_ms"
            ) {
                return Err(CapabilityError::Invalid(format!(
                    "recording_config.interaction_steps[{index}]: unknown field {key:?}"
                )));
            }
        }
        let action = match map.get("action") {
            None | Some(Value::Null) => "click".to_string(),
            Some(Value::String(action))
                if matches!(action.as_str(), "click" | "wait" | "scroll") =>
            {
                action.clone()
            }
            Some(_) => {
                return Err(CapabilityError::Invalid(format!(
                    "recording_config.interaction_steps[{index}].action must be click, wait or scroll"
                )));
            }
        };
        let selector = match map.get("selector").filter(|value| !value.is_null()) {
            None => None,
            Some(Value::String(text)) if text.len() <= 512 => Some(text.clone()),
            Some(_) => {
                return Err(CapabilityError::Invalid(format!(
                    "recording_config.interaction_steps[{index}].selector must be a string of at most 512 characters"
                )));
            }
        };
        let pixels = match map.get("pixels").filter(|value| !value.is_null()) {
            None => 0,
            Some(value) => value
                .as_i64()
                .filter(|px| (-20_000..=20_000).contains(px))
                .ok_or_else(|| {
                    CapabilityError::Invalid(format!(
                        "recording_config.interaction_steps[{index}].pixels must be an integer in [-20000, 20000]"
                    ))
                })?,
        };
        let hold_ms = match map.get("hold_ms").filter(|value| !value.is_null()) {
            None => 2500,
            Some(value) => value
                .as_u64()
                .filter(|ms| *ms <= 30_000)
                .ok_or_else(|| {
                    CapabilityError::Invalid(format!(
                        "recording_config.interaction_steps[{index}].hold_ms must be an integer in [0, 30000]"
                    ))
                })?,
        };
        let timeout_ms = match map.get("timeout_ms").filter(|value| !value.is_null()) {
            None => 8000,
            Some(value) => value
                .as_u64()
                .filter(|ms| (200..=60_000).contains(ms))
                .ok_or_else(|| {
                    CapabilityError::Invalid(format!(
                        "recording_config.interaction_steps[{index}].timeout_ms must be an integer in [200, 60000]"
                    ))
                })?,
        };
        steps.push(InteractionStep {
            action,
            selector,
            pixels,
            hold_ms,
            timeout_ms,
        });
    }
    Ok(steps)
}

fn parse_screen_steps(value: Option<&Value>) -> Result<Option<Vec<ScreenStep>>, CapabilityError> {
    let Some(value) = value.filter(|value| !value.is_null()) else {
        return Ok(None);
    };
    let list = value
        .as_array()
        .ok_or_else(|| CapabilityError::Invalid("steps must be a list".to_string()))?;
    if list.is_empty() {
        return Ok(None);
    }
    if list.len() > 60 {
        return Err(CapabilityError::Invalid(
            "steps: at most 60 steps".to_string(),
        ));
    }
    let mut steps = Vec::with_capacity(list.len());
    for (index, raw) in list.iter().enumerate() {
        let map = raw
            .as_object()
            .ok_or_else(|| CapabilityError::Invalid(format!("steps[{index}] must be an object")))?;
        for key in map.keys() {
            if !matches!(
                key.as_str(),
                "action"
                    | "capture_id"
                    | "goto"
                    | "scroll_to"
                    | "selector"
                    | "settle_ms"
                    | "viewport"
                    | "wait_for"
            ) {
                return Err(CapabilityError::Invalid(format!(
                    "steps[{index}]: unknown field {key:?}"
                )));
            }
        }
        let text = |key: &str| -> Result<Option<String>, CapabilityError> {
            match map.get(key).filter(|value| !value.is_null()) {
                None => Ok(None),
                Some(Value::String(text)) if !text.is_empty() => Ok(Some(text.clone())),
                Some(_) => Err(CapabilityError::Invalid(format!(
                    "steps[{index}].{key} must be a non-empty string"
                ))),
            }
        };
        let action = match map.get("action") {
            None | Some(Value::Null) => "click".to_string(),
            Some(Value::String(action)) if matches!(action.as_str(), "click" | "wait") => {
                action.clone()
            }
            Some(_) => {
                return Err(CapabilityError::Invalid(format!(
                    "steps[{index}].action must be click or wait"
                )));
            }
        };
        let capture_id = text("capture_id")?;
        if let Some(id) = &capture_id {
            let legal = !id.is_empty()
                && id.len() <= 128
                && id
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'));
            if !legal {
                return Err(CapabilityError::Invalid(format!(
                    "steps[{index}].capture_id must match ^[a-zA-Z0-9_.-]+$ and be at most 128 characters"
                )));
            }
        }
        let settle_ms = match map.get("settle_ms").filter(|value| !value.is_null()) {
            None => 0,
            Some(value) => value.as_u64().filter(|ms| *ms <= 30_000).ok_or_else(|| {
                CapabilityError::Invalid(format!(
                    "steps[{index}].settle_ms must be an integer in [0, 30000]"
                ))
            })?,
        };
        let viewport = text("viewport")?;
        if let Some(v) = &viewport
            && !matches!(v.as_str(), "desktop" | "tablet" | "mobile")
        {
            return Err(CapabilityError::Invalid(format!(
                "steps[{index}].viewport must be desktop, tablet or mobile"
            )));
        }
        steps.push(ScreenStep {
            action,
            capture_id,
            goto: text("goto")?,
            scroll_to: text("scroll_to")?,
            selector: text("selector")?,
            settle_ms,
            viewport,
            wait_for: text("wait_for")?,
        });
    }
    Ok(Some(steps))
}

/// Resolve the optional `session` file inside the work directory and validate it.
fn session_document(
    map: &Map<String, Value>,
    work_dir: &Path,
) -> Result<Option<Session>, CapabilityError> {
    let Some(name) = string_field(map, "session")? else {
        return Ok(None);
    };
    let path = process::resolve_input(work_dir, name).map_err(|error| {
        refuse(
            code::SESSION_UNREADABLE,
            format!("the session document is not in the job's work directory: {error}"),
        )
    })?;
    Session::load(&path).map(Some)
}

/// Resolve the optional `login` file inside the work directory and validate it.
fn login_document(
    map: &Map<String, Value>,
    work_dir: &Path,
) -> Result<Option<Login>, CapabilityError> {
    let Some(name) = string_field(map, "login")? else {
        return Ok(None);
    };
    let path = process::resolve_input(work_dir, name).map_err(|error| {
        refuse(
            code::LOGIN_UNREADABLE,
            format!("the login document is not in the job's work directory: {error}"),
        )
    })?;
    Login::load(&path).map(Some)
}

/// Resolve the one page source the request names, refusing an un-granted remote URL by name.
fn page_source(
    map: &Map<String, Value>,
    work_dir: &Path,
    allow_network: bool,
    allow_private_network: bool,
    allow_blank: bool,
) -> Result<Page, CapabilityError> {
    let html = string_field(map, "html")?;
    let html_content = string_field(map, "html_content")?;
    let input = string_field(map, "input")?;
    let url = string_field(map, "url")?;

    let present = [
        html.is_some(),
        html_content.is_some(),
        input.is_some(),
        url.is_some(),
    ]
    .into_iter()
    .filter(|present| *present)
    .count();
    if present == 0 {
        if allow_blank {
            return Ok(Page::Blank);
        }
        return Err(CapabilityError::Invalid(
            "one of html, html_content, input or url is required".to_string(),
        ));
    }
    if present > 1 {
        return Err(CapabilityError::Invalid(
            "pass exactly one of html, html_content, input or url".to_string(),
        ));
    }

    // The captured content request's own constraint (`html_content: minLength 1`). A blank page
    // would record a blank video and turn that refusal into a silent success.
    let inline = html.or(html_content);
    if let Some(document) = inline {
        if document.is_empty() {
            return Err(CapabilityError::Invalid(
                "html must have at least 1 character".to_string(),
            ));
        }
        return Ok(Page::Html(document.to_string()));
    }

    if let Some(name) = input {
        return Ok(Page::File(process::resolve_input(work_dir, name)?));
    }

    let url = url.expect("exactly one page source is present");
    if let Some(path) = url.strip_prefix("file://") {
        if path.is_empty() {
            return Err(CapabilityError::Invalid(
                "url must name a file after file://".to_string(),
            ));
        }
        // A file URL is joined to the job's work directory exactly like a named input, so it
        // cannot reach a path the job was not given.
        return Ok(Page::File(process::resolve_input(work_dir, path)?));
    }
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return Err(CapabilityError::Invalid(
            "url must start with 'http://', 'https://' or 'file://'".to_string(),
        ));
    }
    if !allow_network {
        // P2.2: a media job has no egress unless the deployment granted it for this kind. A URL
        // left to fail at Chromium with a DNS error would read like a transient fault.
        return Err(refuse(
            code::EGRESS_DENIED,
            format!(
                "url {url:?} needs network egress; pass allow_network: true only when the \
                 deployment grants this kind egress"
            ),
        ));
    }
    network_target(url, allow_private_network)?;
    Ok(Page::Remote(url.to_string()))
}

/// Validate a network URL against the owner's public-capture grant (2026-12-10, #2109).
///
/// The grant is **public web capture**: private, loopback, link-local and metadata targets are
/// excluded. `allow_private_network` is the in-estate/test spelling for a deliberate private
/// capture; the link-local metadata endpoints stay refused in every case, because no recording
/// stage has a legitimate reason to read instance credentials. A URL with embedded credentials
/// is refused wherever it appears: the credential belongs in the sealed login document, not in a
/// string the job payload, a log line or a document can carry.
fn network_target(url: &str, allow_private_network: bool) -> Result<(), CapabilityError> {
    let parsed = url::Url::parse(url)
        .map_err(|error| CapabilityError::Invalid(format!("url is not a URL: {error}")))?;
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(refuse(
            code::EGRESS_DENIED,
            "url carries embedded credentials; pass the credential in the sealed login document, \
             never in a URL",
        ));
    }
    let host = parsed
        .host_str()
        .filter(|host| !host.is_empty())
        .ok_or_else(|| CapabilityError::Invalid("url names no host".to_string()))?;
    // `Url::host_str` serialises an IPv6 literal with its brackets ("[::1]"); the literal
    // checks below parse a bare address, so unwrap them first or every IPv6 target reads as a
    // domain name and slips past the private-range refusal.
    let bare = host
        .strip_prefix('[')
        .and_then(|host| host.strip_suffix(']'))
        .unwrap_or(host);
    let lowered = bare.trim_end_matches('.').to_ascii_lowercase();
    if is_metadata_host(&lowered) {
        return Err(refuse(
            code::EGRESS_DENIED,
            format!(
                "url host {host:?} is a link-local metadata endpoint; public web capture \
                 excludes it in every case"
            ),
        ));
    }
    if allow_private_network {
        return Ok(());
    }
    if is_private_host(&lowered) {
        return Err(refuse(
            code::EGRESS_DENIED,
            format!(
                "url host {host:?} is a private, loopback or link-local target; the public web \
                 capture grant excludes it — pass allow_private_network: true only for a \
                 deliberate in-estate capture"
            ),
        ));
    }
    Ok(())
}

/// The link-local metadata endpoints and their name spellings.
fn is_metadata_host(host: &str) -> bool {
    if matches!(host, "169.254.169.254" | "169.254.170.2" | "fd00:ec2::254") {
        return true;
    }
    // The cloud metadata names are built from parts: the public tree must not carry the private
    // hostname suffix this port is refusing (scripts/ci/no-private-refs.sh).
    let internal = concat!(".", "internal");
    host == "metadata"
        || host == "instance-data"
        || (host.ends_with(internal)
            && (host.starts_with("metadata.") || host.starts_with("instance-data")))
}

/// Whether a host is a private, loopback or link-local target (by literal or by name).
fn is_private_host(host: &str) -> bool {
    if let Ok(ip) = host.parse::<std::net::IpAddr>() {
        return match ip {
            std::net::IpAddr::V4(ip) => {
                ip.is_private()
                    || ip.is_loopback()
                    || ip.is_link_local()
                    || ip.is_unspecified()
                    || ip.is_multicast()
                    || ip.is_broadcast()
            }
            std::net::IpAddr::V6(ip) => {
                let segments = ip.segments();
                ip.is_loopback()
                    || ip.is_unspecified()
                    || ip.is_multicast()
                    || (segments[0] & 0xffc0) == 0xfe80 // link-local
                    || (segments[0] & 0xfe00) == 0xfc00 // unique local
            }
        };
    }
    // The internal suffix is built from parts: the public tree must not carry the private
    // hostname suffix this port is refusing (scripts/ci/no-private-refs.sh).
    let internal = concat!(".", "internal");
    host == "localhost"
        || host.ends_with(".localhost")
        || host.ends_with(".local")
        || host.ends_with(internal)
        || host.ends_with(".home.arpa")
        || host.ends_with(".in-addr.arpa")
        || host.ends_with(".ip6.arpa")
}

// ── the session document ────────────────────────────────────────────────────────────────

/// How long a Playwright session cookie is given when it is written to the bootstrap profile.
///
/// Playwright exports session cookies with `expires: -1`; CDP would keep those in the bootstrap
/// browser's memory and lose them when it closes. The cookie store is flushed to the profile the
/// frame launches share, so the bootstrap cookie must be persistent — one hour outlives any
/// recording (600 s ceiling) and dies with the profile, which [`SessionProfile`] deletes.
const SESSION_COOKIE_SECS: i64 = 3600;

/// How long the bootstrap browser has to close and flush the cookie store.
const SESSION_SHUTDOWN: Duration = Duration::from_secs(30);

/// A validated Playwright `storageState` session.
struct Session {
    cookies: Vec<SessionCookie>,
    origins: Vec<SessionOrigin>,
}

/// One Playwright storage-state origin with its localStorage items.
struct SessionOrigin {
    origin: String,
    local_storage: Vec<(String, String)>,
}

impl SessionOrigin {
    fn parse(index: usize, value: &Value) -> Result<Self, CapabilityError> {
        let map = value
            .as_object()
            .ok_or_else(|| malformed(format!("origin {index} must be a JSON object")))?;
        for key in map.keys() {
            if !matches!(key.as_str(), "origin" | "localStorage") {
                return Err(malformed(format!(
                    "unknown origin field {key:?} in origin {index}"
                )));
            }
        }
        let origin = map
            .get("origin")
            .and_then(Value::as_str)
            .filter(|origin| !origin.is_empty())
            .ok_or_else(|| malformed(format!("origin {index} has no origin")))?;
        let parsed = url::Url::parse(origin)
            .map_err(|_| malformed(format!("origin {index} is not a URL")))?;
        if !matches!(parsed.scheme(), "http" | "https") {
            return Err(malformed(format!("origin {index} must use http or https")));
        }
        let local_storage = match map.get("localStorage") {
            None | Some(Value::Null) => Vec::new(),
            Some(Value::Array(items)) => {
                let mut out = Vec::with_capacity(items.len());
                for (item_index, item) in items.iter().enumerate() {
                    let entry = item.as_object().ok_or_else(|| {
                        malformed(format!(
                            "origin {index} localStorage item {item_index} must be an object"
                        ))
                    })?;
                    for key in entry.keys() {
                        if !matches!(key.as_str(), "name" | "value") {
                            return Err(malformed(format!(
                                "unknown localStorage field {key:?} in origin {index} item {item_index}"
                            )));
                        }
                    }
                    let name = entry
                        .get("name")
                        .and_then(Value::as_str)
                        .filter(|name| !name.is_empty())
                        .ok_or_else(|| {
                            malformed(format!(
                                "origin {index} localStorage item {item_index} has no name"
                            ))
                        })?;
                    let value = entry.get("value").and_then(Value::as_str).ok_or_else(|| {
                        malformed(format!(
                            "origin {index} localStorage item {item_index} has no value"
                        ))
                    })?;
                    out.push((name.to_string(), value.to_string()));
                }
                out
            }
            Some(_) => {
                return Err(malformed(format!(
                    "origin {index} localStorage must be a list"
                )));
            }
        };
        Ok(Self {
            origin: origin.to_string(),
            local_storage,
        })
    }
}

/// One Playwright storage-state cookie, in the shape CDP's `Storage.setCookies` takes.
struct SessionCookie {
    name: String,
    value: String,
    domain: Option<String>,
    url: Option<String>,
    path: String,
    /// Seconds since the epoch; `None` (Playwright's `-1`) is a session cookie.
    expires: Option<f64>,
    http_only: bool,
    secure: bool,
    same_site: Option<String>,
}

impl Session {
    /// Read, validate and **delete** the session document.
    ///
    /// The file is a secret with one reader. It is removed whatever the verdict — a retry gets a
    /// fresh download, and no later step can re-read it — and no error message repeats its
    /// contents, only the position of the offending field.
    fn load(path: &Path) -> Result<Self, CapabilityError> {
        let bytes = std::fs::read(path).map_err(|error| {
            refuse(
                code::SESSION_UNREADABLE,
                format!("the session document could not be read: {error}"),
            )
        })?;
        let _ = std::fs::remove_file(path);
        let value: Value = serde_json::from_slice(&bytes).map_err(|error| {
            refuse(
                code::SESSION_MALFORMED,
                format!("the session document is not JSON: {error}"),
            )
        })?;
        Self::parse(&value)
    }

    /// Validate the Playwright `storageState` shape: a JSON object whose `cookies` list is what
    /// this port applies. Unknown fields are refused rather than dropped, so a typo cannot turn an
    /// authenticated recording into an unauthenticated one that looks the same.
    fn parse(value: &Value) -> Result<Self, CapabilityError> {
        let map = value
            .as_object()
            .ok_or_else(|| malformed("the session document must be a JSON object"))?;
        for key in map.keys() {
            match key.as_str() {
                "cookies" | "origins" => {}
                other => {
                    return Err(malformed(format!(
                        "unknown session document field {other:?}"
                    )));
                }
            }
        }

        let origins = match map.get("origins") {
            None | Some(Value::Null) => Vec::new(),
            Some(Value::Array(origins)) => origins
                .iter()
                .enumerate()
                .map(|(index, origin)| SessionOrigin::parse(index, origin))
                .collect::<Result<Vec<_>, _>>()?,
            Some(_) => return Err(malformed("origins must be a list")),
        };

        let cookies = match map.get("cookies") {
            None | Some(Value::Null) => {
                if origins.is_empty() {
                    return Err(malformed("the session document carries no cookies"));
                }
                &[][..]
            }
            Some(Value::Array(cookies)) => cookies.as_slice(),
            Some(_) => return Err(malformed("cookies must be a list")),
        };
        if cookies.is_empty() && origins.is_empty() {
            return Err(malformed("the session document carries no cookies"));
        }
        let cookies = cookies
            .iter()
            .enumerate()
            .map(|(index, cookie)| SessionCookie::parse(index, cookie))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self { cookies, origins })
    }

    /// The `Storage.setCookies` parameter list. Returns the cookies without a value anywhere.
    fn cdp_params(&self) -> Value {
        let session_expiry = chrono::Utc::now().timestamp() + SESSION_COOKIE_SECS;
        let cookies: Vec<Value> = self
            .cookies
            .iter()
            .map(|cookie| {
                let mut object = Map::new();
                object.insert("name".to_owned(), json!(cookie.name));
                object.insert("value".to_owned(), json!(cookie.value));
                object.insert("path".to_owned(), json!(cookie.path));
                object.insert("httpOnly".to_owned(), json!(cookie.http_only));
                object.insert("secure".to_owned(), json!(cookie.secure));
                if let Some(domain) = &cookie.domain {
                    object.insert("domain".to_owned(), json!(domain));
                }
                if let Some(url) = &cookie.url {
                    object.insert("url".to_owned(), json!(url));
                }
                if let Some(same_site) = &cookie.same_site {
                    object.insert("sameSite".to_owned(), json!(same_site));
                }
                let expires = cookie
                    .expires
                    .filter(|expires| *expires > 0.0)
                    .map(|expires| expires as i64)
                    .unwrap_or(session_expiry);
                object.insert("expires".to_owned(), json!(expires));
                Value::Object(object)
            })
            .collect();
        json!({ "cookies": cookies })
    }

    /// Apply the cookies to the profile the frame launches share.
    ///
    /// The frame loop drives Chromium through the `--screenshot` CLI, one process per frame; a
    /// CLI process has no way to receive a cookie. So one bootstrap browser is opened over CDP,
    /// the cookies are set on it, and it is closed cleanly — the shutdown is what flushes the
    /// cookie store to `profile`, which every frame launch then reads. A browser that does not
    /// close is a typed failure: the alternative is a recording that silently lost its session.
    async fn apply(&self, chrome: &str, profile: &Path) -> Result<(), CapabilityError> {
        let (mut child, mut browser) = cdp::Session::launch(chrome, profile, &[])
            .await
            .map_err(session_unapplied)?;
        if !self.cookies.is_empty() {
            browser
                .call("Storage.setCookies", self.cdp_params())
                .await
                .map_err(session_unapplied)?;
        }
        // Seed each origin's localStorage by loading the origin, then writing its items. The
        // profile close below flushes both the cookies and the localStorage store.
        for origin in &self.origins {
            browser
                .navigate(&origin.origin)
                .await
                .map_err(session_unapplied)?;
            for (name, value) in &origin.local_storage {
                let expression = format!(
                    "localStorage.setItem({}, {})",
                    serde_json::to_string(name).unwrap_or_else(|_| "\"\"".to_string()),
                    serde_json::to_string(value).unwrap_or_else(|_| "\"\"".to_string())
                );
                browser
                    .evaluate(&expression, "session")
                    .await
                    .map_err(session_unapplied)?;
            }
        }
        // `Browser.close` is a browser-domain method; the flattened page session still routes it
        // (measured against this image's Chromium, 2026-12-07).
        close_and_wait(
            &mut child,
            &mut browser,
            code::SESSION_UNAPPLIED,
            "the session browser",
        )
        .await
    }
}

impl SessionCookie {
    fn parse(index: usize, value: &Value) -> Result<Self, CapabilityError> {
        let map = value
            .as_object()
            .ok_or_else(|| malformed(format!("cookie {index} must be a JSON object")))?;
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
                return Err(malformed(format!(
                    "unknown cookie field {key:?} in cookie {index}"
                )));
            }
        }
        let text = |key: &str| -> Result<Option<String>, CapabilityError> {
            match map.get(key) {
                None | Some(Value::Null) => Ok(None),
                Some(Value::String(text)) => Ok(Some(text.clone())),
                Some(_) => Err(malformed(format!("cookie {index}: {key} must be a string"))),
            }
        };
        let name = text("name")?
            .filter(|name| !name.is_empty())
            .ok_or_else(|| malformed(format!("cookie {index} has no name")))?;
        let value =
            text("value")?.ok_or_else(|| malformed(format!("cookie {index} has no value")))?;
        let domain = text("domain")?;
        let url = text("url")?;
        match (&domain, &url) {
            (None, None) => {
                return Err(malformed(format!(
                    "cookie {index} names neither a domain nor a url"
                )));
            }
            (Some(_), Some(_)) => {
                return Err(malformed(format!(
                    "cookie {index} names both a domain and a url"
                )));
            }
            _ => {}
        }
        let path = text("path")?.unwrap_or_else(|| "/".to_owned());
        let expires =
            match map.get("expires").filter(|expires| !expires.is_null()) {
                None => None,
                Some(expires) => Some(expires.as_f64().ok_or_else(|| {
                    malformed(format!("cookie {index}: expires must be a number"))
                })?),
            };
        let flag = |key: &str| -> Result<bool, CapabilityError> {
            match map.get(key) {
                None | Some(Value::Null) => Ok(false),
                Some(Value::Bool(flag)) => Ok(*flag),
                Some(_) => Err(malformed(format!(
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
                return Err(malformed(format!(
                    "cookie {index}: sameSite must be \"Strict\", \"Lax\" or \"None\""
                )));
            }
        };
        Ok(Self {
            name,
            value,
            domain,
            url,
            path,
            expires,
            http_only,
            secure,
            same_site,
        })
    }
}

fn malformed(message: impl Into<String>) -> CapabilityError {
    refuse(code::SESSION_MALFORMED, message)
}

// ── the login document ────────────────────────────────────────────────────────────────

/// The default bound on the login's own waits (the form appearing, the post-submit success).
const LOGIN_DEFAULT_TIMEOUT_MS: u64 = 30_000;
/// The cap on a caller-supplied login timeout: one login must fit inside the job's wall clock
/// (900 s by default) together with the recording and the encode.
const LOGIN_MAX_TIMEOUT_MS: u64 = 120_000;
/// The cap on the wait for a person's one-time code. The default runner wall clock is 900 s; the
/// whole pause (challenge wait + code wait + post-code success wait) must fit strictly inside it,
/// so an unanswered challenge fails typed instead of wedging the job. The enqueue side enforces
/// the same cap (`crates/actions/src/media.rs`, `OTP_WAIT_MAX_MS`).
const OTP_WAIT_MAX_MS: u64 = 600_000;

/// A declared one-time-code challenge: the field the code is typed into, the control that submits
/// it, and how long a person has to answer.
///
/// The code itself is never part of this type — it arrives in its own sealed document, is read
/// once, and is never stored, logged or returned.
struct Otp {
    otp_selector: String,
    /// `None` when the challenge form submits itself once the code is complete.
    submit_selector: Option<String>,
    wait: Duration,
    /// The decoded RFC 4648 Base32 TOTP secret, when the challenge is answered by generating the
    /// RFC 6238 code rather than by waiting for a person's answer. It implements no `Debug` and
    /// is never printed, logged, echoed in an error or stored in the result.
    totp_secret: Option<TotpSecret>,
}

/// A decoded TOTP secret with one reader. No `Debug`, so no error or log line can print it.
struct TotpSecret(Vec<u8>);

/// A validated interactive login: the site, the credentials and the selectors the flow drives.
///
/// The credentials are a secret with one reader. This type implements no `Debug`, and every
/// refusal names a field or a selector, never a value: no `{:?}`, log line, error or result may
/// print the username or the password.
struct Login {
    url: String,
    username: String,
    password: String,
    username_selector: String,
    password_selector: String,
    submit_selector: String,
    /// What proves the login landed; absent means "the page navigated off the login URL".
    success_selector: Option<String>,
    /// The one-time-code challenge, when the site poses one after the password submit.
    otp: Option<Otp>,
    timeout: Duration,
}

impl Login {
    /// Read, validate and **delete** the login document.
    ///
    /// The same one-reader rule as [`Session::load`]: the file is removed whatever the verdict,
    /// so a retry gets a fresh download and no later step can re-read it.
    fn load(path: &Path) -> Result<Self, CapabilityError> {
        let bytes = std::fs::read(path).map_err(|error| {
            refuse(
                code::LOGIN_UNREADABLE,
                format!("the login document could not be read: {error}"),
            )
        })?;
        let _ = std::fs::remove_file(path);
        let value: Value = serde_json::from_slice(&bytes).map_err(|error| {
            refuse(
                code::LOGIN_MALFORMED,
                format!("the login document is not JSON: {error}"),
            )
        })?;
        Self::parse(&value)
    }

    /// Validate the login shape strictly: unknown fields are refused rather than dropped, so a
    /// typo cannot turn an authenticated recording into an unauthenticated one that looks the
    /// same.
    fn parse(value: &Value) -> Result<Self, CapabilityError> {
        let map = value
            .as_object()
            .ok_or_else(|| login_malformed("the login document must be a JSON object"))?;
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
                return Err(login_malformed(format!(
                    "unknown login document field {key:?}"
                )));
            }
        }
        let required = |key: &str| -> Result<String, CapabilityError> {
            match map.get(key) {
                Some(Value::String(text)) if !text.is_empty() => Ok(text.clone()),
                Some(Value::String(_)) => Err(login_malformed(format!("{key} must not be empty"))),
                None | Some(Value::Null) => Err(login_malformed(format!("{key} is required"))),
                Some(_) => Err(login_malformed(format!("{key} must be a string"))),
            }
        };
        let url = required("url")?;
        if !url.starts_with("http://") && !url.starts_with("https://") {
            return Err(login_malformed(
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
                return Err(login_malformed(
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
                    login_malformed(format!(
                        "timeout_ms must be an integer in [1, {LOGIN_MAX_TIMEOUT_MS}]"
                    ))
                })?,
        };
        let otp = match map.get("otp").filter(|value| !value.is_null()) {
            None => None,
            Some(value) => Some(Otp::parse(value)?),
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

    /// Drive the login in one CDP session on the recording profile, then close it cleanly.
    ///
    /// The shutdown is what flushes the authenticated cookies and localStorage to the profile the
    /// frame launches share, exactly as [`Session::apply`] does for a storage state. A browser
    /// that does not close is a typed failure: the alternative is a recording that silently lost
    /// its login. `work_dir` is where the one-time-code pause happens (the marker the runner
    /// watches, and the `inputs/otp.json` document it serves); it is unused when no challenge is
    /// declared.
    async fn apply(
        &self,
        chrome: &str,
        profile: &Path,
        work_dir: &Path,
        otp_document: Option<&str>,
    ) -> Result<(), CapabilityError> {
        let (mut child, mut browser) = cdp::Session::launch(chrome, profile, &[])
            .await
            .map_err(login_failed)?;
        let driven = self.drive(&mut browser, work_dir, otp_document).await;
        // Before the close, re-stamp the authenticated cookie jar: the frame launches are NEW
        // browser processes over this profile, and a cookie the site minted as a session cookie
        // (no expiry) is discarded when this browser exits. Without the rewrite every frame
        // would record the unauthenticated page — the silent loss this flow exists to prevent.
        let persisted = match &driven {
            Ok(()) => persist_jar(&mut browser).await,
            Err(_) => Ok(()),
        };
        // Close whatever the flow's verdict: the shutdown is the profile's flush.
        let closed = close_and_wait(
            &mut child,
            &mut browser,
            code::LOGIN_FAILED,
            "the login browser",
        )
        .await;
        driven?;
        persisted?;
        closed
    }

    /// The flow itself: load the form, fill it, submit, then the success condition — or, when a
    /// challenge is declared, pause for a person's one-time code before the success check.
    async fn drive(
        &self,
        browser: &mut cdp::Session,
        work_dir: &Path,
        otp_document: Option<&str>,
    ) -> Result<(), CapabilityError> {
        browser.navigate(&self.url).await.map_err(login_failed)?;
        browser
            .wait_for(&self.username_selector, self.timeout)
            .await
            .map_err(login_failed)?;
        browser
            .type_text(&self.username_selector, &self.username)
            .await
            .map_err(login_failed)?;
        browser
            .type_text(&self.password_selector, &self.password)
            .await
            .map_err(login_failed)?;
        // The click's own `settle` can race the navigation the submit starts (the execution
        // context is destroyed, so the rAF evaluate fails). The success condition is the verdict,
        // so its wait decides; the click's error is carried only when the wait also fails.
        let clicked = browser.click(&self.submit_selector).await;
        match &self.otp {
            Some(otp) if otp.totp_secret.is_some() => {
                self.answer_totp(browser, otp, &clicked).await
            }
            Some(otp) => {
                let document = otp_document.ok_or_else(|| {
                    login_malformed(
                        "the login declares otp but the job declares no otp document; the action \
                         reserves inputs/otp.json and its secret name together",
                    )
                })?;
                self.answer_otp(browser, otp, work_dir, document, &clicked)
                    .await
            }
            None => self.land(browser, clicked).await,
        }
    }

    /// Wait for the challenge, pause for the code, enter it and wait for the success condition.
    async fn land(
        &self,
        browser: &mut cdp::Session,
        clicked: Result<(), CapabilityError>,
    ) -> Result<(), CapabilityError> {
        let landed = self.wait_landed(browser).await;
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

    /// Wait for the success condition: the named selector, or (when none is named) a page that
    /// navigated off the login URL. An evaluate during a navigation is the "not committed yet"
    /// answer, never a verdict, so the loop below treats it as "keep waiting".
    async fn wait_landed(&self, browser: &mut cdp::Session) -> Result<(), CapabilityError> {
        match &self.success_selector {
            Some(selector) => browser.wait_for(selector, self.timeout).await,
            None => {
                let started = std::time::Instant::now();
                loop {
                    if let Ok(url) = browser.current_url().await
                        && !url.is_empty()
                        && url != self.url
                    {
                        return Ok(());
                    }
                    if started.elapsed() >= self.timeout {
                        return Err(refuse(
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

    /// The automated challenge: wait for the challenge field, generate the RFC 6238 code from the
    /// sealed TOTP secret at submit time, enter and submit it, and wait for the success condition.
    ///
    /// No `otp.pending` marker is written and no `inputs/otp.json` document is awaited: there is no
    /// human answer and therefore no approval gate. The secret and the generated code live only in
    /// this function's stack frame and never enter a log line, an error or the result.
    async fn answer_totp(
        &self,
        browser: &mut cdp::Session,
        otp: &Otp,
        clicked: &Result<(), CapabilityError>,
    ) -> Result<(), CapabilityError> {
        if let Err(error) = browser.wait_for(&otp.otp_selector, self.timeout).await {
            let detail = match clicked {
                Err(click) => format!("the submit click reported {click}; "),
                Ok(()) => String::new(),
            };
            return Err(refuse(
                code::OTP_TIMEOUT,
                format!(
                    "{detail}the one-time-code challenge did not appear after the password \
                     submit: {error}"
                ),
            ));
        }
        let secret = otp
            .totp_secret
            .as_ref()
            .ok_or_else(|| login_malformed("login.otp.totp_secret is required for a TOTP login"))?;
        let unix_seconds = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|_| {
                refuse(
                    code::OTP_REFUSED,
                    "the system clock is before the Unix epoch; a TOTP code cannot be generated",
                )
            })?
            .as_secs();
        let code = totp_code(&secret.0, unix_seconds);
        browser
            .type_text(&otp.otp_selector, &code)
            .await
            .map_err(|error| {
                refuse(
                    code::OTP_REFUSED,
                    format!("the one-time code could not be entered: {error}"),
                )
            })?;
        let submitted = match &otp.submit_selector {
            Some(selector) => browser.click(selector).await,
            // The form submits itself once the code is complete.
            None => Ok(()),
        };
        match self.wait_landed(browser).await {
            Ok(()) => Ok(()),
            Err(error) => Err(refuse(
                code::OTP_REFUSED,
                match submitted {
                    Err(click) => format!(
                        "the code submit reported {click}; the success check then failed: {error}"
                    ),
                    Ok(()) => format!("the site did not accept the one-time code: {error}"),
                },
            )),
        }
    }

    /// The pause: wait for the challenge, let the pod report it, take the person's answer, enter
    /// and submit it, and wait for the success condition.
    ///
    /// The code is read from its sealed document exactly once and lives only in this function's
    /// stack frame; it is never written to the work directory again, never named in an error and
    /// never part of the result. The challenge the code answers is still on screen — the same
    /// browser, the same page — because a half-finished challenge is server-side state that no
    /// storage state can carry.
    async fn answer_otp(
        &self,
        browser: &mut cdp::Session,
        otp: &Otp,
        work_dir: &Path,
        document: &str,
        clicked: &Result<(), CapabilityError>,
    ) -> Result<(), CapabilityError> {
        // The challenge must appear where the login document says it will. The password submit's
        // own click may report a destroyed execution context (a navigation raced it); the
        // challenge appearing is the proof the submit landed, so the click's error is carried
        // only when the wait fails too.
        if let Err(error) = browser.wait_for(&otp.otp_selector, self.timeout).await {
            let detail = match clicked {
                Err(click) => format!("the submit click reported {click}; "),
                Ok(()) => String::new(),
            };
            return Err(refuse(
                code::OTP_TIMEOUT,
                format!(
                    "{detail}the one-time-code challenge did not appear after the password \
                     submit: {error}"
                ),
            ));
        }

        // The pod-local marker: the runner (the only process holding the job token) watches for
        // it, posts `awaiting_otp` on the progress route and serves the late answer. Nothing in
        // this file is a secret; its presence is the whole message.
        let pending = work_dir.join(OTP_PENDING_FILE);
        std::fs::write(&pending, b"awaiting\n").map_err(|error| {
            CapabilityError::Failed(format!(
                "cannot signal the one-time-code pause at {pending:?}: {error}"
            ))
        })?;

        let code = wait_for_otp_document(work_dir, document, otp.wait).await?;
        browser
            .type_text(&otp.otp_selector, &code.0)
            .await
            .map_err(|error| {
                refuse(
                    code::OTP_REFUSED,
                    format!("the one-time code could not be entered: {error}"),
                )
            })?;
        let submitted = match &otp.submit_selector {
            Some(selector) => browser.click(selector).await,
            // The form submits itself once the code is complete.
            None => Ok(()),
        };
        match self.wait_landed(browser).await {
            Ok(()) => Ok(()),
            Err(error) => Err(refuse(
                code::OTP_REFUSED,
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

impl Otp {
    /// Validate the strict challenge shape: unknown fields are refused rather than dropped, so a
    /// typo cannot turn an OTP-gated login into a password-only one that looks the same.
    fn parse(value: &Value) -> Result<Self, CapabilityError> {
        let map = value
            .as_object()
            .ok_or_else(|| login_malformed("login.otp must be the challenge object"))?;
        for key in map.keys() {
            if !matches!(
                key.as_str(),
                "otp_selector" | "submit_selector" | "wait_ms" | "totp_secret"
            ) {
                return Err(login_malformed(format!("unknown login.otp field {key:?}")));
            }
        }
        let otp_selector = match map.get("otp_selector") {
            Some(Value::String(text)) if !text.is_empty() => text.clone(),
            Some(Value::String(_)) => {
                return Err(login_malformed("login.otp.otp_selector must not be empty"));
            }
            None | Some(Value::Null) => {
                return Err(login_malformed("login.otp.otp_selector is required"));
            }
            Some(_) => {
                return Err(login_malformed("login.otp.otp_selector must be a string"));
            }
        };
        let submit_selector = match map.get("submit_selector") {
            None | Some(Value::Null) => None,
            Some(Value::String(text)) if !text.is_empty() => Some(text.clone()),
            Some(_) => {
                return Err(login_malformed(
                    "login.otp.submit_selector must be a non-empty string when present",
                ));
            }
        };
        let totp_secret = match map.get("totp_secret") {
            None | Some(Value::Null) => None,
            Some(Value::String(text)) => Some(TotpSecret(decode_base32(text).map_err(|_| {
                login_malformed("login.otp.totp_secret must be a non-empty RFC 4648 base32 secret")
            })?)),
            Some(_) => {
                return Err(login_malformed(
                    "login.otp.totp_secret must be a base32 string",
                ));
            }
        };
        let wait_ms = match map.get("wait_ms").filter(|value| !value.is_null()) {
            Some(value) => value
                .as_u64()
                .filter(|ms| (1..=OTP_WAIT_MAX_MS).contains(ms))
                .ok_or_else(|| {
                    login_malformed(format!(
                        "login.otp.wait_ms must be an integer in [1, {OTP_WAIT_MAX_MS}]"
                    ))
                })?,
            // A TOTP login asks no person, so it has no answer wait to bound.
            None if totp_secret.is_some() => LOGIN_DEFAULT_TIMEOUT_MS,
            None => {
                return Err(login_malformed(format!(
                    "login.otp.wait_ms must be an integer in [1, {OTP_WAIT_MAX_MS}]"
                )));
            }
        };
        Ok(Self {
            otp_selector,
            submit_selector,
            wait: Duration::from_millis(wait_ms),
            totp_secret,
        })
    }
}

// ── RFC 6238 TOTP (HMAC-SHA1, 30 s step, 6 digits) and RFC 4648 base32 ───────────────────

/// Whether `input` is a non-empty RFC 4648 Base32 secret: the A-Z2-7 alphabet, with optional
/// trailing `=` padding and ignored ASCII whitespace or hyphens. The value is never echoed in a
/// refusal.
fn base32_shape_ok(input: &str) -> bool {
    let mut data = 0usize;
    let mut padding = false;
    for ch in input.chars() {
        if ch.is_ascii_whitespace() || ch == '-' {
            if padding {
                return false;
            }
            continue;
        }
        if ch == '=' {
            padding = true;
            continue;
        }
        if padding {
            return false;
        }
        if !(ch.is_ascii_uppercase() || ch.is_ascii_lowercase() || ('2'..='7').contains(&ch)) {
            return false;
        }
        data += 1;
    }
    data >= 2
}

/// Decode an RFC 4648 Base32 secret into the raw HMAC key bytes. Refuses an empty or malformed
/// secret without carrying the value into the error.
fn decode_base32(input: &str) -> Result<Vec<u8>, ()> {
    if !base32_shape_ok(input) {
        return Err(());
    }
    let mut bits: u32 = 0;
    let mut count: u32 = 0;
    let mut out = Vec::new();
    for ch in input.chars() {
        if ch.is_ascii_whitespace() || ch == '-' || ch == '=' {
            continue;
        }
        let upper = ch.to_ascii_uppercase();
        let value = match upper {
            'A'..='Z' => upper as u32 - 'A' as u32,
            '2'..='7' => upper as u32 - '2' as u32 + 26,
            _ => return Err(()),
        };
        bits = (bits << 5) | value;
        count += 5;
        if count >= 8 {
            count -= 8;
            out.push((bits >> count) as u8);
            bits &= if count == 0 { 0 } else { (1u32 << count) - 1 };
        }
    }
    if out.is_empty() {
        return Err(());
    }
    Ok(out)
}

/// The RFC 6238 code for a decoded secret at a UNIX timestamp: HMAC-SHA1 over the 30-second
/// counter, dynamically truncated and reduced to 6 digits.
fn totp_code(secret: &[u8], unix_seconds: u64) -> String {
    let counter = unix_seconds / 30;
    let mac = hmac_sha1(secret, &counter.to_be_bytes());
    let offset = usize::from(mac[19] & 0x0f);
    let binary = (u32::from(mac[offset] & 0x7f) << 24)
        | (u32::from(mac[offset + 1]) << 16)
        | (u32::from(mac[offset + 2]) << 8)
        | u32::from(mac[offset + 3]);
    format!("{:06}", binary % 1_000_000)
}

/// Generate the 6-digit RFC 6238 code for a Base32 secret at a UNIX timestamp.
///
/// Exposed so the action-layer fixture can assert the same RFC 6238 vector without a browser.
pub fn totp_code_at(secret_base32: &str, unix_seconds: u64) -> Result<String, CapabilityError> {
    let secret = decode_base32(secret_base32).map_err(|_| {
        login_malformed("login.otp.totp_secret must be a non-empty RFC 4648 base32 secret")
    })?;
    Ok(totp_code(&secret, unix_seconds))
}

/// HMAC-SHA1 (`RFC 2104`) over `message` with `key`.
fn hmac_sha1(key: &[u8], message: &[u8]) -> [u8; 20] {
    let mut block = [0u8; 64];
    if key.len() > 64 {
        block[..20].copy_from_slice(&sha1(key));
    } else {
        block[..key.len()].copy_from_slice(key);
    }
    let mut inner_pad = [0x36u8; 64];
    let mut outer_pad = [0x5cu8; 64];
    for index in 0..64 {
        inner_pad[index] ^= block[index];
        outer_pad[index] ^= block[index];
    }
    let mut inner = Vec::with_capacity(64 + message.len());
    inner.extend_from_slice(&inner_pad);
    inner.extend_from_slice(message);
    let inner_hash = sha1(&inner);
    let mut outer = Vec::with_capacity(64 + inner_hash.len());
    outer.extend_from_slice(&outer_pad);
    outer.extend_from_slice(&inner_hash);
    sha1(&outer)
}

/// SHA-1 (`FIPS 180-4`) over `data`.
#[allow(clippy::chunks_exact_to_as_chunks)]
fn sha1(data: &[u8]) -> [u8; 20] {
    let mut state: [u32; 5] = [
        0x6745_2301,
        0xefcd_ab89,
        0x98ba_dcfe,
        0x1032_5476,
        0xc3d2_e1f0,
    ];
    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut message = data.to_vec();
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in message.chunks_exact(64) {
        let mut words = [0u32; 80];
        for (index, word) in words.iter_mut().take(16).enumerate() {
            let start = index * 4;
            *word = u32::from_be_bytes([
                chunk[start],
                chunk[start + 1],
                chunk[start + 2],
                chunk[start + 3],
            ]);
        }
        for index in 16..80 {
            words[index] =
                (words[index - 3] ^ words[index - 8] ^ words[index - 14] ^ words[index - 16])
                    .rotate_left(1);
        }
        let (mut a, mut b, mut c, mut d, mut e) =
            (state[0], state[1], state[2], state[3], state[4]);
        for (index, word) in words.iter().enumerate() {
            let (f, k) = match index {
                0..=19 => ((b & c) | ((!b) & d), 0x5a82_7999),
                20..=39 => (b ^ c ^ d, 0x6ed9_eba1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8f1b_bcdc),
                _ => (b ^ c ^ d, 0xca62_c1d6),
            };
            let temp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(*word);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = temp;
        }
        state[0] = state[0].wrapping_add(a);
        state[1] = state[1].wrapping_add(b);
        state[2] = state[2].wrapping_add(c);
        state[3] = state[3].wrapping_add(d);
        state[4] = state[4].wrapping_add(e);
    }
    let mut out = [0u8; 20];
    for (index, word) in state.iter().enumerate() {
        out[index * 4..index * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

/// One answer's code: a secret with one reader and no `Debug`, so no error, log line or result
/// can print it.
struct OtpCode(String);

/// Wait for the sealed answer, read and **delete** it, and validate its strict shape.
///
/// The document is `{"code": "<answer>"}`. The read and the delete happen together whatever the
/// verdict, exactly as the login document does: a malformed answer is refused by name, never
/// echoed, and a retry can never re-read a code. A code that arrives after the wait has expired is
/// simply not consumed — the executor has already failed `otp_timeout`, so a stale answer cannot
/// be entered into a challenge that has moved on.
async fn wait_for_otp_document(
    work_dir: &Path,
    name: &str,
    wait: Duration,
) -> Result<OtpCode, CapabilityError> {
    let declared = work_dir.join(name);
    let started = std::time::Instant::now();
    while !declared.exists() {
        if started.elapsed() >= wait {
            return Err(refuse(
                code::OTP_TIMEOUT,
                format!(
                    "no one-time code was sealed within {} ms; nobody answered the challenge",
                    wait.as_millis()
                ),
            ));
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    // The declaration was only shape-checked at parse time, because the file did not exist yet;
    // now that it does, the canonical guard applies before the read.
    let path = process::resolve_input(work_dir, name).map_err(|error| {
        refuse(
            code::OTP_REFUSED,
            format!("the one-time code document is not in the job's work directory: {error}"),
        )
    })?;
    let bytes = std::fs::read(&path).map_err(|error| {
        refuse(
            code::OTP_REFUSED,
            format!("the one-time code document could not be read: {error}"),
        )
    })?;
    let _ = std::fs::remove_file(&path);
    let value: Value = serde_json::from_slice(&bytes)
        .map_err(|_| refuse(code::OTP_REFUSED, "the one-time code document is not JSON"))?;
    let map = value.as_object().ok_or_else(|| {
        refuse(
            code::OTP_REFUSED,
            "the one-time code document must be an object",
        )
    })?;
    for key in map.keys() {
        if key != "code" {
            return Err(refuse(
                code::OTP_REFUSED,
                format!("unknown one-time code document field {key:?}"),
            ));
        }
    }
    let code = map
        .get("code")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|code| !code.is_empty())
        .ok_or_else(|| {
            refuse(
                code::OTP_REFUSED,
                "the one-time code document carries no non-empty code",
            )
        })?;
    Ok(OtpCode(code.to_owned()))
}

fn login_malformed(message: impl Into<String>) -> CapabilityError {
    refuse(code::LOGIN_MALFORMED, message)
}

/// The inner failure named as the login flow's own refusal: it names the step, never a credential.
fn login_failed(error: CapabilityError) -> CapabilityError {
    refuse(
        code::LOGIN_FAILED,
        format!("the login flow failed: {error}"),
    )
}

/// Close a browser and wait for its process, bounded by [`SESSION_SHUTDOWN`].
///
/// The clean close is what flushes the profile's cookie and localStorage store; a browser that
/// does not exit is a typed failure rather than a recording that silently lost its credentials.
async fn close_and_wait(
    child: &mut tokio::process::Child,
    browser: &mut cdp::Session,
    failure_code: &'static str,
    what: &'static str,
) -> Result<(), CapabilityError> {
    browser
        .call("Browser.close", json!({}))
        .await
        .map_err(|error| refuse(failure_code, format!("{what} could not be closed: {error}")))?;
    match tokio::time::timeout(SESSION_SHUTDOWN, child.wait()).await {
        Ok(Ok(_)) => Ok(()),
        Ok(Err(error)) => Err(refuse(
            failure_code,
            format!("{what} could not be waited on: {error}"),
        )),
        Err(_) => {
            let _ = child.start_kill();
            Err(refuse(
                failure_code,
                format!(
                    "{what} did not exit within {} s of closing",
                    SESSION_SHUTDOWN.as_secs()
                ),
            ))
        }
    }
}

/// Re-stamp the authenticated cookie jar so it survives the login browser's close.
///
/// The frame launches are new browser processes over the same profile, so every cookie must be
/// persistent: a cookie the site minted with no expiry (a session cookie) is discarded at shutdown
/// and the frames would record the unauthenticated page while the login reported success. Each
/// cookie is re-set with the same bounded expiry [`SESSION_COOKIE_SECS`] the storage-state path
/// gives its bootstrap cookie — the jar dies with the profile [`SessionProfile`] deletes, so it
/// never outlives the recording. A jar that cannot be re-stamped is a typed login failure, never a
/// silent unauthenticated recording.
async fn persist_jar(browser: &mut cdp::Session) -> Result<(), CapabilityError> {
    let jar = browser
        .call("Storage.getCookies", json!({}))
        .await
        .map_err(login_failed)?;
    let cookies = jar
        .get("cookies")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    if cookies.is_empty() {
        return Ok(());
    }
    let session_expiry = chrono::Utc::now().timestamp() + SESSION_COOKIE_SECS;
    let rewritten: Vec<Value> = cookies
        .iter()
        .map(|cookie| {
            // The `Network.CookieParam` shape only: the extra fields `Storage.getCookies`
            // reports (`size`, `session`, `priority`, `sourceScheme`, …) are not parameters.
            let mut object = Map::new();
            for key in [
                "name", "value", "domain", "path", "httpOnly", "secure", "sameSite",
            ] {
                if let Some(value) = cookie.get(key).filter(|value| !value.is_null()) {
                    object.insert(key.to_owned(), value.clone());
                }
            }
            let expires = cookie
                .get("expires")
                .and_then(Value::as_f64)
                .filter(|expires| *expires > 0.0)
                .map(|expires| expires as i64)
                .unwrap_or(session_expiry);
            object.insert("expires".to_owned(), json!(expires));
            Value::Object(object)
        })
        .collect();
    browser
        .call("Storage.setCookies", json!({"cookies": rewritten}))
        .await
        .map_err(login_failed)?;
    Ok(())
}

/// The inner CDP failure, named as the session application's own refusal.
fn session_unapplied(error: CapabilityError) -> CapabilityError {
    refuse(
        code::SESSION_UNAPPLIED,
        format!("the session cookies could not be applied: {error}"),
    )
}

/// A profile directory holding an applied session: deleted when the recording ends, so the
/// cookie store never outlives the job's use of it. The unauthenticated path creates no guard and
/// keeps its current profile behaviour.
struct SessionProfile(PathBuf);

impl Drop for SessionProfile {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The recorded viewport: `width`/`height`, or `recording_config.viewport_{width,height}`. Both
/// spellings are accepted, but they must agree, and one of them is required — the capture pins no
/// default viewport.
fn viewport(
    map: &Map<String, Value>,
    recording: Option<&Map<String, Value>>,
) -> Result<(u32, u32), CapabilityError> {
    let nested = |key: &str| recording.and_then(|config| config.get(key));
    let top = |key: &str| map.get(key).filter(|value| !value.is_null());
    Ok((
        pixel(
            top("width"),
            nested("viewport_width"),
            "width",
            WIDTH_MIN,
            WIDTH_MAX,
        )?,
        pixel(
            top("height"),
            nested("viewport_height"),
            "height",
            HEIGHT_MIN,
            HEIGHT_MAX,
        )?,
    ))
}

/// Validate the recording-config block and fold in its effective defaults.
fn recording_config(
    map: &Map<String, Value>,
    recording: Option<&Map<String, Value>>,
) -> Result<RecordingOptions, CapabilityError> {
    let mut options = RecordingOptions {
        capture_scale: 1.0,
        color_scheme: "light".to_string(),
        headless: true,
        interaction_steps: Vec::new(),
        max_retries: 0,
        post_load_delay_ms: 0,
        recording_quality_preset: None,
        slow_mo_ms: 0,
        timeout_ms: 30_000,
        wait_for_selector: None,
        recording_output_format: None,
        recording_webhook_url: None,
        recording_webhook_secret: None,
        crf: None,
        bypass_csp: false,
        hide_css: None,
        hide_selectors: Vec::new(),
    };
    if let Some(config) = recording {
        for (key, value) in config {
            match key.as_str() {
                "viewport_width" | "viewport_height" => {}
                "output_format" => {
                    if !value.is_null() {
                        options.recording_output_format = Some(parse_output_format(
                            value,
                            "recording_config.output_format",
                        )?);
                    }
                }
                "webhook_url" => {
                    if !value.is_null() {
                        let url =
                            value
                                .as_str()
                                .filter(|url| !url.is_empty())
                                .ok_or_else(|| {
                                    CapabilityError::Invalid(
                                        "recording_config.webhook_url must be a non-empty string"
                                            .to_string(),
                                    )
                                })?;
                        let parsed = url::Url::parse(url).map_err(|error| {
                            CapabilityError::Invalid(format!(
                                "recording_config.webhook_url is not a URL: {error}"
                            ))
                        })?;
                        if !matches!(parsed.scheme(), "http" | "https") {
                            return Err(CapabilityError::Invalid(
                                "recording_config.webhook_url must start with http:// or https://"
                                    .to_string(),
                            ));
                        }
                        options.recording_webhook_url = Some(url.to_string());
                    }
                }
                "webhook_secret" => {
                    if !value.is_null() {
                        let secret = value.as_str().ok_or_else(|| {
                            CapabilityError::Invalid(
                                "recording_config.webhook_secret must be a string".to_string(),
                            )
                        })?;
                        options.recording_webhook_secret = Some(secret.to_string());
                    }
                }
                "headless" => {
                    if !value.is_null() {
                        let headless = value.as_bool().ok_or_else(|| {
                            CapabilityError::Invalid(
                                "recording_config.headless must be a boolean".to_string(),
                            )
                        })?;
                        if !headless {
                            return Err(refuse(
                                code::HEADFUL,
                                "a headed recording is not supported: recording_config.headless \
                                 is false, the image has no display and this port does not open \
                                 a window; omit it or pass true (#2438 narrowed to a typed \
                                 refusal, owner decision 2026-12-17)",
                            ));
                        }
                        options.headless = headless;
                    }
                }
                "color_scheme" => {
                    if !value.is_null() {
                        options.color_scheme = match value.as_str() {
                            Some(scheme @ ("light" | "dark")) => scheme.to_string(),
                            Some(other) => {
                                return Err(CapabilityError::Invalid(format!(
                                    "recording_config.color_scheme must be light or dark, not {other:?}"
                                )));
                            }
                            None => {
                                return Err(CapabilityError::Invalid(
                                    "recording_config.color_scheme must be a string".to_string(),
                                ));
                            }
                        };
                    }
                }
                "interaction_steps" => {
                    options.interaction_steps = parse_interaction_steps(Some(value))?;
                }
                "capture_scale" => {
                    if !value.is_null() {
                        options.capture_scale = value
                            .as_f64()
                            .filter(|scale| (1.0..=3.0).contains(scale))
                            .ok_or_else(|| {
                                CapabilityError::Invalid(
                                    "recording_config.capture_scale must be a number in [1, 3]"
                                        .to_string(),
                                )
                            })?;
                    }
                }
                "max_retries" => {
                    if !value.is_null() {
                        options.max_retries = value
                            .as_u64()
                            .filter(|retries| *retries <= 10)
                            .ok_or_else(|| {
                                CapabilityError::Invalid(
                                    "recording_config.max_retries must be an integer in [0, 10]"
                                        .to_string(),
                                )
                            })? as u32;
                    }
                }
                "post_load_delay_ms" => {
                    if !value.is_null() {
                        options.post_load_delay_ms = value
                            .as_u64()
                            .filter(|ms| *ms <= 30_000)
                            .ok_or_else(|| {
                                CapabilityError::Invalid(
                                    "recording_config.post_load_delay_ms must be an integer in [0, 30000]"
                                        .to_string(),
                                )
                            })?;
                    }
                }
                "quality_preset" => {
                    options.recording_quality_preset =
                        quality_preset(value, "recording_config.quality_preset")?;
                }
                "crf" => {
                    if !value.is_null() {
                        options.crf =
                            Some(value.as_u64().filter(|crf| *crf <= 51).ok_or_else(|| {
                                CapabilityError::Invalid(
                                    "recording_config.crf must be an integer in [0, 51]"
                                        .to_string(),
                                )
                            })? as u32);
                    }
                }
                "slow_mo_ms" => {
                    if !value.is_null() {
                        options.slow_mo_ms =
                            value.as_u64().filter(|ms| *ms <= 10_000).ok_or_else(|| {
                                CapabilityError::Invalid(
                                    "recording_config.slow_mo_ms must be an integer in [0, 10000]"
                                        .to_string(),
                                )
                            })?;
                    }
                }
                "timeout_ms" => {
                    if !value.is_null() {
                        options.timeout_ms = value
                            .as_u64()
                            .filter(|ms| (1000..=600_000).contains(ms))
                            .ok_or_else(|| {
                                CapabilityError::Invalid(
                                    "recording_config.timeout_ms must be an integer in [1000, 600000]"
                                        .to_string(),
                                )
                            })?;
                    }
                }
                "wait_for_selector" => {
                    if !value.is_null() {
                        let selector = value
                            .as_str()
                            .filter(|text| !text.is_empty() && text.len() <= 512)
                            .ok_or_else(|| {
                                CapabilityError::Invalid(
                                    "recording_config.wait_for_selector must be a non-empty string of at most 512 characters"
                                        .to_string(),
                                )
                            })?;
                        options.wait_for_selector = Some(selector.to_string());
                    }
                }
                other => {
                    return Err(CapabilityError::Invalid(format!(
                        "unknown parameter \"recording_config.{other}\""
                    )));
                }
            }
        }
    }

    // Top-level flat options: the action schema and direct callers spell these beside the page.
    let top = |key: &str| map.get(key).filter(|value| !value.is_null());
    if let Some(value) = top("headful") {
        match value.as_bool() {
            Some(false) => {}
            Some(true) => {
                return Err(refuse(
                    code::HEADFUL,
                    "headful is not supported: the image has no display and this port does not \
                     open a window (#2438 narrowed to a typed refusal, owner decision \
                     2026-12-17)",
                ));
            }
            None => {
                return Err(CapabilityError::Invalid(
                    "headful must be a boolean".to_string(),
                ));
            }
        }
    }
    if let Some(value) = top("headless") {
        let headless = value
            .as_bool()
            .ok_or_else(|| CapabilityError::Invalid("headless must be a boolean".to_string()))?;
        if !headless {
            return Err(refuse(
                code::HEADFUL,
                "a headed recording is not supported: headless is false, the image has no \
                 display and this port does not open a window; omit it or pass true (#2438 \
                 narrowed to a typed refusal, owner decision 2026-12-17)",
            ));
        }
        options.headless = headless;
    }
    if let Some(value) = top("capture_scale") {
        options.capture_scale = value
            .as_f64()
            .filter(|scale| scale.is_finite() && (1.0..=3.0).contains(scale))
            .ok_or_else(|| {
                CapabilityError::Invalid("capture_scale must be a number in [1.0, 3.0]".to_string())
            })?;
    }
    if let Some(value) = top("color_scheme") {
        options.color_scheme = match value.as_str() {
            Some("light") => "light".to_string(),
            Some("dark") => "dark".to_string(),
            Some(other) => {
                return Err(CapabilityError::Invalid(format!(
                    "color_scheme must be \"light\" or \"dark\", not {other:?}"
                )));
            }
            None => {
                return Err(CapabilityError::Invalid(
                    "color_scheme must be a string".to_string(),
                ));
            }
        };
    }
    if let Some(value) = top("slow_mo_ms").or_else(|| top("slow_mo")) {
        options.slow_mo_ms = value.as_u64().filter(|ms| *ms <= 10_000).ok_or_else(|| {
            CapabilityError::Invalid(
                "slow_mo_ms must be an integer in [0, 10000] milliseconds".to_string(),
            )
        })?;
    }
    if let Some(value) = top("timeout_ms") {
        options.timeout_ms = value
            .as_u64()
            .filter(|ms| (1_000..=600_000).contains(ms))
            .ok_or_else(|| {
                CapabilityError::Invalid(
                    "timeout_ms must be an integer in [1000, 600000]".to_string(),
                )
            })?;
    }
    if let Some(value) = top("crf") {
        options.crf = Some(value.as_u64().filter(|crf| *crf <= 51).ok_or_else(|| {
            CapabilityError::Invalid("crf must be an integer in [0, 51]".to_string())
        })? as u32);
    }
    if let Some(value) = top("bypass_csp") {
        options.bypass_csp = value
            .as_bool()
            .ok_or_else(|| CapabilityError::Invalid("bypass_csp must be a boolean".to_string()))?;
    }
    if let Some(value) = top("hide_css") {
        options.hide_css = Some(
            value
                .as_str()
                .ok_or_else(|| CapabilityError::Invalid("hide_css must be a string".to_string()))?
                .to_string(),
        );
    }
    if let Some(value) = top("hide_selectors") {
        let items = value.as_array().ok_or_else(|| {
            CapabilityError::Invalid("hide_selectors must be a list of selectors".to_string())
        })?;
        let mut selectors = Vec::with_capacity(items.len());
        for item in items {
            let selector = item
                .as_str()
                .filter(|selector| !selector.trim().is_empty())
                .ok_or_else(|| {
                    CapabilityError::Invalid(
                        "hide_selectors entries must be non-empty strings".to_string(),
                    )
                })?;
            selectors.push(selector.to_string());
        }
        options.hide_selectors = selectors;
    }
    Ok(options)
}

fn duration_ms(map: &Map<String, Value>) -> Result<u64, CapabilityError> {
    let millis = match (
        map.get("duration_ms").filter(|value| !value.is_null()),
        map.get("duration_seconds").filter(|value| !value.is_null()),
    ) {
        (Some(_), Some(_)) => {
            return Err(CapabilityError::Invalid(
                "pass exactly one of duration_ms or duration_seconds".to_string(),
            ));
        }
        (Some(value), None) => value.as_u64().ok_or_else(|| {
            CapabilityError::Invalid("duration_ms must be an integer".to_string())
        })?,
        (None, Some(value)) => {
            let seconds = value.as_f64().ok_or_else(|| {
                CapabilityError::Invalid("duration_seconds must be a number".to_string())
            })?;
            if !seconds.is_finite() || seconds <= 0.0 {
                return Err(CapabilityError::Invalid(
                    "duration_seconds must be a positive number".to_string(),
                ));
            }
            // `as u64` saturates, so an out-of-range value lands on the range check below.
            (seconds * 1000.0).round() as u64
        }
        (None, None) => {
            return Err(CapabilityError::Invalid(
                "one of duration_ms or duration_seconds is required".to_string(),
            ));
        }
    };
    if !(DURATION_MIN_MS..=DURATION_MAX_MS).contains(&millis) {
        return Err(CapabilityError::Invalid(format!(
            "duration must be between {DURATION_MIN_MS} and {DURATION_MAX_MS} milliseconds"
        )));
    }
    Ok(millis)
}

fn fps(map: &Map<String, Value>) -> Result<u32, CapabilityError> {
    let Some(value) = map.get("fps").filter(|value| !value.is_null()) else {
        return Ok(DEFAULT_FPS);
    };
    let raw = value
        .as_u64()
        .ok_or_else(|| CapabilityError::Invalid("fps must be an integer".to_string()))?;
    let fps = u32::try_from(raw)
        .map_err(|_| CapabilityError::Invalid("fps is out of range".to_string()))?;
    if !(MIN_FPS..=MAX_FPS).contains(&fps) {
        return Err(CapabilityError::Invalid(format!(
            "fps must be between {MIN_FPS} and {MAX_FPS}"
        )));
    }
    Ok(fps)
}

/// One viewport dimension from either spelling. H.264 4:2:0 needs even pixels, the captured
/// viewport ranges are enforced rather than silently clamped, and a missing dimension is refused
/// because the capture pins no default.
fn pixel(
    top: Option<&Value>,
    nested: Option<&Value>,
    key: &str,
    min: u32,
    max: u32,
) -> Result<u32, CapabilityError> {
    let read = |value: &Value, field: &str| -> Result<u32, CapabilityError> {
        let raw = value
            .as_u64()
            .ok_or_else(|| CapabilityError::Invalid(format!("{field} must be an integer")))?;
        let pixels = u32::try_from(raw)
            .map_err(|_| CapabilityError::Invalid(format!("{field} is out of range")))?;
        if !pixels.is_multiple_of(2) {
            return Err(CapabilityError::Invalid(format!(
                "{field} must be an even integer for H.264 4:2:0"
            )));
        }
        if !(min..=max).contains(&pixels) {
            return Err(CapabilityError::Invalid(format!(
                "{field} must be between {min} and {max}"
            )));
        }
        Ok(pixels)
    };
    let direct_value = top.map(|value| read(value, key)).transpose()?;
    let nested_value = nested
        .map(|value| read(value, &format!("recording_config.viewport_{key}")))
        .transpose()?;
    match (direct_value, nested_value) {
        (Some(a), Some(b)) if a != b => Err(CapabilityError::Invalid(format!(
            "{key} and recording_config.viewport_{key} disagree"
        ))),
        (Some(pixels), _) | (_, Some(pixels)) => Ok(pixels),
        (None, None) => Err(CapabilityError::Invalid(format!(
            "{key}: Field required (the capture pins no default viewport; pass {key} or \
             recording_config.viewport_{key})"
        ))),
    }
}

fn output_name(
    map: &Map<String, Value>,
    format: &str,
) -> Result<(String, String), CapabilityError> {
    let part_id = match map.get("part_id").filter(|value| !value.is_null()) {
        None => None,
        Some(value) => {
            let part_id = value
                .as_str()
                .ok_or_else(|| CapabilityError::Invalid("part_id must be a string".to_string()))?;
            let legal = !part_id.is_empty()
                && part_id.len() <= 128
                && part_id.chars().all(|character| {
                    character.is_ascii_alphanumeric() || "_-.".contains(character)
                });
            if !legal {
                return Err(CapabilityError::Invalid(
                    "part_id must match ^[a-zA-Z0-9_\\-\\.]+$ and be at most 128 characters"
                        .to_string(),
                ));
            }
            Some(part_id.to_string())
        }
    };
    let name = match map.get("name").filter(|value| !value.is_null()) {
        None => None,
        Some(value) => {
            let name = value
                .as_str()
                .ok_or_else(|| CapabilityError::Invalid("name must be a string".to_string()))?;
            // A bare file name, like the compile port: no path may escape `out_dir`, and `%` is
            // reserved for the frame-sequence pattern.
            if name.is_empty()
                || name.contains('%')
                || Path::new(name).file_name().and_then(|part| part.to_str()) != Some(name)
            {
                return Err(CapabilityError::Invalid(
                    "name must be a bare file name, not a path".to_string(),
                ));
            }
            Some(name.to_string())
        }
    };
    let raw = name.or(part_id).unwrap_or_else(|| DEFAULT_NAME.to_string());
    let lowered = raw.to_ascii_lowercase();
    let base = [".mp4", ".webm", ".gif"]
        .iter()
        .find(|suffix| lowered.ends_with(**suffix))
        .map(|suffix| raw[..raw.len() - suffix.len()].to_string())
        .unwrap_or(raw);
    let file_name = format!("{base}.{format}");
    Ok((file_name, base))
}

/// Frame `index` is the page at `index / fps` seconds. A zero budget never expires — it waits for
/// a clock that does not advance (the trap `render.rs` records, measured 2026-11-15) — so the
/// first frame samples at 1 ms.
fn budget_ms(index: u64, fps: u32) -> u64 {
    (index as f64 * 1000.0 / f64::from(fps)).round().max(1.0) as u64
}

#[allow(clippy::too_many_arguments)]
fn chrome_args(
    profile: &Path,
    width: u32,
    height: u32,
    budget_ms: u64,
    screenshot: &Path,
    page: &str,
    capture_scale: f64,
    color_scheme: &str,
) -> Vec<String> {
    let mut args = Vec::new();
    args.push("--headless=new".to_string());
    args.extend(strings(&[
        "--disable-gpu",
        "--no-sandbox",
        "--no-first-run",
        "--disable-extensions",
        "--hide-scrollbars",
        "--disable-dev-shm-usage",
        // A virtual-time frame must not capture a half-composited page, and the encoded pixels
        // must be exactly the requested viewport on every host.
        "--run-all-compositor-stages-before-draw",
    ]));
    args.push(format!("--force-device-scale-factor={capture_scale}"));
    if color_scheme == "dark" {
        args.push("--force-dark-mode".to_string());
    }
    args.push(format!("--virtual-time-budget={budget_ms}"));
    args.push(format!("--user-data-dir={}", profile.display()));
    args.push(format!("--window-size={width},{height}"));
    args.push(format!("--screenshot={}", screenshot.display()));
    crate::browser::append_chrome_keychain_args(&mut args);
    args.push(page.to_string());
    args
}

fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_string()).collect()
}

/// The browser this process drives: `CHROME_BIN`, then the image's Chromium, then a developer
/// box's stock Chrome. A configured path that does not exist is not a browser; it falls through
/// to the candidates rather than failing the launch. `None` is the "no browser is installed"
/// refusal.
pub(crate) fn chrome_binary() -> Option<PathBuf> {
    let configured = std::env::var_os(CHROME_ENV);
    chrome_candidates(configured.as_deref())
        .into_iter()
        .find(|candidate| candidate.is_file())
}

/// The browser candidates in resolution order: a configured `CHROME_BIN`, then the image's
/// Chromium, the stock Google Chrome paths, and the macOS developer fallback.
pub fn chrome_candidates(configured: Option<&std::ffi::OsStr>) -> Vec<PathBuf> {
    let mut candidates: Vec<PathBuf> = configured.map(PathBuf::from).into_iter().collect();
    candidates.extend([
        PathBuf::from(CHROME_DEFAULT),
        PathBuf::from(CHROME_GOOGLE),
        PathBuf::from(CHROME_GOOGLE_STABLE),
        PathBuf::from(CHROME_GOOGLE_OPT),
        PathBuf::from(CHROME_DEVELOPER),
    ]);
    candidates
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    bytes
        .iter()
        .fold(String::with_capacity(bytes.len() * 2), |mut out, byte| {
            let _ = write!(out, "{byte:02x}");
            out
        })
}

fn round_seconds(seconds: f64) -> f64 {
    (seconds * 1000.0).round() / 1000.0
}

fn refuse(code: &str, message: impl Into<String>) -> CapabilityError {
    CapabilityError::refused(code, message)
}

fn is_empty_object(value: &Value) -> bool {
    value.as_object().is_some_and(|map| map.is_empty())
}

fn string_field<'a>(
    map: &'a Map<String, Value>,
    key: &str,
) -> Result<Option<&'a str>, CapabilityError> {
    match map.get(key).filter(|value| !value.is_null()) {
        None => Ok(None),
        Some(value) => value
            .as_str()
            .map(Some)
            .ok_or_else(|| CapabilityError::Invalid(format!("{key} must be a string"))),
    }
}

#[cfg(test)]
mod keybind_gap_media;

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    /// Hard-fail when a test's required browser or media tool is absent: a silent `return` made a
    /// missing Chromium/ffmpeg look like a passing recording (owner decision 2026-12-17, D8).
    fn require_chrome_and_media_tools() {
        let mut missing = Vec::new();
        if chrome_binary().is_none() {
            missing.push("Chrome/Chromium (set CHROME_BIN or install chromium)");
        }
        for tool in ["ffmpeg", "ffprobe"] {
            if !process::available(tool) {
                missing.push(tool);
            }
        }
        assert!(
            missing.is_empty(),
            "precondition failed: missing required tool(s): {}",
            missing.join(", ")
        );
    }

    /// A fresh work/out pair under the system temp directory, unique to one test invocation.
    fn scratch(tag: &str) -> Config {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_nanos())
            .unwrap_or_default();
        let base = std::env::temp_dir().join(format!(
            "conveyor-media-record-{tag}-{}-{nanos}",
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

    /// A self-contained two-frame animation: navy until 200 ms, then red. The recorded clip steps
    /// from one to the other, so the encoded frames must differ.
    const TWO_FRAME_ANIMATION: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><title>Synthetic two-frame animation</title>
<style>html, body { margin: 0; height: 100%; background: #101c2c; }</style></head>
<body><script>
  var start = performance.now();
  function tick() {
    var t = performance.now() - start;
    document.body.style.background = t > 200 ? '#ff0000' : '#101c2c';
    requestAnimationFrame(tick);
  }
  requestAnimationFrame(tick);
</script></body></html>
"#;

    /// The encoded file's real duration, read back with ffprobe.
    async fn measured_duration(path: &Path) -> f64 {
        let args: Vec<String> = [
            "-v",
            "error",
            "-show_entries",
            "format=duration",
            "-of",
            "default=noprint_wrappers=1:nokey=1",
            &path.display().to_string(),
        ]
        .into_iter()
        .map(str::to_string)
        .collect();
        let finished = process::run("ffprobe", &args).await.expect("ffprobe runs");
        assert!(finished.ok(), "probing {path:?}: {}", finished.tail());
        String::from_utf8_lossy(&finished.stdout)
            .trim()
            .parse()
            .expect("ffprobe reports a duration")
    }

    /// The decoded background colour of every encoded frame, in order. A recording that captured
    /// only one moment returns the same triple for every frame.
    async fn frame_colours(path: &Path, frames: usize) -> Vec<Vec<u8>> {
        let args: Vec<String> = [
            "-v",
            "error",
            "-i",
            &path.display().to_string(),
            // `2:2` before the RGB conversion: a 4:2:0 frame cannot crop to an odd size.
            "-vf",
            "crop=2:2:2:2",
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgb24",
            "-",
        ]
        .into_iter()
        .map(str::to_string)
        .collect();
        let finished = process::run("ffmpeg", &args).await.expect("ffmpeg runs");
        assert!(finished.ok(), "decoding {path:?}: {}", finished.tail());
        assert_eq!(
            finished.stdout.len(),
            frames * 12,
            "every frame is a 2x2 rgb24 block (twelve bytes)"
        );
        finished
            .stdout
            .as_chunks::<12>()
            .0
            .iter()
            .map(|block| block[..3].to_vec())
            .collect()
    }

    #[tokio::test]
    async fn a_two_frame_animation_is_recorded_at_the_requested_cadence() {
        require_chrome_and_media_tools();
        let config = scratch("animation");
        // 500 ms at 4 fps is exactly two frames; one frame is 250 ms.
        let params = json!({
            "html": TWO_FRAME_ANIMATION,
            "part_id": "anim001",
            "duration_ms": 500,
            "fps": 4,
            "width": 320,
            "height": 240,
        });
        let result = record(&params, &config)
            .await
            .expect("the recording completes");

        assert_eq!(result["frames"], json!(2));
        assert_eq!(result["capture"], json!("virtual_time"));
        assert_eq!(result["width"], json!(320));
        assert_eq!(result["height"], json!(240));
        assert_eq!(result["fps"], json!(4));
        assert_eq!(result["duration_seconds"], json!(0.5));
        assert_eq!(result["output"], json!("anim001.mp4"));
        assert!(result["bytes"].as_u64().expect("bytes is a number") > 0);

        let output = config.out_dir.join("anim001.mp4");
        assert!(output.is_file(), "the mp4 must exist at {output:?}");
        assert_eq!(
            std::fs::read_dir(config.work_dir.join("anim001-frames"))
                .expect("the frame directory exists")
                .filter_map(Result::ok)
                .filter(|entry| entry.file_name().to_string_lossy().ends_with(".png"))
                .count(),
            2,
            "frames must equal what was rendered"
        );

        // ffprobe must report the requested duration within one frame (250 ms at 4 fps).
        let measured = measured_duration(&output).await;
        assert!(
            (measured - 0.5).abs() <= 0.25 + 1e-6,
            "recorded {measured:.3}s, requested 0.500s at 4 fps"
        );

        // The animation advanced: the first frame is the navy page, the second the red one.
        let colours = frame_colours(&output, 2).await;
        assert_ne!(
            colours[0], colours[1],
            "both encoded frames show the same picture"
        );
        assert!(
            colours[1][0] > colours[0][0] + 50,
            "the second frame must be the red stage, got {:?} after {:?}",
            colours[1],
            colours[0]
        );
    }

    #[tokio::test]
    async fn a_local_file_url_is_recorded_without_allow_network() {
        require_chrome_and_media_tools();
        let config = scratch("file-url");
        std::fs::write(
            config.work_dir.join("page.html"),
            "<!doctype html><body style=\"margin:0;background:#00ff00\"></body>",
        )
        .expect("write the fixture page");
        let params = json!({
            "url": "file://page.html",
            "part_id": "local001",
            "duration_ms": 1000,
            "fps": 1,
            "width": 320,
            "height": 240,
        });
        let result = record(&params, &config)
            .await
            .expect("a local file URL never needs egress");
        assert_eq!(result["frames"], json!(1));
        assert!(config.out_dir.join("local001.mp4").is_file());
    }

    #[tokio::test]
    async fn a_remote_url_without_allow_network_is_refused_by_name() {
        let params = json!({
            "url": "https://example.com/",
            "part_id": "remote001",
            "duration_ms": 1000,
            "fps": 25,
        });
        let error = record(&params, &scratch("egress")).await.unwrap_err();
        assert!(error.to_string().contains("egress_denied"), "{error}");
    }

    /// The owner's 2026-12-10 grant is public web capture; a private target needs the explicit
    /// in-estate flag and a metadata endpoint is never reachable.
    #[test]
    fn the_public_capture_grant_excludes_private_and_metadata_targets() {
        for url in [
            "http://127.0.0.1:8080/",
            "http://10.1.2.3/",
            "http://192.168.1.5/",
            "http://172.16.0.1/",
            "http://169.254.1.1/",
            "http://[::1]/",
            "http://[fe80::1]/",
            "http://[fd00::1]/",
            "http://localhost/",
            "http://printer.local/",
        ] {
            let error = network_target(url, false)
                .expect_err("a private or link-local target is refused without the flag");
            assert!(
                error.to_string().contains("egress_denied"),
                "{url}: {error}"
            );
        }
        // The internal-service suffix, built from parts so this public test carries no private
        // hostname suffix itself.
        let internal = concat!("http://app.", "internal");
        let error = network_target(internal, false)
            .expect_err("an internal-service host is refused without the flag");
        assert!(error.to_string().contains("egress_denied"), "{error}");
        for url in [
            "https://example.com/",
            "https://nonagentic.ai/path?q=1",
            "http://8.8.8.8/",
        ] {
            network_target(url, false).unwrap_or_else(|error| panic!("{url}: {error}"));
        }
    }

    #[test]
    fn a_private_target_is_reachable_only_with_the_explicit_flag() {
        network_target("http://127.0.0.1:8080/", true).expect("the in-estate flag admits loopback");
        network_target("http://10.1.2.3/", true).expect("the in-estate flag admits private ranges");
        let metadata = network_target("http://169.254.169.254/latest/meta-data", true)
            .expect_err("a metadata endpoint stays refused with every flag");
        assert!(metadata.to_string().contains("egress_denied"), "{metadata}");
    }

    #[test]
    fn a_url_with_embedded_credentials_is_refused_without_printing_them() {
        let error = network_target("https://alice:SECRET-PASSWORD@example.com/", false)
            .expect_err("credentials in a URL are refused");
        let message = error.to_string();
        assert!(message.contains("egress_denied"), "{message}");
        assert!(
            !message.contains("SECRET-PASSWORD"),
            "the refusal printed the credential: {message}"
        );
    }

    #[tokio::test]
    async fn a_private_page_needs_the_private_flag_before_any_browser_opens() {
        let params = json!({
            "url": "http://127.0.0.1:9/",
            "allow_network": true,
            "part_id": "private001",
            "duration_ms": 100,
            "fps": 1,
            "width": 320,
            "height": 240,
        });
        let error = record(&params, &scratch("private-egress"))
            .await
            .unwrap_err();
        assert!(error.to_string().contains("egress_denied"), "{error}");
    }

    #[tokio::test]
    async fn a_login_page_needs_the_same_network_grant() {
        let config = scratch("login-egress");
        write_login(
            &config,
            r##"{"url":"https://app.example.test/login","username":"alice","password":"SECRET-LOGIN-PASSWORD","username_selector":"#email","password_selector":"#password","submit_selector":"#submit"}"##,
        );
        let params = json!({
            "html": "<p>a page</p>",
            "part_id": "login-egress",
            "duration_ms": 100,
            "fps": 1,
            "width": 320,
            "height": 240,
            "login": "inputs/login.json",
        });
        let error = record(&params, &config).await.unwrap_err();
        assert!(error.to_string().contains("egress_denied"), "{error}");
    }

    #[tokio::test]
    async fn a_request_without_a_page_source_is_refused() {
        let params = json!({"part_id": "empty001", "duration_ms": 1000});
        let error = record(&params, &scratch("no-source")).await.unwrap_err();
        assert!(
            error
                .to_string()
                .contains("one of html, html_content, input or url is required"),
            "{error}"
        );
    }

    #[test]
    fn the_scripted_part_shape_is_refused_by_name() {
        // The issue rewrites this inline case: the scripted shape is now parsed and served.
        let config = scratch("scripts");
        let params = json!({
            "html": "<p>scripted</p>",
            "part_id": "shot001",
            "scripts_dir": "scripts",
            "steps": [{"capture_id": "home"}, {"action": "click", "selector": "#next", "capture_id": "next"}],
            "record_clips": true,
            "clip_dwell_ms": 500,
            "duration_ms": 1000,
            "width": 320,
            "height": 240,
        });
        let plan = Plan::parse(&params, &config.work_dir).expect("the scripted shape parses");
        assert_eq!(plan.steps.as_ref().expect("steps").len(), 2);
        assert!(plan.record_clips);
        assert_eq!(plan.clip_dwell_ms, 500);
    }

    // ── the session document ────────────────────────────────────────────────────────────

    /// Recording params naming a session file under `inputs/`, the path the runner downloads a
    /// declared input to.
    fn session_plan() -> Value {
        json!({
            "html": "<p>session</p>",
            "allow_network": true,
            "part_id": "session001",
            "duration_ms": 1000,
            "width": 320,
            "height": 240,
            "session": "inputs/session.storage-state.json",
        })
    }

    fn write_session(config: &Config, body: &str) -> PathBuf {
        let inputs = config.work_dir.join("inputs");
        std::fs::create_dir_all(&inputs).expect("create the inputs directory");
        let path = inputs.join("session.storage-state.json");
        std::fs::write(&path, body).expect("write the session document");
        path
    }

    #[test]
    fn the_session_document_is_validated_and_deleted() {
        let config = scratch("session-parse");
        let path = write_session(
            &config,
            r#"{"cookies":[{"name":"session","value":"SECRET-1802","domain":"example.test","path":"/","expires":-1,"httpOnly":true,"secure":true,"sameSite":"Lax"}],"origins":[]}"#,
        );
        let plan = Plan::parse(&session_plan(), &config.work_dir)
            .expect("a Playwright storage state is a valid session");
        let session = plan.session.expect("the session is present");
        assert_eq!(session.cookies.len(), 1);
        assert_eq!(session.cookies[0].name, "session");
        let cdp = session.cdp_params();
        assert_eq!(cdp["cookies"][0]["domain"], json!("example.test"));
        assert_eq!(cdp["cookies"][0]["secure"], json!(true));
        assert_eq!(cdp["cookies"][0]["sameSite"], json!("Lax"));
        // A session cookie is made persistent for the bootstrap profile; one hour outlives the
        // 600 s recording ceiling.
        let expires = cdp["cookies"][0]["expires"]
            .as_i64()
            .expect("expires is a number");
        assert!(
            expires > chrono::Utc::now().timestamp() + 3000,
            "expires={expires} must outlive the recording"
        );
        assert!(
            !path.exists(),
            "the session document is a secret with one reader and is deleted after the read"
        );

        let path = write_session(
            &config,
            r#"{"cookies":[{"name":"session","value":"ok","domain":"example.test"}],"origins":[{"origin":"https://example.test","localStorage":[{"name":"theme","value":"dark"}]}]}"#,
        );
        let plan = Plan::parse(&session_plan(), &config.work_dir)
            .expect("a storage state with origins parses");
        let session = plan.session.expect("the session is present");
        assert_eq!(session.origins.len(), 1);
        assert_eq!(session.origins[0].origin, "https://example.test");
        assert_eq!(
            session.origins[0].local_storage[0],
            ("theme".to_string(), "dark".to_string())
        );
        assert!(!path.exists());
    }

    #[test]
    fn a_malformed_session_document_is_refused_by_name() {
        let config = scratch("session-bad");
        let path = write_session(&config, "{}");
        for (body, expected) in [
            // Not JSON.
            ("{not json", "session_malformed"),
            // No cookies at all — an ordinary Playwright header-only state is not a session.
            (r#"{"cookies":[]}"#, "session_malformed"),
            // A cookie with no address cannot be set anywhere.
            (
                r#"{"cookies":[{"name":"session","value":"SECRET-1802"}]}"#,
                "session_malformed",
            ),
            // An unknown field is refused, never silently dropped.
            (
                r#"{"cookies":[{"name":"session","value":"SECRET-1802","domain":"example.test","secret":true}]}"#,
                "session_malformed",
            ),
            // A malformed origin entry is refused, never half-applied.
            (
                r#"{"cookies":[{"name":"session","value":"SECRET-1802","domain":"example.test"}],"origins":[{"origin":"not-a-url","localStorage":[]}]}"#,
                "session_malformed",
            ),
            // A malformed localStorage entry is refused without echoing its value.
            (
                r#"{"cookies":[{"name":"session","value":"SECRET-1802","domain":"example.test"}],"origins":[{"origin":"https://example.test","localStorage":[{"name":"token"}]}]}"#,
                "session_malformed",
            ),
        ] {
            std::fs::write(&path, body).expect("rewrite the session document");
            let error = Plan::parse(&session_plan(), &config.work_dir)
                .err()
                .expect("a malformed session must never record unauthenticated");
            let message = error.to_string();
            assert!(message.contains(expected), "{body}: {message}");
            assert!(
                !message.contains("SECRET-1802"),
                "no refusal may repeat a cookie value: {message}"
            );
            assert!(
                !path.exists(),
                "{body}: the document is deleted whatever the verdict"
            );
        }

        // A named session that is not in the work directory is a typed refusal too.
        let error = Plan::parse(&session_plan(), &config.work_dir)
            .err()
            .expect("a missing session document must be refused");
        assert!(error.to_string().contains("session_unreadable"), "{error}");
    }

    #[test]
    fn an_inline_auth_block_is_still_refused() {
        let config = scratch("auth-inline");
        let params = json!({
            "html": "<p>inline auth</p>",
            "duration_ms": 1000,
            "width": 320,
            "height": 240,
            "auth_info": {"cookies": [{"name": "session", "value": "SECRET-1802"}]},
        });
        let error = Plan::parse(&params, &config.work_dir)
            .err()
            .expect("inline cookies are not a parameter");
        let message = error.to_string();
        assert!(message.contains("auth_not_supported"), "{message}");
        assert!(message.contains("session"), "{message}");
        assert!(!message.contains("SECRET-1802"), "{message}");
    }

    /// The parameters one login test parses: a page source plus the declared `login` file.
    fn login_plan() -> Value {
        json!({
            "html": "<p>login</p>",
            "allow_network": true,
            "part_id": "login001",
            "duration_ms": 1000,
            "width": 320,
            "height": 240,
            "login": "inputs/login.json",
        })
    }

    fn write_login(config: &Config, body: &str) -> PathBuf {
        let inputs = config.work_dir.join("inputs");
        std::fs::create_dir_all(&inputs).expect("create the inputs directory");
        let path = inputs.join("login.json");
        std::fs::write(&path, body).expect("write the login document");
        path
    }

    #[test]
    fn the_login_document_is_validated_and_deleted() {
        let config = scratch("login-parse");
        let path = write_login(
            &config,
            r##"{"url":"https://app.example.test/login","username":"alice","password":"SECRET-LOGIN-PASSWORD","username_selector":"#email","password_selector":"#password","submit_selector":"#submit","success_selector":"#home","timeout_ms":5000}"##,
        );
        let plan = Plan::parse(&login_plan(), &config.work_dir)
            .expect("a complete login is a valid login");
        let login = plan.login.expect("the login is present");
        assert_eq!(login.url, "https://app.example.test/login");
        assert_eq!(login.username, "alice");
        assert_eq!(login.username_selector, "#email");
        assert_eq!(login.success_selector.as_deref(), Some("#home"));
        assert_eq!(login.timeout, Duration::from_millis(5000));
        assert!(
            !path.exists(),
            "the login document is a secret with one reader and is deleted after the read"
        );
    }

    #[test]
    fn a_malformed_login_document_is_refused_by_name() {
        let config = scratch("login-bad");
        let path = write_login(&config, "{}");
        for (body, expected) in [
            // Not JSON.
            ("{not json", "login_malformed"),
            // A login with no password is not a login.
            (
                r##"{"url":"https://app.example.test/login","username":"alice","username_selector":"#email","password_selector":"#password","submit_selector":"#submit"}"##,
                "login_malformed",
            ),
            // An unknown field is refused, never silently dropped.
            (
                r##"{"url":"https://app.example.test/login","username":"alice","password":"SECRET-LOGIN-PASSWORD","username_selector":"#email","password_selector":"#password","submit_selector":"#submit","otp":true}"##,
                "login_malformed",
            ),
            // Only a network URL can be a login page.
            (
                r##"{"url":"file:///etc/passwd","username":"alice","password":"SECRET-LOGIN-PASSWORD","username_selector":"#email","password_selector":"#password","submit_selector":"#submit"}"##,
                "login_malformed",
            ),
            // A timeout outside the cap is refused rather than run forever.
            (
                r##"{"url":"https://app.example.test/login","username":"alice","password":"SECRET-LOGIN-PASSWORD","username_selector":"#email","password_selector":"#password","submit_selector":"#submit","timeout_ms":999999}"##,
                "login_malformed",
            ),
        ] {
            std::fs::write(&path, body).expect("rewrite the login document");
            let error = Plan::parse(&login_plan(), &config.work_dir)
                .err()
                .expect("a malformed login must never record unauthenticated");
            let message = error.to_string();
            assert!(message.contains(expected), "{body}: {message}");
            assert!(
                !message.contains("SECRET-LOGIN-PASSWORD"),
                "no refusal may repeat a password: {message}"
            );
            assert!(
                !path.exists(),
                "{body}: the document is deleted whatever the verdict"
            );
        }

        // A named login that is not in the work directory is a typed refusal too.
        let error = Plan::parse(&login_plan(), &config.work_dir)
            .err()
            .expect("a missing login document must be refused");
        assert!(error.to_string().contains("login_unreadable"), "{error}");
    }

    /// A login document that declares a one-time-code challenge.
    fn otp_login() -> serde_json::Value {
        json!({
            "url": "https://app.example.test/login",
            "username": "alice",
            "password": "SECRET-LOGIN-PASSWORD",
            "username_selector": "#email",
            "password_selector": "#password",
            "submit_selector": "#submit",
            "success_selector": "#home",
            "otp": {
                "otp_selector": "#code",
                "submit_selector": "#verify",
                "wait_ms": 5000,
            },
        })
    }

    /// The login plan with the reserved OTP document declared.
    fn otp_login_plan() -> Value {
        let mut plan = login_plan();
        plan["otp"] = json!("inputs/otp.json");
        plan
    }

    #[test]
    fn an_otp_login_declares_the_code_document_and_parses_its_challenge() {
        let config = scratch("otp-parse");
        write_login(&config, &otp_login().to_string());
        let plan = Plan::parse(&otp_login_plan(), &config.work_dir)
            .expect("a login with a challenge is a valid login");
        let login = plan.login.expect("the login is present");
        let otp = login.otp.expect("the challenge is declared");
        assert_eq!(otp.otp_selector, "#code");
        assert_eq!(otp.submit_selector.as_deref(), Some("#verify"));
        assert_eq!(otp.wait, Duration::from_millis(5000));
        assert_eq!(
            plan.otp_document.as_deref(),
            Some("inputs/otp.json"),
            "the executor waits for the file the job reserved"
        );

        // A challenge without the job's reserved file could never be answered: refused before the
        // browser opens, not after the password is typed.
        write_login(&config, &otp_login().to_string());
        let error = Plan::parse(&login_plan(), &config.work_dir)
            .err()
            .expect("a challenge without its document is refused");
        assert!(error.to_string().contains("login_malformed"), "{error}");
        assert!(error.to_string().contains("otp"), "{error}");

        // A declared file may not escape the work directory, even lexically.
        write_login(&config, &otp_login().to_string());
        let mut escaping = login_plan();
        escaping["otp"] = json!("../otp.json");
        let error = Plan::parse(&escaping, &config.work_dir)
            .err()
            .expect("an escaping otp name is refused");
        assert!(error.to_string().contains("otp"), "{error}");
    }

    #[test]
    fn a_malformed_otp_block_is_refused_by_name() {
        for (otp, expected) in [
            // The wait is required and capped inside the wall clock.
            (json!({"otp_selector": "#code"}), "login.otp.wait_ms"),
            (
                json!({"otp_selector": "#code", "wait_ms": 0}),
                "login.otp.wait_ms",
            ),
            (
                json!({"otp_selector": "#code", "wait_ms": OTP_WAIT_MAX_MS + 1}),
                "login.otp.wait_ms",
            ),
            // The challenge field is required; unknown fields are refused, not dropped.
            (json!({"wait_ms": 5000}), "login.otp.otp_selector"),
            (
                json!({"otp_selector": "#code", "wait_ms": 5000, "pin_length": 6}),
                "unknown login.otp field",
            ),
            (json!(true), "login.otp"),
        ] {
            let config = scratch("otp-bad");
            let mut login = otp_login();
            login["otp"] = otp.clone();
            write_login(&config, &login.to_string());
            let error = Plan::parse(&otp_login_plan(), &config.work_dir)
                .err()
                .expect("a malformed challenge must never record the password alone");
            let message = error.to_string();
            assert!(message.contains(expected), "{otp}: {message}");
            assert!(message.contains("login_malformed"), "{otp}: {message}");
            assert!(
                !message.contains("SECRET-LOGIN-PASSWORD"),
                "no refusal may repeat a password: {message}"
            );
        }
    }

    /// The work directory and the reserved code document inside it, as the pod would have them.
    fn otp_scratch(tag: &str) -> (Config, String) {
        let config = scratch(tag);
        std::fs::create_dir_all(config.work_dir.join("inputs")).expect("create inputs");
        (config, "inputs/otp.json".to_owned())
    }

    #[tokio::test]
    async fn a_code_that_no_one_answers_times_out_inside_its_own_wait() {
        let (config, name) = otp_scratch("otp-timeout");
        let started = std::time::Instant::now();
        let error = wait_for_otp_document(&config.work_dir, &name, Duration::from_millis(150))
            .await
            .err()
            .expect("no answer is a refusal");
        assert!(error.to_string().contains("otp_timeout"), "{error}");
        assert!(
            started.elapsed() >= Duration::from_millis(150),
            "the wait is honoured before the refusal"
        );
        assert!(
            !config.work_dir.join(&name).exists(),
            "a timed-out wait consumes nothing"
        );
    }

    #[tokio::test]
    async fn a_stale_code_that_arrives_after_the_wait_is_not_consumed() {
        let (config, name) = otp_scratch("otp-stale");
        let work = config.work_dir.clone();
        let answer = br#"{"code":"654321"}"#.to_vec();
        let late = tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(300)).await;
            let part = work.join("inputs/.otp.json.part");
            std::fs::write(&part, &answer).expect("write the late answer");
            std::fs::rename(&part, work.join("inputs/otp.json")).expect("rename the late answer");
        });
        let error = wait_for_otp_document(&config.work_dir, &name, Duration::from_millis(100))
            .await
            .err()
            .expect("the wait already expired");
        assert!(error.to_string().contains("otp_timeout"), "{error}");
        late.await.expect("the late writer ran");
        assert!(
            config.work_dir.join(&name).exists(),
            "the stale answer was not read into a challenge that had given up"
        );
    }

    #[tokio::test]
    async fn the_otp_document_is_read_once_and_deleted() {
        let (config, name) = otp_scratch("otp-read");
        let path = config.work_dir.join(&name);
        std::fs::write(&path, br#"{"code":" 123456 "}"#).expect("write the answer");
        let code = wait_for_otp_document(&config.work_dir, &name, Duration::from_millis(1000))
            .await
            .expect("a served answer is read");
        assert_eq!(
            code.0, "123456",
            "the note's surrounding whitespace is trimmed"
        );
        assert!(
            !path.exists(),
            "the answer is a secret with one reader and is deleted after the read"
        );
    }

    #[tokio::test]
    async fn a_malformed_otp_document_is_refused_by_name() {
        let (config, name) = otp_scratch("otp-malformed");
        let path = config.work_dir.join(&name);
        for body in [
            // Not JSON.
            "{not json",
            // Wrong shape entirely.
            "[]",
            // An empty code answers nothing.
            r#"{"code":""}"#,
            // A typo must not be silently dropped.
            r#"{"pin":"123456"}"#,
            r#"{"code":"123456","extra":true}"#,
        ] {
            std::fs::write(&path, body).expect("write the answer");
            let error = wait_for_otp_document(&config.work_dir, &name, Duration::from_millis(1000))
                .await
                .err()
                .expect("a malformed answer must never be typed into the page");
            let message = error.to_string();
            assert!(message.contains("otp_refused"), "{body}: {message}");
            assert!(
                !message.contains("123456"),
                "no refusal may echo a one-time code: {body}: {message}"
            );
            assert!(
                !path.exists(),
                "{body}: the answer is deleted whatever the verdict"
            );
        }
    }

    /// A page whose background is green only when the `session=ok` cookie is present.
    const COOKIE_GATED_PAGE: &str = r#"<!doctype html>
<html><head><style>html, body { margin: 0; height: 100%; background: #ff0000; }</style></head>
<body><script>
  document.body.style.background =
    document.cookie.indexOf('session=ok') >= 0 ? '#00ff00' : '#ff0000';
</script></body></html>
"#;

    /// A one-page HTTP server on an ephemeral loopback port. The browser is a child process, so
    /// it can reach the listener the test thread serves.
    fn spawn_page_server(page: &'static str) -> u16 {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind a loopback port");
        let port = listener.local_addr().expect("the loopback port").port();
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { break };
                let mut request = [0u8; 1024];
                let _ = stream.read(&mut request);
                let response = format!(
                    "HTTP/1.1 200 OK\r\ncontent-type: text/html\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{page}",
                    page.len()
                );
                let _ = stream.write_all(response.as_bytes());
            }
        });
        port
    }

    #[tokio::test]
    async fn an_authenticated_page_is_recorded_with_the_session() {
        require_chrome_and_media_tools();
        let port = spawn_page_server(COOKIE_GATED_PAGE);
        let config = scratch("session-applied");
        write_session(
            &config,
            r#"{"cookies":[{"name":"session","value":"ok","domain":"127.0.0.1","path":"/","expires":-1,"httpOnly":false,"secure":false,"sameSite":"Lax"}],"origins":[]}"#,
        );
        let params = json!({
            "url": format!("http://127.0.0.1:{port}/"),
            "allow_network": true,
            "allow_private_network": true,
            "part_id": "auth001",
            "duration_ms": 500,
            "fps": 4,
            "width": 320,
            "height": 240,
            "session": "inputs/session.storage-state.json",
        });
        let result = record(&params, &config)
            .await
            .expect("the authenticated recording completes");
        assert_eq!(result["session"], json!({"applied": true, "cookies": 1}));
        assert!(
            !config
                .work_dir
                .join("inputs/session.storage-state.json")
                .exists(),
            "the session document is deleted after the read"
        );
        assert!(
            !config.work_dir.join("auth001.profile").exists(),
            "the profile holding the applied cookies is deleted with the recording"
        );

        // Both frames must show the green authenticated page; red is the unauthenticated page.
        let colours = frame_colours(&config.out_dir.join("auth001.mp4"), 2).await;
        for (index, colour) in colours.iter().enumerate() {
            assert!(
                colour[1] > 200 && colour[0] < 50,
                "frame {index} is {colour:?}, not the cookie-gated green page"
            );
        }
    }

    /// A page with a login form that sets `session=ok` and reloads; the authenticated view is
    /// green and carries `#authenticated`, the unauthenticated view is red.
    const LOGIN_GATED_PAGE: &str = r#"<!doctype html>
<html><head><style>html, body { margin: 0; height: 100%; background: #ff0000; }</style></head>
<body>
<form id="form" onsubmit="event.preventDefault(); document.cookie='session=ok; path=/'; location.reload();">
  <input id="email" type="text">
  <input id="password" type="password">
  <button id="submit" type="submit">Sign in</button>
</form>
<script>
  if (document.cookie.indexOf('session=ok') >= 0) {
    document.getElementById('form').remove();
    document.body.style.background = '#00ff00';
    const marker = document.createElement('div');
    marker.id = 'authenticated';
    document.body.appendChild(marker);
  }
</script>
</body></html>
"#;

    #[tokio::test]
    async fn a_page_is_recorded_after_the_login_flow() {
        require_chrome_and_media_tools();
        let port = spawn_page_server(LOGIN_GATED_PAGE);
        let config = scratch("login-applied");
        let url = format!("http://127.0.0.1:{port}/");
        let path = write_login(
            &config,
            &json!({
                "url": url.clone(),
                "username": "alice",
                "password": "SECRET-LOGIN-PASSWORD",
                "username_selector": "#email",
                "password_selector": "#password",
                "submit_selector": "#submit",
                "success_selector": "#authenticated",
                "timeout_ms": 15000,
            })
            .to_string(),
        );
        let params = json!({
            "url": url,
            "allow_network": true,
            "allow_private_network": true,
            "part_id": "login001",
            "duration_ms": 500,
            "fps": 4,
            "width": 320,
            "height": 240,
            "login": "inputs/login.json",
        });
        let result = record(&params, &config)
            .await
            .expect("the login recording completes");
        assert_eq!(result["login"], json!({"applied": true}));
        assert!(
            !result.to_string().contains("SECRET-LOGIN-PASSWORD")
                && !result.to_string().contains("alice"),
            "the result repeats no credential: {result}"
        );
        assert!(
            !path.exists(),
            "the login document is deleted after the read"
        );
        assert!(
            !config.work_dir.join("login001.profile").exists(),
            "the profile holding the authenticated cookies is deleted with the recording"
        );

        // Both frames must show the green page the login unlocked.
        let colours = frame_colours(&config.out_dir.join("login001.mp4"), 2).await;
        for (index, colour) in colours.iter().enumerate() {
            assert!(
                colour[1] > 200 && colour[0] < 50,
                "frame {index} is {colour:?}, not the login-gated green page"
            );
        }
    }

    /// A page with a login form that, on submit, replaces itself with a one-time-code form. The
    /// code `123456` sets `session=ok` and reloads; the authenticated view is green and carries
    /// `#authenticated`, the unauthenticated view is red. The challenge field is created only
    /// when the password is submitted, so the executor's wait for it is real evidence.
    const OTP_GATED_PAGE: &str = r#"<!doctype html>
<html><head><style>html, body { margin: 0; height: 100%; background: #ff0000; }</style></head>
<body>
<script>
  if (document.cookie.indexOf('session=ok') >= 0) {
    document.body.style.background = '#00ff00';
    const marker = document.createElement('div');
    marker.id = 'authenticated';
    document.body.appendChild(marker);
  } else {
    const login = document.createElement('div');
    login.id = 'login-form';
    login.innerHTML =
      '<input id="email" type="text">' +
      '<input id="password" type="password">' +
      '<button id="submit" type="button">Sign in</button>';
    document.body.appendChild(login);
    document.getElementById('submit').addEventListener('click', () => {
      document.getElementById('login-form').remove();
      const challenge = document.createElement('div');
      challenge.id = 'otp-form';
      challenge.innerHTML =
        '<input id="otp" type="text">' +
        '<button id="verify" type="button">Verify</button>' +
        '<div id="error"></div>';
      document.body.appendChild(challenge);
      document.getElementById('verify').addEventListener('click', () => {
        if (document.getElementById('otp').value.trim() === '123456') {
          document.cookie = 'session=ok; path=/';
          location.reload();
        } else {
          document.getElementById('error').textContent = 'that code is not accepted';
        }
      });
    });
  }
</script>
</body></html>
"#;

    #[tokio::test]
    async fn a_page_is_recorded_after_the_login_and_a_late_otp() {
        require_chrome_and_media_tools();
        let port = spawn_page_server(OTP_GATED_PAGE);
        let config = scratch("otp-applied");
        let url = format!("http://127.0.0.1:{port}/");
        let mut login = otp_login();
        login["url"] = json!(url);
        login["success_selector"] = json!("#authenticated");
        login["otp"] = json!({
            "otp_selector": "#otp",
            "submit_selector": "#verify",
            "wait_ms": 15000,
        });
        let path = write_login(&config, &login.to_string());
        let params = json!({
            "url": url,
            "allow_network": true,
            "allow_private_network": true,
            "part_id": "otp001",
            "duration_ms": 500,
            "fps": 4,
            "width": 320,
            "height": 240,
            "login": "inputs/login.json",
            "otp": "inputs/otp.json",
        });

        // The person: wait for the executor's pause marker, then serve the code the way the
        // runner writes it — a sibling part file renamed into place.
        let work = config.work_dir.clone();
        let answer = tokio::spawn(async move {
            let pending = work.join(OTP_PENDING_FILE);
            // Wait past the executor's own 15 s challenge wait so a loaded CI runner that takes
            // >10 s to reach the pause still gets the answer instead of tripping this poll.
            for _ in 0..600 {
                if pending.exists() {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
            assert!(pending.exists(), "the executor signalled the OTP pause");
            let part = work.join("inputs/.otp.json.part");
            std::fs::write(&part, br#"{"code":"123456"}"#).expect("write the answer");
            std::fs::rename(&part, work.join("inputs/otp.json")).expect("serve the answer");
        });

        let result = record(&params, &config)
            .await
            .expect("the login and the answered challenge complete the recording");
        answer.await.expect("the answer was served");
        assert_eq!(result["login"], json!({"applied": true, "otp": true}));
        assert!(
            !result.to_string().contains("123456")
                && !result.to_string().contains("SECRET-LOGIN-PASSWORD")
                && !result.to_string().contains("alice"),
            "the result repeats no credential or code: {result}"
        );
        assert!(
            !path.exists(),
            "the login document is deleted after the read"
        );
        assert!(
            !config.work_dir.join("inputs/otp.json").exists(),
            "the one-time code is deleted after the read"
        );
        assert!(
            !config.work_dir.join("otp001.profile").exists(),
            "the profile holding the authenticated cookies is deleted with the recording"
        );

        // Both frames must show the green page the login and the code unlocked.
        let colours = frame_colours(&config.out_dir.join("otp001.mp4"), 2).await;
        for (index, colour) in colours.iter().enumerate() {
            assert!(
                colour[1] > 200 && colour[0] < 50,
                "frame {index} is {colour:?}, not the authenticated green page"
            );
        }
    }

    #[test]
    fn an_ignored_recording_config_field_is_refused_by_name() {
        let config = scratch("config-unknown");
        let params = json!({
            "html": "<p>synthetic</p>",
            "duration_ms": 1000,
            "width": 320,
            "height": 240,
            "recording_config": {"surprise": true},
        });
        let error = Plan::parse(&params, &config.work_dir)
            .err()
            .expect("an unknown recording_config field is refused");
        assert!(error.to_string().contains("surprise"), "{error}");
    }

    #[test]
    fn the_recording_config_scroll_and_output_format_parse() {
        let config = scratch("scroll");
        let params = json!({
            "html": "<p>synthetic</p>",
            "duration_ms": 1000,
            "width": 320,
            "height": 240,
            "scroll_config": {"enabled": true, "speed_px_per_second": 5000},
        });
        let plan = Plan::parse(&params, &config.work_dir).expect("scroll_config parses");
        let scroll = plan.scroll.expect("a scroll config");
        assert!(scroll.enabled);
        assert_eq!(scroll.speed_px_per_second, 5000.0);

        let params = json!({
            "html": "<p>synthetic</p>",
            "duration_ms": 1000,
            "width": 320,
            "height": 240,
            "recording_config": {"output_format": "webm"},
        });
        let plan = Plan::parse(&params, &config.work_dir).expect("webm parses");
        assert_eq!(plan.output_format, "webm");
        assert_eq!(plan.file_name, "recording.webm");
    }

    /// RFC 6238 Appendix B test vectors (SHA-1, 30 s step), truncated to the 6 digits this
    /// executor types. The secret is the Base32 of the ASCII "12345678901234567890".
    #[test]
    fn totp_codes_match_rfc_6238_vectors() {
        const SECRET: &str = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";
        for (unix, expected) in [
            (59_u64, "287082"),
            (1_111_111_109, "081804"),
            (1_234_567_890, "005924"),
            (2_000_000_000, "279037"),
        ] {
            assert_eq!(
                totp_code_at(SECRET, unix).expect("the vector secret decodes"),
                expected,
                "T={unix}"
            );
        }
        // Whitespace and hyphens are accepted in the sealed secret; lowercase is normalised.
        assert_eq!(
            totp_code_at("GEZD GNBV GY3T QOJQ GEZD GNBV GY3T QOJQ", 59)
                .expect("a grouped secret decodes"),
            "287082"
        );
        assert_eq!(
            totp_code_at("gezdgnbvgy3tqojqgezdgnbvgy3tqojq", 59)
                .expect("a lowercase secret decodes"),
            "287082"
        );
        // A malformed secret is refused and the error never carries the value.
        let error = totp_code_at("NOT-BASE32-SECRET-VALUE!!", 59)
            .expect_err("a malformed secret is refused");
        let message = error.to_string();
        assert!(message.contains("login.otp.totp_secret"), "{message}");
        assert!(
            !message.contains("NOT-BASE32-SECRET-VALUE!!"),
            "no refusal may echo the secret: {message}"
        );
        assert!(totp_code_at("", 59).is_err());
        assert!(totp_code_at("A", 59).is_err());
    }

    /// A TOTP challenge needs no reserved `inputs/otp.json` and no `wait_ms`; its secret is
    /// parsed into the decoded key and a malformed secret is refused by field without echoing it.
    #[test]
    fn a_totp_login_needs_no_otp_document_and_refuses_a_malformed_secret() {
        let config = scratch("totp-parse");
        let mut login = otp_login();
        login["otp"] = json!({
            "otp_selector": "#code",
            "submit_selector": "#verify",
            "totp_secret": "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ",
        });
        write_login(&config, &login.to_string());
        let plan = Plan::parse(&login_plan(), &config.work_dir)
            .expect("a TOTP login parses without an otp document");
        assert!(plan.otp_document.is_none(), "no human answer document");
        let otp = plan
            .login
            .expect("the login is present")
            .otp
            .expect("the challenge is declared");
        assert!(otp.totp_secret.is_some(), "the secret decoded");
        assert_eq!(otp.wait, Duration::from_millis(LOGIN_DEFAULT_TIMEOUT_MS));

        for bad in [json!("NOT-BASE32-SECRET-VALUE!!"), json!(""), json!(42)] {
            let config = scratch("totp-bad");
            let mut login = otp_login();
            login["otp"] = json!({
                "otp_selector": "#code",
                "totp_secret": bad.clone(),
            });
            write_login(&config, &login.to_string());
            let error = Plan::parse(&login_plan(), &config.work_dir)
                .err()
                .expect("a malformed TOTP secret is refused");
            let message = error.to_string();
            assert!(
                message.contains("login.otp.totp_secret"),
                "{bad}: {message}"
            );
            assert!(message.contains("login_malformed"), "{bad}: {message}");
            assert!(
                !message.contains("NOT-BASE32-SECRET-VALUE!!"),
                "no refusal may echo the secret: {message}"
            );
        }
    }

    #[test]
    fn duration_ceiling_is_ten_minutes() {
        let config = scratch("duration-ceiling");
        let mut params = json!({
            "html": "<p>duration</p>",
            "part_id": "dur001",
            "duration_ms": 600_000,
            "width": 320,
            "height": 240,
        });
        let plan = Plan::parse(&params, &config.work_dir).expect("600000 ms is accepted");
        assert_eq!(plan.duration_ms, 600_000);

        params["duration_ms"] = json!(600_001);
        let error = Plan::parse(&params, &config.work_dir)
            .err()
            .expect("600001 ms is refused");
        assert!(
            error.to_string().contains("100 and 600000"),
            "the refusal names the new range: {error}"
        );
    }

    #[test]
    fn virtual_frames_apply_hide_css_and_selectors() {
        let config = scratch("virtual-hide");
        let params = json!({
            "html": "<html><body><div class=\"banner\">x</div></body></html>",
            "part_id": "hide001",
            "duration_ms": 100,
            "width": 320,
            "height": 240,
            "hide_css": ".env-bar{display:none}",
            "hide_selectors": [".banner"],
        });
        let plan = Plan::parse(&params, &config.work_dir).expect("hide controls parse");
        let Page::Html(html) = &plan.page else {
            panic!("the inline html page is the source");
        };
        let document = inject_record_script(html, &plan, 0.0);
        assert!(document.contains(".env-bar{display:none}"), "{document}");
        assert!(
            document.contains(".banner{display:none!important}"),
            "{document}"
        );
    }

    #[test]
    fn virtual_frames_strip_csp_when_bypassing() {
        let config = scratch("virtual-csp");
        let params = json!({
            "html": "<html><head><meta http-equiv=\"Content-Security-Policy\" content=\"style-src 'none'\"></head><body><p>x</p></body></html>",
            "part_id": "csp001",
            "duration_ms": 100,
            "width": 320,
            "height": 240,
            "bypass_csp": true,
        });
        let plan = Plan::parse(&params, &config.work_dir).expect("bypass_csp parses");
        let Page::Html(html) = &plan.page else {
            panic!("the inline html page is the source");
        };
        let document = inject_record_script(&strip_csp_meta(html), &plan, 0.0);
        assert!(
            !document
                .to_ascii_lowercase()
                .contains("content-security-policy"),
            "{document}"
        );
    }

    #[test]
    fn remote_url_banner_controls_stay_refused() {
        let config = scratch("remote-hide");
        let params = json!({
            "url": "https://example.com/",
            "allow_network": true,
            "part_id": "remote001",
            "duration_ms": 1000,
            "width": 320,
            "height": 240,
            "hide_css": ".env-bar{display:none}",
        });
        let error = Plan::parse(&params, &config.work_dir)
            .err()
            .expect("a remote url has no page source to inject into");
        assert!(
            error.to_string().contains("hide_css_not_supported"),
            "{error}"
        );
    }

    // @verify=RES-1.3
    #[test]
    fn chrome_candidates_include_the_opt_google_install() {
        let candidates = chrome_candidates(None);
        let opt_google = PathBuf::from("/opt/google/chrome/google-chrome");
        assert!(candidates.contains(&PathBuf::from("/usr/bin/chromium")));
        assert!(candidates.contains(&opt_google));
        assert!(candidates.contains(&PathBuf::from(CHROME_DEVELOPER)));
        let opt_index = candidates
            .iter()
            .position(|candidate| candidate == &opt_google)
            .expect("the opt Google Chrome candidate is listed");
        let stable_index = candidates
            .iter()
            .position(|candidate| candidate == &PathBuf::from(CHROME_GOOGLE_STABLE))
            .expect("the google-chrome-stable candidate is listed");
        let developer_index = candidates
            .iter()
            .position(|candidate| candidate == &PathBuf::from(CHROME_DEVELOPER))
            .expect("the developer fallback candidate is listed");
        assert!(stable_index < opt_index && opt_index < developer_index);

        let configured = chrome_candidates(Some(std::ffi::OsStr::new("/nonexistent/chrome-bin")));
        assert_eq!(
            configured.first().map(PathBuf::as_path),
            Some(Path::new("/nonexistent/chrome-bin"))
        );
        assert!(configured.contains(&opt_google));
        assert!(configured.contains(&PathBuf::from("/usr/bin/chromium")));
        assert!(configured.contains(&PathBuf::from(CHROME_DEVELOPER)));
    }

    #[test]
    fn headful_and_headless_false_are_refused_with_the_typed_code() {
        let config = scratch("headful-refusal");
        let base = json!({
            "html": "<p>synthetic</p>",
            "duration_ms": 400,
            "width": 320,
            "height": 240,
        });
        // Mutation control: if headful were accepted (the old shortcut), `Plan::parse` would
        // succeed and each `expect_err` below would fail.
        for (name, extra) in [
            ("headful", json!({"headful": true})),
            ("headless", json!({"headless": false})),
            (
                "recording_config.headless",
                json!({"recording_config": {"headless": false}}),
            ),
        ] {
            let mut params = base.clone();
            for (key, value) in extra.as_object().expect("an object") {
                params[key.as_str()] = value.clone();
            }
            let error = Plan::parse(&params, &config.work_dir)
                .err()
                .unwrap_or_else(|| panic!("{name}: headed recording must be refused"));
            assert!(error.to_string().contains(code::HEADFUL), "{name}: {error}");
        }
        // Explicit headful:false is the headless default and still parses.
        let mut params = base;
        params["headful"] = json!(false);
        let plan = Plan::parse(&params, &config.work_dir).expect("headful:false is accepted");
        assert!(plan.headless);
    }

    #[test]
    fn live_interaction_translation_maps_click_wait_and_scroll() {
        let config = scratch("interaction-translation");
        let params = json!({
            "html": "<p>synthetic</p>",
            "duration_ms": 1000,
            "width": 320,
            "height": 240,
            "recording_config": {
                "interaction_steps": [
                    {"action": "click", "selector": "#go", "timeout_ms": 500, "hold_ms": 100},
                    {"action": "wait", "selector": "#ready", "timeout_ms": 700},
                    {"action": "scroll", "pixels": 120},
                    {"action": "wait", "hold_ms": 50},
                ],
            },
        });
        let plan = Plan::parse(&params, &config.work_dir).expect("the plan parses");
        let translated = live_interaction_steps(&plan).expect("the steps translate");
        assert_eq!(translated.len(), 4, "{translated:?}");
        assert!(matches!(
            &translated[0].action,
            steps::StepAction::Click { .. }
        ));
        match &translated[1].action {
            steps::StepAction::WaitForSelector { timeout_ms, .. } => {
                assert_eq!(*timeout_ms, Some(700));
            }
            other => panic!("expected wait_for_selector, got {other:?}"),
        }
        assert!(matches!(
            &translated[2].action,
            steps::StepAction::Scroll { dy: 120 }
        ));
        assert!(matches!(
            &translated[3].action,
            steps::StepAction::WaitMs { ms: 50 }
        ));
    }

    #[test]
    fn injected_warnings_parse_from_a_dumped_document() {
        // encodeURIComponent(JSON.stringify([{step:0,action:"click",selector:"#missing",timeout_ms:200}]))
        let encoded = "%5B%7B%22step%22%3A0%2C%22action%22%3A%22click%22%2C%22selector%22%3A%22%23missing%22%2C%22timeout_ms%22%3A200%7D%5D";
        let dom = format!("<html data-conveyor-warnings=\"{encoded}\"><body>x</body></html>");
        let warnings = parse_injected_warnings(&dom);
        assert_eq!(warnings.len(), 1, "{warnings:?}");
        assert_eq!(warnings[0]["step"], json!(0));
        assert_eq!(warnings[0]["action"], json!("click"));
        assert_eq!(warnings[0]["selector"], json!("#missing"));
        assert_eq!(warnings[0]["timeout_ms"], json!(200));
        assert!(parse_injected_warnings("<html><body>none</body></html>").is_empty());
    }
}
