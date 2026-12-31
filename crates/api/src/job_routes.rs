//! The job byte routes: how a dispatched pod reads its inputs and reports back (#144, ADR 0007
//! §Decision 4).
//!
//! | route | what the pod does |
//! |---|---|
//! | `GET  /api/jobs/{id}/inputs/{name}` | read one declared input's bytes |
//! | `PUT  /api/jobs/{id}/progress` | post a bounded progress object |
//! | `POST /api/jobs/{id}/outputs/{name}` | upload one declared output |
//! | `POST /api/jobs/{id}/result` | report the run's verdict |
//!
//! A `media.record_browser` session, login or one-time code is not a document input: the
//! instruction declares it in `params.session` / `params.session_secret`, `params.login` /
//! `params.login_secret` or `params.otp` / `params.otp_secret`, and this route opens the sealed
//! secret and deletes the row as the pod materialises the work-directory file. The OTP row is
//! sealed later than the other two — after a person answers the challenge — so its first polls
//! are the ordinary 404 until the answer exists.
//!
//! **No session, no licence, no presigned URL.** A pod holds one short-lived job token
//! ([`conveyor_auth::job_token`]) and nothing else; every byte it receives or sends crosses this
//! service, which is the only authorizer. The store credential never leaves conveyor.
//!
//! **The token alone is not enough.** A verified token proves the claims were minted here, not
//! that the job is still in that state, so every route is fenced a second time on the row through
//! `store::runner::attempt_state`: the token's attempt must be the job's attempt, and that attempt
//! must be live (the worker's claim, or the deferred gap between polls). A finished, superseded or
//! cancelled job therefore answers 403 to a token that is still cryptographically valid — the
//! "token is refused after the job finishes" acceptance.
//!
//! Every refusal on the credential path answers the SAME 403 body, so the route is not an oracle
//! for which check failed.
//!
//! **The pod never finishes the job.** `POST /result` records the verdict on the attempt row; the
//! poll handler, which holds the lease, re-validates it and finishes the job. One finish authority.

use axum::Json;
use axum::body::{Body, Bytes};
use axum::extract::{FromRequest, FromRequestParts, Path, Request, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header, request::Parts};
use axum::response::{IntoResponse, Response};
use chrono::Utc;
use conveyor_auth::job_token::{self, JobClaims};
use conveyor_domain::runner::{
    ARTEFACT_NAME_RULE, Instruction, RunResult, artefact_name_is_well_formed,
};
use conveyor_store as store;
use conveyor_store::runner::{ArtefactRow, Inserted, Run};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::error::ApiError;
use crate::memory::{Bounded, BoundedRejection, Holder, attribute};
use crate::state::AppState;

/// The longest progress document a run may post. Progress is a status line, not a data channel.
pub const MAX_PROGRESS_BYTES: usize = 4 * 1024;

/// The transport body limit for `POST /api/jobs/{id}/outputs/{name}`. It equals the media runner's
/// `MAX_ARTEFACT_BYTES` (256 MiB), so a real HD film artefact reaches the handler; the declared
/// `max_bytes` on the instruction remains the per-output rule enforced by [`job_output`].
pub const MAX_JOB_OUTPUT_BYTES: usize = 256 * 1024 * 1024;

/// A progress body: at most [`MAX_PROGRESS_BYTES`], JSON, whatever the `Content-Type`.
///
/// The pod routes have always taken the bytes as JSON regardless of the header (the tests post
/// `application/octet-stream`), so the header is normalised before axum's [`Json`] parses. The
/// parse runs through the framework rather than `serde_json` here; the size check runs first.
pub struct ProgressBody(Value);

impl FromRequest<AppState> for ProgressBody {
    type Rejection = ApiError;

    async fn from_request(request: Request, state: &AppState) -> Result<Self, Self::Rejection> {
        let too_large = || {
            ApiError::new(
                StatusCode::PAYLOAD_TOO_LARGE,
                "progress_too_large",
                format!("progress is limited to {MAX_PROGRESS_BYTES} bytes"),
            )
        };
        // The router's transport limit is 16 MiB; the progress cap is the route's own rule, and no
        // more than that is read.
        let bytes = axum::body::to_bytes(request.into_body(), MAX_PROGRESS_BYTES)
            .await
            .map_err(|_| too_large())?;
        let mut request = Request::new(Body::from(bytes));
        request.headers_mut().insert(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/json"),
        );
        match Json::<Value>::from_request(request, state).await {
            Ok(Json(value)) => Ok(ProgressBody(value)),
            Err(rejection) => Err(ApiError::unprocessable(format!(
                "the progress is not JSON: {}",
                rejection.body_text()
            ))),
        }
    }
}

