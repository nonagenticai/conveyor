//! The kata store — the record, its six Gets and the held-out measurement (SPEC_V2 §6.3,
//! §9.3–§9.4; T5 P1, issue #77).
//!
//! Three guarantees live in this module, and none of them is the action layer's to re-check:
//!
//! 1. **The pre-registration is atomic.** [`record_get_tx`] sets the prediction and the
//!    instrument version in the same UPDATE, and the table's CHECK refuses one without the
//!    other. A measurement reads them from the row, never from the caller.
//! 2. **Only the held-out split is read.** [`held_out_scores_tx`] joins `eval_case` and filters
//!    `k.split = 'test'`; there is no filter argument that can widen it.
//! 3. **The measurement names its instrument.** The kata pins an `eval_version` at hypothesis
//!    time and each run must be on that version, so a measurement cannot silently grade a
//!    different instrument.
//!
//! Every function takes the caller's already-scoped transaction (`_tx` shape, CONTRACT §7).

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use conveyor_domain::kata::{CaseScore, Get, HELD_OUT_SPLIT};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

/// The kata columns every read returns, in one spelling.
const KATA_COLUMNS: &str = "id, tenant_id, job_binding_id, release_hash, signature, title, \
                            target_surface, target_ref, status, instrument_version_id, prediction, \
                            threshold, baseline_version_id, created_by, version, created_at, \
                            updated_at, project_id, instrument_kind, instrument_id, \
                            instrument_version, split, split_sha256, prediction_payload, base_ref, \
                            target_tenant_id, threshold_text, problem";

/// The statuses that still own a signature (the partial unique index's predicate).
const LIVE_STATUSES: &str =
    "'open', 'observed', 'analysed', 'hypothesised', 'proposed', 'measured'";

/// One `kata` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct KataRow {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub job_binding_id: Uuid,
    /// The binding's pinned release hash, copied at open (§4.4, D38).
    pub release_hash: String,
    pub signature: String,
    pub title: String,
    pub target_surface: String,
    pub target_ref: String,
    pub status: String,
    /// The pre-registered instrument, set by the hypothesis Get.
    pub instrument_version_id: Option<Uuid>,
    /// The pre-registered prediction, set by the hypothesis Get.
    pub prediction: Option<String>,
    pub threshold: Option<f64>,
    /// The textual success threshold; present exactly when `instrument_kind = contract` (0115).
    pub threshold_text: Option<String>,
    /// The procedure version published when the kata opened — what P2's revert restores.
    pub baseline_version_id: Option<Uuid>,
    pub created_by: Option<Uuid>,
    pub version: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    // ── the union's fields (0094): the lane's pre-registration and project link.
    pub project_id: Option<Uuid>,
    pub instrument_kind: Option<String>,
    pub instrument_id: Option<Uuid>,
    pub instrument_version: Option<String>,
    pub split: Option<String>,
    pub split_sha256: Option<String>,
    pub prediction_payload: Option<Value>,
    pub base_ref: Option<Value>,
    /// The causal-analysis record written by `kata.analyse` (0094's `kata.problem` column).
    pub problem: Option<Value>,
    /// The tenant the kata coaches — a pinned reference the kata never writes in (D-T5-6).
    pub target_tenant_id: Option<Uuid>,
}

/// One immutable `kata_get` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct KataGetRow {
    pub id: Uuid,
    pub kata_id: Uuid,
    pub get_key: String,
    pub content: Value,
    pub recorded_by: Option<Uuid>,
    pub created_at: DateTime<Utc>,
}

/// One `kata_measurement` row — always a held-out number (`split = 'test'` by CHECK).
///
/// The eval columns are `Option` because the union's second instrument shape is a benchmark
/// suite: its identity is `instrument_kind = 'benchmark'` plus `instrument_id`/`split_sha256`,
/// and its runs are `*_benchmark_run_id` (`F-T5-1`).
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct KataMeasurementRow {
    pub id: Uuid,
    pub kata_id: Uuid,
    pub instrument_version_id: Option<Uuid>,
    pub split: String,
    pub metric_key: Option<String>,
    pub candidate_run_id: Option<Uuid>,
    pub baseline_run_id: Option<Uuid>,
    pub candidate_cases: i32,
    pub baseline_cases: i32,
    pub candidate_score: f64,
    pub baseline_score: f64,
    pub delta: f64,
    pub result: Value,
    pub created_at: DateTime<Utc>,
    /// `eval` or `benchmark`; NULL on main's eval-only rows.
    pub instrument_kind: Option<String>,
    /// The pinned instrument id (a benchmark suite id).
    pub instrument_id: Option<Uuid>,
    /// The pinned instrument version (a benchmark suite's dataset revision).
    pub instrument_version: Option<String>,
    /// The split's locking sha (a benchmark suite's `seed_sha256`).
    pub split_sha256: Option<String>,
    /// The lane's metric document.
    pub metric: Option<Value>,
    /// The lane's noise band.
    pub noise_band: Option<Value>,
    /// The candidate's benchmark run.
    pub candidate_benchmark_run_id: Option<Uuid>,
    /// The baseline's benchmark run.
    pub baseline_benchmark_run_id: Option<Uuid>,
}

/// The measurement columns both readers and the writer select, in one place.
const MEASUREMENT_COLUMNS: &str = "id, kata_id, instrument_version_id, split, metric_key, \
     candidate_run_id, baseline_run_id, candidate_cases, baseline_cases, candidate_score, \
     baseline_score, delta, result, created_at, instrument_kind, instrument_id, \
     instrument_version, split_sha256, metric, noise_band, candidate_benchmark_run_id, \
     baseline_benchmark_run_id";

/// The fields `kata.open` writes.
pub struct NewKata {
    pub job_binding_id: Uuid,
    pub release_hash: String,
    pub signature: String,
    pub title: String,
    pub target_surface: String,
    pub target_ref: String,
    pub threshold: Option<f64>,
    /// The textual success threshold for a contract instrument (0115); `None` otherwise.
    pub threshold_text: Option<String>,
    /// P4: the named instrument; every measurable kata opens with one.
    pub instrument_version_id: Option<Uuid>,
    /// P2: the procedure version that is live when the kata opens.
    pub baseline_version_id: Option<Uuid>,
    pub created_by: Option<Uuid>,
    // ── The lane's union fields (0070): the coach's pre-registration and project link.
    /// The kata's project (the lane's design; the kata is a project type).
    pub project_id: Option<Uuid>,
    /// `eval` or `benchmark` (the lane's instrument kind; main's FK is eval-only).
    pub instrument_kind: Option<String>,
    /// The pinned instrument id (the lane's field; main's is instrument_version_id).
    pub instrument_id: Option<Uuid>,
    /// The pinned instrument version (the lane's field).
    pub instrument_version: Option<String>,
    /// The pinned held-out split.
    pub split: Option<String>,
    /// The split's locking sha.
    pub split_sha256: Option<String>,
    /// The lane's pre-registered prediction payload (main's text `prediction` stays free).
    pub prediction_payload: Option<Value>,
    /// The target version the kata is measured against (the lane's field).
    pub base_ref: Option<Value>,
    /// The tenant the kata coaches — a pinned reference (D-T5-6). NULL on a kata opened before
    /// conveyor#975 and on the coach's pre-P4 path, which still opens in the coached tenant.
    pub target_tenant_id: Option<Uuid>,
}

/// One kata's append-only revert (P2).
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct KataRevertRow {
    pub id: Uuid,
    pub kata_id: Uuid,
    pub reason: String,
    pub baseline_version_id: Option<Uuid>,
    pub candidate_version_id: Option<Uuid>,
    /// Whether the target surface was actually put back at its pre-kata version.
    pub restored: bool,
    pub evidence: Value,
    pub reverted_by: Option<Uuid>,
    pub created_at: DateTime<Utc>,
}

