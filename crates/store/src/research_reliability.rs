//! R20-L of the research capability (`docs/plans/research-capability/PLAN.md` § R20-L; S12 of
//! the session-8 source-delta register; tracking issue #3423): inter-rater reliability over
//! blinded screening decisions and appraisal draft judgements.
//!
//! The module computes deterministic agreement statistics over rating tables — item ->
//! rater -> category — and never returns a rater identity: the report carries only counts and
//! coefficients, so a blinded screening is not de-blinded by a reliability read.
//!
//! * `agreement_rate` — the share of items (>= 2 ratings) on which every rater agrees;
//! * `cohen_kappa` — the mean pairwise Cohen's kappa over the rater pairs that rated at least
//!   one item together (undefined for a pair with no variation, skipped from the mean);
//! * `fleiss_kappa` — Fleiss' kappa over the items with >= 2 ratings (varying rater counts use
//!   the generalized P_i form);
//! * `icc_1_1` — the one-way random-effects ICC(1,1) over the ordinal coding of the categories
//!   (include/low/yes = 1, maybe/uncertain/moderate/unclear = 0.5, exclude/high/no = 0, or a
//!   numeric category) across the items every rater rated.
//!
//! The screening kind is refused (`Blinded`) until the protocol version's screening has
//! completed: no aggregate is released while the screening is blinded (R20-B).
//!
//! @verify=R20.12 Cohen's kappa, Fleiss' kappa, ICC(1,1) and the agreement rate are computed
//! over blinded screening decisions and appraisal drafts without returning reviewer identity;
//! a blinded screening is refused.

use std::collections::{BTreeMap, BTreeSet};

use conveyor_domain::TenantId;
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::research_screening::{ResearchScreeningStoreError, result_get_tx};

/// The closed `kind` vocabulary.
pub const RELIABILITY_KINDS: [&str; 2] = ["screening", "appraisal"];

/// Why a reliability read failed.
#[derive(Debug, thiserror::Error)]
pub enum ResearchReliabilityError {
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    /// No such row in this tenant.
    #[error("the {0} does not exist in this tenant")]
    NotFound(&'static str),
    /// The screening is still blinded: reliability is computed only after it completes.
    #[error(
        "screening_blinded: the screening has not completed; no aggregate is released while blinded"
    )]
    Blinded,
    /// The caller named a value the reliability model refuses.
    #[error("research_reliability_invalid: {0}")]
    Invalid(&'static str),
}

/// Item -> rater -> category ratings.
type Ratings = BTreeMap<String, BTreeMap<String, String>>;

/// The reliability coefficients computed from one ratings table.
#[derive(Clone, Debug, Default)]
pub struct ReliabilitySummary {
    /// Items with at least two ratings.
    pub items: i64,
    /// Distinct raters across the ratings.
    pub raters: i64,
    /// Rater pairs that rated at least one item together.
    pub pair_count: i64,
    /// Share of items on which every rater agrees (0..=1), when at least one item is rated
    /// twice.
    pub agreement_rate: Option<f64>,
    /// Mean pairwise Cohen's kappa, when at least one pair had variation.
    pub cohen_kappa: Option<f64>,
    /// Fleiss' kappa over the items with >= 2 ratings.
    pub fleiss_kappa: Option<f64>,
    /// One-way random-effects ICC(1,1) over the ordinal coding, when defined.
    pub icc_1_1: Option<f64>,
}

/// The report returned by [`reliability_compute_tx`] (no rater identity).
#[derive(Clone, Debug)]
pub struct ReliabilityReport {
    /// `screening | appraisal`.
    pub kind: String,
    /// The protocol version whose ratings were read.
    pub protocol_version_id: Uuid,
    /// The stage filter, when one was named.
    pub stage: Option<String>,
    /// Items with at least two ratings.
    pub items: i64,
    /// Distinct raters across the ratings.
    pub raters: i64,
    /// Rater pairs that rated at least one item together.
    pub pair_count: i64,
    /// Share of items on which every rater agrees.
    pub agreement_rate: Option<f64>,
    /// Mean pairwise Cohen's kappa.
    pub cohen_kappa: Option<f64>,
    /// Fleiss' kappa.
    pub fleiss_kappa: Option<f64>,
    /// One-way random-effects ICC(1,1).
    pub icc_1_1: Option<f64>,
}