/// The most memory the parsed values of a result may take. With its text it stays within the
/// share of one tenant in the pool for results.
const MAX_RESULT_VALUES_BYTES: usize = 16 * 1024 * 1024;

/// A `runner/v1` result, deserialized on the original request so the router's limit applies.
pub struct ResultBody(RunResult);

impl FromRequest<AppState> for ResultBody {
    type Rejection = ApiError;

    async fn from_request(mut request: Request, state: &AppState) -> Result<Self, Self::Rejection> {
        request.headers_mut().insert(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/json"),
        );
        match Bounded::<RunResult>::within(request, state, MAX_RESULT_VALUES_BYTES).await {
            Ok(Bounded(value)) => Ok(ResultBody(value)),
            Err(BoundedRejection::Unparsed(unparsed)) => Err(unparsed.into()),
            Err(BoundedRejection::Json(rejection)) => Err(ApiError::unprocessable(format!(
                "the result is not runner/v1: {}",
                rejection.body_text()
            ))),
        }
    }
}

/// The one body every credential refusal returns.
fn refused() -> ApiError {
    ApiError::new(
        StatusCode::FORBIDDEN,
        "job_token_refused",
        "the job token is not valid for this job",
    )
}

/// What a fenced request established: the job row, the live attempt, and the instruction both
/// agree with.
pub struct Fenced {
    claims: JobClaims,
    run: Run,
    instruction: Instruction,
}

/// The fence as a parts extractor, so every upload route runs it before reading its body.
impl FromRequestParts<AppState> for Fenced {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let Path(id) = Path::<Uuid>::from_request_parts(parts, state)
            .await
            .map_err(|rejection| ApiError::bad_request(rejection.body_text()))?;
        let fenced = fence(state, &parts.headers, id).await?;
        let tenant = fenced.claims.tenant.as_uuid();
        attribute(&parts.extensions, Holder::Tenant(tenant));
        Ok(fenced)
    }
}

/// The fence of the output route, whose path carries the output name beside the job id. Placed
/// before the body, it settles the token before any of the upload is read.
pub struct OutputFence;

impl FromRequestParts<AppState> for OutputFence {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let Path((id, _name)) = Path::<(Uuid, String)>::from_request_parts(parts, state)
            .await
            .map_err(|rejection| ApiError::bad_request(rejection.body_text()))?;
        let fenced = fence(state, &parts.headers, id).await?;
        let tenant = fenced.claims.tenant.as_uuid();
        attribute(&parts.extensions, Holder::Tenant(tenant));
        Ok(Self)
    }
}

/// The fence of the output route, whose path carries the output name beside the job id. Placed
/// before the body, it settles the token before any of the upload is read.
pub struct OutputFence;

impl FromRequestParts<AppState> for OutputFence {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let Path((id, _name)) = Path::<(Uuid, String)>::from_request_parts(parts, state)
            .await
            .map_err(|rejection| ApiError::bad_request(rejection.body_text()))?;
        fence(state, &parts.headers, id).await?;
        Ok(Self)
    }
}

fn bearer(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .map(str::trim)
        .filter(|token| !token.is_empty())
}

