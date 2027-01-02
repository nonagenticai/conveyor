//! T7 (SPEC_V2 §5.8, D69): the work-package spec's BDD story, its Gherkin acceptance, the
//! INVEST Definition of Ready and the acceptance-based Definition of Done.
//!
//! A work package is one card carrying exactly one spec: `As a <role>, I want <capability>, so
//! that <value>`, a Gherkin `feature` with a `@verify=<id>` tag on every scenario, the six
//! INVEST criteria each with the work package's own evidence, and a DoD *derived* from the
//! `card_done` gate's evidence — never authored. This module owns the pure rules. The doors
//! that call them are `cards.spec_put` (writes), `runs.create` (the DoR refusal) and
//! `assert_card_done_tx` (the DoD refusal); the database CHECK is the second door.
//!
//! **Parsing.** `feature` is parsed by the cucumber-rs `gherkin` crate, so the spec and the
//! issue contract share one grammar. The authored text is stored; [`validate`] returns the
//! derived `{key, name, given[], when[], then[], verify, steps[]}` form, where `steps` keeps each
//! step's resolved kind, text, docstring and data table in authored order. `Scenario Outline` is
//! expanded at parse time: one scenario per example row, with `<column>` placeholders substituted
//! in the name and the steps' text, and the row's cells appended to the name
//! (`"name [cell, cell]"`) so
//! every row has a distinct key. The key is the slug of the expanded scenario name and is
//! stable for the life of the spec; a duplicate key is refused because evidence could not name
//! one scenario unambiguously.
//!
//! **DoR and DoD are separate gates.** [`readiness`] is asked at run start; [`dod`] is asked
//! when a card enters a `done` list. Neither is folded into [`validate`], so a spec's structure
//! can be read without deciding that the work is ready to start or done.

use std::collections::HashSet;

use gherkin::{Feature, GherkinEnv, StepType};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use thiserror::Error;

/// The six INVEST criteria, lowercase, in the order the specification lists them.
pub const DOR_CRITERIA: [&str; 6] = [
    "independent",
    "negotiable",
    "valuable",
    "estimable",
    "small",
    "testable",
];

/// The authored input to one work-package spec (`cards.spec_put`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkPackageSpecIn {
    /// The story's `As a <role>` clause.
    pub story_persona: String,
    /// The story's `I want <capability>` clause.
    pub story_action: String,
    /// The story's `so that <value>` clause.
    pub story_benefit: String,
    /// The Gherkin feature document, exactly as authored.
    pub feature: String,
    /// The definition of ready: `{criterion: {met: bool, evidence: String}}`.
    pub dor: Value,
}

/// One parsed step with the structure Gherkin attaches to it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScenarioStep {
    /// The resolved step type: `given`, `when` or `then` (an `And`/`But` keeps its context).
    pub kind: String,
    /// The step text, outline placeholders substituted.
    pub text: String,
    /// The step's docstring, when it carries one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub docstring: Option<String>,
    /// The step's data table rows (first row = header), when it carries one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub table: Option<Vec<Vec<String>>>,
}

/// One parsed acceptance scenario.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Scenario {
    /// The slug of [`Self::name`]; the stable id evidence and steps reference.
    pub key: String,
    /// The scenario name, after outline substitution.
    pub name: String,
    /// The `Given` steps' text (an `And`/`But` continuation keeps its leading type).
    pub given: Vec<String>,
    /// The `When` steps' text.
    pub when: Vec<String>,
    /// The `Then` steps' text.
    pub then: Vec<String>,
    /// The id named by the scenario's `@verify=<id>` tag.
    pub verify: String,
    /// The test named by the scenario's `@test=<file>::<name>` tag: the only one that may prove it
    /// by a CI result.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub test: Option<String>,
    /// The scenario's steps in order, each with its docstring and data table.
    #[serde(default)]
    pub steps: Vec<ScenarioStep>,
}

/// The SHA-256 of the story clauses, canonical JSON, lower-case hex.
pub fn story_sha256(persona: &str, action: &str, benefit: &str) -> String {
    crate::compare::content_hash(&serde_json::json!({
        "persona": persona,
        "action": action,
        "benefit": benefit,
    }))
}

/// The SHA-256 of the authored feature text's UTF-8 bytes, lower-case hex.
pub fn feature_sha256(feature: &str) -> String {
    let digest = Sha256::digest(feature.as_bytes());
    let mut encoded = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(encoded, "{byte:02x}");
    }
    encoded
}

/// The SHA-256 of the canonical INVEST Definition-of-Ready document, lower-case hex.
pub fn dor_sha256(dor: &Value) -> String {
    crate::compare::content_hash(dor)
}

/// The pinned work-package spec digest: SHA-256 over the story, feature and DoR digests.
///
/// This is the digest a Lean scenario-contract certificate pins (`spec_sha256`). Editing any
/// part of the stored spec changes it, so a proof against the old spec is stale rather than
/// silently accepted against the edited card.
pub fn spec_sha256(
    persona: &str,
    action: &str,
    benefit: &str,
    feature: &str,
    dor: &Value,
) -> String {
    crate::compare::content_hash(&serde_json::json!({
        "story_sha256": story_sha256(persona, action, benefit),
        "feature_sha256": feature_sha256(feature),
        "dor_sha256": dor_sha256(dor),
    }))
}

/// One derived Definition-of-Done row: exactly one per scenario.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DodRow {
    /// The scenario key this row judges.
    pub scenario: String,
    /// Whether the evidence names this key with a run or step of the card.
    pub verified: bool,
    /// The evidence objects that verify the scenario.
    pub evidence: Vec<Value>,
}

