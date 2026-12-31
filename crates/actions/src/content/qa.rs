#![forbid(unsafe_code)]
//! CONTENT WP3 (conveyor#2942) — browser QA (`media.qa_page`), the plan-bound
//! `content.qa_report/1` document (`content.qa_record`) and the QA delivery gate (R9; I8).
//!
//! * `media.qa_page` validates a stored dist document (or inline HTML) or a loopback base URL, a
//!   page path set, a viewport matrix and click-through expectations, refuses a remote URL unless
//!   `allow_network` is true, and enqueues one browser `media.qa_page` runner job declaring
//!   `report.json` and `screenshots.zip` with per-job page, viewport and byte caps.
//! * `content.qa_record` stores the runner result as a `content.qa_report/1` document under
//!   `document.meta.qa_report`, bound to `page_plan_sha`, `source_commit`, profile, viewports,
//!   checks, status and the `report.json` / `screenshots.zip` sha256 hashes. A result carrying
//!   any failing blocking check cannot be stored with status `pass` (`qa_blocking_check_failed`).
//! * [`qa_gate_tx`] is the delivery readiness gate: a passing report for a different or stale
//!   `page_plan_sha` or `source_commit` is refused with `qa_report_not_passing` and no delivery
//!   eligibility.

use std::collections::{BTreeMap, BTreeSet};

use conveyor_domain::TenantId;
use conveyor_domain::runner::{JobEnvelope, Limits, Output};
use conveyor_media::browser::qa_page as media_qa;
use conveyor_store as store;
use conveyor_store::document::NewDocument;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use url::Url;
use uuid::Uuid;

use crate::invoke::{ActionError, HandlerCtx};
use crate::media::MediaJobOut;
use crate::spec::FieldError;

use super::common;

/// The browser QA runner action/kind slug.
pub const QA_PAGE_ACTION: &str = media_qa::KIND;
/// The QA report recording action slug.
pub const QA_RECORD_ACTION: &str = "content.qa_record";
/// The `content.qa_report/1` document schema marker.
pub const QA_REPORT_SCHEMA: &str = "content.qa_report/1";
/// The `document.meta` key carrying the QA report.
pub const QA_REPORT_KEY: &str = "qa_report";
/// The default runner profile name recorded on a QA report.
pub const DEFAULT_QA_PROFILE: &str = "content.qa";
/// The delivery readiness gate error code.
pub const QA_GATE_ERROR: &str = "qa_report_not_passing";
/// The refusal code when a blocking check failed and `status: pass` was requested.
pub const QA_BLOCKING_CHECK_FAILED: &str = "qa_blocking_check_failed";
/// The blocker check ids the browser QA runner records, in report order.
pub const QA_BLOCKING_CHECKS: [&str; 10] = [
    "http_status",
    "console_errors",
    "page_errors",
    "failed_requests",
    "failed_assets",
    "horizontal_overflow",
    "anchors",
    "internal_links",
    "click_through",
    "legibility",
];

const QA_MAX_ATTEMPTS: i32 = 2;
const QA_CPU_MILLIS: u32 = 1000;
const QA_MEMORY_BYTES: i64 = crate::media::BROWSER_MEMORY_BYTES;
const QA_WALL_SECS: i64 = 600;
const QA_MAX_OUTPUT_BYTES: i64 =
    (media_qa::MAX_REPORT_BYTES + media_qa::MAX_SCREENSHOTS_ZIP_BYTES) as i64;

fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    common::invalid(field, code, detail)
}

// ── media.qa_page ────────────────────────────────────────────────────────────────────────

/// One viewport in the QA matrix.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct QaViewportIn {
    /// Stable viewport name (`desktop`, `mobile`, …).
    pub name: String,
    /// Viewport width in CSS pixels.
    pub width: u32,
    /// Viewport height in CSS pixels.
    pub height: u32,
}

/// One click-through expectation.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct QaClickThroughIn {
    /// The page path the expectation starts on.
    #[serde(default = "default_page_in")]
    pub page: String,
    /// The CSS selector to click.
    pub selector: String,
    /// The viewport name to use; absent means the first viewport.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub viewport: Option<String>,
    /// The expected path (or absolute URL) after the click.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expect_url: Option<String>,
    /// The expected visible text after the click.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expect_text: Option<String>,
    /// The selector whose text must contain `expect_text`; absent means the body text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expect_selector: Option<String>,
}

fn default_page_in() -> String {
    "/".to_owned()
}

/// `media.qa_page` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct QaPageIn {
    /// A stored dist document (active tenant document) served to the browser for the pages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dist_document_id: Option<Uuid>,
    /// Inline dist HTML. Pass exactly one of `dist_document_id`, `html` or `base_url`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub html: Option<String>,
    /// A loopback base URL (`http://127.0.0.1:PORT`); a remote URL requires `allow_network`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_url: Option<String>,
    /// The page path set; defaults to `["/"]`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pages: Option<Vec<String>>,
    /// The viewport matrix; defaults to desktop 1440×900 and mobile 390×844.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub viewports: Option<Vec<QaViewportIn>>,
    /// Click-through expectations.
    #[serde(default)]
    pub click_through: Vec<QaClickThroughIn>,
    /// Whether network egress is allowed; defaults to false.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow_network: Option<bool>,
    /// Body-text minimum font size in CSS pixels; defaults to 16.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_body_font_px: Option<f64>,
}