/// One kata's adoption decision (P3).
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct KataAdoptionRow {
    pub id: Uuid,
    pub kata_id: Uuid,
    pub note: String,
    pub adopted_by: Uuid,
    pub created_at: DateTime<Utc>,
}

/// The fields a revert writes.
pub struct NewRevert {
    pub reason: String,
    pub baseline_version_id: Option<Uuid>,
    pub candidate_version_id: Option<Uuid>,
    pub restored: bool,
    pub evidence: Value,
    pub reverted_by: Option<Uuid>,
}

/// One instrument read at hypothesis or measurement time.
#[derive(Clone, Debug)]
pub struct Instrument {
    pub version_id: Uuid,
    pub eval_id: Uuid,
    pub metric_key: String,
    /// `higher | lower`.
    pub better: String,
    /// `programmatic | pairwise | rubric | human | none`.
    pub grader_kind: String,
    /// The locked held-out split digest, copied onto the kata at open as the baseline's split.
    pub split_sha256: String,
}

/// The run fields a measurement checks.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct RunPin {
    pub version_id: Uuid,
    /// The label the run was started under.
    pub variant: String,
    pub status: String,
    /// The climb round the run belongs to; `0` outside a climb.
    pub round: i32,
    /// Whether the run re-graded the stored answers of another run.
    pub regraded: bool,
    /// The instrument as it stood when the run was created; `None` on a run without the record.
    pub instrument_digest: Option<String>,
}

/// What a hypothesis on an eval version pins, kept in the hypothesis Get's content: that row is
/// written once, so neither side nor the metric can be chosen after the scores are known.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Experiment {
    pub baseline_run_id: Uuid,
    /// The label the candidate run is started under. No run had it at the hypothesis.
    pub candidate_variant: String,
    pub metric_key: String,
}

/// What the kata store can refuse.
#[derive(Debug)]
pub enum KataStoreError {
    /// The database refused the statement.
    Database(sqlx::Error),
    /// No such kata in this tenant.
    NotFound(Uuid),
    /// A Get was recorded twice.
    GetAlreadyRecorded(String),
    /// A Get arrived out of order.
    GetOutOfOrder { current: String, required: String },
    /// A post-adoption Get arrived before the Get it follows (the status is shared, so the
    /// order between Standardisation, Sustainability and Stretch is the recorded rows).
    MissingPrevious(&'static str),
    /// An open kata already owns this signature (P4.2's rule).
    SignatureOpen(Uuid),
    /// The hypothesis's instrument version does not exist in this tenant.
    InstrumentMissing(Uuid),
    /// The instrument's split has not been drawn and locked; it is not held out yet.
    InstrumentNotLocked(Uuid),
    /// The instrument has no quality metric (or not the one the caller named).
    MetricMissing {
        version_id: Uuid,
        key: Option<String>,
    },
    /// The hypothesis content is not a prediction plus an instrument version.
    HypothesisMalformed(&'static str),
    /// The measurement's run does not exist in this tenant.
    RunMissing(Uuid),
    /// The run is not finished, so it has no number to read.
    RunNotComplete { run_id: Uuid, status: String },
    /// The run graded a different instrument version than the kata pre-registered.
    InstrumentMismatch {
        run_id: Uuid,
        expected: Uuid,
        actual: Uuid,
    },
    /// The held-out side contributed no graded case: no data, no improvement.
    NoHeldOutCases(Uuid),
    /// The prediction records a noise band no movement can be judged by.
    NoiseBandUnusable,
    /// P2's revert cannot name the procedure versions to restore.
    RevertTarget(String),
    /// The kata is not in a state this act can move (a closed or unknown status).
    NotOpen { status: String },
    /// A candidate needs a pre-registered prediction.
    PredictionMissing,
    /// A `reverted` close must name the version it restored.
    RevertMissing,
    /// The kata's pre-registered instrument is not the benchmark shape this measurement needs.
    BenchmarkMismatch(String),
    /// A named benchmark run cannot measure this kata's suite.
    BenchmarkRunRefused { run_id: Uuid, detail: String },
}

/// Whether a movement can be judged by this noise band.
pub fn usable_noise_band(band: f64) -> bool {
    band.is_finite() && band >= 0.0
}

/// Whether a kata on this kind of instrument is judged by a noise band. A benchmark kata has its
/// own exact comparison, and a contract kata has no score that could vary.
pub fn needs_noise_band(instrument_kind: Option<&str>) -> bool {
    !matches!(instrument_kind, Some("benchmark" | "contract"))
}

/// The band a prediction payload records, `None` when it is absent or null. `Err` carries a
/// recorded value no movement can be judged by.
pub fn recorded_noise_band(payload: Option<&Value>) -> Result<Option<f64>, &Value> {
    match payload.and_then(|payload| payload.get("noise_band")) {
        None | Some(Value::Null) => Ok(None),
        Some(band) => band
            .as_f64()
            .filter(|number| usable_noise_band(*number))
            .map(Some)
            .ok_or(band),
    }
}

impl From<sqlx::Error> for KataStoreError {
    fn from(error: sqlx::Error) -> Self {
        Self::Database(error)
    }
}

fn unique_violation(error: &sqlx::Error) -> bool {
    error
        .as_database_error()
        .is_some_and(|database| database.is_unique_violation())
}

/// Open one kata on an active binding's pin.
pub async fn open_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: NewKata,
) -> Result<KataRow, KataStoreError> {
    let sql = format!(
        "INSERT INTO kata
             (tenant_id, job_binding_id, release_hash, signature, title, target_surface,
              target_ref, threshold, instrument_version_id, baseline_version_id, created_by,
              project_id, instrument_kind, instrument_id, instrument_version, split,
              split_sha256, prediction_payload, base_ref, target_tenant_id, threshold_text)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16,
                 $17, $18, $19, $20, $21)
         RETURNING {KATA_COLUMNS}"
    );
    // The unique index is P4.2's guarantee. A failed INSERT aborts the caller's transaction,
    // so the owner lookup that names the existing kata has to run after a rollback to a
    // savepoint — otherwise Postgres refuses every statement until the transaction ends and
    // the refusal degrades to a 500.
    sqlx::query("SAVEPOINT kata_open_insert")
        .execute(&mut *conn)
        .await?;
    let result = sqlx::query_as::<_, KataRow>(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.job_binding_id)
        .bind(&new.release_hash)
        .bind(&new.signature)
        .bind(&new.title)
        .bind(&new.target_surface)
        .bind(&new.target_ref)
        .bind(new.threshold)
        .bind(new.instrument_version_id)
        .bind(new.baseline_version_id)
        .bind(new.created_by)
        .bind(new.project_id)
        .bind(&new.instrument_kind)
        .bind(new.instrument_id)
        .bind(&new.instrument_version)
        .bind(&new.split)
        .bind(&new.split_sha256)
        .bind(&new.prediction_payload)
        .bind(&new.base_ref)
        .bind(new.target_tenant_id)
        .bind(&new.threshold_text)
        .fetch_one(&mut *conn)
        .await;
    match result {
        Ok(row) => {
            sqlx::query("RELEASE SAVEPOINT kata_open_insert")
                .execute(&mut *conn)
                .await?;
            Ok(row)
        }
        Err(error) if unique_violation(&error) => {
            sqlx::query("ROLLBACK TO SAVEPOINT kata_open_insert")
                .execute(&mut *conn)
                .await?;
            let existing: Option<Uuid> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
                "SELECT id FROM kata WHERE tenant_id = $1 AND signature = $2 \
                 AND status IN ({LIVE_STATUSES})"
            )))
            .bind(tenant.as_uuid())
            .bind(&new.signature)
            .fetch_optional(&mut *conn)
            .await?;
            sqlx::query("RELEASE SAVEPOINT kata_open_insert")
                .execute(&mut *conn)
                .await?;
            match existing {
                Some(id) => Err(KataStoreError::SignatureOpen(id)),
                None => Err(KataStoreError::Database(error)),
            }
        }
        Err(error) => Err(KataStoreError::Database(error)),
    }
}

