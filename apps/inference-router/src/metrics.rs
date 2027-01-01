//! `GET /metrics` — the dedicated Prometheus scrape listener, the 15 alert-keyed metric families,
//! their bounded label normalisers, and the boot-time zero pre-seed.
//!
//! The scrape is deliberately NOT on the API listener: the API document is the captured contract
//! (`contract/openapi.lock.json`), and a scrape endpoint is not a documented operation. The
//! listener is enabled by `INFERENCE_ROUTER_METRICS_PORT`; `0` (the default) means off.
//!
//! Names, label names and allow-lists are copied verbatim from the Python reference
//! (`inference_router/src/observability/metrics.py`) so the two services scrape identically.

use std::sync::OnceLock;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use ::metrics::{counter, gauge, histogram};
use axum::Router;
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use metrics_exporter_prometheus::{Matcher, PrometheusBuilder, PrometheusHandle};

/// Bucket boundaries for the Laya latency histograms. The exporter defaults `histogram!`
/// instruments to rolling summaries unless buckets are configured; the alerts and dashboards
/// address `_bucket` / `histogram_quantile`, so these two families are real Prometheus
/// histograms. Latencies are seconds and the gate budget is single-digit seconds.
const LAYA_LATENCY_BUCKETS: [f64; 10] = [0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1.0, 2.5, 5.0];

/// The process-wide recorder. `install_recorder` may run once per process; tests that build
/// several routers reuse the same registry.
fn handle() -> &'static PrometheusHandle {
    static HANDLE: OnceLock<PrometheusHandle> = OnceLock::new();
    HANDLE.get_or_init(|| {
        let mut builder = PrometheusBuilder::new();
        for family in [
            "inference_router_laya_gate_latency_seconds",
            "inference_router_laya_shadow_duration_seconds",
        ] {
            builder = builder
                .set_buckets_for_metric(Matcher::Full(family.to_owned()), &LAYA_LATENCY_BUCKETS)
                .expect("Laya latency histogram buckets are valid");
        }
        builder
            .install_recorder()
            .expect("installing the Prometheus recorder once per process")
    })
}

/// Every alert-keyed family this service exports. A family absent from the scrape is
/// indistinguishable from a family that is legitimately zero, so `preseed` materialises all 15
/// at boot and `tests/metrics_families.rs` pins that.
pub const FAMILIES: [&str; 15] = [
    "inference_router_provider_attempts_total",
    "inference_router_provider_attempt_seconds_total",
    "inference_router_provider_errors_total",
    "inference_router_requests_received_total",
    "inference_router_tokens_total",
    "inference_router_cost_events_unlicensed_total",
    "inference_router_cost_usd_unlicensed_total",
    "inference_router_cost_tokens_unlicensed_total",
    "inference_router_cost_events_unattributed_total",
    "inference_router_cost_events_malformed_tenant_total",
    "inference_router_effective_tenant_total",
    "inference_router_project_id_header_total",
    "inference_router_license_introspection_total",
    "inference_router_license_introspection_by_caller_total",
    "inference_router_inference_call_write_failed_total",
];

/// Every Laya alert/dashboard family materialised by `preseed`. A family that is absent from a
/// scrape and one that is legitimately zero are indistinguishable to an alert expression, so all
/// closed-set series are exposed at boot and the gauges start at a sensible zero (the updater
/// freshness timestamp starts at boot time so it ages honestly until the first successful pass).
pub const LAYA_FAMILIES: [&str; 23] = [
    "inference_router_laya_shadow_total",
    "inference_router_laya_shadow_errors_total",
    "inference_router_laya_shadow_duration_seconds",
    "inference_router_laya_shadow_tools_total",
    "inference_router_laya_abstain_total",
    "inference_router_laya_gate_decisions_total",
    "inference_router_laya_gate_latency_seconds",
    "inference_router_laya_breaker_transitions_total",
    "inference_router_laya_breaker_open",
    "inference_router_laya_policy_version",
    "inference_router_laya_policy_threshold",
    "inference_router_laya_policy_default_version",
    "inference_router_laya_policy_default_enabled",
    "inference_router_laya_judge_backlog",
    "inference_router_laya_judge_oldest_pending_seconds",
    "inference_router_laya_updater_last_success_timestamp_seconds",
    "inference_router_laya_updater_runs_total",
    "inference_router_laya_state_truncated_total",
    "inference_router_laya_quality_samples_total",
    "inference_router_laya_judge_total",
    "inference_router_laya_quality_floor_breaches_total",
    "inference_router_laya_holdout_requests_total",
    "inference_router_laya_purged_rows_total",
];

/// The bounded `caller` label range — copied verbatim from the reference's `_ALLOWED_CALLERS`.
const ALLOWED_CALLERS: [&str; 15] = [
    "karma",
    "kag-graph",
    "aa-authoring",
    "canary",
    "replay",
    "chat-bridge",
    "chat-bridge-rmt",
    "chat-bridge-merqi",
    "core-app",
    "workers",
    "marketing",
    "kag-orchestrator",
    "w2v",
    "agent",
    "care-bus",
];

/// The bounded `worker` label range — copied verbatim from the reference's `_ALLOWED_WORKERS`.
const ALLOWED_WORKERS: [&str; 11] = [
    "principle_consistency",
    "decision_quality",
    "core-app",
    "reply_polish",
    "arch_description_quality",
    "requirement_quality_llm",
    "core-app-knowledge-expansion",
    "core-app-matcher",
    "marketing-entity-extractor",
    "core-app-slot-extraction",
    "core-app-engine-proposal",
];

const LABEL_UNKNOWN: &str = "unknown";
const LABEL_OTHER: &str = "other";

/// The one `service_key` every cost family on this path emits.
const SERVICE_KEY: &str = "inference-router";

