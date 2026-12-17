//! Decision-table compiler (`spec-ir rules`, conveyor#2912).
//!
//! Loads every `*.toml` decision table under `proof/rules/` (schema
//! `conveyor.decision-table/v1`), validates it strictly (unknown fact, value or outcome,
//! duplicate or invalid names, a missing default, and any shadowed/unreachable rule are
//! refused) and emits, per table, four deterministic artefacts:
//!
//! * `proof/lean/Conveyor/Rules/<Name>.lean` — a pure-core Lean module (imports nothing):
//!   inductive enum input types, `structure Facts`, `inductive Outcome`, `Outcome.all`, the
//!   total `decide : Facts → Outcome` in table order ending in the default, and `vectors : List
//!   (Facts × Outcome)` covering every input combination in canonical order;
//! * `proof/rules/<name>.json` — the canonical runtime table (`conveyor.rules-runtime/v1`);
//! * `proof/rules/<name>.vectors.json` — every input combination with its expected outcome
//!   (`conveyor.rules-vectors/v1`);
//! * `scripts/ci/<name>_rules.py` — a pure-Python target module (`TABLE` dict literal and a
//!   generated total `decide(...)`, no imports and no I/O), importable by `issue_contract.py`.
//!
//! Canonical order: inputs sorted by fact name; each input's domain is `[false, true]` for a
//! bool and its declared `values` order for an enum; combinations vary the last input fastest.
//! JSON is two-space pretty-printed with LF and one trailing newline; there are no timestamps
//! and no absolute paths.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// The schema version written into every decision table.
pub const DECISION_TABLE_SCHEMA: &str = "conveyor.decision-table/v1";

/// The schema version of `proof/rules/<name>.json`.
pub const RULES_RUNTIME_SCHEMA: &str = "conveyor.rules-runtime/v1";

/// The schema version of `proof/rules/<name>.vectors.json`.
pub const RULES_VECTORS_SCHEMA: &str = "conveyor.rules-vectors/v1";

/// Why the decision tables could not be parsed, validated, emitted, read or checked.
#[derive(Debug)]
pub enum RulesError {
    /// A filesystem read or write failed.
    Io {
        /// The path addressed.
        path: PathBuf,
        /// The underlying error.
        source: std::io::Error,
    },
    /// A decision table is malformed or fails validation.
    Table {
        /// The table file.
        path: PathBuf,
        /// The 1-based TOML line, when known.
        line: Option<usize>,
        /// What is wrong.
        message: String,
    },
    /// JSON serialisation failed.
    Serialize(serde_json::Error),
    /// A generated file is absent or differs from a fresh emission.
    Stale {
        /// The generated file.
        path: PathBuf,
        /// Whether the file is absent rather than differing.
        missing: bool,
    },
}

impl fmt::Display for RulesError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => write!(formatter, "{}: {source}", path.display()),
            Self::Table {
                path,
                line: Some(line),
                message,
            } => write!(formatter, "{}:{line}: {message}", path.display()),
            Self::Table {
                path,
                line: None,
                message,
            } => write!(formatter, "{}: {message}", path.display()),
            Self::Serialize(source) => write!(formatter, "cannot render the rules: {source}"),
            Self::Stale {
                path,
                missing: true,
            } => write!(formatter, "{} is absent", path.display()),
            Self::Stale {
                path,
                missing: false,
            } => write!(
                formatter,
                "{} is stale or differs from a fresh build; run `spec-ir rules --write`",
                path.display()
            ),
        }
    }
}

impl std::error::Error for RulesError {}

/// The kind of one decision-table input fact.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InputKind {
    /// A boolean fact; its canonical domain is `[false, true]`.
    Bool,
    /// An enum fact; its canonical domain is `values` in declaration order.
    Enum(Vec<String>),
}

/// One concrete value of a fact in a vector.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum FactValue {
    /// A bool fact's value.
    Bool(bool),
    /// An enum fact's value.
    Enum(String),
}

