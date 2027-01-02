//! The KPI records and the heat-map inputs that a catalogue capability carries in its `meta`.
//!
//! | `meta` field | Record |
//! |---|---|
//! | `kpis` | a list of [`Kpi`] |
//! | `maturity` | `{as_is, to_be, source}`, levels 0 to 5 |
//! | `goal_relevance` | a list of `{goal, relevance, weight, source}`, relevance 0 to 5 |
//! | `it_cost` | `{run, change, unit, source}` |
//!
//! Every value names its source. A value that nobody has stated is left out, and the evaluation
//! names it under `missing`: it is never read as zero or as met. [`validate`] is the write rule.
//! [`assess`] also accepts a row that was stored without that rule and reports what it cannot read.

use std::collections::BTreeSet;

use chrono::NaiveDate;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

/// The highest maturity level and the highest relevance.
const SCALE_MAX: f64 = 5.0;

/// A measured value.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Measured {
    /// The value, in the KPI's unit.
    pub value: f64,
    /// The day of the measurement.
    pub measured_at: NaiveDate,
    /// Where the value is recorded.
    pub source: String,
}

/// Which side of the target is good.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    /// The value must reach the target.
    AtLeast,
    /// The value must not exceed the target.
    AtMost,
}

impl Direction {
    /// The stored spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::AtLeast => "at_least",
            Self::AtMost => "at_most",
        }
    }
}

/// An agreed target.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Target {
    /// The value, in the KPI's unit.
    pub value: f64,
    /// Which side of the value is good.
    pub direction: Direction,
    /// Who set the target, and where that is recorded.
    pub source: String,
}

/// One KPI. Only the key, the indicator and its source are always known.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Kpi {
    /// The key, unique within the capability.
    pub key: String,
    /// What is measured.
    pub indicator: String,
    /// Where the indicator is stated.
    pub source: String,
    /// How often it is measured.
    pub frequency: Option<String>,
    /// How it is measured.
    pub method: Option<String>,
    /// The unit of every value.
    pub unit: Option<String>,
    /// The value before the improvement.
    pub baseline: Option<Measured>,
    /// The latest value after the baseline.
    pub reading: Option<Measured>,
    /// The agreed target; absent means that there is no target yet.
    pub target: Option<Target>,
}

/// What a KPI says now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KpiStatus {
    /// There is no value.
    NotMeasured,
    /// There is a value and no target yet.
    NoTarget,
    /// The latest value is on the good side of the target.
    Met,
    /// The latest value is on the wrong side of the target.
    Missed,
}

impl KpiStatus {
    /// The wire spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NotMeasured => "not_measured",
            Self::NoTarget => "no_target",
            Self::Met => "met",
            Self::Missed => "missed",
        }
    }
}

impl Kpi {
    /// The latest value is the reading, or the baseline when nothing was measured after it.
    pub fn status(&self) -> KpiStatus {
        let Some(latest) = self.reading.as_ref().or(self.baseline.as_ref()) else {
            return KpiStatus::NotMeasured;
        };
        let Some(target) = &self.target else {
            return KpiStatus::NoTarget;
        };
        let met = match target.direction {
            Direction::AtLeast => latest.value >= target.value,
            Direction::AtMost => latest.value <= target.value,
        };
        if met {
            KpiStatus::Met
        } else {
            KpiStatus::Missed
        }
    }

