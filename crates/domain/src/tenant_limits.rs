#![forbid(unsafe_code)]
//! RQ-10 (P11, D50, AP-10): the benchmark limits and the climb's stopping defaults a tenant may
//! set in its versioned `tenant.settings` document.
//!
//! Two sections, both optional, both read by the functions here and nowhere else:
//!
//! ```json
//! {
//!   "benchmark_limits": {
//!     "default_concurrency": 5, "max_concurrency": 10,
//!     "default_max_tool_calls": 24, "max_tool_calls": 50,
//!     "significance_alpha": 0.05
//!   },
//!   "eval_climb": {
//!     "plateau_k": 3, "flat_rounds_before_triage": 2, "flat_rounds_before_refusal": 3
//!   }
//! }
//! ```
//!
//! **The defaults are the platform's values**, so a tenant that sets nothing sees no change.
//!
//! **A ceiling a tenant may not cross stays in code**, as the bound each key is checked against:
//! [`CONCURRENCY_CEILING`] protects the sandbox quota every tenant shares, [`TOOL_CALL_CEILING`]
//! is the workflow wire's own bound, [`SIGNIFICANCE_ALPHA_CEILING`] keeps a verdict a claim, and
//! the climb's bounds are D26's (a plateau is at least three flat rounds; the triage and refusal
//! walls may move closer, never further away).
//!
//! **A malformed section is an error, never a silent default.** An unknown key is malformed too:
//! a misspelt limit that quietly did nothing would read as a limit that is in force.

use serde_json::{Map, Value};

use crate::eval::climb::{FLAT_ROUNDS_BEFORE_REFUSAL, FLAT_ROUNDS_BEFORE_TRIAGE};

/// The settings key of the benchmark limits.
pub const BENCHMARK_SECTION: &str = "benchmark_limits";
/// The settings key of the climb's stopping defaults.
pub const CLIMB_SECTION: &str = "eval_climb";

/// How many sandbox Jobs one driver tick starts when neither the run nor the tenant says.
pub const DEFAULT_CONCURRENCY: u32 = 5;
/// The largest tick the shared sandbox quota can absorb. No tenant may exceed it.
pub const CONCURRENCY_CEILING: u32 = 10;
/// How many tool calls one produced case may spend when neither the run nor the tenant says.
pub const DEFAULT_TOOL_CALLS: u8 = 24;
/// The workflow agent's wire bound (`conveyor_workflow::MAX_TOOL_CALLS`). No tenant may exceed it.
pub const TOOL_CALL_CEILING: u8 = 50;
/// The significance bar of a benchmark comparison (S18 §10 Q3).
pub const DEFAULT_SIGNIFICANCE_ALPHA: f64 = 0.05;
/// The loosest significance bar a tenant may set, whatever evidence it holds.
pub const SIGNIFICANCE_ALPHA_CEILING: f64 = 0.10;
/// The flat rounds that end a plateau, and the fewest that may (D26: two flat rounds are noise).
pub const PLATEAU_K_FLOOR: i32 = 3;

/// One setting that cannot be used, named by its path under `settings`.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{field}: {detail}")]
pub struct LimitError {
    /// `settings.<section>[.<key>]`.
    pub field: String,
    /// `invalid_type | invalid_value | unknown_field`.
    pub code: &'static str,
    /// What is wrong with it.
    pub detail: String,
}

/// The benchmark limits in force for one tenant.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BenchmarkLimits {
    /// The concurrency of a run that names none.
    pub default_concurrency: u32,
    /// The largest concurrency a run may name.
    pub max_concurrency: u32,
    /// The tool-call budget of a `conveyor` run that names none.
    pub default_max_tool_calls: u32,
    /// The largest tool-call budget a run may name.
    pub max_tool_calls: u32,
    /// A paired p-value below this is significant.
    pub significance_alpha: f64,
}

impl Default for BenchmarkLimits {
    fn default() -> Self {
        Self {
            default_concurrency: DEFAULT_CONCURRENCY,
            max_concurrency: CONCURRENCY_CEILING,
            default_max_tool_calls: u32::from(DEFAULT_TOOL_CALLS),
            max_tool_calls: u32::from(TOOL_CALL_CEILING),
            significance_alpha: DEFAULT_SIGNIFICANCE_ALPHA,
        }
    }
}

