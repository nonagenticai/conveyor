#![forbid(unsafe_code)]
//! CONTENT WP1 (conveyor#2941) — benchmark records and pinned leaderboard snapshots.
//!
//! Two channel-neutral actions:
//!
//! - `content.benchmark_record` (pure read) normalises committed benchmark record entries into
//!   ledger entries: provenance, metrics/score, scope, paired win/loss/tie counts with the exact
//!   two-sided McNemar p-value computed by [`conveyor_domain::benchmark::mcnemar`] and the paired
//!   delta interval computed by [`conveyor_domain::eval::climb`], judge metadata,
//!   comparability + reason + caveats, and `ref_kind` (`committed` | `branch`). A misordered or
//!   inconsistent `W_L_T` array is refused (422), as is mixing committed and branch-rerun records
//!   in one labelled group.
//! - `content.leaderboard_snapshot` (internal write, idempotent by CSV bytes hash) pins one
//!   leaderboard CSV into a `content.evidence_ledger/1` document's `leaderboards` array. It records
//!   the pinned URL/revision, `retrieved_at`, CSV sha256, hidden-row policy, total/visible counts,
//!   visible median and rank context, and **always** `official_rank: false` with reference-only
//!   caveats. The source URL must be an https, public, allowlisted host; a redirect target must
//!   pass the same guard; there is no network fetch and no submission automation.

use std::collections::{BTreeMap, BTreeSet};
use std::net::IpAddr;

use chrono::{SecondsFormat, Utc};
use conveyor_domain::TenantId;
use conveyor_store as store;
use conveyor_store::document::{DocumentPatch, NewDocument};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::{FieldError, HandlerOutput};

const LEADERBOARD_ACTION: &str = "content.leaderboard_snapshot";

/// The document metadata key carrying the content evidence ledger.
pub const EVIDENCE_LEDGER_KEY: &str = "evidence_ledger";
/// The evidence ledger document format schema marker.
pub const EVIDENCE_LEDGER_SCHEMA: &str = "content.evidence_ledger/1";
/// The paired statistical method named on every normalised benchmark entry.
pub const PAIRED_METHOD: &str = "exact_two_sided_sign_test";
/// The z multiplier used for the paired delta confidence interval (95%).
const PAIRED_Z_95: f64 = 1.96;
/// A bounded synthetic-map ceiling for the exact test; far above any real suite.
const MAX_PAIRED_CASES: u64 = 1_000_000;

/// The reference-only caveat required on every leaderboard comparison.
pub const REFERENCE_ONLY_CAVEAT: &str = "reference-only: comparing own results with this leaderboard requires reference-only caveats and must not claim an official rank";
/// The no-submission caveat recorded on every leaderboard snapshot.
pub const NO_SUBMISSION_CAVEAT: &str =
    "no submission automation: this snapshot never submits or updates the leaderboard";

fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        use std::fmt::Write as _;
        let _ = write!(out, "{byte:02x}");
    }
    out
}

fn clean(value: &str) -> Option<String> {
    let trimmed = value.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

fn clean_required(field: &str, value: &str) -> Result<String, ActionError> {
    clean(value).ok_or_else(|| invalid(field, "required", "must not be empty"))
}

fn recorded_actor(actor_id: Uuid) -> Option<Uuid> {
    (!actor_id.is_nil()).then_some(actor_id)
}

fn json_null() -> Value {
    Value::Null
}

// ── content.benchmark_record ─────────────────────────────────────────────────────────────

/// `content.benchmark_record` input: committed benchmark record entries/files to normalise.
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BenchmarkRecordIn {
    /// The benchmark record entries. `entries` and `files` are accepted aliases for `records`.
    #[serde(alias = "entries", alias = "files")]
    pub records: Vec<BenchmarkRecordRaw>,
}

/// One raw benchmark record entry.
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BenchmarkRecordRaw {
    /// The stable record id; generated as `record-<n>` when omitted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The labelled group this record belongs to. One label may not mix `committed` and `branch`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// `committed` or `branch`.
    pub ref_kind: String,
    /// The pinned provenance of the record file.
    pub provenance: RecordProvenance,
    /// The headline score, when the record carries one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub score: Option<f64>,
    /// Named metric readings carried by the record.
    #[serde(default)]
    pub metrics: BTreeMap<String, f64>,
    /// The paired win/loss/tie counts.
    #[serde(alias = "paired_counts")]
    pub paired: PairedCountsIn,
    /// The ordinal `[w, l, t]` array; must match `paired` in that exact order.
    #[serde(alias = "W_L_T", default, skip_serializing_if = "Option::is_none")]
    pub w_l_t: Option<Vec<u64>>,
    /// The raw per-case results from the record file, carried through unchanged.
    #[serde(default = "json_null")]
    pub results: Value,
    /// The judge metadata.
    #[serde(default)]
    pub judge: JudgeIn,
    /// The scope metadata.
    #[serde(default)]
    pub scope: ScopeIn,
    /// Additional caveats supplied by the record.
    #[serde(default)]
    pub caveats: Vec<String>,
}

/// The provenance of a benchmark record file.
#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RecordProvenance {
    /// The repository carrying the record.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repository: Option<String>,
    /// The ref the record was read from.
    #[serde(
        rename = "ref",
        alias = "reference",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub reference: Option<String>,
    /// The full commit SHA the record is pinned at.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit: Option<String>,
    /// The path of the record file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// The sha256 of the record file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    /// When the record was retrieved (RFC 3339).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retrieved_at: Option<String>,
    /// Any further provenance fields, carried through unchanged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extra: Option<Value>,
}

/// Paired win/loss/tie counts.
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PairedCountsIn {
    /// Pairs the candidate won (`a` resolved, `b` did not).
    #[serde(alias = "wins", alias = "win")]
    pub w: u64,
    /// Pairs the candidate lost (`b` resolved, `a` did not).
    #[serde(alias = "losses", alias = "loss")]
    pub l: u64,
    /// Pairs both arms resolved or neither resolved.
    #[serde(alias = "ties", alias = "tie")]
    pub t: u64,
    /// The total paired count when the record states it; must equal `w + l + t`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub n: Option<u64>,
}

/// The judge metadata carried by a benchmark record.
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct JudgeIn {
    /// The judge kind (for example `independent`, `self_graded`, `local_judge`).
    #[serde(
        alias = "grader",
        alias = "graded_by",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub kind: Option<String>,
    /// Whether the judge is independent of the producer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub independent: Option<bool>,
    /// The judge model, when one graded the record.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// The judge prompt / rubric identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompt: Option<String>,
    /// The judge version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// Any further judge metadata.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Value>,
}