/// One kata by id.
pub async fn get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<KataRow, KataStoreError> {
    let sql = format!("SELECT {KATA_COLUMNS} FROM kata WHERE tenant_id = $1 AND id = $2");
    sqlx::query_as::<_, KataRow>(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(KataStoreError::NotFound(id))
}

/// Every Get the kata has recorded, in the procedure's order.
pub async fn gets_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    kata_id: Uuid,
) -> Result<Vec<KataGetRow>, KataStoreError> {
    let rows = sqlx::query_as::<_, KataGetRow>(
        "SELECT id, kata_id, get_key, content, recorded_by, created_at
           FROM kata_get
          WHERE tenant_id = $1 AND kata_id = $2
          ORDER BY CASE get_key
                     WHEN 'observe' THEN 0 WHEN 'analyse' THEN 1 WHEN 'hypothesis' THEN 2
                     WHEN 'solution' THEN 3 WHEN 'standardisation' THEN 4
                     WHEN 'sustainability' THEN 5 ELSE 6 END, created_at, id",
    )
    .bind(tenant.as_uuid())
    .bind(kata_id)
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows)
}

/// The kata's measurement, when it has one.
pub async fn measurement_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    kata_id: Uuid,
) -> Result<Option<KataMeasurementRow>, KataStoreError> {
    let sql = format!(
        "SELECT {MEASUREMENT_COLUMNS} FROM kata_measurement
          WHERE tenant_id = $1 AND kata_id = $2"
    );
    let row = sqlx::query_as::<_, KataMeasurementRow>(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(kata_id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}

/// Record one Get and advance the kata to the status the Get completes.
///
/// The kata row is locked `FOR UPDATE`, so two racing Gets cannot both pass the status check.
/// The hypothesis content is read here — `prediction` and `instrument_version_id` — and written
/// to the readable columns in the same UPDATE as the evidence row.
pub async fn record_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    kata_id: Uuid,
    get: Get,
    content: Value,
    recorded_by: Option<Uuid>,
) -> Result<KataRow, KataStoreError> {
    let current: Option<(String, Option<String>, Option<Uuid>)> = sqlx::query_as(
        "SELECT status, instrument_kind, instrument_id FROM kata
          WHERE tenant_id = $1 AND id = $2 FOR UPDATE",
    )
    .bind(tenant.as_uuid())
    .bind(kata_id)
    .fetch_optional(&mut *conn)
    .await?;
    let (current, instrument_kind, instrument_id) = match current {
        Some(row) => row,
        None => return Err(KataStoreError::NotFound(kata_id)),
    };
    let required = get.requires_status().unwrap_or("open");
    if current != required {
        return Err(KataStoreError::GetOutOfOrder {
            current,
            required: required.to_owned(),
        });
    }

    // The three post-adoption Gets share one status, so the stored rows are what order them:
    // the standard is updated before its monitoring is set, and monitoring exists before the
    // change is propagated.
    let previous = match get {
        Get::Sustainability => Some((Get::Standardisation, "standardisation")),
        Get::Stretch => Some((Get::Sustainability, "sustainability")),
        _ => None,
    };
    if let Some((previous, name)) = previous {
        let recorded: bool = sqlx::query_scalar(
            "SELECT EXISTS (
                SELECT 1 FROM kata_get
                 WHERE tenant_id = $1 AND kata_id = $2 AND get_key = $3
            )",
        )
        .bind(tenant.as_uuid())
        .bind(kata_id)
        .bind(previous.key())
        .fetch_one(&mut *conn)
        .await?;
        if !recorded {
            return Err(KataStoreError::MissingPrevious(name));
        }
    }

    let (prediction, instrument_version_id) = if get == Get::Hypothesis {
        let Some(prediction) = content.get("prediction").and_then(Value::as_str) else {
            return Err(KataStoreError::HypothesisMalformed("prediction"));
        };
        if prediction.trim().is_empty() {
            return Err(KataStoreError::HypothesisMalformed("prediction"));
        }
        // An eval kata names the version it pre-registers. A benchmark kata pinned its suite at
        // open (`instrument_kind = 'benchmark'`, `instrument_id` set): the hypothesis confirms
        // that instrument, so the content names no eval version.
        match content
            .get("instrument_version_id")
            .and_then(Value::as_str)
            .and_then(|raw| Uuid::parse_str(raw).ok())
        {
            Some(instrument) => (Some(prediction.to_owned()), Some(instrument)),
            None if instrument_kind.as_deref() == Some("benchmark") && instrument_id.is_some() => {
                // Main's `prediction` column CHECKs that a prediction names an eval version
                // (0067); a benchmark kata's prediction is its pre-registered payload on the
                // kata row and the Get's content, never that column.
                (None, None)
            }
            None => return Err(KataStoreError::HypothesisMalformed("instrument_version_id")),
        }
    } else {
        (None, None)
    };

    let inserted = sqlx::query(
        "INSERT INTO kata_get (tenant_id, kata_id, get_key, content, recorded_by)
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(tenant.as_uuid())
    .bind(kata_id)
    .bind(get.key())
    .bind(&content)
    .bind(recorded_by)
    .execute(&mut *conn)
    .await;
    if let Err(error) = inserted {
        if unique_violation(&error) {
            return Err(KataStoreError::GetAlreadyRecorded(get.key().to_owned()));
        }
        return Err(KataStoreError::Database(error));
    }

    let completed = get.completes_status();
    let sql = format!(
        "UPDATE kata
            SET status = $3,
                prediction = coalesce($4, prediction),
                instrument_version_id = coalesce($5, instrument_version_id),
                problem = CASE WHEN $6::boolean THEN $7::jsonb ELSE problem END,
                version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2
          RETURNING {KATA_COLUMNS}"
    );
    let row = sqlx::query_as::<_, KataRow>(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(kata_id)
        .bind(completed)
        .bind(prediction)
        .bind(instrument_version_id)
        .bind(get == Get::Analyse)
        .bind(&content)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row)
}

/// The instrument a kata pre-registers. `metric_key = None` resolves the version's first
/// quality metric by ordinal — the same metric a report headlines.
pub async fn instrument_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    version_id: Uuid,
    metric_key: Option<&str>,
) -> Result<Instrument, KataStoreError> {
    let version: Option<(Uuid, Option<String>)> = sqlx::query_as(
        "SELECT eval_id, split_sha256
           FROM eval_version WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(version_id)
    .fetch_optional(&mut *conn)
    .await?;
    let (eval_id, split_sha256) = version.ok_or(KataStoreError::InstrumentMissing(version_id))?;
    let Some(split_sha256) = split_sha256 else {
        return Err(KataStoreError::InstrumentNotLocked(version_id));
    };
    let metric: Option<(String, String, String)> = sqlx::query_as(
        "SELECT key, better, grader_kind
           FROM eval_metric
          WHERE tenant_id = $1 AND version_id = $2 AND role = 'quality'
            AND ($3::text IS NULL OR key = $3)
          ORDER BY ordinal, key
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(version_id)
    .bind(metric_key)
    .fetch_optional(&mut *conn)
    .await?;
    let (metric_key, better, grader_kind) =
        metric.ok_or_else(|| KataStoreError::MetricMissing {
            version_id,
            key: metric_key.map(str::to_owned),
        })?;
    Ok(Instrument {
        version_id,
        eval_id,
        metric_key,
        better,
        grader_kind,
        split_sha256,
    })
}

/// One run's instrument version and state.
pub async fn run_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<RunPin, KataStoreError> {
    sqlx::query_as(
        "SELECT version_id, variant, status, round,
                summary ->> 'regraded_from' IS NOT NULL AS regraded, instrument_digest
           FROM eval_run WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or(KataStoreError::RunMissing(run_id))
}

/// A run's graded results on the held-out split only, one pair per repetition.
///
/// ⛔ The `k.split = 'test'` predicate is the wall (P1.2). It is not a parameter, and the grades
/// of a `train` case cannot enter this vector by any caller's choice.
pub async fn held_out_scores_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
    metric_key: &str,
) -> Result<Vec<CaseScore>, KataStoreError> {
    let rows: Vec<(Uuid, f64)> = sqlx::query_as(
        "SELECT c.case_id, (c.grade ->> $3)::double precision
           FROM eval_case_result c
           JOIN eval_case k ON k.tenant_id = c.tenant_id AND k.id = c.case_id
          WHERE c.tenant_id = $1
            AND c.eval_run_id = $2
            AND c.status = 'ok'
            AND k.split = $4
            AND jsonb_typeof(c.grade -> $3) = 'number'
          ORDER BY c.case_id, c.rep",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .bind(metric_key)
    .bind(HELD_OUT_SPLIT)
    .fetch_all(&mut *conn)
    .await?;
    if rows.is_empty() {
        return Err(KataStoreError::NoHeldOutCases(run_id));
    }
    Ok(rows
        .into_iter()
        .map(|(case_id, score)| CaseScore { case_id, score })
        .collect())
}

/// What a run still lacks on the held-out split, counted in planned results: one per held-out
/// case and repetition.
#[derive(Clone, Copy, Debug, PartialEq, Eq, sqlx::FromRow)]
pub struct HeldOutGap {
    /// Planned results without a score of the metric.
    pub missing: i64,
    /// Those of `missing` that have the score and only wait for a person's label.
    pub awaiting_label: i64,
    /// The held-out cases of the version.
    pub cases: i64,
    /// The repetitions planned for each case.
    pub repetitions: i64,
}

/// The planned held-out results of a run that have no score.
///
/// A complete run can leave one out: it was started on part of the cases, or an answer was
/// truncated or still waits for a person's label. Starting a label again with fewer repetitions
/// lowers `eval_run.reps`, so a repetition any case has a result for counts as planned too.
pub async fn held_out_gap_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    version_id: Uuid,
    run_id: Uuid,
    metric_key: &str,
) -> Result<HeldOutGap, KataStoreError> {
    Ok(sqlx::query_as(
        "WITH plan AS (
             SELECT GREATEST(r.reps, (SELECT max(d.rep) + 1 FROM eval_case_result d
                                       WHERE d.tenant_id = r.tenant_id
                                         AND d.eval_run_id = r.id)) AS reps
               FROM eval_run r
              WHERE r.tenant_id = $1 AND r.id = $3)
         SELECT count(*) FILTER (WHERE c.status IS DISTINCT FROM 'ok'
                                    OR jsonb_typeof(c.grade -> $4) IS DISTINCT FROM 'number')
                    AS missing,
                count(*) FILTER (WHERE c.status = 'pending_label'
                                   AND jsonb_typeof(c.grade -> $4) = 'number')
                    AS awaiting_label,
                count(DISTINCT k.id) AS cases,
                COALESCE(max(plan.reps), 0)::bigint AS repetitions
           FROM plan
          CROSS JOIN eval_case k
          CROSS JOIN LATERAL generate_series(0, plan.reps - 1) AS slot(rep)
           LEFT JOIN eval_case_result c
                  ON c.tenant_id = k.tenant_id AND c.case_id = k.id
                 AND c.eval_run_id = $3 AND c.rep = slot.rep
          WHERE k.tenant_id = $1 AND k.version_id = $2 AND k.split = $5",
    )
    .bind(tenant.as_uuid())
    .bind(version_id)
    .bind(run_id)
    .bind(metric_key)
    .bind(HELD_OUT_SPLIT)
    .fetch_one(&mut *conn)
    .await?)
}

/// The held-out results of a run by the instrument that produced them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, sqlx::FromRow)]
pub struct HeldOutInstruments {
    /// The held-out results the run has.
    pub results: i64,
    /// Those produced with other content than the version has now.
    pub other: i64,
    /// Those that do not say what they were produced with.
    pub unrecorded: i64,
}

/// Compare the instrument of each held-out result of a run with `digest`.
pub async fn held_out_instruments_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
    digest: &str,
) -> Result<HeldOutInstruments, KataStoreError> {
    Ok(sqlx::query_as(
        "SELECT count(*) AS results,
                count(*) FILTER (WHERE c.instrument_digest <> $3) AS other,
                count(*) FILTER (WHERE c.instrument_digest IS NULL) AS unrecorded
           FROM eval_case_result c
           JOIN eval_case k ON k.tenant_id = c.tenant_id AND k.id = c.case_id
          WHERE c.tenant_id = $1 AND c.eval_run_id = $2 AND k.split = $4",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .bind(digest)
    .bind(HELD_OUT_SPLIT)
    .fetch_one(&mut *conn)
    .await?)
}

/// The fields the measurement row takes from the action's arithmetic.
pub struct NewMeasurement {
    pub kata_id: Uuid,
    pub instrument_version_id: Uuid,
    pub metric_key: String,
    pub candidate_run_id: Uuid,
    pub baseline_run_id: Uuid,
    pub candidate_cases: i32,
    pub baseline_cases: i32,
    pub candidate_score: f64,
    pub baseline_score: f64,
    pub delta: f64,
    pub result: Value,
}

/// Write the measurement and move the kata to `measured`, atomically.
///
/// The kata must be `proposed`; the status is re-read under the row lock so a racing second
/// measurement cannot write a second number.
pub async fn insert_measurement_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: NewMeasurement,
) -> Result<(KataRow, KataMeasurementRow), KataStoreError> {
    let current: Option<(String,)> =
        sqlx::query_as("SELECT status FROM kata WHERE tenant_id = $1 AND id = $2 FOR UPDATE")
            .bind(tenant.as_uuid())
            .bind(new.kata_id)
            .fetch_optional(&mut *conn)
            .await?;
    let current = match current {
        Some((status,)) => status,
        None => return Err(KataStoreError::NotFound(new.kata_id)),
    };
    if current != "proposed" {
        return Err(KataStoreError::GetOutOfOrder {
            current,
            required: "proposed".to_owned(),
        });
    }

    let sql = format!(
        "INSERT INTO kata_measurement
             (tenant_id, kata_id, instrument_version_id, metric_key, candidate_run_id,
              baseline_run_id, candidate_cases, baseline_cases, candidate_score,
              baseline_score, delta, result)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
         RETURNING {MEASUREMENT_COLUMNS}"
    );
    let measurement = sqlx::query_as::<_, KataMeasurementRow>(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.kata_id)
        .bind(new.instrument_version_id)
        .bind(&new.metric_key)
        .bind(new.candidate_run_id)
        .bind(new.baseline_run_id)
        .bind(new.candidate_cases)
        .bind(new.baseline_cases)
        .bind(new.candidate_score)
        .bind(new.baseline_score)
        .bind(new.delta)
        .bind(&new.result)
        .fetch_one(&mut *conn)
        .await?;

    let sql = format!(
        "UPDATE kata
            SET status = 'measured', version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2
          RETURNING {KATA_COLUMNS}"
    );
    let kata = sqlx::query_as::<_, KataRow>(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.kata_id)
        .fetch_one(&mut *conn)
        .await?;
    Ok((kata, measurement))
}

