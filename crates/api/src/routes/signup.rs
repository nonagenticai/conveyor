//! Early-access signup intake and decision routes (conveyor#2441 P3).
//!
//! Ported from fr's `routes/signup-approvals.ts` + `services/signup/*`:
//!
//!   POST /api/signup-approvals/intake                 service token (`fr-signup-intake`)
//!   POST /api/signup-approvals/{id}/telegram-decision service token (`chat-bridge-signup-decider-fr`)
//!   GET  /api/signup-approvals                        operator queue (`?status=`)
//!   GET  /api/signup-approvals/{id}                   operator detail
//!   POST /api/signup-approvals/{id}/approve           operator (optional `tenantName`)
//!   POST /api/signup-approvals/{id}/reject            operator
//!   POST /api/signup-approvals/{id}/retry             operator (unfinished provisioning steps)
//!   POST /api/signup-approvals/{id}/removal           operator (approve + execute removal)
//!   POST /api/signup-approvals/{id}/removal-retry     operator (resume a failed removal)
//!   POST /api/signup-approvals/{id}/resolve           operator (resolve a stuck request)
//!
//! Every route answers 503 `signup_not_configured` unless `CONVEYOR_SIGNUP_ENABLED` is true.
//! The two service doors verify their own Bearer JWT against the pinned realm JWKS; the
//! operator routes take [`SignupOperator`] — the conveyor super-admin session (the `/platform`
//! screen) OR the portal-admin service door (the portal console's signups queue: the
//! allowlisted secure-apps service token plus the forwarded portal administrator JWT, the same
//! door [`crate::routes::platform::PlatformOperator`] admits, conveyor#3656). A request
//! carrying the forwarded-user header selects the portal door and fails closed while the door
//! is unconfigured; a request without it keeps the super-admin session path unchanged.
//!
//! Approving reuses the shared provisioning sequence in [`crate::provisioning`] — the same
//! Keycloak ensure-user → deterministic `POST /api/provision` → local rows → sealed licence
//! bearer → one password email → catalogue install sequence the Platform wizard calls.

use std::sync::Arc;
use std::time::Duration;

use axum::Json;
use axum::body::Bytes;
use axum::extract::{FromRequestParts, Path, Query, State};
use axum::http::request::Parts;
use axum::http::{HeaderMap, StatusCode};
use chrono::{DateTime, Utc};
use conveyor_auth::jwks::TrustedIssuer;
use conveyor_auth::portal_admin::USER_HEADER;
use conveyor_auth::{
    JwksCache, JwksSource, ServiceCaller, ServiceTokenError, verify_service_token,
};
use conveyor_domain::TenantId;
use conveyor_store::platform;
use conveyor_store::signup::{self, SignupRow};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::config::{Config, SignupTelegramConfig};
use crate::error::ApiError;
use crate::extract::CallerIdentity;
use crate::memory::{Holder, attribute};
use crate::provisioning::{
    LicenceTokenState, ProvisionInput, Provisioned, platform_error, provision_tenant,
};
use crate::routes::platform::require_super_admin;
use crate::state::AppState;

/// The signup callback key (contract C1): `ea1:fr:a|r:<uuid>`.
const SIGNUP_APP_KEY: &str = "fr";
/// The eight languages the website, Keycloak email theme and the locale CHECK share.
const SIGNUP_LOCALES: [&str; 8] = ["ar", "de", "en", "es", "fr", "he", "nl", "pl"];
/// Every provisioning step recorded on `steps` in order.
const ALL_STEPS: [&str; 6] = [
    "identity",
    "provision",
    "local",
    "licence_token",
    "catalogue",
    "email",
];
/// Accepted `?status=` filters.
const LIST_FILTERS: [&str; 5] = [
    "pending",
    "approved",
    "rejected",
    "removed",
    "needs_attention",
];
const MAX_TELEGRAM_USER_ID: i64 = 9_007_199_254_740_991;
const TELEGRAM_FIELD_MAX: usize = 200;
const TELEGRAM_MESSAGE_EXCERPT_MAX: usize = 300;
const TELEGRAM_TIMEOUT: Duration = Duration::from_secs(10);
/// Removal steps in execution order: the membership references both the tenant and the
/// app_user, so it goes first; the tenant row goes before the user; the sealed licence token is
/// revoked last (a tenant-scoped RLS read does not need the tenant row, only the scope GUC).
const REMOVAL_STEPS: [&str; 4] = ["membership", "tenant", "user", "tokens"];
/// The sealed one-time licence bearer's secret name (written by `provisioning::seal_licence_token`).
const LICENCE_TOKEN_SECRET_NAME: &str = "licence.token";
/// The outcomes an operator may record when resolving a stuck approved request. A tenant that
/// really is removed goes through `/removal`; resolving never claims a removal it did not do.
const RESOLVE_OUTCOMES: [&str; 2] = ["abandoned", "rejected"];
const REMOVAL_REASON_MAX: usize = 500;
const RESOLVE_REASON_MAX: usize = 500;
const EVIDENCE_REF_MAX: usize = 200;
const EVIDENCE_REFS_MAX: usize = 16;

/// The transport limit of the intake route. The longest request its field rules accept is about
/// 115 KB, with every character written as a JSON escape.
pub const MAX_INTAKE_BODY_BYTES: usize = 128 * 1024;

/// The transport limit of the decision route, whose body is an action and a user id.
pub const MAX_DECISION_BODY_BYTES: usize = 4 * 1024;

/// The largest body of the routes on which an operator approves, removes or resolves a signup: a
/// name, or a reason and a few references.
pub const MAX_OPERATOR_BODY_BYTES: usize = 128 * 1024;

// ── service-token doors ─────────────────────────────────────────────────────────────────────

#[derive(Clone, Copy)]
enum SignupDoor {
    Intake,
    Decider,
}

#[derive(Clone)]
struct DoorVerifier {
    issuers: Vec<TrustedIssuer>,
    allowed_azp: Vec<String>,
    role: String,
    forbidden_code: &'static str,
}

/// The JWKS cache and configured door rules for the two signup service-token routes.
#[derive(Clone)]
pub struct SignupRuntime {
    cache: Option<Arc<JwksCache>>,
    intake: Option<DoorVerifier>,
    decider: Option<DoorVerifier>,
}

impl SignupRuntime {
    /// Build the verifiers from configuration. A missing issuer leaves the corresponding door
    /// closed (every token is 401), never open.
    pub fn from_config(config: &Config) -> Self {
        let intake_issuers = trusted_issuers(&config.signup_intake_issuers);
        let decider_issuers = trusted_issuers(&config.signup_decider_issuers);
        let cache = if intake_issuers.is_empty() && decider_issuers.is_empty() {
            None
        } else {
            match conveyor_auth::jwks::HttpJwks::new() {
                Ok(http) => {
                    let source: Arc<dyn JwksSource> = Arc::new(http);
                    Some(Arc::new(JwksCache::new(source)))
                }
                Err(error) => {
                    tracing::warn!(%error, "signup: the JWKS HTTP client could not be built");
                    None
                }
            }
        };
        let intake = if intake_issuers.is_empty() {
            None
        } else {
            Some(DoorVerifier {
                issuers: intake_issuers,
                allowed_azp: config.signup_intake_azp.clone(),
                role: config.signup_intake_role.clone(),
                forbidden_code: "signup_intake_forbidden",
            })
        };
        let decider = if decider_issuers.is_empty() {
            None
        } else {
            Some(DoorVerifier {
                issuers: decider_issuers,
                allowed_azp: config.signup_decider_azp.clone(),
                role: config.signup_decider_role.clone(),
                forbidden_code: "signup_decider_forbidden",
            })
        };
        Self {
            cache,
            intake,
            decider,
        }
    }

    async fn verify(&self, door: SignupDoor, token: &str) -> Result<ServiceCaller, ApiError> {
        let (cache, verifier) = match door {
            SignupDoor::Intake => (self.cache.as_deref(), self.intake.as_ref()),
            SignupDoor::Decider => (self.cache.as_deref(), self.decider.as_ref()),
        };
        let (Some(cache), Some(verifier)) = (cache, verifier) else {
            return Err(ApiError::unauthorized("Token issuer is not configured."));
        };
        verify_service_token(
            token,
            cache,
            &verifier.issuers,
            &verifier.allowed_azp,
            &verifier.role,
        )
        .await
        .map_err(|error| match error {
            ServiceTokenError::Unauthorized(detail) => ApiError::unauthorized(detail),
            ServiceTokenError::Forbidden(detail) => {
                ApiError::new(StatusCode::FORBIDDEN, verifier.forbidden_code, detail)
            }
        })
    }
}

fn trusted_issuers(issuers: &[String]) -> Vec<TrustedIssuer> {
    issuers
        .iter()
        .filter_map(|issuer| {
            let issuer = issuer.trim().trim_end_matches('/');
            if issuer.is_empty() {
                return None;
            }
            Some(TrustedIssuer {
                issuer: issuer.to_owned(),
                jwks_url: format!("{issuer}/protocol/openid-connect/certs"),
            })
        })
        .collect()
}

// ── response and request shapes ─────────────────────────────────────────────────────────────

/// One provisioning step that did not finish `ok`/`skipped`.
#[derive(Clone, Debug, Serialize, ToSchema)]
pub struct StepNotOkView {
    pub step: String,
    pub status: String,
    pub code: Option<String>,
}

/// The signup row as the super-admin screen shows it.
#[derive(Debug, Serialize, ToSchema)]
pub struct SignupApprovalView {
    pub id: String,
    pub email: String,
    pub name: String,
    pub company: Option<String>,
    pub message: Option<String>,
    pub locale: Option<String>,
    pub source: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub decided_at: Option<DateTime<Utc>>,
    pub decided_by: Option<String>,
    pub decided_via: Option<String>,
    pub decider_actor: Option<String>,
    pub approving: bool,
    pub tenant_name: Option<String>,
    pub tenant_slug: Option<String>,
    pub tenant_id: Option<String>,
    pub suggested_tenant_name: String,
    #[schema(value_type = Object)]
    pub steps: Value,
    pub steps_not_ok: Vec<StepNotOkView>,
    pub email_state: String,
    pub steps_attempts: i32,
    pub steps_next_attempt_at: Option<DateTime<Utc>>,
    #[schema(value_type = Option<Object>)]
    pub reject_repair: Option<Value>,
    #[schema(value_type = Option<Object>)]
    pub removal: Option<Value>,
}

/// `GET /api/signup-approvals` answer.
#[derive(Debug, Serialize, ToSchema)]
pub struct SignupListResponse {
    pub items: Vec<SignupApprovalView>,
}

/// `GET /api/signup-approvals/{id}` answer.
#[derive(Debug, Serialize, ToSchema)]
pub struct SignupDetailResponse {
    pub data: SignupApprovalView,
}

/// The workspace an approval founded.
#[derive(Debug, Serialize, ToSchema)]
pub struct SignupTenantView {
    pub id: String,
    pub name: String,
    pub slug: String,
}

/// The super-admin approve answer.
#[derive(Debug, Serialize, ToSchema)]
pub struct ApprovalResponse {
    pub approval: SignupApprovalView,
    pub tenant_id: String,
    pub tenant: SignupTenantView,
    pub email_sent: bool,
    pub steps_not_ok: Vec<StepNotOkView>,
}

/// The super-admin reject/retry answer.
#[derive(Debug, Serialize, ToSchema)]
pub struct ApprovalOnlyResponse {
    pub approval: SignupApprovalView,
}

/// The intake answer (`queued` or `already_pending`).
#[derive(Debug, Serialize, ToSchema)]
pub struct SignupIntakeResponse {
    pub status: String,
}

/// The Telegram decision answer.
#[derive(Debug, Serialize, ToSchema)]
pub struct TelegramDecisionResponse {
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tenant_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outcome: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
}

