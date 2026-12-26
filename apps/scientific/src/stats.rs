//! The statistical core: meta-analysis, confidence intervals and trend detection.
//!
//! These are ports of the old service's `services/stats_service.py`, and the numbers must match
//! it to the rounding the old API applied (6 decimals for point estimates, 4 for heterogeneity,
//! 2 for elapsed milliseconds). The one deliberately non-identical part is the bootstrap
//! confidence interval: the old service drew from numpy's `default_rng(42)` and this draws from a
//! local SplitMix64, so two honest implementations of the same estimator differ in the third
//! decimal. `contract/tolerances.toml` declares that, and `tests/parity.rs` holds it to it.

use statrs::distribution::{ContinuousCDF, Normal, StudentsT};

/// Round to `places` decimals, half away from zero — Python's `round` on a float, which is what
/// the old API emitted.
fn round_to(value: f64, places: u32) -> f64 {
    if !value.is_finite() {
        return value;
    }
    let factor = 10f64.powi(places as i32);
    let scaled = value * factor;
    let rounded = if scaled >= 0.0 {
        (scaled + 0.5).floor()
    } else {
        (scaled - 0.5).ceil()
    };
    rounded / factor
}

pub fn round2(value: f64) -> f64 {
    round_to(value, 2)
}

pub fn round4(value: f64) -> f64 {
    round_to(value, 4)
}

pub fn round6(value: f64) -> f64 {
    round_to(value, 6)
}

fn normal() -> Normal {
    Normal::new(0.0, 1.0).expect("the standard normal is a valid distribution")
}

/// The two-sided critical value for a confidence level: `Φ⁻¹((1 + level) / 2)`.
pub fn z_critical(confidence_level: f64) -> f64 {
    normal().inverse_cdf((1.0 + confidence_level) / 2.0)
}

fn t_critical(confidence_level: f64, df: f64) -> f64 {
    StudentsT::new(0.0, 1.0, df)
        .expect("df > 0")
        .inverse_cdf((1.0 + confidence_level) / 2.0)
}

fn normal_cdf(z: f64) -> f64 {
    normal().cdf(z)
}

fn t_cdf(t: f64, df: f64) -> f64 {
    StudentsT::new(0.0, 1.0, df).expect("df > 0").cdf(t)
}

fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len() as f64
}

/// Sample standard deviation (`ddof = 1`).
fn sample_sd(values: &[f64]) -> f64 {
    let n = values.len() as f64;
    let m = mean(values);
    let sum_sq: f64 = values.iter().map(|v| (v - m) * (v - m)).sum();
    (sum_sq / (n - 1.0)).sqrt()
}

/// A linear-interpolated percentile, matching numpy's default (`np.percentile`).
fn percentile(values: &[f64], q: f64) -> f64 {
    let mut sorted = values.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).expect("finite inputs"));
    if sorted.len() == 1 {
        return sorted[0];
    }
    let rank = (sorted.len() as f64 - 1.0) * (q / 100.0);
    let lower = rank.floor() as usize;
    let upper = rank.ceil() as usize;
    if lower == upper {
        return sorted[lower];
    }
    let frac = rank - lower as f64;
    sorted[lower] * (1.0 - frac) + sorted[upper] * frac
}

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(|a, b| a.partial_cmp(b).expect("finite inputs"));
    let n = values.len();
    if n % 2 == 1 {
        values[n / 2]
    } else {
        (values[n / 2 - 1] + values[n / 2]) / 2.0
    }
}

/// One study in a meta-analysis.
#[derive(Debug, Clone, PartialEq)]
pub struct Study {
    pub effect_size: f64,
    pub standard_error: f64,
    pub sample_size: i64,
}

/// The pooled result, matching the old `MetaAnalysisResponse`.
#[derive(Debug, Clone, PartialEq)]
pub struct MetaAnalysis {
    pub pooled_effect: f64,
    pub pooled_se: f64,
    pub ci_lower: f64,
    pub ci_upper: f64,
    pub heterogeneity_q: f64,
    pub heterogeneity_i_squared: f64,
    pub study_weights: Vec<f64>,
}

/// Fixed or random effects, by inverse-variance weighting (DerSimonian-Laird for the random arm).
pub fn meta_analysis(
    studies: &[Study],
    random_effects: bool,
    confidence_level: f64,
) -> MetaAnalysis {
    let yi: Vec<f64> = studies.iter().map(|s| s.effect_size).collect();
    let wi: Vec<f64> = studies
        .iter()
        .map(|s| 1.0 / (s.standard_error * s.standard_error))
        .collect();
    let k = yi.len() as f64;

    let sum_w: f64 = wi.iter().sum();
    let sum_wy: f64 = wi.iter().zip(&yi).map(|(w, y)| w * y).sum();
    let pooled_fixed = sum_wy / sum_w;

    let q: f64 = wi
        .iter()
        .zip(&yi)
        .map(|(w, y)| w * (y - pooled_fixed) * (y - pooled_fixed))
        .sum();
    let i_squared = if q > 0.0 {
        ((q - (k - 1.0)) / q).max(0.0)
    } else {
        0.0
    };

    let (pooled, pooled_se, weights_out) = if random_effects {
        let sum_w_sq: f64 = wi.iter().map(|w| w * w).sum();
        let c = sum_w - sum_w_sq / sum_w;
        let tau2 = if c > 0.0 {
            ((q - (k - 1.0)) / c).max(0.0)
        } else {
            0.0
        };
        let wi_star: Vec<f64> = studies
            .iter()
            .map(|s| 1.0 / (s.standard_error * s.standard_error + tau2))
            .collect();
        let sum_star: f64 = wi_star.iter().sum();
        let pooled = wi_star.iter().zip(&yi).map(|(w, y)| w * y).sum::<f64>() / sum_star;
        (pooled, 1.0 / sum_star.sqrt(), wi_star)
    } else {
        (pooled_fixed, 1.0 / sum_w.sqrt(), wi.clone())
    };

    let z = z_critical(confidence_level);
    MetaAnalysis {
        pooled_effect: round6(pooled),
        pooled_se: round6(pooled_se),
        ci_lower: round6(pooled - z * pooled_se),
        ci_upper: round6(pooled + z * pooled_se),
        heterogeneity_q: round4(q),
        heterogeneity_i_squared: round4(i_squared),
        study_weights: weights_out.into_iter().map(round6).collect(),
    }
}