fn round4(value: f64) -> f64 {
    (value * 10_000.0).round() / 10_000.0
}

/// The share of items (each with >= 2 ratings) on which every rater agrees.
pub fn agreement_rate(items: &[Vec<String>]) -> Option<f64> {
    let rated: Vec<&Vec<String>> = items.iter().filter(|row| row.len() >= 2).collect();
    if rated.is_empty() {
        return None;
    }
    let agreed = rated
        .iter()
        .filter(|row| row.iter().all(|category| Some(category) == row.first()))
        .count();
    Some(round4(agreed as f64 / rated.len() as f64))
}

/// Cohen's kappa over one rater pair's matched categories.
pub fn cohen_kappa(pairs: &[(String, String)]) -> Option<f64> {
    if pairs.is_empty() {
        return None;
    }
    let n = pairs.len() as f64;
    let mut counts: BTreeMap<&str, (f64, f64)> = BTreeMap::new();
    let mut agree = 0.0;
    for (first, second) in pairs {
        if first == second {
            agree += 1.0;
        }
        counts.entry(first.as_str()).or_insert((0.0, 0.0)).0 += 1.0;
        counts.entry(second.as_str()).or_insert((0.0, 0.0)).1 += 1.0;
    }
    let observed = agree / n;
    let expected: f64 = counts
        .values()
        .map(|(first, second)| (first / n) * (second / n))
        .sum();
    if (1.0 - expected).abs() < 1e-12 {
        return None;
    }
    Some(round4((observed - expected) / (1.0 - expected)))
}

/// Fleiss' kappa over items with at least two ratings (the generalized form for varying
/// rater counts per item).
pub fn fleiss_kappa(items: &[Vec<String>]) -> Option<f64> {
    let rated: Vec<&Vec<String>> = items.iter().filter(|row| row.len() >= 2).collect();
    if rated.is_empty() {
        return None;
    }
    let mut totals: BTreeMap<&str, f64> = BTreeMap::new();
    let mut p_sum = 0.0;
    let mut total_ratings = 0.0;
    for ratings in &rated {
        let m = ratings.len() as f64;
        total_ratings += m;
        let mut counts: BTreeMap<&str, f64> = BTreeMap::new();
        for rating in ratings.iter() {
            *counts.entry(rating.as_str()).or_insert(0.0) += 1.0;
            *totals.entry(rating.as_str()).or_insert(0.0) += 1.0;
        }
        let squares: f64 = counts.values().map(|count| count * count).sum();
        p_sum += (squares - m) / (m * (m - 1.0));
    }
    let p_bar = p_sum / rated.len() as f64;
    let p_e: f64 = totals
        .values()
        .map(|total| (total / total_ratings).powi(2))
        .sum();
    if (1.0 - p_e).abs() < 1e-12 {
        return None;
    }
    Some(round4((p_bar - p_e) / (1.0 - p_e)))
}

/// One-way random-effects ICC(1,1) over a balanced rows-by-raters numeric matrix (at least two
/// rows and two raters).
pub fn icc_1_1(rows: &[Vec<f64>]) -> Option<f64> {
    if rows.len() < 2 {
        return None;
    }
    let n_raters = rows[0].len();
    if n_raters < 2 || rows.iter().any(|row| row.len() != n_raters) {
        return None;
    }
    let k = rows.len() as f64;
    let n = n_raters as f64;
    let grand: f64 = rows.iter().flat_map(|row| row.iter()).sum::<f64>() / (k * n);
    let mut ss_between = 0.0;
    let mut ss_within = 0.0;
    for row in rows {
        let mean = row.iter().sum::<f64>() / n;
        ss_between += n * (mean - grand).powi(2);
        ss_within += row.iter().map(|value| (value - mean).powi(2)).sum::<f64>();
    }
    let ms_between = ss_between / (k - 1.0);
    let ms_within = ss_within / (k * (n - 1.0));
    let denominator = ms_between + (n - 1.0) * ms_within;
    if denominator.abs() < 1e-12 {
        return None;
    }
    Some(round4((ms_between - ms_within) / denominator))
}