impl BenchmarkLimits {
    /// Read the section from a tenant's `settings`; an absent section is the platform's defaults.
    ///
    /// A tenant that lowers only a maximum also lowers the default that would exceed it, so a run
    /// that names nothing can never spend more than the tenant allows.
    pub fn from_settings(settings: &Value) -> Result<Self, LimitError> {
        let Some(section) = Section::read(
            settings,
            BENCHMARK_SECTION,
            &[
                "default_concurrency",
                "max_concurrency",
                "default_max_tool_calls",
                "max_tool_calls",
                "significance_alpha",
            ],
        )?
        else {
            return Ok(Self::default());
        };
        let base = Self::default();
        let max_concurrency = section
            .integer("max_concurrency", 1, base.max_concurrency)?
            .unwrap_or(base.max_concurrency);
        let default_concurrency = section
            .integer("default_concurrency", 1, max_concurrency)?
            .unwrap_or(base.default_concurrency.min(max_concurrency));
        let max_tool_calls = section
            .integer("max_tool_calls", 1, base.max_tool_calls)?
            .unwrap_or(base.max_tool_calls);
        let default_max_tool_calls = section
            .integer("default_max_tool_calls", 1, max_tool_calls)?
            .unwrap_or(base.default_max_tool_calls.min(max_tool_calls));
        let significance_alpha = section
            .alpha("significance_alpha")?
            .unwrap_or(base.significance_alpha);
        Ok(Self {
            default_concurrency,
            max_concurrency,
            default_max_tool_calls,
            max_tool_calls,
            significance_alpha,
        })
    }
}

/// The climb's stopping defaults in force for one tenant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClimbLimits {
    /// The plateau of a climb that names none.
    pub plateau_k: i32,
    /// Consecutive flat rounds after which the next round must categorise.
    pub flat_rounds_before_triage: i32,
    /// Consecutive flat rounds after which a content round is refused.
    pub flat_rounds_before_refusal: i32,
}

impl Default for ClimbLimits {
    fn default() -> Self {
        Self {
            plateau_k: PLATEAU_K_FLOOR,
            flat_rounds_before_triage: FLAT_ROUNDS_BEFORE_TRIAGE,
            flat_rounds_before_refusal: FLAT_ROUNDS_BEFORE_REFUSAL,
        }
    }
}

impl ClimbLimits {
    /// Read the section from a tenant's `settings`; an absent section is the platform's defaults.
    pub fn from_settings(settings: &Value) -> Result<Self, LimitError> {
        let Some(section) = Section::read(
            settings,
            CLIMB_SECTION,
            &[
                "plateau_k",
                "flat_rounds_before_triage",
                "flat_rounds_before_refusal",
            ],
        )?
        else {
            return Ok(Self::default());
        };
        let base = Self::default();
        let plateau_k = section
            .rounds("plateau_k", PLATEAU_K_FLOOR, i32::MAX)?
            .unwrap_or(base.plateau_k);
        let flat_rounds_before_refusal = section
            .rounds(
                "flat_rounds_before_refusal",
                1,
                base.flat_rounds_before_refusal,
            )?
            .unwrap_or(base.flat_rounds_before_refusal);
        let triage_ceiling = base
            .flat_rounds_before_triage
            .min(flat_rounds_before_refusal);
        let flat_rounds_before_triage = section
            .rounds("flat_rounds_before_triage", 1, triage_ceiling)?
            .unwrap_or(triage_ceiling);
        Ok(Self {
            plateau_k,
            flat_rounds_before_triage,
            flat_rounds_before_refusal,
        })
    }
}