/// One benchmark run's identity and grader counts, as a kata measurement reads them.
pub struct BenchmarkRunScore {
    pub suite_id: Uuid,
    pub status: String,
    pub arm: String,
    pub n_graded: i32,
    pub n_resolved: i32,
}

/// Read one benchmark run's identity and counts in this tenant.
pub async fn benchmark_run_score_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<Option<BenchmarkRunScore>, KataStoreError> {
    let row: Option<(Uuid, String, String, i32, i32)> = sqlx::query_as(
        "SELECT suite_id, status, arm, n_graded, n_resolved FROM benchmark_run
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(row.map(
        |(suite_id, status, arm, n_graded, n_resolved)| BenchmarkRunScore {
            suite_id,
            status,
            arm,
            n_graded,
            n_resolved,
        },
    ))
}

/// The fields a benchmark measurement writes (the union's second instrument shape).
pub struct NewBenchmarkMeasurement {
    pub kata_id: Uuid,
    /// The candidate's COMPLETE `benchmark_run` on the `conveyor` arm.
    pub candidate_run_id: Uuid,
    /// The baseline's COMPLETE `benchmark_run` on the `baseline` arm.
    pub baseline_run_id: Uuid,
    pub candidate_cases: i32,
    pub baseline_cases: i32,
    pub candidate_score: f64,
    pub baseline_score: f64,
    pub delta: f64,
    /// The metric the measurement is recorded under (`resolved_rate` or
    /// `resolved_rate_all_cases`, S18 #2274).
    pub metric_key: String,
    pub result: Value,
}

/// Write a benchmark measurement and move the kata to `measured`, atomically.
///
/// The held-out wall here is the suite's locked dataset, not an eval split: the kata pinned
/// `split_sha256 = benchmark_suite.seed_sha256` at open, and both runs must be COMPLETE runs of
/// that same suite — the candidate on the `conveyor` arm, the baseline on the `baseline` arm.
/// A control arm, another suite's run, or an unfinished run is refused (never silently scored).
pub async fn benchmark_measurement_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: NewBenchmarkMeasurement,
) -> Result<(KataRow, KataMeasurementRow), KataStoreError> {
    let sql =
        format!("SELECT {KATA_COLUMNS} FROM kata WHERE tenant_id = $1 AND id = $2 FOR UPDATE");
    let kata: Option<KataRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.kata_id)
        .fetch_optional(&mut *conn)
        .await?;
    let kata = kata.ok_or(KataStoreError::NotFound(new.kata_id))?;
    if kata.status != "proposed" {
        return Err(KataStoreError::GetOutOfOrder {
            current: kata.status,
            required: "proposed".to_owned(),
        });
    }
    if kata.instrument_kind.as_deref() != Some("benchmark") {
        return Err(KataStoreError::BenchmarkMismatch(
            "the kata did not pre-register a benchmark instrument".to_owned(),
        ));
    }
    let (Some(suite_id), Some(pinned_seed)) = (kata.instrument_id, kata.split_sha256.clone())
    else {
        return Err(KataStoreError::BenchmarkMismatch(
            "the kata carries no benchmark suite or locked seed".to_owned(),
        ));
    };
    if kata.split.as_deref() != Some("test") {
        return Err(KataStoreError::BenchmarkMismatch(
            "a benchmark measurement is the suite's held-out number; split must be test".to_owned(),
        ));
    }
    let suite: Option<(String,)> =
        sqlx::query_as("SELECT seed_sha256 FROM benchmark_suite WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(suite_id)
            .fetch_optional(&mut *conn)
            .await?;
    let Some((seed,)) = suite else {
        return Err(KataStoreError::BenchmarkMismatch(
            "the pinned instrument is no benchmark suite in this tenant".to_owned(),
        ));
    };
    if seed != pinned_seed {
        return Err(KataStoreError::BenchmarkMismatch(format!(
            "the kata pinned seed {pinned_seed}, but the suite's locked seed is {seed}"
        )));
    }
    // The candidate is the conveyor arm. The baseline is either the suite's promoted baseline —
    // itself a conveyor run, the run the trend and screen read (S18) — or a baseline-arm run (the
    // direct arm). Any other arm is a control and is refused.
    let accepted: [&[&str]; 2] = [&["conveyor"], &["conveyor", "baseline"]];
    for (run_id, arms) in [
        (new.candidate_run_id, accepted[0]),
        (new.baseline_run_id, accepted[1]),
    ] {
        let run = benchmark_run_score_tx(&mut *conn, tenant, run_id).await?;
        let Some(BenchmarkRunScore {
            suite_id: run_suite,
            status,
            arm: run_arm,
            n_graded,
            n_resolved: _,
        }) = run
        else {
            return Err(KataStoreError::BenchmarkRunRefused {
                run_id,
                detail: "no such benchmark run in this tenant".to_owned(),
            });
        };
        if run_suite != suite_id {
            return Err(KataStoreError::BenchmarkRunRefused {
                run_id,
                detail: "the run measured another suite".to_owned(),
            });
        }
        if status != "succeeded" {
            return Err(KataStoreError::BenchmarkRunRefused {
                run_id,
                detail: format!("the run is {status}; a measurement reads a complete run"),
            });
        }
        if !arms.contains(&run_arm.as_str()) {
            return Err(KataStoreError::BenchmarkRunRefused {
                run_id,
                detail: format!(
                    "the run is the {run_arm:?} arm; this side of the measurement accepts {arms:?}"
                ),
            });
        }
        if n_graded <= 0 {
            return Err(KataStoreError::BenchmarkRunRefused {
                run_id,
                detail: "the run graded no case".to_owned(),
            });
        }
    }
    let sql = format!(
        "INSERT INTO kata_measurement
             (tenant_id, kata_id, candidate_cases, baseline_cases, candidate_score,
              baseline_score, delta, result, instrument_kind, instrument_id, instrument_version,
              split, split_sha256, metric, candidate_benchmark_run_id, baseline_benchmark_run_id,
              metric_key)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 'benchmark', $9, $10, 'test', $11, $12, $13,
                 $14, $15)
         RETURNING {MEASUREMENT_COLUMNS}"
    );
    let measurement = sqlx::query_as::<_, KataMeasurementRow>(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.kata_id)
        .bind(new.candidate_cases)
        .bind(new.baseline_cases)
        .bind(new.candidate_score)
        .bind(new.baseline_score)
        .bind(new.delta)
        .bind(&new.result)
        .bind(suite_id)
        .bind(kata.instrument_version.clone())
        .bind(&pinned_seed)
        .bind(serde_json::json!({"key": &new.metric_key, "better": "higher"}))
        .bind(new.candidate_run_id)
        .bind(new.baseline_run_id)
        .bind(&new.metric_key)
        .fetch_one(&mut *conn)
        .await?;
    let sql = format!(
        "UPDATE kata
            SET status = 'measured', version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2
          RETURNING {KATA_COLUMNS}"
    );
    let kata = sqlx::query_as::<_, KataRow>(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.kata_id)
        .fetch_one(&mut *conn)
        .await?;
    Ok((kata, measurement))
}