/// Normalise a raw `X-App-Id` onto the bounded `caller` label.
///
/// Blank or absent → `"unknown"` (the header did not arrive); an allow-list member → itself; anything
/// else — including a literal `"unknown"` — → `"other"`. The literal is deliberately NOT folded into
/// the absent bucket, exactly as in the reference.
pub fn caller_label(raw: Option<&str>) -> String {
    bounded_label(raw, &ALLOWED_CALLERS)
}

/// Normalise a raw `X-Worker-Name` onto the bounded `worker` label. Same three-way rule as
/// [`caller_label`], against the worker allow-list.
pub fn worker_label(raw: Option<&str>) -> String {
    bounded_label(raw, &ALLOWED_WORKERS)
}

fn bounded_label(raw: Option<&str>, allowed: &[&str]) -> String {
    let value = raw.unwrap_or("").trim();
    if value.is_empty() {
        return LABEL_UNKNOWN.to_string();
    }
    if allowed.contains(&value) {
        value.to_string()
    } else {
        LABEL_OTHER.to_string()
    }
}

/// Book ONE provider attempt into the three alert-keyed attempt families.
///
/// Counts and seconds are incremented **together**, from one call, so no site can record an
/// attempt and forget its wall clock — a mean latency that silently dropped the failures is how
/// "6% of calls are empty" turns into "14.6% of the spend is empty". `reason` is supplied only
/// for a failed attempt (its classification) and for a blank completion; `empty_result` is an
/// observation, not an error, and books no reason.
///
/// Every label value here is bounded: the provider comes from the enabled catalog, the path and
/// outcome from the closed sets this crate defines, and the caller through [`caller_label`] — a
/// caller-supplied header never reaches a series raw.
pub fn record_attempt(
    provider: &str,
    path: &str,
    outcome: &str,
    caller: &str,
    latency: Duration,
    reason: Option<&str>,
) {
    let provider = provider.to_owned();
    let path = path.to_owned();
    let outcome = outcome.to_owned();
    let caller = caller.to_owned();
    counter!(
        "inference_router_provider_attempts_total",
        "provider" => provider.clone(),
        "path" => path.clone(),
        "outcome" => outcome.clone(),
        "caller" => caller.clone()
    )
    .increment(1);
    // Operational stage histogram: the same timing and the same bounded labels as the alert trio,
    // so its count and sum always align with the attempts family.
    record_provider_attempt_duration(&provider, &path, &outcome, &caller, latency);
    // ⚠️ A GAUGE, and only because the `metrics` crate's `Counter` is integer-only while this
    // series must carry fractional seconds. The reference increments a float counter; the
    // estate's rules only ever `increase()` this family over a range, and `increase()` on a
    // monotonic, never-reset series is the same number for a gauge as for a counter. Series name
    // and labels are the reference's own — only the exposed `# TYPE` differs.
    gauge!(
        "inference_router_provider_attempt_seconds_total",
        "provider" => provider.clone(),
        "path" => path.clone(),
        "outcome" => outcome,
        "caller" => caller
    )
    .increment(latency.as_secs_f64());
    if let Some(reason) = reason {
        counter!(
            "inference_router_provider_errors_total",
            "provider" => provider,
            "path" => path,
            "reason" => reason.to_owned()
        )
        .increment(1);
    }
}

/// Book one attempt's tokens onto `tokens_total{service_key,provider,kind}`.
///
/// Called ONLY after the cost sink confirms the event was delivered (`CostSink::emit` returned
/// `true`) — the reference increments this family after its XADD returns. `kind` is `prompt` or
/// `completion`; a negative count is clamped to zero rather than subtracting from an alert signal.
pub fn record_tokens(service_key: &str, provider: &str, kind: &str, count: i64) {
    counter!(
        "inference_router_tokens_total",
        "service_key" => service_key.to_owned(),
        "provider" => provider.to_owned(),
        "kind" => kind.to_owned()
    )
    .increment(count.max(0) as u64);
}

/// Book one attempt that carried no licence onto the unlicensed-cost trio.
///
/// Called BEFORE the XADD, exactly as the reference does: the trio measures the spend and tokens
/// this service ATTEMPTED without a licence, so it must count even when delivery later fails.
/// Negatives are clamped to zero (the reference's `max(0.0, …)` / `max(0, …)`).
///
/// The USD family is a GAUGE for the same reason as `provider_attempt_seconds_total`: the `metrics`
/// crate's `Counter` is integer-only, while this series must carry fractional dollars. `preseed`
/// registers the same kind, so one metric name never carries two `# TYPE` lines.
pub fn record_cost_unlicensed(
    service_key: &str,
    provider: &str,
    caller: &str,
    worker: &str,
    cost_usd: f64,
    tokens: i64,
) {
    counter!(
        "inference_router_cost_events_unlicensed_total",
        "service_key" => service_key.to_owned(),
        "provider" => provider.to_owned(),
        "caller" => caller.to_owned(),
        "worker" => worker.to_owned()
    )
    .increment(1);
    gauge!(
        "inference_router_cost_usd_unlicensed_total",
        "service_key" => service_key.to_owned(),
        "provider" => provider.to_owned(),
        "caller" => caller.to_owned(),
        "worker" => worker.to_owned()
    )
    .increment(cost_usd.max(0.0));
    counter!(
        "inference_router_cost_tokens_unlicensed_total",
        "service_key" => service_key.to_owned(),
        "provider" => provider.to_owned(),
        "caller" => caller.to_owned(),
        "worker" => worker.to_owned()
    )
    .increment(tokens.max(0) as u64);
}

/// Count one cost event the producer refused because it had no usable tenant
/// (`metering.py:574`).
///
/// The refusal is the whole point: billing would dead-letter an event it cannot attribute, so the
/// producer never writes it and counts it here instead. Booked BEFORE the unlicensed trio and the
/// XADD, because a refused event books neither.
pub fn record_cost_unattributed(service_key: &str, provider: &str) {
    counter!(
        "inference_router_cost_events_unattributed_total",
        "service_key" => service_key.to_owned(),
        "provider" => provider.to_owned()
    )
    .increment(1);
}

