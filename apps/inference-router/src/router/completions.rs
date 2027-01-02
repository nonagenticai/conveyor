//! `POST /api/chat/completions` — the one route every consumer's inference goes through.
//!
//! Non-streaming dispatch only in this slice. The request carries a long list of attribution
//! headers; every one is optional and a malformed value is simply absent — a bad header must
//! never fail a customer's inference.

use std::collections::VecDeque;
use std::convert::Infallible;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context as TaskContext, Poll};
use std::time::{Duration, Instant};

use axum::Json;
use axum::body::{Body, Bytes};
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use futures_util::Stream;
use tokio::sync::watch;

use crate::auth::{self, CallerIdentity, EffectiveTenant};
use crate::config::{GateMode, PolicyMode};
use crate::contract::chunks::ChatCompletionChunk;
use crate::contract::schemas::{
    ChatCompletionRequest, ChatCompletionResponse, HTTPValidationError, Usage,
};
use crate::ledger::{CallContext, LedgerRow, StreamRow};
use crate::metering::{CostEvent, ZERO_COST_USD};
use crate::paid_calls::{CALLS_PER_LICENCE, OpenCall, Stopped};
use crate::policy::{self, ResolvedHop};
use crate::provider::progress::Progress;
use crate::provider::{self, BoxFuture, ChunkStream};
use crate::routing::{
    CompletionOutcome, DispatchAccess, LayaSmallRoute, OUTCOME_ABORTED, OUTCOME_EMPTY,
    OUTCOME_EMPTY_RESULT, OUTCOME_ERROR, OUTCOME_OK, ProviderAttempt, Refusal, ServedHop,
    ServedStream, StreamOutcome,
};
use crate::state::AppState;
use crate::stream::{
    STREAM_CLIENT_DISCONNECT, STREAM_COMPLETED, STREAM_UPSTREAM_ERROR, StreamCapture,
};
use crate::write_queue::{self, TelemetryJob};

/// FastAPI's body-validation document. The common case is a missing required field, where the
/// reference answers `{type: "missing", loc: ["body", field], msg: "Field required", input}`;
/// anything else is the same envelope with a generic message (no golden covers it).
fn validation_refusal(body: &[u8], rejection: &axum::extract::rejection::JsonRejection) -> Refusal {
    let message = rejection.body_text();
    let (kind, msg, field) = match message.find("missing field `") {
        Some(start) => {
            let rest = &message[start + "missing field `".len()..];
            ("missing", "Field required", rest.split('`').next())
        }
        None => ("value_error", "Input should be valid", None),
    };
    let mut loc = vec![serde_json::json!("body")];
    if let Some(field) = field {
        loc.push(serde_json::json!(field));
    }
    let input: serde_json::Value = axum::Json::<serde_json::Value>::from_bytes(body)
        .map(|axum::Json(value)| value)
        .unwrap_or(serde_json::Value::Null);
    Refusal {
        status: StatusCode::UNPROCESSABLE_ENTITY,
        body: serde_json::json!({
            "detail": [{"type": kind, "loc": loc, "msg": msg, "input": input}]
        }),
        headers: Vec::new(),
    }
}

/// The reference's fixed 400 body for a request its policy cannot serve.
const CUSTOMER_UNAVAILABLE: &str = "The requested provider or model is not available to this \
                                    tenant. Request model 'local-llm'.";

/// The measured 401 body when a policy demands a proven tenant and the caller is not.
const TENANT_NOT_PROVEN: &str =
    "Caller licence could not be introspected; caller is not authorised";

/// What a policy decided for this request, beyond the hops themselves.
struct PolicyDecision {
    hops: Vec<ResolvedHop>,
    version: i32,
    llm_setup: i16,
}

#[utoipa::path(
    post,
    path = "/api/chat/completions",
    tag = "completions",
    summary = "Create a chat completion",
    description = "OpenAI-compatible chat completion endpoint with intelligent routing and \
                   failover across vLLM, DeepSeek, and Claude.",
    params(
        ("X-Job-Id" = Option<String>, Header),
        ("X-App-Id" = Option<String>, Header),
        ("X-Subject-Id" = Option<String>, Header),
        ("X-Actor-Id" = Option<String>, Header),
        ("X-Project-Id" = Option<String>, Header),
        ("X-Spend-Scope" = Option<String>, Header),
        ("X-Effective-Tenant-Id" = Option<String>, Header),
        ("X-Provider" = Option<String>, Header),
        ("X-Worker-Name" = Option<String>, Header),
        ("X-Correlation-Id" = Option<String>, Header),
        ("X-AA-Trace-Id" = Option<String>, Header),
        ("X-AA-Card-Id" = Option<String>, Header),
        ("X-AA-Parent-Exec" = Option<String>, Header),
        ("X-AA-Prompt-Version" = Option<String>, Header),
        ("X-AA-Prompt-Sha256" = Option<String>, Header),
        ("X-AA-Context" = Option<String>, Header),
        ("X-Stage" = Option<String>, Header),
        ("X-Replay-Mode" = Option<String>, Header),
        ("X-Worker-Version" = Option<String>, Header),
        ("X-Capture" = Option<String>, Header),
        ("X-Tenant-Id" = Option<String>, Header),
        ("X-License-Id" = Option<String>, Header)
    ),
    request_body = ChatCompletionRequest,
    responses(
        (status = 200, body = ChatCompletionResponse),
        (status = 422, body = HTTPValidationError)
    )
)]
pub async fn create_chat_completion(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: axum::body::Bytes,
) -> Response {
    let pre_dispatch_started = Instant::now();
    // Parsed through axum's `Json::from_bytes` (the framework's serde path), but the rejection is
    // translated, not axum's extractor body: FastAPI answers an invalid body with a 422 JSON
    // document (`detail[0] = {type, loc, msg, input}`), while axum's rejection is a text/plain
    // 400. The captured `completion_validation` golden is the former.
    let mut request: ChatCompletionRequest =
        match axum::Json::<ChatCompletionRequest>::from_bytes(&body) {
            Ok(axum::Json(request)) => request,
            Err(rejection) => return validation_refusal(&body, &rejection).into_response(),
        };
    // The licence gate runs before anything is dialled: an unverifiable caller must never reach a
    // provider or the ledger.
    // Whose request this is: the caller's own tenant, or one a vouched allow-listed subject
    // named. Resolved once, before any policy, budget or ledger decision, so all three agree.
    let caller = match state.caller(&headers).await {
        Ok(caller) => caller,
        Err(refusal) => return refusal.into_response(),
    };
    // Another vendor's model name becomes the tier it means before anything reads the model, so
    // routing, the entitlement gate, the policy and the ledger all see the same name.
    if let Some(tier) = requested_tier(&state, &caller, &request.model).await {
        request.model = tier.to_owned();
    }
    let (identity, effective) = match state
        .prove_for_model(&headers, caller, &request.model)
        .await
    {
        Ok(caller) => caller,
        Err(refusal) => return refusal.into_response(),
    };
    // The admission counter, booked here for the same reason the reference books it inside the
    // handler: the licence gate above already ran, so a refused caller is NEVER counted, while both
    // the streaming and the non-streaming paths below are. Only a real UUID reaches the ledger;
    // the metric is what tells absent, valid and malformed apart.
    let project_outcome = match project_id(&headers) {
        Some(_) => "valid",
        None if attribution(&headers, "x-project-id").is_some() => "malformed",
        None => "absent",
    };
    let x_app_id = headers
        .get("x-app-id")
        .and_then(|value| value.to_str().ok());
    crate::metrics::record_project_id(project_outcome, &crate::metrics::caller_label(x_app_id));
    if request.stream {
        return stream_completion(state, headers, request, identity, effective).await;
    }
    let x_provider = headers
        .get("x-provider")
        .and_then(|value| value.to_str().ok());
    // The route hint is computed from the request alone and recorded on the row; since #2842
    // prompt length alone never selects a provider. In `enforce` mode the ONLY path from the
    // hint to selection is the guarded deterministic-hint canary below (default sample 0).
    let hint = crate::route_hint::compute(
        state.config().route_hint_mode,
        &request,
        state.config().route_hint_small_max_tokens,
    );
    // The Laya shadow is spawned, never awaited: a missing or failing classifier can only lose
    // an observation row, never change or delay this request.
    crate::laya::record_shadow(&state, effective.tenant_id.as_deref(), &request, hint);
    // Policy routing is resolved AFTER the tenant is final and BEFORE anything can spend.
    let decision = match tenant_policy(&state, &identity, &effective, &request, x_provider).await {
        Ok(decision) => decision,
        Err(refusal) => {
            crate::metrics::record_unrouted("policy");
            crate::metrics::record_router_pre_dispatch(
                "buffered",
                "policy_refused",
                pre_dispatch_started.elapsed(),
            );
            refusal.log(&request.model, effective.tenant_id.as_deref(), None);
            return refusal.into_response();
        }
    };
    let hops = decision.as_ref().map(|decision| decision.hops.as_slice());
    let access = DispatchAccess::from_identity(&identity);
    if let Err(refusal) = state
        .router()
        .preflight_access(&request, x_provider, hops, access)
    {
        crate::metrics::record_unrouted("route");
        crate::metrics::record_router_pre_dispatch(
            "buffered",
            "access_refused",
            pre_dispatch_started.elapsed(),
        );
        refusal.log(&request.model, effective.tenant_id.as_deref(), None);
        return refusal.into_response();
    }
    // The pre-spend gate is at ADMISSION: every path that can spend money passes through here
    // first, including the failover attempts and the (future) canary forward.
    let tenant = effective.tenant_id.as_deref().unwrap_or_default();
    let hold = match admit_budget(&state, &headers, &identity, tenant, &request, hops).await {
        Ok(hold) => hold,
        Err(refusal) => {
            record_admission_refusal("buffered", &refusal, pre_dispatch_started.elapsed());
            refusal.log(&request.model, effective.tenant_id.as_deref(), None);
            return refusal.into_response();
        }
    };
    crate::metrics::record_router_pre_dispatch(
        "buffered",
        "admitted",
        pre_dispatch_started.elapsed(),
    );
    // The Laya binary gate: shadow/off policies never change routing. A `route_small` decision
    // supplies the small-tier route the dispatch below may use; every other decision passes None
    // and leaves the normal route untouched.
    let laya_eval = crate::laya_gate::evaluate_gate(
        &state,
        effective.tenant_id.as_deref(),
        &request,
        x_provider,
        decision.is_some(),
    )
    .await;
    let call = BufferedCall {
        state,
        headers,
        request,
        identity,
        effective,
        hint,
        decision,
        access,
        hold,
        laya_eval,
        pre_dispatch_started,
    };
    if call.hold.budget_scope.is_none() {
        return call.run(None).await;
    }
    // A paid call outlives its caller: a provider that is already generating charges for it, and
    // only its answer says how much. It still ends at once when no provider was contacted.
    let progress = paid_progress(&call.hold);
    let _caller = CallerPresence(progress.clone());
    let tasks = call.state.stream_tasks();
    let (answer, answered) = tokio::sync::oneshot::channel();
    tasks.spawn(async move {
        let _ = answer.send(call.run(Some(progress)).await);
    });
    answered
        .await
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

/// Tells a paid call that its caller left. Marking a call that already answered changes nothing.
struct CallerPresence(watch::Sender<Progress>);

impl Drop for CallerPresence {
    fn drop(&mut self) {
        self.0.send_modify(|progress| progress.abandoned = true);
    }
}

/// One admitted non-streaming call, owned so that a paid one can outlive its caller.
struct BufferedCall {
    state: AppState,
    headers: HeaderMap,
    request: ChatCompletionRequest,
    identity: CallerIdentity,
    effective: EffectiveTenant,
    hint: Option<crate::route_hint::RouteHint>,
    decision: Option<PolicyDecision>,
    access: DispatchAccess,
    hold: Hold,
    laya_eval: Option<crate::laya_gate::GateEvaluation>,
    pre_dispatch_started: Instant,
}

impl BufferedCall {
    /// Dispatch, book and answer. `progress` is set for a paid call.
    async fn run(self, progress: Option<watch::Sender<Progress>>) -> Response {
        let Self {
            state,
            headers,
            request,
            identity,
            effective,
            hint,
            decision,
            access,
            hold,
            laya_eval,
            pre_dispatch_started,
        } = self;
        let started = Instant::now();
        let x_provider = headers
            .get("x-provider")
            .and_then(|value| value.to_str().ok());
        let hops = decision.as_ref().map(|decision| decision.hops.as_slice());
        let laya_route = laya_eval.as_ref().and_then(|eval| {
            eval.decision.route_small.then(|| LayaSmallRoute {
                provider: state.config().laya_small_provider.clone(),
                timeout: Duration::from_millis(state.config().laya_small_timeout_ms),
            })
        });
        // The guarded deterministic-hint enforce canary (see `route_hint::canary_selected`). This
        // non-streaming path is the only place the hint can reach selection; streaming never does.
        let canary_policy = crate::route_hint::HintCanaryPolicy::from_config(state.config());
        let dispatch = async {
            match crate::route_hint::canary_selected(
                &canary_policy,
                &request,
                hint,
                effective.tenant_id.as_deref(),
                x_provider,
                decision.is_some(),
            ) {
                Ok(()) => {
                    let canary = crate::routing::HintCanaryRoute {
                        provider: canary_policy.provider.clone(),
                        timeout: canary_policy.timeout,
                    };
                    state
                        .router()
                        .complete_with_hint_canary(
                            &request,
                            x_provider,
                            hops,
                            access,
                            effective.tenant_id.as_deref(),
                            &canary,
                        )
                        .await
                }
                Err(skip) => {
                    if state.config().route_hint_mode == crate::config::RouteHintMode::Enforce {
                        crate::metrics::record_hint_canary_skipped(skip.as_str());
                    }
                    state
                        .router()
                        .complete_with_laya_route(
                            &request,
                            x_provider,
                            hops,
                            access,
                            effective.tenant_id.as_deref(),
                            laya_route.as_ref(),
                        )
                        .await
                }
            }
        };
        let (outcome, stopped) = match progress.as_ref().zip(hold.call.as_ref()) {
            None => (dispatch.await, false),
            Some((progress, call)) => {
                let ended = tokio::select! {
                    biased;
                    why = call.must_stop(progress.subscribe()) => Err(why),
                    outcome = provider::progress::record(progress.clone(), dispatch) => Ok(outcome),
                };
                match ended {
                    Ok(mut outcome) => {
                        if outcome.response.is_err() && call.out_of_time() {
                            outcome.response = Err(stopped_refusal(Stopped::OutOfTime));
                        }
                        (outcome, false)
                    }
                    Err(why) => {
                        let attempts =
                            stopped_attempts(&state, &request, x_provider, hops, progress, started);
                        let outcome = CompletionOutcome {
                            response: Err(stopped_refusal(why)),
                            attempts,
                            served_hop: None,
                        };
                        (outcome, true)
                    }
                }
            }
        };
        // The write path runs on EVERY outcome, not only on success: a request that failed over spent
        // money on the attempts that did not serve it, and the cost bus is billed per attempt.
        // The "who" half of the context is decided here; `record` fills in the attribution and
        // policy fields. Seven arguments is clippy's limit — bundling the identity fields keeps the
        // write path inside it without an allow.
        let context = CallContext {
            tenant_id: effective.tenant_id.clone(),
            license_id: identity.license_id.clone(),
            delegated_by: effective.delegated_by.clone(),
            actor_id: actor_id(&headers, state.config().service_actor_id.as_deref()),
            route_hint: hint.map(|hint| hint.tier.to_owned()),
            route_hint_reason: hint.map(|hint| hint.reason.to_owned()),
            ..CallContext::default()
        };
        record(
            &state,
            context,
            &headers,
            &request,
            &outcome,
            decision.as_ref(),
            &hold,
        )
        .await;
        // The quality sample is spawned detached and never awaited: a sample can only lose an
        // evidence row, never delay or fail the response. The judge runs off this path entirely.
        if !stopped
            && let Some(eval) = laya_eval.as_ref()
            && eval.arm.is_some()
            && let Some(tenant_uuid) = effective
                .tenant_id
                .as_deref()
                .and_then(|id| uuid::Uuid::parse_str(id).ok())
            && state.deps().ledger.is_some()
            && crate::laya_gate::quality_selected(
                &eval.request_sha256,
                state.config().laya_quality_sample_percent,
            )
            && let Some(sample) = completion_quality_sample(
                tenant_uuid,
                eval,
                &outcome,
                pre_dispatch_started,
                &request,
                state.config().laya_small_provider.as_str(),
            )
        {
            spawn_quality_sample(&state, sample);
        }
        let last_attempt = outcome.attempts.last();
        match outcome.response {
            Ok(response) => Json(response).into_response(),
            Err(refusal) => {
                refusal.log(&request.model, effective.tenant_id.as_deref(), last_attempt);
                refusal.into_response()
            }
        }
    }
}

/// The reference's token estimate: `max(1, chars // 4)` over the prompt text, where a
/// multi-part message contributes the sum of its `text` parts. Shared by the budget gate and
/// the route hint; `tools` are not counted (a tool-bearing request is caught by its own hint
/// rule).
pub(crate) fn estimate_tokens(request: &ChatCompletionRequest) -> i64 {
    let mut chars = 0_i64;
    for message in &request.messages {
        match &message.content {
            serde_json::Value::String(text) => chars += text.chars().count() as i64,
            serde_json::Value::Array(parts) => {
                for part in parts {
                    if let Some(text) = part.get("text").and_then(|value| value.as_str()) {
                        chars += text.chars().count() as i64;
                    }
                }
            }
            _ => {}
        }
    }
    (chars / 4).max(1)
}

/// What admission held for one request. The cost event settles exactly this, so a call is never
/// reserved from one budget and debited from the other.
#[derive(Clone, Debug)]
struct Hold {
    reservation_id: Option<String>,
    /// The billing budget the call spends; `None` is the shared one.
    budget_scope: Option<&'static str>,
    /// The place a paid call has among its licence's open ones. Every copy of the hold shares it,
    /// so it is given back when the last of them is done: once the call is booked.
    call: Option<Arc<PaidHold>>,
    /// Whether the call's one estimate has already been booked. Shared by every clone of the hold,
    /// so a later attempt of the same call sees it.
    estimate: Arc<std::sync::atomic::AtomicBool>,
}

impl Hold {
    /// Book the call's one estimate if it is still free. The first attempt of a call that needs an
    /// estimate books it; every later attempt of the same call books nothing more.
    fn claim_estimate(&self) -> bool {
        self.estimate
            .compare_exchange(
                false,
                true,
                std::sync::atomic::Ordering::SeqCst,
                std::sync::atomic::Ordering::SeqCst,
            )
            .is_ok()
    }

    /// The reservation an event is about to settle. From here on the hold is not given back unused.
    fn settle(&self) -> Option<String> {
        if let Some(call) = &self.call {
            call.unused.lock().expect("paid hold lock").take();
        }
        self.reservation_id.clone()
    }
}

/// What billing reserved for one paid call, with the call's place among its licence's open ones.
/// Every copy of the [`Hold`] shares it. If the last one goes and no event named the reservation,
/// because no provider was ever tried, an event of 0 tokens gives it back. That covers a refused
/// route, a caller who left and a router that stops alike.
struct PaidHold {
    call: OpenCall,
    /// The event that gives the reservation back; `None` once another one named it.
    unused: Mutex<Option<CostEvent>>,
    state: AppState,
}

impl std::fmt::Debug for PaidHold {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PaidHold").finish_non_exhaustive()
    }
}