/// The ordinal coding of a category for ICC(1,1): agreement levels and the common appraisal
/// grades map to 1 / 0.5 / 0; any numeric category parses as itself; anything else is not
/// coded (the item is skipped from the ICC rows).
fn ordinal_category(category: &str) -> Option<f64> {
    match category.trim().to_ascii_lowercase().as_str() {
        "include" | "low" | "yes" => Some(1.0),
        "maybe" | "uncertain" | "moderate" | "unclear" | "partial" | "some_concerns" => Some(0.5),
        "exclude" | "high" | "no" => Some(0.0),
        other => other.parse::<f64>().ok(),
    }
}

/// Compute every reliability coefficient from the item -> rater -> category ratings.
pub fn compute_summary(ratings: &Ratings) -> ReliabilitySummary {
    let items: Vec<&BTreeMap<String, String>> =
        ratings.values().filter(|row| row.len() >= 2).collect();
    let mut rater_set: BTreeSet<&str> = BTreeSet::new();
    for row in ratings.values() {
        for rater in row.keys() {
            rater_set.insert(rater.as_str());
        }
    }
    let raters: Vec<&str> = rater_set.into_iter().collect();

    let rated: Vec<Vec<String>> = items
        .iter()
        .map(|row| row.values().cloned().collect())
        .collect();

    let mut pair_count = 0i64;
    let mut pair_kappas: Vec<f64> = Vec::new();
    for first in 0..raters.len() {
        for second in (first + 1)..raters.len() {
            let pairs: Vec<(String, String)> = ratings
                .values()
                .filter_map(|row| {
                    let a = row.get(raters[first])?;
                    let b = row.get(raters[second])?;
                    Some((a.clone(), b.clone()))
                })
                .collect();
            if pairs.is_empty() {
                continue;
            }
            pair_count += 1;
            if let Some(kappa) = cohen_kappa(&pairs) {
                pair_kappas.push(kappa);
            }
        }
    }
    let cohen_kappa = if pair_kappas.is_empty() {
        None
    } else {
        Some(round4(
            pair_kappas.iter().sum::<f64>() / pair_kappas.len() as f64,
        ))
    };

    let mut icc_rows: Vec<Vec<f64>> = Vec::new();
    if raters.len() >= 2 {
        for row in &items {
            if row.len() != raters.len() {
                continue;
            }
            let mut coded = Vec::with_capacity(raters.len());
            let mut complete = true;
            for rater in &raters {
                match row
                    .get(*rater)
                    .and_then(|category| ordinal_category(category))
                {
                    Some(value) => coded.push(value),
                    None => {
                        complete = false;
                        break;
                    }
                }
            }
            if complete {
                icc_rows.push(coded);
            }
        }
    }

    ReliabilitySummary {
        items: items.len() as i64,
        raters: raters.len() as i64,
        pair_count,
        agreement_rate: agreement_rate(&rated),
        cohen_kappa,
        fleiss_kappa: fleiss_kappa(&rated),
        icc_1_1: icc_1_1(&icc_rows),
    }
}