/// One ordered rule of a decision table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rule {
    /// Fact name to the string condition: `"true"`/`"false"` for bool facts, an enum value, or
    /// `"*"` (matches any value).
    pub when: BTreeMap<String, String>,
    /// The outcome name this rule returns when every condition matches.
    pub outcome: String,
}

/// One validated decision table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecisionTable {
    /// The table name (snake_case, equals the `.toml` file stem).
    pub name: String,
    /// The declared input facts, sorted by name.
    pub inputs: BTreeMap<String, InputKind>,
    /// The ordered outcome constructor names.
    pub outcomes: Vec<String>,
    /// The required fallback outcome, in `outcomes`.
    pub default: String,
    /// Rules in authored order; the first matching rule wins.
    pub rules: Vec<Rule>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawFile {
    schema: String,
    name: String,
    #[serde(default)]
    default: Option<String>,
    #[serde(default)]
    inputs: BTreeMap<String, RawInput>,
    outcomes: RawOutcomes,
    #[serde(default)]
    rule: Vec<RawRule>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawInput {
    kind: String,
    #[serde(default)]
    values: Option<Vec<String>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawOutcomes {
    values: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawRule {
    when: BTreeMap<String, String>,
    outcome: String,
}

/// Parse and validate one decision table from its TOML source.
///
/// `path` is used only for error messages. Every refusal names what is wrong: an unknown fact
/// or fact value, an unknown outcome, a missing default, duplicate or invalid names, and any
/// rule that no earlier-uncovered input combination reaches (shadowed/unreachable).
pub fn parse_table(source: &str, path: &Path) -> Result<DecisionTable, RulesError> {
    let table_error = |line: Option<usize>, message: String| RulesError::Table {
        path: path.to_path_buf(),
        line,
        message,
    };

    let raw: RawFile = toml::from_str(source).map_err(|error| {
        table_error(
            error.span().map(|span| line_of_offset(source, span.start)),
            format!("invalid decision table: {error}"),
        )
    })?;

    if raw.schema != DECISION_TABLE_SCHEMA {
        return Err(table_error(
            None,
            format!("schema `{}` is not `{DECISION_TABLE_SCHEMA}`", raw.schema),
        ));
    }
    if !is_snake_ident(&raw.name) || is_reserved_word(&raw.name) {
        return Err(table_error(
            None,
            format!(
                "table name `{}` is not a lowercase snake_case identifier",
                raw.name
            ),
        ));
    }

    let mut inputs = BTreeMap::new();
    let mut enum_types = BTreeSet::new();
    for (fact, spec) in &raw.inputs {
        if !is_snake_ident(fact) || is_reserved_word(fact) {
            return Err(table_error(
                None,
                format!("input name `{fact}` is not a lowercase snake_case identifier"),
            ));
        }
        match spec.kind.as_str() {
            "bool" => {
                if spec.values.is_some() {
                    return Err(table_error(
                        None,
                        format!("bool input `{fact}` takes no `values`"),
                    ));
                }
                inputs.insert(fact.clone(), InputKind::Bool);
            }
            "enum" => {
                let Some(values) = &spec.values else {
                    return Err(table_error(
                        None,
                        format!("enum input `{fact}` requires `values`"),
                    ));
                };
                if values.is_empty() {
                    return Err(table_error(
                        None,
                        format!("enum input `{fact}` has no `values`"),
                    ));
                }
                let mut seen = BTreeSet::new();
                for value in values {
                    if !is_snake_ident(value) || is_reserved_word(value) {
                        return Err(table_error(
                            None,
                            format!(
                                "enum value `{value}` of input `{fact}` is not a lowercase \
                                 snake_case identifier"
                            ),
                        ));
                    }
                    if !seen.insert(value.clone()) {
                        return Err(table_error(
                            None,
                            format!("duplicate enum value `{value}` in input `{fact}`"),
                        ));
                    }
                }
                let type_name = enum_type_name(fact);
                if is_reserved_word(&type_name) || !enum_types.insert(type_name.clone()) {
                    return Err(table_error(
                        None,
                        format!(
                            "enum type name `{type_name}` for input `{fact}` collides with \
                             another declaration"
                        ),
                    ));
                }
                inputs.insert(fact.clone(), InputKind::Enum(values.clone()));
            }
            other => {
                return Err(table_error(
                    None,
                    format!("unknown input kind `{other}` for `{fact}` (expected bool or enum)"),
                ));
            }
        }
    }

    let outcomes = &raw.outcomes.values;
    if outcomes.is_empty() {
        return Err(table_error(
            None,
            "no outcomes declared in [outcomes].values".to_string(),
        ));
    }
    let mut seen_outcomes = BTreeSet::new();
    for outcome in outcomes {
        if !is_outcome_ident(outcome) {
            return Err(table_error(
                None,
                format!(
                    "outcome `{outcome}` is not a Lean constructor identifier (uppercase first \
                     letter, then ASCII alphanumerics or `_`)"
                ),
            ));
        }
        if !seen_outcomes.insert(outcome.clone()) {
            return Err(table_error(
                None,
                format!("duplicate outcome `{outcome}` in [outcomes].values"),
            ));
        }
        if is_reserved_word(outcome) || enum_types.contains(outcome) {
            return Err(table_error(
                None,
                format!("outcome `{outcome}` collides with a generated declaration"),
            ));
        }
    }

    let Some(default) = raw.default else {
        return Err(table_error(
            None,
            "missing required `default` outcome".to_string(),
        ));
    };
    if default.is_empty() || !seen_outcomes.contains(&default) {
        return Err(table_error(
            None,
            format!("default outcome `{default}` is not declared in [outcomes].values"),
        ));
    }

    let mut rules = Vec::with_capacity(raw.rule.len());
    for (index, raw_rule) in raw.rule.into_iter().enumerate() {
        let number = index + 1;
        if !seen_outcomes.contains(&raw_rule.outcome) {
            return Err(table_error(
                None,
                format!("rule {number}: unknown outcome `{}`", raw_rule.outcome),
            ));
        }
        let mut when = BTreeMap::new();
        for (fact, value) in raw_rule.when {
            let Some(kind) = inputs.get(&fact) else {
                return Err(table_error(
                    None,
                    format!("rule {number}: unknown fact `{fact}`"),
                ));
            };
            if value != "*" {
                match kind {
                    InputKind::Bool => {
                        if value != "true" && value != "false" {
                            return Err(table_error(
                                None,
                                format!(
                                    "rule {number}: invalid value `{value}` for bool fact \
                                     `{fact}` (expected \"true\", \"false\" or \"*\")"
                                ),
                            ));
                        }
                    }
                    InputKind::Enum(values) => {
                        if !values.iter().any(|candidate| candidate == &value) {
                            return Err(table_error(
                                None,
                                format!("rule {number}: unknown value `{value}` for fact `{fact}`"),
                            ));
                        }
                    }
                }
            }
            when.insert(fact, value);
        }
        rules.push(Rule {
            when,
            outcome: raw_rule.outcome,
        });
    }

    let table = DecisionTable {
        name: raw.name,
        inputs,
        outcomes: outcomes.clone(),
        default,
        rules,
    };

    // No rule may be unreachable: every rule must match at least one combination that no
    // earlier rule matched.
    let combos = combinations(&table);
    let mut covered = vec![false; combos.len()];
    for (index, rule) in table.rules.iter().enumerate() {
        let reachable = combos
            .iter()
            .enumerate()
            .any(|(combo_index, combo)| !covered[combo_index] && rule_matches(rule, combo));
        if !reachable {
            return Err(table_error(
                None,
                format!(
                    "rule {} (outcome `{}`) is shadowed by earlier rules and can never fire",
                    index + 1,
                    rule.outcome
                ),
            ));
        }
        for (combo_index, combo) in combos.iter().enumerate() {
            if rule_matches(rule, combo) {
                covered[combo_index] = true;
            }
        }
    }

    Ok(table)
}

/// Load one decision table from `path`, checking its `name` equals the file stem.
pub fn load_table(path: &Path) -> Result<DecisionTable, RulesError> {
    let source = fs::read_to_string(path).map_err(|source| RulesError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    let table = parse_table(&source, path)?;
    let stem = path.file_stem().and_then(OsStr::to_str).unwrap_or("");
    if table.name != stem {
        return Err(RulesError::Table {
            path: path.to_path_buf(),
            line: None,
            message: format!(
                "table name `{}` does not match file stem `{stem}`",
                table.name
            ),
        });
    }
    Ok(table)
}

/// Load every `*.toml` decision table under `table_dir`, sorted by table name.
pub fn build_rules(table_dir: &Path) -> Result<Vec<DecisionTable>, RulesError> {
    let entries = fs::read_dir(table_dir).map_err(|source| RulesError::Io {
        path: table_dir.to_path_buf(),
        source,
    })?;
    let mut files = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|source| RulesError::Io {
            path: table_dir.to_path_buf(),
            source,
        })?;
        let path = entry.path();
        if path.extension() == Some(OsStr::new("toml")) && path.is_file() {
            files.push(path);
        }
    }
    files.sort();
    if files.is_empty() {
        return Err(RulesError::Table {
            path: table_dir.to_path_buf(),
            line: None,
            message: "no decision tables (*.toml)".to_string(),
        });
    }
    let mut tables = Vec::with_capacity(files.len());
    let mut seen = BTreeSet::new();
    for path in files {
        let table = load_table(&path)?;
        if !seen.insert(table.name.clone()) {
            return Err(RulesError::Table {
                path: path.clone(),
                line: None,
                message: format!("duplicate decision table `{}`", table.name),
            });
        }
        tables.push(table);
    }
    tables.sort_by(|left, right| left.name.cmp(&right.name));
    Ok(tables)
}

/// Every input combination in canonical order: inputs sorted by name, bool domain
/// `[false, true]`, enum domain in declared order, last input varying fastest.
pub fn combinations(table: &DecisionTable) -> Vec<BTreeMap<String, FactValue>> {
    let mut result: Vec<BTreeMap<String, FactValue>> = vec![BTreeMap::new()];
    for (name, kind) in &table.inputs {
        let domain: Vec<FactValue> = match kind {
            InputKind::Bool => vec![FactValue::Bool(false), FactValue::Bool(true)],
            InputKind::Enum(values) => values.iter().cloned().map(FactValue::Enum).collect(),
        };
        let mut next = Vec::with_capacity(result.len() * domain.len());
        for prefix in &result {
            for value in &domain {
                let mut row = prefix.clone();
                row.insert(name.clone(), value.clone());
                next.push(row);
            }
        }
        result = next;
    }
    result
}

fn rule_matches(rule: &Rule, facts: &BTreeMap<String, FactValue>) -> bool {
    rule.when.iter().all(|(fact, condition)| {
        if condition == "*" {
            return true;
        }
        match facts.get(fact) {
            Some(FactValue::Bool(actual)) => *actual == (condition == "true"),
            Some(FactValue::Enum(actual)) => actual == condition,
            None => false,
        }
    })
}

/// Evaluate one complete fact assignment: first matching rule, else the default.
pub fn evaluate(table: &DecisionTable, facts: &BTreeMap<String, FactValue>) -> String {
    for rule in &table.rules {
        if rule_matches(rule, facts) {
            return rule.outcome.clone();
        }
    }
    table.default.clone()
}

/// `verify_route` → `VerifyRoute`.
pub fn lean_module_name(name: &str) -> String {
    name.split('_')
        .filter(|segment| !segment.is_empty())
        .map(capitalise)
        .collect()
}

/// `test_target` → `TestTarget`.
fn enum_type_name(fact: &str) -> String {
    lean_module_name(fact)
}

fn capitalise(segment: &str) -> String {
    let mut chars = segment.chars();
    let Some(first) = chars.next() else {
        return String::new();
    };
    let mut out = String::new();
    out.extend(first.to_uppercase());
    out.extend(chars.flat_map(char::to_lowercase));
    out
}

#[derive(Serialize)]
struct RuntimeInput<'a> {
    name: &'a str,
    kind: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    values: Option<&'a [String]>,
}

fn runtime_inputs(table: &DecisionTable) -> Vec<RuntimeInput<'_>> {
    table
        .inputs
        .iter()
        .map(|(name, kind)| match kind {
            InputKind::Bool => RuntimeInput {
                name: name.as_str(),
                kind: "bool",
                values: None,
            },
            InputKind::Enum(values) => RuntimeInput {
                name: name.as_str(),
                kind: "enum",
                values: Some(values.as_slice()),
            },
        })
        .collect()
}