/// The kata's append-only revert, when it has one (P2).
pub async fn revert_of_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    kata_id: Uuid,
) -> Result<Option<KataRevertRow>, KataStoreError> {
    let row = sqlx::query_as::<_, KataRevertRow>(
        "SELECT id, kata_id, reason, baseline_version_id, candidate_version_id, restored,
                evidence, reverted_by, created_at
           FROM kata_revert
          WHERE tenant_id = $1 AND kata_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(kata_id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(row)
}

/// The kata's adoption decision, when a person has made one (P3).
pub async fn adoption_of_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    kata_id: Uuid,
) -> Result<Option<KataAdoptionRow>, KataStoreError> {
    let row = sqlx::query_as::<_, KataAdoptionRow>(
        "SELECT id, kata_id, note, adopted_by, created_at
           FROM kata_adoption
          WHERE tenant_id = $1 AND kata_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(kata_id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(row)
}

/// Keep runs from being added to an eval until this transaction ends.
///
/// A new run holds a key-share lock on its eval through the foreign key, so this waits for the
/// runs that are being added now, and a read that follows sees them.
pub async fn lock_runs_of_eval_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    eval_id: Uuid,
) -> Result<(), KataStoreError> {
    sqlx::query("SELECT 1 FROM eval WHERE tenant_id = $1 AND id = $2 FOR UPDATE")
        .bind(tenant.as_uuid())
        .bind(eval_id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(())
}

/// The experiment the hypothesis Get pinned; `None` on a hypothesis recorded before it did.
pub async fn experiment_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    kata_id: Uuid,
) -> Result<Option<Experiment>, KataStoreError> {
    let pinned: Option<Option<Value>> = sqlx::query_scalar(
        "SELECT content -> 'experiment' FROM kata_get
          WHERE tenant_id = $1 AND kata_id = $2 AND get_key = 'hypothesis'",
    )
    .bind(tenant.as_uuid())
    .bind(kata_id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(pinned
        .flatten()
        .and_then(|value| serde_json::from_value(value).ok()))
}

/// A candidate label that a kata waiting for its measurement has pinned.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct PinnedLabel {
    pub kata_id: Uuid,
    pub version_id: Uuid,
    pub candidate_variant: String,
}

/// The candidate labels the katas on an eval have pinned and not measured yet.
///
/// A kata that is closed without a measurement gives its label back, unless a run has taken it.
/// The lock makes a hypothesis that is being recorded now wait for the caller's transaction, so a
/// run the caller adds afterwards cannot take a label that was pinned in between.
pub async fn pinned_labels_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    eval_id: Uuid,
) -> Result<Vec<PinnedLabel>, sqlx::Error> {
    sqlx::query("SELECT 1 FROM eval WHERE tenant_id = $1 AND id = $2 FOR KEY SHARE")
        .bind(tenant.as_uuid())
        .bind(eval_id)
        .fetch_optional(&mut *conn)
        .await?;
    sqlx::query_as(
        "SELECT k.id AS kata_id, v.id AS version_id,
                h.content -> 'experiment' ->> 'candidate_variant' AS candidate_variant
           FROM kata k
           JOIN eval_version v ON v.tenant_id = k.tenant_id AND v.id = k.instrument_version_id
           JOIN kata_get h ON h.tenant_id = k.tenant_id AND h.kata_id = k.id
                          AND h.get_key = 'hypothesis'
          WHERE k.tenant_id = $1 AND v.eval_id = $2
            AND k.status IN ('hypothesised', 'proposed')
            AND h.content -> 'experiment' ->> 'candidate_variant' IS NOT NULL
          ORDER BY k.created_at, k.id",
    )
    .bind(tenant.as_uuid())
    .bind(eval_id)
    .fetch_all(&mut *conn)
    .await
}

/// A kata that was closed before it was measured.
#[derive(Clone, Debug, Serialize, sqlx::FromRow)]
pub struct UnmeasuredKata {
    pub kata_id: Uuid,
    pub instrument_version_id: Uuid,
    /// The label its hypothesis pinned, when it came that far.
    pub candidate_variant: Option<String>,
    /// Why it was closed.
    pub reason: Option<String>,
}

/// A run of the eval that the measurement does not compare.
#[derive(Clone, Debug, Serialize, sqlx::FromRow)]
pub struct OtherRun {
    pub run_id: Uuid,
    pub version_id: Uuid,
    pub variant: String,
    pub status: String,
    /// The climb round; `0` outside a climb.
    pub round: i32,
    /// Whether the run re-graded the stored answers of another run.
    pub regraded: bool,
    /// Whether it is the `baseline` run, or a hypothesis named it as its baseline.
    #[serde(skip)]
    pub is_baseline: bool,
}

/// What was tried on an eval beside the two runs a measurement compares.
#[derive(Clone, Debug, Serialize)]
pub struct EarlierAttempts {
    /// Other katas with the same signature on the eval, closed without a measurement.
    pub unmeasured_katas: Vec<UnmeasuredKata>,
    /// Other finished baseline runs of the measured version.
    pub other_baselines: Vec<OtherRun>,
    /// The eval's other runs, on any version and in any status.
    pub other_candidates: Vec<OtherRun>,
}

/// Read [`EarlierAttempts`] for a kata whose two runs are `compared`.
pub async fn earlier_attempts_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    kata: &KataRow,
    instrument: &Instrument,
    compared: [Uuid; 2],
) -> Result<EarlierAttempts, KataStoreError> {
    let unmeasured_katas = sqlx::query_as(
        "SELECT k.id AS kata_id, v.id AS instrument_version_id,
                h.content -> 'experiment' ->> 'candidate_variant' AS candidate_variant,
                k.outcome_reason AS reason
           FROM kata k
           JOIN eval_version v ON v.tenant_id = k.tenant_id AND v.id = k.instrument_version_id
           LEFT JOIN kata_get h ON h.tenant_id = k.tenant_id AND h.kata_id = k.id
                               AND h.get_key = 'hypothesis'
          WHERE k.tenant_id = $1 AND k.id <> $2 AND k.signature = $3 AND v.eval_id = $4
            AND k.status = 'closed'
            AND NOT EXISTS (SELECT 1 FROM kata_measurement m
                             WHERE m.tenant_id = k.tenant_id AND m.kata_id = k.id)
          ORDER BY k.created_at, k.id",
    )
    .bind(tenant.as_uuid())
    .bind(kata.id)
    .bind(&kata.signature)
    .bind(instrument.eval_id)
    .fetch_all(&mut *conn)
    .await?;
    let runs: Vec<OtherRun> = sqlx::query_as(
        "SELECT r.id AS run_id, r.version_id, r.variant, r.status, r.round,
                r.summary ->> 'regraded_from' IS NOT NULL AS regraded,
                r.variant = 'baseline' OR EXISTS (
                    SELECT 1 FROM kata_get h
                     WHERE h.tenant_id = r.tenant_id AND h.get_key = 'hypothesis'
                       AND h.content -> 'experiment' ->> 'baseline_run_id' = r.id::text
                ) AS is_baseline
           FROM eval_run r
          WHERE r.tenant_id = $1 AND r.eval_id = $2 AND r.id <> ALL($3)
          ORDER BY r.created_at, r.id",
    )
    .bind(tenant.as_uuid())
    .bind(instrument.eval_id)
    .bind(compared.as_slice())
    .fetch_all(&mut *conn)
    .await?;
    let (mut other_baselines, other_candidates): (Vec<_>, Vec<_>) =
        runs.into_iter().partition(|run| run.is_baseline);
    other_baselines
        .retain(|run| run.version_id == instrument.version_id && run.status == "complete");
    Ok(EarlierAttempts {
        unmeasured_katas,
        other_baselines,
        other_candidates,
    })
}