/// Count one cost event the producer refused because its tenant is not an identifier
/// (`metering.py:679`).
///
/// `reason` is [`crate::metering::tenant_id_rejection_reason`]'s closed set — `credential_shaped`
/// | `not_an_identifier_literal` | `too_long` | `contains_whitespace` — never caller text, so the
/// label's cardinality is bounded by construction. Like the unattributed family, a refused event
/// books no unlicensed trio and no token totals.
pub fn record_cost_malformed_tenant(service_key: &str, provider: &str, reason: &str) {
    counter!(
        "inference_router_cost_events_malformed_tenant_total",
        "service_key" => service_key.to_owned(),
        "provider" => provider.to_owned(),
        "reason" => reason.to_owned()
    )
    .increment(1);
}

/// Count one request that reached a completion route.
///
/// Booked by [`count_completion_request`], which wraps the matched route rather than the body
/// parse: the reference's middleware counts a POST on either completion path whatever the outcome,
/// so a malformed-body 422 and a licence-refused 401 are both counted here. (The project-id family
/// below is the one that skips a refused caller — it is booked after the licence gate.)
pub fn record_request_received() {
    counter!("inference_router_requests_received_total").increment(1);
}

/// Book the caller's `X-Project-Id` onto the admission family.
///
/// `outcome` is one of `absent` | `valid` | `malformed` and `caller` is already normalised through
/// [`caller_label`]; both are closed sets, so a caller-supplied header never reaches a series raw.
pub fn record_project_id(outcome: &str, caller: &str) {
    counter!(
        "inference_router_project_id_header_total",
        "outcome" => outcome.to_owned(),
        "caller" => caller.to_owned()
    )
    .increment(1);
}

/// Book one request's effective-tenant resolution onto the alert-keyed family.
///
/// `outcome` is one of `absent` | `self` | `honoured` | `unvouched` | `invalid`, the reference's
/// closed set (pre-seeded below), so no caller-supplied value ever reaches a series raw. Booked
/// inside the resolver, exactly once per request, as in the reference.
pub fn record_effective_tenant(outcome: &str) {
    counter!(
        "inference_router_effective_tenant_total",
        "outcome" => outcome.to_owned()
    )
    .increment(1);
}

/// Book ONE request's licence-introspection outcome onto BOTH alert-keyed families.
///
/// `outcome` is the reference's closed set: the absent class (`absent` | `sentinel` |
/// `authorization_jwt_ignored` | `not_licence_shaped`) plus `resolved` | `cached` | `inactive` |
/// `incomplete` | `unconfigured` | `timeout` | `transport` | `bad_status` | `bad_body` |
/// `wrong_app` | `tenant_mismatch`. `enforced` is the GATE MODE, not the behaviour: observe and
/// enforce count the same resolutions. `caller` / `worker` are already normalised through
/// [`caller_label`] / [`worker_label`], so no caller-supplied value ever reaches a series raw.
/// Both families move together, exactly once per request, as in the reference's `_Recorder`.
pub fn record_license_introspection(outcome: &str, enforced: bool, caller: &str, worker: &str) {
    let enforced = if enforced { "true" } else { "false" };
    counter!(
        "inference_router_license_introspection_total",
        "outcome" => outcome.to_owned(),
        "enforced" => enforced
    )
    .increment(1);
    counter!(
        "inference_router_license_introspection_by_caller_total",
        "outcome" => outcome.to_owned(),
        "caller" => caller.to_owned(),
        "worker" => worker.to_owned()
    )
    .increment(1);
}

/// Book ONE dropped ledger row onto the alert-keyed write-failure family.
///
/// `reason` is the reference's closed set — `db_error` | `db_not_initialised` | `backpressure` |
/// `stream_capture`, pre-seeded below. Only the first two are reachable in this port: every ledger
/// write is awaited inline in the request path, so the reference's bounded in-flight task set (its
/// `backpressure`) and its swallowed `on_finish` finaliser (its `stream_capture`) have no
/// counterpart here. Their series stay pre-seeded, so a scrape can tell "always zero" from "this
/// build never registered the instrument".
pub fn record_write_failed(reason: &str) {
    counter!(
        "inference_router_inference_call_write_failed_total",
        "reason" => reason.to_owned()
    )
    .increment(1);
}

/// The route layer over both completion paths: count a matched POST, then pass the request through
/// untouched.
///
/// The matched route set IS the scope — there is no path matching here — so the count can never
/// drift from what the router serves. A non-POST never reaches a completion handler, and is not
/// counted, exactly as in the reference.
pub async fn count_completion_request(
    request: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    if request.method() == axum::http::Method::POST {
        record_request_received();
    }
    next.run(request).await
}

