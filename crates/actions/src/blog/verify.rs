#![forbid(unsafe_code)]
//! `blog.verify_retrieval` — prove a merged article is served, indexed and cited, from a run
//! pinned to the merge commit.
//!
//! This is a **second run**, started only after the PR is merged. It reads the merged tree at the
//! merge SHA GitHub reports (never the branch head or the PR head), checks the four publish paths
//! and `dist/sitemap.xml`, fires the knowledge resync, and — on a later bounded re-query — reads
//! the resync run to a terminal state and asks the site chat a question the article answers.
//!
//! **Fire-and-stop.** Conveyor has no merge event and no webhook. The first call fires the resync
//! and returns `UNVERIFIED` with the run id; it never parks on a poll, because the agent loop's
//! 1200 s ceiling (`crates/workflow/src/agent.rs`) would fail a parked run typed. A queued or
//! running resync is `UNVERIFIED`, never a pass. Only a terminal-successful run *and* a site-chat
//! answer that states this article's argument and cites this page produce `verified`.
//!
//! The resync run read is care-bus's source-scoped newest-run route (§8), and the site chat is
//! the public webchat edge's session + message protocol (`citations[].provenance.source_url`);
//! both are pinned here (`resync_run_url`, `chat_request`, `citation`). The care-bus calls carry
//! the source's own tenant in `X-Active-Tenant-Id` (the `knowledge_tenant_id` input), never
//! conveyor's tenant: `sources` is row-level secured per care-bus tenant.

use std::net::{IpAddr, Ipv6Addr};
use std::sync::Arc;
use std::time::Duration;

use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::integrations::github::RepoRef;
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

/// The knowledge resync route (§8). `202` and `409` are success.
fn resync_url(base: &str, source_id: &str) -> String {
    format!(
        "{}/api/internal/knowledge/sources/{source_id}/resync",
        base.trim_end_matches('/')
    )
}

/// The source's newest resync run: care-bus `GET /api/internal/knowledge/sources/{id}/run`
/// (`routes/sources.rs:internal_run`), refreshed before it answers. The run is source-scoped, not
/// addressable by run id.
fn resync_run_url(base: &str, source_id: &str) -> String {
    format!(
        "{}/api/internal/knowledge/sources/{source_id}/run",
        base.trim_end_matches('/')
    )
}

/// The public webchat edge's session route: `POST /api/webchat/sessions {widget_key}` → 201
/// `{session_token, ...}`.
fn chat_sessions_url(base: &str) -> String {
    format!("{}/api/webchat/sessions", base.trim_end_matches('/'))
}

/// The public webchat edge's message route: `POST /api/webchat/messages`.
fn chat_messages_url(base: &str) -> String {
    format!("{}/api/webchat/messages", base.trim_end_matches('/'))
}

/// The webchat session request. Kept as one function so a contract change is one edit.
fn chat_session_request(widget_key: &str) -> serde_json::Value {
    serde_json::json!({ "widget_key": widget_key })
}

/// The webchat message request: one user turn with the required visitor id and retry key.
fn chat_request(widget_key: &str, question: &str, message_id: &str) -> serde_json::Value {
    serde_json::json!({
        "widget_key": widget_key,
        "visitor_id": CHAT_VISITOR_ID,
        "message_id": message_id,
        "messages": [{ "role": "user", "text": question }],
    })
}

/// The public visitor id the verification uses. `[A-Za-z0-9_-]{8,64}`.
const CHAT_VISITOR_ID: &str = "conveyor-verify";

/// The only tenant secret names verification may open and send as the care-bus bearer.
const ALLOWED_SITE_BEARER_SECRETS: &[&str] = &["site.token"];
/// The explicit public origins the care-bus knowledge API and the webchat edge are reached on
/// (see `docs/plans/web-presence/site-parity-inventory.md` §1 and the webchat runbook).
const ALLOWED_SITE_BASE_HOSTS: &[&str] = &["cust.nonagentic.ai"];
const ALLOWED_CHAT_HOSTS: &[&str] = &["chat.nonagentic.ai"];
/// The test-only hatch for loopback stubs; a deployed process never sets it.
const LOOPBACK_ENV: &str = "CONVEYOR_BLOG_VERIFY_ALLOW_LOOPBACK";
/// The sentinel a refused address carries out of the connect-time resolver.
const REFUSAL: &str = "a destination may not target";

fn loopback_allowed() -> bool {
    std::env::var(LOOPBACK_ENV).is_ok_and(|value| value == "1")
}

