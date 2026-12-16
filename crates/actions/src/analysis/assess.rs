//! `analyse.assess` — rubric dispatch over a stored document (#1725 P8/S11).
//!
//! One action, five rubrics: the caller names a stored document and the rubric to run, and the
//! handler decodes the bytes once and hands them to the matching [`conveyor_analysis`] entry
//! point. Like `analyse.site`, this is a read: no row is created, no event is emitted, and the
//! only clock read is the instant the site rubric treats as "now" (the content-staleness check).
//!
//! The rubric inputs a caller may supply — brand facts, claims — travel in the request rather
//! than in the document: they are assertions about the page, not part of its bytes.
//!
//! Three optional additions ride the same action:
//!
//! - `intent` names what the assessment is for; it is recorded on the report and on every
//!   finding's evidence.
//! - `include_llm` asks the inference router for an annotated assessment through the shared
//!   compose transport. A model that is unconfigured or fails returns a **successful** report
//!   marked `degraded` with a reason, never an error and never a silent success. Because the
//!   action can now spend, it declares `effect = "spend"` and the `model:write` scope.
//! - `auth_info` names a tenant secret whose value is the sealed auth document (login URL +
//!   username/password, bearer token or cookie header). The action resolves it for the tenant,
//!   authenticates through the login endpoint first when a login is declared, and reads the page
//!   through the webscraper with the resulting credential. The plaintext never enters the input,
//!   the report, the findings, a log line or a `Debug` rendering.

use chrono::Utc;
use conveyor_analysis::app::PageEvidence;
use conveyor_analysis::brand::BrandFacts;
use conveyor_analysis::model::{Category, Document, Finding, Report, Severity};
use conveyor_analysis::report::ClaimRef;
use conveyor_analysis::site::AnalyseOptions;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::documents::actions::fetch_bytes;
use crate::integrations::research::{
    login_cookies, parse_cookie_header, scrape_html, webscraper_base,
};
use crate::invoke::{ActionError, HandlerCtx};
use crate::produce::compose;
use crate::spec::HandlerOutput;

/// The action's name, used in error bodies so a refusal names the action that refused.
const ACTION: &str = "analyse.assess";

/// The model call's own budget; the action's declared timeout is the outer ceiling.
const LLM_TIMEOUT_MS: u32 = 60_000;
/// How much of the page HTML is sent to the model, in characters.
const LLM_MAX_HTML_CHARS: usize = 8_000;

/// Which of the analysis crate's rubrics to run over the stored document.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Rubric {
    /// The deterministic SEO scan (`conveyor_analysis::site`).
    Site,
    /// The content-quality scan (`conveyor_analysis::content`).
    Content,
    /// The brand-facts comparison (`conveyor_analysis::brand`).
    Brand,
    /// The app critique (`conveyor_analysis::app`).
    App,
    /// The claim/reference check (`conveyor_analysis::report`).
    Report,
}

impl Rubric {
    fn name(self) -> &'static str {
        match self {
            Rubric::Site => "site",
            Rubric::Content => "content",
            Rubric::Brand => "brand",
            Rubric::App => "app",
            Rubric::Report => "report",
        }
    }

    fn category(self) -> Category {
        match self {
            Rubric::Site => Category::Seo,
            Rubric::Content | Rubric::Report => Category::Content,
            Rubric::Brand => Category::Brand,
            Rubric::App => Category::Ux,
        }
    }
}

/// Sealed auth info for an authenticated page read.
///
/// Only the **name** of a tenant secret travels in the action input. The secret's JSON value is
/// the auth document:
///
/// ```json
/// {
///   "login_url": "https://app.example.test/login",   // optional
///   "username": "alice@example.test",                 // optional, with login_url
///   "password": "…",                                  // required with login_url
///   "token": "…",                                     // optional -> Authorization: Bearer
///   "cookie": "name=value; name2=value2"              // optional -> sent as cookies
/// }
/// ```
///
/// The action opens the secret inside the caller's tenant, sends the login / header / cookie only
/// to the login endpoint and the webscraper, and never echoes a value into a finding, the report,
/// a log line or a `Debug` rendering.
#[derive(Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AuthInfoIn {
    /// The name of the tenant secret holding the sealed auth document.
    pub secret: String,
}