/// Which interval estimator a confidence-interval request asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntervalMethod {
    Bootstrap,
    Normal,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ConfidenceInterval {
    pub mean: f64,
    pub ci_lower: f64,
    pub ci_upper: f64,
    pub method: IntervalMethod,
}

/// A SplitMix64 stream. Seeded and local so a bootstrap is reproducible across runs; deliberately
/// not numpy's PCG64, and the tolerance list says so.
struct SplitMix64(u64);

impl SplitMix64 {
    fn new(seed: u64) -> Self {
        Self(seed)
    }

    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, bound: usize) -> usize {
        (self.next_u64() % bound as u64) as usize
    }
}

/// The contract's upper bound on `n_bootstrap` (`contract/openapi.lock.json`: 100…100 000).
///
/// The router validates the request against it, but this function is public and a direct caller is
/// not the router: without the clamp, `u32::MAX` would both size an allocation from an untrusted
/// number (a multi-gigabyte `Vec`, CodeQL alert on the PR) and spin 4.3 billion resamples. A bound
/// the contract already declares belongs in the code that does the work, not only in the layer that
/// parses the request.
pub const MAX_BOOTSTRAP: u32 = 100_000;

pub fn confidence_interval(
    values: &[f64],
    confidence_level: f64,
    method: IntervalMethod,
    n_bootstrap: u32,
) -> ConfidenceInterval {
    let m = mean(values);
    let (lower, upper) = match method {
        IntervalMethod::Bootstrap => {
            let n_bootstrap = n_bootstrap.min(MAX_BOOTSTRAP);
            let mut rng = SplitMix64::new(42);
            // Constant capacity, not a per-request one: the allocation is 800 KB whatever the
            // caller asked for, so the memory bound is a fact in the code rather than an argument
            // CodeQL has to follow through `min`. The clamp above still bounds the CPU.
            let mut boot = Vec::with_capacity(MAX_BOOTSTRAP as usize);
            for _ in 0..n_bootstrap {
                let mut total = 0.0;
                for _ in 0..values.len() {
                    total += values[rng.below(values.len())];
                }
                boot.push(total / values.len() as f64);
            }
            let alpha = 1.0 - confidence_level;
            (
                percentile(&boot, 100.0 * alpha / 2.0),
                percentile(&boot, 100.0 * (1.0 - alpha / 2.0)),
            )
        }
        IntervalMethod::Normal => {
            let n = values.len() as f64;
            let se = sample_sd(values) / n.sqrt();
            let t = t_critical(confidence_level, n - 1.0);
            (m - t * se, m + t * se)
        }
    };
    ConfidenceInterval {
        mean: round6(m),
        ci_lower: round6(lower),
        ci_upper: round6(upper),
        method,
    }
}