/// The scope metadata carried by a benchmark record.
#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScopeIn {
    /// The scope kind (for example `full`, `gold_scope`, `subset`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Whether the record covers only the gold scope.
    #[serde(default, alias = "gold", skip_serializing_if = "Option::is_none")]
    pub gold_scope: Option<bool>,
    /// The corpus name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub corpus: Option<String>,
    /// The subset name, when the record is a subset.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subset: Option<String>,
    /// The record's stated `n`, when supplied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub n: Option<u64>,
}

/// The normalised paired counts and exact two-sided sign test.
#[derive(Clone, Debug, PartialEq, Serialize, JsonSchema)]
pub struct PairedOut {
    /// Pairs the candidate won.
    pub w: u64,
    /// Pairs the candidate lost.
    pub l: u64,
    /// Tied pairs.
    pub t: u64,
    /// Total paired cases (`w + l + t`).
    pub n: u64,
    /// The exact two-sided McNemar p-value over `w` and `l` discordant pairs.
    pub p: f64,
    /// The method marker: `exact_two_sided_sign_test`.
    pub method: String,
}

/// The paired delta and its interval, computed by the domain climb code.
#[derive(Clone, Debug, PartialEq, Serialize, JsonSchema)]
pub struct PairedDeltaOut {
    /// The mean per-case paired difference (`(w - l) / n`).
    pub mean: f64,
    /// The lower bound of the 95% interval.
    pub low: f64,
    /// The upper bound of the 95% interval.
    pub high: f64,
    /// The z multiplier the interval used.
    pub z: f64,
}

/// One normalised benchmark entry.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct BenchmarkEntry {
    /// The stable record id.
    pub id: String,
    /// The labelled group, when one was named.
    pub label: Option<String>,
    /// `committed` or `branch`.
    pub ref_kind: String,
    /// The pinned provenance.
    pub provenance: RecordProvenance,
    /// The normalised metric readings.
    pub metrics: BTreeMap<String, f64>,
    /// The headline score, when supplied.
    pub score: Option<f64>,
    /// The scope metadata.
    pub scope: ScopeIn,
    /// The normalised paired statistics.
    pub paired: PairedOut,
    /// The paired delta interval from the domain climb code.
    pub paired_delta: PairedDeltaOut,
    /// The raw results carried from the record.
    pub results: Value,
    /// The judge metadata.
    pub judge: JudgeIn,
    /// Whether the record is comparable without caveat.
    pub comparable: bool,
    /// Why the record is not comparable; `None` when comparable.
    pub comparability_reason: Option<String>,
    /// The caveats attached to the record.
    pub caveats: Vec<String>,
}

/// `content.benchmark_record` output.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct BenchmarkRecordOut {
    /// The normalised benchmark entries, one per input record.
    pub entries: Vec<BenchmarkEntry>,
}

fn normalise_ref_kind(raw: &str, index: usize) -> Result<String, ActionError> {
    let value = raw.trim().to_ascii_lowercase();
    match value.as_str() {
        "committed" => Ok("committed".to_owned()),
        "branch" => Ok("branch".to_owned()),
        _ => Err(invalid(
            &format!("records[{index}].ref_kind"),
            "invalid_ref_kind",
            format!("ref_kind must be `committed` or `branch`, got {raw:?}"),
        )),
    }
}

fn validate_provenance(
    provenance: &RecordProvenance,
    index: usize,
    ref_kind: &str,
) -> Result<(), ActionError> {
    if clean(provenance.repository.as_deref().unwrap_or_default()).is_none() {
        return Err(invalid(
            &format!("records[{index}].provenance.repository"),
            "required",
            "a benchmark record needs provenance.repository",
        ));
    }
    let commit = clean(provenance.commit.as_deref().unwrap_or_default());
    let reference = clean(provenance.reference.as_deref().unwrap_or_default());
    if ref_kind == "committed" && commit.is_none() {
        return Err(invalid(
            &format!("records[{index}].provenance.commit"),
            "required",
            "a committed benchmark record needs provenance.commit",
        ));
    }
    if ref_kind != "committed" && commit.is_none() && reference.is_none() {
        return Err(invalid(
            &format!("records[{index}].provenance.ref"),
            "required",
            "a branch benchmark record names provenance.ref or provenance.commit",
        ));
    }
    Ok(())
}

/// The exact two-sided McNemar p-value over `w` win / `l` loss / `t` tied pairs.
///
/// The domain implementation (`crates/domain/src/benchmark/mcnemar.rs`) owns the formula and its
/// refusal rule; this function only builds the synthetic paired maps it consumes, using two arms
/// whose oracle and prompt agree so the domain comparability check passes.
fn exact_sign_test_p(w: u64, l: u64, t: u64) -> Result<f64, ActionError> {
    let a_arm = conveyor_domain::benchmark::arm::Arm::derive("content-benchmark-a");
    let b_arm = conveyor_domain::benchmark::arm::Arm::derive("content-benchmark-b");
    let mut a: BTreeMap<String, bool> = BTreeMap::new();
    let mut b: BTreeMap<String, bool> = BTreeMap::new();
    for index in 0..w {
        let key = format!("win-{index}");
        a.insert(key.clone(), true);
        b.insert(key, false);
    }
    for index in 0..l {
        let key = format!("loss-{index}");
        a.insert(key.clone(), false);
        b.insert(key, true);
    }
    for index in 0..t {
        let key = format!("tie-{index}");
        a.insert(key.clone(), true);
        b.insert(key, true);
    }
    let result =
        conveyor_domain::benchmark::mcnemar::compare(a_arm, b_arm, &a, &b).map_err(|error| {
            invalid(
                "paired",
                "paired_not_comparable",
                format!("the synthetic paired maps were refused as not comparable: {error}"),
            )
        })?;
    Ok(result.p_value)
}

fn validate_w_l_t_array(
    array: &[u64],
    w: u64,
    l: u64,
    t: u64,
    index: usize,
) -> Result<(), ActionError> {
    if array.len() != 3 {
        return Err(invalid(
            &format!("records[{index}].w_l_t"),
            "inconsistent_paired_array",
            format!("W_L_T must be exactly three integers [w, l, t], got {array:?}"),
        ));
    }
    if array[0] == w && array[1] == l && array[2] == t {
        return Ok(());
    }
    let mut sorted_array = array.to_vec();
    sorted_array.sort_unstable();
    let mut sorted_counts = vec![w, l, t];
    sorted_counts.sort_unstable();
    let code = if sorted_array == sorted_counts {
        "misordered_paired_array"
    } else {
        "inconsistent_paired_array"
    };
    Err(invalid(
        &format!("records[{index}].w_l_t"),
        code,
        format!(
            "W_L_T {array:?} does not match the paired counts W={w}, L={l}, T={t} in [w, l, t] order"
        ),
    ))
}