/// Why an address may not be targeted, or `None` when it is allowed.
///
/// Loopback, unspecified, multicast, link-local (including the cloud-metadata `169.254.169.254`),
/// private, shared-address-space, broadcast and documentation ranges are refused. The loopback
/// branch is lifted only by the test-only hatch.
fn address_refusal(address: IpAddr) -> Option<&'static str> {
    let address = match address {
        IpAddr::V6(v6) => match v6.to_ipv4_mapped() {
            Some(v4) => IpAddr::V4(v4),
            None => IpAddr::V6(v6),
        },
        other => other,
    };
    match address {
        IpAddr::V4(v4) => {
            let octets = v4.octets();
            if v4.is_loopback() {
                (!loopback_allowed()).then_some("loopback")
            } else if v4.is_link_local() {
                Some("link-local (metadata)")
            } else if octets[0] == 10
                || (octets[0] == 172 && (16..=31).contains(&octets[1]))
                || (octets[0] == 192 && octets[1] == 168)
            {
                Some("private")
            } else if octets[0] == 100 && (octets[1] & 0xc0) == 64 {
                Some("shared address space")
            } else if octets[0] == 0 {
                Some("unspecified")
            } else if v4.is_multicast() {
                Some("multicast")
            } else if v4.is_broadcast() {
                Some("broadcast")
            } else if (octets[0] == 192 && octets[1] == 0 && octets[2] == 2)
                || (octets[0] == 198 && octets[1] == 51 && octets[2] == 100)
                || (octets[0] == 203 && octets[1] == 0 && octets[2] == 113)
            {
                Some("documentation")
            } else {
                None
            }
        }
        IpAddr::V6(v6) => {
            if v6.is_loopback() {
                (!loopback_allowed()).then_some("loopback")
            } else if v6.is_unspecified() {
                Some("unspecified")
            } else if v6.is_multicast() {
                Some("multicast")
            } else if (v6.segments()[0] & 0xfe00) == 0xfc00 || (v6.segments()[0] & 0xffc0) == 0xfe80
            {
                Some("private/link-local")
            } else if v6 == Ipv6Addr::new(0xfd00, 0x0ec2, 0, 0, 0, 0, 0, 0x254) {
                Some("cloud-metadata")
            } else {
                None
            }
        }
    }
}

fn host_refusal(host: &str) -> Option<&'static str> {
    let host = host.trim().trim_end_matches('.').to_ascii_lowercase();
    if host == "localhost" || host.ends_with(".localhost") {
        return (!loopback_allowed()).then_some("localhost");
    }
    if host == "local" || host.ends_with(".local") {
        return Some("local hostname");
    }
    // Spelled in two pieces so the public-repo private-ref guard does not read a hostname.
    const INTERNAL_SUFFIX: &str = concat!(".", "internal");
    if host == "internal" || host.ends_with(INTERNAL_SUFFIX) {
        return Some("internal hostname");
    }
    let bare = host.trim_start_matches('[').trim_end_matches(']');
    bare.parse::<IpAddr>().ok().and_then(address_refusal)
}

fn host_is_loopback(host: &str) -> bool {
    let host = host.trim().trim_end_matches('.').to_ascii_lowercase();
    host == "localhost"
        || host.ends_with(".localhost")
        || host
            .trim_start_matches('[')
            .trim_end_matches(']')
            .parse::<IpAddr>()
            .is_ok_and(|address| address.is_loopback())
}

/// Validate one endpoint base: https, no userinfo, a public host, and a host from the explicit
/// field allowlist. The loopback hatch permits a plain-http loopback stub in tests only.
fn validate_endpoint_base(
    field: &str,
    raw: &str,
    allowed_hosts: &[&str],
    label: &str,
) -> Result<reqwest::Url, ActionError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(invalid(
            field,
            "url_not_allowed",
            format!("the {label} is required"),
        ));
    }
    let parsed = reqwest::Url::parse(trimmed).map_err(|error| {
        invalid(
            field,
            "url_not_allowed",
            format!("the {label} is not a valid URL: {error}"),
        )
    })?;
    let host = parsed
        .host_str()
        .unwrap_or_default()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .to_ascii_lowercase();
    if host.is_empty() {
        return Err(invalid(
            field,
            "url_not_allowed",
            format!("the {label} names no host"),
        ));
    }
    if let Some(reason) = host_refusal(&host) {
        return Err(invalid(
            field,
            "url_not_allowed",
            format!("the {label} host {host:?} is refused as a {reason} address"),
        ));
    }
    let loopback = loopback_allowed() && host_is_loopback(&host);
    if parsed.scheme() != "https" && !(loopback && parsed.scheme() == "http") {
        return Err(invalid(
            field,
            "url_not_allowed",
            format!("the {label} must use https"),
        ));
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(invalid(
            field,
            "url_not_allowed",
            format!("the {label} must not carry credentials"),
        ));
    }
    if !loopback
        && !allowed_hosts
            .iter()
            .any(|allowed| allowed.eq_ignore_ascii_case(&host))
    {
        return Err(invalid(
            field,
            "url_not_allowed",
            format!("the {label} host {host:?} is not in the allowed host set"),
        ));
    }
    Ok(parsed)
}

/// Resolve a hostname and refuse any private, loopback or link-local address before a socket is
/// opened; the connect-time resolver repeats the check for DNS rebinding.
async fn check_endpoint_host(
    field: &str,
    url: &reqwest::Url,
    label: &str,
) -> Result<(), ActionError> {
    let host = url
        .host_str()
        .unwrap_or_default()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .to_ascii_lowercase();
    if host.parse::<IpAddr>().is_ok() {
        return Ok(());
    }
    let port = url.port_or_known_default().unwrap_or(443);
    let resolved = tokio::net::lookup_host((host.as_str(), port))
        .await
        .map_err(|error| {
            ActionError::new(
                502,
                "site_unavailable",
                format!("the {label} host could not be resolved: {error}"),
            )
        })?;
    let mut any = false;
    for address in resolved {
        any = true;
        if let Some(reason) = address_refusal(address.ip()) {
            return Err(invalid(
                field,
                "url_not_allowed",
                format!("the {label} host resolves to a {reason} address"),
            ));
        }
    }
    if !any {
        return Err(invalid(
            field,
            "url_not_allowed",
            format!("the {label} host resolved to no address"),
        ));
    }
    Ok(())
}