/// The selected scenario as a one-scenario Gherkin document the browser executor can run.
///
/// Card mode resolves the scenario after [`validate`] has expanded outlines, so the steps here
/// are concrete: an example row's placeholders are already substituted. The `@verify` tag is
/// kept for a reader; the executor skips `@` lines. This is the one projection the action and
/// the executor's own browser test share (conveyor#1589 P2).
pub fn selected_scenario_feature(scenario: &Scenario) -> String {
    let mut document = format!(
        "Feature: the card's selected scenario\n\n  @verify={}\n  Scenario: {}\n",
        scenario.verify, scenario.name
    );
    for step in &scenario.given {
        document.push_str(&format!("    Given {step}\n"));
    }
    for step in &scenario.when {
        document.push_str(&format!("    When {step}\n"));
    }
    for step in &scenario.then {
        document.push_str(&format!("    Then {step}\n"));
    }
    document
}

/// Why a work-package spec is refused.
///
/// The actions map these to the typed 422 codes §5.8 names:
/// [`Self::StoryIncomplete`] and [`Self::ScenariosMissing`] carry their own codes,
/// [`Self::ScenarioInvalid`] is a missing acceptance scenario, and [`Self::DorUnmet`] is the
/// run-start refusal.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum SpecError {
    /// One of the three story clauses is blank.
    #[error("the user story is incomplete")]
    StoryIncomplete,
    /// The feature parses but expands to no scenario at all.
    #[error("the feature has no scenarios")]
    ScenariosMissing,
    /// A scenario is not acceptance: the feature does not parse, the document holds a second
    /// `Feature`, a scenario has no non-blank `@verify=<id>` tag, a given/when/then clause is
    /// empty, or two scenarios share a key.
    #[error("invalid scenario: {0}")]
    ScenarioInvalid(String),
    /// A Definition-of-Ready criterion is absent or malformed, or carries no evidence.
    #[error("definition of ready unmet: {0}")]
    DorUnmet(String),
}

/// Parse and validate the authored spec.
///
/// Requires three non-blank story clauses, exactly one `Feature`, at least one scenario (after
/// `Scenario Outline` expansion), non-empty Given/When/Then on every scenario, a non-blank
/// `@verify=<id>` tag on every scenario, and one unique key per scenario.
///
/// The Definition of Ready is [`readiness`]'s job and the Definition of Done is [`dod`]'s: they
/// are separate refusals at run start and at the `done` list.
pub fn validate(input: &WorkPackageSpecIn) -> Result<Vec<Scenario>, SpecError> {
    if [
        &input.story_persona,
        &input.story_action,
        &input.story_benefit,
    ]
    .iter()
    .any(|clause| clause.trim().is_empty())
    {
        return Err(SpecError::StoryIncomplete);
    }

    parse_feature(&input.feature)
}

/// Parse one authored Gherkin feature into its acceptance scenarios.
///
/// This is [`validate`]'s feature half without the story clauses: it requires exactly one
/// `Feature`, at least one scenario (after `Scenario Outline` expansion), non-empty
/// Given/When/Then on every scenario, a non-blank `@verify=<id>` tag on every scenario, and one
/// unique key per scenario. It is the entry point of the spec IR (conveyor#2335 C1), which turns
/// committed feature files into the deterministic form later cards generate Lean statements from.
pub fn parse_feature(feature: &str) -> Result<Vec<Scenario>, SpecError> {
    // `Feature::parse` appends a newline when the input lacks one, and the parsed span is an
    // offset into *that* string. Normalise here so the span also addresses our own text.
    let mut document = feature.to_owned();
    if !document.ends_with('\n') {
        document.push('\n');
    }
    // Refuse a second top-level Feature before the parser's generic error: the grammar accepts
    // the trailing keyword, so the precise message would otherwise be lost.
    if document
        .lines()
        .filter(|line| line.starts_with("Feature:"))
        .count()
        > 1
    {
        return Err(SpecError::ScenarioInvalid(
            "the document carries more than one Feature".to_owned(),
        ));
    }
    let feature = Feature::parse(&document, GherkinEnv::default()).map_err(|error| {
        SpecError::ScenarioInvalid(format!("the feature does not parse: {error}"))
    })?;
    if !is_single_feature(&feature, &document) {
        return Err(SpecError::ScenarioInvalid(
            "the document carries more than one Feature".to_owned(),
        ));
    }
    // A Background cannot be represented in the one-scenario document card mode sends to the
    // browser executor, and dropping it would run the scenario without the preconditions its
    // author declared — the executor refuses `Background` by name for a raw feature. Refuse it
    // where a spec becomes valid, so card mode can never report `executed` for steps that never
    // ran. gherkin keeps a `Rule`-scoped background on the rule, not the feature, so both
    // levels are judged: a rule's scenarios are flattened into the spec, and its background
    // would be dropped with them. Stored specs from before this check fail card mode the same
    // way, typed.
    if feature.background.is_some() || feature.rules.iter().any(|rule| rule.background.is_some()) {
        return Err(SpecError::ScenarioInvalid(
            "a Background is not supported: the executor runs one scenario per job and would \
             drop its steps"
                .to_owned(),
        ));
    }

    let mut raw: Vec<&gherkin::Scenario> = feature.scenarios.iter().collect();
    for rule in &feature.rules {
        raw.extend(rule.scenarios.iter());
    }

    // The `@verify` id is a citation the DoD gate accepts (SPEC_V2 §5.8), so two authored
    // scenarios carrying one id make the citation ambiguous and are refused. Judge this before
    // expansion: a `Scenario Outline`'s expanded rows share the outline's tag by design and are
    // one authored scenario.
    let mut authored_verify_ids = HashSet::with_capacity(raw.len());
    for scenario in &raw {
        if let Some(id) = verify_id(&scenario.tags)
            && !authored_verify_ids.insert(id.clone())
        {
            return Err(SpecError::ScenarioInvalid(format!(
                "duplicate @verify id '{id}'"
            )));
        }
    }

    let mut scenarios = Vec::new();
    for scenario in raw {
        scenarios.extend(expand(scenario)?);
    }
    if scenarios.is_empty() {
        return Err(SpecError::ScenariosMissing);
    }

    let mut keys = HashSet::with_capacity(scenarios.len());
    for scenario in &scenarios {
        if !keys.insert(scenario.key.clone()) {
            return Err(SpecError::ScenarioInvalid(format!(
                "duplicate scenario key '{}'",
                scenario.key
            )));
        }
    }
    Ok(scenarios)
}

