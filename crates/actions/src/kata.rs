//! The kata action family (SPEC_V2 §6.3, §9.3–§9.4, §12 T5; issue #77).
//!
//! Six Gets, in the procedure's order, each one immutable evidence:
//!
//! - `kata.open` — the record, on an **active V2 job binding**; the binding's pinned
//!   `release_hash` is copied onto the kata, so the kata is an ordinary job on the spine (§10.3,
//!   D31) and a retired binding can never carry one (D38);
//! - `kata.observe` — Go to See;
//! - `kata.analyse` — Grasp the Situation;
//! - `kata.hypothesise` — the **pre-registration**: the prediction and the instrument version are
//!   written before any candidate or measurement exists (P1.1);
//! - `kata.propose` — Get to Solution: the candidate change, after the hypothesis;
//! - `kata.measure` — the held-out measurement (P1.2): only the locked `test` split is read, and
//!   the result names the split and the instrument version. On a benchmark it consumes the
//!   improvement job's recorded exact-McNemar verdict — the one judge — rather than inventing a
//!   second rate-delta rule; a recorded regression restores the pre-kata procedure version and
//!   appends the revert;
//! - `kata.adopt` — P3's person's gate: a human holding `evals:approve` (Admin literally, never
//!   the machine `KataExecutor`) adopts a measured improvement behind an approved `kata.adopt`
//!   gate for `kata/<id>`, decided by a different human — the kata's own actor and a non-human
//!   approver are refused `kata_self_approval`;
//! - `kata.get` — the record, its Gets, its measurement and (when they exist) the revert and the
//!   adoption.
//!
//! P4's open-time gate lives in `kata.open`: a kata without a named instrument and a success
//! threshold is never opened, and a second live kata for the same signature is refused by name.
//!
//! Writes declare `kata:write`; reads declare `kata:read`. Neither is `evals:approve` — a
//! measurement returns the aggregate, never a held-out case row, so the held-out wall
//! (`machine_forbidden`) is untouched.

use crate::board::etag_of;
use chrono::{DateTime, Utc};
use conveyor_domain::eval::{RunStatus, Variant};
use conveyor_domain::kata::{
    Get, HELD_OUT_SPLIT, Surface, Verdict, clears_noise_band, movement, verdict,
};
use conveyor_store as store;
use conveyor_store::kata::{
    Experiment, KataAdoptionRow, KataGetRow, KataMeasurementRow, KataRevertRow, KataRow,
    KataStoreError, NewKata, NewMeasurement, NewRevert, needs_noise_band, recorded_noise_band,
    usable_noise_band,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::benchmark::compare_two_tx;
use crate::control::{invalid, store_error};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

// ── views ────────────────────────────────────────────────────────────────────────────────

/// One recorded Get.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct KataGetView {
    /// `observe | analyse | hypothesis | solution | …`.
    pub get: String,
    /// The Get's evidence, as recorded.
    pub content: Value,
    /// Who recorded it.
    pub recorded_by: Option<String>,
    /// When it was recorded.
    pub recorded_at: DateTime<Utc>,
}

/// The kata's one held-out measurement.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct KataMeasurementView {
    /// Row id.
    pub id: String,
    /// The pre-registered eval version (absent on a benchmark measurement).
    pub instrument_version_id: Option<String>,
    /// `eval` or `benchmark`; absent on main's eval-only rows.
    pub instrument_kind: Option<String>,
    /// The pinned benchmark suite, on a benchmark measurement.
    pub instrument_id: Option<String>,
    /// The suite's dataset revision, on a benchmark measurement.
    pub instrument_version: Option<String>,
    /// The split's locking sha (the suite's seed hash, on a benchmark measurement).
    pub split_sha256: Option<String>,
    /// Always `test` — the held-out side of the locked split.
    pub split: String,
    /// The quality metric that moved (the resolved rate, on a benchmark measurement).
    pub metric_key: Option<String>,
    /// The candidate run.
    pub candidate_run_id: Option<String>,
    /// The baseline run.
    pub baseline_run_id: Option<String>,
    /// The candidate's benchmark run, on a benchmark measurement.
    pub candidate_benchmark_run_id: Option<String>,
    /// The baseline's benchmark run, on a benchmark measurement.
    pub baseline_benchmark_run_id: Option<String>,
    /// Distinct held-out cases on the candidate side.
    pub candidate_cases: i64,
    /// Distinct held-out cases on the baseline side.
    pub baseline_cases: i64,
    /// The candidate's held-out mean.
    pub candidate_score: f64,
    /// The baseline's held-out mean.
    pub baseline_score: f64,
    /// `candidate_score - baseline_score` (raw).
    pub delta: f64,
    /// The delta direction-corrected so positive always means better.
    pub directed_delta: f64,
    /// The regression threshold recorded when the kata opened.
    pub threshold: Option<f64>,
    /// `improved | flat | regressed` (P2's threshold comparison).
    pub verdict: String,
    /// The improvement job's recorded verdict on a benchmark measurement
    /// (`keep | revert | inconclusive`).
    pub improvement_verdict: Option<String>,
    /// Why the improvement job recorded that verdict.
    pub improvement_note: Option<String>,
    /// The exact comparison the job recorded (the `benchmark_runs.compare` view).
    pub comparison: Option<Value>,
    /// What else was tried on the eval before this measurement. `null` on a benchmark measurement
    /// and on one an earlier release wrote.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub earlier_attempts: Option<KataEarlierAttemptsView>,
    /// When it was written.
    pub recorded_at: DateTime<Utc>,
}

/// What was tried beside the two runs a measurement compares. Nothing here is refused: the person
/// who decides on the adoption sees it.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct KataEarlierAttemptsView {
    /// Other katas with the same signature on the same eval, closed without a measurement.
    pub unmeasured_katas: Vec<UnmeasuredKataView>,
    /// Other finished baseline runs of the measured version.
    pub other_baselines: Vec<OtherRunView>,
    /// The eval's other runs: every label that is neither compared nor a baseline.
    pub other_candidates: Vec<OtherRunView>,
}

/// A kata that was closed before it was measured.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct UnmeasuredKataView {
    /// The kata.
    pub kata_id: String,
    /// The eval version it opened on.
    pub instrument_version_id: String,
    /// The candidate label it pinned, when its hypothesis was recorded.
    pub candidate_variant: Option<String>,
    /// Why it was closed.
    pub reason: Option<String>,
}

/// A run the measurement does not compare.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct OtherRunView {
    /// The run.
    pub run_id: String,
    /// The eval version it measured.
    pub version_id: String,
    /// Its label.
    pub variant: String,
    /// Its status when the kata was measured.
    pub status: String,
    /// The climb round; `0` outside a climb.
    pub round: i32,
    /// Whether it re-graded the stored answers of another run.
    pub regraded: bool,
}

/// P2's append-only revert: the reason and the two procedure versions.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct KataRevertView {
    /// Row id.
    pub id: String,
    /// Why the candidate was reverted — the measured movement against the threshold.
    pub reason: String,
    /// The pre-kata procedure version the surface was put back to.
    pub baseline_version_id: Option<String>,
    /// The candidate procedure version that was retired.
    pub candidate_version_id: Option<String>,
    /// Whether the target surface was actually restored.
    pub restored: bool,
    /// The person or principal that recorded the revert.
    pub reverted_by: Option<String>,
    /// When the revert was recorded.
    pub recorded_at: DateTime<Utc>,
}

/// P3's adoption decision: the person and their note.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct KataAdoptionView {
    /// Row id.
    pub id: String,
    /// The adopter's note.
    pub note: String,
    /// The human who adopted the change.
    pub adopted_by: String,
    /// When the decision was recorded.
    pub recorded_at: DateTime<Utc>,
}

/// One kata: the record, its Gets and its measurement.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct KataView {
    /// Row id.
    pub id: String,
    /// The ordinary job binding the kata runs on.
    pub job_binding_id: String,
    /// The binding's pinned release hash (copied at open).
    pub release_hash: String,
    /// The open signature (unique while the kata is live).
    pub signature: String,
    /// Display title.
    pub title: String,
    /// `procedure | prompt | knowledge | tool | job_config | code`.
    pub target_surface: String,
    /// What the change targets (a procedure version, a prompt ref, …).
    pub target_ref: String,
    /// The tenant the kata coaches — a pinned reference the kata never writes in (#975).
    pub target_tenant_id: Option<String>,
    /// `open | observed | analysed | hypothesised | proposed | measured | …`.
    pub status: String,
    /// The pre-registered prediction, once the hypothesis Get completes.
    pub prediction: Option<String>,
    /// The pre-registered instrument version.
    pub instrument_version_id: Option<String>,
    /// `eval | benchmark | contract`; `null` on the main-only eval shape.
    pub instrument_kind: Option<String>,
    /// The pinned instrument id — a benchmark suite or a published tool, by kind.
    pub instrument_id: Option<String>,
    /// The pinned instrument version string (a benchmark suite's dataset revision, …).
    pub instrument_version: Option<String>,
    /// The pinned held-out split (`test`), when the baseline names one.
    pub split: Option<String>,
    /// The digest of the locked held-out split, copied from the instrument at open.
    pub split_sha256: Option<String>,
    /// The baseline's recorded noise band, when pinned at open.
    pub noise_band: Option<f64>,
    /// The `metric_threshold` version the baseline reads, when pinned at open.
    pub threshold_version: Option<i64>,
    /// The pre-registered prediction payload / baseline metadata document.
    pub prediction_payload: Option<Value>,
    /// The pinned configuration references the change measures against.
    pub base_ref: Option<Value>,
    /// The causal-analysis record written by `kata.analyse` (`kata.problem`).
    pub problem: Option<Value>,
    /// The success threshold (P4 requires it at open; P2 reads it at measure).
    pub threshold: Option<f64>,
    /// The textual threshold of a contract instrument (`instrument_kind = contract`, 0115).
    pub threshold_text: Option<String>,
    /// The pre-kata procedure version the kata pinned at open (P2's restore target).
    pub baseline_version_id: Option<String>,
    /// The Gets recorded so far, in procedure order.
    pub gets: Vec<KataGetView>,
    /// The measurement, once it exists.
    pub measurement: Option<KataMeasurementView>,
    /// The revert, when the measurement regressed past the threshold (P2).
    pub revert: Option<KataRevertView>,
    /// The adoption decision, once a person has made it (P3).
    pub adoption: Option<KataAdoptionView>,
    /// The row version.
    pub version: i64,
    /// When the kata was opened.
    pub created_at: DateTime<Utc>,
    /// When the row last changed.
    pub updated_at: DateTime<Utc>,
}

fn hex(id: Uuid) -> String {
    id.to_string()
}

fn get_view(row: &KataGetRow) -> KataGetView {
    KataGetView {
        get: row.get_key.clone(),
        content: row.content.clone(),
        recorded_by: row.recorded_by.map(hex),
        recorded_at: row.created_at,
    }
}

fn measurement_view(row: &KataMeasurementRow) -> KataMeasurementView {
    KataMeasurementView {
        id: hex(row.id),
        instrument_version_id: row.instrument_version_id.map(hex),
        instrument_kind: row.instrument_kind.clone(),
        instrument_id: row.instrument_id.map(hex),
        instrument_version: row.instrument_version.clone(),
        split_sha256: row.split_sha256.clone(),
        split: row.split.clone(),
        metric_key: row.metric_key.clone(),
        candidate_run_id: row.candidate_run_id.map(hex),
        baseline_run_id: row.baseline_run_id.map(hex),
        candidate_benchmark_run_id: row.candidate_benchmark_run_id.map(hex),
        baseline_benchmark_run_id: row.baseline_benchmark_run_id.map(hex),
        candidate_cases: i64::from(row.candidate_cases),
        baseline_cases: i64::from(row.baseline_cases),
        candidate_score: row.candidate_score,
        baseline_score: row.baseline_score,
        delta: row.delta,
        directed_delta: row
            .result
            .get("directed_delta")
            .and_then(Value::as_f64)
            .unwrap_or(0.0),
        threshold: row.result.get("threshold").and_then(Value::as_f64),
        verdict: row
            .result
            .get("verdict")
            .and_then(Value::as_str)
            .unwrap_or("unknown")
            .to_owned(),
        improvement_verdict: row
            .result
            .get("improvement_verdict")
            .and_then(Value::as_str)
            .map(str::to_owned),
        improvement_note: row
            .result
            .get("improvement_note")
            .and_then(Value::as_str)
            .map(str::to_owned),
        comparison: row.result.get("comparison").cloned(),
        earlier_attempts: earlier_attempts(row),
        recorded_at: row.created_at,
    }
}

fn earlier_attempts(row: &KataMeasurementRow) -> Option<KataEarlierAttemptsView> {
    KataEarlierAttemptsView::deserialize(row.result.get("earlier_attempts")?).ok()
}