/// The candidate reference recorded by the solution Get.
pub async fn candidate_ref_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    kata_id: Uuid,
) -> Result<Option<String>, KataStoreError> {
    let content: Option<Value> = sqlx::query_scalar(
        "SELECT content FROM kata_get
          WHERE tenant_id = $1 AND kata_id = $2 AND get_key = 'solution'",
    )
    .bind(tenant.as_uuid())
    .bind(kata_id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(content.and_then(|value| {
        value
            .get("candidate_ref")
            .and_then(Value::as_str)
            .map(str::to_owned)
    }))
}

/// Put a procedure key back at its pre-kata version: retire whatever version is published now
/// (the candidate) and publish the baseline row the kata pinned at open.
///
/// Both rows are locked here, and the two must be versions of the same key with the baseline
/// first. The partial unique index (`one published per key`) is what the caller can rely on
/// after this returns.
pub async fn restore_procedure_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    baseline_id: Uuid,
    candidate_id: Uuid,
) -> Result<(), KataStoreError> {
    let rows: Vec<(Uuid, String, i64)> = sqlx::query_as(
        "SELECT id, key, version FROM procedure
          WHERE tenant_id = $1 AND id = ANY($2)
          FOR UPDATE",
    )
    .bind(tenant.as_uuid())
    .bind(vec![baseline_id, candidate_id])
    .fetch_all(&mut *conn)
    .await?;
    let baseline = rows.iter().find(|row| row.0 == baseline_id);
    let candidate = rows.iter().find(|row| row.0 == candidate_id);
    let (baseline, candidate) = match (baseline, candidate) {
        (Some(baseline), Some(candidate)) => (baseline, candidate),
        _ => {
            return Err(KataStoreError::RevertTarget(format!(
                "procedure versions {baseline_id} and {candidate_id} do not both exist in this \
                 tenant"
            )));
        }
    };
    if baseline.1 != candidate.1 {
        return Err(KataStoreError::RevertTarget(format!(
            "procedure versions {baseline_id} and {candidate_id} belong to different keys \
             ({:?} and {:?})",
            baseline.1, candidate.1
        )));
    }
    if baseline.2 >= candidate.2 {
        return Err(KataStoreError::RevertTarget(format!(
            "the pre-kata version {baseline_id} (v{}) is not older than the candidate {candidate_id} \
             (v{})",
            baseline.2, candidate.2
        )));
    }
    // Retire the candidate (or any other published row) before republishing the baseline: the
    // one-published-per-key index refuses the intermediate state otherwise.
    sqlx::query(
        "UPDATE procedure
            SET status = 'retired', lock_version = lock_version + 1, updated_at = now()
          WHERE tenant_id = $1 AND key = $2 AND status = 'published' AND id <> $3",
    )
    .bind(tenant.as_uuid())
    .bind(&baseline.1)
    .bind(baseline_id)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "UPDATE procedure
            SET status = 'published', lock_version = lock_version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND status <> 'published'",
    )
    .bind(tenant.as_uuid())
    .bind(baseline_id)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// Write P2's revert and move the kata to `reverted`, atomically.