/// A point in a trend series.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimeSeriesPoint {
    pub timestamp: f64,
    pub value: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrendTest {
    MannKendall,
    LinearRegression,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Trend {
    pub trend: &'static str,
    pub p_value: f64,
    pub statistic: f64,
    pub slope: Option<f64>,
    pub intercept: Option<f64>,
}

/// Theil-Sen slope and Mann-Kendall S, exactly as the old `_mann_kendall` computes them.
fn mann_kendall(values: &[f64]) -> (f64, f64, f64, Option<f64>) {
    let n = values.len();
    let mut s: i64 = 0;
    let mut slopes = Vec::with_capacity(n * (n - 1) / 2);
    for i in 0..n.saturating_sub(1) {
        for j in (i + 1)..n {
            let diff = values[j] - values[i];
            if diff > 0.0 {
                s += 1;
            } else if diff < 0.0 {
                s -= 1;
            }
            slopes.push(diff / (j - i) as f64);
        }
    }

    let n_f = n as f64;
    let var_s = n_f * (n_f - 1.0) * (2.0 * n_f + 5.0) / 18.0;
    let z = if s > 0 {
        (s as f64 - 1.0) / var_s.sqrt()
    } else if s < 0 {
        (s as f64 + 1.0) / var_s.sqrt()
    } else {
        0.0
    };
    let p_value = 2.0 * (1.0 - normal_cdf(z.abs()));
    let tau = if n > 1 {
        2.0 * s as f64 / (n_f * (n_f - 1.0))
    } else {
        0.0
    };
    let slope = if slopes.is_empty() {
        None
    } else {
        Some(median(slopes))
    };
    (p_value, tau, z, slope)
}

/// One of the two tests over the same series.
pub fn trend(points: &[TimeSeriesPoint], test: TrendTest) -> Trend {
    let values: Vec<f64> = points.iter().map(|p| p.value).collect();
    match test {
        TrendTest::MannKendall => {
            let (p_value, tau, _z, slope) = mann_kendall(&values);
            let direction = if p_value < 0.05 {
                if tau > 0.0 {
                    "increasing"
                } else {
                    "decreasing"
                }
            } else {
                "no_trend"
            };
            Trend {
                trend: direction,
                p_value: round6(p_value),
                statistic: round6(tau),
                slope: slope.map(round6),
                intercept: None,
            }
        }
        TrendTest::LinearRegression => {
            let xs: Vec<f64> = points.iter().map(|p| p.timestamp).collect();
            let n = xs.len() as f64;
            let x_bar = mean(&xs);
            let y_bar = mean(&values);
            let sxx: f64 = xs.iter().map(|x| (x - x_bar) * (x - x_bar)).sum();
            let sxy: f64 = xs
                .iter()
                .zip(&values)
                .map(|(x, y)| (x - x_bar) * (y - y_bar))
                .sum();
            let slope = sxy / sxx;
            let intercept = y_bar - slope * x_bar;
            let syy: f64 = values.iter().map(|y| (y - y_bar) * (y - y_bar)).sum();
            let r = sxy / (sxx * syy).sqrt();
            // Two-sided p for the slope: t with n - 2 degrees of freedom.
            let t = r * ((n - 2.0) / (1.0 - r * r)).sqrt();
            let p_value = 2.0 * (1.0 - t_cdf(t.abs(), n - 2.0));
            let direction = if p_value < 0.05 {
                if slope > 0.0 {
                    "increasing"
                } else {
                    "decreasing"
                }
            } else {
                "no_trend"
            };
            Trend {
                trend: direction,
                p_value: round6(p_value),
                statistic: round6(slope),
                slope: Some(round6(slope)),
                intercept: Some(round6(intercept)),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The clamp is not cosmetic: an unbounded `n_bootstrap` would size an allocation from a
    /// caller-supplied number. The seeded PRNG makes "clamped to the contract maximum" observable
    /// without a timing assertion.
    #[test]
    fn an_unbounded_bootstrap_count_is_clamped_to_the_contract_maximum() {
        let values = [1.0, 2.0, 3.0, 4.0, 5.0];
        let at_max = confidence_interval(&values, 0.95, IntervalMethod::Bootstrap, MAX_BOOTSTRAP);
        let past_max = confidence_interval(&values, 0.95, IntervalMethod::Bootstrap, u32::MAX);
        assert_eq!(past_max.ci_lower, at_max.ci_lower);
        assert_eq!(past_max.ci_upper, at_max.ci_upper);
    }

    #[test]
    fn the_standard_normal_quantile_is_where_it_should_be() {
        assert!((z_critical(0.95) - 1.959_963_984_5).abs() < 1e-9);
        assert!((z_critical(0.99) - 2.575_829_303_5).abs() < 1e-9);
    }

    #[test]
    fn a_reference_meta_analysis_matches_a_hand_computation() {
        // Two studies, equal standard errors: the pooled estimate is the plain average and the
        // fixed-effects standard error is se / sqrt(2).
        let studies = vec![
            Study {
                effect_size: 0.5,
                standard_error: 0.25,
                sample_size: 100,
            },
            Study {
                effect_size: 1.0,
                standard_error: 0.25,
                sample_size: 100,
            },
        ];
        let fixed = meta_analysis(&studies, false, 0.95);
        assert!((fixed.pooled_effect - 0.75).abs() < 1e-9);
        assert!((fixed.pooled_se - 0.25 / 2f64.sqrt()).abs() < 1e-6);
        // Q = Σ wi (yi − pooled)² = 2 * 16 * 0.0625 = 2.0
        assert!((fixed.heterogeneity_q - 2.0).abs() < 1e-6);
        // I² = (Q − (k−1)) / Q = (2 − 1) / 2
        assert!((fixed.heterogeneity_i_squared - 0.5).abs() < 1e-6);
    }

    #[test]
    fn a_homogeneous_pair_has_zero_heterogeneity() {
        let studies = vec![
            Study {
                effect_size: 0.4,
                standard_error: 0.2,
                sample_size: 50,
            },
            Study {
                effect_size: 0.4,
                standard_error: 0.2,
                sample_size: 50,
            },
        ];
        let fixed = meta_analysis(&studies, false, 0.95);
        assert_eq!(fixed.heterogeneity_q, 0.0);
        assert_eq!(fixed.heterogeneity_i_squared, 0.0);
        assert!((fixed.pooled_effect - 0.4).abs() < 1e-9);
    }

    #[test]
    fn the_normal_interval_contains_the_mean() {
        let ci = confidence_interval(
            &[1.0, 2.0, 3.0, 4.0, 5.0],
            0.95,
            IntervalMethod::Normal,
            1000,
        );
        assert!((ci.mean - 3.0).abs() < 1e-9);
        assert!(ci.ci_lower < 3.0 && ci.ci_upper > 3.0);
    }

    #[test]
    fn the_bootstrap_is_reproducible() {
        let values = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
        let a = confidence_interval(&values, 0.95, IntervalMethod::Bootstrap, 2000);
        let b = confidence_interval(&values, 0.95, IntervalMethod::Bootstrap, 2000);
        assert_eq!(a, b);
        assert!(a.ci_lower < a.mean && a.mean < a.ci_upper);
    }

    #[test]
    fn a_monotone_series_has_an_increasing_trend() {
        let points: Vec<TimeSeriesPoint> = (0..20)
            .map(|i| TimeSeriesPoint {
                timestamp: i as f64,
                value: i as f64,
            })
            .collect();
        let mk = trend(&points, TrendTest::MannKendall);
        assert_eq!(mk.trend, "increasing");
        assert!(mk.p_value < 0.05);
        assert_eq!(mk.slope, Some(1.0));

        let lr = trend(&points, TrendTest::LinearRegression);
        assert_eq!(lr.trend, "increasing");
        assert_eq!(lr.slope, Some(1.0));
        assert_eq!(lr.intercept, Some(0.0));
    }

    #[test]
    fn a_flat_series_has_no_trend() {
        let points: Vec<TimeSeriesPoint> = (0..20)
            .map(|i| TimeSeriesPoint {
                timestamp: i as f64,
                value: 5.0,
            })
            .collect();
        assert_eq!(trend(&points, TrendTest::MannKendall).trend, "no_trend");
    }
}

// ── R20-H — evidence-synthesis depth ────────────────────────────────────────────────────

/// REML estimate of the between-study variance `tau^2` (iterative fixed point).
pub fn reml_tau2(studies: &[Study]) -> f64 {
    if studies.len() < 2 {
        return 0.0;
    }
    let yi: Vec<f64> = studies.iter().map(|s| s.effect_size).collect();
    let vi: Vec<f64> = studies
        .iter()
        .map(|s| s.standard_error * s.standard_error)
        .collect();
    let k = yi.len() as f64;
    let mut tau2 = 0.0f64;
    for _ in 0..100 {
        let wi: Vec<f64> = vi.iter().map(|v| 1.0 / (v + tau2)).collect();
        let sum_w: f64 = wi.iter().sum();
        let pooled = wi.iter().zip(&yi).map(|(w, y)| w * y).sum::<f64>() / sum_w;
        let q_star: f64 = wi
            .iter()
            .zip(&yi)
            .map(|(w, y)| w * (y - pooled) * (y - pooled))
            .sum();
        let sum_w2: f64 = wi.iter().map(|w| w * w * 2.0).sum();
        let sum_w3: f64 = wi.iter().map(|w| w * w * w).sum();
        let denom = sum_w - sum_w3 / sum_w;
        if denom <= 0.0 {
            break;
        }
        let next = if sum_w2 == 0.0 {
            0.0
        } else {
            let num = q_star - (k - 1.0) + sum_w3 / sum_w;
            (num / denom).max(0.0)
        };
        if (next - tau2).abs() < 1e-10 {
            tau2 = next;
            break;
        }
        tau2 = next;
    }
    round6(tau2)
}

/// Hedges–Hunter style random-effects pooling with the Hartung–Knapp–Sidik–Jonkman
/// adjustment: returns `(pooled, lower, upper)` using a `t_{k-1}` critical value.
pub fn hartung_knapp(studies: &[Study], tau2: f64, confidence_level: f64) -> (f64, f64, f64) {
    let k = studies.len();
    if k == 0 {
        return (0.0, 0.0, 0.0);
    }
    let yi: Vec<f64> = studies.iter().map(|s| s.effect_size).collect();
    let wi: Vec<f64> = studies
        .iter()
        .map(|s| 1.0 / (s.standard_error * s.standard_error + tau2))
        .collect();
    let sum_w: f64 = wi.iter().sum();
    let pooled = wi.iter().zip(&yi).map(|(w, y)| w * y).sum::<f64>() / sum_w;
    let q = wi
        .iter()
        .zip(&yi)
        .map(|(w, y)| w * (y - pooled) * (y - pooled))
        .sum::<f64>();
    let se = if k < 2 {
        1.0 / sum_w.sqrt()
    } else {
        (q / ((k as f64 - 1.0) * sum_w)).sqrt()
    };
    let t = if k < 2 {
        z_critical(confidence_level)
    } else {
        t_critical(confidence_level, k as f64 - 1.0)
    };
    (
        round6(pooled),
        round6(pooled - t * se),
        round6(pooled + t * se),
    )
}

/// The prediction interval of a random-effects pool:
/// `pooled +/- t_{k-2} * sqrt(tau^2 + se^2)`.
pub fn prediction_interval(
    pooled: f64,
    se: f64,
    tau2: f64,
    k: usize,
    confidence_level: f64,
) -> (f64, f64) {
    let df = if k > 2 { k as f64 - 2.0 } else { 1.0 };
    let t = t_critical(confidence_level, df);
    let half = t * (tau2 + se * se).sqrt();
    (round6(pooled - half), round6(pooled + half))
}

/// The Egger funnel-asymmetry test: weighted regression of `y/se` on precision `1/se`.
#[derive(Debug, Clone, PartialEq)]
pub struct EggerResult {
    pub intercept: f64,
    pub slope: f64,
    pub se_intercept: f64,
    pub t: f64,
    pub p_value: f64,
}

pub fn egger_test(studies: &[Study]) -> Option<EggerResult> {
    if studies.len() < 3 {
        return None;
    }
    let precision: Vec<f64> = studies.iter().map(|s| 1.0 / s.standard_error).collect();
    let standard: Vec<f64> = studies
        .iter()
        .map(|s| s.effect_size / s.standard_error)
        .collect();
    let w: Vec<f64> = precision.iter().map(|p| p * p).collect();
    let n = studies.len() as f64;
    let sum_w: f64 = w.iter().sum();
    let sum_x: f64 = w.iter().zip(&precision).map(|(w, x)| w * x).sum();
    let sum_xx: f64 = w.iter().zip(&precision).map(|(w, x)| w * x * x).sum();
    let sum_y: f64 = w.iter().zip(&standard).map(|(w, y)| w * y).sum();
    let sum_xy: f64 = w
        .iter()
        .zip(&precision)
        .zip(&standard)
        .map(|((w, x), y)| w * x * y)
        .sum();
    let det = sum_w * sum_xx - sum_x * sum_x;
    if det.abs() < 1e-12 {
        return None;
    }
    let intercept = (sum_xx * sum_y - sum_x * sum_xy) / det;
    let slope = (sum_w * sum_xy - sum_x * sum_y) / det;
    let rss: f64 = precision
        .iter()
        .zip(&standard)
        .zip(&w)
        .map(|((x, y), w)| w * (y - intercept - slope * x) * (y - intercept - slope * x))
        .sum();
    let df = n - 2.0;
    let se_intercept = ((rss / df) * sum_xx / det).sqrt();
    let t = if se_intercept > 0.0 {
        intercept / se_intercept
    } else {
        0.0
    };
    let p_value = 2.0 * (1.0 - t_cdf(t.abs(), df));
    Some(EggerResult {
        intercept: round6(intercept),
        slope: round6(slope),
        se_intercept: round6(se_intercept),
        t: round6(t),
        p_value: round6(p_value),
    })
}

/// PET-PEESE regression: the PET slope of `y` on `se` and the PEESE intercept of `y` on
/// variance: returns `(pet_intercept, pet_slope, peese_intercept)`.
pub fn pet_peese(studies: &[Study]) -> Option<(f64, f64, f64)> {
    if studies.len() < 3 {
        return None;
    }
    let w: Vec<f64> = studies
        .iter()
        .map(|s| 1.0 / (s.standard_error * s.standard_error))
        .collect();
    let y: Vec<f64> = studies.iter().map(|s| s.effect_size).collect();
    let se: Vec<f64> = studies.iter().map(|s| s.standard_error).collect();
    let var: Vec<f64> = studies
        .iter()
        .map(|s| s.standard_error * s.standard_error)
        .collect();
    let regress = |x: &[f64]| -> Option<(f64, f64)> {
        let sw: f64 = w.iter().sum();
        let sx: f64 = w.iter().zip(x).map(|(w, x)| w * x).sum();
        let sxx: f64 = w.iter().zip(x).map(|(w, x)| w * x * x).sum();
        let sy: f64 = w.iter().zip(&y).map(|(w, y)| w * y).sum();
        let sxy: f64 = w.iter().zip(x).zip(&y).map(|((w, x), y)| w * x * y).sum();
        let det = sw * sxx - sx * sx;
        if det.abs() < 1e-12 {
            return None;
        }
        Some(((sxx * sy - sx * sxy) / det, (sw * sxy - sx * sy) / det))
    };
    let (pet_intercept, pet_slope) = regress(&se)?;
    let (peese_intercept, _) = regress(&var)?;
    Some((
        round6(pet_intercept),
        round6(pet_slope),
        round6(peese_intercept),
    ))
}

/// One raw-arm study: events and total per arm.
#[derive(Debug, Clone, PartialEq)]
pub struct RawArmStudy {
    pub events_treatment: f64,
    pub n_treatment: f64,
    pub events_control: f64,
    pub n_control: f64,
}

/// The contrast of one raw-arm study, with zero-cell handling.
#[derive(Debug, Clone, PartialEq)]
pub struct RawArmEffect {
    pub measure: &'static str,
    pub effect: f64,
    pub standard_error: f64,
    pub continuity_corrected: bool,
}

/// Compute one raw-arm contrast (`or | rr | rd`). A zero cell in a 2x2 table applies the 0.5
/// continuity correction to every cell (reported as `continuity_corrected`); `rd` needs none.
pub fn raw_arm_effect(study: &RawArmStudy, measure: &str) -> Option<RawArmEffect> {
    if study.n_treatment <= 0.0
        || study.n_control <= 0.0
        || study.events_treatment < 0.0
        || study.events_control < 0.0
        || study.events_treatment > study.n_treatment
        || study.events_control > study.n_control
    {
        return None;
    }
    let zero_cell = study.events_treatment == 0.0
        || study.events_control == 0.0
        || study.events_treatment == study.n_treatment
        || study.events_control == study.n_control;
    let (a, n1, c, n0, corrected) = if zero_cell {
        (
            study.events_treatment + 0.5,
            study.n_treatment + 1.0,
            study.events_control + 0.5,
            study.n_control + 1.0,
            true,
        )
    } else {
        (
            study.events_treatment,
            study.n_treatment,
            study.events_control,
            study.n_control,
            false,
        )
    };
    let b = n1 - a;
    let d = n0 - c;
    match measure {
        "or" => {
            let or = (a * d) / (b * c);
            let se = (1.0 / a + 1.0 / b + 1.0 / c + 1.0 / d).sqrt();
            Some(RawArmEffect {
                measure: "or",
                effect: round6(or.ln()),
                standard_error: round6(se),
                continuity_corrected: corrected,
            })
        }
        "rr" => {
            let p1 = a / n1;
            let p0 = c / n0;
            if p1 <= 0.0 || p0 <= 0.0 {
                return None;
            }
            let rr = p1 / p0;
            let se = (1.0 / a - 1.0 / n1 + 1.0 / c - 1.0 / n0).sqrt();
            Some(RawArmEffect {
                measure: "rr",
                effect: round6(rr.ln()),
                standard_error: round6(se),
                continuity_corrected: corrected,
            })
        }
        "rd" => {
            let rd = a / n1 - c / n0;
            let se = (a * b / (n1 * n1 * n1) + c * d / (n0 * n0 * n0)).sqrt();
            Some(RawArmEffect {
                measure: "rd",
                effect: round6(rd),
                standard_error: round6(se),
                continuity_corrected: false,
            })
        }
        _ => None,
    }
}

/// The weighted least-squares meta-regression result with the covariates' slopes.
#[derive(Debug, Clone, PartialEq)]
pub struct MetaRegression {
    pub intercept: f64,
    pub slopes: Vec<f64>,
    pub standard_errors: Vec<f64>,
    pub residual_q: f64,
    pub residual_df: usize,
}

/// Solve `a x = b` by Gaussian elimination with partial pivoting.
fn solve_linear(a: &mut [Vec<f64>], b: &mut [f64]) -> Option<Vec<f64>> {
    let n = b.len();
    for col in 0..n {
        let mut pivot = col;
        for row in col + 1..n {
            if a[row][col].abs() > a[pivot][col].abs() {
                pivot = row;
            }
        }
        if a[pivot][col].abs() < 1e-12 {
            return None;
        }
        a.swap(col, pivot);
        b.swap(col, pivot);
        let diag = a[col][col];
        for row in col + 1..n {
            let factor = a[row][col] / diag;
            if factor == 0.0 {
                continue;
            }
            for k in col..n {
                a[row][k] -= factor * a[col][k];
            }
            b[row] -= factor * b[col];
        }
    }
    let mut x = vec![0.0; n];
    for row in (0..n).rev() {
        let mut sum = b[row];
        for k in row + 1..n {
            sum -= a[row][k] * x[k];
        }
        x[row] = sum / a[row][row];
    }
    Some(x)
}

/// Weighted least-squares meta-regression of the study effect on one intercept and the
/// covariates `covariates[study_index][covariate_index]` (`R20-H`). Returns `None` when there
/// are fewer studies than parameters or the design is singular.
pub fn meta_regression(studies: &[Study], covariates: &[Vec<f64>]) -> Option<MetaRegression> {
    let p = covariates.first().map(Vec::len)? + 1;
    if studies.len() < p + 1 || covariates.len() != studies.len() {
        return None;
    }
    let w: Vec<f64> = studies
        .iter()
        .map(|s| 1.0 / (s.standard_error * s.standard_error))
        .collect();
    let row = |i: usize| -> Vec<f64> {
        let mut r = vec![1.0];
        r.extend_from_slice(&covariates[i]);
        r
    };
    let mut xtx = vec![vec![0.0; p]; p];
    let mut xty = vec![0.0; p];
    for (i, study) in studies.iter().enumerate() {
        let r = row(i);
        for a in 0..p {
            xty[a] += w[i] * r[a] * study.effect_size;
            for b in 0..p {
                xtx[a][b] += w[i] * r[a] * r[b];
            }
        }
    }
    let mut xtx_solve = xtx.clone();
    let mut xty_solve = xty.clone();
    let beta = solve_linear(&mut xtx_solve, &mut xty_solve)?;
    let residual_q: f64 = studies
        .iter()
        .enumerate()
        .map(|(i, study)| {
            let r = row(i);
            let fitted: f64 = r.iter().zip(&beta).map(|(x, b)| x * b).sum();
            w[i] * (study.effect_size - fitted) * (study.effect_size - fitted)
        })
        .sum();
    let df = studies.len() - p;
    let sigma2 = if df > 0 { residual_q / df as f64 } else { 0.0 };
    // Invert XtX by solving for the identity columns.
    let mut cov = vec![vec![0.0; p]; p];
    for col in 0..p {
        let mut unit = vec![0.0; p];
        unit[col] = 1.0;
        let mut a_copy = xtx.clone();
        let mut b_copy = unit;
        if let Some(sol) = solve_linear(&mut a_copy, &mut b_copy) {
            for row in 0..p {
                cov[row][col] = sol[row];
            }
        }
    }
    let standard_errors: Vec<f64> = (0..p)
        .map(|i| (sigma2 * cov[i][i]).max(0.0).sqrt())
        .collect();
    Some(MetaRegression {
        intercept: round6(beta[0]),
        slopes: beta[1..].iter().map(|b| round6(*b)).collect(),
        standard_errors: standard_errors.iter().map(|s| round6(*s)).collect(),
        residual_q: round6(residual_q),
        residual_df: df,
    })
}

// ── R20-J — survival and economic models ────────────────────────────────────────────────

/// One point of a Kaplan–Meier survival curve.
#[derive(Debug, Clone, PartialEq)]
pub struct SurvivalPoint {
    pub time: f64,
    pub survival: f64,
}

/// The Kaplan–Meier fit: the curve, the median survival and the restricted mean survival time.
#[derive(Debug, Clone, PartialEq)]
pub struct KaplanMeier {
    pub curve: Vec<SurvivalPoint>,
    pub median_survival: Option<f64>,
    pub rmst: f64,
}

/// Fit the Kaplan–Meier curve to `(times, events)`. Ties are handled by the product-limit
/// estimator; the RMST integrates the step curve up to `horizon` (the largest time when none).
pub fn survival_fit(times: &[f64], events: &[bool], horizon: Option<f64>) -> Option<KaplanMeier> {
    if times.is_empty() || times.len() != events.len() {
        return None;
    }
    if times.iter().any(|t| !t.is_finite() || *t < 0.0) {
        return None;
    }
    let mut order: Vec<usize> = (0..times.len()).collect();
    order.sort_by(|a, b| {
        times[*a]
            .partial_cmp(&times[*b])
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut at_risk = times.len() as f64;
    let mut survival = 1.0f64;
    let mut curve = Vec::new();
    let mut median_survival = None;
    let mut index = 0;
    while index < order.len() {
        let time = times[order[index]];
        let mut events_here = 0usize;
        let mut total_here = 0usize;
        while index < order.len() && times[order[index]] == time {
            if events[order[index]] {
                events_here += 1;
            }
            total_here += 1;
            index += 1;
        }
        if events_here > 0 {
            survival *= 1.0 - events_here as f64 / at_risk;
            curve.push(SurvivalPoint {
                time: round6(time),
                survival: round6(survival),
            });
            if median_survival.is_none() && survival <= 0.5 {
                median_survival = Some(round6(time));
            }
        }
        at_risk -= total_here as f64;
    }
    let max_time = times.iter().cloned().fold(0.0f64, f64::max);
    let horizon = horizon.unwrap_or(max_time).max(0.0);
    // Integrate the step curve over [0, horizon].
    let mut rmst = 0.0;
    let mut cursor = 0.0;
    let mut current = 1.0;
    for point in &curve {
        if point.time >= horizon {
            break;
        }
        rmst += current * (point.time - cursor);
        cursor = point.time;
        current = point.survival;
    }
    rmst += current * (horizon - cursor).max(0.0);
    Some(KaplanMeier {
        curve,
        median_survival,
        rmst: round6(rmst),
    })
}

/// The per-cycle inputs of a partitioned-survival model: two arms' survival proportions and
/// per-cycle costs and utilities.
#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
pub struct PartitionedSurvivalInput {
    pub survival_a: Vec<f64>,
    pub survival_b: Vec<f64>,
    pub cost_a: Vec<f64>,
    pub cost_b: Vec<f64>,
    pub utility_a: Vec<f64>,
    pub utility_b: Vec<f64>,
    pub discount_rate: f64,
}

/// The partitioned-survival result: discounted costs and QALYs per arm and the ICER.
#[derive(Debug, Clone, PartialEq)]
pub struct PartitionedSurvival {
    pub cost_a: f64,
    pub qaly_a: f64,
    pub cost_b: f64,
    pub qaly_b: f64,
    pub icer: Option<f64>,
}

/// Each state's proportion is the `survival` value passed for that cycle, so the interval cost
/// is `survival * cost` and the QALY is `survival * utility`, discounted as `1/(1+r)^cycle`.
pub fn partitioned_survival(input: &PartitionedSurvivalInput) -> Option<PartitionedSurvival> {
    let cycles = input.survival_a.len();
    if cycles == 0
        || input.survival_b.len() != cycles
        || input.cost_a.len() != cycles
        || input.cost_b.len() != cycles
        || input.utility_a.len() != cycles
        || input.utility_b.len() != cycles
    {
        return None;
    }
    if !input.discount_rate.is_finite() || input.discount_rate < 0.0 {
        return None;
    }
    if input
        .survival_a
        .iter()
        .chain(&input.survival_b)
        .any(|s| !s.is_finite() || *s < 0.0 || *s > 1.0)
    {
        return None;
    }
    let mut cost_a = 0.0;
    let mut qaly_a = 0.0;
    let mut cost_b = 0.0;
    let mut qaly_b = 0.0;
    for cycle in 0..cycles {
        let discount = 1.0 / (1.0 + input.discount_rate).powi(cycle as i32);
        cost_a += discount * input.survival_a[cycle] * input.cost_a[cycle];
        qaly_a += discount * input.survival_a[cycle] * input.utility_a[cycle];
        cost_b += discount * input.survival_b[cycle] * input.cost_b[cycle];
        qaly_b += discount * input.survival_b[cycle] * input.utility_b[cycle];
    }
    let delta_cost = cost_a - cost_b;
    let delta_qaly = qaly_a - qaly_b;
    let icer = if delta_qaly.abs() < 1e-12 {
        None
    } else {
        Some(round6(delta_cost / delta_qaly))
    };
    Some(PartitionedSurvival {
        cost_a: round6(cost_a),
        qaly_a: round6(qaly_a),
        cost_b: round6(cost_b),
        qaly_b: round6(qaly_b),
        icer,
    })
}

/// One sampled cost-effect pair of one strategy (probabilistic sensitivity analysis): `run`
/// pairs the samples drawn together.
#[derive(Debug, Clone, PartialEq)]
pub struct EconomicSample {
    pub run: usize,
    pub strategy: String,
    pub cost: f64,
    pub qaly: f64,
}

fn net_monetary_benefit(sample: &EconomicSample, wtp: f64) -> f64 {
    wtp * sample.qaly - sample.cost
}

fn strategy_names(samples: &[EconomicSample]) -> Vec<String> {
    let mut names: Vec<String> = samples.iter().map(|s| s.strategy.clone()).collect();
    names.sort();
    names.dedup();
    names
}

fn runs_by_index(
    samples: &[EconomicSample],
) -> std::collections::BTreeMap<usize, Vec<&EconomicSample>> {
    let mut runs: std::collections::BTreeMap<usize, Vec<&EconomicSample>> = Default::default();
    for sample in samples {
        runs.entry(sample.run).or_default().push(sample);
    }
    runs
}

/// The expected value of perfect information at willingness-to-pay `wtp`:
/// `E[max_s NMB_s] - max_s E[NMB_s]` over the sampled runs (`R20-J`).
pub fn evpi(samples: &[EconomicSample], wtp: f64) -> Option<f64> {
    if samples.is_empty() {
        return None;
    }
    let strategies = strategy_names(samples);
    let runs = runs_by_index(samples);
    let mut sums = vec![0.0f64; strategies.len()];
    let mut counts = vec![0usize; strategies.len()];
    let mut perfect = 0.0f64;
    for run in runs.values() {
        let mut best = f64::NEG_INFINITY;
        for sample in run {
            let nmb = net_monetary_benefit(sample, wtp);
            if let Some(idx) = strategies.iter().position(|name| *name == sample.strategy) {
                sums[idx] += nmb;
                counts[idx] += 1;
            }
            if nmb > best {
                best = nmb;
            }
        }
        if best.is_finite() {
            perfect += best;
        }
    }
    let expected: Vec<f64> = sums
        .iter()
        .zip(&counts)
        .map(|(sum, count)| sum / (*count).max(1) as f64)
        .collect();
    let max_expected = expected.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let n_runs = runs.len().max(1) as f64;
    Some(round6((perfect / n_runs - max_expected).max(0.0)))
}

/// The cost-effectiveness acceptability curve at every threshold: for each threshold the
/// probability that each strategy is the cost-effective one (highest NMB per sampled run)
/// (`R20-J`).
pub fn ceac(samples: &[EconomicSample], thresholds: &[f64]) -> Vec<Vec<(String, f64)>> {
    let strategies = strategy_names(samples);
    let runs = runs_by_index(samples);
    thresholds
        .iter()
        .map(|wtp| {
            let mut wins = vec![0usize; strategies.len()];
            for run in runs.values() {
                let mut best: Option<(usize, f64)> = None;
                for sample in run {
                    let Some(idx) = strategies.iter().position(|name| *name == sample.strategy)
                    else {
                        continue;
                    };
                    let nmb = net_monetary_benefit(sample, *wtp);
                    if best.is_none_or(|(_, value)| nmb > value) {
                        best = Some((idx, nmb));
                    }
                }
                if let Some((idx, _)) = best {
                    wins[idx] += 1;
                }
            }
            let total = runs.len().max(1) as f64;
            strategies
                .iter()
                .enumerate()
                .map(|(idx, strategy)| (strategy.clone(), round6(wins[idx] as f64 / total)))
                .collect()
        })
        .collect()
}

/// The cost-effectiveness acceptability frontier: at each threshold the strategy with the
/// highest expected NMB and its probability of being cost-effective (`R20-J`).
pub fn ceaf(samples: &[EconomicSample], thresholds: &[f64]) -> Vec<(f64, Option<String>, f64)> {
    let strategies = strategy_names(samples);
    let curves = ceac(samples, thresholds);
    thresholds
        .iter()
        .zip(curves)
        .map(|(wtp, probabilities)| {
            let mut best: Option<(String, f64, f64)> = None;
            for strategy in &strategies {
                let mut sum = 0.0f64;
                let mut count = 0usize;
                for sample in samples.iter().filter(|s| &s.strategy == strategy) {
                    sum += net_monetary_benefit(sample, *wtp);
                    count += 1;
                }
                let mean_nmb = sum / count.max(1) as f64;
                if best.as_ref().is_none_or(|(_, value, _)| mean_nmb > *value) {
                    let probability = probabilities
                        .iter()
                        .find(|(name, _)| name == strategy)
                        .map(|(_, p)| *p)
                        .unwrap_or(0.0);
                    best = Some((strategy.clone(), mean_nmb, probability));
                }
            }
            match best {
                Some((strategy, _, probability)) => (*wtp, Some(strategy), probability),
                None => (*wtp, None, 0.0),
            }
        })
        .collect()
}