/// The earlier attempts in words, for the person who is asked to approve the adoption. `None` when
/// the kata is not measured or nothing else was tried.
pub(crate) async fn adoption_request_note_tx(
    conn: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    input: Option<&Value>,
) -> Result<Option<String>, ActionError> {
    let Some(input) = input.and_then(|input| KataAdoptIn::deserialize(input).ok()) else {
        return Ok(None);
    };
    let measurement = store::kata::measurement_tx(&mut *conn, tenant, input.kata_id)
        .await
        .map_err(|error| kata_error(error, "approvals.request"))?;
    let Some(attempts) = measurement.as_ref().and_then(earlier_attempts) else {
        return Ok(None);
    };
    let labels = |runs: &[OtherRunView]| {
        let labels: Vec<&str> = runs.iter().map(|run| run.variant.as_str()).collect();
        labels.join(", ")
    };
    let katas: Vec<&str> = attempts
        .unmeasured_katas
        .iter()
        .map(|kata| kata.kata_id.as_str())
        .collect();
    let tried: Vec<String> = [
        (
            "katas with this signature closed without a measurement",
            katas.join(", "),
        ),
        (
            "other finished baseline runs",
            labels(&attempts.other_baselines),
        ),
        (
            "runs under other labels",
            labels(&attempts.other_candidates),
        ),
    ]
    .into_iter()
    .filter(|(_, names)| !names.is_empty())
    .map(|(what, names)| format!("{what}: {names}"))
    .collect();
    Ok((!tried.is_empty()).then(|| {
        format!(
            "Also tried on this eval before the measurement: {}.",
            tried.join("; ")
        )
    }))
}

fn revert_view(row: &KataRevertRow) -> KataRevertView {
    KataRevertView {
        id: hex(row.id),
        reason: row.reason.clone(),
        baseline_version_id: row.baseline_version_id.map(hex),
        candidate_version_id: row.candidate_version_id.map(hex),
        restored: row.restored,
        reverted_by: row.reverted_by.map(hex),
        recorded_at: row.created_at,
    }
}

fn adoption_view(row: &KataAdoptionRow) -> KataAdoptionView {
    KataAdoptionView {
        id: hex(row.id),
        note: row.note.clone(),
        adopted_by: hex(row.adopted_by),
        recorded_at: row.created_at,
    }
}

async fn view_tx(
    conn: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    row: KataRow,
) -> Result<KataView, ActionError> {
    let gets = store::kata::gets_tx(&mut *conn, tenant, row.id)
        .await
        .map_err(|error| kata_error(error, "kata.get"))?;
    let measurement = store::kata::measurement_tx(&mut *conn, tenant, row.id)
        .await
        .map_err(|error| kata_error(error, "kata.get"))?;
    let revert = store::kata::revert_of_tx(&mut *conn, tenant, row.id)
        .await
        .map_err(|error| kata_error(error, "kata.get"))?;
    let adoption = store::kata::adoption_of_tx(&mut *conn, tenant, row.id)
        .await
        .map_err(|error| kata_error(error, "kata.get"))?;
    Ok(KataView {
        id: hex(row.id),
        job_binding_id: hex(row.job_binding_id),
        release_hash: row.release_hash,
        signature: row.signature,
        title: row.title,
        target_surface: row.target_surface,
        target_ref: row.target_ref,
        target_tenant_id: row.target_tenant_id.map(hex),
        status: row.status,
        prediction: row.prediction,
        instrument_version_id: row.instrument_version_id.map(hex),
        instrument_kind: row.instrument_kind.clone(),
        instrument_id: row.instrument_id.map(hex),
        instrument_version: row.instrument_version.clone(),
        split: row.split.clone(),
        split_sha256: row.split_sha256.clone(),
        noise_band: row
            .prediction_payload
            .as_ref()
            .and_then(|payload| payload.get("noise_band"))
            .and_then(Value::as_f64),
        threshold_version: row
            .prediction_payload
            .as_ref()
            .and_then(|payload| payload.get("threshold_version"))
            .and_then(Value::as_i64),
        prediction_payload: row.prediction_payload.clone(),
        base_ref: row.base_ref.clone(),
        problem: row.problem.clone(),
        threshold: row.threshold,
        threshold_text: row.threshold_text.clone(),
        baseline_version_id: row.baseline_version_id.map(hex),
        gets: gets.iter().map(get_view).collect(),
        measurement: measurement.as_ref().map(measurement_view),
        revert: revert.as_ref().map(revert_view),
        adoption: adoption.as_ref().map(adoption_view),
        version: row.version,
        created_at: row.created_at,
        updated_at: row.updated_at,
    })
}

// ── events ──────────────────────────────────────────────────────────────────────────────

/// Append one `kata:<id>` event, in the caller's transaction.
///
/// One event per successful write, on the kata's own topic: a kata room subscribes to
/// `kata:<id>` and sees each Get, the measurement, the adoption and the close without polling.
async fn emit(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    kata_id: Uuid,
    event_type: &str,
    status: &str,
) -> Result<(), ActionError> {
    store::outbox::append_occurrence(
        &mut *conn,
        ctx.tenant,
        &store::NewEvent {
            topic: format!("kata:{kata_id}"),
            event_type: event_type.to_owned(),
            aggregate_type: "kata".to_owned(),
            aggregate_id: kata_id,
            payload: json!({ "kata_id": kata_id.to_string(), "status": status }),
            correlation_id: None,
            causation_id: None,
        },
    )
    .await
    .map(|_| ())
    .map_err(|error| {
        tracing::error!(%error, "kata: append the event");
        ActionError::internal()
    })
}

// ── the noise band ───────────────────────────────────────────────────────────────────────

/// The open check for a band inside the prediction payload: the rule of the typed field.
fn check_predicted_band(payload: Option<&Value>) -> Result<(), ActionError> {
    recorded_noise_band(payload).map(|_| ()).map_err(|_| {
        invalid(
            "prediction.noise_band",
            "invalid_value",
            "must be a finite number >= 0",
        )
    })
}

/// Whether the payload predicts anything. Every ordinary kata records its noise band there at
/// open; a band alone is not a prediction.
fn predicts(payload: Option<&Value>) -> bool {
    payload
        .and_then(Value::as_object)
        .is_some_and(|object| object.keys().any(|key| key != "noise_band"))
}

// ── errors ───────────────────────────────────────────────────────────────────────────────

fn kata_error(error: KataStoreError, action: &str) -> ActionError {
    match error {
        KataStoreError::Database(error) => store_error(error, action),
        KataStoreError::NotFound(id) => {
            ActionError::resource_not_found(&format!("such kata ({id})"))
        }
        KataStoreError::GetAlreadyRecorded(get) => ActionError::new(
            409,
            "get_already_recorded",
            format!("{action}: the {get} Get is already recorded; a Get is evidence"),
        ),
        KataStoreError::GetOutOfOrder { current, required } => ActionError::new(
            409,
            "get_out_of_order",
            format!("{action}: the kata is {current}; this step requires {required}"),
        ),
        KataStoreError::MissingPrevious(get) => ActionError::new(
            409,
            "get_out_of_order",
            format!("{action}: the {get} Get must be recorded before this step"),
        ),
        KataStoreError::SignatureOpen(id) => ActionError::new(
            409,
            "kata_signature_open",
            format!("{action}: the signature is already owned by open kata {id}"),
        ),
        KataStoreError::InstrumentMissing(id) => invalid(
            "instrument_version_id",
            "not_found",
            format!("no eval version {id} in this tenant"),
        ),
        KataStoreError::InstrumentNotLocked(id) => ActionError::new(
            422,
            "instrument_not_locked",
            format!(
                "{action}: eval version {id} has no locked split; draw and lock one before \
                 pre-registering it"
            ),
        ),
        KataStoreError::MetricMissing { version_id, key } => invalid(
            "metric_key",
            "not_found",
            match key {
                Some(key) => format!("eval version {version_id} has no quality metric {key:?}"),
                None => format!("eval version {version_id} has no quality metric"),
            },
        ),
        KataStoreError::HypothesisMalformed(field) => invalid(
            field,
            "invalid_value",
            "the hypothesis is a non-empty prediction and an instrument version",
        ),
        KataStoreError::RunMissing(id) => {
            ActionError::resource_not_found(&format!("such eval run ({id})"))
        }
        KataStoreError::RunNotComplete { run_id, status } => ActionError::new(
            409,
            "run_not_complete",
            if never_completes(&status) {
                format!(
                    "{action}: run {run_id} is {status} and never completes. A kata measures only \
                     the runs its hypothesis pinned: close this kata and open another"
                )
            } else {
                format!("{action}: run {run_id} is {status}; a measurement reads a complete run")
            },
        ),
        KataStoreError::InstrumentMismatch {
            run_id,
            expected,
            actual,
        } => ActionError::new(
            409,
            "instrument_mismatch",
            format!(
                "{action}: run {run_id} graded eval version {actual}, but the kata pre-registered \
                 {expected}"
            ),
        ),
        KataStoreError::NoHeldOutCases(run_id) => ActionError::new(
            422,
            "no_held_out_cases",
            format!("{action}: run {run_id} graded no case on the held-out split"),
        ),
        KataStoreError::NoiseBandUnusable => invalid(
            "prediction.noise_band",
            "invalid_value",
            "must be a finite number >= 0",
        ),
        KataStoreError::RevertTarget(detail) => ActionError::new(
            422,
            "revert_target_unresolved",
            format!("{action}: a measured regression cannot be reverted: {detail}"),
        ),
        KataStoreError::NotOpen { status } => ActionError::new(
            409,
            "kata_not_open",
            format!("{action}: the kata is {status}; this act needs a live kata"),
        ),
        KataStoreError::PredictionMissing => invalid(
            "prediction",
            "kata_prediction_missing",
            "a candidate needs a pre-registered prediction",
        ),
        KataStoreError::RevertMissing => invalid(
            "restored_ref",
            "kata_revert_missing",
            "a reverted close must name the version it restored",
        ),
        KataStoreError::BenchmarkMismatch(detail) => ActionError::new(
            409,
            "benchmark_instrument_mismatch",
            format!("{action}: {detail}"),
        ),
        KataStoreError::BenchmarkRunRefused { run_id, detail } => ActionError::new(
            422,
            "benchmark_run_not_measurable",
            format!("{action}: benchmark run {run_id}: {detail}"),
        ),
    }
}

/// Whether a run in this state stays without its results for good.
fn never_completes(status: &str) -> bool {
    RunStatus::TERMINAL
        .iter()
        .any(|terminal| terminal.as_str() == status)
}

/// Which held-out scores a run lacks, and how to get each of them. `otherwise` is what is left to
/// do when a score cannot be got.
fn held_out_gap_sentence(
    action: &str,
    run_id: Uuid,
    metric_key: &str,
    gap: store::kata::HeldOutGap,
    otherwise: &str,
) -> String {
    let mut sentence = format!(
        "{action}: run {run_id} has no `{metric_key}` score for {} of its {} planned held-out \
         results (held-out cases: {}, repetitions: {}), so two runs would not be compared on \
         the same work.",
        gap.missing,
        gap.cases * gap.repetitions,
        gap.cases,
        gap.repetitions,
    );
    if gap.awaiting_label > 0 {
        sentence.push_str(&format!(
            " Results that wait for a person's label: {}. Label them with `eval_results.label`.",
            gap.awaiting_label
        ));
    }
    if gap.missing > gap.awaiting_label {
        sentence.push_str(&format!(
            " Start its label again with `reps` {} and without `case_ids` to run what it never \
             ran. A result that exists is not run again: if its score is the missing one, \
             {otherwise}.",
            gap.repetitions
        ));
    }
    sentence
}

/// Refuse a run with a held-out result that the version's present content did not produce.
///
/// The run's own digest is taken when it is created and its cases run later, so content that was
/// edited and put back in between shows in the results alone (RQ-09, AP-04).
async fn one_instrument_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    action: &str,
    version_id: Uuid,
    run_id: Uuid,
    digest: &str,
    way_out: &str,
) -> Result<(), ActionError> {
    let held_out = store::kata::held_out_instruments_tx(&mut *tx, ctx.tenant, run_id, digest)
        .await
        .map_err(|error| kata_error(error, action))?;
    let (code, count, what) = if held_out.other > 0 {
        (
            "result_instrument_changed",
            held_out.other,
            format!(
                "were produced while eval version {version_id} had other content than it has now"
            ),
        )
    } else if held_out.unrecorded > 0 {
        (
            "result_instrument_unrecorded",
            held_out.unrecorded,
            "do not record which content they were produced with, because a server from before \
             that record wrote them"
                .to_owned(),
        )
    } else {
        return Ok(());
    };
    Err(ActionError::new(
        409,
        code,
        format!(
            "{action}: {count} of the {} held-out results of run {run_id} {what}. A result that \
             exists is not run again. {way_out}",
            held_out.results
        ),
    ))
}

// ── inputs ───────────────────────────────────────────────────────────────────────────────

/// `kata.open`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct KataOpenIn {
    /// The active V2 job binding the kata runs on (its pin is copied onto the kata).
    pub job_binding_id: Uuid,
    /// The signature that stays unique among live katas (P4.2).
    pub signature: String,
    /// Display title.
    pub title: String,
    /// `procedure | prompt | knowledge | tool | job_config | code`.
    pub target_surface: String,
    /// What the change targets.
    pub target_ref: String,
    /// The tenant the kata coaches. The kata row itself lives in the kata tenant; this is a
    /// pinned reference it never writes in (D45, D-T5-6).
    pub target_tenant_id: Uuid,
    /// The instrument that will measure the change (P4: without one, no kata opens).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instrument_version_id: Option<Uuid>,
    /// The success threshold (P4: without one, no kata opens; P2 reads it at measure).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub threshold: Option<f64>,
    /// The textual success threshold (`instrument_kind = "contract"`, v1-p119-1): a contract
    /// kata's threshold is a sentence, not a number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub threshold_text: Option<String>,
    // ── the union's second instrument shape (D-T5-2, F-T5-1) ─────────────────────────────
    /// `eval` (default) or `benchmark`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instrument_kind: Option<String>,
    /// The benchmark suite that will measure the change (`instrument_kind = "benchmark"`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instrument_id: Option<Uuid>,
    /// The suite's dataset revision, recorded as the instrument's version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instrument_version: Option<String>,
    /// The held-out split; a benchmark instrument's is always `test`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub split: Option<String>,
    /// The locked split's sha — a benchmark suite's `seed_sha256`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub split_sha256: Option<String>,
    /// The pre-registered prediction payload (the lane's record; an object).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prediction: Option<Value>,
    /// The baseline's noise band (C1-D1): how far the score moves between runs of the unchanged
    /// version. A kata on an eval version does not open without one, here or in
    /// `prediction.noise_band`; a benchmark or contract kata needs none. Recorded in
    /// `prediction_payload`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub noise_band: Option<f64>,
    /// The `metric_threshold` version the baseline read (C1-D1), recorded in `prediction_payload`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub threshold_version: Option<i64>,
    /// The target version the kata measures against (pinned configuration refs).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_ref: Option<Value>,
}