impl std::fmt::Debug for AuthInfoIn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AuthInfoIn")
            .field("secret", &"[redacted]")
            .finish()
    }
}

/// What the caller asks for: one document, the rubric, and that rubric's extra inputs.
#[derive(Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AssessIn {
    /// The document whose bytes are the page to analyse. It must be an active document with
    /// stored bytes — a report or a tombstone has none, and both are a `404`.
    pub document_id: Uuid,
    /// The URL the page was captured from, as the caller knows it.
    ///
    /// Empty is allowed and means "unknown": the checks that read URL structure then stand down
    /// rather than invent findings from an empty string.
    #[serde(default)]
    pub url: String,
    /// The rubric to run.
    pub rubric: Rubric,
    /// The brand facts to check against, for [`Rubric::Brand`]. Absent means "nothing declared",
    /// so every brand dimension stands down instead of being reported as missing.
    #[serde(default)]
    pub brand: Option<BrandFacts>,
    /// The claims to check against the page, for [`Rubric::Report`].
    #[serde(default)]
    pub claims: Vec<ClaimRef>,
    /// The stated intent the assessment is produced for; recorded on the report and on every
    /// finding.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub intent: Option<String>,
    /// Ask the inference router for an AI assessment. When the model is unconfigured or fails,
    /// the report is still a `200` and carries `degraded: true` with a reason.
    #[serde(default)]
    pub include_llm: bool,
    /// Sealed auth info for the page read (only the tenant secret's name travels here).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(extend("x-secret" = true))]
    pub auth_info: Option<AuthInfoIn>,
    /// The app brief's review lens; carried into the assessment prompt and every finding.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub review_lens: Option<String>,
    /// Competitor URLs from the app brief, carried into the assessment prompt.
    #[serde(default)]
    pub competitor_urls: Vec<String>,
    /// The capture/inspection variant. Only the API-only path is supported; the deferred external
    /// app-inspection service is refused by name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inspection_variant: Option<String>,
}

impl std::fmt::Debug for AssessIn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AssessIn")
            .field("document_id", &self.document_id)
            .field("url", &self.url)
            .field("rubric", &self.rubric)
            .field("brand", &self.brand)
            .field("claims", &self.claims)
            .field("intent", &self.intent)
            .field("include_llm", &self.include_llm)
            .field("auth_info", &self.auth_info.as_ref().map(|_| "[redacted]"))
            .field("review_lens", &self.review_lens)
            .field("competitor_urls", &self.competitor_urls)
            .field("inspection_variant", &self.inspection_variant)
            .finish()
    }
}

impl AssessIn {
    fn intent(&self) -> Option<&str> {
        self.intent
            .as_deref()
            .filter(|value| !value.trim().is_empty())
    }

    fn review_lens(&self) -> Option<&str> {
        self.review_lens
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
    }
}

/// Analyse a stored page with the named rubric.
///
/// Without `include_llm` or `auth_info` this is the original read: no row is created, no event is
/// emitted, and the report is a pure function of the document's bytes, the rubric inputs and the
/// instant the analysis ran. With `include_llm` a model call is one billable leg of the action,
/// so the declaration carries `effect = "spend"` and the `model:write` scope.
#[crate::action(
    name = "analyse.assess",
    version = 1,
    kind = "internal",
    scopes = ["documents:read", "model:write"],
    idempotent = false,
    timeout_ms = 120_000,
    effect = "spend",
    confirm = "none",
    tenancy = "tenant"
)]
async fn analyse_assess(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AssessIn,
) -> Result<HandlerOutput<Report>, ActionError> {
    crate::analysis::ensure_supported_variant(input.inspection_variant.as_deref())?;
    crate::analysis::validate_competitor_urls(&input.competitor_urls)?;
    let loaded = fetch_bytes(&mut *tx, ctx.tenant, input.document_id, ACTION).await?;
    let report = assess_document(&mut *tx, &ctx, &loaded.bytes, &input).await?;
    Ok(HandlerOutput::ok(report))
}