impl std::ops::Deref for PaidHold {
    type Target = OpenCall;

    fn deref(&self) -> &OpenCall {
        &self.call
    }
}

impl Drop for PaidHold {
    fn drop(&mut self) {
        let Some(event) = self.unused.get_mut().ok().and_then(Option::take) else {
            return;
        };
        let state = self.state.clone();
        if !self
            .state
            .stream_tasks()
            .spawn(async move { emit_cost(&state, &event).await })
        {
            tracing::warn!("unused paid reserve not given back: no runtime");
        }
    }
}

/// The event that gives an unused reserve back. It names the provider the call would have gone to
/// first, as the event of an attempt that never went out does. Billing keeps `usage_extra` as it is,
/// so `hold_release` in it tells this event from a request.
fn unused_reserve(
    state: &AppState,
    headers: &HeaderMap,
    license_id: &str,
    tenant: &str,
    request: &ChatCompletionRequest,
    hops: Option<&[ResolvedHop]>,
) -> Option<CostEvent> {
    let x_provider = headers
        .get("x-provider")
        .and_then(|value| value.to_str().ok());
    let router = state.router();
    let pending =
        |name| router.pending_attempt(request, x_provider, hops, name, None, Duration::ZERO);
    let attempt = pending(None).or_else(|| pending(Some("none")))?;
    let context = CallContext {
        tenant_id: Some(tenant.to_owned()),
        license_id: Some(license_id.to_owned()),
        actor_id: actor_id(headers, state.config().service_actor_id.as_deref()),
        ..CallContext::default()
    };
    let context = attributed(context, headers, None, None);
    let hold = Hold {
        reservation_id: None,
        budget_scope: Some(crate::billing::PAID_ONLY_SCOPE),
        call: None,
        estimate: Arc::new(std::sync::atomic::AtomicBool::new(false)),
    };
    let release = Usage {
        usage_extra: Some([("hold_release".to_owned(), 1)].into()),
        ..Usage::default()
    };
    Some(cost_event(
        &context,
        request,
        &attempt,
        Some(&release),
        false,
        &hold,
        None,
    ))
}

/// The pre-spend admission for one request.
///
/// With `paid_addon_required`, a paid call (`large`, `extra-large`, or a commercial provider named
/// by pin, model or policy) reserves from the licence's own active paid-only add-on, and only an allowed reservation lets it through: no add-on, a
/// refusal, a billing outage and a gate that is off all refuse it, in every gate mode. It never
/// falls back to the shared budget. The add-on is the licence's own, so a call that names another
/// tenant has none. Local calls, and every call when the setting is off, reserve from the shared
/// budget.
async fn admit_budget(
    state: &AppState,
    headers: &HeaderMap,
    identity: &CallerIdentity,
    tenant: &str,
    request: &ChatCompletionRequest,
    hops: Option<&[ResolvedHop]>,
) -> Result<Hold, Refusal> {
    let estimated = estimate_tokens(request);
    let x_provider = headers
        .get("x-provider")
        .and_then(|value| value.to_str().ok());
    let paid = state.config().paid_addon_required
        && (crate::tiers::PaidTier::from_model(&request.model).is_some()
            || state
                .router()
                .names_commercial_provider(request, x_provider, hops));
    if paid {
        let no_budget = crate::billing::GateDecision {
            reason: crate::billing::GateReason::NoActiveBudget,
            reservation_id: None,
            remaining_tokens: Some(0),
            cap_tokens: None,
        };
        if auth::names_another_tenant(headers, identity.tenant_id.as_deref()) {
            return Err(budget_refusal(&no_budget, OTHER_TENANT_REFUSED));
        }
        let (Some(_), Some(license_id)) =
            (identity.active_paid_addon(), identity.license_id.as_deref())
        else {
            return Err(budget_refusal(&no_budget, BUDGET_EXHAUSTED));
        };
        // Just before billing is asked, so never later than billing's own start of the hold.
        let reserved_at = tokio::time::Instant::now();
        let call = state
            .paid_calls()
            .enter(license_id, reserved_at)
            .map_err(too_many_paid_calls)?;
        let mut unused = unused_reserve(state, headers, license_id, tenant, request, hops);
        let (admitted, admission) = tokio::sync::oneshot::channel();
        let (owned, tenant, license_id) = (state.clone(), tenant.to_owned(), license_id.to_owned());
        // Of its own, so that a caller who leaves now does not take the answer along: billing may
        // hold the tokens already, and only the answer names them.
        state.stream_tasks().spawn(async move {
            let scope = crate::billing::PaidScope {
                scope: crate::billing::PAID_ONLY_SCOPE,
                license_id: &license_id,
            };
            let budget = &owned.deps().budget;
            let gate = budget.reserve_paid(&tenant, estimated, scope).await;
            let result = if gate.reason == crate::billing::GateReason::Ok {
                if let Some(event) = &mut unused {
                    event.reservation_id.clone_from(&gate.reservation_id);
                }
                Ok(Hold {
                    budget_scope: Some(crate::billing::PAID_ONLY_SCOPE),
                    call: Some(Arc::new(PaidHold {
                        call,
                        unused: Mutex::new(unused.filter(|_| gate.reservation_id.is_some())),
                        state: owned.clone(),
                    })),
                    reservation_id: gate.reservation_id,
                    estimate: Arc::new(std::sync::atomic::AtomicBool::new(false)),
                })
            } else {
                Err(gate)
            };
            let _ = admitted.send(result);
        });
        return admission
            .await
            .unwrap_or(Err(no_budget))
            .map_err(|gate| budget_refusal(&gate, BUDGET_EXHAUSTED));
    }
    let gate = state.deps().budget.reserve(tenant, estimated).await;
    if state.config().budget_gate_mode == GateMode::Enforce && gate.reason.deniable() {
        return Err(budget_refusal(&gate, BUDGET_EXHAUSTED));
    }
    Ok(Hold {
        reservation_id: gate.reservation_id,
        budget_scope: None,
        call: None,
        estimate: Arc::new(std::sync::atomic::AtomicBool::new(false)),
    })
}

const BUDGET_EXHAUSTED: &str = "token budget exhausted for this tenant; the request was refused \
                                before any provider was called";
/// The classification of a paid call refused for the number its licence has open.
const TOO_MANY_PAID_CALLS: &str = "too_many_paid_calls";
const OTHER_TENANT_REFUSED: &str = "X-Effective-Tenant-Id names another tenant, and a paid call \
                                    can only spend the paid-only add-on of the licence's own \
                                    tenant; the request was refused before any provider was called";

fn too_many_paid_calls(retry_after: u64) -> Refusal {
    Refusal::detail(
        StatusCode::TOO_MANY_REQUESTS,
        format!(
            "this licence already has {CALLS_PER_LICENCE} paid calls open, counting those whose \
             caller left; the request was refused before any provider was called, try again when \
             one of them has ended"
        ),
        TOO_MANY_PAID_CALLS,
    )
    .with_retry_after(retry_after)
}

/// Count a call that admission refused. Too many open calls is a reason of its own: nothing is
/// wrong with the budget.
fn record_admission_refusal(path: &'static str, refusal: &Refusal, elapsed: Duration) {
    let (reason, outcome) = if refusal.classification() == Some(TOO_MANY_PAID_CALLS) {
        ("paid_limit", "paid_limit_refused")
    } else {
        ("budget", "budget_refused")
    };
    crate::metrics::record_unrouted(reason);
    crate::metrics::record_router_pre_dispatch(path, outcome, elapsed);
}

/// The record of a paid call that is about to be dispatched.
fn paid_progress(hold: &Hold) -> watch::Sender<Progress> {
    let mut progress = Progress::default();
    progress.attempts_end = hold.call.as_ref().map(|call| call.attempts_end());
    watch::Sender::new(progress)
}

/// The measured 429 body: FastAPI wraps the detail, and the detail carries the numbers so the
/// caller can see how far over its cap it is rather than having to ask an operator.
fn budget_refusal(decision: &crate::billing::GateDecision, message: &str) -> Refusal {
    Refusal {
        status: StatusCode::TOO_MANY_REQUESTS,
        body: serde_json::json!({
            "detail": {
                "error": {
                    "message": message,
                    "type": "budget_exceeded",
                    "reason": decision.reason.as_str(),
                    "remaining_tokens": decision.remaining_tokens,
                    "cap_tokens": decision.cap_tokens,
                }
            }
        }),
        headers: vec![("X-IR-Error-Classification", "budget_exceeded".to_owned())],
    }
}