/// `kata.adopt` — a person's adoption of a measured improvement.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct KataAdoptIn {
    /// The kata.
    pub kata_id: Uuid,
    /// The adopter's note.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// One kata by id.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct KataIdIn {
    /// The kata id.
    pub id: Uuid,
}

/// `kata.observe` — Go to See.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct KataObserveIn {
    /// The kata.
    pub kata_id: Uuid,
    /// What the work and its evidence show.
    pub observation: String,
}

/// `kata.analyse` — Grasp the Situation.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct KataAnalyseIn {
    /// The kata.
    pub kata_id: Uuid,
    /// The problem statement, with its data.
    pub problem_statement: String,
    /// The cause the analysis identifies (C1-D2).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cause: Option<String>,
    /// The measured deviation that opened the analysis (C1-D2).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deviation: Option<Value>,
    /// The observed signal against the pinned instrument (C1-D2).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub observed_signal: Option<String>,
}

/// `kata.hypothesise` — the pre-registration, before the candidate has run.
///
/// On an eval version it pins the experiment: `kata.measure` accepts only the baseline run, the
/// candidate label and the metric named here. A benchmark kata names none of them.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct KataHypothesiseIn {
    /// The kata.
    pub kata_id: Uuid,
    /// The falsifiable prediction the measurement will test.
    pub prediction: String,
    /// The locked eval version that will measure it. Omitted when the kata itself pinned the
    /// instrument at open (an eval version or a benchmark suite).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instrument_version_id: Option<Uuid>,
    /// The baseline's eval run. Required on an eval version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub baseline_run_id: Option<Uuid>,
    /// The label (`v<N>`) the candidate run will be started under; no run of the eval has it yet.
    /// Required on an eval version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub candidate_variant: Option<String>,
    /// The quality metric that decides; omitted means the instrument's first quality metric. A
    /// metric only a person scores is refused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metric_key: Option<String>,
}

/// `kata.propose` — Get to Solution.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct KataProposeIn {
    /// The kata.
    pub kata_id: Uuid,
    /// The candidate change's reference (a procedure version, prompt ref, …).
    pub candidate_ref: String,
    /// Optional description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// `kata.standardise` — Get to Standardization.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct KataStandardiseIn {
    /// The kata.
    pub kata_id: Uuid,
    /// The standard the change was folded into (a procedure/prompt/knowledge/job reference).
    pub standard_ref: String,
    /// Optional description of the update.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// `kata.sustain` — Get to Sustainability.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct KataSustainIn {
    /// The kata.
    pub kata_id: Uuid,
    /// How the change is monitored.
    pub monitoring: String,
    /// The guard that catches a regression.
    pub regression_guard: String,
}

/// `kata.stretch` — Get to Stretch (yokoten).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct KataStretchIn {
    /// The kata.
    pub kata_id: Uuid,
    /// The jobs or departments the change is propagated to.
    pub targets: Vec<String>,
}

/// `kata.measure` — the held-out measurement.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct KataMeasureIn {
    /// The kata.
    pub kata_id: Uuid,
    /// The candidate's complete eval run, started under the label the hypothesis pinned.
    pub candidate_run_id: Uuid,
    /// The baseline's complete eval run, the one the hypothesis pinned.
    pub baseline_run_id: Uuid,
    /// The quality metric to read; omitted means the one the hypothesis pinned, and no other is
    /// accepted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metric_key: Option<String>,
}

// ── actions ──────────────────────────────────────────────────────────────────────────────

/// Open one kata on an active binding.
#[crate::action(
    name = "kata.open",
    version = 1,
    kind = "internal",
    scopes = ["kata:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn kata_open(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: KataOpenIn,
) -> Result<HandlerOutput<KataView>, ActionError> {
    let signature = input.signature.trim();
    let title = input.title.trim();
    let target_ref = input.target_ref.trim();
    for (field, value) in [
        ("signature", signature),
        ("title", title),
        ("target_ref", target_ref),
    ] {
        if value.is_empty() {
            return Err(invalid(field, "required", "must not be empty"));
        }
    }
    let Some(surface) = Surface::parse(input.target_surface.trim()) else {
        return Err(invalid(
            "target_surface",
            "invalid_value",
            "must be one of procedure, prompt, knowledge, tool, job_config, code",
        ));
    };
    if let Some(noise_band) = input.noise_band
        && !usable_noise_band(noise_band)
    {
        return Err(invalid(
            "noise_band",
            "invalid_value",
            "must be a finite number >= 0",
        ));
    }
    check_predicted_band(input.prediction.as_ref())?;
    if let Some(threshold_version) = input.threshold_version
        && threshold_version <= 0
    {
        return Err(invalid(
            "threshold_version",
            "invalid_value",
            "must be a positive metric_threshold version",
        ));
    }

    // The kata is its own tenant (D45, conveyor#975): the row and every Get are written under
    // tenant `kata`, whose approvals, autonomy policy and budget the loop runs with. The caller
    // must hold that tenant's membership — this is not a cross-tenant write and not a scope
    // switch, so a caller acting in the tenant the kata coaches is refused by name. `tenant`
    // has no RLS, so this lookup is deliberately unscoped; a missing row means the migration
    // did not apply, which is an internal error, never a silent write in the wrong tenant.
    let kata_tenant: Option<Uuid> = sqlx::query_scalar("SELECT id FROM tenant WHERE slug = 'kata'")
        .fetch_optional(&mut *tx)
        .await
        .map_err(|error| {
            tracing::error!(%error, "kata.open: read the kata tenant");
            ActionError::internal()
        })?;
    let Some(kata_tenant) = kata_tenant else {
        tracing::error!("kata.open: tenant `kata` is absent; 0113_kata_tenant.sql did not apply");
        return Err(ActionError::internal());
    };
    if ctx.tenant.as_uuid() != kata_tenant {
        return Err(ActionError::new(
            409,
            "kata_tenant_required",
            format!(
                "kata.open: a kata opens only in the kata tenant (slug `kata`, {kata_tenant}); \
                 this caller acts in tenant {}",
                ctx.tenant.as_uuid()
            ),
        ));
    }

    // P4: a kata that cannot name an instrument and a success threshold is not opened, nor is one
    // judged by a noise band that nobody recorded. The refusal names every missing piece, because
    // "unmeasurable" is the whole answer. Two instrument shapes exist (D-T5-2): an eval version (main's) and a benchmark suite (the
    // union's), and each carries its own pre-registration.
    let kind = input.instrument_kind.as_deref().unwrap_or("eval");
    let mut benchmark: Option<(Uuid, String, String, String, Value)> = None;
    // (tool id, threshold text) for the contract instrument class (v1-p119-1).
    let mut contract: Option<(Uuid, String)> = None;
    // The locked eval version's held-out split digest, copied onto the kata at open (C1-D1).
    let mut eval_split_sha256: Option<String> = None;
    let (instrument_version_id, threshold) = match kind {
        "eval" => {
            let mut missing = Vec::new();
            if input.instrument_version_id.is_none() {
                missing.push("instrument_version_id (the named instrument)");
            }
            if input.threshold.is_none() {
                missing.push("threshold (the success threshold)");
            }
            let predicted_band = recorded_noise_band(input.prediction.as_ref());
            if input.noise_band.is_none() && matches!(predicted_band, Ok(None)) {
                missing.push(
                    "noise_band (how far the score moves between runs of the unchanged version)",
                );
            }
            if !missing.is_empty() {
                return Err(ActionError::new(
                    422,
                    "kata_not_measurable",
                    format!(
                        "kata.open: a kata opens only with a named instrument, a success \
                         threshold and a noise band; missing {}",
                        missing.join(" and ")
                    ),
                ));
            }
            let instrument_version_id = input.instrument_version_id.expect("checked above");
            // The named instrument must exist and its split must already be locked: the kata
            // opens against a held-out instrument, never a split that can still be drawn.
            let instrument =
                store::kata::instrument_tx(&mut *tx, ctx.tenant, instrument_version_id, None)
                    .await
                    .map_err(|error| kata_error(error, "kata.open"))?;
            eval_split_sha256 = Some(instrument.split_sha256);
            (Some(instrument_version_id), input.threshold)
        }
        "benchmark" => {
            let Some(suite_id) = input.instrument_id else {
                return Err(invalid(
                    "instrument_id",
                    "kata_not_measurable",
                    "a benchmark kata names its suite in instrument_id",
                ));
            };
            let version = input
                .instrument_version
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .ok_or_else(|| {
                    invalid(
                        "instrument_version",
                        "required",
                        "a benchmark kata records the suite's dataset revision",
                    )
                })?
                .to_owned();
            if input.split.as_deref().unwrap_or("test") != "test" {
                return Err(invalid(
                    "split",
                    "invalid_value",
                    "a benchmark measurement is the suite's held-out number; split must be test",
                ));
            }
            let sha = input
                .split_sha256
                .as_deref()
                .map(str::trim)
                .filter(|value| value.len() == 64 && value.chars().all(|c| c.is_ascii_hexdigit()))
                .ok_or_else(|| {
                    invalid(
                        "split_sha256",
                        "invalid_value",
                        "a benchmark kata pins the suite's locked seed (64 hex characters)",
                    )
                })?
                .to_lowercase();
            let prediction = input
                .prediction
                .clone()
                .filter(Value::is_object)
                .ok_or_else(|| {
                    invalid(
                        "prediction",
                        "kata_not_measurable",
                        "a benchmark kata pre-registers its prediction as an object",
                    )
                })?;
            let threshold = input
                .threshold
                .or_else(|| prediction.get("threshold").and_then(Value::as_f64));
            let Some(threshold) = threshold else {
                return Err(ActionError::new(
                    422,
                    "kata_not_measurable",
                    "kata.open: a benchmark kata needs a success threshold (in the input or the \
                     prediction payload)",
                ));
            };
            // The suite must exist and its locked dataset IS the held-out wall: the kata's
            // pinned sha is the suite's seed hash, so later a swapped dataset cannot measure it.
            let seed: Option<String> = sqlx::query_scalar(
                "SELECT seed_sha256 FROM benchmark_suite WHERE tenant_id = $1 AND id = $2",
            )
            .bind(ctx.tenant.as_uuid())
            .bind(suite_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|error| {
                tracing::error!(%error, "kata.open: read the benchmark suite");
                ActionError::internal()
            })?;
            let Some(seed) = seed else {
                return Err(invalid(
                    "instrument_id",
                    "not_found",
                    "no benchmark suite with that id in this tenant",
                ));
            };
            if seed != sha {
                return Err(invalid(
                    "split_sha256",
                    "invalid_value",
                    "the pinned sha is not the suite's locked seed hash",
                ));
            }
            benchmark = Some((suite_id, version, "test".to_owned(), sha, prediction));
            (None, Some(threshold))
        }
        "contract" => {
            // A contract instrument's success threshold is its sentence, and its instrument is
            // the published tool whose recorded output contract the test checks (v1-p119-1).
            let Some(tool_id) = input.instrument_id else {
                return Err(invalid(
                    "instrument_id",
                    "kata_not_measurable",
                    "a contract kata names the published tool whose contract it measures",
                ));
            };
            let text = input
                .threshold_text
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .ok_or_else(|| {
                    invalid(
                        "threshold_text",
                        "kata_not_measurable",
                        "a contract kata records its success threshold as text",
                    )
                })?
                .to_owned();
            let tool = store::tool::contract_tool_by_id_tx(&mut *tx, ctx.tenant, tool_id)
                .await
                .map_err(|error| {
                    tracing::error!(%error, "kata.open: read the contract tool");
                    ActionError::internal()
                })?;
            let Some(tool) = tool else {
                return Err(invalid(
                    "instrument_id",
                    "not_found",
                    "no published tool with that id in this tenant",
                ));
            };
            if tool.output_schema.is_none() {
                return Err(ActionError::new(
                    409,
                    "contract_missing",
                    "kata.open: the named tool records no output contract, so there is nothing to \
                     measure",
                ));
            }
            contract = Some((tool_id, text));
            (None, None)
        }
        other => {
            return Err(invalid(
                "instrument_kind",
                "invalid_value",
                format!("must be `eval`, `benchmark` or `contract`, not {other:?}"),
            ));
        }
    };
    // A contract instrument's threshold is its sentence, not a number; the numeric threshold is
    // required (and validated) for the two numeric instrument shapes only.
    let threshold = match (contract.is_some(), threshold) {
        (true, _) => None,
        (false, Some(value)) => {
            if !(value.is_finite() && value >= 0.0) {
                return Err(invalid(
                    "threshold",
                    "invalid_value",
                    "must be a finite number >= 0",
                ));
            }
            Some(value)
        }
        (false, None) => {
            return Err(invalid(
                "threshold",
                "required",
                "a kata needs a success threshold",
            ));
        }
    };

    // C1-D1: the baseline's noise band and metric_threshold version live on the existing
    // `prediction_payload` jsonb; the live schema carries the baseline by composition without a
    // new column or table.
    let mut prediction_payload = match (benchmark.as_ref(), input.prediction.clone()) {
        (Some(benchmark), _) => Some(benchmark.4.clone()),
        (None, Some(value)) => {
            if !value.is_object() {
                return Err(invalid(
                    "prediction",
                    "invalid_value",
                    "a prediction payload must be a JSON object",
                ));
            }
            Some(value)
        }
        (None, None) => None,
    };
    if input.noise_band.is_some() || input.threshold_version.is_some() {
        let mut object = prediction_payload
            .take()
            .and_then(|value| value.as_object().cloned())
            .unwrap_or_default();
        if let Some(noise_band) = input.noise_band {
            object.insert("noise_band".to_owned(), json!(noise_band));
        }
        if let Some(threshold_version) = input.threshold_version {
            object.insert("threshold_version".to_owned(), json!(threshold_version));
        }
        prediction_payload = Some(Value::Object(object));
    }

    // P2: pin the procedure version that is live now, so a measured regression restores
    // exactly the pre-kata state. A non-procedure surface (or a free-form target reference)
    // has no procedure row to pin; `target_ref` stays the evidence.
    let baseline_version_id = if surface == Surface::Procedure {
        match Uuid::parse_str(target_ref) {
            Ok(id) => {
                let sop = store::procedure::get_sop_tx(&mut *tx, ctx.tenant, id)
                    .await
                    .map_err(|error| match error {
                        store::procedure::SopStoreError::Database(error) => {
                            store_error(error, "kata.open")
                        }
                        _ => ActionError::internal(),
                    })?;
                match sop {
                    Some(sop) => Some(sop.id),
                    None => {
                        return Err(invalid(
                            "target_ref",
                            "not_found",
                            format!("no procedure {id} in this tenant"),
                        ));
                    }
                }
            }
            Err(_) => None,
        }
    } else {
        None
    };

    // The kata is an ordinary job on the V2 spine: it opens only on an ACTIVE binding, and it
    // copies the binding's pin. A retired binding is `409 job_binding_stale`, the same refusal a
    // run gets (D38).
    let binding =
        store::organisation::job_binding_get_tx(&mut *tx, ctx.tenant, input.job_binding_id)
            .await
            .map_err(|error| match error {
                store::organisation::OrganisationStoreError::Database(error) => {
                    store_error(error, "kata.open")
                }
                store::organisation::OrganisationStoreError::NotFound(_) => {
                    ActionError::resource_not_found("such job binding")
                }
                _ => ActionError::internal(),
            })?;
    if binding.status != "active" {
        return Err(ActionError::new(
            409,
            "job_binding_stale",
            format!(
                "kata.open: job binding {} is {}; a kata opens only on an active binding",
                binding.id, binding.status
            ),
        ));
    }

    let row = store::kata::open_tx(
        &mut *tx,
        ctx.tenant,
        NewKata {
            job_binding_id: binding.id,
            release_hash: binding.release_hash.clone(),
            signature: signature.to_owned(),
            title: title.to_owned(),
            target_surface: surface.as_str().to_owned(),
            target_ref: target_ref.to_owned(),
            threshold,
            threshold_text: contract.as_ref().map(|contract| contract.1.clone()),
            instrument_version_id,
            baseline_version_id,
            created_by: Some(ctx.actor_id),
            project_id: None,
            instrument_kind: benchmark
                .as_ref()
                .map(|_| "benchmark".to_owned())
                .or_else(|| contract.as_ref().map(|_| "contract".to_owned())),
            instrument_id: benchmark
                .as_ref()
                .map(|benchmark| benchmark.0)
                .or_else(|| contract.as_ref().map(|contract| contract.0)),
            instrument_version: benchmark.as_ref().map(|benchmark| benchmark.1.clone()),
            split: benchmark
                .as_ref()
                .map(|benchmark| benchmark.2.clone())
                .or_else(|| eval_split_sha256.as_ref().map(|_| "test".to_owned())),
            split_sha256: benchmark
                .as_ref()
                .map(|benchmark| benchmark.3.clone())
                .or(eval_split_sha256),
            prediction_payload,
            base_ref: input.base_ref.clone(),
            target_tenant_id: Some(input.target_tenant_id),
        },
    )
    .await
    .map_err(|error| kata_error(error, "kata.open"))?;
    let kata_id = row.id;
    let view = view_tx(&mut *tx, ctx.tenant, row).await?;
    emit(&mut *tx, &ctx, kata_id, "kata.opened", &view.status).await?;
    Ok(HandlerOutput::created(view))
}