#[derive(Serialize)]
struct RuntimeRule<'a> {
    when: BTreeMap<&'a str, &'a str>,
    outcome: &'a str,
}

fn runtime_rules(table: &DecisionTable) -> Vec<RuntimeRule<'_>> {
    table
        .rules
        .iter()
        .map(|rule| RuntimeRule {
            when: rule
                .when
                .iter()
                .filter(|(_, value)| value.as_str() != "*")
                .map(|(fact, value)| (fact.as_str(), value.as_str()))
                .collect(),
            outcome: rule.outcome.as_str(),
        })
        .collect()
}

#[derive(Serialize)]
struct RuntimeDoc<'a> {
    schema: &'a str,
    name: &'a str,
    inputs: Vec<RuntimeInput<'a>>,
    outcomes: &'a [String],
    default: &'a str,
    rules: Vec<RuntimeRule<'a>>,
}

/// Render `proof/rules/<name>.json`: canonical runtime table, two-space JSON, LF, trailing
/// newline.
pub fn render_runtime_json(table: &DecisionTable) -> Result<Vec<u8>, RulesError> {
    let document = RuntimeDoc {
        schema: RULES_RUNTIME_SCHEMA,
        name: &table.name,
        inputs: runtime_inputs(table),
        outcomes: &table.outcomes,
        default: &table.default,
        rules: runtime_rules(table),
    };
    let mut text = serde_json::to_string_pretty(&document).map_err(RulesError::Serialize)?;
    text.push('\n');
    Ok(text.into_bytes())
}