/// Compute the inter-rater reliability of one protocol version's blinded screening decisions
/// (`kind = "screening"`) or appraisal draft judgements (`kind = "appraisal"`).
///
/// For `screening` the current (leaf) screening decision of every assignment is used as one
/// rating of the item `source:stage:round` by the reviewer seat; the screening must be
/// complete (otherwise `Blinded`). For `appraisal` every scalar field of each draft's
/// `judgements` object is one rating of the item `target_kind:target_id:framework.field` by
/// the drafting member. The report carries counts and coefficients only — never a rater
/// identity.
pub async fn reliability_compute_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protocol_version_id: Uuid,
    kind: &str,
    stage: Option<&str>,
) -> Result<ReliabilityReport, ResearchReliabilityError> {
    if !RELIABILITY_KINDS.contains(&kind) {
        return Err(ResearchReliabilityError::Invalid(
            "kind is screening or appraisal",
        ));
    }
    if let Some(stage) = stage
        && !matches!(stage, "title_abstract" | "full_text")
    {
        return Err(ResearchReliabilityError::Invalid(
            "stage is title_abstract or full_text",
        ));
    }
    let version_exists: Option<i32> = sqlx::query_scalar(
        "SELECT 1 FROM research_protocol_version WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(protocol_version_id)
    .fetch_optional(&mut *conn)
    .await?;
    if version_exists.is_none() {
        return Err(ResearchReliabilityError::NotFound(
            "research protocol version",
        ));
    }

    let mut ratings: Ratings = BTreeMap::new();
    if kind == "screening" {
        match result_get_tx(&mut *conn, tenant, protocol_version_id).await {
            Ok(Some(_)) => {}
            Ok(None) | Err(ResearchScreeningStoreError::NotFound(_)) => {
                return Err(ResearchReliabilityError::Blinded);
            }
            Err(ResearchScreeningStoreError::Database(error)) => {
                return Err(ResearchReliabilityError::Database(error));
            }
            Err(_) => {
                return Err(ResearchReliabilityError::Invalid(
                    "the screening result could not be read",
                ));
            }
        }
        let rows: Vec<(String, String, String)> = sqlx::query_as(
            "SELECT a.source_id::text || ':' || a.stage || ':' || a.round_number, \
                    a.reviewer_position_id::text, d.decision \
               FROM research_screening_assignment a \
               JOIN research_screening_decision d \
                 ON d.tenant_id = a.tenant_id AND d.assignment_id = a.id \
              WHERE a.tenant_id = $1 AND a.protocol_version_id = $2 \
                AND ($3::text IS NULL OR a.stage = $3) \
                AND NOT EXISTS ( \
                    SELECT 1 FROM research_screening_decision s \
                     WHERE s.tenant_id = d.tenant_id \
                       AND s.supersedes_decision_id = d.id)",
        )
        .bind(tenant.as_uuid())
        .bind(protocol_version_id)
        .bind(stage)
        .fetch_all(&mut *conn)
        .await?;
        for (item, rater, category) in rows {
            ratings.entry(item).or_default().insert(rater, category);
        }
    } else {
        let rows: Vec<(String, String, Value)> = sqlx::query_as(
            "SELECT target_kind || ':' || target_id::text || ':' || framework, \
                    COALESCE(created_by::text, created_by_kind), judgements \
               FROM research_appraisal_draft \
              WHERE tenant_id = $1 AND protocol_version_id = $2 \
              ORDER BY created_at, id",
        )
        .bind(tenant.as_uuid())
        .bind(protocol_version_id)
        .fetch_all(&mut *conn)
        .await?;
        for (item, rater, judgements) in rows {
            let Some(fields) = judgements.as_object() else {
                continue;
            };
            for (field, value) in fields {
                let category = match value {
                    Value::String(text) => Some(text.clone()),
                    Value::Number(number) => Some(number.to_string()),
                    Value::Bool(flag) => Some(flag.to_string()),
                    _ => None,
                };
                if let Some(category) = category {
                    ratings
                        .entry(format!("{item}.{field}"))
                        .or_default()
                        .insert(rater.clone(), category);
                }
            }
        }
    }

    let summary = compute_summary(&ratings);
    Ok(ReliabilityReport {
        kind: kind.to_owned(),
        protocol_version_id,
        stage: stage.map(str::to_owned),
        items: summary.items,
        raters: summary.raters,
        pair_count: summary.pair_count,
        agreement_rate: summary.agreement_rate,
        cohen_kappa: summary.cohen_kappa,
        fleiss_kappa: summary.fleiss_kappa,
        icc_1_1: summary.icc_1_1,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    #[test]
    fn agreement_rate_is_the_all_raters_agreement_share() {
        let items = vec![
            row(&["include", "include"]),
            row(&["include", "exclude"]),
            row(&["exclude", "exclude", "exclude"]),
            row(&["maybe"]),
        ];
        assert_eq!(agreement_rate(&items), Some(0.6667));
        assert_eq!(agreement_rate(&[]), None);
    }

    #[test]
    fn cohen_kappa_matches_the_two_rater_formula() {
        // 50 items: 20 (yes,yes), 5 (yes,no), 10 (no,yes), 15 (no,no).
        let mut pairs = Vec::new();
        for _ in 0..20 {
            pairs.push(("yes".to_owned(), "yes".to_owned()));
        }
        for _ in 0..5 {
            pairs.push(("yes".to_owned(), "no".to_owned()));
        }
        for _ in 0..10 {
            pairs.push(("no".to_owned(), "yes".to_owned()));
        }
        for _ in 0..15 {
            pairs.push(("no".to_owned(), "no".to_owned()));
        }
        assert_eq!(cohen_kappa(&pairs), Some(0.4));
        assert_eq!(
            cohen_kappa(&[("yes".to_owned(), "yes".to_owned())]),
            None,
            "no variation makes kappa undefined"
        );
    }

    #[test]
    fn fleiss_kappa_is_one_for_unanimous_items_and_negative_below_chance() {
        let unanimous = vec![
            row(&["include", "include", "include"]),
            row(&["exclude", "exclude", "exclude"]),
        ];
        assert_eq!(fleiss_kappa(&unanimous), Some(1.0));
        let discordant = vec![row(&["include", "exclude"]), row(&["exclude", "include"])];
        let kappa = fleiss_kappa(&discordant).expect("kappa");
        assert!(kappa < 0.0, "disagreement yields a negative kappa: {kappa}");
    }

    #[test]
    fn icc_1_1_is_one_for_identical_raters_and_none_for_constant_data() {
        let rows = vec![vec![1.0, 1.0], vec![0.5, 0.5], vec![0.0, 0.0]];
        assert_eq!(icc_1_1(&rows), Some(1.0));
        let constant = vec![vec![0.5, 0.5], vec![0.5, 0.5]];
        assert_eq!(icc_1_1(&constant), None);
        assert_eq!(icc_1_1(&[vec![1.0, 0.0]]), None);
    }

    #[test]
    fn summary_over_three_raters_reports_counts_without_identity() {
        let mut ratings: Ratings = BTreeMap::new();
        for (item, a, b, c) in [
            ("s1", "include", "include", "include"),
            ("s2", "include", "include", "exclude"),
            ("s3", "exclude", "exclude", "exclude"),
            ("s4", "maybe", "include", "include"),
        ] {
            let mut row = BTreeMap::new();
            row.insert("r1".to_owned(), a.to_owned());
            row.insert("r2".to_owned(), b.to_owned());
            row.insert("r3".to_owned(), c.to_owned());
            ratings.insert(item.to_owned(), row);
        }
        let summary = compute_summary(&ratings);
        assert_eq!(summary.items, 4);
        assert_eq!(summary.raters, 3);
        assert_eq!(summary.pair_count, 3);
        assert_eq!(summary.agreement_rate, Some(0.5));
        assert!(summary.cohen_kappa.is_some());
        assert!(summary.fleiss_kappa.is_some());
        assert!(summary.icc_1_1.is_some());
        let serialized = format!("{summary:?}");
        assert!(
            !serialized.contains("r1") && !serialized.contains("r2"),
            "the summary carries no rater identity"
        );
    }
}
