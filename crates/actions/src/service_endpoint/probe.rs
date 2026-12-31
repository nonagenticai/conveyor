#![forbid(unsafe_code)]
//! `service_endpoint.test` — prove a tenant's registered connection live (conveyor#3209 P1).
//!
//! One bounded `GET` to the format's probe path, with the format's token header when a token
//! exists, reporting a typed state and writing nothing. The destination policy in
//! `destination.rs` is applied before any socket is opened; every resolved address is checked
//! and the request is pinned to the checked addresses (resolve once, pin connect). Redirects are
//! never followed. The result never contains the token.
//!
//! This module is also the single guarded transport for the model gateway: `guarded_client`
//! builds the pinned, no-redirect, no-proxy client and `execute_prepared` sends one prepared
//! adapter request and reads its JSON answer. The engine path in `invoke.rs` keeps its own
//! idempotency, breaker, audit and ledger machinery and uses `guarded_client` for the call.

use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use std::time::{Duration, Instant};

use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;
use utoipa::ToSchema;

use crate::invoke::{ActionError, HandlerCtx};
use crate::service_endpoint::destination::{self, Host, Refusal};
use crate::service_endpoint::gateway::{
    AuthHeader, GatewayError, ModelAttribution, PreparedRequest, join_endpoint,
};
use crate::service_endpoint::registry;
#[cfg(test)]
use crate::service_endpoint::service as service_catalogue;
use crate::service_endpoint::service::Service;
use crate::service_endpoint::{
    ServiceTestIn, credential_name, registrable, validate_api_format, validate_provider,
    validate_settings,
};

/// The longest the destination is given to answer.
const PROBE_TIMEOUT: Duration = Duration::from_secs(3);

/// The longest a DNS lookup is given when the caller sets no overall timeout.
const DNS_LOOKUP_TIMEOUT: Duration = Duration::from_secs(5);

const REACHABLE: &str = "reachable";
const UNAUTHORIZED: &str = "unauthorized";
const UNEXPECTED_STATUS: &str = "unexpected_status";
const UNREACHABLE: &str = "unreachable";
const DESTINATION_NOT_ALLOWED: &str = "destination_not_allowed";
const UNCONFIGURED: &str = "unconfigured";

/// `service_endpoint.test`'s answer: what the destination did, never what the token is.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct ServiceProbeOut {
    /// The canonical service key that was probed.
    pub service: String,
    /// `tenant | standard_dependency | unconfigured | draft`.
    pub source: String,
    /// The destination that was called, when one resolved.
    pub destination_url: Option<String>,
    /// `reachable | unauthorized | unexpected_status | unreachable | destination_not_allowed |
    /// unconfigured` — never an internal error for a destination-side fact.
    pub state: String,
    /// The HTTP status the destination answered, when it answered.
    pub http_status: Option<u16>,
    /// The status class (`2xx`..`5xx`), when the destination answered.
    pub status_class: Option<String>,
    /// Wall-clock time the bounded request took.
    pub latency_ms: Option<i64>,
    /// Why the state is not `reachable`; never a token.
    pub detail: Option<String>,
}

/// Why the guarded client could not be built for a destination.
#[derive(Clone, Debug)]
pub(crate) enum ClientError {
    /// The destination policy refused the URL or an address.
    Refused(Refusal),
    /// Resolution or client construction failed after policy admission.
    Unreachable(String),
}

/// A resolver that returns the already-checked addresses, pinning the connect.
#[derive(Debug)]
struct PinnedResolver {
    addresses: Vec<SocketAddr>,
}

impl reqwest::dns::Resolve for PinnedResolver {
    fn resolve(&self, _name: reqwest::dns::Name) -> reqwest::dns::Resolving {
        let addresses = self.addresses.clone();
        Box::pin(async move {
            let addrs: reqwest::dns::Addrs = Box::new(addresses.into_iter());
            Ok::<reqwest::dns::Addrs, Box<dyn std::error::Error + Send + Sync>>(addrs)
        })
    }
}