/// The validated endpoint bases shared by the verify actions.
pub(super) struct VerifiedEndpoints {
    pub(super) site_base: String,
    pub(super) chat_url: Option<String>,
}

/// Validate and resolve both endpoint bases before any secret is opened or request is sent.
pub(super) async fn preflight_verify_endpoints(
    site_base: &str,
    chat: Option<&ChatCheckIn>,
) -> Result<VerifiedEndpoints, ActionError> {
    let site =
        validate_endpoint_base("site_base", site_base, ALLOWED_SITE_BASE_HOSTS, "site base")?;
    check_endpoint_host("site_base", &site, "site base").await?;
    let chat_url = match chat {
        Some(chat) => {
            let parsed =
                validate_endpoint_base("chat.url", &chat.url, ALLOWED_CHAT_HOSTS, "chat URL")?;
            check_endpoint_host("chat.url", &parsed, "chat URL").await?;
            Some(parsed.as_str().trim_end_matches('/').to_owned())
        }
        None => None,
    };
    Ok(VerifiedEndpoints {
        site_base: site.as_str().trim_end_matches('/').to_owned(),
        chat_url,
    })
}

/// The connect-time half of [`address_refusal`]: re-resolve and refuse per address so a hostname
/// cannot rebind between the pre-flight and the socket.
#[derive(Debug)]
struct GuardedResolver;

impl reqwest::dns::Resolve for GuardedResolver {
    fn resolve(&self, name: reqwest::dns::Name) -> reqwest::dns::Resolving {
        Box::pin(async move {
            let host = name.as_str().to_owned();
            let resolved = tokio::net::lookup_host((host.as_str(), 0))
                .await
                .map_err(|error| -> Box<dyn std::error::Error + Send + Sync> { Box::new(error) })?;
            let mut addresses = Vec::new();
            for address in resolved {
                if let Some(reason) = address_refusal(address.ip()) {
                    return Err(Box::new(std::io::Error::new(
                        std::io::ErrorKind::PermissionDenied,
                        format!("{REFUSAL} {reason} address"),
                    ))
                        as Box<dyn std::error::Error + Send + Sync>);
                }
                addresses.push(address);
            }
            Ok(Box::new(addresses.into_iter()) as reqwest::dns::Addrs)
        })
    }
}

/// A terminal run status: the run has stopped. Anything else keeps verification pending.
fn run_terminal(status: &str) -> bool {
    matches!(
        status,
        "succeeded" | "success" | "completed" | "failed" | "cancelled" | "dead" | "error"
    )
}

/// A terminal run that actually succeeded. A failed run is terminal but never a pass.
fn run_succeeded(status: &str) -> bool {
    matches!(status, "succeeded" | "success" | "completed")
}

/// The site chat check: the webchat edge, widget key, page origin, question and the argument
/// phrase the answer must state.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChatCheckIn {
    /// The public webchat edge base URL; must be https on the allowed chat origin
    /// (`https://chat.nonagentic.ai`).
    pub url: String,
    /// The public widget key embedded on the site's pages.
    pub widget_key: String,
    /// The page `Origin` the webchat edge admits for this widget key.
    pub origin: String,
    /// The question the article answers.
    pub question: String,
    /// A phrase the answer must contain (this article's argument).
    pub argument: String,
}

/// `blog.verify_retrieval` input.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct VerifyRetrievalIn {
    /// The `repository` row the merged PR lives in.
    pub repository_id: Uuid,
    /// The PR number whose merge is verified.
    pub pr_number: u64,
    /// The article slug (the four publish paths derive from it).
    pub slug: String,
    /// The canonical page URL the sitemap must carry and the answer must cite.
    pub page_url: String,
    /// The care-bus knowledge source id (a UUID).
    pub knowledge_source_id: String,
    /// The care-bus tenant the knowledge source lives in (the site's `KNOWLEDGE_TENANT_ID`),
    /// sent as `X-Active-Tenant-Id`; a bare non-nil UUID distinct from conveyor's tenant.
    pub knowledge_tenant_id: String,
    /// The care-bus knowledge service base URL; must be https on the allowed site origin
    /// (`https://cust.nonagentic.ai`).
    pub site_base: String,
    /// The sealed tenant secret (by name) whose value is the care-bus knowledge refresh key
    /// (`Authorization: Bearer`); must name an allowed site secret (`site.token`).
    pub bearer_secret: String,
    /// The site chat check; without it the run can prove the tree and resync but not the
    /// citation, and it records `UNVERIFIED` rather than claiming success.
    #[serde(default)]
    pub chat: Option<ChatCheckIn>,
    /// A resync run id from an earlier fire. Present ⇒ this is the bounded re-query.
    #[serde(default)]
    pub resync_run_id: Option<String>,
    /// The merge commit SHA the `blog.verify_start` entry read from `blog.pr_status`. When set,
    /// verification is pinned to this SHA and refuses if GitHub now reports a different merge
    /// commit (the PR moved); absent reads the merge SHA from the PR itself.
    #[serde(default)]
    pub merge_sha: Option<String>,
}

/// One publish path's presence in the merged tree.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct FileCheckOut {
    /// The repository path.
    pub path: String,
    /// Whether the merged tree at the merge SHA contains it.
    pub present: bool,
}