/// One kata, its Gets and its measurement.
#[crate::action(
    name = "kata.get",
    version = 1,
    kind = "internal",
    scopes = ["kata:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn kata_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: KataIdIn,
) -> Result<KataView, ActionError> {
    let row = store::kata::get_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| kata_error(error, "kata.get"))?;
    view_tx(&mut *tx, ctx.tenant, row).await
}

/// Go to See: record the observation.
#[crate::action(
    name = "kata.observe",
    version = 1,
    kind = "internal",
    scopes = ["kata:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn kata_observe(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: KataObserveIn,
) -> Result<KataView, ActionError> {
    let observation = input.observation.trim();
    if observation.is_empty() {
        return Err(invalid("observation", "required", "must not be empty"));
    }
    let row = store::kata::record_get_tx(
        &mut *tx,
        ctx.tenant,
        input.kata_id,
        Get::Observe,
        json!({ "observation": observation }),
        Some(ctx.actor_id),
    )
    .await
    .map_err(|error| kata_error(error, "kata.observe"))?;
    let view = view_tx(&mut *tx, ctx.tenant, row).await?;
    emit(&mut *tx, &ctx, input.kata_id, "kata.observed", &view.status).await?;
    Ok(view)
}

/// Grasp the Situation: record the problem statement.
#[crate::action(
    name = "kata.analyse",
    version = 1,
    kind = "internal",
    scopes = ["kata:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn kata_analyse(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: KataAnalyseIn,
) -> Result<KataView, ActionError> {
    let statement = input.problem_statement.trim();
    if statement.is_empty() {
        return Err(invalid(
            "problem_statement",
            "required",
            "must not be empty",
        ));
    }
    let kata = store::kata::get_tx(&mut *tx, ctx.tenant, input.kata_id)
        .await
        .map_err(|error| kata_error(error, "kata.analyse"))?;
    let cause = input
        .cause
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let observed_signal = input
        .observed_signal
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let mut problem = json!({
        "problem_statement": statement,
        "instrument": {
            "kind": kata.instrument_kind.clone().unwrap_or_else(|| "eval".to_owned()),
            "version_id": kata.instrument_version_id.map(hex),
            "id": kata.instrument_id.map(hex),
            "version": kata.instrument_version.clone(),
            "split_sha256": kata.split_sha256.clone(),
        },
    });
    if let Some(cause) = cause {
        problem["cause"] = json!(cause);
    }
    if let Some(deviation) = input.deviation {
        problem["deviation"] = deviation;
    }
    if let Some(observed_signal) = observed_signal {
        problem["observed_signal"] = json!(observed_signal);
    }
    let row = store::kata::record_get_tx(
        &mut *tx,
        ctx.tenant,
        input.kata_id,
        Get::Analyse,
        problem,
        Some(ctx.actor_id),
    )
    .await
    .map_err(|error| kata_error(error, "kata.analyse"))?;
    let view = view_tx(&mut *tx, ctx.tenant, row).await?;
    emit(&mut *tx, &ctx, input.kata_id, "kata.analysed", &view.status).await?;
    Ok(view)
}

/// Pre-register the prediction and the instrument version (P1.1).
#[crate::action(
    name = "kata.hypothesise",
    version = 1,
    kind = "internal",
    scopes = ["kata:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn kata_hypothesise(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: KataHypothesiseIn,
) -> Result<KataView, ActionError> {
    let prediction = input.prediction.trim();
    if prediction.is_empty() {
        return Err(invalid("prediction", "required", "must not be empty"));
    }
    // P4 pinned the instrument at open. The hypothesis may only confirm it: an instrument
    // chosen after the kata opened is not the one the kata was opened to test.
    let kata = store::kata::get_tx(&mut *tx, ctx.tenant, input.kata_id)
        .await
        .map_err(|error| kata_error(error, "kata.hypothesise"))?;
    let required = Get::Hypothesis.requires_status().unwrap_or("open");
    if kata.status != required {
        return Err(kata_error(
            KataStoreError::GetOutOfOrder {
                current: kata.status,
                required: required.to_owned(),
            },
            "kata.hypothesise",
        ));
    }
    let benchmark = kata.instrument_kind.as_deref() == Some("benchmark");
    let instrument_version_id = match (
        benchmark,
        input.instrument_version_id,
        kata.instrument_version_id,
    ) {
        (true, Some(named), _) => {
            return Err(ActionError::new(
                409,
                "instrument_mismatch",
                format!(
                    "kata.hypothesise: the kata opened against a benchmark suite, but the \
                     hypothesis names eval version {named}; the instrument is the one the kata \
                     was opened with"
                ),
            ));
        }
        (true, None, _) => None,
        // A version named here must exist with a locked split, and confirm the pinned one.
        (false, Some(named), pinned) => {
            store::kata::instrument_tx(&mut *tx, ctx.tenant, named, None)
                .await
                .map_err(|error| kata_error(error, "kata.hypothesise"))?;
            if let Some(pinned) = pinned
                && pinned != named
            {
                return Err(ActionError::new(
                    409,
                    "instrument_mismatch",
                    format!(
                        "kata.hypothesise: the kata opened against instrument {pinned}, but \
                         the hypothesis names {named}; the instrument is the one the kata was \
                         opened with"
                    ),
                ));
            }
            Some(named)
        }
        // Omitted: the version pinned at open is the one being confirmed.
        (false, None, Some(pinned)) => Some(pinned),
        (false, None, None) => {
            return Err(invalid(
                "instrument_version_id",
                "required",
                "a hypothesis must name the locked instrument that will measure it",
            ));
        }
    };
    let mut content = json!({ "prediction": prediction });
    if let Some(id) = instrument_version_id {
        content["instrument_version_id"] = json!(id);
        content["experiment"] = json!(pin_experiment_tx(&mut *tx, &ctx, id, &input).await?);
    } else if let Some(field) = [
        ("baseline_run_id", input.baseline_run_id.is_some()),
        ("candidate_variant", input.candidate_variant.is_some()),
        ("metric_key", input.metric_key.is_some()),
    ]
    .into_iter()
    .find_map(|(field, named)| named.then_some(field))
    {
        return Err(invalid(
            field,
            "invalid_value",
            "this kata is measured on a benchmark suite; only an eval version is measured by a \
             baseline run, a candidate label and a metric",
        ));
    }
    if benchmark {
        content["instrument_kind"] = json!("benchmark");
    }
    let row = store::kata::record_get_tx(
        &mut *tx,
        ctx.tenant,
        input.kata_id,
        Get::Hypothesis,
        content,
        Some(ctx.actor_id),
    )
    .await
    .map_err(|error| kata_error(error, "kata.hypothesise"))?;
    let view = view_tx(&mut *tx, ctx.tenant, row).await?;
    emit(
        &mut *tx,
        &ctx,
        input.kata_id,
        "kata.hypothesised",
        &view.status,
    )
    .await?;
    Ok(view)
}

/// The experiment a hypothesis on an eval version pins. The baseline may have run already; the
/// candidate may not. Runs under other labels may have shown what the candidate will score, and so
/// may a kata closed before: those are not refused but listed with the measurement
/// (`earlier_attempts`).
async fn pin_experiment_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    version_id: Uuid,
    input: &KataHypothesiseIn,
) -> Result<Experiment, ActionError> {
    const ACTION: &str = "kata.hypothesise";
    let Some(baseline_run_id) = input.baseline_run_id else {
        return Err(invalid(
            "baseline_run_id",
            "required",
            "a hypothesis names the baseline run the candidate will be measured against",
        ));
    };
    let Some(label) = input.candidate_variant.as_deref() else {
        return Err(invalid(
            "candidate_variant",
            "required",
            "a hypothesis names the label (`v<N>`) the candidate run will be started under",
        ));
    };
    let Ok(candidate @ Variant::Numbered(_)) = Variant::parse(label.trim()) else {
        return Err(invalid(
            "candidate_variant",
            "invalid_value",
            "a candidate label is `v<N>`",
        ));
    };
    let instrument = store::kata::instrument_tx(
        &mut *tx,
        ctx.tenant,
        version_id,
        input.metric_key.as_deref(),
    )
    .await
    .map_err(|error| kata_error(error, ACTION))?;
    if matches!(instrument.grader_kind.as_str(), "human" | "none") {
        return Err(invalid(
            "metric_key",
            "metric_not_scored",
            format!(
                "no grader scores `{}`: a run leaves it to a person, so a measurement would find \
                 no number. Name a quality metric that a program or a model grades",
                instrument.metric_key
            ),
        ));
    }
    let baseline = store::kata::run_tx(&mut *tx, ctx.tenant, baseline_run_id)
        .await
        .map_err(|error| kata_error(error, ACTION))?;
    if baseline.version_id != version_id {
        return Err(kata_error(
            KataStoreError::InstrumentMismatch {
                run_id: baseline_run_id,
                expected: version_id,
                actual: baseline.version_id,
            },
            ACTION,
        ));
    }
    if never_completes(&baseline.status) {
        return Err(ActionError::new(
            409,
            "run_not_complete",
            format!(
                "{ACTION}: run {baseline_run_id} is {} and never completes; name another \
                 baseline run",
                baseline.status
            ),
        ));
    }
    usable_baseline_tx(&mut *tx, ctx, &instrument, baseline_run_id, &baseline).await?;
    store::kata::lock_runs_of_eval_tx(&mut *tx, ctx.tenant, instrument.eval_id)
        .await
        .map_err(|error| kata_error(error, ACTION))?;
    let candidate_variant = candidate.as_str();
    if let Some(run) =
        store::eval::find_run_tx(&mut *tx, ctx.tenant, instrument.eval_id, &candidate_variant)
            .await
            .map_err(|error| crate::eval::eval_error(error, ACTION))?
    {
        return Err(ActionError::new(
            409,
            "candidate_label_used",
            format!(
                "{ACTION}: run {} already has the label `{candidate_variant}`, and a hypothesis \
                 comes before the candidate's scores. Name a label no run of this eval has used, \
                 and start the candidate under it afterwards",
                run.id
            ),
        ));
    }
    let pinned = store::kata::pinned_labels_tx(&mut *tx, ctx.tenant, instrument.eval_id)
        .await
        .map_err(|error| kata_error(error.into(), ACTION))?;
    if let Some(pin) = pinned
        .iter()
        .find(|pin| pin.candidate_variant == candidate_variant)
    {
        return Err(ActionError::new(
            409,
            "candidate_label_pinned",
            format!(
                "{ACTION}: kata {} has pinned the label `{candidate_variant}` and is not measured \
                 yet, and one run cannot be the candidate of two katas. Name another label, or \
                 close that kata first",
                pin.kata_id
            ),
        ));
    }
    Ok(Experiment {
        baseline_run_id,
        candidate_variant,
        metric_key: instrument.metric_key,
    })
}