/// Every section of `settings` that cannot be used; empty means the document may be stored.
pub fn setting_errors(settings: &Value) -> Vec<LimitError> {
    [
        BenchmarkLimits::from_settings(settings).err(),
        ClimbLimits::from_settings(settings).err(),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// One settings section whose keys are all known.
struct Section<'a> {
    name: &'static str,
    values: &'a Map<String, Value>,
}

impl<'a> Section<'a> {
    fn read(
        settings: &'a Value,
        name: &'static str,
        known: &[&str],
    ) -> Result<Option<Self>, LimitError> {
        let Some(value) = settings.get(name).filter(|value| !value.is_null()) else {
            return Ok(None);
        };
        let Some(values) = value.as_object() else {
            return Err(LimitError {
                field: format!("settings.{name}"),
                code: "invalid_type",
                detail: "must be a JSON object".to_owned(),
            });
        };
        if let Some(key) = values.keys().find(|key| !known.contains(&key.as_str())) {
            return Err(LimitError {
                field: format!("settings.{name}.{key}"),
                code: "unknown_field",
                detail: format!("is not a known setting; use one of {}", known.join(", ")),
            });
        }
        Ok(Some(Self { name, values }))
    }

    fn error(&self, key: &str, code: &'static str, detail: String) -> LimitError {
        LimitError {
            field: format!("settings.{}.{key}", self.name),
            code,
            detail,
        }
    }

    fn integer(&self, key: &str, min: u32, max: u32) -> Result<Option<u32>, LimitError> {
        let Some(value) = self.values.get(key) else {
            return Ok(None);
        };
        let Some(number) = value.as_i64() else {
            return Err(self.error(key, "invalid_type", "must be a whole number".to_owned()));
        };
        u32::try_from(number)
            .ok()
            .filter(|number| (min..=max).contains(number))
            .map(Some)
            .ok_or_else(|| {
                self.error(
                    key,
                    "invalid_value",
                    format!("must be between {min} and {max}"),
                )
            })
    }

    fn rounds(&self, key: &str, min: i32, max: i32) -> Result<Option<i32>, LimitError> {
        Ok(self
            .integer(key, min.unsigned_abs(), max.unsigned_abs())?
            .and_then(|number| i32::try_from(number).ok()))
    }

    fn alpha(&self, key: &str) -> Result<Option<f64>, LimitError> {
        let Some(value) = self.values.get(key) else {
            return Ok(None);
        };
        let Some(number) = value.as_f64() else {
            return Err(self.error(key, "invalid_type", "must be a number".to_owned()));
        };
        if number > 0.0 && number <= SIGNIFICANCE_ALPHA_CEILING {
            return Ok(Some(number));
        }
        Err(self.error(
            key,
            "invalid_value",
            format!("must be above 0 and at most {SIGNIFICANCE_ALPHA_CEILING}"),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_tenant_that_sets_nothing_keeps_the_platform_values() {
        for settings in [
            json!({}),
            json!({"benchmark_limits": null, "eval_climb": null}),
            json!({"benchmark_limits": {}, "eval_climb": {}}),
            json!({"prompt_improvement": {"require_eval": true}}),
        ] {
            let limits = BenchmarkLimits::from_settings(&settings).expect("defaults");
            assert_eq!(
                limits,
                BenchmarkLimits {
                    default_concurrency: 5,
                    max_concurrency: 10,
                    default_max_tool_calls: 24,
                    max_tool_calls: 50,
                    significance_alpha: 0.05,
                }
            );
            assert_eq!(
                ClimbLimits::from_settings(&settings).expect("defaults"),
                ClimbLimits {
                    plateau_k: 3,
                    flat_rounds_before_triage: 2,
                    flat_rounds_before_refusal: 3,
                }
            );
        }
    }

    #[test]
    fn a_lowered_maximum_lowers_the_default_it_would_exceed() {
        let limits = BenchmarkLimits::from_settings(&json!({
            "benchmark_limits": {"max_concurrency": 3, "max_tool_calls": 8}
        }))
        .expect("legal limits");
        assert_eq!(limits.default_concurrency, 3);
        assert_eq!(limits.default_max_tool_calls, 8);

        let climb = ClimbLimits::from_settings(&json!({
            "eval_climb": {"flat_rounds_before_refusal": 1}
        }))
        .expect("legal limits");
        assert_eq!(climb.flat_rounds_before_triage, 1);
    }

    #[test]
    fn a_hard_ceiling_cannot_be_crossed_by_a_setting() {
        for (settings, field) in [
            (
                json!({"benchmark_limits": {"max_concurrency": 11}}),
                "settings.benchmark_limits.max_concurrency",
            ),
            (
                json!({"benchmark_limits": {"max_tool_calls": 51}}),
                "settings.benchmark_limits.max_tool_calls",
            ),
            (
                json!({"benchmark_limits": {"significance_alpha": 0.11}}),
                "settings.benchmark_limits.significance_alpha",
            ),
            (
                json!({"benchmark_limits": {"significance_alpha": 0}}),
                "settings.benchmark_limits.significance_alpha",
            ),
            (
                json!({"benchmark_limits": {"max_concurrency": 2, "default_concurrency": 3}}),
                "settings.benchmark_limits.default_concurrency",
            ),
            (
                json!({"eval_climb": {"plateau_k": 2}}),
                "settings.eval_climb.plateau_k",
            ),
            (
                json!({"eval_climb": {"flat_rounds_before_triage": 3}}),
                "settings.eval_climb.flat_rounds_before_triage",
            ),
            (
                json!({"eval_climb": {"flat_rounds_before_refusal": 4}}),
                "settings.eval_climb.flat_rounds_before_refusal",
            ),
        ] {
            let errors = setting_errors(&settings);
            assert_eq!(errors.len(), 1, "{settings}");
            assert_eq!(errors[0].field, field);
            assert_eq!(errors[0].code, "invalid_value", "{settings}");
        }
    }

    #[test]
    fn a_malformed_section_is_named_and_never_read_as_a_default() {
        let errors = setting_errors(&json!({
            "benchmark_limits": {"max_concurency": 4},
            "eval_climb": 3,
        }));
        assert_eq!(errors.len(), 2);
        assert_eq!(errors[0].field, "settings.benchmark_limits.max_concurency");
        assert_eq!(errors[0].code, "unknown_field");
        assert_eq!(errors[1].field, "settings.eval_climb");
        assert_eq!(errors[1].code, "invalid_type");
        assert!(
            BenchmarkLimits::from_settings(&json!({
                "benchmark_limits": {"max_concurrency": "4"}
            }))
            .is_err()
        );
    }
}