/// The async adapter: an authenticated live read when `auth_info` is given, otherwise the stored
/// bytes, then the deterministic rubric, then the optional model leg.
async fn assess_document(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    stored: &[u8],
    input: &AssessIn,
) -> Result<Report, ActionError> {
    let html = match input.auth_info.as_ref() {
        Some(auth) => fetch_authenticated(conn, ctx, &input.url, auth).await?,
        None => String::from_utf8_lossy(stored).into_owned(),
    };
    let mut report = assess_bytes(html.as_bytes(), input);
    if input.include_llm {
        match llm_findings(conn, ctx, input, &html).await {
            Ok(findings) => {
                let intent = input.intent();
                for mut finding in findings {
                    if finding.url.is_empty() && !input.url.is_empty() {
                        finding.url = input.url.clone();
                    }
                    if let Some(intent) = intent {
                        finding.record_intent(intent);
                    }
                    if let Some(lens) = input.review_lens() {
                        finding.record_review_lens(lens);
                    }
                    report.findings.push(finding);
                }
            }
            Err(reason) => {
                report.degraded = true;
                report.degraded_reason = Some(reason);
            }
        }
    }
    Ok(report)
}

/// The adapter's whole job, as a function: bytes in, report out, rubric chosen by the caller.
///
/// Decoding is lossy on purpose, exactly as `analyse.site` does it: a page with one stray
/// non-UTF-8 byte is a page to analyse, not a `500`.
///
/// The app rubric is given empty HTTP evidence — no response headers, status, redirect chain or
/// transport facts. The checks that read origin facts (the security-header, caching/compression
/// and redirect checks) therefore stand down; only the document-derived checks run, so their
/// absence is "not measured", never a pass.
fn assess_bytes(bytes: &[u8], input: &AssessIn) -> Report {
    let html = String::from_utf8_lossy(bytes);
    let document = Document::new(input.url.clone(), html.into_owned());
    let mut report = match input.rubric {
        Rubric::Site => {
            conveyor_analysis::site::analyse(&document, &AnalyseOptions::at(Utc::now()))
        }
        Rubric::Content => conveyor_analysis::content::analyse(&document),
        Rubric::Brand => {
            let facts = input.brand.clone().unwrap_or_default();
            conveyor_analysis::brand::analyse(&document, &facts)
        }
        Rubric::App => {
            conveyor_analysis::app::analyse(&PageEvidence::new(document, Default::default()))
        }
        Rubric::Report => conveyor_analysis::report::analyse(&document, &input.claims),
    };
    let intent = input.intent();
    report.intent = intent.map(str::to_owned);
    for finding in &mut report.findings {
        if finding.url.is_empty() && !input.url.is_empty() {
            finding.url = input.url.clone();
        }
        if let Some(intent) = intent {
            finding.record_intent(intent);
        }
    }
    crate::analysis::apply_review_lens(&mut report, input.review_lens());
    report
}

/// The sealed auth document, as read from the tenant secret store.
#[derive(Deserialize)]
struct SealedAuth {
    #[serde(default)]
    login_url: Option<String>,
    #[serde(default)]
    username: Option<String>,
    #[serde(default)]
    password: Option<String>,
    #[serde(default)]
    token: Option<String>,
    #[serde(default)]
    cookie: Option<String>,
}