fn normalise_paired(
    paired: &PairedCountsIn,
    w_l_t: Option<&[u64]>,
    index: usize,
) -> Result<(PairedOut, PairedDeltaOut), ActionError> {
    let w = paired.w;
    let l = paired.l;
    let t = paired.t;
    let n = w
        .checked_add(l)
        .and_then(|sum| sum.checked_add(t))
        .ok_or_else(|| {
            invalid(
                &format!("records[{index}].paired"),
                "invalid_paired_counts",
                "the paired counts overflow",
            )
        })?;
    if let Some(declared) = paired.n
        && declared != n
    {
        return Err(invalid(
            &format!("records[{index}].paired.n"),
            "inconsistent_paired_n",
            format!("paired.n is {declared} but w + l + t is {n}"),
        ));
    }
    if let Some(array) = w_l_t {
        validate_w_l_t_array(array, w, l, t, index)?;
    }
    if n > MAX_PAIRED_CASES {
        return Err(invalid(
            &format!("records[{index}].paired"),
            "paired_counts_too_large",
            format!("the paired case count {n} exceeds the supported ceiling {MAX_PAIRED_CASES}"),
        ));
    }
    let p = exact_sign_test_p(w, l, t)?;
    let size = usize::try_from(n).map_err(|_| {
        invalid(
            &format!("records[{index}].paired"),
            "paired_counts_too_large",
            "the paired case count does not fit this platform",
        )
    })?;
    let to_usize = |value: u64| {
        usize::try_from(value).map_err(|_| {
            invalid(
                &format!("records[{index}].paired"),
                "paired_counts_too_large",
                "the paired case count does not fit this platform",
            )
        })
    };
    let w_len = to_usize(w)?;
    let l_len = to_usize(l)?;
    let t_len = to_usize(t)?;
    let mut differences = Vec::with_capacity(size);
    differences.extend(std::iter::repeat_n(1.0_f64, w_len));
    differences.extend(std::iter::repeat_n(-1.0_f64, l_len));
    differences.extend(std::iter::repeat_n(0.0_f64, t_len));
    let (mean, low, high) =
        conveyor_domain::eval::climb::paired_delta_ci(&differences, PAIRED_Z_95);
    Ok((
        PairedOut {
            w,
            l,
            t,
            n,
            p,
            method: PAIRED_METHOD.to_owned(),
        },
        PairedDeltaOut {
            mean,
            low,
            high,
            z: PAIRED_Z_95,
        },
    ))
}

fn judge_reason(judge: &JudgeIn) -> Option<(&'static str, &'static str)> {
    let raw = judge
        .kind
        .as_deref()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    let kind = raw.replace(['-', ' '], "_");
    if kind.contains("self_graded")
        || kind == "self"
        || kind.starts_with("self_")
        || kind.ends_with("_self")
        || kind == "selfgraded"
    {
        return Some((
            "self_graded",
            "self-graded: the record was graded by its producer",
        ));
    }
    if kind.contains("local_judge")
        || kind == "local"
        || kind.starts_with("local_")
        || kind.ends_with("_local")
        || kind == "localjudge"
    {
        return Some((
            "local_judge",
            "local-judge: the record was graded by a local judge",
        ));
    }
    if judge.independent == Some(false) {
        return Some((
            "self_graded",
            "self-graded: the record's judge declares it is not independent of the producer",
        ));
    }
    None
}

fn is_gold_scope(scope: &ScopeIn) -> bool {
    if scope.gold_scope == Some(true) {
        return true;
    }
    let has_gold =
        |value: Option<&str>| value.is_some_and(|text| text.to_ascii_lowercase().contains("gold"));
    has_gold(scope.kind.as_deref())
        || has_gold(scope.subset.as_deref())
        || has_gold(scope.corpus.as_deref())
}

fn push_caveat(caveats: &mut Vec<String>, caveat: &str) {
    if !caveats.iter().any(|existing| existing.as_str() == caveat) {
        caveats.push(caveat.to_owned());
    }
}

fn normalise_benchmark_records(
    input: &BenchmarkRecordIn,
) -> Result<BenchmarkRecordOut, ActionError> {
    if input.records.is_empty() {
        return Err(invalid(
            "records",
            "required",
            "at least one benchmark record is required",
        ));
    }
    let mut group_kind: BTreeMap<String, (String, usize)> = BTreeMap::new();
    let mut seen_ids: BTreeSet<String> = BTreeSet::new();
    let mut entries = Vec::with_capacity(input.records.len());

    for (index, record) in input.records.iter().enumerate() {
        let ref_kind = normalise_ref_kind(&record.ref_kind, index)?;
        let label = record
            .label
            .as_deref()
            .and_then(clean)
            .filter(|value| !value.is_empty());
        if let Some(label) = label.as_deref() {
            match group_kind.get(label) {
                Some((existing, first)) if existing != &ref_kind => {
                    return Err(invalid(
                        &format!("records[{index}].label"),
                        "mixed_ref_kind",
                        format!(
                            "label {label:?} mixes committed and branch-rerun records (records[{first}] is {existing}, records[{index}] is {ref_kind})"
                        ),
                    ));
                }
                Some(_) => {}
                None => {
                    group_kind.insert(label.to_owned(), (ref_kind.clone(), index));
                }
            }
        }
        validate_provenance(&record.provenance, index, &ref_kind)?;

        let id = record
            .id
            .as_deref()
            .and_then(clean)
            .unwrap_or_else(|| format!("record-{}", index + 1));
        if !seen_ids.insert(id.clone()) {
            return Err(invalid(
                &format!("records[{index}].id"),
                "duplicate",
                format!("record id {id:?} appears more than once"),
            ));
        }

        let score = record.score;
        if let Some(value) = score
            && !value.is_finite()
        {
            return Err(invalid(
                &format!("records[{index}].score"),
                "invalid_value",
                "score must be a finite number",
            ));
        }
        let mut metrics = BTreeMap::new();
        for (name, value) in &record.metrics {
            let key = clean(name).ok_or_else(|| {
                invalid(
                    &format!("records[{index}].metrics"),
                    "invalid_value",
                    "a metric name must not be empty",
                )
            })?;
            if !value.is_finite() {
                return Err(invalid(
                    &format!("records[{index}].metrics.{key}"),
                    "invalid_value",
                    "a metric value must be a finite number",
                ));
            }
            metrics.insert(key, *value);
        }
        if let Some(value) = score {
            metrics.entry("score".to_owned()).or_insert(value);
        }
        if metrics.is_empty() {
            return Err(invalid(
                &format!("records[{index}].metrics"),
                "required",
                "a benchmark record needs a score or at least one metric",
            ));
        }

        let (paired, paired_delta) =
            normalise_paired(&record.paired, record.w_l_t.as_deref(), index)?;

        let mut reasons: Vec<&'static str> = Vec::new();
        let mut caveats: Vec<String> = Vec::new();
        for caveat in &record.caveats {
            if let Some(text) = clean(caveat) {
                push_caveat(&mut caveats, &text);
            }
        }
        if let Some((reason, caveat)) = judge_reason(&record.judge) {
            reasons.push(reason);
            push_caveat(&mut caveats, caveat);
        }
        if is_gold_scope(&record.scope) {
            reasons.push("gold_scope");
            push_caveat(
                &mut caveats,
                "gold-scope: the record covers only the gold scope",
            );
        }
        if ref_kind == "branch" {
            reasons.push("branch_rerun");
            push_caveat(
                &mut caveats,
                "branch-rerun: the record reruns a branch and is not a committed result",
            );
        }
        let comparable = reasons.is_empty();
        let comparability_reason = if reasons.is_empty() {
            None
        } else {
            Some(reasons.join(","))
        };

        entries.push(BenchmarkEntry {
            id,
            label,
            ref_kind,
            provenance: record.provenance.clone(),
            metrics,
            score,
            scope: record.scope.clone(),
            paired,
            paired_delta,
            results: record.results.clone(),
            judge: record.judge.clone(),
            comparable,
            comparability_reason,
            caveats,
        });
    }

    Ok(BenchmarkRecordOut { entries })
}