#[derive(Serialize)]
struct VectorEntry {
    facts: serde_json::Map<String, serde_json::Value>,
    outcome: String,
}

#[derive(Serialize)]
struct VectorsDoc<'a> {
    schema: &'a str,
    name: &'a str,
    inputs: Vec<RuntimeInput<'a>>,
    vectors: Vec<VectorEntry>,
}

/// Render `proof/rules/<name>.vectors.json`: every input combination in canonical order with
/// the outcome the table assigns.
pub fn render_vectors_json(table: &DecisionTable) -> Result<Vec<u8>, RulesError> {
    let vectors = combinations(table)
        .into_iter()
        .map(|facts| {
            let outcome = evaluate(table, &facts);
            let mut map = serde_json::Map::new();
            for (name, value) in &facts {
                map.insert(
                    name.clone(),
                    match value {
                        FactValue::Bool(actual) => serde_json::Value::Bool(*actual),
                        FactValue::Enum(text) => serde_json::Value::String(text.clone()),
                    },
                );
            }
            VectorEntry {
                facts: map,
                outcome,
            }
        })
        .collect();
    let document = VectorsDoc {
        schema: RULES_VECTORS_SCHEMA,
        name: &table.name,
        inputs: runtime_inputs(table),
        vectors,
    };
    let mut text = serde_json::to_string_pretty(&document).map_err(RulesError::Serialize)?;
    text.push('\n');
    Ok(text.into_bytes())
}