/// Pre-seed every one of the 15 families at zero, so a scrape never has to distinguish "nothing
/// happened" from "this build never registered the instrument".
///
/// Provider-dependent series use the enabled catalog names (config-bounded, never traffic), and
/// every other value is a fixed literal from the reference's closed sets. Idempotent: a second call
/// — a router rebuild in a test, a host restart — is a lookup, never a reset.
pub fn preseed(providers: &[String]) {
    handle();

    // Label-free: the denominator for "zero requests reached the handler".
    counter!("inference_router_requests_received_total").increment(0);

    for provider in providers
        .iter()
        .map(String::as_str)
        .filter(|name| !name.is_empty())
    {
        counter!(
            "inference_router_provider_attempts_total",
            "provider" => provider.to_string(),
            "path" => "routed",
            "outcome" => "ok",
            "caller" => LABEL_UNKNOWN
        )
        .increment(0);
        // Same reason as `record_attempt`: the seconds family is a monotonic gauge.
        gauge!(
            "inference_router_provider_attempt_seconds_total",
            "provider" => provider.to_string(),
            "path" => "routed",
            "outcome" => "ok",
            "caller" => LABEL_UNKNOWN
        )
        .increment(0.0);
        counter!(
            "inference_router_provider_errors_total",
            "provider" => provider.to_string(),
            "path" => "routed",
            "reason" => "upstream_empty_response"
        )
        .increment(0);
        for kind in ["prompt", "completion"] {
            counter!(
                "inference_router_tokens_total",
                "service_key" => SERVICE_KEY,
                "provider" => provider.to_string(),
                "kind" => kind
            )
            .increment(0);
        }
        for family in [
            "inference_router_cost_events_unlicensed_total",
            "inference_router_cost_tokens_unlicensed_total",
        ] {
            counter!(
                family,
                "service_key" => SERVICE_KEY,
                "provider" => provider.to_string(),
                "caller" => LABEL_UNKNOWN,
                "worker" => LABEL_UNKNOWN
            )
            .increment(0);
        }
        // Same reason as `record_cost_unlicensed`: fractional dollars need the gauge kind, and
        // registering it here with the same kind keeps one `# TYPE` per metric name.
        gauge!(
            "inference_router_cost_usd_unlicensed_total",
            "service_key" => SERVICE_KEY,
            "provider" => provider.to_string(),
            "caller" => LABEL_UNKNOWN,
            "worker" => LABEL_UNKNOWN
        )
        .increment(0.0);
        counter!(
            "inference_router_cost_events_unattributed_total",
            "service_key" => SERVICE_KEY,
            "provider" => provider.to_string()
        )
        .increment(0);
        counter!(
            "inference_router_cost_events_malformed_tenant_total",
            "service_key" => SERVICE_KEY,
            "provider" => provider.to_string(),
            "reason" => "not_an_identifier_literal"
        )
        .increment(0);
    }

    preseed_laya();

    for outcome in ["absent", "self", "honoured", "unvouched", "invalid"] {
        counter!("inference_router_effective_tenant_total", "outcome" => outcome).increment(0);
    }

    let callers = ALLOWED_CALLERS
        .iter()
        .copied()
        .chain([LABEL_UNKNOWN, LABEL_OTHER]);
    for outcome in ["absent", "valid", "malformed"] {
        for caller in callers.clone() {
            counter!(
                "inference_router_project_id_header_total",
                "outcome" => outcome,
                "caller" => caller
            )
            .increment(0);
        }
    }

    for outcome in [
        "resolved",
        "cached",
        "absent",
        "authorization_jwt_ignored",
        "sentinel",
        "not_licence_shaped",
        "wrong_app",
        "tenant_mismatch",
    ] {
        for enforced in ["false", "true"] {
            counter!(
                "inference_router_license_introspection_total",
                "outcome" => outcome,
                "enforced" => enforced
            )
            .increment(0);
        }
    }

    counter!(
        "inference_router_license_introspection_by_caller_total",
        "outcome" => "resolved",
        "caller" => LABEL_UNKNOWN,
        "worker" => LABEL_UNKNOWN
    )
    .increment(0);

    for reason in [
        "db_not_initialised",
        "db_error",
        "backpressure",
        "stream_capture",
    ] {
        counter!(
            "inference_router_inference_call_write_failed_total",
            "reason" => reason
        )
        .increment(0);
    }
}