/// The test-only escape hatch inherited from the prior probe tests: a loopback HTTP stub is
/// reachable only in test/local (debug) builds when `CONVEYOR_PROBE_ALLOW_LOOPBACK=1`; a release
/// binary ignores the variable.
fn loopback_hatch() -> bool {
    destination::loopback_hatch_enabled()
}

fn is_loopback_url(url: &str) -> bool {
    let Ok(parsed) = url::Url::parse(url) else {
        return false;
    };
    match parsed.host() {
        Some(url::Host::Ipv4(v4)) => v4.is_loopback(),
        Some(url::Host::Ipv6(v6)) => {
            v6.is_loopback() || v6.to_ipv4_mapped().is_some_and(|v4| v4.is_loopback())
        }
        Some(url::Host::Domain(domain)) => domain.eq_ignore_ascii_case("localhost"),
        None => false,
    }
}

/// Build one guarded request client for `base_url`: policy checked, every address checked, the
/// connection pinned to the checked addresses, redirects refused and ambient proxies ignored.
pub(crate) async fn guarded_client(
    base_url: &str,
    timeout: Option<Duration>,
) -> Result<reqwest::Client, ClientError> {
    if loopback_hatch() && is_loopback_url(base_url) {
        let mut builder = reqwest::Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none());
        if let Some(timeout) = timeout {
            builder = builder.timeout(timeout);
        }
        return builder
            .build()
            .map_err(|error| ClientError::Unreachable(error.to_string()));
    }
    let checked = destination::check_url(base_url).map_err(ClientError::Refused)?;
    let addresses: Vec<SocketAddr> = match &checked.host {
        Host::Ip(address) => vec![SocketAddr::new(*address, checked.port)],
        Host::Domain(domain) => {
            let lookup_timeout = timeout.unwrap_or(DNS_LOOKUP_TIMEOUT);
            match tokio::time::timeout(
                lookup_timeout,
                tokio::net::lookup_host((domain.as_str(), checked.port)),
            )
            .await
            {
                Ok(Ok(resolved)) => resolved.collect(),
                Ok(Err(error)) => {
                    return Err(ClientError::Unreachable(format!(
                        "the destination did not resolve: {error}"
                    )));
                }
                Err(_) => {
                    return Err(ClientError::Unreachable(
                        "the destination did not resolve within the DNS lookup timeout".to_owned(),
                    ));
                }
            }
        }
    };
    if addresses.is_empty() {
        return Err(ClientError::Unreachable(
            "the destination resolved to no addresses".to_owned(),
        ));
    }
    let ips: Vec<IpAddr> = addresses.iter().map(SocketAddr::ip).collect();
    destination::evaluate(base_url, &ips, None).map_err(ClientError::Refused)?;
    let resolver = PinnedResolver { addresses };
    let mut builder = reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .dns_resolver(Arc::new(resolver));
    if let Some(timeout) = timeout {
        builder = builder.timeout(timeout);
    }
    builder.build().map_err(|error| {
        ClientError::Unreachable(format!("the HTTP client could not be built: {error}"))
    })
}

/// The engine's typed `422 destination_not_allowed` answer for a policy refusal.
pub(crate) fn refusal_action_error(refusal: &Refusal) -> ActionError {
    ActionError::new(
        422,
        "destination_not_allowed",
        format!("{}: {}", refusal.reason_code, refusal.detail),
    )
}

/// The engine's typed `422 destination_not_allowed` answer for a 3xx a guarded transport saw
/// (the client never follows redirects, so this is the destination's answer, not a hop).
pub(crate) fn redirect_action_error() -> ActionError {
    ActionError::new(
        422,
        "destination_not_allowed",
        "redirect_not_allowed: the destination answered a 3xx; redirects are not followed",
    )
}

fn probe_answer(
    service: &str,
    source: &str,
    destination_url: Option<String>,
    state: &str,
    detail: Option<String>,
) -> ServiceProbeOut {
    ServiceProbeOut {
        service: service.to_owned(),
        source: source.to_owned(),
        destination_url,
        state: state.to_owned(),
        http_status: None,
        status_class: None,
        latency_ms: None,
        detail,
    }
}