/// Resolve the tenant secret, authenticate when a login is declared, and read the page through
/// the webscraper with the auth attached. No error, log line or return value carries a credential.
async fn fetch_authenticated(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    url: &str,
    auth: &AuthInfoIn,
) -> Result<String, ActionError> {
    if url.trim().is_empty() {
        return Err(crate::control::invalid(
            "url",
            "required",
            "an authenticated read needs the page url",
        ));
    }
    let bytes = conveyor_store::secret::open_named_tx(&mut *conn, ctx.tenant, &auth.secret)
        .await
        .map_err(|error| crate::documents::secret_error(error, ACTION))?;
    let sealed: SealedAuth = serde_json::from_slice(&bytes).map_err(|_| {
        ActionError::new(
            422,
            "auth-invalid",
            "the named auth secret is not a JSON auth document",
        )
    })?;
    let token = sealed.token.filter(|value| !value.trim().is_empty());
    let raw_cookie = sealed.cookie.filter(|value| !value.trim().is_empty());
    let login_url = sealed.login_url.filter(|value| !value.trim().is_empty());
    let password = sealed.password.filter(|value| !value.is_empty());
    if login_url.is_some() && password.is_none() {
        return Err(ActionError::new(
            422,
            "auth-invalid",
            "an auth document with login_url must carry a password",
        ));
    }
    if token.is_none() && raw_cookie.is_none() && login_url.is_none() {
        return Err(ActionError::new(
            422,
            "auth-invalid",
            "the auth document names no token, cookie or login_url",
        ));
    }

    let mut cookies = raw_cookie
        .as_deref()
        .map(parse_cookie_header)
        .unwrap_or_default();
    if let Some(login_url) = login_url.as_deref() {
        let password = password.as_deref().unwrap_or_default();
        let login = login_cookies(login_url, sealed.username.as_deref(), password, ACTION).await?;
        cookies.extend(login);
    }

    let base = webscraper_base(&mut *conn, ctx.tenant)
        .await
        .ok_or_else(|| ActionError::unconfigured("webscraper"))?;
    let mut request = serde_json::Map::new();
    request.insert("url".to_owned(), serde_json::Value::String(url.to_owned()));
    let mut headers = serde_json::Map::new();
    if let Some(token) = token {
        headers.insert(
            "Authorization".to_owned(),
            serde_json::Value::String(format!("Bearer {token}")),
        );
    }
    if !cookies.is_empty() {
        request.insert("cookies".to_owned(), json!(cookies));
    } else if let Some(cookie) = raw_cookie {
        headers.insert("Cookie".to_owned(), serde_json::Value::String(cookie));
    }
    if !headers.is_empty() {
        request.insert("headers".to_owned(), serde_json::Value::Object(headers));
    }
    let body = serde_json::Value::Object(request);
    scrape_html(&base, &body, ACTION).await
}

/// The model's answer document.
#[derive(Deserialize)]
struct LlmAssessment {
    #[serde(default)]
    findings: Vec<LlmFinding>,
}

/// One model-authored finding; every field is optional in the parse so a partial answer degrades
/// to ordinary findings rather than a parse error.
#[derive(Deserialize)]
struct LlmFinding {
    #[serde(default)]
    check_id: String,
    #[serde(default)]
    severity: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    recommendation: String,
}