    /// The fields that a complete KPI has and this one does not.
    pub fn missing(&self) -> Vec<&'static str> {
        [
            ("frequency", self.frequency.is_none()),
            ("method", self.method.is_none()),
            ("unit", self.unit.is_none()),
            ("baseline", self.baseline.is_none()),
            ("target", self.target.is_none()),
        ]
        .into_iter()
        .filter_map(|(field, absent)| absent.then_some(field))
        .collect()
    }

    fn check(&self) -> Result<(), String> {
        let measured = |value: &Option<Measured>| value.as_ref().map(|value| value.source.clone());
        for (field, text) in [
            ("key", Some(self.key.clone())),
            ("indicator", Some(self.indicator.clone())),
            ("source", Some(self.source.clone())),
            ("frequency", self.frequency.clone()),
            ("method", self.method.clone()),
            ("unit", self.unit.clone()),
            ("baseline.source", measured(&self.baseline)),
            ("reading.source", measured(&self.reading)),
            (
                "target.source",
                self.target.as_ref().map(|target| target.source.clone()),
            ),
        ] {
            if let Some(text) = text {
                filled(field, &text)?;
            }
        }
        let has_value = self.baseline.is_some() || self.reading.is_some() || self.target.is_some();
        if has_value && self.unit.is_none() {
            return Err("a value needs a unit".to_owned());
        }
        if let (Some(baseline), Some(reading)) = (&self.baseline, &self.reading)
            && reading.measured_at < baseline.measured_at
        {
            return Err("the reading is older than the baseline".to_owned());
        }
        Ok(())
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Maturity {
    as_is: Option<f64>,
    to_be: Option<f64>,
    source: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GoalRelevance {
    goal: String,
    relevance: f64,
    weight: f64,
    source: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ItCost {
    run: Option<f64>,
    change: Option<f64>,
    unit: String,
    source: String,
}

/// One heat-map criterion of one capability.
#[derive(Clone, Debug, PartialEq)]
pub struct Criterion {
    /// `cost`, `strategic_importance` or `maturity`.
    pub name: &'static str,
    /// Cost: run plus change. Strategic importance: the weighted average relevance. Maturity: the
    /// levels between as-is and to-be. Absent while an input is missing.
    pub value: Option<f64>,
    /// The unit of the value.
    pub unit: Option<String>,
    /// The value as a part of the highest value in the same read, 0 to 1: the colour depth.
    pub share: Option<f64>,
    /// The inputs that nobody has recorded.
    pub missing: Vec<String>,
}

/// What a capability's `meta` says about its KPIs and its place on the heat map.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Assessment {
    /// The KPI records, in stored order.
    pub kpis: Vec<Kpi>,
    /// The three criteria.
    pub heat_map: Vec<Criterion>,
    /// The records that break the write rule; they are left out of the evaluation.
    pub errors: Vec<String>,
}

fn filled(field: &str, text: &str) -> Result<(), String> {
    if text.trim().is_empty() {
        Err(format!("{field} must not be empty"))
    } else {
        Ok(())
    }
}

fn on_scale(field: &str, value: f64) -> Result<(), String> {
    if (0.0..=SCALE_MAX).contains(&value) {
        Ok(())
    } else {
        Err(format!("{field} must be between 0 and 5"))
    }
}

/// One record; `None`, with the reason in `errors`, when it breaks the write rule.
fn parse<T: DeserializeOwned>(
    value: &Value,
    path: &str,
    check: &impl Fn(&T) -> Result<(), String>,
    errors: &mut Vec<String>,
) -> Option<T> {
    let parsed = T::deserialize(value)
        .map_err(|error| error.to_string())
        .and_then(|parsed| check(&parsed).map(|()| parsed));
    match parsed {
        Ok(parsed) => Some(parsed),
        Err(error) => {
            errors.push(format!("{path}: {error}"));
            None
        }
    }
}

/// The record in one `meta` field, when there is one.
fn record<T: DeserializeOwned>(
    meta: &Value,
    field: &str,
    check: impl Fn(&T) -> Result<(), String>,
    errors: &mut Vec<String>,
) -> Option<T> {
    let value = meta.get(field).filter(|value| !value.is_null())?;
    parse(value, field, &check, errors)
}

/// The valid records of one list in `meta`.
fn records<T: DeserializeOwned>(
    meta: &Value,
    field: &str,
    check: impl Fn(&T) -> Result<(), String>,
    errors: &mut Vec<String>,
) -> Vec<T> {
    match meta.get(field) {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::Array(items)) => items
            .iter()
            .enumerate()
            .filter_map(|(index, item)| parse(item, &format!("{field}[{index}]"), &check, errors))
            .collect(),
        Some(_) => {
            errors.push(format!("{field}: must be a list"));
            Vec::new()
        }
    }
}

fn duplicates<'a>(field: &str, names: impl Iterator<Item = &'a str>, errors: &mut Vec<String>) {
    let mut seen = BTreeSet::new();
    for name in names {
        if !seen.insert(name) {
            errors.push(format!("{field}: {name:?} appears more than once"));
        }
    }
}