fn validate_qa_page_path(raw: &str) -> Result<String, ActionError> {
    let raw = raw.trim();
    if raw.is_empty()
        || raw.len() > 256
        || !raw.starts_with('/')
        || raw.chars().any(|ch| ch.is_control() || ch.is_whitespace())
        || raw.contains('?')
        || raw.contains('#')
        || raw.contains('\\')
    {
        return Err(invalid(
            "pages",
            "invalid_path",
            format!("page path {raw:?} must be a plain absolute path like / or /docs"),
        ));
    }
    let mut trimmed = raw.trim_end_matches('/');
    if trimmed.is_empty() {
        trimmed = "/";
    }
    if trimmed != "/" {
        for segment in trimmed.split('/').skip(1) {
            if segment.is_empty() || segment == "." || segment == ".." {
                return Err(invalid(
                    "pages",
                    "invalid_path",
                    format!("page path {raw:?} carries an empty, dot or parent segment"),
                ));
            }
        }
    }
    Ok(trimmed.to_string())
}

async fn prepare_qa_page(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: QaPageIn,
) -> Result<Value, ActionError> {
    let allow_network = input.allow_network.unwrap_or(false);
    let min_body_font_px = input
        .min_body_font_px
        .unwrap_or(media_qa::DEFAULT_MIN_BODY_FONT_PX);
    if !min_body_font_px.is_finite()
        || !(media_qa::MIN_BODY_FONT_PX..=media_qa::MAX_BODY_FONT_PX).contains(&min_body_font_px)
    {
        return Err(invalid(
            "min_body_font_px",
            "out_of_range",
            format!(
                "min_body_font_px must be a number between {} and {}",
                media_qa::MIN_BODY_FONT_PX,
                media_qa::MAX_BODY_FONT_PX
            ),
        ));
    }

    let raw_pages = input.pages.unwrap_or_else(|| vec!["/".to_owned()]);
    if raw_pages.is_empty() {
        return Err(invalid(
            "pages",
            "required",
            "pages must name at least one page path",
        ));
    }
    if raw_pages.len() > media_qa::MAX_PAGES {
        return Err(invalid(
            "pages",
            "page_cap_exceeded",
            format!(
                "pages has {} entries, over the {}-page cap",
                raw_pages.len(),
                media_qa::MAX_PAGES
            ),
        ));
    }
    let mut unique_pages = BTreeSet::new();
    for page in &raw_pages {
        unique_pages.insert(validate_qa_page_path(page)?);
    }
    let pages: Vec<String> = unique_pages.into_iter().collect();

    let viewports: Vec<QaViewportIn> = match input.viewports {
        Some(viewports) if viewports.is_empty() => {
            return Err(invalid(
                "viewports",
                "required",
                "viewports must name at least one viewport",
            ));
        }
        Some(viewports) => viewports,
        None => media_qa::DEFAULT_VIEWPORTS
            .iter()
            .map(|(name, width, height)| QaViewportIn {
                name: (*name).to_owned(),
                width: *width,
                height: *height,
            })
            .collect(),
    };
    if viewports.len() > media_qa::MAX_VIEWPORTS {
        return Err(invalid(
            "viewports",
            "viewport_cap_exceeded",
            format!(
                "viewports has {} entries, over the {}-viewport cap",
                viewports.len(),
                media_qa::MAX_VIEWPORTS
            ),
        ));
    }
    let mut viewport_names = BTreeSet::new();
    let mut sorted_viewports = Vec::with_capacity(viewports.len());
    for viewport in viewports {
        let name = viewport.name.trim().to_owned();
        if name.is_empty()
            || name.len() > 32
            || !name
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_')
        {
            return Err(invalid(
                "viewports",
                "invalid_name",
                format!("viewport name {name:?} must be 1-32 characters of [A-Za-z0-9_-]"),
            ));
        }
        if !viewport_names.insert(name.clone()) {
            return Err(invalid(
                "viewports",
                "duplicate",
                format!("viewport name {name:?} appears twice"),
            ));
        }
        for (field, value) in [("width", viewport.width), ("height", viewport.height)] {
            if !(media_qa::MIN_VIEWPORT_DIMENSION..=media_qa::MAX_VIEWPORT_DIMENSION)
                .contains(&value)
            {
                return Err(invalid(
                    "viewports",
                    "out_of_range",
                    format!(
                        "viewport {name:?} {field} must be between {} and {}",
                        media_qa::MIN_VIEWPORT_DIMENSION,
                        media_qa::MAX_VIEWPORT_DIMENSION
                    ),
                ));
            }
        }
        sorted_viewports.push(QaViewportIn {
            name,
            width: viewport.width,
            height: viewport.height,
        });
    }
    sorted_viewports.sort_by(|left, right| left.name.cmp(&right.name));

    if input.click_through.len() > media_qa::MAX_CLICK_THROUGHS {
        return Err(invalid(
            "click_through",
            "click_through_cap_exceeded",
            format!(
                "click_through has {} entries, over the {}-entry cap",
                input.click_through.len(),
                media_qa::MAX_CLICK_THROUGHS
            ),
        ));
    }
    let page_set: BTreeSet<&str> = pages.iter().map(String::as_str).collect();
    let mut click_through = Vec::with_capacity(input.click_through.len());
    for (index, entry) in input.click_through.iter().enumerate() {
        let page = validate_qa_page_path(&entry.page).map_err(|_| {
            invalid(
                "click_through",
                "invalid_path",
                format!("click_through[{index}].page is not a valid page path"),
            )
        })?;
        if !page_set.contains(page.as_str()) {
            return Err(invalid(
                "click_through",
                "page_not_declared",
                format!("click_through[{index}].page {page:?} is not one of the declared pages"),
            ));
        }
        let selector = entry.selector.trim();
        if selector.is_empty() || selector.len() > 512 || selector.chars().any(char::is_control) {
            return Err(invalid(
                "click_through",
                "invalid_selector",
                format!(
                    "click_through[{index}].selector must be a non-empty selector up to 512 characters"
                ),
            ));
        }
        if let Some(viewport) = entry.viewport.as_deref()
            && !viewport_names.contains(viewport)
        {
            return Err(invalid(
                "click_through",
                "viewport_unknown",
                format!(
                    "click_through[{index}].viewport {viewport:?} is not in the viewport matrix"
                ),
            ));
        }
        if let Some(target) = entry.expect_url.as_deref()
            && !target.trim().starts_with('/')
            && !target.trim().starts_with("http://")
            && !target.trim().starts_with("https://")
        {
            return Err(invalid(
                "click_through",
                "invalid_expect_url",
                format!(
                    "click_through[{index}].expect_url must be an absolute path or http(s) URL"
                ),
            ));
        }
        let has_url = entry
            .expect_url
            .as_deref()
            .is_some_and(|value| !value.trim().is_empty());
        let has_text = entry
            .expect_text
            .as_deref()
            .is_some_and(|value| !value.trim().is_empty());
        if !has_url && !has_text {
            return Err(invalid(
                "click_through",
                "required",
                format!("click_through[{index}] needs expect_url or expect_text"),
            ));
        }
        click_through.push(json!({
            "page": page,
            "selector": selector,
            "viewport": entry.viewport,
            "expect_url": entry.expect_url,
            "expect_text": entry.expect_text,
            "expect_selector": entry.expect_selector,
        }));
    }
    drop(page_set);
    click_through.sort_by(|left, right| {
        let key = |value: &Value| {
            (
                value
                    .get("page")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
                value
                    .get("viewport")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
                value
                    .get("selector")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
            )
        };
        key(left).cmp(&key(right))
    });

    let mut params = serde_json::Map::new();
    params.insert("schema".to_owned(), json!("content.qa_request/1"));
    params.insert("allow_network".to_owned(), json!(allow_network));
    params.insert("min_body_font_px".to_owned(), json!(min_body_font_px));
    params.insert("pages".to_owned(), json!(pages));
    params.insert(
        "viewports".to_owned(),
        Value::Array(
            sorted_viewports
                .iter()
                .map(|viewport| {
                    json!({
                        "name": viewport.name,
                        "width": viewport.width,
                        "height": viewport.height,
                    })
                })
                .collect(),
        ),
    );
    params.insert("click_through".to_owned(), Value::Array(click_through));

    let sources = usize::from(input.dist_document_id.is_some())
        + usize::from(input.html.is_some())
        + usize::from(input.base_url.is_some());
    if sources != 1 {
        return Err(invalid(
            "source",
            "exactly_one",
            "pass exactly one of dist_document_id, html or base_url",
        ));
    }
    if let Some(html) = input.html {
        if html.is_empty() {
            return Err(invalid(
                "html",
                "required",
                "html must have at least 1 character",
            ));
        }
        if html.len() > media_qa::MAX_DIST_BYTES {
            return Err(invalid(
                "html",
                "byte_cap_exceeded",
                format!(
                    "html is {} bytes, over the {}-byte cap",
                    html.len(),
                    media_qa::MAX_DIST_BYTES
                ),
            ));
        }
        let sha = crate::spec::sha256_hex(html.as_bytes());
        params.insert("source_kind".to_owned(), json!("inline_html"));
        params.insert("dist_html".to_owned(), json!(html));
        params.insert("source_sha256".to_owned(), json!(sha));
    } else if let Some(document_id) = input.dist_document_id {
        let (_, bytes) =
            common::document_bytes_tx(&mut *conn, tenant, document_id, QA_PAGE_ACTION).await?;
        if bytes.len() > media_qa::MAX_DIST_BYTES {
            return Err(invalid(
                "dist_document_id",
                "byte_cap_exceeded",
                format!(
                    "the dist document is {} bytes, over the {}-byte cap",
                    bytes.len(),
                    media_qa::MAX_DIST_BYTES
                ),
            ));
        }
        let html = String::from_utf8(bytes).map_err(|_| {
            invalid(
                "dist_document_id",
                "not_text",
                "the dist document is not UTF-8 HTML",
            )
        })?;
        if html.trim().is_empty() {
            return Err(invalid(
                "dist_document_id",
                "required",
                "the dist document is empty",
            ));
        }
        let sha = crate::spec::sha256_hex(html.as_bytes());
        params.insert("source_kind".to_owned(), json!("dist_document"));
        params.insert(
            "source_document_id".to_owned(),
            json!(document_id.to_string()),
        );
        params.insert("dist_html".to_owned(), json!(html));
        params.insert("source_sha256".to_owned(), json!(sha));
    } else if let Some(raw) = input.base_url {
        let raw = raw.trim();
        let url = Url::parse(raw).map_err(|error| {
            invalid(
                "base_url",
                "invalid_url",
                format!("base_url is not an absolute URL: {error}"),
            )
        })?;
        if !matches!(url.scheme(), "http" | "https") {
            return Err(invalid(
                "base_url",
                "invalid_url",
                format!(
                    "base_url scheme must be http or https, not {}",
                    url.scheme()
                ),
            ));
        }
        if url.host_str().is_none() {
            return Err(invalid("base_url", "invalid_url", "base_url has no host"));
        }
        if !url.username().is_empty() || url.password().is_some() {
            return Err(invalid(
                "base_url",
                "invalid_url",
                "base_url must not carry credentials",
            ));
        }
        if !allow_network && !is_loopback(&url) {
            return Err(common::unprocessable(
                "base_url",
                "remote_url_not_allowed",
                format!(
                    "remote URL {url:?} refused without allow_network=true; a media job has no egress by default"
                ),
            ));
        }
        params.insert("source_kind".to_owned(), json!("base_url"));
        params.insert("base_url".to_owned(), json!(url.as_str()));
    }
    Ok(Value::Object(params))
}