/// The whole fence, in one place: token → claims → job row → live attempt → instruction.
///
/// Any failure is the same 403, except a missing key, which is a 503: an unconfigured deployment
/// is an operator fault and must not look like a rejected credential.
async fn fence(state: &AppState, headers: &HeaderMap, job_id: Uuid) -> Result<Fenced, ApiError> {
    let Some(key) = state.config.job_token_key.as_ref() else {
        return Err(ApiError::service_unavailable(
            "the job token key is not configured (CONVEYOR_JOB_TOKEN_KEY)",
        ));
    };
    let token = bearer(headers).ok_or_else(refused)?;
    let claims = job_token::verify(key, token, Utc::now()).map_err(|_| refused())?;
    if claims.job_id != job_id {
        return Err(refused());
    }

    let job = store::jobs::get(&state.pool, claims.tenant, job_id)
        .await?
        .ok_or_else(refused)?;
    // The pod's authorization is its ATTEMPT, not the worker's claim. The rule lives in
    // `store::runner::attempt_state`, the same definition the pod-side UPDATEs render as SQL, so
    // this route and the store cannot drift apart (the #185 live defect: the API fence was fixed
    // first and the store's copies still answered 409). Every non-live state is the same 403.
    if !store::runner::attempt_state(&job, claims.attempt, Utc::now()).is_live() {
        return Err(refused());
    }

    let run = store::runner::attempt(&state.pool, claims.tenant, job_id, claims.attempt)
        .await?
        .ok_or_else(refused)?;
    if run.is_terminal() {
        return Err(refused());
    }

    let instruction: Instruction =
        serde_json::from_value(run.instruction.clone()).map_err(|error| {
            ApiError::internal(format!("the stored instruction is not readable: {error}"))
        })?;

    Ok(Fenced {
        claims,
        run,
        instruction,
    })
}

/// One declared input's bytes.
#[utoipa::path(
    get,
    path = "/api/jobs/{id}/inputs/{name}",
    tag = "jobs",
    params(
        ("id" = Uuid, Path, description = "The job id"),
        ("name" = String, Path, description = "The input name the instruction declares")
    ),
    responses(
        (status = 200, description = "The input bytes"),
        (status = 403, description = "The job token is not valid for this job", body = crate::error::ProblemDetail),
        (status = 404, description = "The instruction declares no such input, or it has no bytes", body = crate::error::ProblemDetail),
        (status = 503, description = "The job token key or object storage is not configured", body = crate::error::ProblemDetail)
    )
)]
pub async fn job_input(
    State(state): State<AppState>,
    Path((id, name)): Path<(Uuid, String)>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let fenced = fence(&state, &headers, id).await?;
    if let Some(input) = fenced
        .instruction
        .inputs
        .iter()
        .find(|input| input.name == name)
    {
        let mut tx = store::begin_scoped(&state.pool, fenced.claims.tenant).await?;
        let loaded = conveyor_actions::documents::actions::fetch_bytes(
            &mut tx,
            fenced.claims.tenant,
            input.document_id,
            "jobs.inputs",
        )
        .await
        .map_err(|error| ApiError::internal(error.detail))?;
        tx.commit().await?;

        if loaded.content_hash != input.sha256 {
            return Err(ApiError::internal(format!(
                "input {name:?} does not match the hash the instruction declared"
            )));
        }

        return Ok((
            StatusCode::OK,
            [
                (header::CONTENT_TYPE, input.content_type.clone()),
                (header::X_CONTENT_TYPE_OPTIONS, "nosniff".to_owned()),
                (header::ETAG, format!("\"{}\"", loaded.content_hash)),
                (header::CACHE_CONTROL, "no-store".to_owned()),
            ],
            Body::from(loaded.bytes),
        )
            .into_response());
    }

    // The write-only job inputs (#1802, #2109): a sealed secret the instruction declares as a
    // work-directory path plus the secret's NAME — `params.session` / `params.session_secret` for
    // a Playwright storage state, `params.login` / `params.login_secret` for a tenant login, and
    // `params.otp` / `params.otp_secret` for the answer to a one-time-code challenge. The secret
    // is opened and DELETED in one transaction as the bytes are served, so the pod's work
    // directory is the only copy after materialisation and a second fetch (a retry) cannot re-read
    // it. The OTP pair is special in time only: no row exists at dispatch — the pod reports
    // `awaiting_otp`, a person answers, and the composer seals the answer under the declared name
    // — so the pod's first polls are the ordinary 404. A name the instruction does not declare is
    // not an oracle: it is the same 404 as an unknowable input.
    const SEALED_PAIRS: [(&str, &str); 3] = [
        ("session", "session_secret"),
        ("login", "login_secret"),
        ("otp", "otp_secret"),
    ];
    let declared = format!("inputs/{name}");
    let secret = SEALED_PAIRS.iter().find_map(|(file, secret)| {
        let declares =
            fenced.instruction.params.get(*file).and_then(Value::as_str) == Some(declared.as_str());
        declares
            .then(|| {
                fenced
                    .instruction
                    .params
                    .get(*secret)
                    .and_then(Value::as_str)
            })
            .flatten()
    });
    let Some(secret) = secret else {
        return Err(ApiError::not_found(format!(
            "the instruction declares no input {name:?}"
        )));
    };

    let mut tx = store::begin_scoped(&state.pool, fenced.claims.tenant).await?;
    let bytes = store::secret::take_named_tx(&mut tx, fenced.claims.tenant, secret)
        .await
        .map_err(|error| match error {
            store::secret::SecretError::NotFound => ApiError::not_found(
                "the job secret is no longer held for this job (already materialised)",
            ),
            other => ApiError::internal(format!("the session secret cannot be opened: {other}")),
        })?;
    tx.commit().await?;

    Ok((
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "application/json".to_owned()),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff".to_owned()),
            (header::CACHE_CONTROL, "no-store".to_owned()),
        ],
        Body::from(bytes),
    )
        .into_response())
}