/// Refuse a baseline that `kata.measure` would refuse anyway, before anybody pays for a candidate.
/// A baseline that is still running is accepted: its scores are checked at the measurement.
async fn usable_baseline_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    instrument: &store::kata::Instrument,
    run_id: Uuid,
    baseline: &store::kata::RunPin,
) -> Result<(), ActionError> {
    const ACTION: &str = "kata.hypothesise";
    let digest = store::eval::version_digest_tx(&mut *tx, ctx.tenant, instrument.version_id)
        .await
        .map_err(|error| crate::eval::eval_error(error, ACTION))?;
    if baseline
        .instrument_digest
        .as_ref()
        .is_some_and(|measured| *measured != digest)
    {
        return Err(ActionError::new(
            409,
            "instrument_changed",
            format!(
                "{ACTION}: eval version {} changed after run {run_id} was created, so the run's \
                 numbers belong to another instrument. Name a baseline run that was started on \
                 the version as it is now, under a label no run has used (`v<N>`)",
                instrument.version_id
            ),
        ));
    }
    one_instrument_tx(
        &mut *tx,
        ctx,
        ACTION,
        instrument.version_id,
        run_id,
        &digest,
        "Name another baseline run, started under a label no run has used (`v<N>`)",
    )
    .await?;
    if baseline.status != RunStatus::Complete.as_str() {
        return Ok(());
    }
    let gap = store::kata::held_out_gap_tx(
        &mut *tx,
        ctx.tenant,
        instrument.version_id,
        run_id,
        &instrument.metric_key,
    )
    .await
    .map_err(|error| kata_error(error, ACTION))?;
    if gap.missing > 0 {
        return Err(ActionError::new(
            409,
            "held_out_score_missing",
            held_out_gap_sentence(
                ACTION,
                run_id,
                &instrument.metric_key,
                gap,
                "name another baseline run",
            ),
        ));
    }
    Ok(())
}

/// Get to Solution: record the candidate change, after the pre-registration.
#[crate::action(
    name = "kata.propose",
    version = 1,
    kind = "internal",
    scopes = ["kata:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn kata_propose(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: KataProposeIn,
) -> Result<KataView, ActionError> {
    let candidate_ref = input.candidate_ref.trim();
    if candidate_ref.is_empty() {
        return Err(invalid("candidate_ref", "required", "must not be empty"));
    }
    // SPEC_V2 §7.3: candidate selection in a kata is a laya decision over the registered
    // candidate classes when the tenant has an effective `kata.candidate` policy.
    let candidate_facts = json!({
        "candidate_ref": candidate_ref,
        "description": &input.description,
    });
    let candidate_class = match crate::decision_case::decide(
        &mut *tx,
        &ctx,
        crate::decision_case::CaseInput {
            kind: "kata.candidate",
            gate: None,
            question: "Which registered candidate class should this kata pursue?",
            facts: &candidate_facts,
            project_id: None,
            card_id: None,
            meta: Some(json!({"kata_id": input.kata_id})),
        },
    )
    .await?
    {
        Some(decision) => {
            if !decision.accepted() {
                return Err(crate::decision_case::refusal("kata.candidate", &decision));
            }
            Some(decision.answer.trim().to_owned())
        }
        None => None,
    };
    let mut payload = json!({
        "candidate_ref": candidate_ref,
        "description": input.description,
    });
    if let Some(candidate_class) = candidate_class
        && let Some(map) = payload.as_object_mut()
    {
        map.insert("candidate_class".to_owned(), json!(candidate_class));
    }
    let row = store::kata::record_get_tx(
        &mut *tx,
        ctx.tenant,
        input.kata_id,
        Get::Solution,
        payload,
        Some(ctx.actor_id),
    )
    .await
    .map_err(|error| kata_error(error, "kata.propose"))?;
    let view = view_tx(&mut *tx, ctx.tenant, row).await?;
    emit(&mut *tx, &ctx, input.kata_id, "kata.proposed", &view.status).await?;
    Ok(view)
}

/// Get to Standardization: record the update to the procedure, prompt, knowledge or job.
#[crate::action(
    name = "kata.standardise",
    version = 1,
    kind = "internal",
    scopes = ["kata:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn kata_standardise(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: KataStandardiseIn,
) -> Result<KataView, ActionError> {
    let standard_ref = input.standard_ref.trim();
    if standard_ref.is_empty() {
        return Err(invalid("standard_ref", "required", "must not be empty"));
    }
    let row = store::kata::record_get_tx(
        &mut *tx,
        ctx.tenant,
        input.kata_id,
        Get::Standardisation,
        json!({
            "standard_ref": standard_ref,
            "description": input.description,
        }),
        Some(ctx.actor_id),
    )
    .await
    .map_err(|error| kata_error(error, "kata.standardise"))?;
    let view = view_tx(&mut *tx, ctx.tenant, row).await?;
    emit(
        &mut *tx,
        &ctx,
        input.kata_id,
        "kata.standardised",
        &view.status,
    )
    .await?;
    Ok(view)
}

/// Get to Sustainability: record the monitoring and the regression guard.
#[crate::action(
    name = "kata.sustain",
    version = 1,
    kind = "internal",
    scopes = ["kata:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn kata_sustain(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: KataSustainIn,
) -> Result<KataView, ActionError> {
    let monitoring = input.monitoring.trim();
    if monitoring.is_empty() {
        return Err(invalid("monitoring", "required", "must not be empty"));
    }
    let regression_guard = input.regression_guard.trim();
    if regression_guard.is_empty() {
        return Err(invalid("regression_guard", "required", "must not be empty"));
    }
    let row = store::kata::record_get_tx(
        &mut *tx,
        ctx.tenant,
        input.kata_id,
        Get::Sustainability,
        json!({
            "monitoring": monitoring,
            "regression_guard": regression_guard,
        }),
        Some(ctx.actor_id),
    )
    .await
    .map_err(|error| kata_error(error, "kata.sustain"))?;
    let view = view_tx(&mut *tx, ctx.tenant, row).await?;
    emit(
        &mut *tx,
        &ctx,
        input.kata_id,
        "kata.sustained",
        &view.status,
    )
    .await?;
    Ok(view)
}

/// Get to Stretch (yokoten): record the jobs or departments the change is propagated to.
#[crate::action(
    name = "kata.stretch",
    version = 1,
    kind = "internal",
    scopes = ["kata:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn kata_stretch(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: KataStretchIn,
) -> Result<KataView, ActionError> {
    let targets: Vec<String> = input
        .targets
        .iter()
        .map(|target| target.trim().to_owned())
        .filter(|target| !target.is_empty())
        .collect();
    if targets.is_empty() {
        return Err(invalid(
            "targets",
            "required",
            "name at least one job or department the change is propagated to",
        ));
    }
    let row = store::kata::record_get_tx(
        &mut *tx,
        ctx.tenant,
        input.kata_id,
        Get::Stretch,
        json!({ "targets": targets }),
        Some(ctx.actor_id),
    )
    .await
    .map_err(|error| kata_error(error, "kata.stretch"))?;
    let view = view_tx(&mut *tx, ctx.tenant, row).await?;
    emit(
        &mut *tx,
        &ctx,
        input.kata_id,
        "kata.stretched",
        &view.status,
    )
    .await?;
    Ok(view)
}