/// The tier a vendor model name means for this caller, or `None` to leave the name alone.
///
/// A tenant whose own policy names that very model bought it with its own credential: rewriting it
/// would send the tenant to the platform's provider instead.
async fn requested_tier(
    state: &AppState,
    (identity, effective): &(CallerIdentity, EffectiveTenant),
    model: &str,
) -> Option<&'static str> {
    let tier = crate::tiers::canonical(model, &state.router().catalog())?;
    if state.config().policy_mode == PolicyMode::On
        && let Some(tenant) = effective.tenant_id.as_deref()
        && !auth::has_commercial_access(
            &state.config().commercial_platform_tenant_ids,
            identity,
            Some(tenant),
        )
        && let Some(active) = state.deps().policy.get_active(tenant).await
        && active.names_model(model)
    {
        return None;
    }
    Some(tier)
}

/// The tenant's active policy, if one applies to this request.
///
/// A policy applies only when `POLICY_MODE=on`, the caller is not a PROVEN platform tenant, and
/// the tenant actually has one. An asserted platform id is a customer: its policy applies.
async fn tenant_policy(
    state: &AppState,
    identity: &CallerIdentity,
    effective: &EffectiveTenant,
    request: &ChatCompletionRequest,
    x_provider: Option<&str>,
) -> Result<Option<PolicyDecision>, Refusal> {
    if state.config().policy_mode != PolicyMode::On {
        return Ok(None);
    }
    let Some(tenant) = effective.tenant_id.as_deref() else {
        return Ok(None);
    };
    if auth::has_commercial_access(
        &state.config().commercial_platform_tenant_ids,
        identity,
        Some(tenant),
    ) {
        return Ok(None);
    }
    let Some(active) = state.deps().policy.get_active(tenant).await else {
        return Ok(None);
    };
    if active.requires_proven_tenant() && !auth::proven_tenant(identity, tenant) {
        let mut refusal = Refusal::detail(
            StatusCode::UNAUTHORIZED,
            TENANT_NOT_PROVEN,
            "tenant_not_proven",
        );
        refusal
            .headers
            .push(("WWW-Authenticate", "Bearer".to_owned()));
        return Err(refusal);
    }
    let model_explicit = request.model != policy::DEFAULT_MODEL;
    // The route hint is record-only (#2842): a policy tenant resolves strictly by its requested
    // model/tier, never by prompt-length hint tier-small.
    let resolved = policy::resolve(&active.doc, &request.model, model_explicit, x_provider);
    match resolved {
        Some(hops) => Ok(Some(PolicyDecision {
            hops,
            version: active.version,
            llm_setup: active.llm_setup(),
        })),
        None => Err(Refusal::detail(
            StatusCode::BAD_REQUEST,
            CUSTOMER_UNAVAILABLE,
            "outside_policy",
        )),
    }
}

/// Read an attribution header. Absent, non-UTF-8 and blank all mean "the caller sent none" — the
/// ledger distinguishes that from an empty value, and a bad header never fails the request.
fn attribution(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

/// The caller's `X-Project-Id`, when it is a UUID. Absent, non-UTF-8 and blank all mean "the caller
/// sent none", and a present value that is not a UUID means the same thing — a bad header never
/// fails a request. The admission metric records which of the three happened; the ledger stores
/// only a real identifier.
fn project_id(headers: &HeaderMap) -> Option<String> {
    let value = attribution(headers, "x-project-id")?;
    uuid::Uuid::parse_str(&value).ok().map(|_| value)
}

/// The actor to stamp on a cost event: the caller's `X-Actor-Id` when it is a UUID, else the
/// service's own subject (`SERVICE_ACTOR_ID`).
///
/// A call no human made belongs to the calling service, which is what the billing attribution
/// rule means by `actor_id` and what its triage instructs (`printenv SERVICE_ACTOR_ID` in the
/// emitter pod). This is the estate-wide convention; the Python reference instead classified the
/// introspected licence holder as `tenant`/`member` and never defaulted a person. That
/// classification is not ported here because the Rust introspection client does not parse the
/// subject kind — the explicit env value is the port's equivalent and is set on the Deployment.
///
/// Absent, blank, non-UTF-8 and non-UUID header values all mean "no actor was sent": a bad header
/// never fails a request, and an unset service id leaves the field empty rather than invented.
fn actor_id(headers: &HeaderMap, service_actor: Option<&str>) -> Option<String> {
    let sent =
        attribution(headers, "x-actor-id").filter(|value| uuid::Uuid::parse_str(value).is_ok());
    sent.or_else(|| {
        service_actor
            .map(str::trim)
            .filter(|value| uuid::Uuid::parse_str(value).is_ok())
            .map(str::to_owned)
    })
}

/// Add the attribution headers and the policy hop to a call context. Shared by the
/// non-streaming and the streaming write paths so the two rows cannot drift.
fn attributed(
    context: CallContext,
    headers: &HeaderMap,
    decision: Option<&PolicyDecision>,
    served_hop: Option<&ServedHop>,
) -> CallContext {
    CallContext {
        correlation_id: attribution(headers, "x-correlation-id"),
        worker_name: attribution(headers, "x-worker-name"),
        app_id: attribution(headers, "x-app-id"),
        stage: attribution(headers, "x-stage"),
        trace_id: attribution(headers, "x-aa-trace-id"),
        card_id: attribution(headers, "x-aa-card-id"),
        project_id: project_id(headers),
        parent_execution_id: attribution(headers, "x-aa-parent-exec"),
        // Only a policy-routed request carries these; a global-routed one leaves them null.
        policy_version: decision.map(|decision| decision.version),
        // A served BYO/tenant hop is BYO setup even when the policy's `setup` is `local` (a
        // mixed policy failing over from a platform hop to a BYO credential).
        llm_setup: decision.map(|decision| {
            if served_hop.is_some_and(|hop| hop.key_owner == "tenant") {
                3
            } else {
                decision.llm_setup
            }
        }),
        hop_index: served_hop.map(|hop| hop.index),
        hop_reason: served_hop.map(|hop| hop.reason.to_owned()),
        key_owner: served_hop.map(|hop| hop.key_owner.to_owned()),
        credential_id: served_hop
            .and_then(|hop| hop.credential_id)
            .map(|id| id.to_string()),
        chain_id: match (&context.chain_id, decision) {
            (Some(existing), _) => Some(existing.clone()),
            (None, Some(_)) => Some(uuid::Uuid::now_v7().to_string()),
            (None, None) => None,
        },
        ..context
    }
}

/// The reference's `capture_allowed`: `X-Capture: full` is honoured only when `X-App-Id` is on
/// `INFERENCE_CAPTURE_ALLOWED_CALLERS`. Every identity header here is caller-asserted, which is
/// exactly why the allowlist — not the header alone — is the gate. A refused request is served
/// normally and stores hashes only.
fn capture_allowed(headers: &HeaderMap, allowlist: &[String]) -> bool {
    let requested = headers
        .get("x-capture")
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.trim().eq_ignore_ascii_case("full"));
    if !requested {
        return false;
    }
    let app_id = headers
        .get("x-app-id")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("")
        .trim();
    !app_id.is_empty() && allowlist.iter().any(|caller| caller.trim() == app_id)
}

/// The streaming path's inline ledger write: the stream finalisers stay awaited inline and use the
/// same helper the background writer calls with its own cloned pool.
async fn write_ledger(state: &AppState, row: &LedgerRow) {
    write_queue::write_ledger(state.deps().ledger.as_ref(), row).await;
}

/// One ledger row for the served attempt, and one cost event per attempt.
///
/// The row and every `CostEvent` are built on the request path exactly as before. With a
/// background writer installed, ONE bounded job carrying the row and the events in attempt order
/// is enqueued with `try_send`; the response does not await the INSERT or the cost XADD. A full
/// or closed queue drops the telemetry without failing inference and books `backpressure`. When
/// no writer is installed (unit and integration tests), the original inline awaits are kept.
#[allow(clippy::too_many_arguments)] // the call's whole final state
async fn record(
    state: &AppState,
    context: CallContext,
    headers: &HeaderMap,
    request: &ChatCompletionRequest,
    outcome: &CompletionOutcome,
    decision: Option<&PolicyDecision>,
    hold: &Hold,
) {
    let served_hop = outcome.served_hop.as_ref();
    let mut context = attributed(context, headers, decision, served_hop);
    if context.credential_id.is_none() {
        context.credential_id = outcome
            .attempts
            .last()
            .and_then(|attempt| attempt.credential_id)
            .map(|id| id.to_string());
    }
    context.capture_full =
        capture_allowed(headers, &state.config().inference_capture_allowed_callers);

    let served = outcome.response.as_ref().ok();
    // The served row is the answer the caller actually received: the LAST attempt, whatever its
    // outcome. A blank 200 (a ground-truth provider, or before the retry lands) is still a call the
    // caller saw; the attempt's `outcome` feeds the metric and the retry decision, not this
    // selection.
    let served_attempt = served.and(outcome.attempts.last());

    let row = if let (Some(response), Some(attempt)) = (served, served_attempt) {
        Some(LedgerRow::served(
            &context,
            request,
            response,
            attempt.bodies.as_ref(),
            attempt.latency.as_millis() as i64,
        ))
    } else if let Err(refusal) = &outcome.response {
        // A request that reached a provider is a call the estate paid for, even when the answer is
        // refused — the reference records it (measured 2026-11-15 from the contract oracle: the
        // second-blank refusal lands a row with status '502' and no response columns). A refusal
        // taken BEFORE dispatch — policy, budget, auth, validation — has no attempt and writes
        // none, so the row is gated on the attempts rather than on the outcome alone.
        if !outcome.attempts.is_empty() {
            let latency_ms: i64 = outcome
                .attempts
                .iter()
                .map(|attempt| attempt.latency.as_millis() as i64)
                .sum();
            Some(LedgerRow::refused(
                &context,
                request,
                &refused_status(hold, &outcome.attempts, refusal.status),
                latency_ms,
            ))
        } else {
            None
        }
    } else {
        None
    };

    let caller = crate::metrics::caller_label(context.app_id.as_deref());
    if let Some(writer) = state.deps().writer.as_ref() {
        // A refusal taken before dispatch has no attempt and therefore no cost event (the contract
        // is one event per ATTEMPT); it would otherwise be invisible, so it is counted by reason.
        if outcome.attempts.is_empty() {
            crate::metrics::record_unrouted("route");
        }
        let mut events = Vec::with_capacity(outcome.attempts.len());
        for (index, attempt) in outcome.attempts.iter().enumerate() {
            crate::metrics::record_attempt(
                &attempt.provider,
                attempt.path,
                attempt.outcome,
                &caller,
                attempt.latency,
                attempt_reason(attempt.outcome, attempt),
            );
            events.push(cost_event(
                &context,
                request,
                attempt,
                settled_usage(request, hold, attempt).as_ref(),
                index > 0,
                hold,
                state.router().catalog().provider(&attempt.provider),
            ));
        }
        let job = TelemetryJob { row, events };
        if !job.is_empty() {
            let _ = writer.try_enqueue(job);
        }
    } else {
        if let Some(row) = &row {
            write_ledger(state, row).await;
        }
        // A refusal taken before dispatch has no attempt and therefore no cost event (the contract
        // is one event per ATTEMPT); it would otherwise be invisible, so it is counted by reason.
        if outcome.attempts.is_empty() {
            crate::metrics::record_unrouted("route");
        }
        for (index, attempt) in outcome.attempts.iter().enumerate() {
            crate::metrics::record_attempt(
                &attempt.provider,
                attempt.path,
                attempt.outcome,
                &caller,
                attempt.latency,
                attempt_reason(attempt.outcome, attempt),
            );
            let event = cost_event(
                &context,
                request,
                attempt,
                settled_usage(request, hold, attempt).as_ref(),
                index > 0,
                hold,
                state.router().catalog().provider(&attempt.provider),
            );
            emit_cost(state, &event).await;
        }
    }
}

/// The `provider_errors_total` reason for one attempt.
///
/// Only two populations carry one: a failed attempt (its classification) and a completed-but-blank
/// one (`upstream_empty_response`). `empty_result` is an observation, not an error — it deliberately
/// books nothing, so it cannot be paged on as a failure.
fn attempt_reason(outcome: &str, attempt: &ProviderAttempt) -> Option<&'static str> {
    match outcome {
        OUTCOME_EMPTY => Some("upstream_empty_response"),
        OUTCOME_ERROR => attempt
            .failure
            .as_ref()
            .map(|failure| failure.classification),
        _ => None,
    }
}

/// The streaming path's inline cost emit: the stream finalisers stay awaited inline and share the
/// exact pre-check/XADD/token ordering through [`write_queue::emit_cost`].
async fn emit_cost(state: &AppState, event: &CostEvent) {
    write_queue::emit_cost(&state.deps().cost, event).await;
}