/// Normalise benchmark records into ledger entries without reading or writing a row.
#[crate::action(
    name = "content.benchmark_record",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn content_benchmark_record(
    _tx: &mut PgConnection,
    _ctx: HandlerCtx,
    input: BenchmarkRecordIn,
) -> Result<HandlerOutput<BenchmarkRecordOut>, ActionError> {
    Ok(HandlerOutput::ok(normalise_benchmark_records(&input)?))
}

// ── content.leaderboard_snapshot ─────────────────────────────────────────────────────────

/// `content.leaderboard_snapshot` input: one pinned leaderboard CSV snapshot.
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LeaderboardSnapshotIn {
    /// The pinned source URL of the leaderboard snapshot.
    pub source_url: String,
    /// The pinned source revision.
    pub revision: String,
    /// The retrieval instant (RFC 3339); defaults to now.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retrieved_at: Option<String>,
    /// The CSV text; mutually exclusive with `document_id`.
    #[serde(default, alias = "csv_text", skip_serializing_if = "Option::is_none")]
    pub csv: Option<String>,
    /// An existing tenant document carrying the CSV text; mutually exclusive with `csv`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_id: Option<Uuid>,
    /// The hidden-row policy list recorded with the snapshot.
    #[serde(alias = "hidden_row_policy")]
    pub hidden_policy: Vec<String>,
    /// The hosts the pinned source (and any redirect target) may name; omitted means any
    /// public https host that passes the SSRF guard.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_allowlist: Option<Vec<String>>,
    /// The redirect target observed while resolving the source URL, when any; it must pass the
    /// same allowlist and SSRF guard as the source URL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub redirect_target: Option<String>,
    /// An existing `content.evidence_ledger/1` document to update with a new revision; omitted
    /// composes a new ledger document whose id is content-addressed by the CSV bytes hash.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ledger_document_id: Option<Uuid>,
}

/// One visible leaderboard row kept for rank context.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LeaderboardRow {
    /// The row label (model/system name), or `row-<n>` when the CSV has no label column.
    pub label: String,
    /// The source-reported rank, when the CSV has a rank column.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rank: Option<i64>,
    /// The row's numeric score.
    pub score: f64,
}

/// The visible rank context of a leaderboard snapshot.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RankContext {
    /// Whether the CSV carried a rank column.
    pub rank_column_present: bool,
    /// The smallest visible source rank, when ranks were present.
    pub visible_rank_min: Option<i64>,
    /// The largest visible source rank, when ranks were present.
    pub visible_rank_max: Option<i64>,
    /// The visible rows in source order.
    pub visible: Vec<LeaderboardRow>,
}

/// One `leaderboards` entry written into the evidence ledger.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LeaderboardEntry {
    /// The deterministic entry id derived from the CSV bytes hash.
    pub id: String,
    /// The pinned source URL.
    pub source_url: String,
    /// The pinned source revision.
    pub revision: String,
    /// When the snapshot was retrieved.
    pub retrieved_at: String,
    /// The sha256 of the CSV bytes, lowercase hex.
    pub csv_sha256: String,
    /// The hidden-row policy recorded with the snapshot.
    pub hidden_policy: Vec<String>,
    /// All data rows parsed from the CSV.
    pub total_count: u64,
    /// Visible (non-hidden) rows.
    pub visible_count: u64,
    /// Hidden rows excluded from the visible statistics.
    pub hidden_count: u64,
    /// The median score over the visible rows.
    pub visible_median: Option<f64>,
    /// The visible rank context.
    pub rank_context: RankContext,
    /// Always `false`: the snapshot never assigns an official leaderboard rank.
    pub official_rank: bool,
    /// Always `false`: no submission automation exists.
    pub submission_automation: bool,
    /// Always `true`: comparisons are reference-only.
    pub reference_only: bool,
    /// The reference-only caveats attached to the entry.
    pub caveats: Vec<String>,
    /// The accepted redirect target, when one was supplied and passed the guard.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub redirect_target: Option<String>,
}

/// `content.leaderboard_snapshot` output.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct LeaderboardSnapshotOut {
    /// The evidence ledger document id.
    pub document_id: String,
    /// The ledger document version after the snapshot.
    pub version: i64,
    /// `true` when the same CSV bytes were already recorded and nothing was written.
    pub idempotent_replay: bool,
    /// The recorded leaderboard entry.
    pub entry: LeaderboardEntry,
}