fn absent(inputs: [(&str, Option<f64>); 2]) -> Vec<String> {
    inputs
        .into_iter()
        .filter(|(_, value)| value.is_none())
        .map(|(name, _)| name.to_owned())
        .collect()
}

fn cost(meta: &Value, errors: &mut Vec<String>) -> Criterion {
    let cost = record(
        meta,
        "it_cost",
        |cost: &ItCost| {
            filled("unit", &cost.unit)?;
            filled("source", &cost.source)?;
            if [cost.run, cost.change]
                .into_iter()
                .flatten()
                .any(|part| part < 0.0)
            {
                return Err("a cost must not be negative".to_owned());
            }
            Ok(())
        },
        errors,
    );
    let run = cost.as_ref().and_then(|cost| cost.run);
    let change = cost.as_ref().and_then(|cost| cost.change);
    Criterion {
        name: "cost",
        value: run.zip(change).map(|(run, change)| run + change),
        unit: cost.map(|cost| cost.unit),
        share: None,
        missing: absent([("it_cost.run", run), ("it_cost.change", change)]),
    }
}

fn strategic_importance(meta: &Value, errors: &mut Vec<String>) -> Criterion {
    let recorded = records(
        meta,
        "goal_relevance",
        |entry: &GoalRelevance| {
            filled("goal", &entry.goal)?;
            filled("source", &entry.source)?;
            on_scale("relevance", entry.relevance)?;
            if entry.weight > 0.0 {
                Ok(())
            } else {
                Err("weight must be greater than 0".to_owned())
            }
        },
        errors,
    );
    duplicates(
        "goal_relevance",
        recorded.iter().map(|entry| entry.goal.as_str()),
        errors,
    );
    // Every goal that the capability serves needs a relevance.
    let goals = meta.get("goals").and_then(Value::as_array);
    let mut missing: Vec<String> = goals
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter(|goal| {
            !recorded
                .iter()
                .any(|entry| entry.goal.eq_ignore_ascii_case(goal))
        })
        .map(|goal| format!("goal_relevance.{goal}"))
        .collect();
    if recorded.is_empty() && missing.is_empty() {
        missing.push("goal_relevance".to_owned());
    }
    let weight: f64 = recorded.iter().map(|entry| entry.weight).sum();
    let weighted: f64 = recorded
        .iter()
        .map(|entry| entry.weight * entry.relevance)
        .sum();
    Criterion {
        name: "strategic_importance",
        value: missing.is_empty().then_some(weighted / weight),
        unit: Some("relevance, 0 to 5".to_owned()),
        share: None,
        missing,
    }
}

fn maturity(meta: &Value, errors: &mut Vec<String>) -> Criterion {
    let maturity = record(
        meta,
        "maturity",
        |maturity: &Maturity| {
            filled("source", &maturity.source)?;
            for (field, level) in [("as_is", maturity.as_is), ("to_be", maturity.to_be)] {
                if let Some(level) = level {
                    on_scale(field, level)?;
                }
            }
            Ok(())
        },
        errors,
    );
    let as_is = maturity.as_ref().and_then(|maturity| maturity.as_is);
    let to_be = maturity.as_ref().and_then(|maturity| maturity.to_be);
    Criterion {
        name: "maturity",
        value: as_is
            .zip(to_be)
            .map(|(as_is, to_be)| (to_be - as_is).max(0.0)),
        unit: Some("levels below the target".to_owned()),
        share: None,
        missing: absent([("maturity.as_is", as_is), ("maturity.to_be", to_be)]),
    }
}