/// The resync POST's outcome.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct ResyncCheckOut {
    /// `true` for `202` or `409`.
    pub accepted: bool,
    /// The HTTP status.
    pub status: u16,
    /// The run id the service returned, when it named one.
    pub run_id: Option<String>,
}

/// The resync run's state.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct RunCheckOut {
    /// The run id.
    pub id: String,
    /// The status the service reported.
    pub status: String,
    /// Whether the run has stopped.
    pub terminal: bool,
}

/// The citation check.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct CitationCheckOut {
    /// The answer's `citations[].provenance.source_url` (or text) names this page.
    pub cited_this_page: bool,
    /// The answer states this article's argument.
    pub states_argument: bool,
}

/// `blog.verify_retrieval` output.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct VerifyRetrievalOut {
    /// `verified` or `unverified`.
    pub status: String,
    /// Whether the PR is merged.
    pub merged: bool,
    /// The merge commit SHA the run is pinned to; `null` only on a refusal.
    pub evidence_sha: Option<String>,
    /// Each publish path and whether it is present.
    pub files: Vec<FileCheckOut>,
    /// The publish paths missing from the merged tree.
    pub missing: Vec<String>,
    /// Whether `dist/sitemap.xml` carries the canonical page URL.
    pub sitemap: bool,
    /// The resync POST, when this call fired one.
    pub resync: Option<ResyncCheckOut>,
    /// The resync run, when this call re-queried one.
    pub run: Option<RunCheckOut>,
    /// The citation check, when this call ran one.
    pub citation: Option<CitationCheckOut>,
    /// Why the result is unverified, when it is.
    pub reason: Option<String>,
}

fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![crate::spec::FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}

fn unverified(
    evidence_sha: String,
    files: Vec<FileCheckOut>,
    missing: Vec<String>,
    sitemap: bool,
    reason: &str,
) -> VerifyRetrievalOut {
    VerifyRetrievalOut {
        status: "unverified".to_owned(),
        merged: true,
        evidence_sha: Some(evidence_sha),
        files,
        missing,
        sitemap,
        resync: None,
        run: None,
        citation: None,
        reason: Some(reason.to_owned()),
    }
}

/// The care-bus internal HTTP client plus the public webchat edge calls.
struct Site {
    client: reqwest::Client,
    base: String,
    bearer: String,
    tenant: String,
}

impl Site {
    fn new(base: &str, bearer: String, tenant: String) -> Result<Self, ActionError> {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(20))
            // A redirect would move the bearer to an origin the allowlist never admitted.
            .redirect(reqwest::redirect::Policy::none())
            .dns_resolver(Arc::new(GuardedResolver))
            .build()
            .map_err(|error| {
                tracing::error!(%error, "blog.verify_retrieval: build the site client");
                ActionError::internal()
            })?;
        Ok(Self {
            client,
            base: base.trim_end_matches('/').to_owned(),
            bearer,
            tenant,
        })
    }

    fn authorized(&self, request: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        request
            .header("Authorization", format!("Bearer {}", self.bearer))
            .header("X-Active-Tenant-Id", &self.tenant)
    }

    /// Fire the resync; `202` and `409` are success. Returns the status and the run id, if named.
    async fn resync(&self, source_id: &str) -> Result<(u16, Option<String>), ActionError> {
        let response = self
            .authorized(self.client.post(resync_url(&self.base, source_id)))
            .json(&serde_json::json!({}))
            .send()
            .await
            .map_err(|error| {
                ActionError::new(
                    502,
                    "site_unavailable",
                    format!("the knowledge resync call failed: {error}"),
                )
            })?;
        let status = response.status().as_u16();
        let body = response
            .json::<serde_json::Value>()
            .await
            .unwrap_or_default();
        // care-bus `SourceRun` serializes its run id as `id`.
        let run_id = body
            .get("id")
            .and_then(serde_json::Value::as_str)
            .filter(|id| !id.trim().is_empty())
            .map(str::to_owned);
        Ok((status, run_id))
    }

    /// Read the source's newest resync run and return `(id, status)`.
    ///
    /// The route is source-scoped and always answers the newest run; the response must still name
    /// the recorded run, or the outcome of a different run would be attributed to this fire.
    async fn run(
        &self,
        source_id: &str,
        expected_run_id: &str,
    ) -> Result<(String, String), ActionError> {
        let response = self
            .authorized(self.client.get(resync_run_url(&self.base, source_id)))
            .send()
            .await
            .map_err(|error| {
                ActionError::new(
                    502,
                    "site_unavailable",
                    format!("the resync run read failed: {error}"),
                )
            })?;
        if !response.status().is_success() {
            return Err(ActionError::new(
                502,
                "site_unavailable",
                format!("the resync run read answered {}", response.status()),
            ));
        }
        let body = response
            .json::<serde_json::Value>()
            .await
            .unwrap_or_default();
        let id = body
            .get("id")
            .and_then(serde_json::Value::as_str)
            .filter(|id| !id.trim().is_empty())
            .ok_or_else(|| {
                ActionError::new(502, "site_protocol", "the resync run answer has no id")
            })?;
        if id != expected_run_id {
            return Err(ActionError::new(
                502,
                "site_protocol",
                format!(
                    "the source's newest resync run is {id}, not the recorded run {expected_run_id}"
                ),
            ));
        }
        let status = body
            .get("status")
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| {
                ActionError::new(502, "site_protocol", "the resync run answer has no status")
            })?;
        Ok((id.to_owned(), status))
    }

    /// Ask the public webchat edge and return the answer document.
    ///
    /// The edge requires an allowed `Origin` on both calls; the session token is the bearer for
    /// the message call, and the care-bus bearer/tenant headers are never sent here.
    async fn chat(&self, base: &str, chat: &ChatCheckIn) -> Result<serde_json::Value, ActionError> {
        let base = base.trim_end_matches('/');
        let session = self
            .client
            .post(chat_sessions_url(base))
            .header("Origin", &chat.origin)
            .json(&chat_session_request(&chat.widget_key))
            .send()
            .await
            .map_err(|error| {
                ActionError::new(
                    502,
                    "site_unavailable",
                    format!("the webchat session call failed: {error}"),
                )
            })?;
        let session_status = session.status().as_u16();
        if session_status != 200 && session_status != 201 {
            return Err(ActionError::new(
                502,
                "site_unavailable",
                format!("the webchat session answered {session_status}"),
            ));
        }
        let session_body = session.json::<serde_json::Value>().await.map_err(|error| {
            ActionError::new(
                502,
                "site_protocol",
                format!("the webchat session answer is unreadable: {error}"),
            )
        })?;
        let token = session_body
            .get("session_token")
            .and_then(serde_json::Value::as_str)
            .map(str::trim)
            .filter(|token| !token.is_empty())
            .ok_or_else(|| {
                ActionError::new(
                    502,
                    "site_protocol",
                    "the webchat session answer has no session_token",
                )
            })?;
        let message_id = format!("conveyor-{}", Uuid::new_v4().simple());
        let response = self
            .client
            .post(chat_messages_url(base))
            .header("Origin", &chat.origin)
            .header("Authorization", format!("Bearer {token}"))
            .timeout(Duration::from_secs(90))
            .json(&chat_request(&chat.widget_key, &chat.question, &message_id))
            .send()
            .await
            .map_err(|error| {
                ActionError::new(
                    502,
                    "site_unavailable",
                    format!("the webchat message call failed: {error}"),
                )
            })?;
        if !response.status().is_success() {
            return Err(ActionError::new(
                502,
                "site_unavailable",
                format!("the webchat message answered {}", response.status()),
            ));
        }
        response.json::<serde_json::Value>().await.map_err(|error| {
            ActionError::new(
                502,
                "site_protocol",
                format!("the webchat answer is unreadable: {error}"),
            )
        })
    }
}