/// Judge the six INVEST criteria of a Definition of Ready.
///
/// Every one of [`DOR_CRITERIA`] must be present, an object `{met: bool, evidence: String}`,
/// with non-blank evidence. Returns `Ok(true)` only when all six are `met`; a criterion that is
/// `met: false` yields `Ok(false)` (the gate refuses), while an absent or malformed criterion —
/// including blank evidence — is [`SpecError::DorUnmet`].
///
/// **The rule evidence is checked, not the caller's `met` boolean** (SPEC_V2 §5.8). A criterion
/// whose evidence contradicts its rule is refused naming the criterion, whether or not the
/// caller wrote `met: true`:
///
/// * `independent` carries the no-open-blocked-by rule: a structured `blocked_by` must be
///   empty (or hold only closed/done/resolved/cancelled entries), and a prose evidence that
///   names an un-negated `blocked-by` is refused; evidence that carries neither a structured
///   `blocked_by` nor a no-blocker statement is refused as no rule evidence;
/// * `valuable` names a benefit: a structured `benefit` (when present) must be non-blank, and
///   prose evidence must name the benefit (or the story's `so that`) and not negate it;
/// * `estimable` names the baseline and every file: structured `baseline` must be non-blank
///   and structured `files` a non-empty list of non-blank names, or prose evidence must name
///   both a baseline and files (and not negate either).
///
/// Extra keys are ignored: a card type may add criteria and never remove one.
pub fn readiness(dor: &Value) -> Result<bool, SpecError> {
    let object = dor.as_object().ok_or_else(|| {
        SpecError::DorUnmet("the definition of ready must be an object".to_owned())
    })?;
    let mut ready = true;
    for criterion in DOR_CRITERIA {
        let entry = object
            .get(criterion)
            .ok_or_else(|| SpecError::DorUnmet(format!("missing criterion '{criterion}'")))?;
        let entry = entry.as_object().ok_or_else(|| {
            SpecError::DorUnmet(format!("criterion '{criterion}' must be an object"))
        })?;
        let met = entry.get("met").and_then(Value::as_bool).ok_or_else(|| {
            SpecError::DorUnmet(format!(
                "criterion '{criterion}' must carry a boolean 'met'"
            ))
        })?;
        let evidence = entry.get("evidence").and_then(Value::as_str).unwrap_or("");
        if evidence.trim().is_empty() {
            return Err(SpecError::DorUnmet(format!(
                "criterion '{criterion}' has no evidence"
            )));
        }
        match criterion {
            "independent" => check_independent_evidence(criterion, entry, evidence)?,
            "valuable" => check_valuable_evidence(criterion, entry, evidence)?,
            "estimable" => check_estimable_evidence(criterion, entry, evidence)?,
            _ => {}
        }
        ready &= met;
    }
    Ok(ready)
}

/// The `independent` rule: no open blocked-by (SPEC_V2 §5.8).
fn check_independent_evidence(
    criterion: &str,
    entry: &serde_json::Map<String, Value>,
    evidence: &str,
) -> Result<(), SpecError> {
    if let Some(blocked) = entry.get("blocked_by") {
        let open = match blocked {
            Value::Null => None,
            Value::Array(items) => items
                .iter()
                .find(|item| blocked_item_is_open(item))
                .map(|item| item.to_string()),
            Value::String(text) => {
                let trimmed = text.trim();
                if trimmed.is_empty()
                    || matches!(
                        trimmed.to_lowercase().as_str(),
                        "none" | "no" | "none open" | "[]" | "no blocked-by"
                    )
                {
                    None
                } else {
                    Some(trimmed.to_owned())
                }
            }
            Value::Bool(true) => Some("true".to_owned()),
            _ => None,
        };
        if let Some(item) = open {
            return Err(SpecError::DorUnmet(format!(
                "criterion '{criterion}' names an open blocked-by: {item}"
            )));
        }
    }
    let lower = evidence.to_lowercase();
    let negated = lower.contains("no blocked")
        || lower.contains("no open blocked")
        || lower.contains("unblocked")
        || lower.contains("no dependency")
        || lower.contains("blocked_by: []")
        || lower.contains("none");
    let names_blocked = lower.contains("blocked-by")
        || lower.contains("blocked by")
        || lower.contains("blocked_by");
    if names_blocked && !negated {
        return Err(SpecError::DorUnmet(format!(
            "criterion '{criterion}' names an open blocked-by: {evidence}"
        )));
    }
    if !entry.contains_key("blocked_by") && !negated {
        return Err(SpecError::DorUnmet(format!(
            "criterion '{criterion}' carries no no-open-blocked-by rule evidence"
        )));
    }
    Ok(())
}