#[derive(Debug, Deserialize)]
struct IntakeBody {
    #[serde(default)]
    email: Option<String>,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    company: Option<String>,
    #[serde(default)]
    message: Option<String>,
    #[serde(default)]
    source: Option<String>,
    #[serde(default)]
    locale: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
struct ApproveBody {
    #[serde(default, rename = "tenantName", alias = "tenant_name")]
    tenant_name: Option<String>,
}

/// The body of `POST /api/signup-approvals/{id}/removal` (all fields optional).
#[derive(Debug, Default, Deserialize, ToSchema)]
pub struct RemovalBody {
    /// Why the tenant is being removed; a factual single line kept in the removal evidence.
    #[serde(default)]
    pub reason: Option<String>,
}

/// The body of `POST /api/signup-approvals/{id}/resolve`.
#[derive(Debug, Deserialize, ToSchema)]
pub struct ResolveBody {
    /// The recorded outcome (`abandoned`, `rejected` or `removed`).
    pub outcome: String,
    /// Why the operator resolved the stuck request; a factual single line.
    #[serde(default)]
    pub reason: Option<String>,
    /// Evidence references (ids, ticket references, run ids — never secret values).
    #[serde(default)]
    pub evidence: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct TelegramDecisionBody {
    #[serde(default)]
    action: Option<String>,
    #[serde(default, rename = "telegramUserId", alias = "telegram_user_id")]
    telegram_user_id: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct ListQuery {
    #[serde(default)]
    pub status: Option<String>,
}

// ── helpers ─────────────────────────────────────────────────────────────────────────────────

fn ensure_signup_enabled(config: &Config) -> Result<(), ApiError> {
    if config.signup_enabled {
        Ok(())
    } else {
        Err(ApiError::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "signup_not_configured",
            "Early-access signup is not enabled on this deployment (CONVEYOR_SIGNUP_ENABLED).",
        ))
    }
}

fn approval_not_found(id: Uuid) -> ApiError {
    ApiError::new(
        StatusCode::NOT_FOUND,
        "approval_not_found",
        format!("No signup approval '{id}'"),
    )
}

fn invalid(detail: impl Into<String>) -> ApiError {
    ApiError::new(
        StatusCode::UNPROCESSABLE_ENTITY,
        "invalid_request_body",
        detail,
    )
}

fn parse_json_body<T: DeserializeOwned>(body: &Bytes) -> Result<T, ApiError> {
    if body.iter().all(|byte| byte.is_ascii_whitespace()) {
        return serde_json::from_str("{}").map_err(|_| ApiError::bad_request("invalid JSON body"));
    }
    let Json(value) =
        Json::<T>::from_bytes(body).map_err(|_| ApiError::bad_request("invalid JSON body"))?;
    Ok(value)
}

async fn verify_door(
    state: &AppState,
    headers: &HeaderMap,
    door: SignupDoor,
) -> Result<ServiceCaller, ApiError> {
    let token = conveyor_auth::bearer(headers)
        .ok_or_else(|| ApiError::unauthorized("A bearer token is required."))?;
    state.signup.verify(door, token).await
}

/// The caller of the intake door, settled before the request body is read.
pub struct IntakeCaller(ServiceCaller);

impl FromRequestParts<AppState> for IntakeCaller {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        ensure_signup_enabled(&state.config)?;
        let caller = verify_door(state, &parts.headers, SignupDoor::Intake).await?;
        attribute(&parts.extensions, Holder::Platform);
        Ok(Self(caller))
    }
}

/// The caller of the decision door, settled before the request body is read.
pub struct DeciderCaller(ServiceCaller);

impl FromRequestParts<AppState> for DeciderCaller {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        ensure_signup_enabled(&state.config)?;
        let caller = verify_door(state, &parts.headers, SignupDoor::Decider).await?;
        attribute(&parts.extensions, Holder::Platform);
        Ok(Self(caller))
    }
}

fn steps_not_ok(row: &SignupRow) -> Vec<StepNotOkView> {
    let steps = row.steps.as_object();
    ALL_STEPS
        .iter()
        .filter_map(|step| {
            let record = steps.and_then(|map| map.get(*step));
            let status = record
                .and_then(|value| value.get("status"))
                .and_then(Value::as_str)
                .unwrap_or("pending");
            if status == "ok" || status == "skipped" {
                return None;
            }
            let code = record
                .and_then(|value| value.get("code"))
                .and_then(Value::as_str)
                .map(str::to_owned);
            Some(StepNotOkView {
                step: (*step).to_owned(),
                status: status.to_owned(),
                code,
            })
        })
        .collect()
}

fn email_state(row: &SignupRow) -> &'static str {
    if row
        .steps
        .get("email")
        .and_then(|value| value.get("status"))
        .and_then(Value::as_str)
        == Some("ok")
    {
        "sent"
    } else {
        "waiting"
    }
}

fn signup_view(row: &SignupRow) -> SignupApprovalView {
    SignupApprovalView {
        id: row.id.to_string(),
        email: row.email.clone(),
        name: row.name.clone(),
        company: row.company.clone(),
        message: row.message.clone(),
        locale: row.locale.clone(),
        source: row.source.clone(),
        status: row.status.clone(),
        created_at: row.created_at,
        decided_at: row.decided_at,
        decided_by: row.decided_by.clone(),
        decided_via: row.decided_via.clone(),
        decider_actor: row.decider_actor.clone(),
        approving: row.approving_until.is_some_and(|until| until > Utc::now()),
        tenant_name: row.tenant_name.clone(),
        tenant_slug: row.tenant_slug.clone(),
        tenant_id: row.tenant_id.map(|id| id.to_string()),
        suggested_tenant_name: row
            .tenant_name
            .clone()
            .unwrap_or_else(|| default_tenant_name(&row.email, &row.name, row.company.as_deref())),
        steps: row.steps.clone(),
        steps_not_ok: steps_not_ok(row),
        email_state: email_state(row).to_owned(),
        steps_attempts: row.steps_attempts,
        steps_next_attempt_at: row.steps_next_attempt_at,
        reject_repair: row.reject_repair.clone(),
        removal: row.removal.clone(),
    }
}

fn step_record_at(
    status: &str,
    at: &str,
    code: Option<&str>,
    error: Option<&str>,
    detail: Value,
) -> Value {
    let mut record = serde_json::Map::new();
    record.insert("status".to_owned(), json!(status));
    record.insert("at".to_owned(), json!(at));
    if let Some(code) = code {
        record.insert("code".to_owned(), json!(code));
    }
    if let Some(error) = error {
        record.insert("error".to_owned(), json!(error));
    }
    if !detail.is_null() {
        record.insert("detail".to_owned(), detail);
    }
    Value::Object(record)
}

fn step_record(status: &str, code: Option<&str>, error: Option<&str>, detail: Value) -> Value {
    step_record_at(status, &Utc::now().to_rfc3339(), code, error, detail)
}

fn merge_step(existing: &Value, step: &str, record: Value) -> Value {
    let mut map = existing.as_object().cloned().unwrap_or_default();
    map.insert(step.to_owned(), record);
    Value::Object(map)
}

fn approval_steps(existing: &Value, provisioned: &Provisioned) -> Value {
    let now = Utc::now().to_rfc3339();
    let mut map = existing.as_object().cloned().unwrap_or_default();
    map.insert(
        "identity".to_owned(),
        step_record_at(
            "ok",
            &now,
            None,
            None,
            json!({"user_id": provisioned.kc_user_id.to_string()}),
        ),
    );
    map.insert(
        "provision".to_owned(),
        step_record_at(
            "ok",
            &now,
            None,
            None,
            json!({
                "tenant_id": provisioned.tenant.as_uuid().to_string(),
                "status": provisioned.result.status.clone(),
                "replayed": provisioned.result.replayed,
                "license_id": provisioned
                    .result
                    .app_license()
                    .map(|grant| grant.license_id.clone()),
            }),
        ),
    );
    map.insert(
        "local".to_owned(),
        step_record_at("ok", &now, None, None, Value::Null),
    );
    let (token_status, token_detail) = match provisioned.licence_token {
        LicenceTokenState::Sealed => ("ok", json!({"sealed": true})),
        LicenceTokenState::AlreadyPresent => ("skipped", json!({"already_present": true})),
        LicenceTokenState::NotReturned => ("skipped", json!({"no_token_returned": true})),
    };
    map.insert(
        "licence_token".to_owned(),
        step_record_at(token_status, &now, None, None, token_detail),
    );
    map.insert(
        "catalogue".to_owned(),
        step_record_at("ok", &now, None, None, Value::Null),
    );
    let (email_status, email_code) = if provisioned.email_sent {
        ("ok", None)
    } else {
        ("failed", Some("email_failed"))
    };
    map.insert(
        "email".to_owned(),
        step_record_at(email_status, &now, email_code, None, Value::Null),
    );
    Value::Object(map)
}

// ── operator authorisation ──────────────────────────────────────────────────────────────────

/// The operator admitted to the signup-approval routes: a conveyor super-admin session (the
/// `/platform` screen) or the portal-admin service door (the portal console's signups queue).
///
/// The forwarded-user header is the portal door's half of the two-token pair: its presence
/// selects the door, which verifies BOTH tokens and fails closed (503) while unconfigured. A
/// conveyor session never sends it. The session path is unchanged — `CallerIdentity` plus the
/// super-admin rule. This mirrors [`crate::routes::platform::PlatformOperator`] (conveyor#3571).
pub enum SignupOperator {
    /// A conveyor super-admin session; the acting `app_user.id` for the decision row.
    Session {
        /// The super-admin's `app_user.id`.
        actor: Uuid,
    },
    /// The portal-admin service door; the forwarded human is identified only by the hashed
    /// `actor_ref`, which is not a conveyor `app_user.id`, so the decision records the service
    /// actor with the hashed reference and no `decided_by` user id.
    Portal {
        /// `sha256("iss|sub")` of the forwarded portal administrator.
        actor_ref: String,
    },
}

impl FromRequestParts<AppState> for SignupOperator {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        if parts.headers.contains_key(USER_HEADER) {
            let principal = state.tenant_services.authenticate(&parts.headers).await?;
            attribute(&parts.extensions, Holder::Platform);
            return Ok(Self::Portal {
                actor_ref: principal.actor_ref,
            });
        }
        let CallerIdentity(identity, _active) =
            CallerIdentity::from_request_parts(parts, state).await?;
        require_super_admin(&identity)?;
        attribute(&parts.extensions, Holder::Platform);
        Ok(Self::Session {
            actor: identity.principal.user_id.as_uuid(),
        })
    }
}

// ── signup core ─────────────────────────────────────────────────────────────────────────────

/// The decision actor recorded on the signup row and its audit/notification evidence.
pub struct SignupActor {
    /// The acting conveyor `app_user.id`; `None` for the portal-admin service door.
    pub decided_by: Option<String>,
    /// The decision channel; the column CHECK admits `onboarding` and `telegram`.
    pub decided_via: &'static str,
    /// The door-prefixed actor (`super_admin:<uuid>` or `portal_admin:<actor_ref>`).
    pub decider_actor: String,
}

impl SignupOperator {
    /// The decision actor recorded on the signup row and its audit/notification evidence.
    ///
    /// `decided_via` stays `onboarding` for both doors: the column's CHECK admits only
    /// `onboarding` and `telegram`, and the portal console is an onboarding surface. The
    /// `decider_actor` prefix names the door (`super_admin:<uuid>` / `portal_admin:<actor_ref>`),
    /// and only a conveyor session carries a `decided_by` app_user id.
    pub fn actor(&self) -> SignupActor {
        match self {
            Self::Session { actor } => {
                let id = actor.to_string();
                SignupActor {
                    decided_by: Some(id.clone()),
                    decided_via: "onboarding",
                    decider_actor: format!("super_admin:{id}"),
                }
            }
            Self::Portal { actor_ref } => SignupActor {
                decided_by: None,
                decided_via: "onboarding",
                decider_actor: format!("portal_admin:{actor_ref}"),
            },
        }
    }
}