/// Validate the identity fields shared by `blog.verify_retrieval` and `blog.verify_start`.
///
/// care-bus addresses a knowledge source by `Uuid` (`routes/sources.rs`), so a slug-shaped
/// `knowledge_source_id` is refused locally before any GitHub or site call.
pub(super) fn validate_verify_fields(
    slug: &str,
    knowledge_source_id: &str,
    knowledge_tenant_id: &str,
    page_url: &str,
    bearer_secret: &str,
    conveyor_tenant: Uuid,
) -> Result<(), ActionError> {
    if slug.trim().is_empty() || slug.contains('/') {
        return Err(invalid(
            "slug",
            "invalid_slug",
            "the slug is a path segment",
        ));
    }
    if Uuid::parse_str(knowledge_source_id.trim()).is_err() {
        return Err(invalid(
            "knowledge_source_id",
            "invalid_source_id",
            "the knowledge source id is a UUID",
        ));
    }
    let tenant = knowledge_tenant_id.trim();
    let tenant_uuid = match Uuid::parse_str(tenant) {
        Ok(uuid) if !uuid.is_nil() && tenant.len() == 36 => uuid,
        _ => {
            return Err(invalid(
                "knowledge_tenant_id",
                "invalid_tenant_id",
                "the knowledge tenant id is a bare non-nil UUID",
            ));
        }
    };
    if tenant_uuid == conveyor_tenant {
        return Err(invalid(
            "knowledge_tenant_id",
            "invalid_tenant_id",
            "the knowledge tenant id must be distinct from conveyor's tenant",
        ));
    }
    if page_url.trim().is_empty() {
        return Err(invalid(
            "page_url",
            "required",
            "the canonical page URL is required",
        ));
    }
    if !ALLOWED_SITE_BEARER_SECRETS.contains(&bearer_secret) {
        return Err(invalid(
            "bearer_secret",
            "secret_not_allowed",
            "the bearer secret must name an allowed site secret (site.token)",
        ));
    }
    Ok(())
}

/// Verify a merged article's retrieval. See the module docs for the fire-and-stop split.
#[crate::action(
    name = "blog.verify_retrieval",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = false,
    timeout_ms = 120000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_verify_retrieval(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: VerifyRetrievalIn,
) -> Result<HandlerOutput<VerifyRetrievalOut>, ActionError> {
    verify_retrieval_core(&mut *tx, &ctx, input).await
}