fn blocked_item_is_open(item: &Value) -> bool {
    match item {
        Value::Null => false,
        Value::Object(map) => {
            let closed_status = map
                .get("status")
                .and_then(Value::as_str)
                .map(|status| {
                    matches!(
                        status.trim().to_lowercase().as_str(),
                        "closed" | "done" | "resolved" | "cancelled" | "canceled"
                    )
                })
                .unwrap_or(false);
            let open_flag = map.get("open").and_then(Value::as_bool);
            !(closed_status || open_flag == Some(false))
        }
        Value::String(text) => !matches!(
            text.trim().to_lowercase().as_str(),
            "" | "none" | "closed" | "done" | "resolved" | "cancelled" | "canceled"
        ),
        Value::Bool(flag) => *flag,
        _ => true,
    }
}

/// The `valuable` rule: the story's `so that` names a benefit or a named gap.
fn check_valuable_evidence(
    criterion: &str,
    entry: &serde_json::Map<String, Value>,
    evidence: &str,
) -> Result<(), SpecError> {
    let mut structured_benefit = false;
    if let Some(benefit) = entry.get("benefit") {
        let blank = match benefit {
            Value::Null => true,
            Value::String(text) => text.trim().is_empty(),
            Value::Array(items) => items.is_empty(),
            Value::Object(map) => map.is_empty(),
            _ => false,
        };
        if blank {
            return Err(SpecError::DorUnmet(format!(
                "criterion '{criterion}' names no benefit"
            )));
        }
        structured_benefit = true;
    }
    let lower = evidence.to_lowercase();
    if lower.contains("no benefit") || lower.contains("without benefit") {
        return Err(SpecError::DorUnmet(format!(
            "criterion '{criterion}' names no benefit"
        )));
    }
    let names_benefit =
        lower.contains("benefit") || lower.contains("so-that") || lower.contains("so that");
    if !structured_benefit && !names_benefit {
        return Err(SpecError::DorUnmet(format!(
            "criterion '{criterion}' names no benefit"
        )));
    }
    Ok(())
}

/// The `estimable` rule: the baseline and every file are named.
fn check_estimable_evidence(
    criterion: &str,
    entry: &serde_json::Map<String, Value>,
    evidence: &str,
) -> Result<(), SpecError> {
    let structured_baseline = entry.get("baseline");
    let structured_files = entry.get("files");
    if structured_baseline.is_some() || structured_files.is_some() {
        let baseline_ok = structured_baseline.is_some_and(|baseline| match baseline {
            Value::Null => false,
            Value::String(text) => !text.trim().is_empty(),
            Value::Array(items) => !items.is_empty(),
            Value::Object(map) => !map.is_empty(),
            _ => true,
        });
        if !baseline_ok {
            return Err(SpecError::DorUnmet(format!(
                "criterion '{criterion}' names no baseline"
            )));
        }
        let files_ok = structured_files.is_some_and(|files| match files {
            Value::Array(items) => {
                !items.is_empty()
                    && items.iter().all(|item| match item {
                        Value::String(name) => !name.trim().is_empty(),
                        _ => false,
                    })
            }
            Value::String(name) => !name.trim().is_empty(),
            _ => false,
        });
        if !files_ok {
            return Err(SpecError::DorUnmet(format!(
                "criterion '{criterion}' names no files"
            )));
        }
        return Ok(());
    }
    let lower = evidence.to_lowercase();
    if lower.contains("no baseline")
        || lower.contains("no file")
        || lower.contains("without baseline")
        || lower.contains("without file")
    {
        return Err(SpecError::DorUnmet(format!(
            "criterion '{criterion}' names no baseline or files: {evidence}"
        )));
    }
    if !lower.contains("baseline") || !lower.contains("file") {
        return Err(SpecError::DorUnmet(format!(
            "criterion '{criterion}' names no baseline or files: {evidence}"
        )));
    }
    Ok(())
}

/// Derive one Definition-of-Done row per scenario from the `card_done` gate's evidence.
///
/// A row is verified when at least one evidence object names it — by its key in `scenario` or
/// `scenario_id`, or by the `@verify` id the scenario is tagged with — and carries a `run_id`,
/// a `step_id` or a `proof_id`. Both are authored identities: the key is the name slug
/// (SPEC_V2:673) and the `@verify` id is the author's citation. Only those objects are included:
/// an object that names the scenario without a run, step or certificate verifies nothing ("a
/// step that verifies nothing is not evidence"), and evidence for any other scenario is never
/// attached to this row.
pub fn dod(scenarios: &[Scenario], evidence: &[Value]) -> Vec<DodRow> {
    scenarios
        .iter()
        .map(|scenario| {
            let matched: Vec<Value> = evidence
                .iter()
                .filter(|item| {
                    names_scenario(item, &scenario.key, &scenario.verify)
                        && carries_verification(item)
                })
                .cloned()
                .collect();
            DodRow {
                scenario: scenario.key.clone(),
                verified: !matched.is_empty(),
                evidence: matched,
            }
        })
        .collect()
}

/// A draft scenario before the key, the clause checks and the verification tag are applied.
struct Draft {
    name: String,
    steps: Vec<ScenarioStep>,
    verify: String,
    test: Option<String>,
}