/// Evaluate one capability. [`scale`] fills the shares once every capability is evaluated.
pub fn assess(meta: &Value) -> Assessment {
    let mut errors = Vec::new();
    let kpis = records(meta, "kpis", Kpi::check, &mut errors);
    duplicates("kpis", kpis.iter().map(|kpi| kpi.key.as_str()), &mut errors);
    let heat_map = vec![
        cost(meta, &mut errors),
        strategic_importance(meta, &mut errors),
        maturity(meta, &mut errors),
    ];
    Assessment {
        kpis,
        heat_map,
        errors,
    }
}

/// The write rule: every record in `meta` is readable, sourced and on its scale.
pub fn validate(meta: &Value) -> Result<(), String> {
    let errors = assess(meta).errors;
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("; "))
    }
}

/// `meta` without the KPI readings. A reading is a measurement: it changes while the rest of the
/// capability stays as it was approved.
pub fn without_readings(meta: &Value) -> Value {
    let mut meta = meta.clone();
    if let Some(kpis) = meta.get_mut("kpis").and_then(Value::as_array_mut) {
        for kpi in kpis.iter_mut().filter_map(Value::as_object_mut) {
            kpi.remove("reading");
        }
    }
    meta
}

/// Fill the share of every criterion that has a value. Values in different units do not compare,
/// so such a criterion gets no share at all.
pub fn scale(assessments: &mut [&mut Assessment]) {
    for name in ["cost", "strategic_importance", "maturity"] {
        let mut measured: Vec<&mut Criterion> = assessments
            .iter_mut()
            .flat_map(|assessment| assessment.heat_map.iter_mut())
            .filter(|criterion| criterion.name == name && criterion.value.is_some())
            .collect();
        let units: BTreeSet<Option<String>> = measured
            .iter()
            .map(|criterion| criterion.unit.clone())
            .collect();
        if units.len() != 1 {
            continue;
        }
        let highest = measured
            .iter()
            .filter_map(|criterion| criterion.value)
            .fold(0.0, f64::max);
        for criterion in &mut measured {
            criterion.share = criterion
                .value
                .map(|value| if highest > 0.0 { value / highest } else { 0.0 });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn criterion<'a>(assessment: &'a Assessment, name: &str) -> &'a Criterion {
        assessment
            .heat_map
            .iter()
            .find(|criterion| criterion.name == name)
            .expect("a criterion")
    }

    fn measured(value: f64) -> Value {
        json!({ "value": value, "measured_at": "2027-01-02", "source": "a reading" })
    }

    /// A KPI with the required fields, a unit and `fields`.
    fn kpi(fields: Value) -> Value {
        let mut kpi = json!({ "key": "K", "indicator": "i", "source": "s", "unit": "%" });
        kpi.as_object_mut()
            .expect("an object")
            .extend(fields.as_object().expect("fields").clone());
        json!({ "kpis": [kpi] })
    }

    /// @verify=ARCHPK.114
    #[test]
    fn a_kpi_without_a_target_says_so_and_is_never_met() {
        let stored = |fields: Value| {
            let assessment = assess(&kpi(fields));
            assert_eq!(assessment.errors, Vec::<String>::new());
            assessment.kpis[0].clone()
        };
        let target =
            |direction: &str| json!({ "value": 50, "direction": direction, "source": "owner" });

        assert_eq!(stored(json!({})).status(), KpiStatus::NotMeasured);
        assert_eq!(
            stored(json!({ "target": target("at_least") })).status(),
            KpiStatus::NotMeasured
        );
        let open = stored(json!({ "baseline": measured(40.0) }));
        assert_eq!(open.status(), KpiStatus::NoTarget);
        assert_eq!(open.missing(), ["frequency", "method", "target"]);

        // The reading counts, not the baseline.
        let judged = |direction: &str| {
            stored(json!({
                "baseline": measured(40.0),
                "reading": measured(60.0),
                "target": target(direction),
            }))
            .status()
        };
        assert_eq!(judged("at_least"), KpiStatus::Met);
        assert_eq!(judged("at_most"), KpiStatus::Missed);
    }

    /// @verify=ARCHPK.115
    #[test]
    fn the_write_rule_refuses_a_value_without_source_unit_or_scale() {
        let unsourced = json!({ "value": 1, "direction": "at_least", "source": "" });
        let relevance = json!({ "goal": "GO-01", "relevance": 3, "weight": 0, "source": "s" });
        for (meta, part) in [
            (
                kpi(json!({ "target": unsourced })),
                "target.source must not be empty",
            ),
            (
                kpi(json!({ "unit": null, "baseline": measured(1.0) })),
                "a value needs a unit",
            ),
            (json!({ "kpis": {} }), "must be a list"),
            (json!({ "maturity": { "to_be": 4 } }), "source"),
            (
                json!({ "maturity": { "to_be": 6, "source": "s" } }),
                "to_be must be between 0 and 5",
            ),
            (
                json!({ "maturity": { "as_is": "BUILT", "source": "s" } }),
                "maturity: ",
            ),
            (
                json!({ "goal_relevance": [relevance] }),
                "weight must be greater than 0",
            ),
            (
                json!({ "it_cost": { "run": -1, "unit": "EUR", "source": "s" } }),
                "must not be negative",
            ),
        ] {
            let error = validate(&meta).expect_err("the write rule accepts a bad record");
            assert!(error.contains(part), "{meta}: {error}");
        }
        assert_eq!(validate(&json!({ "owner_role": "BCM" })), Ok(()));
    }

    /// @verify=ARCHPK.116
    #[test]
    fn a_heat_map_value_needs_every_input_and_is_scaled_within_the_read() {
        let mut first = assess(&json!({
            "goals": ["GO-01", "GO-09"],
            "goal_relevance": [
                { "goal": "GO-01", "relevance": 5, "weight": 3, "source": "s" },
                { "goal": "GO-09", "relevance": 1, "weight": 1, "source": "s" },
            ],
            "maturity": { "as_is": 2, "to_be": 4, "source": "s" },
            "it_cost": { "run": 10, "change": 20, "unit": "EUR per month", "source": "s" },
        }));
        let mut second = assess(&json!({
            "goals": ["GO-01", "GO-09"],
            "goal_relevance": [{ "goal": "GO-01", "relevance": 5, "weight": 1, "source": "s" }],
            "maturity": { "as_is": 3, "to_be": 4, "source": "s" },
            "it_cost": { "run": 10, "change": 5, "unit": "USD per month", "source": "s" },
        }));
        scale(&mut [&mut first, &mut second]);

        assert_eq!(criterion(&first, "strategic_importance").value, Some(4.0));
        let open = criterion(&second, "strategic_importance");
        assert_eq!((open.value, open.share), (None, None));
        assert_eq!(open.missing, ["goal_relevance.GO-09"]);

        assert_eq!(criterion(&first, "maturity").share, Some(1.0));
        assert_eq!(criterion(&second, "maturity").share, Some(0.5));

        // Euros and dollars do not compare.
        assert_eq!(criterion(&first, "cost").value, Some(30.0));
        assert_eq!(criterion(&first, "cost").share, None);

        let empty = assess(&json!({}));
        assert!(empty.heat_map.iter().all(|entry| entry.value.is_none()));
        assert!(empty.heat_map.iter().all(|entry| !entry.missing.is_empty()));
    }
}