fn validate_tenant_name(raw: &str) -> Result<String, ApiError> {
    let name = single_line(raw);
    let length = name.chars().count();
    if !(2..=120).contains(&length) {
        return Err(invalid("tenantName must be 2..120 characters"));
    }
    Ok(name)
}

async fn approve_signup_core(
    state: &AppState,
    id: Uuid,
    tenant_name: Option<&str>,
    actor: &SignupActor,
) -> Result<SignupRow, ApiError> {
    let row = signup::load(&state.pool, id)
        .await?
        .ok_or_else(|| approval_not_found(id))?;
    if row.status.as_str() != "pending" {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "approval_not_pending",
            format!("Approval is already {}", row.status),
        ));
    }
    if row.approving_until.is_some_and(|until| until > Utc::now()) {
        return Err(ApiError::new(
            StatusCode::CONFLICT,
            "approval_in_progress",
            "This signup is being approved right now; reload in a moment.",
        ));
    }
    let Some(claimed) = signup::claim_approval(&state.pool, id).await? else {
        let now = signup::load(&state.pool, id)
            .await?
            .ok_or_else(|| approval_not_found(id))?;
        if now.status.as_str() == "pending" {
            return Err(ApiError::new(
                StatusCode::CONFLICT,
                "approval_in_progress",
                "This signup is being approved right now; reload in a moment.",
            ));
        }
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "approval_not_pending",
            format!("Approval is already {}", now.status),
        ));
    };
    let Some(token) = claimed.approving_claim else {
        return Err(ApiError::internal("the approval claim was not recorded"));
    };
    let previous_steps = claimed.steps.clone();
    let outcome = approve_claimed(state, id, token, claimed, tenant_name, actor).await;
    if let Err(error) = &outcome {
        let failed = merge_step(
            &previous_steps,
            "provision",
            step_record(
                "failed",
                Some(error.code()),
                Some(error.detail()),
                Value::Null,
            ),
        );
        if let Err(store_error) = signup::set_steps(&state.pool, id, &failed).await {
            tracing::warn!(%store_error, %id, "could not record the failed signup step");
        }
        if let Err(store_error) = signup::release_claim(&state.pool, id, token).await {
            tracing::warn!(%store_error, %id, "could not release the signup claim");
        }
    }
    outcome
}

async fn approve_claimed(
    state: &AppState,
    id: Uuid,
    token: Uuid,
    mut row: SignupRow,
    tenant_name: Option<&str>,
    actor: &SignupActor,
) -> Result<SignupRow, ApiError> {
    let explicit_name = tenant_name.map(validate_tenant_name).transpose()?;
    if row.tenant_slug.is_some() {
        if let Some(requested) = explicit_name.as_deref()
            && row.tenant_name.as_deref() != Some(requested)
        {
            return Err(ApiError::new(
                StatusCode::CONFLICT,
                "tenant_name_locked",
                format!(
                    "This signup already reserved workspace '{}' ({}); approve without a name \
                     or with that one, or reject it.",
                    row.tenant_name.as_deref().unwrap_or("-"),
                    row.tenant_slug.as_deref().unwrap_or("-"),
                ),
            ));
        }
    } else {
        let desired = explicit_name
            .unwrap_or_else(|| default_tenant_name(&row.email, &row.name, row.company.as_deref()));
        let desired = single_line(&desired);
        let desired = truncate_chars(&desired, 120);
        let desired = if desired.is_empty() {
            "workspace".to_owned()
        } else {
            desired
        };
        let base = slugify(&desired);
        let mut selected = None;
        for candidate in slug_candidates(&base) {
            if signup::slug_taken(&state.pool, &candidate, id).await? {
                continue;
            }
            match signup::reserve_slug(&state.pool, id, token, &desired, &candidate).await {
                Ok(updated) => {
                    selected = Some(updated);
                    break;
                }
                Err(signup::ReserveError::SlugTaken) => continue,
                Err(signup::ReserveError::NotHeld) => {
                    return Err(ApiError::new(
                        StatusCode::CONFLICT,
                        "approval_in_progress",
                        "This signup is no longer claimed by this request.",
                    ));
                }
                Err(signup::ReserveError::Database(error)) => return Err(ApiError::from(error)),
            }
        }
        row = selected.ok_or_else(|| {
            ApiError::new(
                StatusCode::CONFLICT,
                "tenant_name_taken",
                "No free workspace slug could be reserved for this signup.",
            )
        })?;
    }

    let name = row
        .tenant_name
        .clone()
        .unwrap_or_else(|| default_tenant_name(&row.email, &row.name, row.company.as_deref()));
    let slug = row
        .tenant_slug
        .clone()
        .ok_or_else(|| ApiError::internal("the approval has no reserved workspace slug"))?;
    let request_id = format!("signup-{id}");
    let adopt_tenant = row
        .tenant_id
        .map(|recorded| {
            TenantId::from_uuid(recorded)
                .map_err(|_| ApiError::internal("the recorded tenant id is nil"))
        })
        .transpose()?;
    let provisioned = match provision_tenant(
        state,
        ProvisionInput {
            name: &name,
            slug: &slug,
            email: &row.email,
            admin_name: &row.name,
            actor: None,
            request_id: Some(request_id.as_str()),
            adopt_tenant,
            send_email: true,
            sync_licence: true,
        },
    )
    .await
    {
        Ok(provisioned) => provisioned,
        Err(error) => {
            // A slug conflict means the name was taken after it was reserved: release the
            // reservation so the next approve picks the next candidate.
            if error.code() == "conflict" && adopt_tenant.is_none() {
                match signup::clear_slug(&state.pool, id, token).await {
                    Ok(()) => {}
                    Err(store_error) => {
                        tracing::warn!(
                            %store_error,
                            %id,
                            "could not release the reserved signup slug"
                        );
                    }
                }
            }
            return Err(error);
        }
    };
    let steps = approval_steps(&row.steps, &provisioned);
    let complete = provisioned.email_sent;
    let updated = signup::mark_approved(
        &state.pool,
        id,
        token,
        signup::ApprovalDecision {
            tenant: provisioned.tenant.as_uuid(),
            tenant_name: &name,
            tenant_slug: &slug,
            kc_user_id: provisioned.kc_user_id,
            steps: &steps,
            decided_by: actor.decided_by.as_deref(),
            decided_via: actor.decided_via,
            decider_actor: &actor.decider_actor,
            complete,
        },
    )
    .await?;
    let Some(updated) = updated else {
        let now = signup::load(&state.pool, id)
            .await?
            .ok_or_else(|| approval_not_found(id))?;
        if now.status.as_str() == "pending" {
            return Err(ApiError::new(
                StatusCode::CONFLICT,
                "approval_in_progress",
                "The approval claim was lost before the decision was recorded.",
            ));
        }
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "approval_not_pending",
            format!("Approval is already {}", now.status),
        ));
    };
    notify_signup_decision(state, &updated);
    Ok(updated)
}

async fn reject_signup_core(
    state: &AppState,
    id: Uuid,
    actor: &SignupActor,
) -> Result<SignupRow, ApiError> {
    let row = signup::load(&state.pool, id)
        .await?
        .ok_or_else(|| approval_not_found(id))?;
    if row.status.as_str() != "pending" {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "approval_not_pending",
            format!("Approval is already {}", row.status),
        ));
    }
    if row.approving_until.is_some_and(|until| until > Utc::now()) {
        return Err(ApiError::new(
            StatusCode::CONFLICT,
            "approval_in_progress",
            "This signup is being approved right now; reload in a moment.",
        ));
    }
    let repair_initial = json!({
        "state": "pending",
        "attempts": 0,
        "nextAttemptAt": null,
        "lastAttemptAt": null,
        "lastError": null,
    });
    let updated = signup::mark_rejected(
        &state.pool,
        id,
        signup::RejectDecision {
            decided_by: actor.decided_by.as_deref(),
            decided_via: actor.decided_via,
            decider_actor: &actor.decider_actor,
            repair_initial: &repair_initial,
        },
    )
    .await?;
    let Some(updated) = updated else {
        let now = signup::load(&state.pool, id)
            .await?
            .ok_or_else(|| approval_not_found(id))?;
        if now.status.as_str() == "pending" {
            return Err(ApiError::new(
                StatusCode::CONFLICT,
                "approval_in_progress",
                "This signup is being approved right now; reload in a moment.",
            ));
        }
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "approval_not_pending",
            format!("Approval is already {}", now.status),
        ));
    };
    notify_signup_decision(state, &updated);
    Ok(updated)
}

async fn retry_signup_core(state: &AppState, id: Uuid) -> Result<SignupRow, ApiError> {
    let row = signup::load(&state.pool, id)
        .await?
        .ok_or_else(|| approval_not_found(id))?;
    if row.status.as_str() != "approved" {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "approval_not_approved",
            format!(
                "Only an approved signup's steps can be retried (it is {}).",
                row.status
            ),
        ));
    }
    if row.steps_attempts >= signup::PROVISIONING_RETRY_BUDGET {
        return Err(ApiError::new(
            StatusCode::CONFLICT,
            "retry_budget_exhausted",
            format!(
                "The provisioning retry budget ({}) is exhausted; resolve the request instead.",
                signup::PROVISIONING_RETRY_BUDGET
            ),
        ));
    }
    let Some(recorded) = row.tenant_id else {
        return Err(ApiError::new(
            StatusCode::CONFLICT,
            "tenant_unverified",
            "The approved signup has no recorded tenant; resolve it by hand.",
        ));
    };
    let Some(slug) = row.tenant_slug.clone() else {
        return Err(ApiError::new(
            StatusCode::CONFLICT,
            "tenant_unverified",
            "The approved signup has no reserved workspace slug; resolve it by hand.",
        ));
    };
    let tenant = TenantId::from_uuid(recorded)
        .map_err(|_| ApiError::internal("the recorded tenant id is nil"))?;
    let name = row
        .tenant_name
        .clone()
        .unwrap_or_else(|| default_tenant_name(&row.email, &row.name, row.company.as_deref()));
    let send_email = email_state(&row) != "sent";
    let request_id = format!("signup-retry-{id}");
    let provisioned = match provision_tenant(
        state,
        ProvisionInput {
            name: &name,
            slug: &slug,
            email: &row.email,
            admin_name: &row.name,
            actor: None,
            request_id: Some(request_id.as_str()),
            adopt_tenant: Some(tenant),
            send_email,
            sync_licence: true,
        },
    )
    .await
    {
        Ok(provisioned) => provisioned,
        Err(error) => {
            let failed = merge_step(
                &row.steps,
                "provision",
                step_record(
                    "failed",
                    Some(error.code()),
                    Some(error.detail()),
                    Value::Null,
                ),
            );
            if let Err(store_error) = signup::record_step_failure(&state.pool, id, &failed).await {
                tracing::warn!(%store_error, %id, "could not record the failed signup retry");
            }
            return Err(error);
        }
    };
    let steps = approval_steps(&row.steps, &provisioned);
    let complete = !send_email || provisioned.email_sent;
    let updated = signup::update_after_retry(
        &state.pool,
        id,
        signup::RetryUpdate {
            tenant: provisioned.tenant.as_uuid(),
            tenant_name: &name,
            tenant_slug: &slug,
            kc_user_id: provisioned.kc_user_id,
            steps: &steps,
            complete,
        },
    )
    .await?;
    let Some(updated) = updated else {
        return Err(ApiError::new(
            StatusCode::CONFLICT,
            "approval_not_approved",
            "The approval is no longer approved.",
        ));
    };
    if !complete {
        // An unsent email step is a spent provisioning attempt (update_after_retry reset the
        // counter): once the budget is exhausted the request is stuck and can be resolved.
        signup::record_step_failure(&state.pool, id, &steps).await?;
        return signup::load(&state.pool, id)
            .await?
            .ok_or_else(|| ApiError::internal("the signup approval vanished after a retry"));
    }
    Ok(updated)
}