fn effective_format(
    found: &Service,
    row: Option<&registry::EndpointRecord>,
    draft: Option<&str>,
) -> Result<Option<String>, ActionError> {
    if draft.is_some() {
        let validated = validate_api_format(found, draft)?;
        if validated.is_some() {
            return Ok(validated);
        }
    }
    if let Some(row) = row
        && let Some(format) = row
            .api_format
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
    {
        return Ok(Some(format.to_owned()));
    }
    if let Some(default) = found.default_model_format {
        return Ok(Some(default.to_owned()));
    }
    // The contract rule: with no stored or draft api_format (and no default_model_format),
    // the service's first declared format is used — never "/health" for an undefined format.
    Ok(found.formats.first().map(|format| (*format).to_owned()))
}

#[crate::action(
    name = "service_endpoint.test",
    version = 1,
    kind = "internal",
    scopes = ["tenants:write"],
    idempotent = true,
    timeout_ms = 15000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn test_endpoint(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ServiceTestIn,
) -> Result<ServiceProbeOut, ActionError> {
    test_endpoint_core(tx, ctx.tenant, ctx.action, input).await
}

/// The shared probe body: used by the action and the admin route (nothing is persisted).
pub(crate) async fn test_endpoint_core(
    conn: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    action: &'static str,
    input: ServiceTestIn,
) -> Result<ServiceProbeOut, ActionError> {
    let found = registrable(&input.service)?;

    // Validate a draft's closed fields before any socket work.
    if input.provider.is_some() {
        validate_provider(found, input.provider.as_deref())?;
    }
    if input.settings.is_some() {
        validate_settings(found, input.settings.clone())?;
    }

    let draft_used = input.destination_url.is_some()
        || input.provider.is_some()
        || input.api_format.is_some()
        || input.model.is_some()
        || input.token.is_some()
        || input.settings.is_some();

    let record = registry::read_row(&mut *conn, tenant, found.key)
        .await
        .map_err(|error| {
            tracing::error!(%error, service = found.key, action, "probe: read the endpoint");
            ActionError::internal()
        })?;
    let base_source = if record.is_some() {
        "tenant"
    } else if found.strata_standard_dependency {
        "standard_dependency"
    } else {
        "unconfigured"
    };
    let source = if draft_used { "draft" } else { base_source };

    let format = effective_format(found, record.as_ref(), input.api_format.as_deref())?;

    let draft_destination = input
        .destination_url
        .as_deref()
        .filter(|value| !value.trim().is_empty())
        .map(str::to_owned);
    let row_destination = record
        .as_ref()
        .and_then(|row| row.destination_url.as_deref())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned);
    // A strata destination chosen by the tenant (a stored override or a draft) requires the
    // tenant's own sealed credential; the deployment bundle token is never sent there.
    let tenant_chosen_strata = found.strata_standard_dependency
        && (draft_destination.is_some() || row_destination.is_some());
    let destination_url = draft_destination.or(row_destination).or_else(|| {
        if found.strata_standard_dependency {
            crate::service_endpoint::service::env_fallback_url(found.key)
        } else {
            None
        }
    });
    let Some(destination_url) = destination_url else {
        return Ok(probe_answer(
            found.key,
            source,
            None,
            UNCONFIGURED,
            Some(format!(
                "no tenant registration exists for {:?}; no request was made",
                found.key
            )),
        ));
    };

    let token = match input
        .token
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        Some(token) => Some(token.to_owned()),
        None => {
            match store::secret::open_named_tx(&mut *conn, tenant, &credential_name(found.key))
                .await
            {
                Ok(bytes) => match crate::service_endpoint::service::bearer_for_destination(
                    found.key,
                    &destination_url,
                    bytes,
                ) {
                    Ok(token) => token,
                    Err(detail) => {
                        return Ok(probe_answer(
                            found.key,
                            source,
                            Some(destination_url),
                            UNCONFIGURED,
                            Some(detail),
                        ));
                    }
                },
                Err(store::secret::SecretError::NotFound) => None,
                Err(error) => {
                    tracing::error!(%error, service = found.key, action, "probe: open the credential");
                    return Err(ActionError::internal());
                }
            }
        }
    };
    if tenant_chosen_strata && token.is_none() {
        return Ok(probe_answer(
            found.key,
            source,
            Some(destination_url),
            UNCONFIGURED,
            Some(format!(
                "the tenant destination override for {:?} requires the tenant's sealed {} \
                 credential; the deployment bundle token is never sent to a tenant-chosen host",
                found.key,
                credential_name(found.key)
            )),
        ));
    }

    // conveyor#3769 P10.2: an estate `inference_router` destination with the operator's
    // internal router configured is probed at the internal origin's `/health` path (not
    // `/api/health`), and the result never echoes the internal URL. Every other destination
    // keeps the tenant destination policy path unchanged.
    let internal_endpoint = crate::service_endpoint::attribution::internal_router_base(
        &destination_url,
        format.as_deref().unwrap_or_default(),
    );
    let (client, probe_url) = if let Some(internal) = &internal_endpoint {
        let client =
            match crate::service_endpoint::attribution::internal_router_client(Some(PROBE_TIMEOUT))
            {
                Ok(client) => client,
                Err(_) => {
                    return Ok(probe_answer(
                        found.key,
                        source,
                        Some(destination_url),
                        UNREACHABLE,
                        Some("internal_endpoint".to_owned()),
                    ));
                }
            };
        let Some(probe_url) = crate::service_endpoint::attribution::internal_health_url(internal)
        else {
            return Ok(probe_answer(
                found.key,
                source,
                Some(destination_url),
                UNREACHABLE,
                Some("internal_endpoint".to_owned()),
            ));
        };
        (client, probe_url)
    } else {
        let client = match guarded_client(&destination_url, Some(PROBE_TIMEOUT)).await {
            Ok(client) => client,
            Err(ClientError::Refused(refusal)) => {
                return Ok(probe_answer(
                    found.key,
                    source,
                    Some(destination_url),
                    DESTINATION_NOT_ALLOWED,
                    Some(format!("{}: {}", refusal.reason_code, refusal.detail)),
                ));
            }
            Err(ClientError::Unreachable(detail)) => {
                return Ok(probe_answer(
                    found.key,
                    source,
                    Some(destination_url),
                    UNREACHABLE,
                    Some(detail),
                ));
            }
        };
        let format_name = format.as_deref().unwrap_or_default();
        let path = found.probe_path(format_name);
        (client, join_endpoint(&destination_url, path))
    };

    let format_name = format.as_deref().unwrap_or_default();
    let auth = AuthHeader::for_format(format_name);
    let mut request = client.get(&probe_url);
    if let Some(token) = token.as_deref() {
        request = match auth {
            AuthHeader::Bearer => request.bearer_auth(token),
            AuthHeader::XApiKey => request.header("x-api-key", token),
            AuthHeader::XGoogApiKey => request.header("x-goog-api-key", token),
        };
    }
    // Anthropic's Messages API requires the version header; the gateway call already sends
    // it, and the probe must match (conveyor#3533 P4). It applies with or without a token.
    if format_name == "anthropic_messages" {
        request = request.header("anthropic-version", "2023-06-01");
    }

    let started = Instant::now();
    match request.send().await {
        Ok(response) => {
            let status = response.status();
            let latency_ms = Some(i64::try_from(started.elapsed().as_millis()).unwrap_or(i64::MAX));
            let code = status.as_u16();
            let class = format!("{}xx", code / 100);
            let state = if status.is_success() {
                REACHABLE
            } else if code == 401 || code == 403 {
                UNAUTHORIZED
            } else {
                UNEXPECTED_STATUS
            };
            let detail = if internal_endpoint.is_some() {
                // Never echo the internal URL; the detail names the lane only.
                Some("internal_endpoint".to_owned())
            } else {
                match state {
                    REACHABLE => None,
                    UNAUTHORIZED => Some(format!("the destination answered {code}")),
                    _ if status.is_redirection() => Some(format!(
                        "the destination answered {code}; a redirect is not followed"
                    )),
                    _ => Some(format!("the destination answered {code}")),
                }
            };
            Ok(ServiceProbeOut {
                service: found.key.to_owned(),
                source: source.to_owned(),
                destination_url: Some(destination_url),
                state: state.to_owned(),
                http_status: Some(code),
                status_class: Some(class),
                latency_ms,
                detail,
            })
        }
        Err(error) => {
            // The destination policy ran before the socket and the resolver is pinned to the
            // checked addresses, so a transport error here is a DNS/connect/TLS/timeout failure
            // after destination-policy admission: always `unreachable`.
            let latency_ms = Some(i64::try_from(started.elapsed().as_millis()).unwrap_or(i64::MAX));
            Ok(ServiceProbeOut {
                service: found.key.to_owned(),
                source: source.to_owned(),
                destination_url: Some(destination_url),
                state: UNREACHABLE.to_owned(),
                http_status: None,
                status_class: None,
                latency_ms,
                detail: Some(if internal_endpoint.is_some() {
                    "internal_endpoint".to_owned()
                } else {
                    format!("the request failed: {error}")
                }),
            })
        }
    }
}