fn lean_condition(rule: &Rule, inputs: &BTreeMap<String, InputKind>) -> String {
    let mut parts = Vec::new();
    for (fact, value) in &rule.when {
        if value == "*" {
            continue;
        }
        match inputs.get(fact) {
            Some(InputKind::Bool) => parts.push(format!("f.{fact} = {value}")),
            Some(InputKind::Enum(_)) => {
                parts.push(format!("f.{fact} = {}.{}", enum_type_name(fact), value));
            }
            None => {}
        }
    }
    if parts.is_empty() {
        "True".to_string()
    } else {
        parts.join(" ∧ ")
    }
}

fn lean_facts(facts: &BTreeMap<String, FactValue>, inputs: &BTreeMap<String, InputKind>) -> String {
    let mut fields = Vec::new();
    for name in inputs.keys() {
        let value = match facts.get(name) {
            Some(FactValue::Bool(true)) => "true".to_string(),
            Some(FactValue::Bool(false)) => "false".to_string(),
            Some(FactValue::Enum(text)) => format!("{}.{}", enum_type_name(name), text),
            None => continue,
        };
        fields.push(format!("{name} := {value}"));
    }
    format!("{{ {} }}", fields.join(", "))
}

/// Render `proof/lean/Conveyor/Rules/<Name>.lean`: pure-core Lean importing nothing.
pub fn render_lean(table: &DecisionTable) -> Vec<u8> {
    let module = lean_module_name(&table.name);
    let mut out = String::new();
    out.push_str("/- generated by `cargo run -p conveyor-spec-ir -- rules`; do not edit -/\n\n");
    out.push_str(&format!("namespace Conveyor.Rules.{module}\n\n"));

    for (name, kind) in &table.inputs {
        if let InputKind::Enum(values) = kind {
            let type_name = enum_type_name(name);
            out.push_str(&format!(
                "/-- The `{name}` input. -/\ninductive {type_name} where\n"
            ));
            for value in values {
                out.push_str(&format!("  | {value}\n"));
            }
            out.push_str("  deriving DecidableEq, BEq, Repr\n\n");
        }
    }

    out.push_str("/-- The decision-table inputs. -/\nstructure Facts where\n");
    for (name, kind) in &table.inputs {
        let kind_name = match kind {
            InputKind::Bool => "Bool".to_string(),
            InputKind::Enum(_) => enum_type_name(name),
        };
        out.push_str(&format!("  {name} : {kind_name}\n"));
    }
    out.push_str("  deriving DecidableEq, BEq, Repr\n\n");

    out.push_str("/-- The decision-table outcomes. -/\ninductive Outcome where\n");
    for outcome in &table.outcomes {
        out.push_str(&format!("  | {outcome}\n"));
    }
    out.push_str("  deriving DecidableEq, BEq, Repr\n\n");

    out.push_str("/-- Every outcome, in declaration order. -/\n");
    out.push_str("def Outcome.all : List Outcome :=\n  [");
    let outcome_names: Vec<String> = table
        .outcomes
        .iter()
        .map(|outcome| format!("Outcome.{outcome}"))
        .collect();
    out.push_str(&outcome_names.join(", "));
    out.push_str("]\n\n");

    out.push_str(
        "/-- The total decision function: rules in table order, ending in the default. -/\n",
    );
    out.push_str("def decide (f : Facts) : Outcome :=\n");
    if table.rules.is_empty() {
        out.push_str(&format!("  Outcome.{}\n", table.default));
    } else {
        for (index, rule) in table.rules.iter().enumerate() {
            let condition = lean_condition(rule, &table.inputs);
            if index == 0 {
                out.push_str(&format!("  if {condition} then\n"));
            } else {
                out.push_str(&format!("  else if {condition} then\n"));
            }
            out.push_str(&format!("    Outcome.{}\n", rule.outcome));
        }
        out.push_str(&format!("  else\n    Outcome.{}\n", table.default));
    }
    out.push('\n');

    out.push_str(
        "/-- Every input combination with the outcome the table assigns (canonical order). -/\n",
    );
    out.push_str("def vectors : List (Facts × Outcome) :=\n  [");
    let combos = combinations(table);
    for (index, facts) in combos.iter().enumerate() {
        let outcome = evaluate(table, facts);
        let literal = lean_facts(facts, &table.inputs);
        if index == 0 {
            out.push_str(&format!("({literal}, Outcome.{outcome})"));
        } else {
            out.push_str(&format!(",\n    ({literal}, Outcome.{outcome})"));
        }
    }
    out.push_str("\n  ]\n\n");
    out.push_str(&format!("end Conveyor.Rules.{module}\n"));
    out.into_bytes()
}