/// Pre-seed every Laya family with its closed-set labels at zero. Histograms are registered by
/// naming them without recording a sample: the exporter then emits zero buckets/count/sum and no
/// synthetic observation inflates the count. Model-labelled families use the bounded `unknown`
/// placeholder until a real configured/reported model appears; the pod/version labels match the
/// production series.
fn preseed_laya() {
    const CLASSES: [&str; 3] = ["tool_free_short", "tool_free_long", "tool_bearing"];
    let model = laya_model_label("");
    let pod = laya_pod_label().to_owned();
    let version = laya_version_label().to_owned();

    for outcome in [
        "mode_off",
        "disabled",
        "tools",
        "no_text",
        "sampled_out",
        "saturated",
        "saturated_wait",
        "no_ledger",
        "sampled",
        "started",
        "ok",
        "abstain",
        "error",
        "write_failed",
    ] {
        counter!(
            "inference_router_laya_shadow_total",
            "outcome" => outcome,
            "model" => model.clone(),
            "pod" => pod.clone(),
            "version" => version.clone()
        )
        .increment(0);
    }
    for reason in [
        "no_token",
        "timeout",
        "connect",
        "http_4xx",
        "http_5xx",
        "http_other",
        "invalid_body",
        "invalid_choice",
        "breaker_open",
        "saturated",
    ] {
        counter!(
            "inference_router_laya_shadow_errors_total",
            "reason" => reason,
            "model" => model.clone(),
            "pod" => pod.clone(),
            "version" => version.clone()
        )
        .increment(0);
    }
    for outcome in ["ok", "error"] {
        let _ = histogram!(
            "inference_router_laya_shadow_duration_seconds",
            "outcome" => outcome,
            "model" => model.clone(),
            "pod" => pod.clone(),
            "version" => version.clone()
        );
    }
    for bucket in ["0", "1", "2-4", "5-9", "10+"] {
        counter!(
            "inference_router_laya_shadow_tools_total",
            "tool_bucket" => bucket,
            "model" => model.clone(),
            "pod" => pod.clone(),
            "version" => version.clone()
        )
        .increment(0);
    }
    for reason in ["top_probability", "margin"] {
        counter!(
            "inference_router_laya_abstain_total",
            "reason" => reason,
            "model" => model.clone(),
            "pod" => pod.clone(),
            "version" => version.clone()
        )
        .increment(0);
    }

    let gate_decisions: [(&str, &[&str]); 3] = [
        ("route_small", &["both_agree_above_threshold"]),
        (
            "stay_normal",
            &[
                "pinned",
                "policy_refused",
                "holdout",
                "no_text",
                "prompt_too_large",
                "max_tokens_missing",
                "max_tokens_too_large",
                "laya_latency_outlier",
                "breaker_open",
                "mode_not_enforce",
                "no_answer",
                "small_safe_not_small",
                "corroborating_not_safe",
                "small_safe_below_threshold",
                "corroborating_below_threshold",
                "margin_below_threshold",
                "truncated_not_allowed",
                "negative_net_benefit",
            ],
        ),
        (
            "fallback",
            &[
                "no_token",
                "timeout",
                "connect",
                "http_4xx",
                "http_5xx",
                "http_other",
                "invalid_body",
                "invalid_choice",
                "breaker_open",
                "saturated",
            ],
        ),
    ];
    for class in CLASSES {
        for (decision, reasons) in gate_decisions {
            for reason in reasons {
                counter!(
                    "inference_router_laya_gate_decisions_total",
                    "decision" => decision,
                    "reason" => *reason,
                    "traffic_class" => class,
                    "pod" => pod.clone(),
                    "version" => version.clone()
                )
                .increment(0);
            }
        }
        let _ = histogram!(
            "inference_router_laya_gate_latency_seconds",
            "traffic_class" => class
        );
        counter!(
            "inference_router_laya_state_truncated_total",
            "traffic_class" => class,
            "truncated" => "true",
            "pod" => pod.clone(),
            "version" => version.clone()
        )
        .increment(0);
        counter!(
            "inference_router_laya_state_truncated_total",
            "traffic_class" => class,
            "truncated" => "false",
            "pod" => pod.clone(),
            "version" => version.clone()
        )
        .increment(0);
        counter!(
            "inference_router_laya_quality_floor_breaches_total",
            "traffic_class" => class,
            "pod" => pod.clone(),
            "version" => version.clone()
        )
        .increment(0);
        counter!(
            "inference_router_laya_holdout_requests_total",
            "traffic_class" => class,
            "pod" => pod.clone(),
            "version" => version.clone()
        )
        .increment(0);
        gauge!(
            "inference_router_laya_policy_version",
            "traffic_class" => class
        )
        .set(0.0);
        for question in ["small_safe", "corroborating"] {
            gauge!(
                "inference_router_laya_policy_threshold",
                "traffic_class" => class,
                "question" => question
            )
            .set(0.0);
        }
        gauge!(
            "inference_router_laya_policy_default_version",
            "traffic_class" => class
        )
        .set(0.0);
        gauge!(
            "inference_router_laya_policy_default_enabled",
            "traffic_class" => class
        )
        .set(0.0);
    }

    for state in ["open", "half_open", "closed"] {
        counter!(
            "inference_router_laya_breaker_transitions_total",
            "state" => state
        )
        .increment(0);
    }
    set_laya_breaker_open(false);
    set_laya_judge_backlog(0, 0.0);
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    set_laya_updater_last_success(now);
    for outcome in ["ok", "error", "lease_busy"] {
        counter!(
            "inference_router_laya_updater_runs_total",
            "outcome" => outcome
        )
        .increment(0);
    }
    for outcome in ["ok", "error"] {
        counter!(
            "inference_router_laya_judge_total",
            "outcome" => outcome,
            "pod" => pod.clone(),
            "version" => version.clone()
        )
        .increment(0);
    }
    for arm in ["candidate", "control"] {
        counter!(
            "inference_router_laya_quality_samples_total",
            "arm" => arm,
            "pod" => pod.clone(),
            "version" => version.clone()
        )
        .increment(0);
    }
    for table in ["shadow", "quality"] {
        counter!(
            "inference_router_laya_purged_rows_total",
            "table" => table
        )
        .increment(0);
    }
}

/// `GET /metrics`. Always 200: the scrape must answer even when the database does not.
pub async fn metrics() -> Response {
    (
        StatusCode::OK,
        [(
            header::CONTENT_TYPE,
            HeaderValue::from_static("text/plain; version=0.0.4; charset=utf-8"),
        )],
        handle().render(),
    )
        .into_response()
}

/// The metrics listener's router: only `GET /metrics`, nothing else is reachable on this port.
///
/// Building the router installs the recorder, so families recorded after boot reach the scrape.
pub fn router() -> Router {
    handle();
    Router::new().route("/metrics", get(metrics))
}

/// One request that ended BEFORE any provider was dialled, by reason.
///
/// Measured 2026-12-06 over 7 days: `requests_received_total` 296 vs `provider_attempts_total` 257
/// — about 39 requests (13%) made no attempt at all, and nothing in the scrape could see them.
/// They owe no cost event (the contract in `metering.rs` is one event per provider ATTEMPT), so
/// this family is their only record. `reason` is a closed four-value set, never a caller header.
pub fn record_unrouted(reason: &'static str) {
    counter!("inference_router_requests_unrouted_total", "reason" => reason).increment(1);
}

// ── operational stage metrics ────────────────────────────────────────────────────────────────
//
// These families explain where a request spends its time and which stage dropped a shadow
// observation. They are deliberately NOT members of [`FAMILIES`] and are never pre-seeded: a
// synthetic zero observation on a histogram would make its count lie. (The Laya alert families
// are registered at zero by `preseed_laya` WITHOUT recording an observation, so their histogram
// counts stay honestly zero.) Every label value is a closed set chosen by the router — never a
// tenant, model, request hash, URL or body.