/// The terminal outcome of a streamed attempt, as the reference's `_record_stream_attempt`
/// computes it.
///
/// A stream that never reached `[DONE]` — client disconnect or an upstream error mid-stream — is
/// `aborted`: we do not know what it would have produced, so counting it `empty` would let a
/// flaky caller manufacture the signal the empty-completion alert exists to detect. Only a
/// completed stream is classified, and a tool-call reply is a complete answer with no text.
fn stream_outcome(status: &'static str, capture: &StreamCapture) -> &'static str {
    if status != STREAM_COMPLETED {
        return OUTCOME_ABORTED;
    }
    match crate::empty::text_reason(capture.content(), capture.saw_tool_call()) {
        Some(crate::empty::EmptyReason::EmptyResult) => OUTCOME_EMPTY_RESULT,
        Some(crate::empty::EmptyReason::Blank) => OUTCOME_EMPTY,
        None => OUTCOME_OK,
    }
}

/// The reference's `calculate_cost`: tokens × the per-million catalog price ÷ 10^6, rendered at
/// the fixed 8 decimals the cost event carries (`metering.py:411-429`). A provider the catalog
/// does not know prices at zero, and negative token counts never price negative — the reference's
/// `max(0.0, …)` clamp.
///
/// `cached_tokens` is the part of `input_tokens` the provider served from its prompt cache, priced
/// at the entry's cached rate when it declares one.
fn cost_usd(
    input_tokens: i64,
    cached_tokens: i64,
    output_tokens: i64,
    entry: Option<&crate::catalog::ProviderEntry>,
) -> String {
    let Some(entry) = entry else {
        return ZERO_COST_USD.to_owned();
    };
    let input_tokens = input_tokens.max(0) as f64;
    let output_tokens = output_tokens.max(0) as f64;
    let cached_tokens = (cached_tokens.max(0) as f64).min(input_tokens);
    let cached_price = entry
        .cost_cached_input_per_1m
        .unwrap_or(entry.cost_input_per_1m);
    let usd = ((input_tokens - cached_tokens) * entry.cost_input_per_1m
        + cached_tokens * cached_price
        + output_tokens * entry.cost_output_per_1m)
        / 1_000_000.0;
    format!("{:.8}", usd.max(0.0))
}

fn cost_event(
    context: &CallContext,
    request: &ChatCompletionRequest,
    attempt: &ProviderAttempt,
    usage: Option<&Usage>,
    fallback_used: bool,
    hold: &Hold,
    catalog_entry: Option<&crate::catalog::ProviderEntry>,
) -> CostEvent {
    // Tokens are per ATTEMPT, never the served response's: every attempt spends its own tokens,
    // and a failed attempt (no usage) must bill zero rather than inherit the served usage.
    let input_tokens = usage.map_or(0, |usage| usage.prompt_tokens);
    let output_tokens = usage.map_or(0, |usage| usage.completion_tokens);
    CostEvent {
        tenant_id: context.tenant_id.clone(),
        license_id: context.license_id.clone(),
        correlation_id: context.correlation_id.clone(),
        stage: context.stage.clone(),
        worker_name: context.worker_name.clone(),
        service_key: crate::SERVICE_NAME.to_owned(),
        cost_source: crate::SERVICE_NAME.to_owned(),
        provider: attempt.provider.clone(),
        model: crate::routing::requested_identifier(&request.model),
        served_model: attempt.served_model.clone(),
        input_tokens,
        output_tokens,
        cache_creation_input_tokens: usage.map_or(0, |usage| usage.cache_creation_input_tokens),
        cache_read_input_tokens: usage.map_or(0, |usage| usage.cache_read_input_tokens),
        cost_usd: cost_usd(
            input_tokens,
            usage.map_or(0, |usage| usage.cache_read_input_tokens),
            output_tokens,
            catalog_entry,
        ),
        latency_ms: attempt.latency.as_millis() as i64,
        schema_id: Some("default".to_owned()),
        fallback_used,
        provider_request_id: attempt.provider_request_id.clone(),
        usage_extra: Some(render_usage_extra(context, attempt, usage)),
        // Billing releases a reservation only by its handle; naming it is what stops a
        // settlement draining another caller's hold.
        reservation_id: hold.settle(),
        budget_scope: hold.budget_scope.map(str::to_owned),
        project_id: context.project_id.clone(),
        app_id: context.app_id.clone(),
        actor_id: context.actor_id.clone(),
        card_id: context.card_id.clone(),
        execution_id: context.parent_execution_id.clone(),
        delegated_by: context.delegated_by.clone(),
        ..CostEvent::default()
    }
}

/// Render `usage_extra`. Non-policy calls keep the provider's own usage map; a policy-routed
/// call also carries the policy attribution fields the cost contract names.
fn render_usage_extra(
    context: &CallContext,
    attempt: &ProviderAttempt,
    usage: Option<&Usage>,
) -> String {
    let mut map = serde_json::Map::new();
    if let Some(extra) = usage.and_then(|usage| usage.usage_extra.as_ref()) {
        for (key, value) in extra {
            map.insert(key.clone(), serde_json::json!(value));
        }
    }
    if let Some(version) = context.policy_version {
        let key_owner = if attempt.credential_id.is_some() {
            "tenant".to_owned()
        } else if context.key_owner.as_deref() == Some("owner") {
            "owner".to_owned()
        } else {
            "platform".to_owned()
        };
        // A BYO/tenant attempt always records setup 3; a non-BYO attempt inside a policy served
        // by a BYO hop (a mixed setup=local policy) belongs to the local setup, not 3.
        let setup = if key_owner == "tenant" {
            3
        } else if context.llm_setup == Some(3) {
            1
        } else {
            context.llm_setup.unwrap_or(1)
        };
        map.insert("setup".to_owned(), serde_json::json!(setup));
        map.insert("key_owner".to_owned(), serde_json::json!(key_owner));
        map.insert(
            "byo".to_owned(),
            serde_json::json!(if key_owner == "tenant" { 1 } else { 0 }),
        );
        map.insert("policy_version".to_owned(), serde_json::json!(version));
        // Each attempt carries its own policy hop; the served hop in `context` is only a fallback
        // for callers that do not set per-attempt attribution (non-policy paths never reach here).
        map.insert(
            "hop_index".to_owned(),
            serde_json::json!(attempt.hop_index.or(context.hop_index).unwrap_or(0)),
        );
        map.insert(
            "hop_reason".to_owned(),
            serde_json::json!(
                attempt
                    .hop_reason
                    .map(str::to_owned)
                    .or_else(|| context.hop_reason.clone())
                    .unwrap_or_else(|| "first".to_owned())
            ),
        );
        map.insert(
            "provider_identity".to_owned(),
            serde_json::json!(attempt.provider),
        );
        if let Some(chain_id) = &context.chain_id {
            map.insert("chain_id".to_owned(), serde_json::json!(chain_id));
        }
    }
    serde_json::to_string(&serde_json::Value::Object(map)).unwrap_or_else(|_| "{}".to_owned())
}

// ── Laya quality sample capture ──────────────────────────────────────────────────────────────

/// The streaming path's owned sample context: the fields the stream finalisers copy onto a
/// detached `QualitySample` insert.
#[derive(Clone)]
struct StreamSampleContext {
    tenant_id: uuid::Uuid,
    traffic_class: crate::laya::TrafficClass,
    request_sha256: String,
    policy_version: Option<i64>,
    arm: crate::quality::QualityArm,
    small_provider: String,
    request_excerpt: Option<String>,
    laya_reason: &'static str,
    laya_decision: &'static str,
    truncated: bool,
}

fn laya_decision_label(route_small: bool) -> &'static str {
    if route_small {
        "route_small"
    } else {
        "stay_normal"
    }
}

fn millis_i32(duration: Duration) -> i32 {
    i32::try_from(duration.as_millis()).unwrap_or(i32::MAX)
}

fn tokens_i32(tokens: i64) -> i32 {
    i32::try_from(tokens).unwrap_or(if tokens < 0 { i32::MIN } else { i32::MAX })
}

fn truncate_response(text: &str) -> String {
    text.chars().take(8192).collect()
}

/// Spawn a detached quality-sample insert; errors are logged only and never touch the response.
fn spawn_quality_sample(state: &AppState, sample: crate::quality::QualitySample) {
    let Some(pool) = state.deps().ledger.clone() else {
        return;
    };
    tokio::spawn(async move {
        if let Err(error) = crate::quality::insert_quality_sample(&pool, &sample).await {
            tracing::warn!(error = %error, "laya quality sample insert failed");
        }
    });
}

fn content_text(content: &serde_json::Value) -> Option<String> {
    let text = match content {
        serde_json::Value::String(text) => text.clone(),
        serde_json::Value::Array(parts) => parts
            .iter()
            .filter_map(|part| part.get("text").and_then(serde_json::Value::as_str))
            .collect::<Vec<_>>()
            .join("\n"),
        _ => return None,
    };
    let trimmed = text.trim();
    (!trimmed.is_empty()).then(|| text.clone())
}

fn tool_calls_summary(tool_calls: &[crate::contract::schemas::ToolCall]) -> Option<String> {
    if tool_calls.is_empty() {
        return None;
    }
    let rendered = tool_calls
        .iter()
        .map(|call| format!("{}({})", call.function.name, call.function.arguments))
        .collect::<Vec<_>>()
        .join("; ");
    Some(format!("tool_calls: {rendered}"))
}

fn response_summary(
    content: Option<&str>,
    tool_calls: Option<&[crate::contract::schemas::ToolCall]>,
) -> Option<String> {
    if let Some(content) = content.filter(|text| !text.trim().is_empty()) {
        return Some(content.to_owned());
    }
    tool_calls.and_then(tool_calls_summary)
}

/// The provider that actually served a non-streaming outcome. Requires a successful, non-blank
/// response AND a provider that truly served it: an HTTP 200 blank from the small route keeps
/// `failure = None` (its outcome is `OUTCOME_EMPTY`), and if the fallback then fails nothing was
/// served, so no provider may be attributed.
fn served_provider_for_outcome(outcome: &CompletionOutcome) -> Option<String> {
    let response = outcome.response.as_ref().ok()?;
    if crate::empty::completion_reason(response).is_some() {
        return None;
    }
    if let Some(provider) = &response.served_provider {
        return Some(provider.clone());
    }
    outcome
        .attempts
        .iter()
        .rev()
        .find(|attempt| attempt.failure.is_none() && attempt.outcome == OUTCOME_OK)
        .map(|attempt| attempt.provider.clone())
}

/// A route_small decision is a candidate sample only when the small provider itself served it.
/// If the base provider served as a fallback the sample is control; if nothing served there is
/// no sample for either arm. Holdout is control when served; stay_normal/guards never reach this
/// helper (arm None).
fn final_quality_arm(
    planned: crate::quality::QualityArm,
    served_provider: Option<&str>,
    small_provider: &str,
) -> Option<crate::quality::QualityArm> {
    let served_provider = served_provider?;
    match planned {
        crate::quality::QualityArm::Control => Some(crate::quality::QualityArm::Control),
        crate::quality::QualityArm::Candidate if served_provider == small_provider => {
            Some(crate::quality::QualityArm::Candidate)
        }
        crate::quality::QualityArm::Candidate => Some(crate::quality::QualityArm::Control),
    }
}

/// Build the non-streaming quality sample from the gate evaluation and the dispatch outcome.
fn completion_quality_sample(
    tenant_id: uuid::Uuid,
    eval: &crate::laya_gate::GateEvaluation,
    outcome: &CompletionOutcome,
    started: Instant,
    request: &ChatCompletionRequest,
    small_provider: &str,
) -> Option<crate::quality::QualitySample> {
    let planned = eval.arm?;
    let served_provider = served_provider_for_outcome(outcome)?;
    let arm = final_quality_arm(planned, Some(served_provider.as_str()), small_provider)?;
    let attempt = outcome
        .attempts
        .iter()
        .rev()
        .find(|attempt| {
            attempt.failure.is_none() && attempt.provider.as_str() == served_provider.as_str()
        })
        .or_else(|| outcome.attempts.last());
    let mut sample = crate::quality::QualitySample::new(
        tenant_id,
        eval.traffic_class,
        eval.request_sha256.clone(),
        arm,
    );
    sample.policy_version = Some(eval.decision.policy_version);
    sample.provider = Some(served_provider);
    sample.model = attempt.and_then(|attempt| {
        attempt
            .served_model
            .clone()
            .or_else(|| attempt.model_override.clone())
    });
    sample.request_excerpt = crate::quality::request_excerpt(request);
    sample.latency_ms = Some(attempt.map_or_else(
        || millis_i32(started.elapsed()),
        |attempt| millis_i32(attempt.latency),
    ));
    sample.ttft_ms = None;
    let mut finish_reason: Option<String> = None;
    let mut has_tool_calls = false;
    let status = match &outcome.response {
        Ok(response) => {
            if let Some(choice) = response.choices.first() {
                finish_reason = Some(choice.finish_reason.clone());
                has_tool_calls = choice
                    .message
                    .tool_calls
                    .as_ref()
                    .is_some_and(|calls| !calls.is_empty());
                let content = content_text(&choice.message.content);
                sample.response_text =
                    response_summary(content.as_deref(), choice.message.tool_calls.as_deref())
                        .map(|text| truncate_response(&text));
            }
            sample.prompt_tokens = Some(tokens_i32(response.usage.prompt_tokens));
            sample.completion_tokens = Some(tokens_i32(response.usage.completion_tokens));
            200_u16
        }
        Err(refusal) => refusal.status.as_u16(),
    };
    sample.outcome_flags = serde_json::json!({
        "streamed": false,
        "status": status,
        "finish_reason": finish_reason,
        "has_tool_calls": has_tool_calls,
        "laya_reason": eval.decision.reason,
        "laya_decision": laya_decision_label(eval.decision.route_small),
        "truncated": eval.truncated,
    });
    Some(sample)
}

fn stream_served_provider(attempts: &[ProviderAttempt], capture: &StreamCapture) -> Option<String> {
    capture.served_provider.clone().or_else(|| {
        attempts
            .iter()
            .rev()
            .find(|attempt| attempt.failure.is_none() && attempt.outcome == OUTCOME_OK)
            .map(|attempt| attempt.provider.clone())
    })
}

/// Spawn the sample for a finished stream from its capture. Only a completed, non-blank stream
/// with a provider that truly served it can produce a quality sample; an aborted/blank stream or
/// a stream that never opened produces none.
fn spawn_stream_quality_sample(
    state: &AppState,
    context: StreamSampleContext,
    attempts: &[ProviderAttempt],
    capture: &StreamCapture,
    status: &'static str,
    started: Instant,
    ttft_ms: Option<i32>,
) {
    if stream_outcome(status, capture) != OUTCOME_OK {
        return;
    }
    let served_provider = stream_served_provider(attempts, capture);
    let Some(arm) = final_quality_arm(
        context.arm,
        served_provider.as_deref(),
        &context.small_provider,
    ) else {
        return;
    };
    let attempt = served_provider.as_deref().and_then(|served| {
        attempts
            .iter()
            .rev()
            .find(|attempt| attempt.failure.is_none() && attempt.provider.as_str() == served)
    });
    let mut sample = crate::quality::QualitySample::new(
        context.tenant_id,
        context.traffic_class,
        context.request_sha256,
        arm,
    );
    sample.policy_version = context.policy_version;
    sample.provider = served_provider;
    sample.model = capture
        .served_model
        .clone()
        .or_else(|| attempt.and_then(|attempt| attempt.model_override.clone()));
    sample.request_excerpt = context.request_excerpt;
    sample.response_text = capture
        .response_text_summary()
        .map(|text| truncate_response(&text));
    sample.prompt_tokens = capture
        .usage
        .as_ref()
        .map(|usage| tokens_i32(usage.prompt_tokens));
    sample.completion_tokens = capture
        .usage
        .as_ref()
        .map(|usage| tokens_i32(usage.completion_tokens));
    sample.ttft_ms = ttft_ms;
    sample.latency_ms = Some(millis_i32(started.elapsed()));
    sample.outcome_flags = serde_json::json!({
        "streamed": true,
        "status": status,
        "finish_reason": capture.finish_reason(),
        "has_tool_calls": capture.saw_tool_call(),
        "laya_reason": context.laya_reason,
        "laya_decision": context.laya_decision,
        "truncated": context.truncated,
    });
    spawn_quality_sample(state, sample);
}