// ── removal and resolution ──────────────────────────────────────────────────────────────────

struct StepReport {
    status: &'static str,
    detail: Value,
}

fn removal_state_of(removal: &Value) -> &str {
    removal.get("state").and_then(Value::as_str).unwrap_or("")
}

fn removal_step_done(removal: &Value, step: &str) -> bool {
    removal
        .get("steps")
        .and_then(|steps| steps.get(step))
        .and_then(|record| record.get("status"))
        .and_then(Value::as_str)
        .is_some_and(|status| status == "ok" || status == "skipped")
}

fn record_removal_step(
    removal: &mut Value,
    step: &str,
    status: &str,
    code: Option<&str>,
    error: Option<&str>,
    detail: Value,
) {
    let Some(map) = removal.as_object_mut() else {
        return;
    };
    let steps = map.entry("steps").or_insert_with(|| json!({}));
    if let Some(steps_map) = steps.as_object_mut() {
        steps_map.insert(step.to_owned(), step_record(status, code, error, detail));
    }
}

/// The first user to remove: the id already recorded on the removal record, else the tenant's
/// first admin, else the signup email's `app_user` row (covers a retry after the membership went).
async fn removal_target_user(
    state: &AppState,
    row: &SignupRow,
    tenant: TenantId,
    removal: &Value,
) -> Result<Option<Uuid>, ApiError> {
    if let Some(id) = removal
        .get("target_user_id")
        .and_then(Value::as_str)
        .and_then(|value| Uuid::parse_str(value).ok())
    {
        return Ok(Some(id));
    }
    if let Some(id) = platform::first_admin_user(&state.pool, tenant)
        .await
        .map_err(platform_error)?
    {
        return Ok(Some(id));
    }
    platform::user_id_by_email(&state.pool, &row.email)
        .await
        .map_err(platform_error)
}

async fn removal_membership_step(
    state: &AppState,
    tenant: TenantId,
    target_user: Option<Uuid>,
) -> Result<StepReport, String> {
    let Some(user_id) = target_user else {
        return Ok(StepReport {
            status: "skipped",
            detail: json!({"reason": "no_first_user"}),
        });
    };
    let deleted = platform::delete_membership(&state.pool, tenant, user_id)
        .await
        .map_err(|error| error.to_string())?;
    Ok(StepReport {
        status: "ok",
        detail: json!({"user_id": user_id.to_string(), "deleted": deleted}),
    })
}

async fn removal_tenant_step(state: &AppState, tenant: TenantId) -> Result<StepReport, String> {
    let deleted = platform::delete_tenant(&state.pool, tenant)
        .await
        .map_err(|error| error.to_string())?;
    Ok(StepReport {
        status: "ok",
        detail: json!({
            "tenant_id": tenant.as_uuid().to_string(),
            "deleted": deleted,
            "already_absent": !deleted,
        }),
    })
}

async fn removal_user_step(
    state: &AppState,
    target_user: Option<Uuid>,
) -> Result<StepReport, String> {
    let Some(user_id) = target_user else {
        return Ok(StepReport {
            status: "skipped",
            detail: json!({"reason": "no_first_user"}),
        });
    };
    let deleted = platform::delete_user(&state.pool, user_id)
        .await
        .map_err(|error| error.to_string())?;
    Ok(StepReport {
        status: "ok",
        detail: json!({
            "user_id": user_id.to_string(),
            "deleted": deleted,
            "already_absent": !deleted,
        }),
    })
}

async fn removal_tokens_step(state: &AppState, tenant: TenantId) -> Result<StepReport, String> {
    let mut tx = conveyor_store::begin_scoped(&state.pool, tenant)
        .await
        .map_err(|error| error.to_string())?;
    let deleted =
        conveyor_store::secret::delete_named_tx(&mut tx, tenant, LICENCE_TOKEN_SECRET_NAME)
            .await
            .map_err(|error| error.to_string())?;
    tx.commit().await.map_err(|error| error.to_string())?;
    Ok(StepReport {
        status: "ok",
        detail: json!({"secret_name": LICENCE_TOKEN_SECRET_NAME, "deleted": deleted}),
    })
}

/// Execute (or resume) one approval's removal under a Postgres session advisory lock keyed by
/// the approval id, so two concurrent removal/removal-retry calls cannot interleave steps or
/// overwrite each other's `attempts` (the loser gets 409 `removal_in_progress`).
async fn execute_removal_steps(
    state: &AppState,
    row: SignupRow,
    actor: &SignupActor,
) -> Result<SignupRow, ApiError> {
    let mut lock_conn =
        state.pool.acquire().await.map_err(|error| {
            ApiError::internal(format!("removal lock connection failed: {error}"))
        })?;
    let lock_key = row.id.as_u128() as i64;
    let locked: bool = sqlx::query_scalar("SELECT pg_try_advisory_lock($1)")
        .bind(lock_key)
        .fetch_one(&mut *lock_conn)
        .await
        .map_err(|error| ApiError::internal(format!("removal lock failed: {error}")))?;
    if !locked {
        return Err(ApiError::new(
            StatusCode::CONFLICT,
            "removal_in_progress",
            "Another removal execution is in progress for this approval; retry shortly.",
        ));
    }
    let result = run_removal_steps(state, row, actor).await;
    let _ = sqlx::query_scalar::<_, bool>("SELECT pg_advisory_unlock($1)")
        .bind(lock_key)
        .fetch_one(&mut *lock_conn)
        .await;
    drop(lock_conn);
    result
}

/// Execute (or resume) the removal steps recorded on `row.removal`, one committed step at a
/// time so a failure leaves an honest `failed` record with the finished steps preserved.
async fn run_removal_steps(
    state: &AppState,
    mut row: SignupRow,
    actor: &SignupActor,
) -> Result<SignupRow, ApiError> {
    let tenant_uuid = row.tenant_id.ok_or_else(|| {
        ApiError::new(
            StatusCode::CONFLICT,
            "tenant_unverified",
            "The removal record has no recorded tenant.",
        )
    })?;
    let tenant = TenantId::from_uuid(tenant_uuid)
        .map_err(|_| ApiError::internal("the recorded tenant id is nil"))?;
    let mut removal = row.removal.clone().unwrap_or_else(|| json!({}));
    let now = Utc::now();
    let attempts = removal.get("attempts").and_then(Value::as_i64).unwrap_or(0) + 1;
    if let Some(map) = removal.as_object_mut() {
        map.insert("state".to_owned(), json!("pending"));
        map.insert("attempts".to_owned(), json!(attempts));
        map.insert("last_attempt_at".to_owned(), json!(now.to_rfc3339()));
        map.insert(
            "last_attempt_by".to_owned(),
            json!(actor.decided_by.clone()),
        );
        map.insert(
            "last_attempt_actor".to_owned(),
            json!(actor.decider_actor.clone()),
        );
        map.insert("updated_at".to_owned(), json!(now.to_rfc3339()));
    }
    let target_user = removal_target_user(state, &row, tenant, &removal).await?;
    if let Some(user_id) = target_user
        && let Some(map) = removal.as_object_mut()
    {
        map.insert("target_user_id".to_owned(), json!(user_id.to_string()));
    }
    if let Some(updated) = signup::update_removal(&state.pool, row.id, &removal).await? {
        row = updated;
    }
    for step in REMOVAL_STEPS {
        if removal_step_done(&removal, step) {
            continue;
        }
        let outcome = match step {
            "membership" => removal_membership_step(state, tenant, target_user).await,
            "tenant" => removal_tenant_step(state, tenant).await,
            "user" => removal_user_step(state, target_user).await,
            "tokens" => removal_tokens_step(state, tenant).await,
            _ => unreachable!(),
        };
        match outcome {
            Ok(report) => {
                record_removal_step(&mut removal, step, report.status, None, None, report.detail);
                if let Some(updated) = signup::update_removal(&state.pool, row.id, &removal).await?
                {
                    row = updated;
                }
            }
            Err(detail) => {
                record_removal_step(
                    &mut removal,
                    step,
                    "failed",
                    Some("removal_step_failed"),
                    Some(&detail),
                    Value::Null,
                );
                if let Some(map) = removal.as_object_mut() {
                    map.insert("state".to_owned(), json!("failed"));
                    map.insert("failed_step".to_owned(), json!(step));
                    map.insert(
                        "last_error".to_owned(),
                        json!({
                            "step": step,
                            "error": detail,
                            "at": Utc::now().to_rfc3339(),
                        }),
                    );
                    map.insert("updated_at".to_owned(), json!(Utc::now().to_rfc3339()));
                }
                if let Err(store_error) =
                    signup::update_removal(&state.pool, row.id, &removal).await
                {
                    tracing::warn!(
                        %store_error,
                        id = %row.id,
                        "could not record the failed removal"
                    );
                }
                return Err(ApiError::new(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "removal_failed",
                    format!(
                        "Removal step '{step}' failed; the request is marked failed and \
                         removal-retry converges it."
                    ),
                ));
            }
        }
    }
    let now = Utc::now();
    if let Some(map) = removal.as_object_mut() {
        map.insert("state".to_owned(), json!("removed"));
        map.insert("outcome".to_owned(), json!("removed"));
        map.insert("executed_at".to_owned(), json!(now.to_rfc3339()));
        map.insert("completed_at".to_owned(), json!(now.to_rfc3339()));
        map.insert("updated_at".to_owned(), json!(now.to_rfc3339()));
    }
    let updated = signup::update_removal(&state.pool, row.id, &removal).await?;
    updated.ok_or_else(|| ApiError::internal("the signup row vanished during removal"))
}

async fn start_removal(
    state: &AppState,
    id: Uuid,
    reason: Option<&str>,
    actor: &SignupActor,
) -> Result<SignupRow, ApiError> {
    let row = signup::load(&state.pool, id)
        .await?
        .ok_or_else(|| approval_not_found(id))?;
    if row.status.as_str() == "removed" {
        if let Some(removal) = row.removal.as_ref() {
            let removal_state = removal_state_of(removal);
            if removal_state == "removed" {
                return Ok(row);
            }
            if matches!(removal_state, "pending" | "failed" | "blocked") {
                return Err(ApiError::new(
                    StatusCode::CONFLICT,
                    "removal_in_progress",
                    "A removal is already recorded for this approval; use removal-retry.",
                ));
            }
            return Err(ApiError::new(
                StatusCode::BAD_REQUEST,
                "removal_not_allowed",
                format!("This approval is already closed (removal state '{removal_state}')."),
            ));
        }
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "removal_not_allowed",
            "This approval is already removed.",
        ));
    }
    if row.status.as_str() != "approved" {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "approval_not_approved",
            format!(
                "Only an approved signup can be removed (it is {}).",
                row.status
            ),
        ));
    }
    if row.removal.is_some() {
        return Err(ApiError::new(
            StatusCode::CONFLICT,
            "removal_in_progress",
            "A removal is already recorded for this approval; use removal-retry.",
        ));
    }
    let Some(tenant_uuid) = row.tenant_id else {
        return Err(ApiError::new(
            StatusCode::CONFLICT,
            "tenant_unverified",
            "The approved signup has no recorded tenant to remove; resolve it instead.",
        ));
    };
    let tenant = TenantId::from_uuid(tenant_uuid)
        .map_err(|_| ApiError::internal("the recorded tenant id is nil"))?;
    let target_user = platform::first_admin_user(&state.pool, tenant)
        .await
        .map_err(platform_error)?;
    let now = Utc::now();
    let mut removal = json!({
        "state": "pending",
        "kind": "removal",
        "approved_at": now.to_rfc3339(),
        "approved_by": actor.decided_by.clone(),
        "approved_actor": actor.decider_actor.clone(),
        "approved_via": actor.decided_via,
        "reason": reason,
        "execution": {
            "scope": "local",
            "upstream": "not-called: the provisioning client exposes no tenant-removal method",
        },
        "attempts": 0,
        "steps": {},
    });
    if let Some(user_id) = target_user
        && let Some(map) = removal.as_object_mut()
    {
        map.insert("target_user_id".to_owned(), json!(user_id.to_string()));
    }
    let Some(claimed) = signup::mark_removed(&state.pool, id, &removal).await? else {
        let current = signup::load(&state.pool, id)
            .await?
            .ok_or_else(|| approval_not_found(id))?;
        return Err(ApiError::new(
            StatusCode::CONFLICT,
            "removal_in_progress",
            format!(
                "The approval moved before the removal was recorded (it is {}).",
                current.status
            ),
        ));
    };
    execute_removal_steps(state, claimed, actor).await
}