/// Observe one provider concurrency-slot acquisition.
///
/// `path` is `buffered` or `stream`; `outcome` is `acquired` or `timeout`. `wait` is the time
/// spent waiting for the slot (including the immediate-acquire case).
pub fn record_provider_slot_wait(provider: &str, path: &str, outcome: &str, wait: Duration) {
    histogram!(
        "inference_router_provider_slot_wait_seconds",
        "provider" => provider.to_owned(),
        "path" => path.to_owned(),
        "outcome" => outcome.to_owned()
    )
    .record(wait.as_secs_f64());
}

/// Observe the time from opening a stream to its first accepted chunk.
///
/// Called only after the upstream open succeeded and the first parsed chunk was accepted, so an
/// open failure or an empty stream never records a misleading zero.
pub fn record_stream_first_token(provider: &str, elapsed: Duration) {
    histogram!(
        "inference_router_stream_first_token_seconds",
        "provider" => provider.to_owned()
    )
    .record(elapsed.as_secs_f64());
}

/// Observe one provider attempt's full wall clock, with the same labels and timing as
/// [`record_attempt`]'s alert-keyed families.
pub fn record_provider_attempt_duration(
    provider: &str,
    path: &str,
    outcome: &str,
    caller: &str,
    latency: Duration,
) {
    histogram!(
        "inference_router_provider_attempt_duration_seconds",
        "provider" => provider.to_owned(),
        "path" => path.to_owned(),
        "outcome" => outcome.to_owned(),
        "caller" => caller.to_owned()
    )
    .record(latency.as_secs_f64());
}

/// Observe the router's pre-dispatch stage (parse, policy, budget, route) on a completion.
///
/// `path` is `buffered` or `stream`; `outcome` is `admitted`, `policy_refused`, `access_refused`,
/// `budget_refused` or `paid_limit_refused`.
pub fn record_router_pre_dispatch(path: &str, outcome: &str, elapsed: Duration) {
    histogram!(
        "inference_router_router_pre_dispatch_seconds",
        "path" => path.to_owned(),
        "outcome" => outcome.to_owned()
    )
    .record(elapsed.as_secs_f64());
}

/// Observe one inference ledger write attempt. `outcome` is `ok`, `db_error` or
/// `db_not_initialised` — the same closed set as the write-failure alert family.
pub fn record_ledger_write(outcome: &str, elapsed: Duration) {
    histogram!(
        "inference_router_ledger_write_seconds",
        "outcome" => outcome.to_owned()
    )
    .record(elapsed.as_secs_f64());
}

/// Observe one cost-bus write attempt. `outcome` is `delivered` or `failed`.
pub fn record_cost_write(outcome: &str, elapsed: Duration) {
    histogram!(
        "inference_router_cost_write_seconds",
        "outcome" => outcome.to_owned()
    )
    .record(elapsed.as_secs_f64());
}

/// The pod identity on the Laya metric series: `HOSTNAME` (the kubelet-set pod name) when it is
/// a bounded token, else `unknown`/`other`. Read once per process.
fn laya_pod_label() -> &'static str {
    static POD: OnceLock<String> = OnceLock::new();
    POD.get_or_init(|| {
        let raw = std::env::var("HOSTNAME").unwrap_or_default();
        bounded_instance_label(raw.trim(), 128)
    })
}

/// The build/version on the Laya metric series: the image-stamped `CONVEYOR_GIT_SHA` when
/// present, else the crate version. Read once per process.
fn laya_version_label() -> &'static str {
    static VERSION: OnceLock<String> = OnceLock::new();
    VERSION.get_or_init(|| {
        let raw = std::env::var("CONVEYOR_GIT_SHA").unwrap_or_default();
        let raw = raw.trim();
        if raw.is_empty() {
            bounded_instance_label(env!("CARGO_PKG_VERSION"), 64)
        } else {
            bounded_instance_label(raw, 64)
        }
    })
}

/// Bound an instance/build label to `[A-Za-z0-9._-]` of at most `max` characters; empty is
/// `unknown` and anything else is `other`, so an unbounded environment value cannot fan out the
/// label set.
fn bounded_instance_label(raw: &str, max: usize) -> String {
    if raw.is_empty() {
        return LABEL_UNKNOWN.to_owned();
    }
    if raw.len() > max
        || !raw
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
    {
        return LABEL_OTHER.to_owned();
    }
    raw.to_owned()
}

/// Normalise a Laya model name onto a bounded `model` label: trimmed non-empty ≤ 64 chars of
/// `[A-Za-z0-9._:-]`, else `unknown` (empty) or `other`.
pub fn laya_model_label(raw: &str) -> String {
    let value = raw.trim();
    if value.is_empty() {
        return LABEL_UNKNOWN.to_owned();
    }
    if value.len() > 64
        || !value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | ':'))
    {
        return LABEL_OTHER.to_owned();
    }
    value.to_owned()
}

/// The bounded tool-count bucket for the tool-bearing shadow metric.
pub fn tool_count_bucket(count: usize) -> &'static str {
    match count {
        0 => "0",
        1 => "1",
        2..=4 => "2-4",
        5..=9 => "5-9",
        _ => "10+",
    }
}

/// Count one Laya shadow decision or outcome.
///
/// `outcome` is the bounded set: the early drop reasons `mode_off`, `disabled`, `tools`,
/// `no_text`, `sampled_out`, `saturated`, `saturated_wait`, `no_ledger`; the progress markers
/// `sampled`, `started`; and the terminal outcomes `ok`, `abstain`, `error`, `write_failed`.
/// `model` is the Laya model (the answer's reported model, or the configured one for a drop).
pub fn record_laya_shadow(outcome: &str, model: &str) {
    counter!(
        "inference_router_laya_shadow_total",
        "outcome" => outcome.to_owned(),
        "model" => laya_model_label(model),
        "pod" => laya_pod_label().to_owned(),
        "version" => laya_version_label().to_owned()
    )
    .increment(1);
}