/// The line that opens a block of scenarios in a Markdown text.
pub const GHERKIN_BLOCK: &str = "```gherkin";

/// The scenarios that the ```` ```gherkin ```` blocks of a Markdown text declare.
///
/// A block that is no valid feature declares none: a reader that compares texts must then find
/// nothing to agree with.
pub fn scenarios_in_markdown(markdown: &str) -> Vec<Scenario> {
    let mut found = Vec::new();
    let mut block: Option<String> = None;
    for line in markdown.lines() {
        match block.as_mut() {
            None if line.trim() == GHERKIN_BLOCK => block = Some(String::new()),
            None => {}
            Some(feature) if line.trim() == "```" => {
                found.extend(parse_feature(feature).unwrap_or_default());
                block = None;
            }
            Some(feature) => {
                feature.push_str(line);
                feature.push('\n');
            }
        }
    }
    found
}

/// Whether two scenarios say the same: their `@verify` id, their name and every step.
///
/// Only the amount of white space may differ. The `@test` tag is not compared: it says how the
/// scenario is tested, not what it promises.
pub fn says_the_same(one: &Scenario, other: &Scenario) -> bool {
    let words = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
    let steps = |scenario: &Scenario| {
        scenario
            .steps
            .iter()
            .map(|step| {
                (
                    step.kind.clone(),
                    words(&step.text),
                    step.docstring.as_deref().map(words),
                    step.table.clone(),
                )
            })
            .collect::<Vec<_>>()
    };
    one.verify == other.verify
        && words(&one.name) == words(&other.name)
        && steps(one) == steps(other)
}

/// Expand one parsed scenario: a plain scenario yields one, an outline yields one per example
/// row with `<column>` placeholders substituted in the name, every step's text, and each step's
/// docstring and data-table cells.
fn expand(raw: &gherkin::Scenario) -> Result<Vec<Scenario>, SpecError> {
    let verify = verify_id(&raw.tags).ok_or_else(|| {
        SpecError::ScenarioInvalid(format!(
            "scenario '{}' has no @verify=<id> tag",
            raw.name.trim()
        ))
    })?;
    let test = tag_value(&raw.tags, "test=");
    let steps = steps(raw);
    let name = raw.name.trim();

    let mut drafts = Vec::new();
    if raw.examples.is_empty() {
        drafts.push(Draft {
            name: name.to_owned(),
            steps,
            verify,
            test,
        });
    } else {
        for examples in &raw.examples {
            let table = examples.table.as_ref().ok_or_else(|| {
                SpecError::ScenarioInvalid(format!(
                    "scenario '{name}' has an Examples block with no table"
                ))
            })?;
            let Some((headers, rows)) = table.rows.split_first() else {
                return Err(SpecError::ScenarioInvalid(format!(
                    "scenario '{name}' has an empty Examples table"
                )));
            };
            if rows.is_empty() {
                return Err(SpecError::ScenarioInvalid(format!(
                    "scenario '{name}' has an Examples table with no data rows"
                )));
            }
            for cells in rows {
                if cells.len() != headers.len() {
                    return Err(SpecError::ScenarioInvalid(format!(
                        "scenario '{name}' has an example row with the wrong number of cells"
                    )));
                }
                drafts.push(Draft {
                    name: format!(
                        "{} [{}]",
                        substitute(name, headers, cells),
                        cells.join(", ")
                    ),
                    steps: steps
                        .iter()
                        .map(|step| ScenarioStep {
                            kind: step.kind.clone(),
                            text: substitute(&step.text, headers, cells),
                            docstring: step
                                .docstring
                                .as_ref()
                                .map(|docstring| substitute(docstring, headers, cells)),
                            table: step.table.as_ref().map(|rows| {
                                rows.iter()
                                    .map(|row| {
                                        row.iter()
                                            .map(|cell| substitute(cell, headers, cells))
                                            .collect::<Vec<String>>()
                                    })
                                    .collect::<Vec<Vec<String>>>()
                            }),
                        })
                        .collect(),
                    verify: verify.clone(),
                    test: test.clone(),
                });
            }
        }
    }
    drafts.into_iter().map(finish).collect()
}

/// Check a draft's clauses and name, and derive its key.
fn finish(draft: Draft) -> Result<Scenario, SpecError> {
    let key = slug(&draft.name);
    if key.is_empty() {
        return Err(SpecError::ScenarioInvalid(
            "a scenario needs a name".to_owned(),
        ));
    }
    let given = texts(&draft.steps, "given");
    let when = texts(&draft.steps, "when");
    let then = texts(&draft.steps, "then");
    if given.is_empty() || when.is_empty() || then.is_empty() {
        return Err(SpecError::ScenarioInvalid(format!(
            "scenario '{}' needs Given, When and Then",
            draft.name
        )));
    }
    Ok(Scenario {
        key,
        name: draft.name,
        given,
        when,
        then,
        verify: draft.verify,
        test: draft.test,
        steps: draft.steps,
    })
}

/// The texts of one resolved step kind, in order.
fn texts(steps: &[ScenarioStep], kind: &str) -> Vec<String> {
    steps
        .iter()
        .filter(|step| step.kind == kind)
        .map(|step| step.text.clone())
        .collect()
}