fn is_loopback(url: &Url) -> bool {
    match url.host() {
        Some(url::Host::Domain(domain)) => domain.eq_ignore_ascii_case("localhost"),
        Some(url::Host::Ipv4(address)) => address.is_loopback(),
        Some(url::Host::Ipv6(address)) => address.is_loopback(),
        None => false,
    }
}

async fn enqueue_qa_job(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    params: Value,
) -> Result<MediaJobOut, ActionError> {
    let outputs = vec![
        Output {
            name: media_qa::REPORT_NAME.to_owned(),
            content_type: "application/json".to_owned(),
            max_bytes: media_qa::MAX_REPORT_BYTES as i64,
        },
        Output {
            name: media_qa::SCREENSHOTS_NAME.to_owned(),
            content_type: "application/zip".to_owned(),
            max_bytes: media_qa::MAX_SCREENSHOTS_ZIP_BYTES as i64,
        },
    ];
    let limits = Limits {
        cpu_millis: QA_CPU_MILLIS,
        memory_bytes: QA_MEMORY_BYTES,
        wall_secs: QA_WALL_SECS,
        max_output_bytes: QA_MAX_OUTPUT_BYTES,
    };
    let payload = serde_json::to_value(JobEnvelope {
        params: Some(params),
        inputs: Vec::new(),
        outputs,
        limits: Some(limits),
        correlation_id: None,
    })
    .map_err(|error| {
        tracing::error!(%error, "media.qa_page: the job payload does not serialise");
        ActionError::internal()
    })?;
    let encoded = serde_json::to_vec(&payload).map_err(|error| {
        tracing::error!(%error, "media.qa_page: the job payload does not serialise");
        ActionError::internal()
    })?;
    let dedupe = crate::spec::sha256_hex(&encoded);
    let enqueued = store::jobs::enqueue_tx(
        &mut *tx,
        ctx.tenant,
        media_qa::KIND,
        &dedupe,
        payload,
        None,
        QA_MAX_ATTEMPTS,
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "media.qa_page: enqueue");
        ActionError::internal()
    })?;
    let job_id = match enqueued {
        Some(job_id) => job_id,
        None => store::jobs::by_dedupe(&mut *tx, ctx.tenant, media_qa::KIND, &dedupe)
            .await
            .map_err(|error| {
                tracing::error!(%error, "media.qa_page: read the live job");
                ActionError::internal()
            })?
            .into_iter()
            .next()
            .map(|job| job.id)
            .ok_or_else(ActionError::internal)?,
    };
    Ok(MediaJobOut {
        job_id,
        kind: media_qa::KIND.to_owned(),
    })
}