/// Count one failed Laya classification under its bounded error class.
///
/// `reason` comes from [`crate::laya::LayaError::coverage_class`] — HTTP statuses collapse to
/// `http_4xx` / `http_5xx` / `http_other`, so a status code never fans out the label set.
pub fn record_laya_shadow_error(reason: &str, model: &str) {
    counter!(
        "inference_router_laya_shadow_errors_total",
        "reason" => reason.to_owned(),
        "model" => laya_model_label(model),
        "pod" => laya_pod_label().to_owned(),
        "version" => laya_version_label().to_owned()
    )
    .increment(1);
}

/// Observe one Laya classification's latency, split by `outcome` (`ok` or `error`).
pub fn record_laya_shadow_latency(outcome: &str, elapsed: Duration, model: &str) {
    histogram!(
        "inference_router_laya_shadow_duration_seconds",
        "outcome" => outcome.to_owned(),
        "model" => laya_model_label(model),
        "pod" => laya_pod_label().to_owned(),
        "version" => laya_version_label().to_owned()
    )
    .record(elapsed.as_secs_f64());
}

// ── guarded deterministic-hint enforce canary ────────────────────────────────────────────────
//
// Operational families, never pre-seeded: provider names come from the catalog and every other
// label is a closed set (reason/outcome/fallback boolean), never a tenant or request value.

/// Count one canary dispatch attempt for `provider` (the provider the canary chose to call).
pub fn record_hint_canary_attempt(provider: &str) {
    counter!(
        "inference_router_hint_canary_attempts_total",
        "provider" => provider.to_owned()
    )
    .increment(1);
}

/// Count one completion served through the canary path, with whether the serving provider
/// answered only after falling back from the canary provider.
pub fn record_hint_canary_served(provider: &str, fallback: bool) {
    let fallback = if fallback { "true" } else { "false" }.to_owned();
    counter!(
        "inference_router_hint_canary_served_total",
        "provider" => provider.to_owned(),
        "fallback" => fallback
    )
    .increment(1);
}

/// Count one fallback from the canary provider `from` to the provider `to` that served instead.
pub fn record_hint_canary_fallback(from: &str, to: &str) {
    counter!(
        "inference_router_hint_canary_fallbacks_total",
        "from" => from.to_owned(),
        "to" => to.to_owned()
    )
    .increment(1);
}

/// Count one canary-path error under its bounded classification.
pub fn record_hint_canary_error(provider: &str, reason: &str) {
    counter!(
        "inference_router_hint_canary_errors_total",
        "provider" => provider.to_owned(),
        "reason" => reason.to_owned()
    )
    .increment(1);
}

/// Observe one canary-path attempt's wall clock; `outcome` is `ok` | `error` | `empty` |
/// `empty_result`. The provider label lets the scrape compute p50/p95 per provider.
pub fn record_hint_canary_latency(provider: &str, outcome: &str, elapsed: Duration) {
    histogram!(
        "inference_router_hint_canary_latency_seconds",
        "provider" => provider.to_owned(),
        "outcome" => outcome.to_owned()
    )
    .record(elapsed.as_secs_f64());
}

/// Count one request the guard refused from entering the canary, keyed by the bounded guard
/// reason (`route_hint::CanarySkip::as_str` or a router-side availability reason).
pub fn record_hint_canary_skipped(reason: &str) {
    counter!(
        "inference_router_hint_canary_skipped_total",
        "reason" => reason.to_owned()
    )
    .increment(1);
}

/// Count one catalog reload outcome (`applied`, `unchanged`, `rejected`).
pub fn record_catalog_reload(outcome: &str) {
    counter!(
        "inference_router_catalog_reload_total",
        "outcome" => outcome.to_owned()
    )
    .increment(1);
}

/// The active catalog generation after a successful load.
pub fn set_catalog_generation(generation: u64) {
    gauge!("inference_router_catalog_generation").set(generation as f64);
}

/// Count one scheduler selection result (`selected`, `no_capable_provider`).
pub fn record_scheduler_selection(outcome: &str) {
    counter!(
        "inference_router_scheduler_selection_total",
        "outcome" => outcome.to_owned()
    )
    .increment(1);
}

/// Count one candidate hard-filtered by capability, keyed by the bounded reason.
pub fn record_scheduler_excluded(reason: &str) {
    counter!(
        "inference_router_scheduler_excluded_total",
        "reason" => reason.to_owned()
    )
    .increment(1);
}

/// Count a scheduler or budget-gate breaker state transition (`open` / `half_open`).
pub fn record_scheduler_breaker(state: &str) {
    counter!(
        "inference_router_scheduler_breaker_total",
        "state" => state.to_owned()
    )
    .increment(1);
}

/// Count a budget-gate breaker transition or short-circuit.
pub fn record_budget_breaker(state: &str) {
    counter!(
        "inference_router_budget_breaker_total",
        "state" => state.to_owned()
    )
    .increment(1);
}

/// Count a Laya observation abstained for `reason` (`top_probability` / `margin` / `tools`).
pub fn record_laya_abstain(reason: &str, model: &str) {
    counter!(
        "inference_router_laya_abstain_total",
        "reason" => reason.to_owned(),
        "model" => laya_model_label(model),
        "pod" => laya_pod_label().to_owned(),
        "version" => laya_version_label().to_owned()
    )
    .increment(1);
}

/// Count one tool-bearing shadow observation by bounded tool-count bucket.
pub fn record_laya_tools(count: usize, model: &str) {
    counter!(
        "inference_router_laya_shadow_tools_total",
        "tool_bucket" => tool_count_bucket(count).to_owned(),
        "model" => laya_model_label(model),
        "pod" => laya_pod_label().to_owned(),
        "version" => laya_version_label().to_owned()
    )
    .increment(1);
}