/// The trailing fields a never-opened stream's ledger write needs, bundled to keep the helper
/// inside clippy's argument limit.
struct UnopenedStreamMeta {
    hold: Hold,
    started: Instant,
}

// ── streaming ─────────────────────────────────────────────────────────────────────────────────

/// The streamed completion path: policy, budget, dispatch, then an SSE body that relays every
/// chunk unchanged and books exactly one row when the stream ends (completed, upstream error or
/// client disconnect). A stream that never opens still books one row, with `stream_status` null
/// and the HTTP code as its status.
///
/// The head is flushed before the upstream's first chunk when the open takes longer than
/// `stream_headers_grace_ms`: a callers' first-byte budget must not be spent on a prefill.
/// Failures that arrive inside the grace keep their HTTP status, because the grace covers the
/// provider slot wait — a shed is still a 503, never a mid-stream surprise.
async fn stream_completion(
    state: AppState,
    headers: HeaderMap,
    request: ChatCompletionRequest,
    identity: CallerIdentity,
    effective: EffectiveTenant,
) -> Response {
    let started = Instant::now();
    let pre_dispatch_started = Instant::now();
    let x_provider = headers
        .get("x-provider")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let hint = crate::route_hint::compute(
        state.config().route_hint_mode,
        &request,
        state.config().route_hint_small_max_tokens,
    );
    // The Laya shadow is spawned, never awaited: a missing or failing classifier can only lose
    // an observation row, never change or delay this request.
    crate::laya::record_shadow(&state, effective.tenant_id.as_deref(), &request, hint);
    // The route hint is record-only (#2842); policy resolution never reads it.
    let decision = match tenant_policy(
        &state,
        &identity,
        &effective,
        &request,
        x_provider.as_deref(),
    )
    .await
    {
        Ok(decision) => decision,
        Err(refusal) => {
            crate::metrics::record_unrouted("policy");
            crate::metrics::record_router_pre_dispatch(
                "stream",
                "policy_refused",
                pre_dispatch_started.elapsed(),
            );
            refusal.log(&request.model, effective.tenant_id.as_deref(), None);
            return refusal.into_response();
        }
    };
    let hops = decision.as_ref().map(|decision| decision.hops.as_slice());
    let access = DispatchAccess::from_identity(&identity);
    if let Err(refusal) =
        state
            .router()
            .preflight_access(&request, x_provider.as_deref(), hops, access)
    {
        crate::metrics::record_unrouted("route");
        crate::metrics::record_router_pre_dispatch(
            "stream",
            "access_refused",
            pre_dispatch_started.elapsed(),
        );
        refusal.log(&request.model, effective.tenant_id.as_deref(), None);
        return refusal.into_response();
    }
    let tenant = effective.tenant_id.as_deref().unwrap_or_default();
    let hold = match admit_budget(&state, &headers, &identity, tenant, &request, hops).await {
        Ok(hold) => hold,
        Err(refusal) => {
            record_admission_refusal("stream", &refusal, pre_dispatch_started.elapsed());
            refusal.log(&request.model, effective.tenant_id.as_deref(), None);
            return refusal.into_response();
        }
    };
    crate::metrics::record_router_pre_dispatch(
        "stream",
        "admitted",
        pre_dispatch_started.elapsed(),
    );
    // The Laya binary gate runs before the open future is built; off/shadow policies never route
    // small and pass `None` to the router, leaving the normal route untouched.
    let laya_eval = crate::laya_gate::evaluate_gate(
        &state,
        effective.tenant_id.as_deref(),
        &request,
        x_provider.as_deref(),
        decision.is_some(),
    )
    .await;
    let laya_route = laya_eval.as_ref().and_then(|eval| {
        eval.decision.route_small.then(|| LayaSmallRoute {
            provider: state.config().laya_small_provider.clone(),
            timeout: Duration::from_millis(state.config().laya_small_timeout_ms),
        })
    });
    // The sample context rides the stream to its finaliser; a detached insert is spawned there.
    let request_excerpt = crate::quality::request_excerpt(&request);
    let mut sample_context = None;
    if let Some(eval) = laya_eval.as_ref()
        && let Some(arm) = eval.arm
        && let Some(tenant_uuid) = effective
            .tenant_id
            .as_deref()
            .and_then(|id| uuid::Uuid::parse_str(id).ok())
        && state.deps().ledger.is_some()
        && crate::laya_gate::quality_selected(
            &eval.request_sha256,
            state.config().laya_quality_sample_percent,
        )
    {
        sample_context = Some(StreamSampleContext {
            tenant_id: tenant_uuid,
            traffic_class: eval.traffic_class,
            request_sha256: eval.request_sha256.clone(),
            policy_version: Some(eval.decision.policy_version),
            arm,
            small_provider: state.config().laya_small_provider.clone(),
            request_excerpt: request_excerpt.clone(),
            laya_reason: eval.decision.reason,
            laya_decision: laya_decision_label(eval.decision.route_small),
            truncated: eval.truncated,
        });
    }
    let progress = hold.call.is_some().then(|| paid_progress(&hold));
    let mut unopened = progress.clone().map(|progress| UnopenedPaidStream {
        call: PaidCall {
            state: state.clone(),
            context: stream_context(
                &state,
                &headers,
                &identity,
                &effective,
                decision.as_ref(),
                None,
                hint,
            ),
            request: request.clone(),
            x_provider: x_provider.clone(),
            hops: hops.map(<[ResolvedHop]>::to_vec),
            hold: hold.clone(),
            progress,
            started: Instant::now(),
        },
        headed: false,
        armed: true,
    });
    // Owned so the response body can keep waiting after the head has been sent.
    let open_router = state.router_shared();
    let open_request = request.clone();
    let open_hops = decision.as_ref().map(|decision| decision.hops.clone());
    let open_tenant = effective.tenant_id.clone();
    let open = async move {
        open_router
            .stream_with_laya_route(
                &open_request,
                x_provider.as_deref(),
                open_hops.as_deref(),
                access,
                open_tenant.as_deref(),
                laya_route.as_ref(),
            )
            .await
    };
    let mut open: BoxFuture<'static, StreamOutcome> = match progress.zip(hold.call.clone()) {
        Some((progress, call)) => Box::pin(async move {
            let mut outcome = provider::progress::record(progress, open).await;
            if outcome.stream.is_err() && call.out_of_time() {
                outcome.stream = Err(stopped_refusal(Stopped::OutOfTime));
            }
            outcome
        }),
        None => Box::pin(open),
    };

    let grace_ms = state.config().stream_headers_grace_ms;
    let opening = async {
        if grace_ms == 0 {
            Some(open.as_mut().await)
        } else {
            // The head goes out now; the open future stays alive in the body.
            tokio::time::timeout(Duration::from_millis(grace_ms), open.as_mut())
                .await
                .ok()
        }
    };
    let outcome = tokio::select! {
        biased;
        why = must_end(&hold) => return stopped_refusal(why).into_response(),
        outcome = opening => outcome,
    };

    match outcome {
        Some(outcome) => {
            disarm(&mut unopened);
            let context = stream_context(
                &state,
                &headers,
                &identity,
                &effective,
                decision.as_ref(),
                outcome.served_hop.as_ref(),
                hint,
            );
            match outcome.stream {
                Ok(served) => {
                    let paid = hold
                        .call
                        .as_ref()
                        .map(|_| [must_end(&hold), must_end(&hold)]);
                    let relay = RelayStream::new(
                        state,
                        context,
                        request,
                        outcome.attempts,
                        hold,
                        served,
                        started,
                    )
                    .with_sample(sample_context);
                    sse_response(stream_body(relay, paid))
                }
                Err(refusal) => {
                    refusal.log(
                        &request.model,
                        effective.tenant_id.as_deref(),
                        outcome.attempts.last(),
                    );
                    record_unopened_stream(
                        &state,
                        context,
                        &request,
                        &outcome.attempts,
                        refusal.status,
                        UnopenedStreamMeta { hold, started },
                    )
                    .await;
                    refusal.into_response()
                }
            }
        }
        None => {
            let ticker =
                tokio::time::interval(Duration::from_millis(state.config().stream_keepalive_ms));
            let paid = hold
                .call
                .as_ref()
                .map(|_| [must_end(&hold), must_end(&hold)]);
            if let Some(unopened) = &mut unopened {
                unopened.headed = true;
            }
            let body = GracefulStream {
                state,
                headers,
                request,
                identity,
                effective,
                decision,
                hint,
                hold,
                started,
                open,
                ticker,
                sample: sample_context,
                unopened,
                stage: Stage::Pending,
            };
            sse_response(stream_body(body, paid))
        }
    }
}

/// Resolves when this call must end whoever waits for it. A call on the shared budget never has to.
fn must_end(hold: &Hold) -> BoxFuture<'static, Stopped> {
    match &hold.call {
        Some(call) => Box::pin(call.must_end()),
        None => Box::pin(std::future::pending()),
    }
}

/// What a paid call that ended without its answer is refused with. Nobody reads the one for a
/// caller that left; its status goes into the ledger row.
fn stopped_refusal(why: Stopped) -> Refusal {
    match why {
        Stopped::RouterStops => Refusal::detail(
            StatusCode::SERVICE_UNAVAILABLE,
            "the router is shutting down before the answer was complete",
            "router_shutdown",
        ),
        Stopped::CallerLeft => Refusal::detail(
            StatusCode::from_u16(499).expect("a valid status"),
            "the caller left before the answer was complete",
            "caller_left",
        ),
        Stopped::OutOfTime => Refusal::detail(
            StatusCode::GATEWAY_TIMEOUT,
            "the paid call took longer than the router allows one to take, counting every provider \
             it was sent to; ask for a shorter answer",
            "paid_call_out_of_time",
        ),
    }
}