/// Run browser QA across a page path set and viewport matrix through the browser image.
#[crate::action(
    name = "media.qa_page",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn media_qa_page(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: QaPageIn,
) -> Result<MediaJobOut, ActionError> {
    let params = prepare_qa_page(&mut *tx, ctx.tenant, input).await?;
    enqueue_qa_job(tx, &ctx, params).await
}

// ── content.qa_record ────────────────────────────────────────────────────────────────────

/// One recorded check on the QA report.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct QaCheckOut {
    /// Stable lowercase check id.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Whether the check passed.
    pub ok: bool,
    /// Whether a failure blocks delivery.
    pub blocking: bool,
    /// Human-readable detail.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

/// One recorded artefact hash on the QA report.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct QaArtifactOut {
    /// Artefact name (`report.json` or `screenshots.zip`).
    pub name: String,
    /// Lowercase hex sha256.
    pub sha256: String,
    /// Byte length.
    pub bytes: u64,
    /// Media type, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,
}

/// One supplied check (for example the deterministic copy/evidence/figure/SEO/caveats checks).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct QaCheckIn {
    /// Check name (or id).
    #[serde(alias = "id")]
    pub name: String,
    /// Whether the check passed.
    pub ok: bool,
    /// Whether a failure blocks delivery; defaults to true.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blocking: Option<bool>,
    /// Human-readable detail.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

/// `content.qa_record` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct QaRecordIn {
    /// The page-plan sha the QA binds to.
    pub page_plan_sha: String,
    /// The source commit the QA ran against.
    pub source_commit: String,
    /// The runner profile name; defaults to the result's profile or `content.qa`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<String>,
    /// The `media.qa_page` result document (also accepted as `qa_result` or `report`).
    #[serde(
        default,
        alias = "qa_result",
        alias = "report",
        skip_serializing_if = "Option::is_none"
    )]
    pub result: Option<Value>,
    /// A completed `media.qa_page` job id, as an alternative to passing `result` directly.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub job_id: Option<Uuid>,
    /// Additional checks (copy, evidence, figure, seo, caveats, …) to merge into the report.
    #[serde(default)]
    pub checks: Vec<QaCheckIn>,
    /// The requested status (`pass` or `fail`); absent computes it from the checks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// The digest of the build outputs the report binds (for the delivery gate).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub build_outputs_sha256: Option<String>,
    /// Viewports, when the result does not carry them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub viewports: Option<Vec<Value>>,
    /// Caveats recorded with the report.
    #[serde(default)]
    pub caveats: Vec<String>,
}