/// Measure the candidate on the pre-registered instrument's held-out split (P1.2).
#[crate::action(
    name = "kata.measure",
    version = 1,
    kind = "internal",
    scopes = ["kata:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn kata_measure(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: KataMeasureIn,
) -> Result<HandlerOutput<KataView>, ActionError> {
    let kata = store::kata::get_tx(&mut *tx, ctx.tenant, input.kata_id)
        .await
        .map_err(|error| kata_error(error, "kata.measure"))?;

    // The union's second instrument shape: a benchmark suite is measured from two complete
    // benchmark runs of that suite (F-T5-1), not from an eval split.
    if kata.instrument_kind.as_deref() == Some("benchmark") {
        return benchmark_measure(&mut *tx, &ctx, kata, input).await;
    }

    // P1.1's ordering, refused with its own code: there is no measurement without a
    // pre-registered prediction and instrument. The prediction may be main's text column or
    // the lane's payload (the coach pre-registers the object at open).
    let Some(version_id) = kata
        .instrument_version_id
        .filter(|_| kata.prediction.is_some() || predicts(kata.prediction_payload.as_ref()))
    else {
        return Err(ActionError::new(
            409,
            "prediction_missing",
            format!(
                "kata.measure: kata {} has no pre-registered prediction and instrument version; \
                 complete the hypothesis Get first",
                kata.id
            ),
        ));
    };
    // P4 requires the threshold at open; a row without one is not measurable (the synthetic
    // fixtures predate the gate, so this is a 409 rather than an unwrap).
    let Some(threshold) = kata.threshold else {
        return Err(ActionError::new(
            409,
            "threshold_missing",
            format!(
                "kata.measure: kata {} has no success threshold; a kata without one is not \
                 measurable",
                kata.id
            ),
        ));
    };
    if kata.status != "proposed" {
        return Err(ActionError::new(
            409,
            "get_out_of_order",
            format!(
                "kata.measure: the kata is {}; a measurement requires a proposed candidate",
                kata.status
            ),
        ));
    }

    let Some(experiment) = store::kata::experiment_tx(&mut *tx, ctx.tenant, kata.id)
        .await
        .map_err(|error| kata_error(error, "kata.measure"))?
    else {
        return Err(ActionError::new(
            409,
            "experiment_not_pinned",
            format!(
                "kata.measure: the hypothesis of kata {} pinned no baseline run, candidate label \
                 and metric, so nothing shows that they were chosen before the scores were known. \
                 Close this kata and open another",
                kata.id
            ),
        ));
    };
    let instrument = store::kata::instrument_tx(
        &mut *tx,
        ctx.tenant,
        version_id,
        Some(&experiment.metric_key),
    )
    .await
    .map_err(|error| kata_error(error, "kata.measure"))?;
    let candidate = store::kata::run_tx(&mut *tx, ctx.tenant, input.candidate_run_id)
        .await
        .map_err(|error| kata_error(error, "kata.measure"))?;
    let baseline = store::kata::run_tx(&mut *tx, ctx.tenant, input.baseline_run_id)
        .await
        .map_err(|error| kata_error(error, "kata.measure"))?;
    if input.baseline_run_id != experiment.baseline_run_id
        || candidate.variant != experiment.candidate_variant
        || input
            .metric_key
            .as_ref()
            .is_some_and(|key| *key != experiment.metric_key)
    {
        return Err(ActionError::new(
            409,
            "experiment_mismatch",
            format!(
                "kata.measure: the hypothesis pinned baseline run {}, a candidate run labelled \
                 `{}` and the metric `{}`, and this kata is measured by nothing else. If a pinned \
                 run was voided or truncated, close this kata and open another",
                experiment.baseline_run_id, experiment.candidate_variant, experiment.metric_key
            ),
        ));
    }

    // The candidate is a run of its own. A regrade can carry the pinned label, the kata's version
    // and its current digest, and still hold answers that were seen before the hypothesis.
    let borrowed = if candidate.regraded {
        Some("re-graded the stored answers of an earlier run".to_owned())
    } else {
        (candidate.round > 0).then(|| format!("is round {} of a climb", candidate.round))
    };
    if let Some(borrowed) = borrowed {
        return Err(ActionError::new(
            409,
            "candidate_not_its_own_run",
            format!(
                "kata.measure: run {} {borrowed}, so it is not a run that was started for this \
                 kata after its hypothesis. Close this kata and open another, and start its \
                 candidate with `eval_runs.start` under the label its hypothesis pins",
                input.candidate_run_id
            ),
        ));
    }

    let instrument_digest =
        store::eval::version_digest_tx(&mut *tx, ctx.tenant, instrument.version_id)
            .await
            .map_err(|error| crate::eval::eval_error(error, "kata.measure"))?;
    for (run_id, run) in [
        (input.candidate_run_id, candidate),
        (input.baseline_run_id, baseline),
    ] {
        if run.status != "complete" {
            return Err(kata_error(
                KataStoreError::RunNotComplete {
                    run_id,
                    status: run.status,
                },
                "kata.measure",
            ));
        }
        if run.version_id != instrument.version_id {
            return Err(kata_error(
                KataStoreError::InstrumentMismatch {
                    run_id,
                    expected: instrument.version_id,
                    actual: run.version_id,
                },
                "kata.measure",
            ));
        }
        // RQ-09, AP-04: the instrument is frozen. The split lock fixes each case's side, not its
        // content, so a run that measured other cases or another metric is refused here.
        if run
            .instrument_digest
            .is_some_and(|measured| measured != instrument_digest)
        {
            return Err(ActionError::new(
                409,
                "instrument_changed",
                format!(
                    "kata.measure: eval version {} changed after run {run_id} was created, so the \
                     run's numbers belong to another instrument. Restore the edited content or \
                     delete the added case. Otherwise close this kata and open another: after an \
                     edit, approve both sign-offs again and start its baseline under a variant \
                     label no run has used (`v<N>`), because a used label resumes its old run; \
                     after an added or deleted case no run can start on this version, so open it \
                     on a new eval version",
                    instrument.version_id
                ),
            ));
        }
    }

    let candidate_scores = store::kata::held_out_scores_tx(
        &mut *tx,
        ctx.tenant,
        input.candidate_run_id,
        &instrument.metric_key,
    )
    .await;
    let baseline_scores = store::kata::held_out_scores_tx(
        &mut *tx,
        ctx.tenant,
        input.baseline_run_id,
        &instrument.metric_key,
    )
    .await;
    // The digest covers neither a case's id nor its side, so a held-out case that was deleted and
    // created again leaves it unchanged while its scores leave the measurement. The locked split
    // sees that. It is read after the scores, so a deletion between the two reads is caught too.
    let current_split =
        store::eval::current_split_sha256_tx(&mut *tx, ctx.tenant, instrument.version_id)
            .await
            .map_err(|error| crate::eval::eval_error(error, "kata.measure"))?;
    if current_split != instrument.split_sha256 {
        return Err(ActionError::new(
            409,
            "instrument_split_changed",
            format!(
                "kata.measure: the cases of eval version {} are no longer the ones its split was \
                 locked with. A deleted case takes its scores out of the measurement, and \
                 creating it again does not bring them back. Close this kata and open another on \
                 a new eval version",
                instrument.version_id
            ),
        ));
    }
    let candidate_scores = candidate_scores.map_err(|error| kata_error(error, "kata.measure"))?;
    let baseline_scores = baseline_scores.map_err(|error| kata_error(error, "kata.measure"))?;
    for run_id in [input.candidate_run_id, input.baseline_run_id] {
        one_instrument_tx(
            &mut *tx,
            &ctx,
            "kata.measure",
            instrument.version_id,
            run_id,
            &instrument_digest,
            "Close this kata and open another, and start its baseline and its candidate under \
             labels no run has used (`v<N>`)",
        )
        .await?;
        let gap = store::kata::held_out_gap_tx(
            &mut *tx,
            ctx.tenant,
            instrument.version_id,
            run_id,
            &instrument.metric_key,
        )
        .await
        .map_err(|error| kata_error(error, "kata.measure"))?;
        if gap.missing > 0 {
            return Err(ActionError::new(
                409,
                "held_out_score_missing",
                held_out_gap_sentence(
                    "kata.measure",
                    run_id,
                    &instrument.metric_key,
                    gap,
                    "close this kata and open another",
                ),
            ));
        }
    }
    let movement = movement(&candidate_scores, &baseline_scores).ok_or_else(|| {
        ActionError::new(
            422,
            "no_held_out_cases",
            "kata.measure: the held-out split contributed no graded case",
        )
    })?;

    // P2's comparison: the delta, direction-corrected by the metric's `better`, against the
    // threshold recorded when the kata opened.
    let directed_delta = movement.directed_delta(&instrument.better);
    let verdict = verdict(directed_delta, threshold);
    let earlier_attempts = store::kata::earlier_attempts_tx(
        &mut *tx,
        ctx.tenant,
        &kata,
        &instrument,
        [input.candidate_run_id, input.baseline_run_id],
    )
    .await
    .map_err(|error| kata_error(error, "kata.measure"))?;

    let result = json!({
        "split": HELD_OUT_SPLIT,
        "instrument_version_id": version_id,
        "metric_key": instrument.metric_key.clone(),
        "better": instrument.better.clone(),
        "threshold": threshold,
        "candidate": {
            "run_id": input.candidate_run_id,
            "cases": movement.candidate.cases,
            "score": movement.candidate.mean,
        },
        "baseline": {
            "run_id": input.baseline_run_id,
            "cases": movement.baseline.cases,
            "score": movement.baseline.mean,
        },
        "delta": movement.delta,
        "directed_delta": directed_delta,
        "verdict": verdict.as_str(),
        "earlier_attempts": earlier_attempts,
    });

    let (row, _measurement) = store::kata::insert_measurement_tx(
        &mut *tx,
        ctx.tenant,
        NewMeasurement {
            kata_id: kata.id,
            instrument_version_id: instrument.version_id,
            metric_key: instrument.metric_key.clone(),
            candidate_run_id: input.candidate_run_id,
            baseline_run_id: input.baseline_run_id,
            candidate_cases: movement.candidate.cases as i32,
            baseline_cases: movement.baseline.cases as i32,
            candidate_score: movement.candidate.mean,
            baseline_score: movement.baseline.mean,
            delta: movement.delta,
            result,
        },
    )
    .await
    .map_err(|error| kata_error(error, "kata.measure"))?;

    if verdict != Verdict::Regressed {
        let view = view_tx(&mut *tx, ctx.tenant, row).await?;
        emit(&mut *tx, &ctx, kata.id, "kata.measured", &view.status).await?;
        return Ok(HandlerOutput::ok(view));
    }

    // P2: a regression past the threshold reverts the candidate. For a procedure surface the
    // pre-kata version pinned at open is put back; a surface with no restorable version is
    // refused rather than recorded as if it had been reverted.
    let reason = format!(
        "the held-out {} moved {:+.4} against the recorded threshold {:.4} (raw delta {:+.4}, \
         better={}); the candidate regressed past the threshold and was reverted",
        instrument.metric_key, directed_delta, threshold, movement.delta, instrument.better
    );
    let evidence = json!({
        "metric_key": instrument.metric_key,
        "better": instrument.better,
        "delta": movement.delta,
        "directed_delta": directed_delta,
        "threshold": threshold,
        "candidate_score": movement.candidate.mean,
        "baseline_score": movement.baseline.mean,
    });
    let mut baseline_version_id = None;
    let mut candidate_version_id = None;
    let mut restored = false;
    if kata.target_surface == Surface::Procedure.as_str() {
        let candidate_ref = store::kata::candidate_ref_tx(&mut *tx, ctx.tenant, kata.id)
            .await
            .map_err(|error| kata_error(error, "kata.measure"))?;
        let candidate = candidate_ref
            .as_deref()
            .and_then(|raw| Uuid::parse_str(raw).ok());
        match (kata.baseline_version_id, candidate) {
            (Some(baseline), Some(candidate)) => {
                store::kata::restore_procedure_tx(&mut *tx, ctx.tenant, baseline, candidate)
                    .await
                    .map_err(|error| kata_error(error, "kata.measure"))?;
                baseline_version_id = Some(baseline);
                candidate_version_id = Some(candidate);
                restored = true;
            }
            _ => {
                return Err(kata_error(
                    KataStoreError::RevertTarget(format!(
                        "the procedure surface needs the pre-kata version pinned at open and a \
                         candidate version in the solution Get; kata baseline={:?}, \
                         candidate_ref={:?}",
                        kata.baseline_version_id, candidate_ref
                    )),
                    "kata.measure",
                ));
            }
        }
    }
    let (row, _revert) = store::kata::revert_tx(
        &mut *tx,
        ctx.tenant,
        kata.id,
        NewRevert {
            reason,
            baseline_version_id,
            candidate_version_id,
            restored,
            evidence,
            reverted_by: Some(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| kata_error(error, "kata.measure"))?;
    let view = view_tx(&mut *tx, ctx.tenant, row).await?;
    emit(&mut *tx, &ctx, kata.id, "kata.measured", &view.status).await?;
    Ok(HandlerOutput::ok(view))
}

/// Measure a benchmark-instrument kata from two COMPLETE runs of its suite.
///
/// The wall is the suite's locked dataset: the store re-checks the pinned seed and both runs'
/// suite/arm/status before it writes, and this function reads the same rows first only to
/// compute the number and the verdict. The candidate is the `conveyor` arm, the baseline the
/// `baseline` arm; the metric is each run's resolved rate over its graded cases.
async fn benchmark_measure(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    kata: store::kata::KataRow,
    input: KataMeasureIn,
) -> Result<HandlerOutput<KataView>, ActionError> {
    let action = "kata.measure";
    let Some(threshold) = kata.threshold else {
        return Err(ActionError::new(
            409,
            "threshold_missing",
            format!("{action}: kata {} has no success threshold", kata.id),
        ));
    };
    if kata.prediction.is_none() && kata.prediction_payload.is_none() {
        return Err(ActionError::new(
            409,
            "prediction_missing",
            format!(
                "{action}: kata {} has no pre-registered prediction; complete the hypothesis \
                 Get first",
                kata.id
            ),
        ));
    }
    if kata.status != "proposed" {
        return Err(ActionError::new(
            409,
            "get_out_of_order",
            format!(
                "{action}: the kata is {}; a measurement requires a proposed candidate",
                kata.status
            ),
        ));
    }
    let Some(suite_id) = kata.instrument_id else {
        return Err(ActionError::new(
            409,
            "benchmark_instrument_mismatch",
            format!("{action}: the kata names no benchmark suite"),
        ));
    };
    // One judge (S18 §9 decision 1): the improvement job's recorded exact-McNemar verdict,
    // never a second rate-delta rule. The candidate must have been started with the baseline,
    // so the job compared it; this action only reads and records that result.
    let mut runs = [None, None];
    for (index, run_id) in [input.candidate_run_id, input.baseline_run_id]
        .into_iter()
        .enumerate()
    {
        let run = store::benchmark::get_run_tx(&mut *tx, ctx.tenant, run_id)
            .await
            .map_err(|error| crate::benchmark::benchmark_error(error, action))?;
        if run.suite_id != suite_id {
            return Err(benchmark_run_refused(
                run_id,
                "the run measured another suite",
            ));
        }
        if run.status != "succeeded" {
            return Err(benchmark_run_refused(
                run_id,
                &format!(
                    "the run is {}; a measurement reads a complete run",
                    run.status
                ),
            ));
        }
        if run.n_graded <= 0 {
            return Err(benchmark_run_refused(run_id, "the run graded no case"));
        }
        runs[index] = Some(run);
    }
    let candidate = runs[0].take().expect("the candidate run was loaded");
    let baseline = runs[1].take().expect("the baseline run was loaded");

    if candidate.arm != "conveyor" {
        return Err(benchmark_run_refused(
            candidate.id,
            "the candidate is not a conveyor run",
        ));
    }
    if baseline.arm != "conveyor" && baseline.arm != "baseline" {
        return Err(benchmark_run_refused(
            baseline.id,
            "the baseline is neither the promoted conveyor run nor a baseline-arm run",
        ));
    }
    // A conveyor baseline must be the suite's promoted run (measured 2026-12-11): any conveyor
    // run was accepted as the baseline side, so a measurement could name a pair nobody promoted
    // while the trend and screen read the promoted one.
    if baseline.arm == "conveyor" {
        let suite = store::benchmark::get_suite_tx(&mut *tx, ctx.tenant, suite_id)
            .await
            .map_err(|error| crate::benchmark::benchmark_error(error, action))?;
        if suite.baseline_run_id != Some(baseline.id) {
            return Err(ActionError::new(
                409,
                "benchmark_baseline_not_promoted",
                format!(
                    "{action}: the conveyor baseline run {} is not the suite's promoted run ({}); \
                     promote it first so the measurement names the baseline of record",
                    baseline.id,
                    suite
                        .baseline_run_id
                        .map(|id| id.to_string())
                        .unwrap_or_else(|| "none".to_owned()),
                ),
            ));
        }
    }
    let Some(recorded) = candidate.improvement_verdict.as_deref() else {
        return Err(ActionError::new(
            409,
            "benchmark_not_compared",
            format!(
                "{action}: the candidate run {} carries no improvement verdict; start it with \
                 baseline_run_id so the improvement job records the exact comparison",
                candidate.id
            ),
        ));
    };
    if candidate.improvement_of_run_id != Some(baseline.id) {
        return Err(ActionError::new(
            409,
            "benchmark_not_compared",
            format!(
                "{action}: the candidate run {} was compared against {:?}, not the baseline {}",
                candidate.id, candidate.improvement_of_run_id, baseline.id
            ),
        ));
    }
    // Re-derive the exact comparison from the two runs so the measurement names what was
    // compared; the verdict itself stays the job's recorded one.
    let comparison = compare_two_tx(&mut *tx, ctx.tenant, &candidate, &baseline, action).await?;
    if !comparison.comparable {
        return Err(benchmark_run_refused(
            candidate.id,
            comparison
                .reason
                .as_deref()
                .unwrap_or("the runs are not comparable"),
        ));
    }
    let kata_verdict = match recorded {
        "keep" => Verdict::Improved,
        "revert" => Verdict::Regressed,
        "inconclusive" => Verdict::Flat,
        other => {
            return Err(ActionError::new(
                409,
                "benchmark_not_compared",
                format!(
                    "{action}: the recorded improvement verdict {other:?} is not keep, revert or \
                     inconclusive"
                ),
            ));
        }
    };
    // The candidate's declared verdict metric decides which pairing is measured: the graded
    // intersection (default) or the complete-suite all-cases table. `comparison` carries both.
    let metric = candidate
        .options
        .get("verdict_metric")
        .and_then(|value| value.as_str())
        .unwrap_or("graded");
    let (
        metric_key,
        candidate_cases,
        baseline_cases,
        candidate_score,
        baseline_score,
        p_value,
        a_only,
        b_only,
    ) = if metric == "all_cases" {
        let Some(all) = comparison.all_cases.as_ref() else {
            return Err(ActionError::new(
                409,
                "benchmark_not_compared",
                format!(
                    "{action}: the candidate declared the all-cases verdict metric but the \
                     all-cases view is unavailable: {}",
                    comparison
                        .all_cases_reason
                        .as_deref()
                        .unwrap_or("no reason recorded")
                ),
            ));
        };
        if all.cases == 0 {
            return Err(ActionError::new(
                409,
                "benchmark_not_compared",
                format!("{action}: the all-cases view paired no case"),
            ));
        }
        let cases = all.cases as i32;
        (
            "resolved_rate_all_cases",
            cases,
            cases,
            all.a_resolved as f64 / f64::from(cases),
            all.b_resolved as f64 / f64::from(cases),
            all.p_value,
            all.a_only,
            all.b_only,
        )
    } else {
        (
            "resolved_rate",
            candidate.n_graded,
            baseline.n_graded,
            f64::from(candidate.n_resolved) / f64::from(candidate.n_graded),
            f64::from(baseline.n_resolved) / f64::from(baseline.n_graded),
            comparison.p_value.unwrap_or(1.0),
            comparison.a_only.unwrap_or(0),
            comparison.b_only.unwrap_or(0),
        )
    };
    let delta = candidate_score - baseline_score;
    let result = json!({
        "split": HELD_OUT_SPLIT,
        "instrument_kind": "benchmark",
        "instrument_id": suite_id,
        "instrument_version": kata.instrument_version,
        "metric_key": metric_key,
        "better": "higher",
        "threshold": threshold,
        "candidate": {
            "run_id": candidate.id,
            "cases": candidate_cases,
            "score": candidate_score,
        },
        "baseline": {
            "run_id": baseline.id,
            "cases": baseline_cases,
            "score": baseline_score,
        },
        "delta": delta,
        "directed_delta": delta,
        "improvement_verdict": recorded,
        "improvement_note": candidate.improvement_note.clone(),
        "comparison": comparison.clone(),
        "verdict": kata_verdict.as_str(),
    });
    let (row, _measurement) = store::kata::benchmark_measurement_tx(
        &mut *tx,
        ctx.tenant,
        store::kata::NewBenchmarkMeasurement {
            kata_id: kata.id,
            candidate_run_id: candidate.id,
            baseline_run_id: baseline.id,
            candidate_cases,
            baseline_cases,
            candidate_score,
            baseline_score,
            delta,
            metric_key: metric_key.to_owned(),
            result,
        },
    )
    .await
    .map_err(|error| kata_error(error, action))?;
    if kata_verdict != Verdict::Regressed {
        let view = view_tx(&mut *tx, ctx.tenant, row).await?;
        emit(&mut *tx, ctx, kata.id, "kata.measured", &view.status).await?;
        return Ok(HandlerOutput::ok(view));
    }
    // The improvement job's recorded regression reaches the kata. A procedure surface restores
    // its pinned version; any other surface records the revert as not restored, exactly like the
    // eval path.
    let reason = format!(
        "the improvement job recorded `{recorded}` (p = {p_value:.4}; {a_only} candidate-only \
         vs {b_only} baseline-only); the candidate was reverted"
    );
    let evidence = json!({
        "metric_key": metric_key,
        "better": "higher",
        "delta": delta,
        "directed_delta": delta,
        "improvement_verdict": recorded,
        "improvement_note": candidate.improvement_note,
        "comparison": comparison,
        "candidate_score": candidate_score,
        "baseline_score": baseline_score,
    });
    let mut baseline_version_id = None;
    let mut candidate_version_id = None;
    let mut restored = false;
    if kata.target_surface == Surface::Procedure.as_str() {
        let candidate_ref = store::kata::candidate_ref_tx(&mut *tx, ctx.tenant, kata.id)
            .await
            .map_err(|error| kata_error(error, action))?;
        let candidate = candidate_ref
            .as_deref()
            .and_then(|raw| Uuid::parse_str(raw).ok());
        match (kata.baseline_version_id, candidate) {
            (Some(baseline), Some(candidate)) => {
                store::kata::restore_procedure_tx(&mut *tx, ctx.tenant, baseline, candidate)
                    .await
                    .map_err(|error| kata_error(error, action))?;
                baseline_version_id = Some(baseline);
                candidate_version_id = Some(candidate);
                restored = true;
            }
            _ => {
                return Err(kata_error(
                    store::kata::KataStoreError::RevertTarget(format!(
                        "the procedure surface needs the pre-kata version pinned at open and a \
                         candidate version in the solution Get; kata baseline={:?}, \
                         candidate_ref={:?}",
                        kata.baseline_version_id, candidate_ref
                    )),
                    action,
                ));
            }
        }
    }
    let (row, _revert) = store::kata::revert_tx(
        &mut *tx,
        ctx.tenant,
        kata.id,
        store::kata::NewRevert {
            reason,
            baseline_version_id,
            candidate_version_id,
            restored,
            evidence,
            reverted_by: Some(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| kata_error(error, action))?;
    let view = view_tx(&mut *tx, ctx.tenant, row).await?;
    emit(&mut *tx, ctx, kata.id, "kata.measured", &view.status).await?;
    Ok(HandlerOutput::ok(view))
}

/// The typed refusal for a benchmark run that cannot measure the kata's suite.
fn benchmark_run_refused(run_id: Uuid, detail: &str) -> ActionError {
    invalid(
        "run_id",
        "benchmark_run_not_measurable",
        format!("benchmark run {run_id}: {detail}"),
    )
}

/// `kata.adopt`'s approval target: the kata this adoption decides, from the input alone.
fn target_kata_adopt(input: &KataAdoptIn) -> Result<String, String> {
    Ok(format!("kata/{}", input.kata_id))
}

/// Whether the kata itself pins an instrument: an eval version or a benchmark/contract id.
fn kata_has_instrument(kata: &KataRow) -> bool {
    kata.instrument_version_id.is_some() || kata.instrument_id.is_some()
}

/// Whether the measurement names the instrument that produced its number.
fn measurement_has_instrument(measurement: &KataMeasurementRow) -> bool {
    measurement.instrument_version_id.is_some()
        || measurement.instrument_id.is_some()
        || measurement.instrument_kind.is_some()
}

/// The adoption decision's metadata: instrument, before/after pair and the keep/revert rule.
fn adoption_decision_meta(
    kata: &KataRow,
    measurement: &KataMeasurementRow,
    approval_id: Uuid,
    adopted_by: Uuid,
    note: &str,
    verdict: &str,
    candidate_ref: Option<&str>,
) -> Value {
    let instrument = json!({
        "kind": kata.instrument_kind.clone().unwrap_or_else(|| "eval".to_owned()),
        "version_id": kata.instrument_version_id.map(hex),
        "id": kata.instrument_id.map(hex),
        "version": kata.instrument_version.clone(),
        "split": kata.split.clone(),
        "split_sha256": kata.split_sha256.clone(),
        "noise_band": kata
            .prediction_payload
            .as_ref()
            .and_then(|payload| payload.get("noise_band"))
            .cloned(),
        "threshold_version": kata
            .prediction_payload
            .as_ref()
            .and_then(|payload| payload.get("threshold_version"))
            .cloned(),
    });
    let before = json!({
        "run_id": measurement.baseline_run_id.or(measurement.baseline_benchmark_run_id).map(hex),
        "version_id": kata.baseline_version_id.map(hex),
        "cases": measurement.baseline_cases,
        "score": measurement.baseline_score,
    });
    let after = json!({
        "run_id": measurement.candidate_run_id.or(measurement.candidate_benchmark_run_id).map(hex),
        "version_ref": candidate_ref,
        "cases": measurement.candidate_cases,
        "score": measurement.candidate_score,
    });
    let threshold = measurement
        .result
        .get("threshold")
        .cloned()
        .or_else(|| kata.threshold.map(|value| json!(value)))
        .unwrap_or(Value::Null);
    let improvement_verdict = measurement
        .result
        .get("improvement_verdict")
        .and_then(Value::as_str);
    let directed_delta = measurement
        .result
        .get("directed_delta")
        .and_then(Value::as_f64)
        .unwrap_or(measurement.delta);
    let keep_or_revert_rule = match improvement_verdict {
        Some(recorded) => json!({
            "rule": "the improvement job's recorded keep/revert verdict governs adoption",
            "improvement_verdict": recorded,
            "threshold": threshold,
            "verdict": verdict,
        }),
        None => json!({
            "rule": "keep when the held-out directed delta is positive; revert when it regresses \
                     past the recorded threshold",
            "threshold": threshold,
            "verdict": verdict,
            "directed_delta": directed_delta,
        }),
    };
    json!({
        "kata_id": kata.id.to_string(),
        "signature": kata.signature.clone(),
        "target_surface": kata.target_surface.clone(),
        "target_ref": kata.target_ref.clone(),
        "instrument": instrument,
        "measurement_id": measurement.id.to_string(),
        "before": before,
        "after": after,
        "delta": measurement.delta,
        "verdict": verdict,
        "keep_or_revert_rule": keep_or_revert_rule,
        "earlier_attempts": measurement.result.get("earlier_attempts").cloned(),
        "approval_id": approval_id.to_string(),
        "adopted_by": adopted_by.to_string(),
        "note": note,
    })
}

/// Adopt a measured improvement — a person's gate (P3, §9.3, D31/D45).
///
/// ⛔ This action declares `evals:approve`, which `Scope::granted_to` gives to `Role::Admin`
/// literally and never to the machine role `KataExecutor`. The handler adds the rest of the
/// rule: the caller must be a `user` (a scope a machine holds cannot be a person's sign-off,
/// CONTRACT §20), and the adoption must be an **approved `kata.adopt` gate for exactly this
/// kata** whose approving decision is neither the kata's own actor nor a non-human principal
/// (`403 kata_self_approval`). The row records the deciding approver, never the caller: the
/// adoption is that person's decision.
#[crate::action(
    name = "kata.adopt",
    version = 1,
    kind = "internal",
    scopes = ["evals:approve"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant",
    approval_target = "target_kata_adopt"
)]
async fn kata_adopt(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: KataAdoptIn,
) -> Result<HandlerOutput<KataView>, ActionError> {
    if ctx.actor_kind != "user" {
        return Err(ActionError::new(
            403,
            "kata_adopt_requires_human",
            format!(
                "kata.adopt: adoption is a person's gate, not a {} principal's",
                ctx.actor_kind
            ),
        ));
    }
    // P3 (D-T5-4): the adoption is a RESOLVED approval, and the kata cannot resolve it. The
    // target is computed from the input alone, so the gate is checked before the row is read —
    // a call that names no approved gate has not reached the object it would mutate. The
    // canonical target (`kata/<id>`) is the same string `approvals.request` computes from this
    // action's `approval_target`, so an approval for one kata can never adopt another.
    let target =
        target_kata_adopt(&input).map_err(|detail| invalid("input", "invalid_value", &detail))?;
    let approval_id = crate::control::approvals::require_approval_tx(
        &mut *tx,
        &ctx,
        "kata.adopt",
        &target,
        ctx.approval_id,
    )
    .await?;
    let kata = store::kata::get_tx(&mut *tx, ctx.tenant, input.kata_id)
        .await
        .map_err(|error| kata_error(error, "kata.adopt"))?;
    if kata.status != "measured" {
        return Err(kata_error(
            KataStoreError::GetOutOfOrder {
                current: kata.status,
                required: "measured".to_owned(),
            },
            "kata.adopt",
        ));
    }
    let measurement = store::kata::measurement_tx(&mut *tx, ctx.tenant, kata.id)
        .await
        .map_err(|error| kata_error(error, "kata.adopt"))?
        .ok_or_else(|| {
            // C1-D4/C1-ADOPT: an adoption without a before/after pair is refused. The schema's
            // `kata_measurement_instrument_shape` CHECK forbids a stored measurement row without
            // both sides, so the absent measurement is the one state that carries no pair.
            ActionError::new(
                409,
                "before_after_missing",
                format!(
                    "kata.adopt: kata {} has no before/after pair; an adoption without its \
                     evidence is refused",
                    kata.id
                ),
            )
        })?;
    // C1-D1/C1-REFUSAL: a change without an instrument pin, or a measurement that names no
    // instrument, is refused at adoption. The check is the adoption gate's own guarantee, so a
    // legacy or hand-written row cannot be adopted unmeasured.
    if !kata_has_instrument(&kata) || !measurement_has_instrument(&measurement) {
        return Err(ActionError::new(
            409,
            "instrument_missing",
            format!(
                "kata.adopt: kata {} carries no instrument pin; a change without an instrument \
                 is refused",
                kata.id
            ),
        ));
    }
    let verdict = measurement
        .result
        .get("verdict")
        .and_then(Value::as_str)
        .unwrap_or("unknown");
    if verdict != Verdict::Improved.as_str() {
        return Err(ActionError::new(
            409,
            "kata_not_adoptable",
            format!(
                "kata.adopt: the measurement's verdict is {verdict}; only a measured improvement \
                 can be adopted — a flat, incomparable or reverted result adopts nothing"
            ),
        ));
    }
    // RQ-09, AP-04: the noise band recorded at open decides what counts as an improvement. A
    // benchmark kata has one judge, the improvement job's exact comparison (`benchmark_measure`),
    // which already accounts for noise; a band it records is information, not a second rule.
    if needs_noise_band(kata.instrument_kind.as_deref()) {
        let band = recorded_noise_band(kata.prediction_payload.as_ref()).map_err(|band| {
            ActionError::new(
                409,
                "noise_band_unusable",
                format!(
                    "kata.adopt: the noise band recorded when the kata opened ({band}) is not a \
                     finite number >= 0, so no movement can be judged by it; close this kata and \
                     open another with a usable band"
                ),
            )
        })?;
        let Some(band) = band else {
            return Err(ActionError::new(
                409,
                "noise_band_missing",
                format!(
                    "kata.adopt: kata {} was opened without a noise band, so nothing shows that \
                     the measured improvement is more than chance; close this kata and open \
                     another with a noise band",
                    kata.id
                ),
            ));
        };
        let directed_delta = measurement
            .result
            .get("directed_delta")
            .and_then(Value::as_f64);
        // A movement that cannot be read clears nothing.
        if !directed_delta.is_some_and(|delta| clears_noise_band(delta, band)) {
            return Err(ActionError::new(
                409,
                "kata_within_noise_band",
                format!(
                    "kata.adopt: the measured improvement ({}) does not exceed the noise band \
                     ({band}) recorded when the kata opened; nothing is adopted",
                    directed_delta.map_or_else(|| "unreadable".to_owned(), |d| format!("{d:+.4}"))
                ),
            ));
        }
    }
    // P3: the DECISION adopts, not the caller. A gate whose approving decision was made by the
    // kata's own actor, or by a non-human principal, is refused by name. `record_decision_tx`
    // already refuses a non-human approver unless a tenant policy names that kind; this check is
    // the kata's own guarantee regardless of tenant configuration (D-T5-4).
    let decisions =
        store::approval::list_decisions_for_approvals_tx(&mut *tx, ctx.tenant, &[approval_id])
            .await
            .map_err(|error| crate::control::approval_error(error, "kata.adopt"))?;
    let self_or_machine = decisions.iter().any(|decision| {
        decision.decision == "approve"
            && (Some(decision.approver_id) == kata.created_by
                || decision.decided_by_kind != "human")
    });
    if self_or_machine {
        return Err(ActionError::new(
            403,
            "kata_self_approval",
            "kata.adopt: an adoption is a different person's decision — this gate was approved \
             by the kata's own actor or by a non-human principal",
        ));
    }
    let adopted_by = store::approval::deciding_approver_tx(&mut *tx, ctx.tenant, approval_id)
        .await
        .map_err(|error| store_error(error, "kata.adopt"))?
        .ok_or_else(|| {
            ActionError::new(
                409,
                "kata_adoption_not_approved",
                "kata.adopt: the adoption gate has no approving decision",
            )
        })?;
    let note = input.note.as_deref().unwrap_or("").trim();
    let (row, _adoption) = store::kata::adopt_tx(&mut *tx, ctx.tenant, kata.id, note, adopted_by)
        .await
        .map_err(|error| kata_error(error, "kata.adopt"))?;
    // C1-D4/D5: the adoption is a person's decision, recorded as one `decision` row carrying
    // the before/after pair and the keep/revert rule — the one decision store (§10.1), never a
    // second one, and written in the same transaction as the adoption row.
    let candidate_ref = store::kata::candidate_ref_tx(&mut *tx, ctx.tenant, kata.id)
        .await
        .map_err(|error| kata_error(error, "kata.adopt"))?;
    let meta = adoption_decision_meta(
        &kata,
        &measurement,
        approval_id,
        adopted_by,
        note,
        verdict,
        candidate_ref.as_deref(),
    );
    let decision = store::ladder::record_decision_tx(
        &mut *tx,
        ctx.tenant,
        &store::ladder::NewDecision {
            kind: "kata.adoption".to_owned(),
            rung: conveyor_domain::ladder::Rung::Human,
            project_id: kata.project_id,
            card_id: None,
            question: format!("Adopt kata {} ({})?", kata.id, kata.title),
            answer: "adopt".to_owned(),
            option_set_id: None,
            option_set_version: None,
            option_set_hash: None,
            option_refinement_hashes: Vec::new(),
            probabilities: json!({}),
            confidence: None,
            input_hash: None,
            policy_id: None,
            policy_version: None,
            policy_refinement_id: None,
            refinement_version: None,
            laya_config_id: None,
            laya_config_version: None,
            laya_invocation_id: None,
            laya_request_hash: None,
            laya_response_hash: None,
            actor_kind: "user".to_owned(),
            actor_id: Some(adopted_by),
            approval_id: Some(approval_id),
            latency_ms: None,
            outcome: conveyor_domain::ladder::Outcome::Accepted,
            decided_at: Some(Utc::now()),
            meta,
            options: Vec::new(),
        },
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "kata.adopt: record the adoption decision");
        ActionError::internal()
    })?;
    store::outbox::append_occurrence(
        &mut *tx,
        ctx.tenant,
        &store::NewEvent {
            topic: format!("decision:{}", decision.id),
            event_type: "decision.changed".to_owned(),
            aggregate_type: "decision".to_owned(),
            aggregate_id: decision.id,
            payload: json!({
                "entity": "decision",
                "id": decision.id.to_string(),
                "op": "recorded",
            }),
            correlation_id: None,
            causation_id: None,
        },
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "kata.adopt: append the decision event");
        ActionError::internal()
    })?;
    let view = view_tx(&mut *tx, ctx.tenant, row).await?;
    emit(&mut *tx, &ctx, kata.id, "kata.adopted", &view.status).await?;
    Ok(HandlerOutput::created(view))
}