async fn retry_removal_core(
    state: &AppState,
    id: Uuid,
    actor: &SignupActor,
) -> Result<SignupRow, ApiError> {
    let row = signup::load(&state.pool, id)
        .await?
        .ok_or_else(|| approval_not_found(id))?;
    if row.status.as_str() != "removed" {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "removal_not_recorded",
            format!(
                "Only a recorded removal can be retried (the approval is {}).",
                row.status
            ),
        ));
    }
    let Some(removal) = row.removal.as_ref() else {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "removal_not_recorded",
            "This approval has no removal record to retry.",
        ));
    };
    let removal_state = removal_state_of(removal).to_owned();
    match removal_state.as_str() {
        "removed" => return Ok(row),
        "pending" | "failed" | "blocked" => {}
        "resolved" => {
            return Err(ApiError::new(
                StatusCode::BAD_REQUEST,
                "removal_not_recorded",
                "This approval was resolved, not a removal; nothing to retry.",
            ));
        }
        other => {
            return Err(ApiError::new(
                StatusCode::BAD_REQUEST,
                "removal_not_recorded",
                format!("The removal record is in state '{other}', not retryable."),
            ));
        }
    }
    execute_removal_steps(state, row, actor).await
}

fn provisioning_incomplete(row: &SignupRow) -> bool {
    row.tenant_id.is_none()
        || !steps_not_ok(row).is_empty()
        || row
            .steps
            .get("provision")
            .and_then(|record| record.get("status"))
            .and_then(Value::as_str)
            != Some("ok")
}

async fn resolve_stuck_core(
    state: &AppState,
    id: Uuid,
    outcome: &str,
    reason: Option<&str>,
    evidence: &[String],
    actor: &SignupActor,
) -> Result<SignupRow, ApiError> {
    let row = signup::load(&state.pool, id)
        .await?
        .ok_or_else(|| approval_not_found(id))?;
    if row.status.as_str() != "approved" {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "approval_not_approved",
            format!(
                "Only an approved signup can be resolved (it is {}).",
                row.status
            ),
        ));
    }
    if row.removal.is_some() {
        return Err(ApiError::new(
            StatusCode::CONFLICT,
            "resolve_not_applicable",
            "This approval already records a removal or resolution.",
        ));
    }
    if !provisioning_incomplete(&row) {
        return Err(ApiError::new(
            StatusCode::CONFLICT,
            "request_not_stuck",
            "This approved signup completed provisioning; there is nothing to resolve.",
        ));
    }
    if row.steps_attempts < signup::PROVISIONING_RETRY_BUDGET {
        return Err(ApiError::new(
            StatusCode::CONFLICT,
            "retry_budget_not_exhausted",
            format!(
                "The request has used {} of {} provisioning attempts; retry it instead.",
                row.steps_attempts,
                signup::PROVISIONING_RETRY_BUDGET
            ),
        ));
    }
    let now = Utc::now();
    let pending_steps = steps_not_ok(&row);
    let resolution = json!({
        "state": "resolved",
        "kind": "resolve",
        "outcome": outcome,
        "resolved_at": now.to_rfc3339(),
        "resolved_by": actor.decided_by.clone(),
        "resolved_actor": actor.decider_actor.clone(),
        "resolved_via": actor.decided_via,
        "reason": reason,
        "evidence": evidence,
        "retry_budget": signup::PROVISIONING_RETRY_BUDGET,
        "attempts": row.steps_attempts,
        "pending_steps": pending_steps,
    });
    let Some(updated) = signup::mark_removed(&state.pool, id, &resolution).await? else {
        let current = signup::load(&state.pool, id)
            .await?
            .ok_or_else(|| approval_not_found(id))?;
        return Err(ApiError::new(
            StatusCode::CONFLICT,
            "resolve_not_applicable",
            format!(
                "The approval moved before the resolution was recorded (it is {}).",
                current.status
            ),
        ));
    };
    Ok(updated)
}

fn validate_evidence_refs(raw: &[String]) -> Result<Vec<String>, ApiError> {
    if raw.len() > EVIDENCE_REFS_MAX {
        return Err(invalid(format!(
            "evidence must contain at most {EVIDENCE_REFS_MAX} references"
        )));
    }
    let mut refs = Vec::with_capacity(raw.len());
    for value in raw {
        let cleaned = validate_single_line(
            Some(value.as_str()),
            "evidence",
            EVIDENCE_REF_MAX,
            true,
            800,
        )?
        .ok_or_else(|| invalid("evidence references must not be empty"))?;
        refs.push(cleaned);
    }
    Ok(refs)
}

// ── Telegram sender ─────────────────────────────────────────────────────────────────────────

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct TelegramEntity {
    #[serde(rename = "type")]
    kind: &'static str,
    offset: usize,
    length: usize,
}

#[derive(Default)]
struct TelegramMessage {
    text: String,
    entities: Vec<TelegramEntity>,
}

impl TelegramMessage {
    fn new() -> Self {
        Self {
            text: String::new(),
            entities: Vec::new(),
        }
    }

    fn plain(&mut self, text: &str) -> &mut Self {
        self.text.push_str(text);
        self
    }

    fn field(&mut self, label: &str, value: Option<&str>, max: usize) -> &mut Self {
        let value = excerpt(value.unwrap_or(""), max);
        self.text.push_str(label);
        self.text.push_str(": ");
        if value.is_empty() {
            self.text.push_str("—\n");
            return self;
        }
        let offset = self.text.encode_utf16().count();
        let length = value.encode_utf16().count();
        self.entities.push(TelegramEntity {
            kind: "code",
            offset,
            length,
        });
        self.text.push_str(&value);
        self.text.push('\n');
        self
    }
}

#[derive(Clone, Copy)]
enum SignupCallback {
    Approve,
    Reject,
}

fn signup_callback_data(id: Uuid, action: SignupCallback) -> String {
    let suffix = match action {
        SignupCallback::Approve => "a",
        SignupCallback::Reject => "r",
    };
    format!("ea1:{SIGNUP_APP_KEY}:{suffix}:{id}")
}

struct NewSignupNotice<'a> {
    id: Uuid,
    source: &'a str,
    pending_total: Option<i64>,
    email: &'a str,
    name: &'a str,
    company: Option<&'a str>,
    message: Option<&'a str>,
    locale: Option<&'a str>,
}

struct DecisionNotice<'a> {
    id: Uuid,
    outcome: &'a str,
    email: &'a str,
    name: &'a str,
    tenant_id: Option<String>,
    tenant_name: Option<&'a str>,
    tenant_slug: Option<&'a str>,
    decided_via: Option<&'a str>,
    email_state: &'a str,
    not_ok: Vec<StepNotOkView>,
}

fn base_payload(cfg: &SignupTelegramConfig, message: &TelegramMessage) -> Value {
    json!({
        "chat_id": &cfg.chat_id,
        "message_thread_id": cfg.thread_id,
        "text": message.text.trim_end_matches('\n'),
        "entities": message.entities.clone(),
        "link_preview_options": {"is_disabled": true},
    })
}

fn new_signup_payload(
    cfg: &SignupTelegramConfig,
    public_url: Option<&str>,
    notice: &NewSignupNotice<'_>,
) -> Value {
    let mut message = TelegramMessage::new();
    message.plain("New fr (conveyor) early-access signup\n\n");
    message.field("Name", Some(notice.name), TELEGRAM_FIELD_MAX);
    message.field("Email", Some(notice.email), TELEGRAM_FIELD_MAX);
    message.field("Company", notice.company, TELEGRAM_FIELD_MAX);
    message.plain(&format!("Source: {}\n", notice.source));
    message.plain(&format!(
        "Language: {}\n",
        notice.locale.unwrap_or("— (en)")
    ));
    message.plain("Trusted via: website/chat intake (service account)\n");
    if let Some(text) = notice
        .message
        .filter(|value| !single_line(value).is_empty())
    {
        message.field("Message", Some(text), TELEGRAM_MESSAGE_EXCERPT_MAX);
    }
    let pending = notice
        .pending_total
        .map(|total| total.to_string())
        .unwrap_or_else(|| "—".to_owned());
    message.plain(&format!("Pending signups: {pending}\n"));
    message.plain(&format!("Signup id: {}\n\n", notice.id));
    message.plain(
        "Approve creates the workspace now (default name, conveyor bundle) and emails the \
         set-password link. Open in conveyor to choose the workspace name first.",
    );
    let mut payload = base_payload(cfg, &message);
    let mut rows = vec![json!([
        {
            "text": "Approve",
            "callback_data": signup_callback_data(notice.id, SignupCallback::Approve),
        },
        {
            "text": "Reject",
            "callback_data": signup_callback_data(notice.id, SignupCallback::Reject),
        },
    ])];
    if let Some(public_url) = public_url.filter(|url| !url.is_empty()) {
        rows.push(json!([{
            "text": "Open in conveyor",
            "url": format!(
                "{}/platform?signup={}",
                public_url.trim_end_matches('/'),
                notice.id
            ),
        }]));
    }
    if let Some(object) = payload.as_object_mut() {
        object.insert("reply_markup".to_owned(), json!({"inline_keyboard": rows}));
    }
    payload
}

fn decision_payload(cfg: &SignupTelegramConfig, notice: &DecisionNotice<'_>) -> Value {
    let mut message = TelegramMessage::new();
    message.plain(&format!("fr signup {}\n\n", notice.outcome));
    message.field("Name", Some(notice.name), TELEGRAM_FIELD_MAX);
    message.field("Email", Some(notice.email), TELEGRAM_FIELD_MAX);
    if let Some(via) = notice.decided_via {
        message.plain(&format!("Decided via: {via}\n"));
    }
    if notice.outcome == "approved" {
        message.field("Workspace", notice.tenant_name, TELEGRAM_FIELD_MAX);
        message.field("Slug", notice.tenant_slug, TELEGRAM_FIELD_MAX);
        message.plain(&format!(
            "Tenant id: {}\n",
            notice.tenant_id.as_deref().unwrap_or("—")
        ));
        if notice.email_state == "sent" {
            message.plain("Set-password email sent.\n");
        } else {
            message.plain(
                "The set-password email follows once every provisioning step is ok \
                 (retried automatically).\n",
            );
        }
        if notice.not_ok.is_empty() {
            message.plain("Provisioning: all steps ok.\n");
        } else {
            message.plain("Provisioning steps NOT ok:\n");
            for step in &notice.not_ok {
                let code = step
                    .code
                    .as_ref()
                    .map(|code| format!(" ({code})"))
                    .unwrap_or_default();
                message.plain(&format!("  - {}: {}{}\n", step.step, step.status, code));
            }
        }
    }
    message.plain(&format!("Signup id: {}", notice.id));
    base_payload(cfg, &message)
}

fn notify_new_signup(state: &AppState, row: &SignupRow, pending_total: i64) {
    let Some(telegram) = state.config.signup_telegram_config() else {
        return;
    };
    let notice = NewSignupNotice {
        id: row.id,
        source: &row.source,
        pending_total: Some(pending_total),
        email: &row.email,
        name: &row.name,
        company: row.company.as_deref(),
        message: row.message.as_deref(),
        locale: row.locale.as_deref(),
    };
    let payload = new_signup_payload(
        &telegram,
        state.config.signup_public_url.as_deref(),
        &notice,
    );
    send_telegram_fire_and_forget(telegram, payload);
}