fn validate_allowlist(entries: &[String]) -> Result<Vec<String>, ActionError> {
    let mut hosts = Vec::with_capacity(entries.len());
    for (index, entry) in entries.iter().enumerate() {
        let trimmed = entry.trim();
        if trimmed.is_empty() || trimmed.contains('*') || trimmed.chars().any(char::is_whitespace) {
            return Err(invalid(
                &format!("source_allowlist[{index}]"),
                "invalid_allowlist",
                "an allowlist names concrete hosts, never a wildcard or an empty entry",
            ));
        }
        let host = if trimmed.contains("://") {
            reqwest::Url::parse(trimmed)
                .ok()
                .and_then(|url| url.host_str().map(str::to_owned))
        } else if trimmed.contains('/') || trimmed.contains('?') || trimmed.contains('#') {
            None
        } else {
            reqwest::Url::parse(&format!("https://{trimmed}"))
                .ok()
                .and_then(|url| url.host_str().map(str::to_owned))
        };
        let host = host
            .map(|host| {
                host.trim_start_matches('[')
                    .trim_end_matches(']')
                    .to_ascii_lowercase()
            })
            .filter(|host| !host.is_empty())
            .ok_or_else(|| {
                invalid(
                    &format!("source_allowlist[{index}]"),
                    "invalid_allowlist",
                    format!("{entry:?} does not name a concrete host"),
                )
            })?;
        if !hosts.contains(&host) {
            hosts.push(host);
        }
    }
    Ok(hosts)
}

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
                Some("loopback")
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
            let first = v6.segments()[0];
            if v6.is_loopback() {
                Some("loopback")
            } else if v6.is_unspecified() {
                Some("unspecified")
            } else if v6.is_multicast() {
                Some("multicast")
            } else if (first & 0xfe00) == 0xfc00 || (first & 0xffc0) == 0xfe80 {
                Some("private/link-local")
            } else {
                None
            }
        }
    }
}

fn host_refusal(host: &str) -> Option<&'static str> {
    if host == "localhost" || host.ends_with(".localhost") {
        return Some("localhost");
    }
    if host == "local" || host.ends_with(".local") {
        return Some("local hostname");
    }
    if host == "internal" || host.ends_with(".internal") {
        return Some("internal hostname");
    }
    let bare = host.trim_start_matches('[').trim_end_matches(']');
    if let Ok(address) = bare.parse::<IpAddr>() {
        return address_refusal(address);
    }
    None
}

fn validate_source_url(
    field: &str,
    raw: &str,
    allowlist: Option<&[String]>,
    redirect: bool,
) -> Result<(), ActionError> {
    let invalid_code = if redirect {
        "disallowed_redirect_target"
    } else {
        "invalid_source_url"
    };
    let refused_code = if redirect {
        "disallowed_redirect_target"
    } else {
        "source_target_refused"
    };
    let parsed = reqwest::Url::parse(raw).map_err(|error| {
        invalid(
            field,
            invalid_code,
            format!("the pinned leaderboard URL is not a valid URL: {error}"),
        )
    })?;
    if parsed.scheme() != "https" {
        return Err(invalid(
            field,
            refused_code,
            "the pinned leaderboard URL must use https",
        ));
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(invalid(
            field,
            invalid_code,
            "the URL must not carry credentials",
        ));
    }
    let host = parsed
        .host_str()
        .unwrap_or_default()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .to_ascii_lowercase();
    if host.is_empty() {
        return Err(invalid(field, invalid_code, "the URL names no host"));
    }
    if let Some(reason) = host_refusal(&host) {
        return Err(invalid(
            field,
            refused_code,
            format!("the URL target {host:?} is refused as a {reason} address"),
        ));
    }
    if let Some(hosts) = allowlist
        && !hosts.contains(&host)
    {
        return Err(invalid(
            field,
            if redirect {
                "disallowed_redirect_target"
            } else {
                "source_not_allowlisted"
            },
            format!("host {host:?} is not in the source allowlist"),
        ));
    }
    Ok(())
}

fn normalise_hidden_policy(field: &str, values: &[String]) -> Result<Vec<String>, ActionError> {
    let mut out: Vec<String> = Vec::new();
    for (index, value) in values.iter().enumerate() {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            return Err(invalid(
                &format!("{field}[{index}]"),
                "required",
                "a hidden-row policy entry must not be empty",
            ));
        }
        if !out.iter().any(|existing| existing.as_str() == trimmed) {
            out.push(trimmed.to_owned());
        }
    }
    if out.is_empty() {
        return Err(invalid(
            field,
            "required",
            "at least one hidden-row policy entry is required",
        ));
    }
    Ok(out)
}

async fn load_csv_document(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<String, ActionError> {
    let record = store::document::get_document_tx(&mut *conn, tenant, id)
        .await
        .map_err(|error| crate::documents::document_error(error, LEADERBOARD_ACTION))?
        .ok_or_else(|| ActionError::resource_not_found("such document"))?;
    if record.status != "active" {
        return Err(invalid(
            "document_id",
            "not_active",
            "the CSV document is not active",
        ));
    }
    let body_bytes = record.body.as_ref().map(|body| body.as_bytes().to_vec());
    let bytes = if let Some(body) = body_bytes {
        body
    } else if record.object_key.is_some() {
        crate::documents::actions::fetch_bytes(&mut *conn, tenant, id, LEADERBOARD_ACTION)
            .await?
            .bytes
    } else {
        return Err(invalid(
            "document_id",
            "no_csv_content",
            "the document carries neither a text body nor stored bytes",
        ));
    };
    String::from_utf8(bytes).map_err(|_| {
        invalid(
            "document_id",
            "invalid_utf8",
            "the CSV document is not valid UTF-8",
        )
    })
}

fn parse_csv_rows(text: &str) -> Result<Vec<Vec<String>>, String> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if in_quotes {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    in_quotes = false;
                }
            } else {
                field.push(ch);
            }
            continue;
        }
        match ch {
            '"' if field.is_empty() => in_quotes = true,
            ',' => row.push(std::mem::take(&mut field)),
            '\r' => {
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
                row.push(std::mem::take(&mut field));
                push_csv_row(&mut rows, &mut row);
            }
            '\n' => {
                row.push(std::mem::take(&mut field));
                push_csv_row(&mut rows, &mut row);
            }
            other => field.push(other),
        }
    }
    if in_quotes {
        return Err("unterminated quoted field".to_owned());
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        push_csv_row(&mut rows, &mut row);
    }
    Ok(rows)
}

fn push_csv_row(rows: &mut Vec<Vec<String>>, row: &mut Vec<String>) {
    let is_blank = row.iter().all(|cell| cell.trim().is_empty());
    if !is_blank && !row.is_empty() {
        rows.push(std::mem::take(row));
    } else {
        row.clear();
    }
}

fn normalise_header(raw: &str) -> String {
    raw.trim()
        .to_ascii_lowercase()
        .chars()
        .map(|ch| {
            if ch == '-' || ch.is_whitespace() {
                '_'
            } else {
                ch
            }
        })
        .collect()
}