/// A bounded progress object. The poll side reads it; nothing else does.
#[utoipa::path(
    put,
    path = "/api/jobs/{id}/progress",
    tag = "jobs",
    request_body(content = String, description = "A JSON object, at most four kilobytes"),
    params(("id" = Uuid, Path, description = "The job id")),
    responses(
        (status = 202, description = "Progress recorded"),
        (status = 403, description = "The job token is not valid for this job", body = crate::error::ProblemDetail),
        (status = 409, description = "The attempt has already reported its result", body = crate::error::ProblemDetail),
        (status = 413, description = "The progress document is larger than four kilobytes", body = crate::error::ProblemDetail),
        (status = 422, description = "The body is not a JSON object", body = crate::error::ProblemDetail)
    )
)]
pub async fn job_progress(
    State(state): State<AppState>,
    fenced: Fenced,
    body: ProgressBody,
) -> Result<Response, ApiError> {
    let progress = body.0;
    if !progress.is_object() {
        return Err(ApiError::unprocessable(
            "the progress must be a JSON object",
        ));
    }

    let accepted = store::runner::record_progress(
        &state.pool,
        fenced.claims.tenant,
        fenced.claims.job_id,
        fenced.claims.attempt,
        &progress,
    )
    .await?;
    if !accepted {
        return Err(ApiError::new(
            StatusCode::CONFLICT,
            "job_moved_on",
            "the attempt has already reported its result",
        ));
    }
    Ok(StatusCode::ACCEPTED.into_response())
}