fn notify_signup_decision(state: &AppState, row: &SignupRow) {
    let Some(telegram) = state.config.signup_telegram_config() else {
        return;
    };
    let outcome = if row.status.as_str() == "rejected" {
        "rejected"
    } else {
        "approved"
    };
    let notice = DecisionNotice {
        id: row.id,
        outcome,
        email: &row.email,
        name: &row.name,
        tenant_id: row.tenant_id.map(|id| id.to_string()),
        tenant_name: row.tenant_name.as_deref(),
        tenant_slug: row.tenant_slug.as_deref(),
        decided_via: row.decided_via.as_deref(),
        email_state: email_state(row),
        not_ok: steps_not_ok(row),
    };
    let payload = decision_payload(&telegram, &notice);
    send_telegram_fire_and_forget(telegram, payload);
}

fn redact_token(text: &str, token: &str) -> String {
    if token.is_empty() {
        text.to_owned()
    } else {
        text.replace(token, "<redacted>")
    }
}

fn send_telegram_fire_and_forget(cfg: SignupTelegramConfig, payload: Value) {
    tokio::spawn(async move {
        if !conveyor_auth::url::is_secure_service_url(&cfg.api_base) {
            tracing::warn!(
                "signup telegram: refusing to send a bot token over a non-secure api base"
            );
            return;
        }
        let url = format!(
            "{}/bot{}/sendMessage",
            cfg.api_base.trim_end_matches('/'),
            cfg.bot_token
        );
        let client = match reqwest::Client::builder().timeout(TELEGRAM_TIMEOUT).build() {
            Ok(client) => client,
            Err(error) => {
                tracing::warn!(
                    error = %redact_token(&error.to_string(), &cfg.bot_token),
                    "signup telegram: HTTP client could not be built"
                );
                return;
            }
        };
        match client.post(&url).json(&payload).send().await {
            Ok(response) if response.status().is_success() => {}
            Ok(response) => {
                let status = response.status().as_u16();
                let body = response.text().await.unwrap_or_default();
                let description = serde_json::from_str::<Value>(&body)
                    .ok()
                    .and_then(|value| {
                        value
                            .get("description")
                            .and_then(Value::as_str)
                            .map(str::to_owned)
                    })
                    .unwrap_or_default();
                tracing::warn!(
                    status,
                    description = %redact_token(&description, &cfg.bot_token),
                    "signup telegram: send failed"
                );
            }
            Err(error) => {
                let message = redact_token(&error.without_url().to_string(), &cfg.bot_token);
                tracing::warn!(error = %message, "signup telegram: send failed");
            }
        }
    });
}

// ── text and naming helpers ────────────────────────────────────────────────────────────────

fn is_format_char(ch: char) -> bool {
    matches!(
        ch as u32,
        0x00AD
            | 0x061C
            | 0x180E
            | 0x200B..=0x200F
            | 0x202A..=0x202E
            | 0x2060..=0x2064
            | 0x2066..=0x206F
            | 0xFEFF
    )
}

fn is_line_separator(ch: char) -> bool {
    matches!(ch, '\u{2028}' | '\u{2029}')
}

/// Strip control/format characters, collapse whitespace and trim; never returns a line break.
fn single_line(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        if ch.is_control() || is_line_separator(ch) {
            out.push(' ');
        } else if !is_format_char(ch) {
            out.push(ch);
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Strip control/format characters except newlines; normalise line endings and trim.
fn multi_line(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut chars = value.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\r' => {
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
                out.push('\n');
            }
            '\t' => out.push(' '),
            '\n' => out.push('\n'),
            _ if is_line_separator(ch) => out.push('\n'),
            _ if ch.is_control() => {}
            _ if is_format_char(ch) => {}
            _ => out.push(ch),
        }
    }
    out.trim().to_owned()
}

/// First `max` code points on one line, with `…` when cut.
fn excerpt(value: &str, max: usize) -> String {
    let flat = single_line(value);
    let count = flat.chars().count();
    if count > max {
        let mut out: String = flat.chars().take(max).collect();
        out.push('…');
        out
    } else {
        flat
    }
}

/// A caller-supplied language tag → one of the eight theme locales, or `None`.
fn normalise_signup_locale(raw: Option<&str>) -> Option<&'static str> {
    let raw = raw?.trim().to_ascii_lowercase();
    let primary = raw.split(['-', '_']).next().unwrap_or("");
    SIGNUP_LOCALES
        .iter()
        .copied()
        .find(|locale| *locale == primary)
}

const PUBLIC_EMAIL_DOMAINS: &[&str] = &[
    "gmail.com",
    "googlemail.com",
    "outlook.com",
    "hotmail.com",
    "live.com",
    "msn.com",
    "yahoo.com",
    "ymail.com",
    "icloud.com",
    "me.com",
    "mac.com",
    "aol.com",
    "proton.me",
    "protonmail.com",
    "pm.me",
    "gmx.com",
    "gmx.de",
    "gmx.net",
    "web.de",
    "mail.com",
    "zoho.com",
    "yandex.com",
    "yandex.ru",
    "hey.com",
    "fastmail.com",
    "tutanota.com",
    "tuta.io",
    "hotmail.co.uk",
    "yahoo.co.uk",
    "live.nl",
    "hotmail.nl",
    "ziggo.nl",
    "kpnmail.nl",
    "xs4all.nl",
    "planet.nl",
    "home.nl",
    "outlook.de",
    "t-online.de",
    "freenet.de",
    "orange.fr",
    "free.fr",
    "laposte.net",
    "wp.pl",
    "o2.pl",
    "onet.pl",
    "interia.pl",
    "libero.it",
    "qq.com",
    "163.com",
];

const SECOND_LEVEL: &[&str] = &["co", "com", "org", "net", "ac", "gov", "edu", "ltd", "plc"];

fn email_domain(email: &str) -> Option<String> {
    let (_, domain) = email.rsplit_once('@')?;
    let domain = domain.trim().to_ascii_lowercase();
    if domain.is_empty() {
        None
    } else {
        Some(domain)
    }
}

fn organisation_of_domain(domain: &str) -> Option<String> {
    let labels: Vec<&str> = domain
        .split('.')
        .filter(|label| !label.is_empty())
        .collect();
    if labels.len() < 2 {
        return None;
    }
    let last = labels[labels.len() - 1];
    let second = labels[labels.len() - 2];
    if labels.len() >= 3 && last.len() == 2 && SECOND_LEVEL.contains(&second) {
        Some(labels[labels.len() - 3].to_owned())
    } else {
        Some(second.to_owned())
    }
}

fn default_tenant_name(email: &str, name: &str, company: Option<&str>) -> String {
    if let Some(company) = company.map(single_line).filter(|value| !value.is_empty()) {
        return company;
    }
    if let Some(domain) = email_domain(email)
        && !PUBLIC_EMAIL_DOMAINS.contains(&domain.as_str())
        && let Some(org) = organisation_of_domain(&domain)
    {
        return org;
    }
    let name = single_line(name);
    if !name.is_empty() {
        return name;
    }
    email
        .split('@')
        .next()
        .map(str::trim)
        .filter(|local| !local.is_empty())
        .unwrap_or("workspace")
        .to_owned()
}

fn truncate_chars(value: &str, max: usize) -> String {
    value.chars().take(max).collect()
}

/// A tenant slug base (`^[a-z0-9-]{2,40}$`; ≤ 36 chars leaving room for a `-10` suffix).
fn slugify(name: &str) -> String {
    let mut out = String::new();
    let mut last_dash = false;
    for ch in name.chars() {
        let lower = ch.to_ascii_lowercase();
        if lower.is_ascii_alphanumeric() {
            out.push(lower);
            last_dash = false;
        } else if !last_dash && !out.is_empty() {
            out.push('-');
            last_dash = true;
        }
    }
    let trimmed = out.trim_matches('-');
    let truncated: String = trimmed.chars().take(36).collect();
    let trimmed = truncated.trim_end_matches('-');
    match trimmed.chars().count() {
        0 => "workspace".to_owned(),
        1 => format!("{trimmed}-ws"),
        _ => trimmed.to_owned(),
    }
}

fn slug_candidates(base: &str) -> Vec<String> {
    let mut candidates = vec![base.to_owned()];
    for index in 2..=10 {
        candidates.push(format!("{base}-{index}"));
    }
    candidates
}

/// Plain text ≤ 200 characters for the Telegram decision answer.
fn summary(text: &str) -> String {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() > 200 {
        let mut truncated: String = flat.chars().take(199).collect();
        truncated.push('…');
        truncated
    } else {
        flat
    }
}

fn decided_summary(row: &SignupRow) -> String {
    let mut text = format!("Already {}: {}", row.status, row.email);
    if row.status.as_str() == "approved"
        && let Some(tenant_id) = row.tenant_id
    {
        let workspace = row
            .tenant_slug
            .clone()
            .unwrap_or_else(|| tenant_id.to_string());
        text.push_str(&format!(" (workspace {workspace})"));
    }
    text.push('.');
    summary(&text)
}

fn already_decided_response(row: &SignupRow) -> TelegramDecisionResponse {
    TelegramDecisionResponse {
        status: "already_decided".to_owned(),
        tenant_id: if row.status.as_str() == "approved" {
            row.tenant_id.map(|id| id.to_string())
        } else {
            None
        },
        outcome: Some(row.status.clone()),
        code: None,
        summary: Some(decided_summary(row)),
    }
}

// ── request validation ─────────────────────────────────────────────────────────────────────

fn validate_email(raw: Option<&str>) -> Result<String, ApiError> {
    let email = raw.unwrap_or("").trim();
    if email.is_empty() || email.chars().count() > 320 || email.contains(char::is_whitespace) {
        return Err(invalid("email must be a valid address"));
    }
    let mut parts = email.split('@');
    let (Some(local), Some(domain), None) = (parts.next(), parts.next(), parts.next()) else {
        return Err(invalid("email must be a single email address"));
    };
    if local.is_empty() || domain.is_empty() || !domain.contains('.') {
        return Err(invalid("email must be a single email address"));
    }
    Ok(email.to_owned())
}

fn validate_single_line(
    raw: Option<&str>,
    field: &str,
    max: usize,
    required: bool,
    raw_max: usize,
) -> Result<Option<String>, ApiError> {
    let raw = raw.unwrap_or("");
    if raw.chars().count() > raw_max {
        return Err(invalid(format!("{field} is too long")));
    }
    let clean = single_line(raw);
    if clean.chars().count() > max {
        return Err(invalid(format!("{field} must be at most {max} characters")));
    }
    if clean.is_empty() {
        if required {
            Err(invalid(format!("{field} must not be empty")))
        } else {
            Ok(None)
        }
    } else {
        Ok(Some(clean))
    }
}

fn validate_multi_line(
    raw: Option<&str>,
    field: &str,
    max: usize,
    raw_max: usize,
) -> Result<Option<String>, ApiError> {
    let raw = raw.unwrap_or("");
    if raw.chars().count() > raw_max {
        return Err(invalid(format!("{field} is too long")));
    }
    let clean = multi_line(raw);
    if clean.chars().count() > max {
        return Err(invalid(format!("{field} must be at most {max} characters")));
    }
    if clean.is_empty() {
        Ok(None)
    } else {
        Ok(Some(clean))
    }
}

// ── handlers ───────────────────────────────────────────────────────────────────────────────