fn py_string(value: &str) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "\"\"".to_string())
}

fn py_condition(rule: &Rule, inputs: &BTreeMap<String, InputKind>) -> String {
    let mut parts = Vec::new();
    for (fact, value) in &rule.when {
        if value == "*" {
            continue;
        }
        match inputs.get(fact) {
            Some(InputKind::Bool) => {
                if value == "false" {
                    parts.push(format!("not {fact}"));
                } else {
                    parts.push(fact.clone());
                }
            }
            Some(InputKind::Enum(_)) => {
                parts.push(format!("{fact} == {}", py_string(value)));
            }
            None => {}
        }
    }
    if parts.is_empty() {
        "True".to_string()
    } else {
        parts.join(" and ")
    }
}

/// Render `scripts/ci/<name>_rules.py`: a pure Python module with a `TABLE` dict literal and a
/// total `decide(...)` in table order. No imports and no I/O.
pub fn render_python(table: &DecisionTable) -> Vec<u8> {
    let mut out = String::new();
    out.push_str("#!/usr/bin/env python3\n");
    out.push_str("\"\"\"Generated from proof/rules/");
    out.push_str(&table.name);
    out.push_str(".toml by `cargo run -p conveyor-spec-ir -- rules`; do not edit.\n\n");
    out.push_str("Pure decision table: no imports, no file, network or clock access.\n\"\"\"\n\n");

    out.push_str("TABLE = {\n");
    out.push_str(&format!(
        "    \"schema\": {},\n",
        py_string(RULES_RUNTIME_SCHEMA)
    ));
    out.push_str(&format!("    \"name\": {},\n", py_string(&table.name)));
    out.push_str("    \"inputs\": [\n");
    for (name, kind) in &table.inputs {
        match kind {
            InputKind::Bool => {
                out.push_str(&format!(
                    "        {{\"name\": {}, \"kind\": \"bool\"}},\n",
                    py_string(name)
                ));
            }
            InputKind::Enum(values) => {
                let listed: Vec<String> = values.iter().map(|value| py_string(value)).collect();
                out.push_str(&format!(
                    "        {{\"name\": {}, \"kind\": \"enum\", \"values\": [{}]}},\n",
                    py_string(name),
                    listed.join(", ")
                ));
            }
        }
    }
    out.push_str("    ],\n");
    let listed_outcomes: Vec<String> = table
        .outcomes
        .iter()
        .map(|value| py_string(value))
        .collect();
    out.push_str(&format!(
        "    \"outcomes\": [{}],\n",
        listed_outcomes.join(", ")
    ));
    out.push_str(&format!(
        "    \"default\": {},\n",
        py_string(&table.default)
    ));
    out.push_str("    \"rules\": [\n");
    for rule in &table.rules {
        let conditions: Vec<String> = rule
            .when
            .iter()
            .filter(|(_, value)| value.as_str() != "*")
            .map(|(fact, value)| format!("{}: {}", py_string(fact), py_string(value)))
            .collect();
        out.push_str(&format!(
            "        {{\"when\": {{{}}}, \"outcome\": {}}},\n",
            conditions.join(", "),
            py_string(&rule.outcome)
        ));
    }
    out.push_str("    ],\n}\n\n");

    if table.inputs.is_empty() {
        out.push_str("def decide() -> str:\n");
    } else {
        out.push_str("def decide(\n    *,\n");
        for (name, kind) in &table.inputs {
            let annotation = match kind {
                InputKind::Bool => "bool",
                InputKind::Enum(_) => "str",
            };
            out.push_str(&format!("    {name}: {annotation},\n"));
        }
        out.push_str(") -> str:\n");
    }
    for rule in &table.rules {
        let condition = py_condition(rule, &table.inputs);
        out.push_str(&format!(
            "    if {condition}:\n        return {}\n",
            py_string(&rule.outcome)
        ));
    }
    out.push_str(&format!("    return {}\n", py_string(&table.default)));
    out.into_bytes()
}