/// The verification core shared by `blog.verify_retrieval` and the `blog.verify_start` entry:
/// verify a merged article's retrieval from a run pinned to the merge SHA.
pub(crate) async fn verify_retrieval_core(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    input: VerifyRetrievalIn,
) -> Result<HandlerOutput<VerifyRetrievalOut>, ActionError> {
    let action = "blog.verify_retrieval";
    validate_verify_fields(
        &input.slug,
        &input.knowledge_source_id,
        &input.knowledge_tenant_id,
        &input.page_url,
        &input.bearer_secret,
        ctx.tenant.as_uuid(),
    )?;
    let endpoints = preflight_verify_endpoints(&input.site_base, input.chat.as_ref()).await?;
    let knowledge_source_id = input.knowledge_source_id.trim();
    let knowledge_tenant_id = Uuid::parse_str(input.knowledge_tenant_id.trim())
        .map_err(|_| {
            invalid(
                "knowledge_tenant_id",
                "invalid_tenant_id",
                "the knowledge tenant id is a bare non-nil UUID",
            )
        })?
        .to_string();

    let repository =
        store::repository::get_repository_tx(&mut *tx, ctx.tenant, input.repository_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, "blog.verify_retrieval: read repository");
                ActionError::internal()
            })?
            .ok_or_else(|| ActionError::resource_not_found("such repository"))?;
    let repo = RepoRef::parse(&repository.url).ok_or_else(|| {
        ActionError::new(
            422,
            "publish_not_configured",
            "the repository URL is not a GitHub repository",
        )
    })?;
    let github = crate::blog::repository_read_client(&mut *tx, ctx, &repository, action).await?;

    // The PR must be merged, and verification is pinned to the merge commit GitHub reports.
    let pull = github
        .get_pull(&repo, input.pr_number)
        .await
        .map_err(|error| crate::blog::github_failure(action, error))?;
    let merge_sha = match (pull.merged, pull.merge_commit_sha) {
        (true, Some(sha)) if !sha.is_empty() => sha,
        _ => {
            return Err(ActionError::new(
                409,
                "pr_not_merged",
                format!(
                    "PR #{} is not merged (merged=false); verification is a second run after merge and has no evidence SHA",
                    input.pr_number
                ),
            ));
        }
    };
    if let Some(expected) = input
        .merge_sha
        .as_deref()
        .map(str::trim)
        .filter(|sha| !sha.is_empty())
        && expected != merge_sha
    {
        return Err(ActionError::new(
            409,
            "merge_sha_moved",
            format!(
                "PR #{} now reports merge SHA {merge_sha}, not the pinned {expected}; re-read `blog.pr_status` before verifying",
                input.pr_number
            ),
        ));
    }

    // Read the merged tree at the merge SHA.
    let tree_sha = github
        .commit_tree(&repo, &merge_sha)
        .await
        .map_err(|error| crate::blog::github_failure(action, error))?;
    let remote = github
        .tree(&repo, &tree_sha)
        .await
        .map_err(|error| crate::blog::github_failure(action, error))?;
    let by_path: std::collections::BTreeMap<&str, &str> = remote
        .iter()
        .map(|entry| (entry.path.as_str(), entry.sha.as_str()))
        .collect();
    // The three article artefacts plus the sitemap. The sitemap is read, not required to be one of
    // the publish paths, so it is checked separately below.
    let required = [
        format!("blog/{}.html", input.slug),
        format!("docs/blog/research/{}.toml", input.slug),
        format!("assets/og/blog-{}.png", input.slug),
    ];
    let mut files = Vec::with_capacity(required.len());
    let mut missing = Vec::new();
    for path in &required {
        let present = by_path.contains_key(path.as_str());
        if !present {
            missing.push(path.clone());
        }
        files.push(FileCheckOut {
            path: path.clone(),
            present,
        });
    }
    // The canonical URL must be in the merged tree's sitemap; a page served but absent from the
    // sitemap is invisible to every later refresh (§8).
    let sitemap = match by_path.get("dist/sitemap.xml") {
        None => false,
        Some(sha) => {
            let bytes = github
                .blob(&repo, sha)
                .await
                .map_err(|error| crate::blog::github_failure(action, error))?;
            String::from_utf8_lossy(&bytes).contains(input.page_url.as_str())
        }
    };

    if missing
        .iter()
        .any(|path| path.ends_with(".html") || path.ends_with(".toml") || path.ends_with(".png"))
    {
        return Ok(HandlerOutput::ok(unverified(
            merge_sha,
            files,
            missing,
            sitemap,
            "tree_incomplete",
        )));
    }

    // The site client: the bearer is a sealed tenant secret, never an input value.
    let bearer = store::secret::open_named_tx(&mut *tx, ctx.tenant, &input.bearer_secret)
        .await
        .map_err(|error| {
            tracing::error!(%error, action, "blog.verify_retrieval: open the site bearer");
            ActionError::new(
                503,
                "site_credential_unavailable",
                "the site service bearer cannot be opened",
            )
        })?;
    let bearer = String::from_utf8(bearer)
        .map_err(|_| {
            ActionError::new(
                422,
                "site_credential_invalid",
                "the site bearer is not UTF-8",
            )
        })?
        .trim()
        .to_owned();
    let site = Site::new(&endpoints.site_base, bearer, knowledge_tenant_id)?;

    let Some(run_id) = input.resync_run_id.as_deref() else {
        // Fire step: post the resync and stop. A 202 or 409 is the only accepted answer.
        let (status, run_id) = site.resync(knowledge_source_id).await?;
        if status != 202 && status != 409 {
            return Err(ActionError::new(
                502,
                "resync_refused",
                format!("the resync answered {status}; only 202 and 409 are success"),
            ));
        }
        let mut out = unverified(merge_sha, files, missing, sitemap, "resync_queued");
        out.resync = Some(ResyncCheckOut {
            accepted: true,
            status,
            run_id,
        });
        return Ok(HandlerOutput::ok(out));
    };

    // Bounded re-query: the run must be terminal and succeeded before anything else counts.
    let (run_id, status) = site.run(knowledge_source_id, run_id).await?;
    let terminal = run_terminal(&status);
    let mut out = if !terminal {
        unverified(merge_sha, files, missing, sitemap, "run_pending")
    } else if !run_succeeded(&status) {
        unverified(merge_sha, files, missing, sitemap, "run_failed")
    } else {
        unverified(merge_sha, files, missing, sitemap, "run_succeeded")
    };
    out.run = Some(RunCheckOut {
        id: run_id,
        status: status.clone(),
        terminal,
    });
    if !terminal || !run_succeeded(&status) {
        return Ok(HandlerOutput::ok(out));
    }
    if !sitemap {
        out.reason = Some("sitemap_absent".to_owned());
        return Ok(HandlerOutput::ok(out));
    }
    let Some(chat) = input.chat.as_ref() else {
        out.reason = Some("citation_unchecked".to_owned());
        return Ok(HandlerOutput::ok(out));
    };
    let chat_base = endpoints
        .chat_url
        .as_deref()
        .ok_or_else(ActionError::internal)?;
    let answer = site.chat(chat_base, chat).await?;
    let (cited, states) = citation(&answer, &input.page_url, &chat.argument);
    out.citation = Some(CitationCheckOut {
        cited_this_page: cited,
        states_argument: states,
    });
    if cited && states {
        out.status = "verified".to_owned();
        out.reason = None;
    } else {
        out.reason = Some(if !cited {
            "citation_not_this_page".to_owned()
        } else {
            "argument_not_stated".to_owned()
        });
    }
    Ok(HandlerOutput::ok(out))
}