// ── The lane's union surface: candidates, propagation, close and list (SPEC §6.3) ────────

/// `kata.propagate` — one propagation target (the SPEC's propagation record; per-target gate).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct KataPropagateIn {
    /// The kata.
    pub kata_id: Uuid,
    /// The target tenant's `(kind, id, base_version)`.
    pub target_ref: Value,
}

/// One propagation row.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct KataPropagationView {
    /// Row id.
    pub id: String,
    /// The kata.
    pub kata_id: String,
    /// The target reference.
    pub target_ref: Value,
    /// The approval that authorises the target's own publish, when one is recorded.
    pub approval_id: Option<String>,
    /// `pending | approved | rejected | published`.
    pub status: String,
    /// The row version.
    pub version: i64,
}

#[crate::action(
    name = "kata.propagate",
    version = 1,
    kind = "internal",
    scopes = ["kata:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn kata_propagate(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: KataPropagateIn,
) -> Result<HandlerOutput<KataPropagationView>, ActionError> {
    let row = store::kata::propagate_tx(&mut *tx, ctx.tenant, input.kata_id, &input.target_ref)
        .await
        .map_err(|error| kata_error(error, ctx.action))?;
    emit(
        &mut *tx,
        &ctx,
        input.kata_id,
        "kata.propagated",
        &row.status,
    )
    .await?;
    Ok(HandlerOutput::created(KataPropagationView {
        id: row.id.to_string(),
        kata_id: row.kata_id.to_string(),
        target_ref: row.target_ref,
        approval_id: row.approval_id.map(|id| id.to_string()),
        status: row.status,
        version: row.version,
    })
    .with_etag(etag_of(row.version)))
}