/// `content.qa_record` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct QaRecordOut {
    /// The stored `content.qa_report/1` document id.
    pub document_id: String,
    /// The document version.
    pub version: i64,
    /// The document schema marker.
    pub schema: String,
    /// `pass` or `fail`.
    pub status: String,
    /// Whether a delivery may proceed on this report.
    pub delivery_eligible: bool,
    /// The page-plan sha.
    pub page_plan_sha: String,
    /// The source commit.
    pub source_commit: String,
    /// The profile name.
    pub profile: String,
    /// The recorded viewports.
    pub viewports: Value,
    /// The recorded checks.
    pub checks: Vec<QaCheckOut>,
    /// The recorded artefact hashes.
    pub artifacts: Vec<QaArtifactOut>,
    /// The `report.json` sha256.
    pub report_json_sha256: String,
    /// The `screenshots.zip` sha256.
    pub screenshots_zip_sha256: String,
    /// The build-outputs digest the report binds.
    pub build_outputs_sha256: String,
    /// The failing check names.
    pub failed_checks: Vec<String>,
    /// Whether this call created the document (false for an idempotent repeat).
    pub created: bool,
}

fn insert_check(
    map: &mut BTreeMap<String, QaCheckOut>,
    name: String,
    ok: bool,
    blocking: bool,
    detail: Option<String>,
) {
    let key = name.trim().to_ascii_lowercase();
    if key.is_empty() {
        return;
    }
    match map.get_mut(&key) {
        Some(existing) => {
            existing.ok = existing.ok && ok;
            existing.blocking = existing.blocking || blocking;
            if let Some(detail) = detail {
                existing.detail = Some(match existing.detail.take() {
                    Some(previous) if !previous.is_empty() => format!("{previous}; {detail}"),
                    _ => detail,
                });
            }
        }
        None => {
            map.insert(
                key.clone(),
                QaCheckOut {
                    id: key,
                    name: name.trim().to_owned(),
                    ok,
                    blocking,
                    detail,
                },
            );
        }
    }
}

fn canonical_checks(
    result: &Value,
    supplied: &[QaCheckIn],
) -> Result<Vec<QaCheckOut>, ActionError> {
    let mut map: BTreeMap<String, QaCheckOut> = BTreeMap::new();
    for check in supplied {
        insert_check(
            &mut map,
            check.name.clone(),
            check.ok,
            check.blocking.unwrap_or(true),
            check.detail.clone(),
        );
    }
    if let Some(entries) = result.get("checks").and_then(Value::as_array) {
        for entry in entries {
            let name = entry
                .get("id")
                .or_else(|| entry.get("name"))
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_owned();
            if name.is_empty() {
                return Err(invalid(
                    "result.checks",
                    "missing_name",
                    "a QA check carries no id or name",
                ));
            }
            let ok = entry
                .get("ok")
                .and_then(Value::as_bool)
                .or_else(|| {
                    entry.get("status").and_then(Value::as_str).map(|status| {
                        status.eq_ignore_ascii_case("pass") || status.eq_ignore_ascii_case("ok")
                    })
                })
                .unwrap_or(false);
            let blocking = entry
                .get("blocking")
                .and_then(Value::as_bool)
                .unwrap_or(true);
            let detail = entry
                .get("detail")
                .and_then(Value::as_str)
                .map(str::to_owned);
            insert_check(&mut map, name, ok, blocking, detail);
        }
    }
    let checks: Vec<QaCheckOut> = map.into_values().collect();
    if checks.is_empty() {
        return Err(invalid(
            "result.checks",
            "required",
            "a QA result carries no checks",
        ));
    }
    Ok(checks)
}

fn parse_report_artifacts(
    result: &Value,
) -> Result<(Vec<QaArtifactOut>, String, String), ActionError> {
    let raw = result
        .get("artifacts")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut artifacts: Vec<QaArtifactOut> = Vec::new();
    let mut report_sha: Option<String> = None;
    let mut screenshots_sha: Option<String> = None;
    for (index, item) in raw.iter().enumerate() {
        let name = item
            .get("name")
            .and_then(Value::as_str)
            .map(str::trim)
            .unwrap_or("");
        if name.is_empty() {
            return Err(invalid(
                "result.artifacts",
                "missing_name",
                format!("artifact {index} carries no name"),
            ));
        }
        let sha = item.get("sha256").and_then(Value::as_str).unwrap_or("");
        if !common::is_sha256(sha) {
            return Err(invalid(
                "result.artifacts",
                "invalid_sha256",
                format!("artifact {name:?} carries no lowercase hex sha256"),
            ));
        }
        let bytes = item.get("bytes").and_then(Value::as_u64).unwrap_or(0);
        if bytes == 0 {
            return Err(invalid(
                "result.artifacts",
                "invalid_bytes",
                format!("artifact {name:?} carries no byte count"),
            ));
        }
        if name == media_qa::REPORT_NAME {
            report_sha = Some(sha.to_owned());
        }
        if name == media_qa::SCREENSHOTS_NAME {
            screenshots_sha = Some(sha.to_owned());
        }
        artifacts.push(QaArtifactOut {
            name: name.to_owned(),
            sha256: sha.to_owned(),
            bytes,
            content_type: item
                .get("content_type")
                .and_then(Value::as_str)
                .map(str::to_owned),
        });
    }
    let Some(report_sha) = report_sha else {
        return Err(invalid(
            "result.artifacts",
            "required",
            "the QA result must carry a report.json artifact sha256",
        ));
    };
    let Some(screenshots_sha) = screenshots_sha else {
        return Err(invalid(
            "result.artifacts",
            "required",
            "the QA result must carry a screenshots.zip artifact sha256",
        ));
    };
    artifacts.sort_by(|left, right| left.name.cmp(&right.name));
    Ok((artifacts, report_sha, screenshots_sha))
}