/// The scenario's steps in order, each with the type its `And`/`But` resolves to.
fn steps(raw: &gherkin::Scenario) -> Vec<ScenarioStep> {
    raw.steps
        .iter()
        .map(|step| ScenarioStep {
            kind: match step.ty {
                StepType::Given => "given",
                StepType::When => "when",
                StepType::Then => "then",
            }
            .to_owned(),
            text: step.value.trim().to_owned(),
            docstring: step.docstring.clone(),
            table: step.table.as_ref().map(|table| table.rows.clone()),
        })
        .collect()
}

/// The id of the first non-blank `@verify=<id>` tag; `None` when the scenario has none.
fn verify_id(tags: &[String]) -> Option<String> {
    tag_value(tags, "verify=")
}

/// What follows `prefix` in the first tag that has it and is not blank after it.
fn tag_value(tags: &[String], prefix: &str) -> Option<String> {
    tags.iter().find_map(|tag| {
        tag.strip_prefix(prefix)
            .map(str::trim)
            .filter(|id| !id.is_empty())
            .map(str::to_owned)
    })
}

/// Replace each `<column>` placeholder with the example row's cell.
fn substitute(text: &str, headers: &[String], cells: &[String]) -> String {
    let mut result = text.to_owned();
    for (header, cell) in headers.iter().zip(cells) {
        result = result.replace(&format!("<{header}>"), cell);
    }
    result
}

/// The stable scenario key: lowercase alphanumeric runs joined by `-`.
fn slug(name: &str) -> String {
    let mut key = String::with_capacity(name.len());
    let mut separated = false;
    for character in name.chars() {
        if character.is_alphanumeric() {
            key.extend(character.to_lowercase());
            separated = false;
        } else if !key.is_empty() && !separated {
            key.push('-');
            separated = true;
        }
    }
    while key.ends_with('-') {
        key.pop();
    }
    key
}

/// Whether the whole document holds one `Feature`.
///
/// The crate's grammar parses one feature and does not anchor the input, so a second
/// `Feature:` block after the first would otherwise be silently ignored.
fn is_single_feature(feature: &Feature, document: &str) -> bool {
    // Count the top-level keyword lines in the authored document. The parsed feature's span can
    // cover the whole document when the grammar accepts a trailing `Feature:`, so the tail after
    // the span is not a reliable oracle; a second top-level keyword is the defect.
    let keyword = format!("{}:", feature.keyword.trim());
    document
        .lines()
        .filter(|line| line.starts_with(&keyword))
        .count()
        == 1
}

/// Whether an evidence object names the scenario, by its key or by its `@verify` id, in
/// `scenario` or `scenario_id`.
fn names_scenario(item: &Value, key: &str, verify: &str) -> bool {
    let Some(object) = item.as_object() else {
        return false;
    };
    ["scenario", "scenario_id"].iter().any(|field| {
        object
            .get(*field)
            .and_then(Value::as_str)
            .is_some_and(|name| name == key || name == verify)
    })
}