/// `kata.close` — close a non-closed kata; a `reverted` outcome names the restored version.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct KataCloseIn {
    /// The kata.
    pub kata_id: Uuid,
    /// `kept | reverted | inconclusive`.
    pub outcome: String,
    /// Why it closed.
    pub reason: String,
    /// The version a `reverted` close restored.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub restored_ref: Option<Value>,
}

#[crate::action(
    name = "kata.close",
    version = 1,
    kind = "internal",
    scopes = ["kata:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn kata_close(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: KataCloseIn,
) -> Result<HandlerOutput<KataView>, ActionError> {
    let row = store::kata::close_tx(
        &mut *tx,
        ctx.tenant,
        input.kata_id,
        &input.outcome,
        &input.reason,
        input.restored_ref.as_ref(),
    )
    .await
    .map_err(|error| kata_error(error, ctx.action))?;
    let view = view_tx(&mut *tx, ctx.tenant, row).await?;
    emit(&mut *tx, &ctx, input.kata_id, "kata.closed", &view.status).await?;
    let version = view.version;
    Ok(HandlerOutput::ok(view).with_etag(etag_of(version)))
}

/// `kata.list` — the tenant's katas, newest first, optionally filtered by exact status.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct KataListIn {
    /// Only this exact status when present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

#[crate::action(
    name = "kata.list",
    version = 1,
    kind = "internal",
    scopes = ["kata:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn kata_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: KataListIn,
) -> Result<HandlerOutput<Vec<KataView>>, ActionError> {
    let rows = store::kata::list_tx(&mut *tx, ctx.tenant, input.status.as_deref())
        .await
        .map_err(|error| kata_error(error, ctx.action))?;
    let mut views = Vec::with_capacity(rows.len());
    for row in rows {
        views.push(view_tx(&mut *tx, ctx.tenant, row).await?);
    }
    Ok(HandlerOutput::ok(views))
}

/// The coach's escalation open (the lane's path; the union's mapping, D-U2).
///
/// The interrupted card's active binding and release are the kata's spine pin; the pin must
/// name the instrument, the locked split and a prediction carrying the threshold, or the kata
/// is not opened (§6.3 line 573; T5 acceptance 4). The candidate row it writes is what the
/// coach's `kata_candidate_id` names.
#[derive(Clone, Debug)]
pub(crate) struct CoachKataOpenIn {
    pub project_id: Uuid,
    pub card_id: Uuid,
    pub signature: String,
    pub instrument_kind: String,
    pub instrument_id: Option<Uuid>,
    pub instrument_version: String,
    pub split: String,
    pub split_sha256: String,
    pub prediction: Value,
    pub base_ref: Value,
}

pub(crate) async fn coach_open(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CoachKataOpenIn,
) -> Result<(Uuid, Uuid), ActionError> {
    let action = "kata.open";
    let binding_id: Option<Uuid> =
        sqlx::query_scalar("SELECT job_binding_id FROM card WHERE tenant_id = $1 AND id = $2")
            .bind(ctx.tenant.as_uuid())
            .bind(input.card_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|error| {
                tracing::error!(%error, action, "read the interrupted card's binding");
                ActionError::internal()
            })?
            .flatten();
    let Some(binding_id) = binding_id else {
        return Err(invalid(
            "job_binding_id",
            "kata_unmeasurable",
            "a coach kata opens only on the interrupted card's active binding",
        ));
    };
    let binding = store::organisation::job_binding_get_tx(&mut *tx, ctx.tenant, binding_id)
        .await
        .map_err(|error| match error {
            store::organisation::OrganisationStoreError::Database(error) => {
                store_error(error, action)
            }
            store::organisation::OrganisationStoreError::NotFound(_) => {
                ActionError::resource_not_found("such job binding")
            }
            _ => ActionError::internal(),
        })?;
    if binding.status != "active" {
        return Err(ActionError::new(
            409,
            "job_binding_stale",
            format!(
                "{action}: job binding {} is {}; a kata opens only on an active binding",
                binding.id, binding.status
            ),
        ));
    }
    check_predicted_band(Some(&input.prediction))?;
    let Some(threshold) = input.prediction.get("threshold").and_then(Value::as_f64) else {
        return Err(invalid(
            "prediction",
            "kata_unmeasurable",
            "a kata needs an instrument and a success threshold; the pin's prediction must carry              `threshold`",
        ));
    };
    let instrument_version_id = if input.instrument_kind == "eval" {
        input.instrument_id
    } else {
        None
    };
    let target_ref = input
        .base_ref
        .get("ref")
        .or_else(|| input.base_ref.get("id"))
        .and_then(Value::as_str)
        .map(str::to_owned)
        .unwrap_or_else(|| input.signature.clone());
    let row = store::kata::open_tx(
        &mut *tx,
        ctx.tenant,
        NewKata {
            job_binding_id: binding.id,
            release_hash: binding.release_hash.clone(),
            signature: input.signature.clone(),
            title: input.signature.clone(),
            target_surface: "procedure".to_owned(),
            target_ref,
            threshold: Some(threshold),
            threshold_text: None,
            instrument_version_id,
            baseline_version_id: None,
            created_by: Some(ctx.actor_id),
            project_id: Some(input.project_id),
            instrument_kind: Some(input.instrument_kind.clone()),
            instrument_id: input.instrument_id,
            instrument_version: Some(input.instrument_version.clone()),
            split: Some(input.split.clone()),
            split_sha256: Some(input.split_sha256.clone()),
            prediction_payload: Some(input.prediction.clone()),
            base_ref: Some(input.base_ref.clone()),
            // The coach's kata still opens in the coached tenant and pins no target; P4
            // re-homes this path into the kata tenant (conveyor#975).
            target_tenant_id: None,
        },
    )
    .await
    .map_err(|error| kata_error(error, action))?;
    let candidate = store::kata::insert_candidate_tx(
        &mut *tx,
        ctx.tenant,
        row.id,
        &input.signature,
        "Coach escalation",
        &input.base_ref,
        &input.prediction,
    )
    .await
    .map_err(|error| kata_error(error, action))?;
    Ok((row.id, candidate.id))
}