/// Send one prepared model-gateway request through the guarded transport and read its JSON
/// answer. Used by `gateway::complete`; the engine path uses `guarded_client` directly so its
/// idempotency, breaker, audit and ledger bookkeeping remain in one place.
///
/// `attribution` stamps the engine's billable-model identity headers (`X-Tenant-Id`,
/// `X-Actor-Id` when an actor is known, and the tenant-level `X-Project-Id`) on the request.
pub(crate) async fn execute_prepared(
    base_url: &str,
    prepared: &PreparedRequest,
    token: Option<&str>,
    attribution: Option<&ModelAttribution>,
) -> Result<Value, GatewayError> {
    let client = if crate::service_endpoint::attribution::estate_router_destination(base_url) {
        crate::service_endpoint::attribution::internal_router_client(None)
            .map_err(GatewayError::Transport)?
    } else {
        guarded_client(base_url, None)
            .await
            .map_err(|error| match error {
                ClientError::Refused(refusal) => GatewayError::Destination(format!(
                    "{}: {}",
                    refusal.reason_code, refusal.detail
                )),
                ClientError::Unreachable(detail) => GatewayError::Transport(detail),
            })?
    };
    let joined = join_endpoint(base_url, &prepared.path);
    let url = reqwest::Url::parse(&joined).map_err(|_| {
        GatewayError::Destination(format!("the destination URL {joined:?} is not absolute"))
    })?;
    let mut builder = match prepared.method {
        "POST" => client.post(url.clone()),
        "PUT" => client.put(url.clone()),
        "GET" => client.get(url.clone()),
        _ => client.post(url.clone()),
    };
    for (name, value) in &prepared.headers {
        builder = builder.header(*name, *value);
    }
    if let Some(attribution) = attribution {
        // conveyor#3769 P5: attribution headers go ONLY to the exact estate inference-router;
        // a BYO service_endpoint receives none of them.
        for (name, value) in crate::service_endpoint::attribution::attribution_headers(
            url.as_str(),
            attribution.tenant,
            attribution.actor,
            attribution.project_id(),
        ) {
            builder = builder.header(name, value);
        }
    }
    if let Some(token) = token {
        builder = match prepared.auth {
            AuthHeader::Bearer => builder.bearer_auth(token),
            AuthHeader::XApiKey => builder.header("x-api-key", token),
            AuthHeader::XGoogApiKey => builder.header("x-goog-api-key", token),
        };
    }
    let builder = builder.json(&prepared.body);
    let response = builder
        .send()
        .await
        .map_err(|error| GatewayError::Transport(error.to_string()))?;
    let status = response.status();
    if status.is_redirection() {
        return Err(GatewayError::Destination(
            "redirect_not_allowed: destination answered a 3xx; redirects are not followed"
                .to_owned(),
        ));
    }
    if !status.is_success() {
        return Err(GatewayError::UpstreamStatus(status.as_u16()));
    }
    let bytes = response.bytes().await.map_err(|error| {
        GatewayError::Transport(format!("reading the provider answer failed: {error}"))
    })?;
    serde_json::from_slice(&bytes)
        .map_err(|error| GatewayError::InvalidResponse(format!("the answer was not JSON: {error}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_http_destination_is_refused_by_the_policy() {
        let refusal = destination::check_url("http://api.example.com/v1").unwrap_err();
        assert_eq!(refusal.reason_code, "insecure_scheme");
    }

    #[test]
    fn probe_states_cover_the_contract_vocabulary() {
        for state in [
            REACHABLE,
            UNAUTHORIZED,
            UNEXPECTED_STATUS,
            UNREACHABLE,
            DESTINATION_NOT_ALLOWED,
            UNCONFIGURED,
        ] {
            let out = probe_answer("llm_small", "unconfigured", None, state, None);
            assert_eq!(out.state, state);
            assert_eq!(out.service, "llm_small");
        }
    }

    #[test]
    fn endpoint_join_does_not_repeat_the_version_prefix() {
        assert_eq!(
            join_endpoint("https://provider.example/v1", "/v1/chat/completions"),
            "https://provider.example/v1/chat/completions"
        );
        assert_eq!(
            join_endpoint("https://provider.example", "/v1/chat/completions"),
            "https://provider.example/v1/chat/completions"
        );
        assert_eq!(
            join_endpoint("https://host/api/", "/api/chat/completions"),
            "https://host/api/chat/completions"
        );
        assert_eq!(
            join_endpoint("https://strata.example/api", "/api/ingest/jobs"),
            "https://strata.example/api/ingest/jobs"
        );
        assert_eq!(
            join_endpoint("https://video.example/v1", "/v1/videos"),
            "https://video.example/v1/videos"
        );
        assert_eq!(
            join_endpoint("https://tts.example/api/", "/api/tts/synthesize"),
            "https://tts.example/api/tts/synthesize"
        );
        assert_eq!(
            join_endpoint("https://google.example/v1beta", "/v1beta/models"),
            "https://google.example/v1beta/models"
        );
    }

    #[tokio::test]
    async fn guarded_client_refuses_a_non_loopback_unsafe_destination() {
        for (url, reason) in [
            ("http://api.example.com/v1", "insecure_scheme"),
            ("https://169.254.169.254/latest/meta-data/", "link_local"),
            ("https://[fd00:ec2::254]/v1", "ipv6_metadata"),
            ("https://user:pass@api.example.com/v1", "credentials_in_url"),
        ] {
            match guarded_client(url, None).await {
                Err(ClientError::Refused(refusal)) => assert_eq!(
                    refusal.reason_code, reason,
                    "{url} must be refused for {reason}"
                ),
                Ok(_) => panic!("{url} must be refused before any client is built"),
                Err(ClientError::Unreachable(detail)) => {
                    panic!("{url} must be a policy refusal, not {detail}")
                }
            }
        }
    }

    #[test]
    fn a_probe_path_appends_after_trimming_the_trailing_slash() {
        let llm = service_catalogue::lookup("llm_small").expect("llm_small");
        assert_eq!(llm.probe_path("openai_chat"), "/v1/models");
        assert_eq!(llm.probe_path("anthropic_messages"), "/v1/models");
        assert_eq!(llm.probe_path("google_generate_content"), "/v1beta/models");
        assert_eq!(llm.probe_path("inference_router"), "/health");
        let svg = service_catalogue::lookup("unlimited_svg").expect("unlimited_svg");
        assert_eq!(svg.probe_path("/api/svg"), "/health/ready");
        let decision = service_catalogue::lookup("decision_model").expect("decision_model");
        assert_eq!(decision.probe_path("systemone_jev"), "/health");
    }

    #[test]
    fn the_loopback_hatch_is_only_active_when_explicitly_set() {
        // The refusal itself is proved by the destination vectors; this checks the helper's
        // shape without depending on process-global environment state.
        assert!(!is_loopback_url("https://api.example.com/v1"));
        assert!(is_loopback_url("http://127.0.0.1:8080/"));
        assert!(is_loopback_url("https://localhost/v1"));
        assert!(is_loopback_url("https://[::1]/v1"));
    }
}