fn report_viewports(result: &Value, supplied: Option<&Vec<Value>>) -> Value {
    if let Some(viewports) = result.get("viewports").and_then(Value::as_array)
        && !viewports.is_empty()
    {
        return Value::Array(viewports.clone());
    }
    if let Some(viewports) = supplied {
        return Value::Array(viewports.clone());
    }
    let mut names = BTreeSet::new();
    if let Some(pages) = result.get("pages").and_then(Value::as_array) {
        for page in pages {
            if let Some(viewports) = page.get("viewports").and_then(Value::as_array) {
                for entry in viewports {
                    if let Some(name) = entry.pointer("/viewport/name").and_then(Value::as_str) {
                        names.insert(name.to_owned());
                    }
                }
            }
        }
    }
    if names.is_empty() {
        json!([])
    } else {
        json!(names.into_iter().collect::<Vec<String>>())
    }
}

async fn read_qa_result(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &QaRecordIn,
) -> Result<Value, ActionError> {
    if let Some(result) = input.result.clone() {
        if !result.is_object() {
            return Err(invalid(
                "result",
                "invalid_value",
                "result must be a media.qa_page result object",
            ));
        }
        return Ok(result);
    }
    if let Some(job_id) = input.job_id {
        let job = store::jobs::get_tx(&mut *conn, tenant, job_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, "content.qa_record: read the QA job");
                ActionError::internal()
            })?
            .ok_or_else(|| ActionError::resource_not_found("such job"))?;
        if job.kind != media_qa::KIND {
            return Err(invalid(
                "job_id",
                "wrong_kind",
                format!(
                    "job {job_id} is kind {:?}, not {:?}",
                    job.kind,
                    media_qa::KIND
                ),
            ));
        }
        let result = job.payload.get("result").cloned().unwrap_or(Value::Null);
        let inner = result
            .get("result")
            .filter(|value| value.is_object())
            .cloned()
            .unwrap_or(result);
        if !inner.is_object() {
            return Err(invalid(
                "job_id",
                "no_result",
                format!("job {job_id} carries no media.qa_page result"),
            ));
        }
        return Ok(inner);
    }
    Err(invalid(
        "result",
        "required",
        "one of result or job_id is required",
    ))
}