fn find_column(headers: &[String], candidates: &[&str]) -> Option<usize> {
    candidates
        .iter()
        .find_map(|candidate| headers.iter().position(|header| header == candidate))
}

fn find_score_column(headers: &[String]) -> Option<usize> {
    find_column(
        headers,
        &[
            "score",
            "value",
            "metric",
            "accuracy",
            "pass_rate",
            "pass_at_1",
            "resolved_rate",
            "result",
        ],
    )
    .or_else(|| {
        headers.iter().position(|header| {
            header.contains("score")
                || header.contains("accuracy")
                || header.contains("pass_rate")
                || header.contains("value")
                || header.ends_with("_rate")
        })
    })
}

fn truthy_cell(raw: &str, field: &str, row_number: usize) -> Result<bool, ActionError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "y" | "hidden" | "excluded" => Ok(true),
        "" | "false" | "0" | "no" | "n" | "visible" | "shown" => Ok(false),
        other => Err(invalid(
            field,
            "invalid_leaderboard_csv",
            format!("row {row_number} has an unrecognised hidden marker {other:?}"),
        )),
    }
}

fn parse_rank(raw: &str) -> Option<i64> {
    let trimmed = raw.trim().trim_start_matches('#').trim();
    if trimmed.is_empty() || trimmed == "-" || trimmed == "—" {
        return None;
    }
    let digits: String = trimmed
        .chars()
        .take_while(|ch| ch.is_ascii_digit())
        .collect();
    if digits.is_empty() {
        return None;
    }
    digits.parse::<i64>().ok()
}

fn median(mut scores: Vec<f64>) -> Option<f64> {
    if scores.is_empty() {
        return None;
    }
    scores.sort_unstable_by(|a, b| a.total_cmp(b));
    let mid = scores.len() / 2;
    if scores.len() % 2 == 1 {
        Some(scores[mid])
    } else {
        Some((scores[mid - 1] + scores[mid]) / 2.0)
    }
}

struct ParsedLeaderboard {
    total_count: u64,
    visible_count: u64,
    hidden_count: u64,
    visible_median: Option<f64>,
    rank_context: RankContext,
}

fn parse_leaderboard_csv(text: &str, field: &str) -> Result<ParsedLeaderboard, ActionError> {
    let rows = parse_csv_rows(text).map_err(|detail| {
        invalid(
            field,
            "invalid_leaderboard_csv",
            format!("the leaderboard CSV could not be parsed: {detail}"),
        )
    })?;
    let mut rows_iter = rows
        .into_iter()
        .filter(|row| !row.iter().all(|cell| cell.trim().is_empty()));
    let header_row = rows_iter.next().ok_or_else(|| {
        invalid(
            field,
            "invalid_leaderboard_csv",
            "the leaderboard CSV has no header row",
        )
    })?;
    let headers: Vec<String> = header_row
        .iter()
        .map(|cell| normalise_header(cell))
        .collect();
    let score_index = find_score_column(&headers).ok_or_else(|| {
        invalid(
            field,
            "invalid_leaderboard_csv",
            "the leaderboard CSV has no score column (expected score, value, metric, accuracy or pass_rate); open question: this record shape is not a supported leaderboard table",
        )
    })?;
    let rank_index = find_column(&headers, &["rank", "position", "place", "#"])
        .or_else(|| headers.iter().position(|header| header.contains("rank")));
    let label_index = find_column(
        &headers,
        &["model", "name", "system", "label", "submission"],
    )
    .or_else(|| {
        headers
            .iter()
            .position(|header| header.contains("model") || header == "system_name")
    });
    let hidden_index = find_column(&headers, &["hidden", "is_hidden", "hidden_row", "excluded"]);
    let visible_index = find_column(&headers, &["visible", "is_visible"]);
    let rank_column_present = rank_index.is_some();

    let mut total_count: u64 = 0;
    let mut hidden_count: u64 = 0;
    let mut visible_rows: Vec<LeaderboardRow> = Vec::new();
    let mut visible_scores: Vec<f64> = Vec::new();
    let mut visible_rank_min: Option<i64> = None;
    let mut visible_rank_max: Option<i64> = None;

    for (data_index, row) in rows_iter.enumerate() {
        let row_number = data_index + 2;
        if row.len() != headers.len() {
            return Err(invalid(
                field,
                "invalid_leaderboard_csv",
                format!(
                    "row {row_number} has {} columns but the header has {}",
                    row.len(),
                    headers.len()
                ),
            ));
        }
        total_count += 1;
        let score_raw = row[score_index].trim();
        let score = score_raw.parse::<f64>().map_err(|_| {
            invalid(
                field,
                "invalid_leaderboard_csv",
                format!("row {row_number} score {score_raw:?} is not a number"),
            )
        })?;
        if !score.is_finite() {
            return Err(invalid(
                field,
                "invalid_leaderboard_csv",
                format!("row {row_number} score {score_raw:?} is not finite"),
            ));
        }
        let mut hidden = false;
        if let Some(index) = hidden_index {
            hidden = truthy_cell(&row[index], field, row_number)?;
        }
        if let Some(index) = visible_index
            && !truthy_cell(&row[index], field, row_number)?
        {
            hidden = true;
        }
        if hidden {
            hidden_count += 1;
            continue;
        }
        let label = label_index
            .map(|index| row[index].trim().to_owned())
            .unwrap_or_else(|| format!("row-{}", data_index + 1));
        let rank = rank_index.and_then(|index| parse_rank(&row[index]));
        if let Some(value) = rank {
            visible_rank_min = Some(visible_rank_min.map_or(value, |current| current.min(value)));
            visible_rank_max = Some(visible_rank_max.map_or(value, |current| current.max(value)));
        }
        visible_scores.push(score);
        visible_rows.push(LeaderboardRow { label, rank, score });
    }

    let visible_count = u64::try_from(visible_rows.len()).unwrap_or(u64::MAX);
    let visible_median = median(visible_scores);
    Ok(ParsedLeaderboard {
        total_count,
        visible_count,
        hidden_count,
        visible_median,
        rank_context: RankContext {
            rank_column_present,
            visible_rank_min,
            visible_rank_max,
            visible: visible_rows,
        },
    })
}