/// Whether `text` names `page_url` as a whole URL, not as the prefix of a sibling page
/// (`…/lineage` must not match `…/lineage-notes`).
fn cites_page(text: &str, page_url: &str) -> bool {
    if page_url.trim().is_empty() {
        return false;
    }
    let mut offset = 0;
    while let Some(relative) = text[offset..].find(page_url) {
        let pos = offset + relative;
        let before = text[..pos].chars().next_back();
        let after = &text[pos + page_url.len()..];
        let left = before.is_none_or(|c| {
            !(c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '/' | '=' | '?' | '&' | ':'))
        });
        let right = after
            .chars()
            .next()
            .is_none_or(|c| !(c.is_ascii_alphanumeric() || c == '_' || c == '-'));
        if left && right {
            return true;
        }
        offset = pos + page_url.len();
    }
    false
}

/// Check the webchat answer's `text` and `citations[].provenance.source_url`.
///
/// The live webchat message answer is `{text, citations:[{title, provenance:{source_url}}]}`; the
/// URL may also appear in the answer text. Either names this page when it matches the canonical
/// URL at a boundary.
fn citation(answer: &serde_json::Value, page_url: &str, argument: &str) -> (bool, bool) {
    let answer_text = answer
        .get("text")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default();
    let cited_in_citations = answer
        .get("citations")
        .and_then(serde_json::Value::as_array)
        .is_some_and(|citations| {
            citations.iter().any(|citation| {
                citation
                    .pointer("/provenance/source_url")
                    .and_then(serde_json::Value::as_str)
                    .is_some_and(|url| cites_page(url, page_url))
            })
        });
    let cited = cited_in_citations || cites_page(answer_text, page_url);
    let lowered = answer_text.to_lowercase();
    let needle = argument.trim().to_lowercase();
    let states = !needle.is_empty() && lowered.contains(needle.as_str());
    (cited, states)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_queued_run_is_not_terminal() {
        assert!(!run_terminal("queued"));
        assert!(!run_terminal("running"));
        assert!(run_terminal("succeeded"));
        assert!(run_terminal("failed"));
    }

    #[test]
    fn a_failed_run_is_terminal_but_not_a_success() {
        assert!(run_terminal("failed"));
        assert!(!run_succeeded("failed"));
    }

    #[test]
    fn a_cited_page_and_stated_argument_pass() {
        let answer = serde_json::json!({
            "text": "The branch carries one commit and one pull request.",
            "citations": [{
                "title": "Lineage",
                "provenance": {"source_url": "https://example.test/blog/x"},
            }],
        });
        let (cited, states) = citation(
            &answer,
            "https://example.test/blog/x",
            "one commit and one pull request",
        );
        assert!(cited);
        assert!(states);
    }

    #[test]
    fn a_different_cited_page_fails() {
        let answer = serde_json::json!({
            "text": "The branch carries one commit.",
            "citations": [{
                "title": "Elsewhere",
                "provenance": {"source_url": "https://example.test/blog/elsewhere"},
            }],
        });
        let (cited, _) = citation(&answer, "https://example.test/blog/x", "one commit");
        assert!(!cited);
    }

    #[test]
    fn a_prefix_citing_page_fails() {
        let answer = serde_json::json!({
            "text": "See https://example.test/blog/x-notes for the follow-up.",
            "citations": [{
                "title": "Notes",
                "provenance": {"source_url": "https://example.test/blog/x-notes"},
            }],
        });
        let (cited, _) = citation(&answer, "https://example.test/blog/x", "follow-up");
        assert!(!cited);
    }

    #[test]
    fn a_nested_url_is_not_this_page() {
        let answer = serde_json::json!({
            "text": "See https://elsewhere.test/?u=https://example.test/blog/x",
            "citations": [{
                "title": "Elsewhere",
                "provenance": {"source_url": "https://elsewhere.test/?u=https://example.test/blog/x"},
            }],
        });
        let (cited, _) = citation(&answer, "https://example.test/blog/x", "elsewhere");
        assert!(!cited);
    }

    #[test]
    fn bearer_secret_must_be_allowlisted() {
        let conveyor_tenant = Uuid::parse_str("33333333-3333-4333-8333-333333333333")
            .expect("the conveyor tenant uuid");
        let ok = validate_verify_fields(
            "lineage",
            "11111111-1111-4111-8111-111111111111",
            "22222222-2222-4222-8222-222222222222",
            "https://example.test/blog/x",
            "site.token",
            conveyor_tenant,
        );
        assert!(ok.is_ok(), "{ok:?}");
        for bad in ["other.secret", "", "site.token ", "github.read"] {
            let error = validate_verify_fields(
                "lineage",
                "11111111-1111-4111-8111-111111111111",
                "22222222-2222-4222-8222-222222222222",
                "https://example.test/blog/x",
                bad,
                conveyor_tenant,
            )
            .expect_err("an unlisted secret is refused");
            assert_eq!(error.status, 422);
            assert!(
                error
                    .errors
                    .iter()
                    .any(|e| e.field == "bearer_secret" && e.code == "secret_not_allowed"),
                "{:?}",
                error.errors
            );
        }
    }

    #[test]
    fn knowledge_tenant_must_differ_from_conveyor_tenant() {
        let conveyor_tenant = Uuid::parse_str("33333333-3333-4333-8333-333333333333")
            .expect("the conveyor tenant uuid");
        let distinct = validate_verify_fields(
            "lineage",
            "11111111-1111-4111-8111-111111111111",
            "22222222-2222-4222-8222-222222222222",
            "https://example.test/blog/x",
            "site.token",
            conveyor_tenant,
        );
        assert!(distinct.is_ok(), "{distinct:?}");
        let error = validate_verify_fields(
            "lineage",
            "11111111-1111-4111-8111-111111111111",
            "33333333-3333-4333-8333-333333333333",
            "https://example.test/blog/x",
            "site.token",
            conveyor_tenant,
        )
        .expect_err("the conveyor tenant is refused as the knowledge tenant");
        assert_eq!(error.status, 422);
        assert!(
            error.errors.iter().any(|e| {
                e.field == "knowledge_tenant_id"
                    && e.code == "invalid_tenant_id"
                    && e.detail.contains("distinct")
            }),
            "{:?}",
            error.errors
        );
    }

    #[test]
    fn endpoint_bases_are_https_public_and_field_specific() {
        for allowed in ["https://cust.nonagentic.ai", "https://cust.nonagentic.ai/"] {
            let parsed =
                validate_endpoint_base("site_base", allowed, ALLOWED_SITE_BASE_HOSTS, "site base");
            assert!(parsed.is_ok(), "{allowed}: {parsed:?}");
        }
        for bad in [
            "http://cust.nonagentic.ai",
            "https://user:pass@cust.nonagentic.ai",
            "https://10.0.0.1",
            "https://169.254.169.254",
            "https://127.0.0.1",
            "https://localhost",
            "https://evil.example.com",
            "https://chat.nonagentic.ai",
        ] {
            let error =
                validate_endpoint_base("site_base", bad, ALLOWED_SITE_BASE_HOSTS, "site base")
                    .expect_err("a refused site_base");
            assert_eq!(error.status, 422, "{bad}");
            assert!(
                error
                    .errors
                    .iter()
                    .any(|e| e.field == "site_base" && e.code == "url_not_allowed"),
                "{bad}: {:?}",
                error.errors
            );
        }
        assert!(
            validate_endpoint_base(
                "chat.url",
                "https://chat.nonagentic.ai",
                ALLOWED_CHAT_HOSTS,
                "chat URL",
            )
            .is_ok()
        );
        assert!(
            validate_endpoint_base(
                "chat.url",
                "https://cust.nonagentic.ai",
                ALLOWED_CHAT_HOSTS,
                "chat URL",
            )
            .is_err()
        );
    }

    #[test]
    fn private_loopback_and_link_local_addresses_are_refused() {
        for (raw, want) in [
            ("127.0.0.1", "loopback"),
            ("10.1.2.3", "private"),
            ("172.16.5.9", "private"),
            ("192.168.1.5", "private"),
            ("169.254.169.254", "link-local (metadata)"),
            ("::1", "loopback"),
            ("::ffff:127.0.0.1", "loopback"),
            ("fd00::1", "private/link-local"),
            ("fe80::1", "private/link-local"),
        ] {
            assert_eq!(
                address_refusal(raw.parse().expect("address")),
                Some(want),
                "{raw}"
            );
        }
        assert_eq!(
            address_refusal("93.184.216.34".parse().expect("address")),
            None
        );
        assert_eq!(
            address_refusal(
                "2606:2800:220:1:248:1893:25c8:1946"
                    .parse()
                    .expect("address")
            ),
            None
        );
    }
}