/// Store a `media.qa_page` result as a `content.qa_report/1` document bound to the page plan sha
/// and source commit.
#[crate::action(
    name = "content.qa_record",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn content_qa_record(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: QaRecordIn,
) -> Result<QaRecordOut, ActionError> {
    let action = QA_RECORD_ACTION;
    let page_plan_sha = common::clean_required("page_plan_sha", &input.page_plan_sha)?;
    if !common::is_sha256(&page_plan_sha) {
        return Err(invalid(
            "page_plan_sha",
            "invalid_sha256",
            "page_plan_sha must be a lowercase 64-hex sha256",
        ));
    }
    let source_commit = common::clean_required("source_commit", &input.source_commit)?;
    if source_commit.len() > 128
        || source_commit
            .chars()
            .any(|ch| ch.is_control() || ch.is_whitespace())
    {
        return Err(invalid(
            "source_commit",
            "invalid_value",
            "source_commit must be a single token up to 128 characters",
        ));
    }
    let requested_status = input
        .status
        .as_deref()
        .map(|value| value.trim().to_ascii_lowercase());
    if let Some(status) = &requested_status
        && status != "pass"
        && status != "fail"
    {
        return Err(invalid(
            "status",
            "invalid_value",
            "status must be pass or fail",
        ));
    }

    let result = read_qa_result(&mut *tx, ctx.tenant, &input).await?;
    let checks = canonical_checks(&result, &input.checks)?;
    let artifacts = parse_report_artifacts(&result)?;
    let (artifacts, report_json_sha256, screenshots_zip_sha256) = artifacts;
    let failing_blocking: Vec<String> = checks
        .iter()
        .filter(|check| check.blocking && !check.ok)
        .map(|check| check.name.clone())
        .collect();
    let computed_ok = failing_blocking.is_empty();
    if requested_status.as_deref() == Some("pass") && !computed_ok {
        let detail = format!(
            "content.qa_record cannot store status pass: blocking check(s) failed ({})",
            failing_blocking.join(", ")
        );
        return Err(
            ActionError::new(422, QA_BLOCKING_CHECK_FAILED, detail.clone()).with_errors(vec![
                FieldError {
                    field: "status".to_owned(),
                    code: QA_BLOCKING_CHECK_FAILED.to_owned(),
                    detail,
                },
            ]),
        );
    }
    let status = match requested_status.as_deref() {
        Some("pass") => "pass",
        Some("fail") => "fail",
        _ => {
            if computed_ok {
                "pass"
            } else {
                "fail"
            }
        }
    };
    let build_outputs_sha256 = match input
        .build_outputs_sha256
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        Some(value) => {
            if !common::is_sha256(value) {
                return Err(invalid(
                    "build_outputs_sha256",
                    "invalid_sha256",
                    "build_outputs_sha256 must be a lowercase 64-hex sha256",
                ));
            }
            value.to_owned()
        }
        None => super::delivery::build_outputs_digest(&[]),
    };
    let profile_name = input
        .profile
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .or_else(|| {
            result
                .pointer("/profile/name")
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .unwrap_or_else(|| DEFAULT_QA_PROFILE.to_owned());
    let viewports = report_viewports(&result, input.viewports.as_ref());
    let delivery_eligible = status == "pass" && computed_ok;
    let failed_checks: Vec<String> = checks
        .iter()
        .filter(|check| !check.ok)
        .map(|check| check.name.clone())
        .collect();
    let checks_for_output = checks.clone();
    let artifacts_for_output = artifacts.clone();
    let report = json!({
        "schema": QA_REPORT_SCHEMA,
        "page_plan_sha": page_plan_sha,
        "source_commit": source_commit,
        "profile": {
            "name": profile_name,
            "runner": media_qa::KIND,
            "render_path": action,
        },
        "viewports": viewports,
        "checks": checks.clone(),
        "status": status,
        "delivery_eligible": delivery_eligible,
        "report_json_sha256": report_json_sha256,
        "screenshots_zip_sha256": screenshots_zip_sha256,
        "build_outputs_sha256": build_outputs_sha256,
        "artifacts": artifacts.clone(),
        "caveats": input.caveats,
        "source_status": result.get("status").cloned().unwrap_or(Value::Null),
        "summary": result.get("summary").cloned().unwrap_or(Value::Null),
    });
    let report_hash = common::content_hash(&report);
    let document_id = Uuid::new_v5(
        &Uuid::NAMESPACE_URL,
        format!(
            "conveyor:content.qa_record:{}:{}:{}:{}",
            ctx.tenant, page_plan_sha, source_commit, report_hash
        )
        .as_bytes(),
    );
    let actor = common::recorded_actor(ctx.actor_id);
    let (created, version) = if let Some(existing) =
        store::document::get_document_tx(&mut *tx, ctx.tenant, document_id)
            .await
            .map_err(|error| crate::documents::document_error(error, action))?
    {
        if existing.status != "active" {
            return Err(common::conflict(
                "qa_report_conflict",
                format!(
                    "QA report document {document_id} exists with status {}",
                    existing.status
                ),
            ));
        }
        (false, common::version_i64(existing.version))
    } else {
        let body = format!(
            "# Content QA report\n\nPlan SHA: `{page_plan_sha}`\nSource commit: `{source_commit}`\nProfile: {profile_name}\nStatus: {status}\n"
        );
        let body_sha = crate::spec::sha256_hex(body.as_bytes());
        let mut meta = serde_json::Map::new();
        meta.insert("content_type".to_owned(), json!("text/markdown"));
        meta.insert("size_bytes".to_owned(), json!(body.len() as i64));
        meta.insert("sha256".to_owned(), json!(body_sha));
        meta.insert("schema".to_owned(), json!(QA_REPORT_SCHEMA));
        meta.insert("page_plan_sha".to_owned(), json!(page_plan_sha));
        meta.insert("source_commit".to_owned(), json!(source_commit));
        meta.insert("status".to_owned(), json!(status));
        meta.insert(
            "build_outputs_sha256".to_owned(),
            json!(build_outputs_sha256),
        );
        meta.insert(QA_REPORT_KEY.to_owned(), report);
        let document = NewDocument {
            id: document_id,
            project_id: None,
            card_id: None,
            parent_document_id: None,
            kind: "document".to_owned(),
            title: format!("Content QA report {page_plan_sha}"),
            status: "active".to_owned(),
            object_key: None,
            content_hash: Some(body_sha),
            body: Some(body),
            external_ref: None,
            meta: Value::Object(meta),
            publishable: false,
            category: Some("content_qa_report".to_owned()),
            unit: None,
            created_by: actor,
            updated_by: actor,
        };
        let record = store::document::create_document_tx(&mut *tx, ctx.tenant, &document)
            .await
            .map_err(|error| crate::documents::document_error(error, action))?;
        common::write_revision_tx(&mut *tx, ctx.tenant, &record, "created", actor).await?;
        common::emit_created_tx(&mut *tx, &ctx, &record, QA_REPORT_SCHEMA).await?;
        (true, common::version_i64(record.version))
    };

    Ok(QaRecordOut {
        document_id: document_id.to_string(),
        version,
        schema: QA_REPORT_SCHEMA.to_owned(),
        status: status.to_owned(),
        delivery_eligible,
        page_plan_sha,
        source_commit,
        profile: profile_name,
        viewports,
        checks: checks_for_output,
        artifacts: artifacts_for_output,
        report_json_sha256,
        screenshots_zip_sha256,
        build_outputs_sha256,
        failed_checks,
        created,
    })
}

// ── the delivery readiness QA gate ───────────────────────────────────────────────────────

/// What the delivery readiness gate expects the QA report to be bound to.
#[derive(Clone, Debug)]
pub struct QaGateExpectation<'a> {
    /// The current page-plan sha.
    pub page_plan_sha: &'a str,
    /// The current source commit.
    pub source_commit: &'a str,
    /// The committed build-outputs digest, when the gate checks it.
    pub build_outputs_sha256: Option<&'a str>,
}

/// The gate's verdict for a passing, plan-bound QA report.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct QaGateVerdict {
    /// The QA report document id.
    pub qa_report_document_id: String,
    /// Always `pass` on a verdict.
    pub status: String,
    /// The matched page-plan sha.
    pub page_plan_sha: String,
    /// The matched source commit.
    pub source_commit: String,
    /// The recorded viewports.
    pub viewports: Value,
    /// The recorded checks (all passing).
    pub checks: Vec<QaCheckOut>,
    /// The recorded artefacts.
    pub artifacts: Vec<QaArtifactOut>,
    /// The `report.json` sha256.
    pub report_json_sha256: String,
    /// The `screenshots.zip` sha256.
    pub screenshots_zip_sha256: String,
    /// The bound build-outputs digest.
    pub build_outputs_sha256: String,
    /// Whether a delivery may proceed.
    pub delivery_eligible: bool,
    /// The action that asked for the gate.
    pub gate: String,
}

fn gate_refusal(detail: String) -> ActionError {
    ActionError::new(422, QA_GATE_ERROR, detail.clone()).with_errors(vec![FieldError {
        field: "qa_report_document_id".to_owned(),
        code: QA_GATE_ERROR.to_owned(),
        detail,
    }])
}