fn extract_ledger(meta: &Value, field: &str) -> Result<Value, ActionError> {
    let map = meta.as_object().ok_or_else(|| {
        invalid(
            field,
            "invalid_value",
            "the document meta must be an object",
        )
    })?;
    let ledger = map.get(EVIDENCE_LEDGER_KEY).cloned().ok_or_else(|| {
        invalid(
            field,
            "not_an_evidence_ledger",
            format!("the document meta carries no `{EVIDENCE_LEDGER_KEY}`"),
        )
    })?;
    let object = ledger.as_object().ok_or_else(|| {
        invalid(
            field,
            "not_an_evidence_ledger",
            "the evidence ledger must be an object",
        )
    })?;
    let schema = object
        .get("schema")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if schema != EVIDENCE_LEDGER_SCHEMA {
        return Err(invalid(
            field,
            "not_an_evidence_ledger",
            format!("the document carries schema {schema:?}, expected {EVIDENCE_LEDGER_SCHEMA:?}"),
        ));
    }
    Ok(ledger)
}

fn find_existing_leaderboard(
    ledger: &Value,
    csv_sha256: &str,
) -> Result<Option<LeaderboardEntry>, ActionError> {
    let Some(entries) = ledger.get("leaderboards") else {
        return Ok(None);
    };
    let Some(array) = entries.as_array() else {
        return Err(invalid(
            "ledger_document_id",
            "invalid_evidence_ledger",
            "the ledger's `leaderboards` member must be an array",
        ));
    };
    for item in array {
        if item.get("csv_sha256").and_then(Value::as_str) == Some(csv_sha256) {
            let entry =
                serde_json::from_value::<LeaderboardEntry>(item.clone()).map_err(|error| {
                    ActionError::new(
                        500,
                        "internal",
                        format!("the existing leaderboard entry does not parse: {error}"),
                    )
                })?;
            return Ok(Some(entry));
        }
    }
    Ok(None)
}

fn append_leaderboard(
    ledger: &mut Value,
    entry: &LeaderboardEntry,
    field: &str,
) -> Result<(), ActionError> {
    let object = ledger.as_object_mut().ok_or_else(|| {
        invalid(
            field,
            "invalid_evidence_ledger",
            "the evidence ledger must be an object",
        )
    })?;
    if !object.contains_key("leaderboards") {
        object.insert("leaderboards".to_owned(), Value::Array(Vec::new()));
    }
    let array = object
        .get_mut("leaderboards")
        .and_then(Value::as_array_mut)
        .ok_or_else(|| {
            invalid(
                field,
                "invalid_evidence_ledger",
                "the ledger's `leaderboards` member must be an array",
            )
        })?;
    let value = serde_json::to_value(entry).map_err(|_| ActionError::internal())?;
    array.push(value);
    Ok(())
}

fn new_ledger_document(tenant: &str) -> Value {
    json!({
        "schema": EVIDENCE_LEDGER_SCHEMA,
        "tenant": tenant,
        "sources": [],
        "claims": [],
        "decisions": [],
        "benchmarks": [],
        "leaderboards": [],
        "open_questions": [],
        "audit_trace": [],
    })
}

async fn tenant_slug_tx(conn: &mut PgConnection, tenant: TenantId) -> Result<String, ActionError> {
    store::tenants::slug_by_id_tx(&mut *conn, tenant.as_uuid())
        .await
        .map_err(|error| {
            tracing::error!(%error, "content: read the tenant slug");
            ActionError::internal()
        })?
        .ok_or_else(ActionError::internal)
}

fn leaderboard_ledger_document_id(tenant: TenantId, csv_sha256: &str) -> Uuid {
    let name = format!("conveyor:content.leaderboard_snapshot:{tenant}:{csv_sha256}");
    Uuid::new_v5(&Uuid::NAMESPACE_URL, name.as_bytes())
}

fn version_i64(version: conveyor_domain::Version) -> i64 {
    i64::try_from(version.get()).unwrap_or(i64::MAX)
}