/// Upload one declared output. Bytes go to conveyor's own object store, keyed by tenant and
/// attempt; the response carries the hash the pod must repeat in its result.
#[utoipa::path(
    post,
    path = "/api/jobs/{id}/outputs/{name}",
    tag = "jobs",
    request_body(content = Vec<u8>, content_type = "application/octet-stream"),
    params(
        ("id" = Uuid, Path, description = "The job id"),
        ("name" = String, Path, description = "The output name the instruction declares")
    ),
    responses(
        (status = 201, description = "The output was stored"),
        (status = 403, description = "The job token is not valid for this job", body = crate::error::ProblemDetail),
        (status = 409, description = "The output was already stored with different bytes", body = crate::error::ProblemDetail),
        (status = 413, description = "The output exceeds the size the instruction declared", body = crate::error::ProblemDetail),
        (status = 422, description = "The instruction declares no such output", body = crate::error::ProblemDetail),
        (status = 503, description = "Object storage is not configured", body = crate::error::ProblemDetail)
    )
)]
pub async fn job_output(
    State(state): State<AppState>,
    Path((id, name)): Path<(Uuid, String)>,
    headers: HeaderMap,
    _fence: OutputFence,
    body: Bytes,
) -> Result<Response, ApiError> {
    // An upload takes time: the job may have finished or reported since the fence above.
    let fenced = fence(&state, &headers, id).await?;
    if fenced.run.status == "reported" {
        return Err(ApiError::new(
            StatusCode::CONFLICT,
            "job_reported",
            "the attempt has already reported its result",
        ));
    }
    if !artefact_name_is_well_formed(&name) {
        return Err(ApiError::unprocessable(format!(
            "output name {name:?} must match {ARTEFACT_NAME_RULE} (the runner_artefact name format)"
        )));
    }
    let declared = fenced
        .instruction
        .outputs
        .iter()
        .find(|output| output.name == name)
        .ok_or_else(|| {
            ApiError::unprocessable(format!("the instruction declares no output {name:?}"))
        })?;
    if body.len() as i64 > declared.max_bytes {
        return Err(ApiError::new(
            StatusCode::PAYLOAD_TOO_LARGE,
            "output_too_large",
            format!(
                "output {name:?} is limited to {} bytes by the instruction",
                declared.max_bytes
            ),
        ));
    }

    let objects =
        conveyor_actions::integrations::objects::Objects::from_env().ok_or_else(|| {
            ApiError::service_unavailable("object storage is not configured (CONVEYOR_S3_*)")
        })?;
    let tenant = fenced.claims.tenant;
    let sha256 = hex(&Sha256::digest(&body));
    // The object adapter serves only keys under `tenant/<tenant>/` (§11.10); a short `t/`
    // prefix is refused before the store is reached.
    let key = format!(
        "{}/{}/jobs/{}/{}/{}",
        conveyor_actions::storage::TENANT_PREFIX,
        tenant.as_uuid(),
        id,
        fenced.claims.attempt,
        name
    );
    objects
        .put(&key, body.clone())
        .await
        .map_err(|error| ApiError::service_unavailable(format!("object storage: {error}")))?;

    let artefact = ArtefactRow {
        name: name.clone(),
        sha256: sha256.clone(),
        bytes: body.len() as i64,
        content_type: declared.content_type.clone(),
        object_key: key,
    };
    let outcome = store::runner::insert_artefact(&state.pool, tenant, fenced.run.id, &artefact)
        .await
        .map_err(|error| {
            if error
                .as_database_error()
                .and_then(|database| database.constraint())
                == Some("runner_artefact_name_format")
            {
                ApiError::unprocessable(format!(
                    "output name {name:?} must match {ARTEFACT_NAME_RULE} (the runner_artefact name format)"
                ))
            } else {
                ApiError::from(error)
            }
        })?;
    match outcome {
        Inserted::New | Inserted::Repeated => Ok((
            StatusCode::CREATED,
            axum::Json(json!({ "name": name, "sha256": sha256, "bytes": artefact.bytes })),
        )
            .into_response()),
        Inserted::Conflict => Err(ApiError::new(
            StatusCode::CONFLICT,
            "output_changed",
            format!("output {name:?} was already stored with different bytes"),
        )),
    }
}

/// Report the attempt's verdict. The shape is checked against the stored instruction; the job is
/// NOT finished here — the poll handler that holds the lease does that.
#[utoipa::path(
    post,
    path = "/api/jobs/{id}/result",
    tag = "jobs",
    request_body(content = String, description = "A runner/v1 result document"),
    params(("id" = Uuid, Path, description = "The job id")),
    responses(
        (status = 202, description = "The result was recorded for the poll to consume"),
        (status = 403, description = "The job token is not valid for this job", body = crate::error::ProblemDetail),
        (status = 409, description = "A result was already recorded for this attempt", body = crate::error::ProblemDetail),
        (status = 422, description = "The result does not satisfy the runner/v1 contract", body = crate::error::ProblemDetail)
    )
)]
pub async fn job_result(
    State(state): State<AppState>,
    fenced: Fenced,
    body: ResultBody,
) -> Result<Response, ApiError> {
    let result = body.0;
    result
        .validate(&fenced.instruction)
        .map_err(|error| ApiError::unprocessable(error.to_string()))?;

    let value = serde_json::to_value(&result)
        .map_err(|error| ApiError::internal(format!("the result does not serialise: {error}")))?;
    let accepted = store::runner::record_result(
        &state.pool,
        fenced.claims.tenant,
        fenced.claims.job_id,
        fenced.claims.attempt,
        &value,
    )
    .await?;
    if !accepted {
        return Err(ApiError::new(
            StatusCode::CONFLICT,
            "job_moved_on",
            "the attempt has already reported its result",
        ));
    }
    Ok(StatusCode::ACCEPTED.into_response())
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}