/// `POST /api/signup-approvals/intake` — queue an early-access request (service door).
#[utoipa::path(
    post,
    path = "/api/signup-approvals/intake",
    tag = "signup",
    request_body = inline(Value),
    responses(
        (status = 202, description = "Queued (or already pending)", body = SignupIntakeResponse),
        (status = 401, description = "Missing or invalid service token"),
        (status = 403, description = "Service token not allowed at the intake door"),
        (status = 422, description = "Invalid request body"),
        (status = 503, description = "Signup is disabled or the queue is full")
    )
)]
pub async fn intake(
    State(state): State<AppState>,
    IntakeCaller(caller): IntakeCaller,
    body: Bytes,
) -> Result<(StatusCode, Json<SignupIntakeResponse>), ApiError> {
    let parsed: IntakeBody = parse_json_body(&body)?;

    let email = validate_email(parsed.email.as_deref())?;
    let name = validate_single_line(parsed.name.as_deref(), "name", 160, true, 640)?
        .ok_or_else(|| invalid("name must not be empty"))?;
    let company = validate_single_line(parsed.company.as_deref(), "company", 160, false, 640)?;
    let message = validate_multi_line(parsed.message.as_deref(), "message", 2000, 8000)?;
    let source = match parsed
        .source
        .as_deref()
        .map(|value| value.trim().to_ascii_lowercase())
    {
        Some(value) if value == "web" || value == "chat" => value,
        _ => return Err(invalid("source must be one of web, chat")),
    };
    let locale = normalise_signup_locale(parsed.locale.as_deref());

    let pending = signup::pending_count(&state.pool).await?;
    if pending >= state.config.signup_queue_max_pending {
        tracing::warn!(pending, client = %caller.azp, "signup queue is full");
        return Err(ApiError::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "signup_queue_full",
            "Sign-up requests are temporarily closed.",
        ));
    }

    let inserted = signup::insert_pending(
        &state.pool,
        signup::NewSignup {
            email: &email,
            name: &name,
            company: company.as_deref(),
            message: message.as_deref(),
            locale,
            source: &source,
            intake_client: Some(&caller.azp),
        },
    )
    .await?;
    let Some(row) = inserted else {
        return Ok((
            StatusCode::ACCEPTED,
            Json(SignupIntakeResponse {
                status: "already_pending".to_owned(),
            }),
        ));
    };
    notify_new_signup(&state, &row, pending + 1);
    Ok((
        StatusCode::ACCEPTED,
        Json(SignupIntakeResponse {
            status: "queued".to_owned(),
        }),
    ))
}

/// `POST /api/signup-approvals/{id}/telegram-decision` — relay the bound approver's tap.
#[utoipa::path(
    post,
    path = "/api/signup-approvals/{id}/telegram-decision",
    tag = "signup",
    params(("id" = Uuid, Path, description = "Signup approval id")),
    request_body = inline(Value),
    responses(
        (status = 200, description = "Decision recorded or already decided", body = TelegramDecisionResponse),
        (status = 401, description = "Missing or invalid service token"),
        (status = 403, description = "Service token or Telegram user not allowed"),
        (status = 404, description = "No such signup approval"),
        (status = 422, description = "Invalid request body"),
        (status = 503, description = "Signup is disabled")
    )
)]
pub async fn telegram_decision(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    DeciderCaller(caller): DeciderCaller,
    body: Bytes,
) -> Result<(StatusCode, Json<TelegramDecisionResponse>), ApiError> {
    let parsed: TelegramDecisionBody = parse_json_body(&body)?;
    let action = match parsed.action.as_deref().map(str::trim) {
        Some(value) if value == "approve" || value == "reject" => value.to_owned(),
        _ => return Err(invalid("action must be one of approve, reject")),
    };
    let telegram_user_id = parsed
        .telegram_user_id
        .filter(|id| *id > 0 && *id <= MAX_TELEGRAM_USER_ID)
        .ok_or_else(|| invalid("telegramUserId must be a positive integer"))?;
    if !state.config.signup_approver_ids.is_empty()
        && !state.config.signup_approver_ids.contains(&telegram_user_id)
    {
        return Err(ApiError::new(
            StatusCode::FORBIDDEN,
            "signup_approver_required",
            "this Telegram user is not a configured signup approver",
        ));
    }

    let Some(row) = signup::load(&state.pool, id).await? else {
        return Err(approval_not_found(id));
    };
    if row.status.as_str() != "pending" {
        return Ok((StatusCode::OK, Json(already_decided_response(&row))));
    }
    let actor = SignupActor {
        decided_by: None,
        decided_via: "telegram",
        decider_actor: format!("telegram:{telegram_user_id}"),
    };
    tracing::info!(
        %id,
        action = %action,
        telegram_user_id,
        azp = %caller.azp,
        subject = %caller.subject,
        "telegram signup decision received"
    );
    if action == "reject" {
        return match reject_signup_core(&state, id, &actor).await {
            Ok(updated) => Ok((
                StatusCode::OK,
                Json(TelegramDecisionResponse {
                    status: "rejected".to_owned(),
                    tenant_id: None,
                    outcome: None,
                    code: None,
                    summary: Some(summary(&format!("Rejected: {}.", updated.email))),
                }),
            )),
            Err(error) if error.code() == "approval_not_pending" => {
                let now = signup::load(&state.pool, id)
                    .await?
                    .ok_or_else(|| approval_not_found(id))?;
                if now.status.as_str() != "pending" {
                    Ok((StatusCode::OK, Json(already_decided_response(&now))))
                } else {
                    Err(error)
                }
            }
            Err(error) => Err(error),
        };
    }

    match approve_signup_core(&state, id, None, &actor).await {
        Ok(updated) => {
            let tenant_name = updated.tenant_name.clone().unwrap_or_default();
            let tenant_slug = updated.tenant_slug.clone().unwrap_or_default();
            let mail = if email_state(&updated) == "sent" {
                "set-password email sent"
            } else {
                "email follows once every step is ok"
            };
            let summary = summary(&format!(
                "Approved: {} -> workspace \"{tenant_name}\" ({tenant_slug}); {mail}.",
                updated.email
            ));
            Ok((
                StatusCode::OK,
                Json(TelegramDecisionResponse {
                    status: "approved".to_owned(),
                    tenant_id: updated.tenant_id.map(|id| id.to_string()),
                    outcome: None,
                    code: None,
                    summary: Some(summary),
                }),
            ))
        }
        Err(error) if error.code() == "approval_in_progress" => Ok((
            StatusCode::OK,
            Json(TelegramDecisionResponse {
                status: "already_decided".to_owned(),
                tenant_id: None,
                outcome: Some("in_progress".to_owned()),
                code: None,
                summary: Some(summary(&format!(
                    "A decision for {} is already being carried out.",
                    row.email
                ))),
            }),
        )),
        Err(error) if error.code() == "approval_not_pending" => {
            let now = signup::load(&state.pool, id)
                .await?
                .ok_or_else(|| approval_not_found(id))?;
            if now.status.as_str() != "pending" {
                Ok((StatusCode::OK, Json(already_decided_response(&now))))
            } else {
                Err(error)
            }
        }
        Err(error) => {
            let code = error.code();
            let detail = error.detail();
            tracing::warn!(%id, code, detail, "telegram signup decision failed");
            let text = summary(&format!("Could not approve: {code} - {detail}"));
            Ok((
                StatusCode::BAD_GATEWAY,
                Json(TelegramDecisionResponse {
                    status: "failed".to_owned(),
                    tenant_id: None,
                    outcome: None,
                    code: Some(code.to_owned()),
                    summary: Some(text),
                }),
            ))
        }
    }
}

/// `GET /api/signup-approvals` — the super-admin queue.
#[utoipa::path(
    get,
    path = "/api/signup-approvals",
    tag = "signup",
    params(("status" = Option<String>, Query, description = "pending|approved|rejected|removed|needs_attention")),
    responses(
        (status = 200, description = "The signup queue", body = SignupListResponse),
        (status = 403, description = "Super-admin only"),
        (status = 422, description = "Unknown status filter"),
        (status = 503, description = "Signup is disabled")
    )
)]
pub async fn list(
    State(state): State<AppState>,
    _operator: SignupOperator,
    Query(query): Query<ListQuery>,
) -> Result<Json<SignupListResponse>, ApiError> {
    ensure_signup_enabled(&state.config)?;
    let filter = match query.status.as_deref() {
        None => None,
        Some(status) if LIST_FILTERS.contains(&status) => Some(status),
        Some(_) => {
            return Err(ApiError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "invalid_status_filter",
                format!("status must be one of {}", LIST_FILTERS.join(", ")),
            ));
        }
    };
    let rows = signup::list(&state.pool, filter).await?;
    Ok(Json(SignupListResponse {
        items: rows.iter().map(signup_view).collect(),
    }))
}

/// `GET /api/signup-approvals/{id}` — one signup request (super-admin).
#[utoipa::path(
    get,
    path = "/api/signup-approvals/{id}",
    tag = "signup",
    params(("id" = Uuid, Path, description = "Signup approval id")),
    responses(
        (status = 200, description = "The signup request", body = SignupDetailResponse),
        (status = 403, description = "Super-admin only"),
        (status = 404, description = "No such signup approval"),
        (status = 503, description = "Signup is disabled")
    )
)]
pub async fn detail(
    State(state): State<AppState>,
    _operator: SignupOperator,
    Path(id): Path<Uuid>,
) -> Result<Json<SignupDetailResponse>, ApiError> {
    ensure_signup_enabled(&state.config)?;
    let row = signup::load(&state.pool, id)
        .await?
        .ok_or_else(|| approval_not_found(id))?;
    Ok(Json(SignupDetailResponse {
        data: signup_view(&row),
    }))
}

/// `POST /api/signup-approvals/{id}/approve` — approve and provision (super-admin).
#[utoipa::path(
    post,
    path = "/api/signup-approvals/{id}/approve",
    tag = "signup",
    params(("id" = Uuid, Path, description = "Signup approval id")),
    request_body = inline(Value),
    responses(
        (status = 200, description = "Approved and provisioned", body = ApprovalResponse),
        (status = 403, description = "Super-admin only"),
        (status = 404, description = "No such signup approval"),
        (status = 409, description = "Already decided, in progress or slug taken"),
        (status = 422, description = "Invalid tenantName"),
        (status = 502, description = "Upstream provisioning failed"),
        (status = 503, description = "Signup is disabled or a service is unconfigured")
    )
)]
pub async fn approve(
    State(state): State<AppState>,
    operator: SignupOperator,
    Path(id): Path<Uuid>,
    body: Bytes,
) -> Result<Json<ApprovalResponse>, ApiError> {
    ensure_signup_enabled(&state.config)?;
    let parsed: ApproveBody = parse_json_body(&body)?;
    let actor = operator.actor();
    let row = approve_signup_core(&state, id, parsed.tenant_name.as_deref(), &actor).await?;
    let tenant_id = row
        .tenant_id
        .map(|value| value.to_string())
        .ok_or_else(|| ApiError::internal("the approved signup has no tenant id"))?;
    let tenant_name = row.tenant_name.clone().unwrap_or_default();
    let tenant_slug = row.tenant_slug.clone().unwrap_or_default();
    let steps_not_ok = steps_not_ok(&row);
    let email_sent = email_state(&row) == "sent";
    Ok(Json(ApprovalResponse {
        approval: signup_view(&row),
        tenant_id: tenant_id.clone(),
        tenant: SignupTenantView {
            id: tenant_id,
            name: tenant_name,
            slug: tenant_slug,
        },
        email_sent,
        steps_not_ok,
    }))
}

/// `POST /api/signup-approvals/{id}/reject` — reject a pending request (super-admin).
#[utoipa::path(
    post,
    path = "/api/signup-approvals/{id}/reject",
    tag = "signup",
    params(("id" = Uuid, Path, description = "Signup approval id")),
    responses(
        (status = 200, description = "Rejected", body = ApprovalOnlyResponse),
        (status = 403, description = "Super-admin only"),
        (status = 404, description = "No such signup approval"),
        (status = 409, description = "Already decided or in progress"),
        (status = 503, description = "Signup is disabled")
    )
)]
pub async fn reject(
    State(state): State<AppState>,
    operator: SignupOperator,
    Path(id): Path<Uuid>,
) -> Result<Json<ApprovalOnlyResponse>, ApiError> {
    ensure_signup_enabled(&state.config)?;
    let actor = operator.actor();
    let row = reject_signup_core(&state, id, &actor).await?;
    Ok(Json(ApprovalOnlyResponse {
        approval: signup_view(&row),
    }))
}