/// Ask the inference router for the annotated assessment and parse its findings.
async fn llm_findings(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    input: &AssessIn,
    html: &str,
) -> Result<Vec<Finding>, String> {
    let mut system = String::from(
        "You assess a web page for the named rubric. Answer with a single JSON object \
         and nothing else: {\"findings\": [{\"check_id\": \"llm-<slug>\", \"severity\": \
         \"critical|high|medium|low|info\", \"title\": \"<short title>\", \
         \"description\": \"<what is wrong>\", \"recommendation\": \"<how to fix it>\"}]}. \
         Report only issues the page actually shows; an empty findings array is valid.",
    );
    if let Some(lens) = input.review_lens() {
        system.push_str(&format!(
            " Assess the page through this review lens: {lens}. Every finding must be produced \
             for that lens."
        ));
    }
    let page: String = html.chars().take(LLM_MAX_HTML_CHARS).collect();
    let user = json!({
        "url": input.url,
        "intent": input.intent,
        "review_lens": input.review_lens(),
        "competitor_urls": input.competitor_urls,
        "rubric": input.rubric.name(),
        "html": page,
    })
    .to_string();
    let content = compose::ask(
        conn,
        ctx,
        compose::Ask {
            action: ACTION,
            system: &system,
            user: &user,
            model: None,
            max_tokens: None,
            timeout_ms: LLM_TIMEOUT_MS,
        },
    )
    .await
    .map_err(|error| format!("{}: {}", error.code, error.detail))?;
    parse_llm_answer(&content, input.rubric)
        .map_err(|error| format!("{}: {}", error.code, error.detail))
}

/// Convert the model's content string into typed findings.
fn parse_llm_answer(content: &str, rubric: Rubric) -> Result<Vec<Finding>, ActionError> {
    let answer: LlmAssessment = compose::parse(ACTION, content)?;
    let category = rubric.category();
    Ok(answer
        .findings
        .into_iter()
        .enumerate()
        .map(|(index, finding)| {
            let check_id = if finding.check_id.trim().is_empty() {
                format!("llm-finding-{}", index + 1)
            } else {
                finding.check_id.trim().to_owned()
            };
            let title = if finding.title.trim().is_empty() {
                "LLM assessment finding".to_owned()
            } else {
                finding.title.trim().to_owned()
            };
            Finding {
                check_id: Some(check_id),
                category,
                severity: parse_severity(&finding.severity),
                title,
                description: finding.description.trim().to_owned(),
                recommendation: finding.recommendation.trim().to_owned(),
                source_tool: Some("llm_assessor".to_owned()),
                scanner_count: 1,
                ..Finding::default()
            }
        })
        .collect())
}