fn output_files(
    table: &DecisionTable,
    lean_dir: &Path,
    data_dir: &Path,
    python_dir: &Path,
) -> Result<Vec<(PathBuf, Vec<u8>)>, RulesError> {
    Ok(vec![
        (
            lean_dir.join(format!("{}.lean", lean_module_name(&table.name))),
            render_lean(table),
        ),
        (
            data_dir.join(format!("{}.json", table.name)),
            render_runtime_json(table)?,
        ),
        (
            data_dir.join(format!("{}.vectors.json", table.name)),
            render_vectors_json(table)?,
        ),
        (
            python_dir.join(format!("{}_rules.py", table.name)),
            render_python(table),
        ),
    ])
}

/// Write every generated artefact for `tables`, creating parent directories as needed.
pub fn write_rules_outputs(
    tables: &[DecisionTable],
    lean_dir: &Path,
    data_dir: &Path,
    python_dir: &Path,
) -> Result<(), RulesError> {
    for table in tables {
        for (path, bytes) in output_files(table, lean_dir, data_dir, python_dir)? {
            write_bytes(&path, &bytes)?;
        }
    }
    Ok(())
}

/// Rebuild every generated artefact in memory and fail when any committed file is absent or
/// differs; write nothing.
pub fn check_rules_outputs(
    tables: &[DecisionTable],
    lean_dir: &Path,
    data_dir: &Path,
    python_dir: &Path,
) -> Result<(), RulesError> {
    for table in tables {
        for (path, fresh) in output_files(table, lean_dir, data_dir, python_dir)? {
            match fs::read(&path) {
                Ok(committed) => {
                    if committed != fresh {
                        return Err(RulesError::Stale {
                            path,
                            missing: false,
                        });
                    }
                }
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                    return Err(RulesError::Stale {
                        path,
                        missing: true,
                    });
                }
                Err(source) => return Err(RulesError::Io { path, source }),
            }
        }
    }
    Ok(())
}