/// Pin one leaderboard CSV snapshot into the tenant's evidence ledger.
#[crate::action(
    name = "content.leaderboard_snapshot",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn content_leaderboard_snapshot(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: LeaderboardSnapshotIn,
) -> Result<HandlerOutput<LeaderboardSnapshotOut>, ActionError> {
    let (csv_text, csv_field) = match (&input.csv, input.document_id) {
        (Some(csv), None) => (csv.clone(), "csv"),
        (None, Some(id)) => (
            load_csv_document(&mut *tx, ctx.tenant, id).await?,
            "document_id",
        ),
        (Some(_), Some(_)) => {
            return Err(invalid(
                "csv",
                "invalid_value",
                "provide exactly one of `csv` or `document_id`",
            ));
        }
        (None, None) => {
            return Err(invalid(
                "csv",
                "required",
                "provide CSV text in `csv` or an existing `document_id`",
            ));
        }
    };
    if csv_text.trim().is_empty() {
        return Err(invalid(
            csv_field,
            "required",
            "the leaderboard CSV is empty",
        ));
    }
    let source_url = clean_required("source_url", &input.source_url)?;
    let revision = clean_required("revision", &input.revision)?;
    let hidden_policy = normalise_hidden_policy("hidden_policy", &input.hidden_policy)?;
    let allowlist = match &input.source_allowlist {
        Some(entries) => Some(validate_allowlist(entries)?),
        None => None,
    };
    validate_source_url("source_url", &source_url, allowlist.as_deref(), false)?;
    let redirect_target = match &input.redirect_target {
        Some(raw) => {
            let trimmed = clean_required("redirect_target", raw)?;
            validate_source_url("redirect_target", &trimmed, allowlist.as_deref(), true)?;
            Some(trimmed)
        }
        None => None,
    };
    let retrieved_at = match &input.retrieved_at {
        Some(raw) => {
            let trimmed = clean_required("retrieved_at", raw)?;
            chrono::DateTime::parse_from_rfc3339(&trimmed).map_err(|error| {
                invalid(
                    "retrieved_at",
                    "invalid_value",
                    format!("retrieved_at must be RFC 3339: {error}"),
                )
            })?;
            trimmed
        }
        None => Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true),
    };

    let csv_sha256 = hex(&Sha256::digest(csv_text.as_bytes()));
    let parsed = parse_leaderboard_csv(&csv_text, csv_field)?;
    let entry_id = format!("leaderboard-{}", &csv_sha256[..16]);
    let entry = LeaderboardEntry {
        id: entry_id,
        source_url,
        revision: revision.clone(),
        retrieved_at,
        csv_sha256: csv_sha256.clone(),
        hidden_policy,
        total_count: parsed.total_count,
        visible_count: parsed.visible_count,
        hidden_count: parsed.hidden_count,
        visible_median: parsed.visible_median,
        rank_context: parsed.rank_context,
        official_rank: false,
        submission_automation: false,
        reference_only: true,
        caveats: vec![
            REFERENCE_ONLY_CAVEAT.to_owned(),
            "official_rank is false: the snapshot records source facts only and never assigns an official leaderboard rank".to_owned(),
            NO_SUBMISSION_CAVEAT.to_owned(),
        ],
        redirect_target,
    };
    let actor = recorded_actor(ctx.actor_id);
    let tenant_slug = tenant_slug_tx(&mut *tx, ctx.tenant).await?;

    if let Some(book_id) = input.ledger_document_id {
        let current = store::document::get_document_tx(&mut *tx, ctx.tenant, book_id)
            .await
            .map_err(|error| crate::documents::document_error(error, LEADERBOARD_ACTION))?
            .ok_or_else(|| ActionError::resource_not_found("such document"))?;
        if current.status != "active" {
            return Err(invalid(
                "ledger_document_id",
                "not_active",
                "the evidence ledger document is not active",
            ));
        }
        let document_id = current.id;
        let expected_version = current.version;
        let mut meta = current.meta.clone();
        let mut ledger = extract_ledger(&meta, "ledger_document_id")?;
        if let Some(existing) = find_existing_leaderboard(&ledger, &csv_sha256)? {
            return Ok(HandlerOutput::ok(LeaderboardSnapshotOut {
                document_id: document_id.to_string(),
                version: version_i64(expected_version),
                idempotent_replay: true,
                entry: existing,
            }));
        }
        if let Some(object) = ledger.as_object_mut() {
            object.insert("tenant".to_owned(), json!(tenant_slug));
        }
        append_leaderboard(&mut ledger, &entry, "ledger_document_id")?;
        let body = serde_json::to_string(&ledger).map_err(|_| ActionError::internal())?;
        let content_hash = hex(&Sha256::digest(body.as_bytes()));
        let meta_map = meta.as_object_mut().ok_or_else(|| {
            invalid(
                "ledger_document_id",
                "invalid_value",
                "the ledger document meta must be an object",
            )
        })?;
        meta_map.insert(EVIDENCE_LEDGER_KEY.to_owned(), ledger);
        meta_map.insert("content_type".to_owned(), json!("application/json"));
        meta_map.insert("schema".to_owned(), json!(EVIDENCE_LEDGER_SCHEMA));
        meta_map.insert("format".to_owned(), json!(EVIDENCE_LEDGER_SCHEMA));
        meta_map.insert("sha256".to_owned(), json!(content_hash.clone()));
        meta_map.insert("size_bytes".to_owned(), json!(body.len() as i64));
        meta_map.insert("content_hash".to_owned(), json!(content_hash.clone()));
        let patch = DocumentPatch {
            title: None,
            meta: Some(meta),
            body: Some(body),
            content_hash: Some(content_hash),
            card_id: None,
            publishable: None,
            category: None,
            unit: None,
            status: None,
            updated_by: actor,
        };
        let updated = store::document::update_document_revisioned_tx(
            &mut *tx,
            ctx.tenant,
            document_id,
            expected_version,
            &patch,
            "leaderboard_snapshot",
            actor,
        )
        .await
        .map_err(|error| crate::documents::document_error(error, LEADERBOARD_ACTION))?;
        crate::documents::emit_document_event(
            &mut *tx,
            &ctx,
            crate::documents::DOCUMENT_UPDATED,
            updated.id,
            json!({
                "id": updated.id,
                "version": updated.version.get(),
                "leaderboard_entry": entry.id.clone(),
            }),
        )
        .await?;
        return Ok(HandlerOutput::ok(LeaderboardSnapshotOut {
            document_id: updated.id.to_string(),
            version: version_i64(updated.version),
            idempotent_replay: false,
            entry,
        }));
    }

    let document_id = leaderboard_ledger_document_id(ctx.tenant, &csv_sha256);
    if let Some(existing) = store::document::get_document_tx(&mut *tx, ctx.tenant, document_id)
        .await
        .map_err(|error| crate::documents::document_error(error, LEADERBOARD_ACTION))?
    {
        let ledger = extract_ledger(&existing.meta, "evidence_ledger")?;
        if let Some(found) = find_existing_leaderboard(&ledger, &csv_sha256)? {
            return Ok(HandlerOutput::ok(LeaderboardSnapshotOut {
                document_id: existing.id.to_string(),
                version: version_i64(existing.version),
                idempotent_replay: true,
                entry: found,
            }));
        }
        return Err(ActionError::new(
            409,
            "conflict",
            "a ledger document exists for this CSV bytes hash without a matching leaderboard entry",
        ));
    }

    let mut ledger = new_ledger_document(&tenant_slug);
    append_leaderboard(&mut ledger, &entry, "evidence_ledger")?;
    let body = serde_json::to_string(&ledger).map_err(|_| ActionError::internal())?;
    let content_hash = hex(&Sha256::digest(body.as_bytes()));
    let size_bytes = body.len() as i64;
    let meta = json!({
        "content_type": "application/json",
        "schema": EVIDENCE_LEDGER_SCHEMA,
        "format": EVIDENCE_LEDGER_SCHEMA,
        "sha256": content_hash.clone(),
        "content_hash": content_hash.clone(),
        "size_bytes": size_bytes,
        "evidence_ledger": ledger,
    });
    let created = store::document::create_document_tx(
        &mut *tx,
        ctx.tenant,
        &NewDocument {
            id: document_id,
            project_id: None,
            card_id: None,
            parent_document_id: None,
            kind: "document".to_owned(),
            title: format!("Content evidence ledger ({revision})"),
            status: "active".to_owned(),
            object_key: None,
            content_hash: Some(content_hash),
            body: Some(body),
            external_ref: None,
            meta,
            publishable: false,
            category: None,
            unit: None,
            created_by: actor,
            updated_by: actor,
        },
    )
    .await
    .map_err(|error| crate::documents::document_error(error, LEADERBOARD_ACTION))?;
    store::document::write_document_revision_tx(&mut *tx, ctx.tenant, &created, "created", actor)
        .await
        .map_err(|error| crate::documents::document_error(error, LEADERBOARD_ACTION))?;
    crate::documents::emit_document_event(
        &mut *tx,
        &ctx,
        crate::documents::DOCUMENT_CREATED,
        created.id,
        json!({
            "id": created.id,
            "version": created.version.get(),
            "leaderboard_entry": entry.id.clone(),
        }),
    )
    .await?;
    Ok(HandlerOutput::created(LeaderboardSnapshotOut {
        document_id: created.id.to_string(),
        version: version_i64(created.version),
        idempotent_replay: false,
        entry,
    }))
}