/// Whether an evidence object carries a non-blank `run_id`, `step_id` or `proof_id`.
fn carries_verification(item: &Value) -> bool {
    let Some(object) = item.as_object() else {
        return false;
    };
    ["run_id", "step_id", "proof_id"].iter().any(|field| {
        object.get(*field).is_some_and(|id| match id {
            Value::String(text) => !text.trim().is_empty(),
            Value::Number(_) => true,
            _ => false,
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const FEATURE: &str = r#"Feature: work packages

  @verify=P2-one
  Scenario: One spec per card
    Given a card in a tenant
    When a second spec is inserted for it
    Then the unique constraint refuses it
    And the first spec remains

  @verify=P2-two
  Scenario: A spec of another tenant is invisible
    Given a spec of another tenant
    When this tenant reads its specs
    Then the other tenant's spec is invisible
"#;

    fn ready_dor() -> Value {
        json!({
            "independent": {"met": true, "evidence": "no blocked-by link"},
            "negotiable": {"met": true, "evidence": "outcome fixed; approach settled at delivery"},
            "valuable": {"met": true, "evidence": "the story's so-that names the benefit"},
            "estimable": {"met": true, "evidence": "baseline and every file are named"},
            "small": {"met": true, "evidence": "one work package, one run"},
            "testable": {"met": true, "evidence": "every scenario carries @verify"},
        })
    }

    fn input() -> WorkPackageSpecIn {
        WorkPackageSpecIn {
            story_persona: "a tenant running delivery work".to_owned(),
            story_action: "each work-package card to carry its spec".to_owned(),
            story_benefit: "work is accepted by criteria, not a checkbox".to_owned(),
            feature: FEATURE.to_owned(),
            dor: ready_dor(),
        }
    }

    #[test]
    fn a_valid_feature_yields_one_scenario_per_name_slug() {
        let scenarios = validate(&input()).expect("a valid spec");
        assert_eq!(scenarios.len(), 2);

        assert_eq!(scenarios[0].key, "one-spec-per-card");
        assert_eq!(scenarios[0].name, "One spec per card");
        assert_eq!(scenarios[0].given, vec!["a card in a tenant".to_owned()]);
        assert_eq!(
            scenarios[0].when,
            vec!["a second spec is inserted for it".to_owned()]
        );
        // `And` resolves to the preceding `Then`.
        assert_eq!(
            scenarios[0].then,
            vec![
                "the unique constraint refuses it".to_owned(),
                "the first spec remains".to_owned(),
            ]
        );
        assert_eq!(scenarios[0].verify, "P2-one");

        assert_eq!(scenarios[1].key, "a-spec-of-another-tenant-is-invisible");
        assert_eq!(scenarios[1].verify, "P2-two");
    }

    #[test]
    fn a_feature_that_does_not_parse_or_holds_two_features_is_refused() {
        let garbage = WorkPackageSpecIn {
            feature: "this is not a Gherkin document".to_owned(),
            ..input()
        };
        assert!(matches!(
            validate(&garbage),
            Err(SpecError::ScenarioInvalid(_))
        ));

        let doubled = WorkPackageSpecIn {
            feature: format!("{FEATURE}\nFeature: a second one\n"),
            ..input()
        };
        assert!(matches!(
            validate(&doubled),
            Err(SpecError::ScenarioInvalid(message)) if message.contains("more than one Feature")
        ));
    }

    #[test]
    fn a_scenario_names_its_test_in_a_tag() {
        let feature = "Feature: tests\n\n  @verify=T-a @test=crates/x/tests/y.rs::z::w\n  Scenario: Named\n    Given a\n    When b\n    Then c\n\n  @verify=T-b @test=\n  Scenario: Not named\n    Given a\n    When b\n    Then c\n";
        let scenarios = parse_feature(feature).expect("the feature parses");
        assert_eq!(scenarios[0].verify, "T-a");
        assert_eq!(
            scenarios[0].test.as_deref(),
            Some("crates/x/tests/y.rs::z::w")
        );
        assert_eq!(scenarios[1].test, None);
    }

    #[test]
    fn a_scenario_without_a_verify_tag_is_refused() {
        let feature =
            "Feature: unverified\n\n  Scenario: no tag\n    Given a\n    When b\n    Then c\n";
        let unverified = WorkPackageSpecIn {
            feature: feature.to_owned(),
            ..input()
        };
        assert!(matches!(
            validate(&unverified),
            Err(SpecError::ScenarioInvalid(message)) if message.contains("@verify")
        ));
    }

    #[test]
    fn a_scenario_without_given_when_or_then_is_refused() {
        let feature = "Feature: incomplete\n\n  @verify=P2\n  Scenario: only a then\n    Then c\n";
        let incomplete = WorkPackageSpecIn {
            feature: feature.to_owned(),
            ..input()
        };
        assert!(matches!(
            validate(&incomplete),
            Err(SpecError::ScenarioInvalid(message)) if message.contains("Given, When and Then")
        ));
    }

    #[test]
    fn a_duplicate_scenario_key_is_refused() {
        let feature = "Feature: duplicates\n\n  @verify=P2-a\n  Scenario: Same name\n    Given a\n    When b\n    Then c\n\n  @verify=P2-b\n  Scenario: Same name\n    Given a\n    When b\n    Then c\n";
        let duplicated = WorkPackageSpecIn {
            feature: feature.to_owned(),
            ..input()
        };
        assert!(matches!(
            validate(&duplicated),
            Err(SpecError::ScenarioInvalid(message)) if message.contains("duplicate scenario key")
        ));
    }

    #[test]
    fn a_scenario_outline_expands_one_scenario_per_example_row() {
        let feature = r#"Feature: outlines

  @verify=P2-outline
  Scenario Outline: a card moves
    Given a card in <list>
    When it moves to <target>
    Then it appears in <target>

    Examples:
      | list  | target |
      | todo  | doing  |
      | doing | done   |
"#;
        let outline = WorkPackageSpecIn {
            feature: feature.to_owned(),
            ..input()
        };
        let scenarios = validate(&outline).expect("an expanded outline");
        assert_eq!(scenarios.len(), 2);

        assert_eq!(scenarios[0].key, "a-card-moves-todo-doing");
        assert_eq!(scenarios[0].given, vec!["a card in todo".to_owned()]);
        assert_eq!(scenarios[0].then, vec!["it appears in doing".to_owned()]);
        assert_eq!(scenarios[0].verify, "P2-outline");

        assert_eq!(scenarios[1].key, "a-card-moves-doing-done");
        assert_eq!(scenarios[1].given, vec!["a card in doing".to_owned()]);
        assert_eq!(scenarios[1].when, vec!["it moves to done".to_owned()]);
    }

    #[test]
    fn a_blank_story_clause_is_incomplete() {
        let blank = WorkPackageSpecIn {
            story_benefit: "   ".to_owned(),
            ..input()
        };
        assert_eq!(validate(&blank), Err(SpecError::StoryIncomplete));
    }

    #[test]
    fn a_feature_with_no_scenarios_is_missing_them() {
        let empty = WorkPackageSpecIn {
            feature: "Feature: empty\n".to_owned(),
            ..input()
        };
        assert_eq!(validate(&empty), Err(SpecError::ScenariosMissing));
    }

    #[test]
    fn all_six_invest_criteria_must_be_met_with_evidence() {
        assert_eq!(readiness(&ready_dor()), Ok(true));

        let mut unmet = ready_dor();
        unmet["small"] = json!({"met": false, "evidence": "two runs planned"});
        assert_eq!(readiness(&unmet), Ok(false));

        let missing = json!({});
        assert!(matches!(
            readiness(&missing),
            Err(SpecError::DorUnmet(message)) if message.contains("independent")
        ));

        let mut blank = ready_dor();
        blank["testable"] = json!({"met": true, "evidence": "  "});
        assert!(matches!(
            readiness(&blank),
            Err(SpecError::DorUnmet(message)) if message.contains("testable")
        ));

        let mut not_boolean = ready_dor();
        not_boolean["valuable"] = json!({"met": "yes", "evidence": "a benefit"});
        assert!(matches!(
            readiness(&not_boolean),
            Err(SpecError::DorUnmet(message)) if message.contains("valuable")
        ));

        assert!(matches!(
            readiness(&json!("ready")),
            Err(SpecError::DorUnmet(_))
        ));
    }

    #[test]
    fn an_invest_criterion_marked_met_without_its_rule_evidence_is_refused() {
        // `met: true` with non-blank prose is not enough: the rule behind the criterion is
        // checked and the refusal names the criterion (SPEC_V2 §5.8).
        let mut blocked = ready_dor();
        blocked["independent"] = json!({
            "met": true,
            "evidence": "blocked-by #123 on the store slice (open)"
        });
        assert!(matches!(
            readiness(&blocked),
            Err(SpecError::DorUnmet(message))
                if message.contains("independent") && message.contains("blocked-by")
        ));

        let mut structured_blocked = ready_dor();
        structured_blocked["independent"] = json!({
            "met": true,
            "evidence": "the store slice must land first",
            "blocked_by": [{"id": "#123", "status": "open"}]
        });
        assert!(matches!(
            readiness(&structured_blocked),
            Err(SpecError::DorUnmet(message))
                if message.contains("independent") && message.contains("open blocked-by")
        ));

        // A closed blocker is not an open one.
        let mut closed_blocked = ready_dor();
        closed_blocked["independent"] = json!({
            "met": true,
            "evidence": "one blocker, already merged",
            "blocked_by": [{"id": "#123", "status": "closed"}]
        });
        assert_eq!(readiness(&closed_blocked), Ok(true));

        let mut no_baseline = ready_dor();
        no_baseline["estimable"] = json!({
            "met": true,
            "evidence": "the work looks sizeable"
        });
        assert!(matches!(
            readiness(&no_baseline),
            Err(SpecError::DorUnmet(message))
                if message.contains("estimable") && message.contains("baseline")
        ));

        let mut baseline_only = ready_dor();
        baseline_only["estimable"] = json!({
            "met": true,
            "evidence": "the baseline is named"
        });
        assert!(matches!(
            readiness(&baseline_only),
            Err(SpecError::DorUnmet(message))
                if message.contains("estimable") && message.contains("files")
        ));

        let mut structured_no_files = ready_dor();
        structured_no_files["estimable"] = json!({
            "met": true,
            "evidence": "baseline named",
            "baseline": "baseline-17",
            "files": []
        });
        assert!(matches!(
            readiness(&structured_no_files),
            Err(SpecError::DorUnmet(message))
                if message.contains("estimable") && message.contains("files")
        ));

        let mut no_benefit = ready_dor();
        no_benefit["valuable"] = json!({
            "met": true,
            "evidence": "this is clearly worthwhile"
        });
        assert!(matches!(
            readiness(&no_benefit),
            Err(SpecError::DorUnmet(message))
                if message.contains("valuable") && message.contains("benefit")
        ));

        let mut blank_benefit = ready_dor();
        blank_benefit["valuable"] = json!({
            "met": true,
            "evidence": "the story benefits the team",
            "benefit": "   "
        });
        assert!(matches!(
            readiness(&blank_benefit),
            Err(SpecError::DorUnmet(message))
                if message.contains("valuable") && message.contains("benefit")
        ));
    }

    #[test]
    fn the_dod_is_one_row_per_scenario_with_only_its_evidence() {
        let scenarios = validate(&input()).expect("a valid spec");
        let evidence = vec![
            json!({"scenario": "one-spec-per-card", "run_id": "run-1"}),
            json!({"scenario_id": "a-spec-of-another-tenant-is-invisible", "step_id": "step-9"}),
            // Names the key but carries no run or step: verifies nothing.
            json!({"scenario": "one-spec-per-card"}),
            // Verifies some other scenario.
            json!({"scenario": "some-other-scenario", "run_id": "run-2"}),
        ];
        let rows = dod(&scenarios, &evidence);
        assert_eq!(rows.len(), 2);

        assert_eq!(rows[0].scenario, "one-spec-per-card");
        assert!(rows[0].verified);
        assert_eq!(
            rows[0].evidence,
            vec![json!({"scenario": "one-spec-per-card", "run_id": "run-1"})]
        );

        assert_eq!(rows[1].scenario, "a-spec-of-another-tenant-is-invisible");
        assert!(rows[1].verified);
        assert_eq!(rows[1].evidence.len(), 1);

        let none = dod(&scenarios, &[]);
        assert!(
            none.iter()
                .all(|row| !row.verified && row.evidence.is_empty())
        );
    }

    #[test]
    fn a_proof_id_verifies_a_scenario_and_the_digests_are_stable() {
        let scenarios = validate(&input()).expect("a valid spec");
        let evidence = vec![json!({"scenario": "one-spec-per-card", "proof_id": "p-1"})];
        let rows = dod(&scenarios, &evidence);
        assert!(rows[0].verified);
        assert_eq!(rows[0].evidence.len(), 1);

        let story = story_sha256("a", "b", "c");
        let feature = feature_sha256(FEATURE);
        let dor = dor_sha256(&ready_dor());
        let pinned = spec_sha256("a", "b", "c", FEATURE, &ready_dor());
        assert_eq!(story.len(), 64);
        assert_eq!(feature.len(), 64);
        assert_eq!(dor.len(), 64);
        assert_eq!(pinned.len(), 64);
        assert_eq!(pinned, spec_sha256("a", "b", "c", FEATURE, &ready_dor()));
        assert_ne!(
            pinned,
            spec_sha256("a", "b", "c", &format!("{FEATURE}\n"), &ready_dor())
        );
    }
}