fn is_snake_ident(name: &str) -> bool {
    let mut chars = name.chars();
    matches!(chars.next(), Some(first) if first.is_ascii_lowercase())
        && chars.all(|character| {
            character.is_ascii_lowercase() || character.is_ascii_digit() || character == '_'
        })
}

fn is_outcome_ident(name: &str) -> bool {
    let mut chars = name.chars();
    matches!(chars.next(), Some(first) if first.is_ascii_uppercase())
        && chars.all(|character| character.is_ascii_alphanumeric() || character == '_')
}

const LEAN_KEYWORDS: &[&str] = &[
    "if",
    "then",
    "else",
    "match",
    "with",
    "fun",
    "let",
    "in",
    "do",
    "have",
    "show",
    "from",
    "by",
    "at",
    "def",
    "theorem",
    "structure",
    "inductive",
    "namespace",
    "end",
    "open",
    "import",
    "where",
    "deriving",
    "private",
    "protected",
    "mutual",
    "partial",
    "unsafe",
    "class",
    "instance",
    "example",
    "axiom",
    "constant",
    "opaque",
    "abbrev",
    "variable",
    "universe",
    "section",
    "macro",
    "syntax",
    "elab",
    "attribute",
    "set_option",
    "rec",
    "termination_by",
    "decreasing_by",
    "forall",
    "exists",
    "True",
    "False",
];

fn is_reserved_word(name: &str) -> bool {
    LEAN_KEYWORDS.contains(&name)
        || matches!(name, "f" | "Facts" | "Outcome" | "decide" | "vectors")
}

fn write_bytes(path: &Path, bytes: &[u8]) -> Result<(), RulesError> {
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent).map_err(|source| RulesError::Io {
            path: parent.to_path_buf(),
            source,
        })?;
    }
    fs::write(path, bytes).map_err(|source| RulesError::Io {
        path: path.to_path_buf(),
        source,
    })
}

fn line_of_offset(text: &str, offset: usize) -> usize {
    text[..offset.min(text.len())]
        .bytes()
        .filter(|byte| *byte == b'\n')
        .count()
        + 1
}