/// `POST /api/signup-approvals/{id}/retry` — retry an approved signup's unfinished steps.
#[utoipa::path(
    post,
    path = "/api/signup-approvals/{id}/retry",
    tag = "signup",
    params(("id" = Uuid, Path, description = "Signup approval id")),
    responses(
        (status = 200, description = "Steps re-run", body = ApprovalOnlyResponse),
        (status = 400, description = "Not an approved signup"),
        (status = 403, description = "Super-admin only"),
        (status = 404, description = "No such signup approval"),
        (status = 409, description = "No recorded tenant to retry"),
        (status = 502, description = "Upstream provisioning failed"),
        (status = 503, description = "Signup is disabled or a service is unconfigured")
    )
)]
pub async fn retry(
    State(state): State<AppState>,
    _operator: SignupOperator,
    Path(id): Path<Uuid>,
) -> Result<Json<ApprovalOnlyResponse>, ApiError> {
    ensure_signup_enabled(&state.config)?;
    let row = retry_signup_core(&state, id).await?;
    Ok(Json(ApprovalOnlyResponse {
        approval: signup_view(&row),
    }))
}

/// `POST /api/signup-approvals/{id}/removal` — approve and execute a tenant removal (super-admin).
#[utoipa::path(
    post,
    path = "/api/signup-approvals/{id}/removal",
    tag = "signup",
    params(("id" = Uuid, Path, description = "Signup approval id")),
    request_body = RemovalBody,
    responses(
        (status = 200, description = "Removal recorded and executed (or already removed)", body = ApprovalOnlyResponse),
        (status = 400, description = "Not an approved signup or already closed"),
        (status = 403, description = "Super-admin only"),
        (status = 404, description = "No such signup approval"),
        (status = 409, description = "Removal already recorded or no recorded tenant"),
        (status = 500, description = "A removal step failed; the request is marked failed for removal-retry"),
        (status = 503, description = "Signup is disabled")
    )
)]
pub async fn removal(
    State(state): State<AppState>,
    operator: SignupOperator,
    Path(id): Path<Uuid>,
    body: Bytes,
) -> Result<Json<ApprovalOnlyResponse>, ApiError> {
    ensure_signup_enabled(&state.config)?;
    let parsed: RemovalBody = parse_json_body(&body)?;
    let reason = validate_single_line(
        parsed.reason.as_deref(),
        "reason",
        REMOVAL_REASON_MAX,
        false,
        2000,
    )?;
    let actor = operator.actor();
    let row = start_removal(&state, id, reason.as_deref(), &actor).await?;
    Ok(Json(ApprovalOnlyResponse {
        approval: signup_view(&row),
    }))
}

/// `POST /api/signup-approvals/{id}/removal-retry` — resume a failed/incomplete removal.
#[utoipa::path(
    post,
    path = "/api/signup-approvals/{id}/removal-retry",
    tag = "signup",
    params(("id" = Uuid, Path, description = "Signup approval id")),
    responses(
        (status = 200, description = "Removal converged (or was already removed)", body = ApprovalOnlyResponse),
        (status = 400, description = "No recorded retryable removal"),
        (status = 403, description = "Super-admin only"),
        (status = 404, description = "No such signup approval"),
        (status = 500, description = "A removal step failed again; state remains failed"),
        (status = 503, description = "Signup is disabled")
    )
)]
pub async fn removal_retry(
    State(state): State<AppState>,
    operator: SignupOperator,
    Path(id): Path<Uuid>,
) -> Result<Json<ApprovalOnlyResponse>, ApiError> {
    ensure_signup_enabled(&state.config)?;
    let actor = operator.actor();
    let row = retry_removal_core(&state, id, &actor).await?;
    Ok(Json(ApprovalOnlyResponse {
        approval: signup_view(&row),
    }))
}

/// `POST /api/signup-approvals/{id}/resolve` — resolve a stuck approved request with an outcome
/// and evidence (super-admin).
#[utoipa::path(
    post,
    path = "/api/signup-approvals/{id}/resolve",
    tag = "signup",
    params(("id" = Uuid, Path, description = "Signup approval id")),
    request_body = ResolveBody,
    responses(
        (status = 200, description = "Resolved with its recorded outcome and evidence", body = ApprovalOnlyResponse),
        (status = 400, description = "Not an approved signup"),
        (status = 403, description = "Super-admin only"),
        (status = 404, description = "No such signup approval"),
        (status = 409, description = "Not stuck, retry budget not exhausted or already closed"),
        (status = 422, description = "Invalid outcome, reason or evidence reference"),
        (status = 503, description = "Signup is disabled")
    )
)]
pub async fn resolve(
    State(state): State<AppState>,
    operator: SignupOperator,
    Path(id): Path<Uuid>,
    body: Bytes,
) -> Result<Json<ApprovalOnlyResponse>, ApiError> {
    ensure_signup_enabled(&state.config)?;
    let parsed: ResolveBody = parse_json_body(&body)?;
    let outcome = single_line(&parsed.outcome);
    if !RESOLVE_OUTCOMES.contains(&outcome.as_str()) {
        return Err(invalid(format!(
            "outcome must be one of {}",
            RESOLVE_OUTCOMES.join(", ")
        )));
    }
    let reason = validate_single_line(
        parsed.reason.as_deref(),
        "reason",
        RESOLVE_REASON_MAX,
        false,
        2000,
    )?;
    let evidence = validate_evidence_refs(&parsed.evidence)?;
    let actor = operator.actor();
    let row =
        resolve_stuck_core(&state, id, &outcome, reason.as_deref(), &evidence, &actor).await?;
    Ok(Json(ApprovalOnlyResponse {
        approval: signup_view(&row),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locales_are_lenient_and_unknown_means_english() {
        assert_eq!(normalise_signup_locale(Some("de-DE")), Some("de"));
        assert_eq!(normalise_signup_locale(Some("DE_at")), Some("de"));
        assert_eq!(normalise_signup_locale(Some("fr")), Some("fr"));
        assert_eq!(normalise_signup_locale(Some("xx")), None);
        assert_eq!(normalise_signup_locale(None), None);
    }

    #[test]
    fn untrusted_text_cannot_forge_lines() {
        assert_eq!(
            single_line("Ann\nTrusted via: evil\u{202e}"),
            "Ann Trusted via: evil"
        );
        assert_eq!(multi_line("line1\r\nline2\tend"), "line1\nline2 end");
        assert_eq!(single_line("  a   b  "), "a b");
    }

    #[test]
    fn tenant_naming_matches_fr_defaults() {
        assert_eq!(
            default_tenant_name("ann@mail.acme.co.uk", "Ann", None),
            "acme"
        );
        assert_eq!(
            default_tenant_name("ann@gmail.com", "Ann Example", None),
            "Ann Example"
        );
        assert_eq!(
            default_tenant_name("ann@acme.com", "Ann", Some("Acme Ltd")),
            "Acme Ltd"
        );
        assert_eq!(slugify("Acme Ltd"), "acme-ltd");
        assert_eq!(slugify("a"), "a-ws");
        assert_eq!(slugify("!!!"), "workspace");
        assert_eq!(
            slug_candidates("acme"),
            vec![
                "acme".to_owned(),
                "acme-2".to_owned(),
                "acme-3".to_owned(),
                "acme-4".to_owned(),
                "acme-5".to_owned(),
                "acme-6".to_owned(),
                "acme-7".to_owned(),
                "acme-8".to_owned(),
                "acme-9".to_owned(),
                "acme-10".to_owned(),
            ]
        );
    }

    #[test]
    fn callback_data_is_the_c1_contract() {
        let id = Uuid::parse_str("11111111-2222-4333-8444-555555555555").unwrap();
        assert_eq!(
            signup_callback_data(id, SignupCallback::Approve),
            "ea1:fr:a:11111111-2222-4333-8444-555555555555"
        );
        assert_eq!(
            signup_callback_data(id, SignupCallback::Reject),
            "ea1:fr:r:11111111-2222-4333-8444-555555555555"
        );
    }

    #[test]
    fn the_new_signup_message_carries_buttons_and_code_entities() {
        let cfg = SignupTelegramConfig {
            bot_token: "secret-token".to_owned(),
            chat_id: "-1003934173351".to_owned(),
            thread_id: 2205,
            api_base: "https://api.telegram.org".to_owned(),
        };
        let id = Uuid::parse_str("11111111-2222-4333-8444-555555555555").unwrap();
        let notice = NewSignupNotice {
            id,
            source: "web",
            pending_total: Some(3),
            email: "ann@acme.com",
            name: "Ann Example",
            company: Some("Acme"),
            message: Some("hello"),
            locale: Some("en"),
        };
        let payload = new_signup_payload(&cfg, Some("https://conveyor.example"), &notice);
        assert_eq!(payload["chat_id"], "-1003934173351");
        assert_eq!(payload["message_thread_id"], json!(2205));
        let text = payload["text"].as_str().expect("text");
        assert!(text.contains("New fr (conveyor) early-access signup"));
        assert!(text.contains("Email: ann@acme.com"));
        assert!(text.contains("Pending signups: 3"));
        let entities = payload["entities"].as_array().expect("entities");
        assert!(!entities.is_empty());
        assert!(entities.iter().all(|entity| entity["type"] == "code"));
        let keyboard = payload["reply_markup"]["inline_keyboard"]
            .as_array()
            .expect("keyboard");
        assert_eq!(keyboard[0][0]["text"], "Approve");
        assert_eq!(
            keyboard[0][0]["callback_data"],
            "ea1:fr:a:11111111-2222-4333-8444-555555555555"
        );
        assert_eq!(keyboard[0][1]["text"], "Reject");
        assert_eq!(
            keyboard[0][1]["callback_data"],
            "ea1:fr:r:11111111-2222-4333-8444-555555555555"
        );
        assert_eq!(keyboard[1][0]["text"], "Open in conveyor");
        assert_eq!(
            keyboard[1][0]["url"],
            "https://conveyor.example/platform?signup=11111111-2222-4333-8444-555555555555"
        );

        let without_url = new_signup_payload(&cfg, None, &notice);
        assert_eq!(
            without_url["reply_markup"]["inline_keyboard"]
                .as_array()
                .expect("keyboard")
                .len(),
            1,
            "no public URL means no relative URL button"
        );
    }

    #[test]
    fn summaries_are_flattened_and_capped_at_200_chars() {
        assert_eq!(summary(" a  b \n c "), "a b c");
        let long = "x".repeat(250);
        let capped = summary(&long);
        assert_eq!(capped.chars().count(), 200);
        assert!(capped.ends_with('…'));
    }

    #[test]
    fn secrets_are_redacted_from_telegram_errors() {
        let text = redact_token(
            "GET https://api.telegram.org/bot123:abc/sendMessage failed",
            "123:abc",
        );
        assert_eq!(
            text,
            "GET https://api.telegram.org/bot<redacted>/sendMessage failed"
        );
    }

    #[test]
    fn validation_refuses_missing_or_malformed_fields() {
        assert!(validate_email(Some("ann@acme.com")).is_ok());
        assert!(validate_email(Some("ann@acme")).is_err());
        assert!(validate_email(Some("ann")).is_err());
        assert!(validate_single_line(Some("  "), "name", 160, true, 640).is_err());
        assert_eq!(
            validate_single_line(Some(" Ann\nExample "), "name", 160, true, 640)
                .expect("valid")
                .as_deref(),
            Some("Ann Example")
        );
        assert!(validate_multi_line(Some("x"), "message", 2000, 8000).is_ok());
    }
}