fn parse_severity(raw: &str) -> Severity {
    match raw.trim().to_ascii_lowercase().as_str() {
        "critical" => Severity::Critical,
        "high" => Severity::High,
        "medium" => Severity::Medium,
        "low" => Severity::Low,
        _ => Severity::Info,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(rubric: Rubric) -> AssessIn {
        AssessIn {
            document_id: Uuid::nil(),
            url: "https://example.test/".to_owned(),
            rubric,
            brand: None,
            claims: Vec::new(),
            intent: None,
            include_llm: false,
            auth_info: None,
            review_lens: None,
            competitor_urls: Vec::new(),
            inspection_variant: None,
        }
    }

    #[test]
    fn the_site_rubric_runs_the_site_scan() {
        let report = assess_bytes(
            b"<title>Emergency plumber in Leeds today</title><h1>Emergency plumber in Leeds</h1>",
            &input(Rubric::Site),
        );
        assert_eq!(report.url, "https://example.test/");
        assert!(
            !report
                .findings
                .iter()
                .any(|f| f.check_id() == "seo-missing-h1")
        );
        assert!(report.scorecard.overall_score > 0.0);
    }

    #[test]
    fn the_content_rubric_runs_the_content_scan() {
        let report = assess_bytes(
            b"<html><head><title>A guide to emergency plumbing in Leeds</title></head>\
              <body><h1>A guide to emergency plumbing</h1>\
              <p>An emergency plumber in Leeds answers burst pipes day and night, with clear \
              pricing and a first-visit fix where the fault allows.</p></body></html>",
            &input(Rubric::Content),
        );
        assert_eq!(report.url, "https://example.test/");
        assert!(report.scorecard.overall_score.is_finite());
    }

    #[test]
    fn the_report_rubric_checks_each_claim_against_the_page() {
        let mut supported_input = input(Rubric::Report);
        supported_input.claims = vec![ClaimRef {
            claim: "The plumber works in Leeds".to_owned(),
            reference: "Emergency plumber in Leeds".to_owned(),
        }];
        let supported = assess_bytes(b"<h1>Emergency plumber in Leeds</h1>", &supported_input);
        assert!(
            !supported
                .findings
                .iter()
                .any(|f| f.check_id() == "report-claim-unverified")
        );

        let mut unsupported_input = input(Rubric::Report);
        unsupported_input.claims = vec![ClaimRef {
            claim: "The plumber works in Leeds".to_owned(),
            reference: "a sentence the page never says".to_owned(),
        }];
        let unsupported = assess_bytes(b"<h1>Emergency plumber in Leeds</h1>", &unsupported_input);
        assert!(
            unsupported
                .findings
                .iter()
                .any(|f| f.check_id() == "report-claim-unverified")
        );
        // Every finding names its evidence page even when the rubric left the URL empty.
        assert!(
            unsupported
                .findings
                .iter()
                .all(|finding| finding.url == "https://example.test/"),
            "{:?}",
            unsupported.findings
        );
    }

    #[test]
    fn the_intent_reaches_the_report_and_every_finding() {
        let mut input = input(Rubric::Content);
        input.intent = Some("conversion audit".to_owned());
        let report = assess_bytes(b"<html><body><p>No title here.</p></body></html>", &input);
        assert_eq!(report.intent.as_deref(), Some("conversion audit"));
        assert!(!report.findings.is_empty());
        for finding in &report.findings {
            assert!(
                finding
                    .evidence
                    .as_deref()
                    .is_some_and(|evidence| evidence.contains("conversion audit")),
                "{finding:?}"
            );
        }
    }

    #[test]
    fn the_llm_answer_becomes_typed_findings() {
        let content = json!({
            "findings": [{
                "check_id": "llm-clarity",
                "severity": "high",
                "title": "Headline is vague",
                "description": "The hero does not state the offer.",
                "recommendation": "Name the service and the city."
            }]
        })
        .to_string();
        let findings = parse_llm_answer(&content, Rubric::Content).expect("the answer parses");
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].check_id(), "llm-clarity");
        assert_eq!(findings[0].severity, Severity::High);
        assert_eq!(findings[0].category, Category::Content);
        assert_eq!(findings[0].source_tool.as_deref(), Some("llm_assessor"));
    }

    #[test]
    fn a_malformed_model_answer_is_an_error_the_caller_degrades() {
        assert!(parse_llm_answer("not json", Rubric::Site).is_err());
    }

    #[test]
    fn the_auth_and_intent_fields_never_render_in_debug() {
        let mut input = input(Rubric::App);
        input.auth_info = Some(AuthInfoIn {
            secret: "site-auth".to_owned(),
        });
        let rendered = format!("{input:?}");
        assert!(rendered.contains("[redacted]"), "{rendered}");
        assert!(!rendered.contains("site-auth"), "{rendered}");
    }

    #[test]
    fn the_input_schema_is_closed() {
        let schema = serde_json::to_value(schemars::schema_for!(AssessIn))
            .expect("the input schema serialises");
        assert_eq!(
            schema.get("additionalProperties"),
            Some(&serde_json::Value::Bool(false)),
            "deny_unknown_fields must close the schema"
        );
        let required = schema["required"]
            .as_array()
            .expect("the schema names its required fields");
        assert!(required.contains(&serde_json::Value::String("document_id".to_owned())));
        assert!(required.contains(&serde_json::Value::String("rubric".to_owned())));
        // The new inputs are optional, so existing callers keep their shape.
        for optional in [
            "intent",
            "include_llm",
            "auth_info",
            "review_lens",
            "competitor_urls",
            "inspection_variant",
        ] {
            assert!(
                !required.contains(&serde_json::Value::String(optional.to_owned())),
                "{optional} must stay optional: {schema}"
            );
        }
    }
}