/// Check a stored `content.qa_report/1` against the current page-plan sha and source commit.
///
/// A stale or different `page_plan_sha` or `source_commit`, a non-passing report or a failed
/// recorded check is refused with the `qa_report_not_passing` QA-gate error and no delivery
/// eligibility.
pub async fn qa_gate_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    qa_report_document_id: Uuid,
    expected: &QaGateExpectation<'_>,
    action: &str,
) -> Result<QaGateVerdict, ActionError> {
    let document = store::document::get_document_tx(&mut *conn, tenant, qa_report_document_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, action, "content.qa_gate: read the QA report");
            ActionError::internal()
        })?
        .filter(|record| record.status == "active")
        .ok_or_else(|| {
            gate_refusal(format!(
                "QA gate refused: the QA report document {qa_report_document_id} is missing or inactive (delivery eligibility: false)"
            ))
        })?;
    let raw = document.meta.get(QA_REPORT_KEY).cloned().ok_or_else(|| {
        gate_refusal(format!(
            "QA gate refused: document {qa_report_document_id} carries no meta.qa_report (delivery eligibility: false)"
        ))
    })?;
    let schema = raw.get("schema").and_then(Value::as_str).unwrap_or("");
    if schema != QA_REPORT_SCHEMA {
        return Err(gate_refusal(format!(
            "QA gate refused: QA report schema {schema:?} is not {QA_REPORT_SCHEMA:?} (delivery eligibility: false)"
        )));
    }
    let status = raw.get("status").and_then(Value::as_str).unwrap_or("");
    if status != "pass" {
        return Err(gate_refusal(format!(
            "QA gate refused: QA report status {status:?} is not \"pass\" (delivery eligibility: false)"
        )));
    }
    let plan_sha = raw
        .get("page_plan_sha")
        .and_then(Value::as_str)
        .unwrap_or("");
    if plan_sha != expected.page_plan_sha {
        return Err(gate_refusal(format!(
            "QA gate refused: stale or different page_plan_sha {plan_sha:?}, expected {:?} (delivery eligibility: false)",
            expected.page_plan_sha
        )));
    }
    let source_commit = raw
        .get("source_commit")
        .and_then(Value::as_str)
        .unwrap_or("");
    if source_commit != expected.source_commit {
        return Err(gate_refusal(format!(
            "QA gate refused: stale or different source_commit {source_commit:?}, expected {:?} (delivery eligibility: false)",
            expected.source_commit
        )));
    }
    let build_digest = raw
        .get("build_outputs_sha256")
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or("");
    if build_digest.is_empty() || !common::is_sha256(build_digest) {
        return Err(gate_refusal(
            "QA gate refused: the QA report binds no build_outputs_sha256 (delivery eligibility: false)"
                .to_owned(),
        ));
    }
    if let Some(expected_digest) = expected.build_outputs_sha256
        && build_digest != expected_digest.trim()
    {
        return Err(gate_refusal(format!(
            "QA gate refused: stale or different build_outputs_sha256 {build_digest:?}, expected {:?} (delivery eligibility: false)",
            expected_digest
        )));
    }
    let checks_raw = raw
        .get("checks")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    if checks_raw.is_empty() {
        return Err(gate_refusal(
            "QA gate refused: the QA report carries no recorded checks (delivery eligibility: false)"
                .to_owned(),
        ));
    }
    let mut recorded: BTreeMap<String, bool> = BTreeMap::new();
    let mut checks_out: Vec<QaCheckOut> = Vec::with_capacity(checks_raw.len());
    for check in &checks_raw {
        let name = check
            .get("name")
            .or_else(|| check.get("id"))
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| {
                gate_refusal(
                    "QA gate refused: a QA report check carries no name or id (delivery eligibility: false)"
                        .to_owned(),
                )
            })?;
        let ok = check
            .get("ok")
            .and_then(Value::as_bool)
            .or_else(|| {
                check.get("status").and_then(Value::as_str).map(|status| {
                    status.eq_ignore_ascii_case("pass") || status.eq_ignore_ascii_case("ok")
                })
            })
            .unwrap_or(false);
        if !ok {
            return Err(gate_refusal(format!(
                "QA gate refused: the QA report records a failing check {name:?} (delivery eligibility: false)"
            )));
        }
        let key = name.to_ascii_lowercase();
        if recorded.insert(key.clone(), ok).is_some() {
            return Err(gate_refusal(format!(
                "QA gate refused: the QA report records check {name:?} twice (delivery eligibility: false)"
            )));
        }
        checks_out.push(QaCheckOut {
            id: key,
            name: name.to_owned(),
            ok,
            blocking: check
                .get("blocking")
                .and_then(Value::as_bool)
                .unwrap_or(true),
            detail: check
                .get("detail")
                .and_then(Value::as_str)
                .map(str::to_owned),
        });
    }
    let (artifacts, report_json_sha256, screenshots_zip_sha256) = parse_report_artifacts(&raw)
        .map_err(|error| {
            gate_refusal(format!(
                "QA gate refused: {} (delivery eligibility: false)",
                error.detail
            ))
        })?;
    Ok(QaGateVerdict {
        qa_report_document_id: document.id.to_string(),
        status: status.to_owned(),
        page_plan_sha: plan_sha.to_owned(),
        source_commit: source_commit.to_owned(),
        viewports: raw.get("viewports").cloned().unwrap_or(json!([])),
        checks: checks_out,
        artifacts,
        report_json_sha256,
        screenshots_zip_sha256,
        build_outputs_sha256: build_digest.to_owned(),
        delivery_eligible: true,
        gate: action.to_owned(),
    })
}