/// The response body of a stream. A paid one ends when `must_end` resolves.
fn stream_body<S>(inner: S, must_end: Option<[BoxFuture<'static, Stopped>; 2]>) -> Body
where
    S: Stream<Item = Result<Bytes, Infallible>> + Send + Unpin + 'static,
{
    match must_end {
        Some(must_end) => Body::from_stream(PaidBody::new(inner, must_end)),
        None => Body::from_stream(inner),
    }
}

/// A paid stream that is cut off with an error frame when it must end. No `[DONE]` follows,
/// because the answer is not complete. Dropping the inner stream books it. A task of its own does
/// that, because a body whose client stopped reading is never polled.
struct PaidBody<S> {
    /// The stream, or why it ended.
    open: Arc<Mutex<Result<S, Stopped>>>,
    must_end: BoxFuture<'static, Stopped>,
    closer: tokio::task::JoinHandle<()>,
    done: bool,
}

impl<S: Send + 'static> PaidBody<S> {
    fn new(inner: S, [must_end, ends]: [BoxFuture<'static, Stopped>; 2]) -> Self {
        let open = Arc::new(Mutex::new(Ok(inner)));
        let shared = Arc::clone(&open);
        let closer = tokio::spawn(async move {
            let why = ends.await;
            end(&shared, why);
        });
        Self {
            open,
            must_end,
            closer,
            done: false,
        }
    }
}

/// Drop the stream under its lock, so that whoever comes second finds it booked.
fn end<S>(open: &Mutex<Result<S, Stopped>>, why: Stopped) {
    if let Ok(mut open) = open.lock()
        && open.is_ok()
    {
        *open = Err(why);
    }
}

impl<S> Stream for PaidBody<S>
where
    S: Stream<Item = Result<Bytes, Infallible>> + Unpin,
{
    type Item = Result<Bytes, Infallible>;

    fn poll_next(self: Pin<&mut Self>, cx: &mut TaskContext<'_>) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();
        if this.done {
            return Poll::Ready(None);
        }
        if let Poll::Ready(why) = this.must_end.as_mut().poll(cx) {
            end(&this.open, why);
        }
        let why = match &mut *this.open.lock().expect("paid stream lock") {
            Ok(inner) => return Pin::new(inner).poll_next(cx),
            Err(why) => *why,
        };
        this.done = true;
        Poll::Ready(Some(Ok(stream_error_frame(&stopped_refusal(why)))))
    }
}

impl<S> Drop for PaidBody<S> {
    fn drop(&mut self) {
        end(&self.open, Stopped::CallerLeft);
        self.closer.abort();
    }
}

/// A legal SSE comment: parsers ignore it, but it is a body byte, so the caller's idle watchdog
/// and every proxy between here and it see progress while the upstream is still prefilling.
const SSE_KEEPALIVE: &[u8] = b": keepalive\n\n";

fn sse_response(body: Body) -> Response {
    Response::builder()
        .status(StatusCode::OK)
        .header("content-type", "text/event-stream; charset=utf-8")
        .header("cache-control", "no-cache")
        .header("connection", "keep-alive")
        .header("x-accel-buffering", "no")
        .body(body)
        .expect("a static response head is valid")
}

fn stream_context(
    state: &AppState,
    headers: &HeaderMap,
    identity: &CallerIdentity,
    effective: &EffectiveTenant,
    decision: Option<&PolicyDecision>,
    served_hop: Option<&ServedHop>,
    hint: Option<crate::route_hint::RouteHint>,
) -> CallContext {
    attributed(
        CallContext {
            tenant_id: effective.tenant_id.clone(),
            license_id: identity.license_id.clone(),
            delegated_by: effective.delegated_by.clone(),
            actor_id: actor_id(headers, state.config().service_actor_id.as_deref()),
            route_hint: hint.map(|hint| hint.tier.to_owned()),
            route_hint_reason: hint.map(|hint| hint.reason.to_owned()),
            ..CallContext::default()
        },
        headers,
        decision,
        served_hop,
    )
}

/// The body of a stream whose head went out before the upstream opened. It yields keepalives
/// while the open is pending, then relays everything exactly as the buffered path does. An open
/// that fails after the head becomes an OpenAI-style `{"error": …}` frame plus `[DONE]`, with the
/// same never-opened ledger row the buffered path writes (the refusal's HTTP code is the row's
/// status even though the client already has a 200).
struct GracefulStream {
    state: AppState,
    headers: HeaderMap,
    request: ChatCompletionRequest,
    identity: CallerIdentity,
    effective: EffectiveTenant,
    decision: Option<PolicyDecision>,
    hint: Option<crate::route_hint::RouteHint>,
    hold: Hold,
    started: Instant,
    open: BoxFuture<'static, StreamOutcome>,
    ticker: tokio::time::Interval,
    sample: Option<StreamSampleContext>,
    unopened: Option<UnopenedPaidStream>,
    stage: Stage,
}

/// What booking a paid stream takes when it ends before dispatch reported an attempt.
#[derive(Clone)]
struct PaidCall {
    state: AppState,
    context: CallContext,
    request: ChatCompletionRequest,
    x_provider: Option<String>,
    hops: Option<Vec<ResolvedHop>>,
    hold: Hold,
    progress: watch::Sender<Progress>,
    started: Instant,
}

/// The attempts of a paid call that ended before dispatch could report them: every one that ended,
/// then the one under way. That one is chargeable unless it was still waiting for a slot.
fn stopped_attempts(
    state: &AppState,
    request: &ChatCompletionRequest,
    x_provider: Option<&str>,
    hops: Option<&[ResolvedHop]>,
    progress: &watch::Sender<Progress>,
    started: Instant,
) -> Vec<ProviderAttempt> {
    let progress = progress.borrow().clone();
    let mut attempts = progress.finished;
    if attempts.is_empty() || progress.provider.is_some() {
        let pending = state.router().pending_attempt(
            request,
            x_provider,
            hops,
            progress.provider.as_deref(),
            progress.hop,
            started.elapsed(),
        );
        attempts.extend(pending.map(|attempt| ProviderAttempt {
            chargeable: progress.contacted,
            ..attempt
        }));
    }
    attempts
}

/// Books a paid stream that ends before the open resolves. Dropped while armed, it writes what a
/// stream that never opened writes, except the ledger row once the head went out: that one is
/// [`GracefulStream`]'s.
struct UnopenedPaidStream {
    call: PaidCall,
    headed: bool,
    armed: bool,
}

fn disarm(unopened: &mut Option<UnopenedPaidStream>) {
    if let Some(mut unopened) = unopened.take() {
        unopened.armed = false;
    }
}

impl Drop for UnopenedPaidStream {
    fn drop(&mut self) {
        if !self.armed {
            return;
        }
        let PaidCall {
            state,
            context,
            request,
            x_provider,
            hops,
            hold,
            progress,
            started,
        } = self.call.clone();
        let attempts = stopped_attempts(
            &state,
            &request,
            x_provider.as_deref(),
            hops.as_deref(),
            &progress,
            started,
        );
        let why = hold
            .call
            .as_ref()
            .map_or(Stopped::CallerLeft, |call| call.why_now());
        let headed = self.headed;
        if !self.call.state.stream_tasks().spawn(async move {
            if headed {
                book_failed_attempts(&state, &context, &request, &attempts, &hold).await;
            } else {
                record_unopened_stream(
                    &state,
                    context,
                    &request,
                    &attempts,
                    stopped_refusal(why).status,
                    UnopenedStreamMeta { hold, started },
                )
                .await;
            }
        }) {
            tracing::warn!("paid stream not booked: no runtime at disconnect");
        }
    }
}

/// The ledger status of a paid call that was not charged because its provider was overloaded,
/// whatever status the provider said it with.
const OVERLOADED_STATUS: &str = "529";

/// The ledger status of a refused call: what the caller got, or why a paid call was not charged.
fn refused_status(hold: &Hold, attempts: &[ProviderAttempt], status: StatusCode) -> String {
    let last = attempts.last().and_then(|attempt| attempt.failure.as_ref());
    // A fallback that already booked the estimate charged the call, so an overloaded last attempt
    // must not relabel the row as uncharged.
    let charged = attempts.iter().any(|attempt| {
        attempt.chargeable
            && !attempt
                .failure
                .as_ref()
                .is_some_and(|failure| failure.overloaded)
    });
    if hold.budget_scope.is_some() && last.is_some_and(|failure| failure.overloaded) && !charged {
        return OVERLOADED_STATUS.to_owned();
    }
    status.as_u16().to_string()
}

/// What one attempt is booked at. On the shared budget, and for a provider that reported its usage,
/// that is the attempt's own usage. A paid attempt without figures is an estimate when its provider
/// may charge for it, and nothing otherwise.
fn settled_usage(
    request: &ChatCompletionRequest,
    hold: &Hold,
    attempt: &ProviderAttempt,
) -> Option<Usage> {
    let reported = attempt
        .usage
        .as_ref()
        .is_some_and(|usage| usage.prompt_tokens != 0 || usage.completion_tokens != 0);
    if hold.budget_scope.is_some() && !reported && attempt.chargeable {
        if hold.claim_estimate() {
            return Some(estimated_usage(request, attempt.generated_chars));
        }
        // The call already booked its one estimate: this attempt adds nothing more, but it still
        // carries the reservation so billing can release the hold once.
        return Some(Usage::default());
    }
    attempt.usage.clone()
}

/// What a paid call is settled at when the provider never reported its usage: the
/// prompt as it was reserved, plus what was generated so far at the same four characters a token.
fn estimated_usage(request: &ChatCompletionRequest, generated_chars: i64) -> Usage {
    let prompt_tokens = estimate_tokens(request);
    let completion_tokens = (generated_chars + 3) / 4;
    Usage {
        prompt_tokens,
        completion_tokens,
        total_tokens: prompt_tokens + completion_tokens,
        usage_extra: Some([("estimated".to_owned(), 1)].into()),
        ..Usage::default()
    }
}

enum Stage {
    Pending,
    Open(Box<RelayStream>),
    Frames(VecDeque<Bytes>),
    Done,
}

impl Stream for GracefulStream {
    type Item = Result<Bytes, Infallible>;

    fn poll_next(self: Pin<&mut Self>, cx: &mut TaskContext<'_>) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();
        loop {
            match std::mem::replace(&mut this.stage, Stage::Done) {
                Stage::Done => return Poll::Ready(None),
                Stage::Frames(mut frames) => {
                    if let Some(frame) = frames.pop_front() {
                        this.stage = Stage::Frames(frames);
                        return Poll::Ready(Some(Ok(frame)));
                    }
                    return Poll::Ready(None);
                }
                Stage::Open(mut relay) => match Pin::new(relay.as_mut()).poll_next(cx) {
                    Poll::Ready(Some(item)) => {
                        this.stage = Stage::Open(relay);
                        return Poll::Ready(Some(item));
                    }
                    Poll::Ready(None) => return Poll::Ready(None),
                    Poll::Pending => {
                        this.stage = Stage::Open(relay);
                        return Poll::Pending;
                    }
                },
                Stage::Pending => {
                    if let Poll::Ready(outcome) = this.open.as_mut().poll(cx) {
                        open_graceful(this, outcome);
                        continue;
                    }
                    match this.ticker.poll_tick(cx) {
                        Poll::Ready(_) => {
                            this.stage = Stage::Pending;
                            return Poll::Ready(Some(Ok(Bytes::from_static(SSE_KEEPALIVE))));
                        }
                        Poll::Pending => {
                            this.stage = Stage::Pending;
                            return Poll::Pending;
                        }
                    }
                }
            }
        }
    }
}

/// The open resolved after the head was sent: hand over to the normal relay, or end the stream
/// with an error frame and the never-opened ledger row.
fn open_graceful(this: &mut GracefulStream, outcome: StreamOutcome) {
    disarm(&mut this.unopened);
    let context = stream_context(
        &this.state,
        &this.headers,
        &this.identity,
        &this.effective,
        this.decision.as_ref(),
        outcome.served_hop.as_ref(),
        this.hint,
    );
    match outcome.stream {
        Ok(served) => {
            let sample = this.sample.take();
            this.stage = Stage::Open(Box::new(
                RelayStream::new(
                    this.state.clone(),
                    context,
                    this.request.clone(),
                    outcome.attempts,
                    this.hold.clone(),
                    served,
                    this.started,
                )
                .with_sample(sample),
            ));
        }
        Err(refusal) => {
            let status = refusal.status;
            let attempts = outcome.attempts;
            let frame = stream_error_frame(&refusal);
            let tasks = this.state.stream_tasks();
            let state = this.state.clone();
            let request = this.request.clone();
            let hold = this.hold.clone();
            let started = this.started;
            if !tasks.spawn(async move {
                record_unopened_stream(
                    &state,
                    context,
                    &request,
                    &attempts,
                    status,
                    UnopenedStreamMeta { hold, started },
                )
                .await;
            }) {
                tracing::warn!("stream ledger write skipped: no runtime at open refusal");
            }
            this.stage = Stage::Frames(VecDeque::from([
                frame,
                Bytes::from_static(b"data: [DONE]\n\n"),
            ]));
        }
    }
}

/// An OpenAI-shaped error frame for a failure that happened after the head went out. A `detail`
/// refusal is wrapped; an OpenAI `error` refusal (a present, non-null JSON object) is sent as-is.
/// A non-object such as `{"error": null}` is not an OpenAI error envelope and is wrapped too.
pub fn stream_error_frame(refusal: &Refusal) -> Bytes {
    let payload = if refusal
        .body
        .get("error")
        .is_some_and(serde_json::Value::is_object)
    {
        refusal.body.clone()
    } else {
        serde_json::json!({
            "error": {
                "message": refusal
                    .body
                    .get("detail")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or("the upstream stream could not be opened"),
                "type": "upstream_error",
                "code": refusal.status.as_u16(),
            }
        })
    };
    Bytes::from(format!("data: {payload}\n\n"))
}

impl Drop for GracefulStream {
    fn drop(&mut self) {
        // A consumer that stops polling before the open is a disconnect, exactly as it is for
        // RelayStream; the row is written here because no stream was ever opened.
        if !matches!(self.stage, Stage::Pending) {
            return;
        }
        let tasks = self.state.stream_tasks();
        let context = stream_context(
            &self.state,
            &self.headers,
            &self.identity,
            &self.effective,
            self.decision.as_ref(),
            None,
            self.hint,
        );
        let state = self.state.clone();
        let request = self.request.clone();
        let hold = self.hold.clone();
        let started = self.started;
        let sample = self.sample.take();
        if !tasks.spawn(async move {
            finalise_stream(
                state,
                context,
                request,
                Vec::new(),
                hold,
                started,
                StreamCapture::default(),
                STREAM_CLIENT_DISCONNECT,
                None,
                sample,
            )
            .await;
        }) {
            tracing::warn!("stream ledger write skipped: no runtime at disconnect");
        }
    }
}

/// The SSE body: relays each chunk unchanged, stamps the terminal chunk's `served_provider`,
/// captures what was generated, and finalises the write once.
struct RelayStream {
    state: AppState,
    context: CallContext,
    request: ChatCompletionRequest,
    attempts: Option<Vec<ProviderAttempt>>,
    hold: Hold,
    first: Option<ChatCompletionChunk>,
    rest: ChunkStream,
    provider: String,
    capture: StreamCapture,
    started: Instant,
    /// Request-start to first-chunk latency, captured when the opened stream's first chunk was
    /// already in hand. `None` only for a stream that never opened.
    ttft_ms: Option<i32>,
    sample: Option<StreamSampleContext>,
    finished: bool,
    sent_done: bool,
}

impl RelayStream {
    fn new(
        state: AppState,
        context: CallContext,
        request: ChatCompletionRequest,
        attempts: Vec<ProviderAttempt>,
        hold: Hold,
        served: ServedStream,
        started: Instant,
    ) -> Self {
        // `served.first` was consumed by the open future, so the first chunk is available now:
        // the elapsed time from request start is this stream's time to first token.
        let ttft_ms = Some(millis_i32(started.elapsed()));
        Self {
            state,
            context,
            request,
            attempts: Some(attempts),
            hold,
            first: Some(served.first),
            rest: served.rest,
            provider: served.provider,
            capture: StreamCapture::default(),
            started,
            ttft_ms,
            sample: None,
            finished: false,
            sent_done: false,
        }
    }

    /// Attach the owned quality-sample context carried from the gate evaluation.
    fn with_sample(mut self, sample: Option<StreamSampleContext>) -> Self {
        self.sample = sample;
        self
    }

    /// Capture and serialise one relayed chunk. The `served_provider` stamp happens BEFORE both,
    /// because the client's frame and the row must agree on who served the call.
    fn emit(&mut self, mut chunk: ChatCompletionChunk) -> Bytes {
        if chunk.usage.is_some() {
            chunk.served_provider = Some(self.provider.clone());
        }
        self.capture.feed(&chunk);
        Bytes::from(chunk.to_sse())
    }

    /// Schedule the one write for this stream. Idempotent; the reference's `finalised` flag.
    fn finalise(&mut self, status: &'static str) {
        if self.finished {
            return;
        }
        self.finished = true;
        let Some(attempts) = self.attempts.take() else {
            return;
        };
        let tasks = self.state.stream_tasks();
        let state = self.state.clone();
        let context = self.context.clone();
        let request = self.request.clone();
        let hold = self.hold.clone();
        let started = self.started;
        let ttft_ms = self.ttft_ms;
        let sample = self.sample.take();
        let capture = std::mem::take(&mut self.capture);
        if !tasks.spawn(async move {
            finalise_stream(
                state, context, request, attempts, hold, started, capture, status, ttft_ms, sample,
            )
            .await;
        }) {
            tracing::warn!("stream ledger write skipped: no runtime at finalise");
        }
    }
}

impl Stream for RelayStream {
    type Item = Result<Bytes, Infallible>;

    fn poll_next(self: Pin<&mut Self>, cx: &mut TaskContext<'_>) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();
        if let Some(first) = this.first.take() {
            return Poll::Ready(Some(Ok(this.emit(first))));
        }
        if this.sent_done {
            return Poll::Ready(None);
        }
        let polled = this.rest.as_mut().poll_next(cx);
        match polled {
            Poll::Pending => Poll::Pending,
            Poll::Ready(Some(Ok(chunk))) => Poll::Ready(Some(Ok(this.emit(chunk)))),
            Poll::Ready(Some(Err(error))) => {
                // The capture records the hash of what did arrive and the row says
                // `upstream_error`. The caller is told too: without a frame, half an answer looks
                // like a whole one. No `[DONE]` follows, because the answer is not complete.
                // The provider's own words stay out: an error body can echo the token it refused.
                tracing::warn!(
                    classification = error.classification(),
                    "stream failed midway"
                );
                this.capture.mark_broken();
                this.capture.overloaded = error.overloaded()
                    && this.capture.generated_chars == 0
                    && this.capture.usage.is_none();
                this.sent_done = true;
                this.finalise(STREAM_UPSTREAM_ERROR);
                let out_of_time = this
                    .hold
                    .call
                    .as_ref()
                    .is_some_and(|call| call.out_of_time());
                let refusal = if out_of_time {
                    stopped_refusal(Stopped::OutOfTime)
                } else {
                    Refusal::detail(
                        StatusCode::BAD_GATEWAY,
                        "the provider failed before the answer was complete",
                        error.classification(),
                    )
                };
                Poll::Ready(Some(Ok(stream_error_frame(&refusal))))
            }
            Poll::Ready(None) => {
                // Set before the frame is yielded: reaching this line IS completion.
                this.sent_done = true;
                this.finalise(STREAM_COMPLETED);
                Poll::Ready(Some(Ok(Bytes::from_static(b"data: [DONE]\n\n"))))
            }
        }
    }
}

impl Drop for RelayStream {
    fn drop(&mut self) {
        // A consumer that stops polling is what "aborted" means.
        self.finalise(STREAM_CLIENT_DISCONNECT);
    }
}

/// The one write for a finished stream: the ledger row, then one cost event per attempt.
#[allow(clippy::too_many_arguments)] // the values are the stream's whole final state
async fn finalise_stream(
    state: AppState,
    mut context: CallContext,
    request: ChatCompletionRequest,
    attempts: Vec<ProviderAttempt>,
    hold: Hold,
    started: Instant,
    capture: StreamCapture,
    status: &'static str,
    ttft_ms: Option<i32>,
    sample: Option<StreamSampleContext>,
) {
    if context.credential_id.is_none() {
        context.credential_id = attempts
            .last()
            .and_then(|attempt| attempt.credential_id)
            .map(|id| id.to_string());
    }
    let latency = started.elapsed().as_millis() as i64;
    let response_sha256 = capture.response_sha256();
    let served_attempt = attempts
        .iter()
        .rposition(|attempt| attempt.failure.is_none());
    // A fallback attempt that already booked the estimate charged the call, so an overloaded
    // stream after it keeps the caller's status rather than pretending nothing was charged.
    let charged = attempts
        .iter()
        .take(served_attempt.unwrap_or(attempts.len()))
        .any(|attempt| {
            attempt.chargeable
                && !attempt
                    .failure
                    .as_ref()
                    .is_some_and(|failure| failure.overloaded)
        });
    let row = LedgerRow::streamed(
        &context,
        &request,
        StreamRow {
            served_provider: capture.served_provider.as_deref(),
            served_model: capture.served_model.as_deref(),
            finish_reason: capture.finish_reason(),
            response_sha256: response_sha256.as_deref(),
            response_json_valid: capture.response_json_valid(),
            prompt_tokens: capture
                .usage
                .as_ref()
                .and_then(|usage| i32::try_from(usage.prompt_tokens).ok()),
            completion_tokens: capture
                .usage
                .as_ref()
                .and_then(|usage| i32::try_from(usage.completion_tokens).ok()),
            ttft_ms,
            status: if status == STREAM_COMPLETED {
                "ok"
            } else if capture.overloaded && hold.budget_scope.is_some() && !charged {
                OVERLOADED_STATUS
            } else {
                "error"
            }
            .to_owned(),
            stream_status: Some(status),
        },
        latency,
    );
    write_ledger(&state, &row).await;
    if let Some(sample) = sample {
        spawn_stream_quality_sample(
            &state, sample, &attempts, &capture, status, started, ttft_ms,
        );
    }
    let caller = crate::metrics::caller_label(context.app_id.as_deref());
    for (index, attempt) in attempts.iter().enumerate() {
        let served = Some(index) == served_attempt;
        let outcome = if served {
            stream_outcome(status, &capture)
        } else {
            attempt.outcome
        };
        let usage = if served {
            // The served stream books what the provider reported, else the call's one estimate —
            // claimed here, in attempt order, or nothing once an earlier attempt booked it.
            let estimate = hold
                .budget_scope
                .filter(|_| !capture.overloaded && capture.usage.is_none())
                .map(|_| {
                    if hold.claim_estimate() {
                        estimated_usage(&request, capture.generated_chars)
                    } else {
                        Usage::default()
                    }
                });
            capture.usage.as_ref().or(estimate.as_ref())
        } else {
            settled_usage(&request, &hold, attempt).as_ref()
        };
        crate::metrics::record_attempt(
            &attempt.provider,
            attempt.path,
            outcome,
            &caller,
            attempt.latency,
            attempt_reason(outcome, attempt),
        );
        let event = stream_cost_event(
            &context,
            &request,
            attempt,
            index > 0,
            &hold,
            usage,
            if served {
                capture.served_model.as_deref()
            } else {
                None
            },
            if served {
                capture.provider_request_id.as_deref()
            } else {
                None
            },
            state.router().catalog().provider(&attempt.provider),
        );
        emit_cost(&state, &event).await;
    }
}

/// One row for a stream that never opened: `streamed=true`, `stream_status` null, the HTTP code
/// as its status. Failed attempts are still billed.
async fn record_unopened_stream(
    state: &AppState,
    mut context: CallContext,
    request: &ChatCompletionRequest,
    attempts: &[ProviderAttempt],
    status: StatusCode,
    meta: UnopenedStreamMeta,
) {
    let UnopenedStreamMeta { hold, started } = meta;
    if context.credential_id.is_none() {
        context.credential_id = attempts
            .last()
            .and_then(|attempt| attempt.credential_id)
            .map(|id| id.to_string());
    }
    let latency = started.elapsed().as_millis() as i64;
    let row = LedgerRow::streamed(
        &context,
        request,
        StreamRow {
            served_provider: None,
            served_model: None,
            finish_reason: None,
            response_sha256: None,
            response_json_valid: None,
            prompt_tokens: None,
            completion_tokens: None,
            ttft_ms: None,
            status: refused_status(&hold, attempts, status),
            stream_status: None,
        },
        latency,
    );
    write_ledger(state, &row).await;
    // Same rule as the buffered path: zero attempts = nothing owed and nothing billed, so the
    // unrouted counter is the only record of this refusal.
    if attempts.is_empty() {
        crate::metrics::record_unrouted("route");
    }
    book_failed_attempts(state, &context, request, attempts, &hold).await;
}

/// One counted attempt and one cost event for each attempt of a stream that never opened.
async fn book_failed_attempts(
    state: &AppState,
    context: &CallContext,
    request: &ChatCompletionRequest,
    attempts: &[ProviderAttempt],
    hold: &Hold,
) {
    let caller = crate::metrics::caller_label(context.app_id.as_deref());
    for (index, attempt) in attempts.iter().enumerate() {
        crate::metrics::record_attempt(
            &attempt.provider,
            attempt.path,
            attempt.outcome,
            &caller,
            attempt.latency,
            attempt_reason(attempt.outcome, attempt),
        );
        let event = stream_cost_event(
            context,
            request,
            attempt,
            index > 0,
            hold,
            settled_usage(request, hold, attempt).as_ref(),
            attempt.served_model.as_deref(),
            attempt.provider_request_id.as_deref(),
            state.router().catalog().provider(&attempt.provider),
        );
        emit_cost(state, &event).await;
    }
}

/// The streaming twin of `cost_event`: the metered usage comes from the terminal chunk rather
/// than from a response body.
#[allow(clippy::too_many_arguments)] // the served/total split is clearer than a bag struct here
fn stream_cost_event(
    context: &CallContext,
    request: &ChatCompletionRequest,
    attempt: &ProviderAttempt,
    fallback_used: bool,
    hold: &Hold,
    usage: Option<&Usage>,
    served_model: Option<&str>,
    provider_request_id: Option<&str>,
    catalog_entry: Option<&crate::catalog::ProviderEntry>,
) -> CostEvent {
    let input_tokens = usage.map_or(0, |usage| usage.prompt_tokens);
    let output_tokens = usage.map_or(0, |usage| usage.completion_tokens);
    CostEvent {
        tenant_id: context.tenant_id.clone(),
        license_id: context.license_id.clone(),
        correlation_id: context.correlation_id.clone(),
        stage: context.stage.clone(),
        worker_name: context.worker_name.clone(),
        service_key: crate::SERVICE_NAME.to_owned(),
        cost_source: crate::SERVICE_NAME.to_owned(),
        provider: attempt.provider.clone(),
        model: crate::routing::requested_identifier(&request.model),
        served_model: served_model.map(str::to_owned),
        input_tokens,
        output_tokens,
        cache_creation_input_tokens: usage.map_or(0, |usage| usage.cache_creation_input_tokens),
        cache_read_input_tokens: usage.map_or(0, |usage| usage.cache_read_input_tokens),
        cost_usd: cost_usd(
            input_tokens,
            usage.map_or(0, |usage| usage.cache_read_input_tokens),
            output_tokens,
            catalog_entry,
        ),
        latency_ms: attempt.latency.as_millis() as i64,
        schema_id: Some("default".to_owned()),
        fallback_used,
        provider_request_id: provider_request_id.map(str::to_owned),
        usage_extra: Some(render_usage_extra(context, attempt, usage)),
        reservation_id: hold.settle(),
        budget_scope: hold.budget_scope.map(str::to_owned),
        project_id: context.project_id.clone(),
        app_id: context.app_id.clone(),
        actor_id: context.actor_id.clone(),
        card_id: context.card_id.clone(),
        execution_id: context.parent_execution_id.clone(),
        delegated_by: context.delegated_by.clone(),
        ..CostEvent::default()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use axum::Router;
    use axum::body::Body;
    use axum::http::Request;
    use axum::routing::post;
    use serde_json::{Value, json};
    use tokio::sync::Mutex;
    use tower::ServiceExt;

    use crate::catalog::Catalog;
    use crate::routing::RouterService;
    use crate::state::AppState;

    struct Stub {
        body: Value,
        last: Mutex<Option<Value>>,
        delay: std::time::Duration,
        fail_status: Option<u16>,
    }

    async fn handler(
        axum::extract::State(stub): axum::extract::State<Arc<Stub>>,
        axum::Json(body): axum::Json<Value>,
    ) -> axum::response::Response {
        use axum::response::IntoResponse;

        *stub.last.lock().await = Some(body.clone());
        if !stub.delay.is_zero() {
            tokio::time::sleep(stub.delay).await;
        }
        if let Some(status) = stub.fail_status {
            return (
                axum::http::StatusCode::from_u16(status).expect("valid stub status"),
                axum::Json(json!({
                    "error": {"message": "stub provider failure", "type": "server_error"}
                })),
            )
                .into_response();
        }
        if body.get("stream").and_then(Value::as_bool).unwrap_or(false) {
            // The same five frames the oracle stub sends: four content/finish frames and the
            // usage-bearing terminal frame, then [DONE].
            let frames = [
                r#"data: {"id":"chatcmpl-stub","object":"chat.completion.chunk","created":0,"model":"stub-model","choices":[{"index":0,"delta":{"role":"assistant","content":""},"finish_reason":null}]}"#,
                r#"data: {"id":"chatcmpl-stub","object":"chat.completion.chunk","created":0,"model":"stub-model","choices":[{"index":0,"delta":{"content":"stub "},"finish_reason":null}]}"#,
                r#"data: {"id":"chatcmpl-stub","object":"chat.completion.chunk","created":0,"model":"stub-model","choices":[{"index":0,"delta":{"content":"completion"},"finish_reason":null}]}"#,
                r#"data: {"id":"chatcmpl-stub","object":"chat.completion.chunk","created":0,"model":"stub-model","choices":[{"index":0,"delta":{},"finish_reason":"stop"}]}"#,
                r#"data: {"id":"chatcmpl-stub","object":"chat.completion.chunk","created":0,"model":"stub-model","choices":[],"usage":{"prompt_tokens":7,"completion_tokens":3,"total_tokens":10}}"#,
                "data: [DONE]",
            ];
            let mut text = String::new();
            for frame in frames {
                text.push_str(frame);
                text.push_str("\n\n");
            }
            return (
                [(axum::http::header::CONTENT_TYPE, "text/event-stream")],
                text,
            )
                .into_response();
        }
        axum::Json(stub.body.clone()).into_response()
    }

    async fn state_with_stub() -> (AppState, Arc<Stub>) {
        state_with_stub_options(std::time::Duration::ZERO, None, &[]).await
    }

    async fn state_with_stub_options(
        delay: std::time::Duration,
        fail_status: Option<u16>,
        env: &[(&str, &str)],
    ) -> (AppState, Arc<Stub>) {
        let stub = Arc::new(Stub {
            body: json!({
                "id": "chatcmpl-test",
                "model": "local-llm",
                "choices": [{"index": 0, "message": {"role": "assistant", "content": "hello back"}, "finish_reason": "stop"}],
                "usage": {"prompt_tokens": 1, "completion_tokens": 2, "total_tokens": 3}
            }),
            last: Mutex::new(None),
            delay,
            fail_status,
        });
        let app = Router::new()
            .route("/v1/chat/completions", post(handler))
            .with_state(stub.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind");
        let address = listener.local_addr().expect("address");
        tokio::spawn(async move { axum::serve(listener, app).await.expect("stub serves") });

        let yaml = format!(
            "providers:\n  - name: pgx-local\n    enabled: true\n    customer_eligible: true\n    protocol: openai\n    endpoint: http://{address}/v1\n    model: local-llm\n    model_aliases:\n      local-llm: local-llm\ndefault_chain: [pgx-local]\n"
        );
        let catalog = Catalog::from_yaml(&yaml).expect("catalog");
        let map: std::collections::HashMap<String, String> = env
            .iter()
            .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
            .collect();
        let config =
            crate::config::Config::from_lookup(|key| map.get(key).cloned()).expect("config");
        let router =
            RouterService::new(catalog, std::time::Duration::from_secs(1)).expect("router");
        (AppState::new(config, router), stub)
    }

    fn body(stream: bool) -> Body {
        Body::from(
            json!({
                "model": "local-llm",
                "messages": [{"role": "user", "content": "hi"}],
                "max_tokens": 8,
                "stream": stream
            })
            .to_string(),
        )
    }

    #[tokio::test]
    async fn a_completion_is_served_end_to_end() {
        let (state, stub) = state_with_stub().await;
        let response = crate::router::router(state)
            .oneshot(
                Request::post("/api/chat/completions")
                    .header("content-type", "application/json")
                    .body(body(false))
                    .expect("request"),
            )
            .await
            .expect("router answers");
        assert_eq!(response.status(), axum::http::StatusCode::OK);
        let bytes = axum::body::to_bytes(response.into_body(), 1024 * 1024)
            .await
            .expect("body");
        let body: Value = serde_json::from_slice(&bytes).expect("json");
        assert_eq!(body["model"], "local-llm");
        assert_eq!(body["served_provider"], "pgx-local");
        assert_eq!(body["choices"][0]["message"]["content"], "hello back");

        let sent = stub.last.lock().await.clone().expect("upstream saw it");
        assert_eq!(sent["model"], "local-llm");
    }

    #[tokio::test]
    async fn a_stream_is_relayed_chunk_for_chunk_and_terminated() {
        let (state, _stub) = state_with_stub().await;
        let response = crate::router::router(state)
            .oneshot(
                Request::post("/api/chat/completions")
                    .header("content-type", "application/json")
                    .body(body(true))
                    .expect("request"),
            )
            .await
            .expect("router answers");
        assert_eq!(response.status(), axum::http::StatusCode::OK);
        assert_eq!(
            response
                .headers()
                .get("content-type")
                .and_then(|value| value.to_str().ok()),
            Some("text/event-stream; charset=utf-8")
        );
        let bytes = axum::body::to_bytes(response.into_body(), 1024 * 1024)
            .await
            .expect("body");
        let text = String::from_utf8(bytes.to_vec()).expect("utf8");

        // Five data frames plus the terminator, in order.
        assert_eq!(text.matches("data: ").count(), 6);
        assert!(text.ends_with("data: [DONE]\n\n"));
        assert!(text.contains("\"content\":\"stub \""));
        // The router stamps the terminal usage chunk, so the client's frame and the row agree.
        assert!(text.contains("\"served_provider\":\"pgx-local\""));
        assert!(text.contains("\"served_model\":\"stub-model\""));
        assert!(text.contains("\"provider_request_id\":\"chatcmpl-stub\""));
    }

    fn stream_request() -> Request<Body> {
        Request::post("/api/chat/completions")
            .header("content-type", "application/json")
            .body(body(true))
            .expect("request")
    }

    async fn body_text(response: axum::response::Response) -> String {
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body");
        String::from_utf8(bytes.to_vec()).expect("utf8")
    }

    /// The head must go out inside the caller's first-byte budget, not after a long prefill.
    #[tokio::test]
    async fn a_slow_open_flushes_headers_and_keepalives() {
        let (state, _stub) = state_with_stub_options(
            std::time::Duration::from_millis(400),
            None,
            &[
                ("INFERENCE_ROUTER_STREAM_HEADERS_GRACE_MS", "50"),
                ("INFERENCE_ROUTER_STREAM_KEEPALIVE_MS", "20"),
                ("INFERENCE_ROUTER_PROVIDER_SLOT_WAIT_TIMEOUT", "0.05"),
            ],
        )
        .await;
        let started = std::time::Instant::now();
        let response = crate::router::router(state)
            .oneshot(stream_request())
            .await
            .expect("router answers");
        let head = started.elapsed();
        assert_eq!(response.status(), axum::http::StatusCode::OK);
        assert!(
            head < std::time::Duration::from_millis(300),
            "the head waited for the first chunk: {head:?}"
        );
        let text = body_text(response).await;
        assert!(text.starts_with(": keepalive\n\n"), "{text}");
        assert_eq!(text.matches("data: ").count(), 6);
        assert!(text.ends_with("data: [DONE]\n\n"));
        assert!(text.contains("\"content\":\"stub \""));
    }

    #[tokio::test]
    async fn keepalives_are_emitted_while_the_open_is_pending() {
        let (state, _stub) = state_with_stub_options(
            std::time::Duration::from_millis(300),
            None,
            &[
                ("INFERENCE_ROUTER_STREAM_HEADERS_GRACE_MS", "20"),
                ("INFERENCE_ROUTER_STREAM_KEEPALIVE_MS", "20"),
                ("INFERENCE_ROUTER_PROVIDER_SLOT_WAIT_TIMEOUT", "0.02"),
            ],
        )
        .await;
        let response = crate::router::router(state)
            .oneshot(stream_request())
            .await
            .expect("router answers");
        let text = body_text(response).await;
        assert!(
            text.matches(": keepalive").count() >= 2,
            "one keepalive is not a cadence: {text}"
        );
    }

    #[tokio::test]
    async fn a_refusal_after_the_grace_ends_with_an_error_frame() {
        let (state, _stub) = state_with_stub_options(
            std::time::Duration::from_millis(300),
            Some(500),
            &[
                ("INFERENCE_ROUTER_STREAM_HEADERS_GRACE_MS", "50"),
                ("INFERENCE_ROUTER_STREAM_KEEPALIVE_MS", "20"),
                ("INFERENCE_ROUTER_PROVIDER_SLOT_WAIT_TIMEOUT", "0.05"),
            ],
        )
        .await;
        let response = crate::router::router(state)
            .oneshot(stream_request())
            .await
            .expect("router answers");
        assert_eq!(response.status(), axum::http::StatusCode::OK);
        let text = body_text(response).await;
        assert!(text.starts_with(": keepalive\n\n"), "{text}");
        assert!(text.contains("data: {\"error\""), "{text}");
        assert!(text.ends_with("data: [DONE]\n\n"), "{text}");
    }

    /// A failure inside the grace is still an HTTP refusal: the early-flush path must not have
    /// started, so shed/connect statuses keep their meaning for retrying callers.
    #[tokio::test]
    async fn a_refusal_inside_the_grace_keeps_its_status() {
        let (baseline, _) = state_with_stub_options(
            std::time::Duration::from_millis(30),
            Some(500),
            &[
                ("INFERENCE_ROUTER_STREAM_HEADERS_GRACE_MS", "0"),
                ("INFERENCE_ROUTER_PROVIDER_SLOT_WAIT_TIMEOUT", "0.05"),
            ],
        )
        .await;
        let baseline_status = crate::router::router(baseline)
            .oneshot(stream_request())
            .await
            .expect("router answers")
            .status();
        let (early, _) = state_with_stub_options(
            std::time::Duration::from_millis(30),
            Some(500),
            &[
                ("INFERENCE_ROUTER_STREAM_HEADERS_GRACE_MS", "5000"),
                ("INFERENCE_ROUTER_PROVIDER_SLOT_WAIT_TIMEOUT", "0.05"),
            ],
        )
        .await;
        let status = crate::router::router(early)
            .oneshot(stream_request())
            .await
            .expect("router answers")
            .status();
        assert_eq!(status, baseline_status);
        assert!(!status.is_success());
    }

    #[test]
    fn the_unlicensed_trio_is_classified_on_the_licence_alone() {
        let mut event = crate::metering::CostEvent {
            service_key: "inference-router".to_owned(),
            provider: "trio-provider".to_owned(),
            // Negative input is clamped: the trio books max(0,input) + max(0,output).
            input_tokens: -4,
            output_tokens: 3,
            cost_usd: "0.25000000".to_owned(),
            app_id: Some("w2v".to_owned()),
            worker_name: Some("core-app".to_owned()),
            ..crate::metering::CostEvent::default()
        };
        assert_eq!(
            crate::write_queue::unlicensed_trio(&event),
            Some(("w2v".to_owned(), "core-app".to_owned(), 0.25, 3)),
            "no licence at all: the trio moves, labelled through the bounded normalisers"
        );

        event.license_id = Some("unknown".to_owned());
        assert!(
            crate::write_queue::unlicensed_trio(&event).is_some(),
            "the licence server's unresolved literal is unlicensed"
        );

        event.license_id = Some("lic-0123456789abcdef".to_owned());
        assert_eq!(
            crate::write_queue::unlicensed_trio(&event),
            None,
            "a licence present means no unlicensed cost"
        );

        event.license_id = None;
        event.cost_usd = "not-a-decimal".to_owned();
        assert_eq!(
            crate::write_queue::unlicensed_trio(&event).map(|trio| trio.2),
            Some(0.0),
            "a malformed decimal books zero dollars rather than failing"
        );
    }

    #[tokio::test]
    async fn an_invalid_body_is_the_reference_422_document() {
        let (state, _stub) = state_with_stub().await;
        let response = crate::router::router(state)
            .oneshot(
                Request::post("/api/chat/completions")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"model":"stub-model"}"#))
                    .expect("request"),
            )
            .await
            .expect("router answers");
        assert_eq!(
            response.status(),
            axum::http::StatusCode::UNPROCESSABLE_ENTITY
        );
        let bytes = axum::body::to_bytes(response.into_body(), 1024 * 1024)
            .await
            .expect("body");
        let body: Value = serde_json::from_slice(&bytes).expect("json");
        assert_eq!(body["detail"][0]["type"], "missing");
        assert_eq!(body["detail"][0]["loc"], json!(["body", "messages"]));
        assert_eq!(body["detail"][0]["msg"], "Field required");
        assert_eq!(body["detail"][0]["input"], json!({"model": "stub-model"}));
    }

    #[tokio::test]
    async fn a_malformed_body_is_the_reference_value_error_document() {
        let (state, _stub) = state_with_stub().await;
        let response = crate::router::router(state)
            .oneshot(
                Request::post("/api/chat/completions")
                    .header("content-type", "application/json")
                    .body(Body::from("{"))
                    .expect("request"),
            )
            .await
            .expect("router answers");
        assert_eq!(
            response.status(),
            axum::http::StatusCode::UNPROCESSABLE_ENTITY
        );
        let bytes = axum::body::to_bytes(response.into_body(), 1024 * 1024)
            .await
            .expect("body");
        let body: Value = serde_json::from_slice(&bytes).expect("json");
        assert_eq!(body["detail"][0]["type"], "value_error");
        assert_eq!(body["detail"][0]["msg"], "Input should be valid");
        assert_eq!(body["detail"][0]["loc"], json!(["body"]));
        assert_eq!(body["detail"][0]["input"], Value::Null);
    }

    #[test]
    fn the_actor_is_the_sent_header_then_the_service_subject() {
        use axum::http::{HeaderMap, HeaderValue};

        use super::actor_id;

        let service = "98a72edd-06ee-408f-9f08-f88ce35897a5";
        let human = "01a1681e-81f2-7487-af71-b888fed32b37";
        let mut headers = HeaderMap::new();
        // No header: a call no human made belongs to the calling service.
        assert_eq!(
            actor_id(&headers, Some(service)),
            Some(service.to_owned()),
            "the service subject is the fallback"
        );
        // A valid header wins over the service subject.
        headers.insert("x-actor-id", HeaderValue::from_static(human));
        assert_eq!(
            actor_id(&headers, Some(service)),
            Some(human.to_owned()),
            "the caller's own actor wins"
        );
        // A malformed or blank header never fails a request and never wins.
        for sent in ["not-a-uuid", "   "] {
            headers.insert("x-actor-id", HeaderValue::from_str(sent).expect("header"));
            assert_eq!(
                actor_id(&headers, Some(service)),
                Some(service.to_owned()),
                "a bad header falls back to the service subject"
            );
        }
        // Neither present, or a malformed fallback: absent, never invented.
        assert_eq!(actor_id(&HeaderMap::new(), None), None);
        assert_eq!(actor_id(&HeaderMap::new(), Some("not-a-uuid")), None);
    }

    /// A verified licence with an active add-on but no licence id: billing would answer 422.
    #[tokio::test]
    async fn a_paid_call_without_a_licence_id_has_no_active_budget() {
        let config = crate::config::Config::from_lookup(|key| {
            (key == "INFERENCE_ROUTER_PAID_ADDON_REQUIRED").then(|| "true".to_owned())
        })
        .expect("config");
        let catalog = Catalog::from_yaml(
            "providers:\n  - name: pgx-local\n    enabled: true\n    protocol: openai\n    endpoint: http://127.0.0.1:1/v1\n    model: local-llm\ndefault_chain: [pgx-local]\n",
        )
        .expect("catalog");
        let router =
            RouterService::new(catalog, std::time::Duration::from_secs(1)).expect("router");
        let state = AppState::new(config, router);
        let identity = crate::auth::CallerIdentity {
            tenant_id: Some("tenant".to_owned()),
            license_id: None,
            verified: true,
            subject_id: None,
            entitlements: vec![crate::tiers::LARGE_ENTITLEMENT.to_owned()],
            addons: vec![crate::auth::Addon {
                scope: crate::auth::PAID_ADDON_SCOPE.to_owned(),
                cap_tokens: Some(5000),
                remaining_tokens: Some(1000),
                active: true,
            }],
        };
        let request = serde_json::from_value(json!({
            "model": "large",
            "messages": [{"role": "user", "content": "hi"}]
        }))
        .expect("request");
        let refused = super::admit_budget(
            &state,
            &axum::http::HeaderMap::new(),
            &identity,
            "tenant",
            &request,
            None,
        )
        .await
        .expect_err("no licence, no paid budget");
        assert_eq!(refused.status, axum::http::StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(
            refused.body["detail"]["error"]["reason"],
            "no_active_budget"
        );
    }
}