pub async fn revert_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    kata_id: Uuid,
    new: NewRevert,
) -> Result<(KataRow, KataRevertRow), KataStoreError> {
    let current: Option<(String,)> =
        sqlx::query_as("SELECT status FROM kata WHERE tenant_id = $1 AND id = $2 FOR UPDATE")
            .bind(tenant.as_uuid())
            .bind(kata_id)
            .fetch_optional(&mut *conn)
            .await?;
    let current = match current {
        Some((status,)) => status,
        None => return Err(KataStoreError::NotFound(kata_id)),
    };
    if current != "measured" {
        return Err(KataStoreError::GetOutOfOrder {
            current,
            required: "measured".to_owned(),
        });
    }
    let revert = sqlx::query_as::<_, KataRevertRow>(
        "INSERT INTO kata_revert
             (tenant_id, kata_id, reason, baseline_version_id, candidate_version_id, restored,
              evidence, reverted_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
         RETURNING id, kata_id, reason, baseline_version_id, candidate_version_id, restored,
                   evidence, reverted_by, created_at",
    )
    .bind(tenant.as_uuid())
    .bind(kata_id)
    .bind(&new.reason)
    .bind(new.baseline_version_id)
    .bind(new.candidate_version_id)
    .bind(new.restored)
    .bind(&new.evidence)
    .bind(new.reverted_by)
    .fetch_one(&mut *conn)
    .await?;
    let sql = format!(
        "UPDATE kata
            SET status = 'reverted', version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2
          RETURNING {KATA_COLUMNS}"
    );
    let kata = sqlx::query_as::<_, KataRow>(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(kata_id)
        .fetch_one(&mut *conn)
        .await?;
    Ok((kata, revert))
}

/// Record a person's adoption and move the kata to `adopted`, atomically.
pub async fn adopt_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    kata_id: Uuid,
    note: &str,
    adopted_by: Uuid,
) -> Result<(KataRow, KataAdoptionRow), KataStoreError> {
    let current: Option<(String,)> =
        sqlx::query_as("SELECT status FROM kata WHERE tenant_id = $1 AND id = $2 FOR UPDATE")
            .bind(tenant.as_uuid())
            .bind(kata_id)
            .fetch_optional(&mut *conn)
            .await?;
    let current = match current {
        Some((status,)) => status,
        None => return Err(KataStoreError::NotFound(kata_id)),
    };
    if current != "measured" {
        return Err(KataStoreError::GetOutOfOrder {
            current,
            required: "measured".to_owned(),
        });
    }
    let adoption = sqlx::query_as::<_, KataAdoptionRow>(
        "INSERT INTO kata_adoption (tenant_id, kata_id, note, adopted_by)
         VALUES ($1, $2, $3, $4)
         RETURNING id, kata_id, note, adopted_by, created_at",
    )
    .bind(tenant.as_uuid())
    .bind(kata_id)
    .bind(note)
    .bind(adopted_by)
    .fetch_one(&mut *conn)
    .await?;
    let sql = format!(
        "UPDATE kata
            SET status = 'adopted', version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2
          RETURNING {KATA_COLUMNS}"
    );
    let kata = sqlx::query_as::<_, KataRow>(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(kata_id)
        .fetch_one(&mut *conn)
        .await?;
    Ok((kata, adoption))
}

// ── The lane's candidate / propagation extension (union, 0070) ──────────────────────────
//
// The union keeps main's loop as the runtime (six Gets, the held-out measurement, the
// adoption/revert evidence) and carries the lane's candidate and propagation records on the
// same kata aggregate. The dependents (coach, ops, architecture) hold `kata_candidate_id`s,
// so the candidate row is the record those columns name.

const CANDIDATE_COLUMNS: &str = "id, kata_id, ordinal, title, rationale, target_ref, prediction, \
    status, version, created_at, updated_at";

const PROPAGATION_COLUMNS: &str =
    "id, kata_id, target_ref, approval_id, status, version, created_at, updated_at";

/// One candidate change under a kata (the lane's record; the union's candidate model).
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct CandidateRow {
    pub id: Uuid,
    pub kata_id: Uuid,
    pub ordinal: i32,
    pub title: String,
    pub rationale: String,
    pub target_ref: Value,
    pub prediction: Option<Value>,
    pub status: String,
    pub version: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// One propagation target (the SPEC's propagation record; each target carries its own gate).
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct PropagationRow {
    pub id: Uuid,
    pub kata_id: Uuid,
    pub target_ref: Value,
    pub approval_id: Option<Uuid>,
    pub status: String,
    pub version: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// The kata's current status, locked for a state move.
async fn lock_status_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    kata_id: Uuid,
) -> Result<String, KataStoreError> {
    sqlx::query_scalar("SELECT status FROM kata WHERE tenant_id = $1 AND id = $2 FOR UPDATE")
        .bind(tenant.as_uuid())
        .bind(kata_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(KataStoreError::NotFound(kata_id))
}

/// True when a prediction is a pre-registered hypothesis: a non-empty JSON object.
fn has_prediction(prediction: Option<&Value>) -> bool {
    prediction
        .and_then(Value::as_object)
        .is_some_and(|object| !object.is_empty())
}

/// Refuse an act on a terminal kata.
fn ensure_movable(status: &str) -> Result<(), KataStoreError> {
    if matches!(status, "closed" | "reverted") {
        return Err(KataStoreError::NotOpen {
            status: status.to_owned(),
        });
    }
    Ok(())
}

/// Insert one candidate (the lane's proposal) under a non-closed kata.
pub async fn insert_candidate_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    kata_id: Uuid,
    title: &str,
    rationale: &str,
    target_ref: &Value,
    prediction: &Value,
) -> Result<CandidateRow, KataStoreError> {
    let status = lock_status_tx(&mut *conn, tenant, kata_id).await?;
    ensure_movable(&status)?;
    if !has_prediction(Some(prediction)) {
        return Err(KataStoreError::PredictionMissing);
    }
    let ordinal: i32 = sqlx::query_scalar(
        "SELECT coalesce(max(ordinal), 0) + 1 FROM kata_candidate
          WHERE tenant_id = $1 AND kata_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(kata_id)
    .fetch_one(&mut *conn)
    .await?;
    let sql = format!(
        "INSERT INTO kata_candidate
             (tenant_id, kata_id, ordinal, title, rationale, target_ref, prediction)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         RETURNING {CANDIDATE_COLUMNS}"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(kata_id)
        .bind(ordinal)
        .bind(title.trim())
        .bind(rationale)
        .bind(target_ref)
        .bind(prediction)
        .fetch_one(&mut *conn)
        .await?)
}

/// Open a retro finding's systemic marker as a typed candidate.
///
/// The finding names the ACTIVE binding the kata would run on; the kata is opened once per
/// signature (the same live-signature rule `open_tx` enforces), and one `kata_candidate` in
/// `proposed` — the review state — is recorded under it. A re-close of the same retro finds both
/// rows and writes nothing, so the pair is idempotent.
///
/// `None` means that no live kata has the signature and the prediction records no noise band, so
/// no kata was opened. The caller keeps the candidate on its lesson.
#[allow(clippy::too_many_arguments)]
pub async fn open_retro_candidate_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    signature: &str,
    title: &str,
    rationale: &str,
    target_ref: &Value,
    prediction: &Value,
    job_binding_id: Uuid,
    threshold: Option<f64>,
) -> Result<Option<Uuid>, KataStoreError> {
    let band =
        recorded_noise_band(Some(prediction)).map_err(|_| KataStoreError::NoiseBandUnusable)?;
    let existing: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM kata
          WHERE tenant_id = $1 AND signature = $2
            AND status IN ('open', 'observed', 'analysed', 'hypothesised', 'proposed', 'measured')
          ORDER BY created_at, id LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(signature)
    .fetch_optional(&mut *conn)
    .await?;
    let kata_id = match existing {
        Some(id) => id,
        None if band.is_none() => return Ok(None),
        None => {
            let binding: Option<(String, String)> = sqlx::query_as(
                "SELECT release_hash, status FROM job_binding
                  WHERE tenant_id = $1 AND id = $2",
            )
            .bind(tenant.as_uuid())
            .bind(job_binding_id)
            .fetch_optional(&mut *conn)
            .await?;
            let Some((release_hash, status)) = binding else {
                return Err(KataStoreError::NotOpen {
                    status: "no such binding".to_owned(),
                });
            };
            if status != "active" {
                return Err(KataStoreError::NotOpen { status });
            }
            let surface = target_ref
                .get("kind")
                .and_then(Value::as_str)
                .filter(|kind| {
                    matches!(
                        *kind,
                        "procedure" | "prompt" | "knowledge" | "tool" | "job_config" | "code"
                    )
                })
                .unwrap_or("procedure")
                .to_owned();
            let target = target_ref
                .get("id")
                .or_else(|| target_ref.get("ref"))
                .and_then(Value::as_str)
                .unwrap_or(signature)
                .to_owned();
            open_tx(
                &mut *conn,
                tenant,
                NewKata {
                    job_binding_id,
                    release_hash,
                    signature: signature.to_owned(),
                    title: title.to_owned(),
                    target_surface: surface,
                    target_ref: target,
                    threshold,
                    threshold_text: None,
                    instrument_version_id: None,
                    baseline_version_id: None,
                    created_by: None,
                    project_id: None,
                    instrument_kind: None,
                    instrument_id: None,
                    instrument_version: None,
                    split: None,
                    split_sha256: None,
                    prediction_payload: Some(prediction.clone()),
                    base_ref: Some(target_ref.clone()),
                    // The coach's kata still opens in the coached tenant; P4 re-homes it into
                    // the kata tenant and pins the target then (conveyor#975).
                    target_tenant_id: None,
                },
            )
            .await?
            .id
        }
    };
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (
            SELECT 1 FROM kata_candidate
             WHERE tenant_id = $1 AND kata_id = $2 AND title = $3
        )",
    )
    .bind(tenant.as_uuid())
    .bind(kata_id)
    .bind(title.trim())
    .fetch_one(&mut *conn)
    .await?;
    if !exists {
        insert_candidate_tx(
            &mut *conn, tenant, kata_id, title, rationale, target_ref, prediction,
        )
        .await?;
    }
    Ok(Some(kata_id))
}

/// Register one propagation target; it starts `pending` and carries its own later gate.
pub async fn propagate_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    kata_id: Uuid,
    target_ref: &Value,
) -> Result<PropagationRow, KataStoreError> {
    let status = lock_status_tx(&mut *conn, tenant, kata_id).await?;
    ensure_movable(&status)?;
    let sql = format!(
        "INSERT INTO kata_propagation (tenant_id, kata_id, target_ref)
         VALUES ($1, $2, $3)
         RETURNING {PROPAGATION_COLUMNS}"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(kata_id)
        .bind(target_ref)
        .fetch_one(&mut *conn)
        .await?)
}

/// Close a non-closed kata with its outcome; a `reverted` close must name the restore.
pub async fn close_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    kata_id: Uuid,
    outcome: &str,
    reason: &str,
    restored_ref: Option<&Value>,
) -> Result<KataRow, KataStoreError> {
    let status = lock_status_tx(&mut *conn, tenant, kata_id).await?;
    ensure_movable(&status)?;
    let restored = if outcome == "reverted" {
        match restored_ref {
            Some(value) if !value.is_null() => Some(value),
            _ => return Err(KataStoreError::RevertMissing),
        }
    } else {
        None
    };
    let sql = format!(
        "UPDATE kata
            SET status = 'closed', outcome = $3, outcome_reason = $4, restored_ref = $5,
                version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2
          RETURNING {KATA_COLUMNS}"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(kata_id)
        .bind(outcome)
        .bind(reason.trim())
        .bind(restored)
        .fetch_one(&mut *conn)
        .await?)
}

/// List the tenant's katas, newest `updated_at` first, optionally filtered by exact status.
pub async fn list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    status: Option<&str>,
) -> Result<Vec<KataRow>, KataStoreError> {
    let sql = format!(
        "SELECT {KATA_COLUMNS} FROM kata
          WHERE tenant_id = $1
            AND ($2::text IS NULL OR status = $2)
          ORDER BY updated_at DESC, id DESC"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(status)
        .fetch_all(&mut *conn)
        .await?)
}