/// Count one Laya gate decision, keyed by the closed decision/reason vocabulary and class.
pub fn record_laya_gate_decision(decision: &str, reason: &str, traffic_class: &str) {
    counter!(
        "inference_router_laya_gate_decisions_total",
        "decision" => decision.to_owned(),
        "reason" => reason.to_owned(),
        "traffic_class" => traffic_class.to_owned(),
        "pod" => laya_pod_label().to_owned(),
        "version" => laya_version_label().to_owned()
    )
    .increment(1);
}

/// Observe the synchronous Laya gate call duration, on both ok and error paths.
pub fn record_laya_gate_latency(traffic_class: &str, elapsed: Duration) {
    histogram!(
        "inference_router_laya_gate_latency_seconds",
        "traffic_class" => traffic_class.to_owned()
    )
    .record(elapsed.as_secs_f64());
}

/// Count a Laya breaker state transition (`open`, `half_open`, `closed`).
pub fn record_laya_breaker(state: &str) {
    counter!(
        "inference_router_laya_breaker_transitions_total",
        "state" => state.to_owned()
    )
    .increment(1);
}

/// Publish whether the Laya breaker currently blocks synchronous calls.
pub fn set_laya_breaker_open(open: bool) {
    gauge!("inference_router_laya_breaker_open").set(if open { 1.0 } else { 0.0 });
}

/// Publish one tenant-agnostic Laya policy snapshot for a traffic class.
///
/// `version` is the highest policy version across the default row and every tenant override
/// for this class. `small_safe_threshold` / `corroborating_threshold` come from one chosen
/// representative: the default row when present, else the highest-version tenant override
/// (ties broken by tenant id). `default_version` is 0 and `default_enabled` false when no
/// default row exists. A single snapshot call per class replaces the old per-row writes whose
/// last tenant won.
pub fn publish_laya_policy_snapshot(
    traffic_class: &str,
    version: i64,
    default_version: i64,
    default_enabled: bool,
    small_safe_threshold: f64,
    corroborating_threshold: f64,
) {
    gauge!(
        "inference_router_laya_policy_version",
        "traffic_class" => traffic_class.to_owned()
    )
    .set(version as f64);
    gauge!(
        "inference_router_laya_policy_threshold",
        "traffic_class" => traffic_class.to_owned(),
        "question" => "small_safe".to_owned()
    )
    .set(small_safe_threshold);
    gauge!(
        "inference_router_laya_policy_threshold",
        "traffic_class" => traffic_class.to_owned(),
        "question" => "corroborating".to_owned()
    )
    .set(corroborating_threshold);
    gauge!(
        "inference_router_laya_policy_default_version",
        "traffic_class" => traffic_class.to_owned()
    )
    .set(default_version as f64);
    gauge!(
        "inference_router_laya_policy_default_enabled",
        "traffic_class" => traffic_class.to_owned()
    )
    .set(if default_enabled { 1.0 } else { 0.0 });
}

/// Publish the DB-derived Laya judge backlog and age of the oldest pending sample.
pub fn set_laya_judge_backlog(pending: i64, oldest_seconds: f64) {
    gauge!("inference_router_laya_judge_backlog").set(pending.max(0) as f64);
    gauge!("inference_router_laya_judge_oldest_pending_seconds").set(oldest_seconds.max(0.0));
}

/// Publish the Unix timestamp of the last successful policy-updater pass.
pub fn set_laya_updater_last_success(unix_seconds: u64) {
    gauge!("inference_router_laya_updater_last_success_timestamp_seconds").set(unix_seconds as f64);
}

/// Count one policy-updater run by bounded outcome.
pub fn record_laya_updater_run(outcome: &str) {
    counter!(
        "inference_router_laya_updater_runs_total",
        "outcome" => outcome.to_owned()
    )
    .increment(1);
}

/// Count one shadow state by truncation flag and traffic class.
pub fn record_laya_state_truncated(traffic_class: &str, truncated: bool) {
    counter!(
        "inference_router_laya_state_truncated_total",
        "traffic_class" => traffic_class.to_owned(),
        "truncated" => if truncated { "true" } else { "false" }.to_owned(),
        "pod" => laya_pod_label().to_owned(),
        "version" => laya_version_label().to_owned()
    )
    .increment(1);
}

/// Count one quality sample by arm (`candidate` or `control`).
pub fn record_laya_quality_sample(arm: &str) {
    counter!(
        "inference_router_laya_quality_samples_total",
        "arm" => arm.to_owned(),
        "pod" => laya_pod_label().to_owned(),
        "version" => laya_version_label().to_owned()
    )
    .increment(1);
}

/// Count one asynchronous judge outcome (`ok` or `error`).
pub fn record_laya_judge(outcome: &str) {
    counter!(
        "inference_router_laya_judge_total",
        "outcome" => outcome.to_owned(),
        "pod" => laya_pod_label().to_owned(),
        "version" => laya_version_label().to_owned()
    )
    .increment(1);
}

/// Count one quality-floor backoff by traffic class.
pub fn record_laya_quality_floor_breach(traffic_class: &str) {
    counter!(
        "inference_router_laya_quality_floor_breaches_total",
        "traffic_class" => traffic_class.to_owned(),
        "pod" => laya_pod_label().to_owned(),
        "version" => laya_version_label().to_owned()
    )
    .increment(1);
}

/// Count one deterministic holdout selection by traffic class.
pub fn record_laya_holdout(traffic_class: &str) {
    counter!(
        "inference_router_laya_holdout_requests_total",
        "traffic_class" => traffic_class.to_owned(),
        "pod" => laya_pod_label().to_owned(),
        "version" => laya_version_label().to_owned()
    )
    .increment(1);
}

/// Count retention-purged rows by table (`shadow` or `quality`). Always increments, so a zero
/// purge is visible on the scrape rather than looking like an unrecorded family.
pub fn record_laya_purged(table: &str, count: u64) {
    counter!(
        "inference_router_laya_purged_rows_total",
        "table" => table.to_owned()
    )
    .increment(count);
}
