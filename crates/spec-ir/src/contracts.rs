//! S0 acceptance-contract compiler (conveyor#2649).
//!
//! Parses the service architecture documents (`docs/plans/architecture/services/AS-*.md`; 44 at
//! the 177-scenario corpus),
//! loads every `*.toml` under `proof/bindings/` sorted by path, resolves each scenario's
//! Given/When/Then steps through those bindings and emits:
//!
//! * a deterministic JSON document `proof/contracts/contracts.json` (schema
//!   `conveyor.acceptance-contracts/v1`), where every `@verify` scenario is either a contract or
//!   a named gap;
//! * the Lean contract instances `proof/lean/Conveyor/Scenarios.lean`, importing only
//!   `Conveyor.Contract`.
//!
//! Missing step bindings are gaps (`no binding for <kind> step "<text>"`); a bound scenario
//! whose emissions are malformed (no Given, no When with a non-empty action, no Then, malformed
//! clause emission) is a hard error. A scenario may have several When steps (`And` after `When`
//! inherits `When`); `action` is the first and `actions` the ordered list. Every binding
//! validation refusal names the
//! file and, where possible, the TOML line.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// The schema version written into `contracts.json`.
pub const CONTRACTS_SCHEMA: &str = "conveyor.acceptance-contracts/v1";

/// One AS document, its SHA-256 and how many scenarios it carried.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ContractSource {
    /// Repo-relative path of the AS document.
    pub path: String,
    /// Lowercase hex SHA-256 of the file's bytes.
    pub sha256: String,
    /// Number of `@verify` scenarios parsed from the document.
    pub scenarios: usize,
}

/// One emitted clause (a Given precondition or a Then clause).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Clause {
    /// The emission `kind`, e.g. `precondition` or `clause`.
    pub kind: String,
    /// The emission `name`, or `""` when absent.
    pub name: String,
    /// The emission arguments; sorted by key.
    pub args: BTreeMap<String, serde_json::Value>,
}

/// One compiled acceptance contract.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Contract {
    /// The scenario's `@verify=svc-*` tag.
    pub verify: String,
    /// The service id, e.g. `AS-10`.
    pub service: String,
    /// The Gherkin `Feature:` title.
    pub feature: String,
    /// The Gherkin `Scenario:` name.
    pub scenario: String,
    /// Repo-relative path of the source AS document.
    pub source: String,
    /// The command from the document's `## Verification` table.
    pub verification: String,
    /// The primary action id: the first resolved When emission in authored order.
    pub action: String,
    /// Every resolved When action id, in authored order; `actions[0] == action`.
    ///
    /// A scenario may carry more than one When step (a `When` followed by `And` inherits
    /// `When`): for example `svc-06.1` creates then approves an artefact. `action` remains the
    /// primary action for backward compatibility; `actions` records the whole ordered list.
    pub actions: Vec<String>,
    /// Given clauses, in authored order.
    pub given: Vec<Clause>,
    /// Then clauses, in authored order.
    pub then: Vec<Clause>,
}

/// One scenario that could not be compiled, and why.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ContractGap {
    /// The scenario's `@verify=svc-*` tag.
    pub verify: String,
    /// The service id, e.g. `AS-01`.
    pub service: String,
    /// The Gherkin `Scenario:` name.
    pub scenario: String,
    /// The gap reason, e.g. `no binding for given step "…"`.
    pub reason: String,
}

/// The deterministic acceptance-contracts document.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Contracts {
    /// Always [`CONTRACTS_SCHEMA`].
    pub schema: String,
    /// AS documents, sorted by path.
    pub sources: Vec<ContractSource>,
    /// Compiled contracts, sorted by `verify`.
    pub contracts: Vec<Contract>,
    /// Uncompiled scenarios, sorted by `verify`.
    pub gaps: Vec<ContractGap>,
}

/// Why the contracts could not be compiled, read, emitted or checked.
#[derive(Debug)]
pub enum ContractsError {
    /// A filesystem read or write failed.
    Io {
        /// The path addressed.
        path: PathBuf,
        /// The underlying error.
        source: std::io::Error,
    },
    /// A binding file is malformed or fails validation.
    Binding {
        /// The binding file.
        path: PathBuf,
        /// The 1-based TOML line, when known.
        line: Option<usize>,
        /// What is wrong.
        message: String,
    },
    /// An AS document failed to parse or validate.
    Document {
        /// The repo-relative document path.
        path: String,
        /// What is wrong.
        message: String,
    },
    /// A bound scenario's emission or contract shape is malformed.
    Contract {
        /// The scenario's `@verify` id.
        verify: String,
        /// What is wrong.
        message: String,
    },
    /// JSON serialisation failed.
    Serialize(serde_json::Error),
    /// A committed generated file is absent or differs from a fresh build.
    Stale {
        /// The generated file.
        path: PathBuf,
        /// Whether the file is absent rather than differing.
        missing: bool,
    },
}

impl fmt::Display for ContractsError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => write!(formatter, "{}: {source}", path.display()),
            Self::Binding {
                path,
                line: Some(line),
                message,
            } => write!(formatter, "{}:{line}: {message}", path.display()),
            Self::Binding {
                path,
                line: None,
                message,
            } => write!(formatter, "{}: {message}", path.display()),
            Self::Document { path, message } => write!(formatter, "{path}: {message}"),
            Self::Contract { verify, message } => {
                write!(formatter, "contract `{verify}`: {message}")
            }
            Self::Serialize(source) => write!(formatter, "cannot render the contracts: {source}"),
            Self::Stale {
                path,
                missing: true,
            } => {
                write!(formatter, "{} is absent", path.display())
            }
            Self::Stale {
                path,
                missing: false,
            } => write!(
                formatter,
                "{} is stale or differs from a fresh build; run `spec-ir contracts`",
                path.display()
            ),
        }
    }
}

impl std::error::Error for ContractsError {}

// ── Gherkin / AS document parsing ────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum StepKind {
    Given,
    When,
    Then,
}

impl StepKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::Given => "given",
            Self::When => "when",
            Self::Then => "then",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        match value.trim() {
            "given" => Some(Self::Given),
            "when" => Some(Self::When),
            "then" => Some(Self::Then),
            _ => None,
        }
    }
}

struct ParsedScenario {
    verify: String,
    service: String,
    feature: String,
    scenario: String,
    source: String,
    verification: String,
    steps: Vec<(StepKind, String)>,
}

struct DocBuilder {
    relative: String,
    service: String,
    scenarios: Vec<ParsedScenario>,
}

impl DocBuilder {
    fn finish(
        &mut self,
        feature: &str,
        verify: &mut Option<String>,
        scenario_name: &mut String,
        raw_steps: &mut Vec<(String, String)>,
    ) -> Result<(), ContractsError> {
        let Some(id) = verify.take() else {
            scenario_name.clear();
            raw_steps.clear();
            return Ok(());
        };
        if scenario_name.trim().is_empty() {
            return Err(self.error(format!("{id} has no Scenario line")));
        }
        let mut resolved: Vec<(StepKind, String)> = Vec::new();
        let mut last: Option<StepKind> = None;
        for (keyword, text) in raw_steps.drain(..) {
            match keyword.as_str() {
                "Given" => {
                    let kind = StepKind::Given;
                    last = Some(kind);
                    resolved.push((kind, text));
                }
                "When" => {
                    let kind = StepKind::When;
                    last = Some(kind);
                    resolved.push((kind, text));
                }
                "Then" => {
                    let kind = StepKind::Then;
                    last = Some(kind);
                    resolved.push((kind, text));
                }
                "And" | "But" => {
                    let Some(kind) = last else {
                        return Err(self.error(format!(
                            "{id}: `{keyword}` step has no preceding Given/When/Then: {text}"
                        )));
                    };
                    resolved.push((kind, text));
                }
                _ => unreachable!("only Gherkin step keywords reach the builder"),
            }
        }
        if !resolved.iter().any(|(kind, _)| *kind == StepKind::Then) {
            return Err(self.error(format!("{id} has no Then step")));
        }
        let name = std::mem::take(scenario_name);
        self.scenarios.push(ParsedScenario {
            verify: id,
            service: self.service.clone(),
            feature: feature.to_string(),
            scenario: name.trim().to_string(),
            source: self.relative.clone(),
            verification: String::new(),
            steps: resolved,
        });
        Ok(())
    }

    fn error(&self, message: String) -> ContractsError {
        ContractsError::Document {
            path: self.relative.clone(),
            message,
        }
    }
}

fn parse_verify_tag(line: &str) -> Option<String> {
    let rest = line.strip_prefix("@verify=")?;
    is_verify_id(rest).then(|| rest.to_string())
}

fn is_verify_id(value: &str) -> bool {
    let Some(rest) = value.strip_prefix("svc-") else {
        return false;
    };
    let Some((left, right)) = rest.split_once('.') else {
        return false;
    };
    !left.is_empty()
        && !right.is_empty()
        && left.bytes().all(|byte| byte.is_ascii_digit())
        && right.bytes().all(|byte| byte.is_ascii_digit())
}

fn unwrap_code(cell: &str) -> String {
    let text = cell.trim();
    if text.len() >= 2 && text.starts_with('`') && text.ends_with('`') {
        text[1..text.len() - 1].trim().to_string()
    } else {
        text.to_string()
    }
}

fn parse_verification_commands(
    text: &str,
    relative: &str,
) -> Result<BTreeMap<String, String>, ContractsError> {
    let lines: Vec<&str> = text.lines().collect();
    let Some(start) = lines
        .iter()
        .position(|line| line.trim_end() == "## Verification")
    else {
        return Err(ContractsError::Document {
            path: relative.to_string(),
            message: "no ## Verification section".to_string(),
        });
    };
    let mut rows = BTreeMap::new();
    for raw_line in lines.iter().skip(start + 1) {
        if raw_line.starts_with("## ") {
            break;
        }
        let stripped = raw_line.trim();
        if !stripped.starts_with('|') {
            continue;
        }
        let inner = stripped.trim_matches('|');
        let cells: Vec<&str> = inner.split('|').map(str::trim).collect();
        if cells.len() < 2 {
            continue;
        }
        let verify = unwrap_code(cells[0]);
        if verify.is_empty()
            || verify == "@verify"
            || cells[0]
                .chars()
                .all(|character| character == '-' || character == ':' || character == ' ')
        {
            continue;
        }
        if !is_verify_id(&verify) {
            continue;
        }
        let command = unwrap_code(cells[1]);
        if command.is_empty() {
            return Err(ContractsError::Document {
                path: relative.to_string(),
                message: format!("empty verification command for {verify}"),
            });
        }
        if rows.insert(verify.clone(), command).is_some() {
            return Err(ContractsError::Document {
                path: relative.to_string(),
                message: format!("duplicate Verification row for {verify}"),
            });
        }
    }
    Ok(rows)
}

fn parse_as_document(
    path: &Path,
    root: &Path,
) -> Result<(ContractSource, Vec<ParsedScenario>), ContractsError> {
    let raw = fs::read(path).map_err(|source| ContractsError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    let text = std::str::from_utf8(&raw).map_err(|_| ContractsError::Document {
        path: path.display().to_string(),
        message: "document is not UTF-8".to_string(),
    })?;
    let digest = sha256_hex(&raw);
    let relative = path
        .strip_prefix(root)
        .map_err(|_| ContractsError::Document {
            path: path.display().to_string(),
            message: format!("document is not under {}", root.display()),
        })?
        .to_string_lossy()
        .replace('\\', "/");
    let file_name =
        path.file_name()
            .and_then(OsStr::to_str)
            .ok_or_else(|| ContractsError::Document {
                path: relative.clone(),
                message: "filename is not UTF-8".to_string(),
            })?;
    let service = {
        let Some(rest) = file_name.strip_prefix("AS-") else {
            return Err(ContractsError::Document {
                path: relative.clone(),
                message: "filename does not start with AS-<n>".to_string(),
            });
        };
        let digits: String = rest
            .chars()
            .take_while(|character| character.is_ascii_digit())
            .collect();
        if digits.is_empty() {
            return Err(ContractsError::Document {
                path: relative.clone(),
                message: "filename does not start with AS-<n>".to_string(),
            });
        }
        format!("AS-{digits}")
    };

    let mut builder = DocBuilder {
        relative: relative.clone(),
        service,
        scenarios: Vec::new(),
    };
    let mut feature = String::new();
    let mut verify: Option<String> = None;
    let mut scenario_name = String::new();
    let mut raw_steps: Vec<(String, String)> = Vec::new();
    let mut in_block = false;

    for line in text.lines() {
        let stripped = line.trim();
        if !in_block {
            if stripped == "```gherkin" {
                in_block = true;
                feature.clear();
                verify = None;
                scenario_name.clear();
                raw_steps.clear();
            }
            continue;
        }
        if stripped == "```" {
            builder.finish(&feature, &mut verify, &mut scenario_name, &mut raw_steps)?;
            in_block = false;
            continue;
        }
        if let Some(rest) = stripped.strip_prefix("Feature:") {
            feature = rest.trim().to_string();
            continue;
        }
        if let Some(id) = parse_verify_tag(stripped) {
            builder.finish(&feature, &mut verify, &mut scenario_name, &mut raw_steps)?;
            verify = Some(id);
            continue;
        }
        if let Some(rest) = stripped.strip_prefix("Scenario:") {
            scenario_name = rest.trim().to_string();
            continue;
        }
        if stripped.starts_with('#') || stripped.is_empty() {
            continue;
        }
        let (kind, rest) = match stripped.split_once(' ') {
            Some((kind, rest)) => (kind, rest.trim()),
            None => (stripped, ""),
        };
        if matches!(kind, "Given" | "When" | "Then" | "And" | "But") {
            if verify.is_none() {
                return Err(builder.error(format!("step outside a @verify scenario: {stripped}")));
            }
            raw_steps.push((kind.to_string(), rest.to_string()));
            continue;
        }
        return Err(builder.error(format!("unparsed gherkin line: {stripped}")));
    }
    if in_block {
        return Err(builder.error("unterminated gherkin fence".to_string()));
    }

    let commands = parse_verification_commands(text, &relative)?;
    let mut seen = BTreeSet::new();
    for scenario in &builder.scenarios {
        if !seen.insert(scenario.verify.clone()) {
            return Err(builder.error(format!(
                "duplicate @verify id in Gherkin: {}",
                scenario.verify
            )));
        }
    }
    let mut missing = Vec::new();
    for scenario in &mut builder.scenarios {
        match commands.get(&scenario.verify) {
            Some(command) => scenario.verification = command.clone(),
            None => missing.push(scenario.verify.clone()),
        }
    }
    if !missing.is_empty() {
        return Err(builder.error(format!(
            "scenario(s) without a Verification row: {}",
            missing.join(", ")
        )));
    }
    let extra: Vec<String> = commands
        .keys()
        .filter(|verify| !seen.contains(*verify))
        .cloned()
        .collect();
    if !extra.is_empty() {
        return Err(builder.error(format!(
            "Verification row(s) without a scenario: {}",
            extra.join(", ")
        )));
    }

    let source = ContractSource {
        path: relative,
        sha256: digest,
        scenarios: builder.scenarios.len(),
    };
    Ok((source, builder.scenarios))
}

// ── Bindings ─────────────────────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ParamType {
    Action,
    Int,
    Entity,
    String,
}

impl ParamType {
    fn parse(value: &str) -> Option<Self> {
        match value.trim() {
            "action" => Some(Self::Action),
            "int" => Some(Self::Int),
            "entity" => Some(Self::Entity),
            "string" => Some(Self::String),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
enum Piece {
    Lit(String),
    Var(String),
}

#[derive(Clone, Debug)]
struct Binding {
    kind: StepKind,
    pattern: String,
    pieces: Vec<Piece>,
    params: BTreeMap<String, ParamType>,
    emit: toml::Value,
    path: PathBuf,
    line: usize,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawFile {
    #[serde(default)]
    step: Vec<RawStep>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawStep {
    kind: String,
    pattern: String,
    #[serde(default)]
    params: Option<toml::Value>,
    emit: toml::Value,
}

enum EmitPlaceholderError {
    Parse(String),
    Undeclared(String),
}

/// The step bindings `#2649` resolves Given/When/Then steps through.
#[derive(Clone, Debug)]
pub struct Bindings {
    entries: Vec<Binding>,
}

impl Bindings {
    /// Load every `*.toml` under `dir`, sorted by path.
    pub fn from_dir(dir: &Path) -> Result<Self, ContractsError> {
        Ok(Self {
            entries: load_bindings(dir)?,
        })
    }

    /// Load bindings from in-memory TOML sources, each named for its error messages.
    pub fn from_sources(sources: &[(&str, &str)]) -> Result<Self, ContractsError> {
        let mut all = Vec::new();
        for (label, source) in sources {
            all.extend(parse_binding_source(Path::new(label), source)?);
        }
        check_duplicate_bindings(&all)?;
        Ok(Self { entries: all })
    }

    /// Load the bindings shipped in this repository (`proof/bindings/*.toml`) at compile time.
    pub fn from_embedded() -> Result<Self, ContractsError> {
        Self::from_sources(EMBEDDED_BINDINGS)
    }
}

/// The committed binding files embedded for the in-process work-package path.
pub const EMBEDDED_BINDINGS: &[(&str, &str)] = &[(
    "proof/bindings/as-10-board.toml",
    include_str!("../../../proof/bindings/as-10-board.toml"),
)];

fn check_duplicate_bindings(all: &[Binding]) -> Result<(), ContractsError> {
    let mut seen: BTreeMap<(StepKind, String), (PathBuf, usize)> = BTreeMap::new();
    for binding in all {
        let key = (binding.kind, binding.pattern.clone());
        if let Some((first_path, first_line)) = seen.get(&key) {
            return Err(ContractsError::Binding {
                path: binding.path.clone(),
                line: Some(binding.line),
                message: format!(
                    "duplicate binding for {} pattern \"{}\" (first at {}:{})",
                    binding.kind.as_str(),
                    binding.pattern,
                    first_path.display(),
                    first_line
                ),
            });
        }
        seen.insert(key, (binding.path.clone(), binding.line));
    }
    Ok(())
}

fn load_bindings(dir: &Path) -> Result<Vec<Binding>, ContractsError> {
    let mut files = Vec::new();
    let entries = fs::read_dir(dir).map_err(|source| ContractsError::Io {
        path: dir.to_path_buf(),
        source,
    })?;
    for entry in entries {
        let entry = entry.map_err(|source| ContractsError::Io {
            path: dir.to_path_buf(),
            source,
        })?;
        let path = entry.path();
        if path.extension() == Some(OsStr::new("toml")) && path.is_file() {
            files.push(path);
        }
    }
    files.sort();
    let mut all = Vec::new();
    for path in files {
        let source = fs::read_to_string(&path).map_err(|source| ContractsError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        all.extend(parse_binding_source(&path, &source)?);
    }
    check_duplicate_bindings(&all)?;
    Ok(all)
}

fn parse_binding_source(path: &Path, source: &str) -> Result<Vec<Binding>, ContractsError> {
    let source = source.to_owned();
    let raw: RawFile = toml::from_str(&source).map_err(|error| ContractsError::Binding {
        path: path.to_path_buf(),
        line: error.span().map(|span| line_of_offset(&source, span.start)),
        message: format!("not valid TOML: {error}"),
    })?;
    let headers = table_lines(&source, "[[step]]");
    let mut bindings = Vec::with_capacity(raw.step.len());
    for (index, entry) in raw.step.into_iter().enumerate() {
        let header = headers.get(index).copied();
        let header_line = header.unwrap_or(1);
        let kind_text = entry.kind.trim();
        let kind = StepKind::parse(kind_text).ok_or_else(|| ContractsError::Binding {
            path: path.to_path_buf(),
            line: field_line(&source, "kind", header_line).or(header),
            message: format!("step kind `{kind_text}` is not one of given, when, then"),
        })?;
        let pattern = entry.pattern.trim().to_string();
        let pattern_line = field_line(&source, "pattern", header_line).or(header);
        if pattern.is_empty() {
            return Err(ContractsError::Binding {
                path: path.to_path_buf(),
                line: pattern_line,
                message: "step pattern is empty".to_string(),
            });
        }
        let (pieces, placeholder_names) =
            compile_pattern(&pattern).map_err(|message| ContractsError::Binding {
                path: path.to_path_buf(),
                line: pattern_line,
                message,
            })?;
        let params = parse_params(entry.params, path, &source, header_line, header)?;
        let placeholder_set: BTreeSet<&str> =
            placeholder_names.iter().map(String::as_str).collect();
        for name in &placeholder_names {
            if !params.contains_key(name) {
                return Err(ContractsError::Binding {
                    path: path.to_path_buf(),
                    line: pattern_line,
                    message: format!(
                        "undeclared placeholder `{{{name}}}` in pattern \"{pattern}\""
                    ),
                });
            }
        }
        for name in params.keys() {
            if !placeholder_set.contains(name.as_str()) {
                return Err(ContractsError::Binding {
                    path: path.to_path_buf(),
                    line: section_line(&source, "step.params", header_line).or(header),
                    message: format!(
                        "parameter `{name}` is declared but not used in pattern \"{pattern}\""
                    ),
                });
            }
        }
        let emit_line = section_line(&source, "step.emit", header_line).or(header);
        if entry.emit.as_table().is_none() {
            return Err(ContractsError::Binding {
                path: path.to_path_buf(),
                line: emit_line,
                message: "step emit must be a table ([step.emit])".to_string(),
            });
        }
        validate_emit_placeholders(&entry.emit, &params).map_err(|error| match error {
            EmitPlaceholderError::Parse(message) => ContractsError::Binding {
                path: path.to_path_buf(),
                line: emit_line,
                message,
            },
            EmitPlaceholderError::Undeclared(name) => ContractsError::Binding {
                path: path.to_path_buf(),
                line: find_line_containing(&source, &format!("{{{name}}}"), header_line)
                    .or(emit_line),
                message: format!("undeclared placeholder `{{{name}}}` in emit"),
            },
        })?;
        bindings.push(Binding {
            kind,
            pattern,
            pieces,
            params,
            emit: entry.emit,
            path: path.to_path_buf(),
            line: header_line,
        });
    }
    Ok(bindings)
}

fn parse_params(
    raw: Option<toml::Value>,
    path: &Path,
    source: &str,
    header_line: usize,
    header: Option<usize>,
) -> Result<BTreeMap<String, ParamType>, ContractsError> {
    let Some(value) = raw else {
        return Ok(BTreeMap::new());
    };
    let params_line = section_line(source, "step.params", header_line).or(header);
    let Some(table) = value.as_table() else {
        return Err(ContractsError::Binding {
            path: path.to_path_buf(),
            line: params_line,
            message: "invalid params type: [step.params] must be a table".to_string(),
        });
    };
    let mut params = BTreeMap::new();
    for (name, value) in table {
        let Some(text) = value.as_str() else {
            return Err(ContractsError::Binding {
                path: path.to_path_buf(),
                line: field_line(source, name, header_line).or(params_line),
                message: format!("invalid params type for `{name}`: expected a type name string"),
            });
        };
        let Some(param_type) = ParamType::parse(text) else {
            return Err(ContractsError::Binding {
                path: path.to_path_buf(),
                line: field_line(source, name, header_line).or(params_line),
                message: format!(
                    "invalid params type `{text}` for `{name}` (expected action, int, entity or string)"
                ),
            });
        };
        params.insert(name.clone(), param_type);
    }
    Ok(params)
}

fn compile_pattern(pattern: &str) -> Result<(Vec<Piece>, Vec<String>), String> {
    let bytes = pattern.as_bytes();
    let mut pieces = Vec::new();
    let mut names = Vec::new();
    let mut literal = String::new();
    let mut index = 0usize;
    while index < bytes.len() {
        match bytes[index] {
            b'{' => {
                let Some(offset) = bytes[index + 1..].iter().position(|byte| *byte == b'}') else {
                    return Err(format!("unterminated placeholder in pattern \"{pattern}\""));
                };
                let end = index + 1 + offset;
                let name = &pattern[index + 1..end];
                if !is_placeholder_name(name) {
                    return Err(format!(
                        "malformed placeholder `{{{name}}}` in pattern \"{pattern}\""
                    ));
                }
                if !literal.is_empty() {
                    pieces.push(Piece::Lit(std::mem::take(&mut literal)));
                }
                pieces.push(Piece::Var(name.to_string()));
                names.push(name.to_string());
                index = end + 1;
            }
            b'}' => return Err(format!("unexpected `}}` in pattern \"{pattern}\"")),
            _ => {
                let character = pattern[index..]
                    .chars()
                    .next()
                    .expect("index is a char boundary");
                literal.push(character);
                index += character.len_utf8();
            }
        }
    }
    if !literal.is_empty() {
        pieces.push(Piece::Lit(literal));
    }
    Ok((pieces, names))
}

fn validate_emit_placeholders(
    value: &toml::Value,
    params: &BTreeMap<String, ParamType>,
) -> Result<(), EmitPlaceholderError> {
    if let Some(text) = value.as_str() {
        let names = scan_placeholders(text).map_err(EmitPlaceholderError::Parse)?;
        for name in names {
            if !params.contains_key(&name) {
                return Err(EmitPlaceholderError::Undeclared(name));
            }
        }
        return Ok(());
    }
    if let Some(array) = value.as_array() {
        for item in array {
            validate_emit_placeholders(item, params)?;
        }
        return Ok(());
    }
    if let Some(table) = value.as_table() {
        for item in table.values() {
            validate_emit_placeholders(item, params)?;
        }
        return Ok(());
    }
    Ok(())
}

fn scan_placeholders(text: &str) -> Result<Vec<String>, String> {
    let bytes = text.as_bytes();
    let mut names = Vec::new();
    let mut index = 0usize;
    while index < bytes.len() {
        match bytes[index] {
            b'{' => {
                let Some(offset) = bytes[index + 1..].iter().position(|byte| *byte == b'}') else {
                    return Err(format!("unterminated placeholder in `{text}`"));
                };
                let end = index + 1 + offset;
                let name = &text[index + 1..end];
                if !is_placeholder_name(name) {
                    return Err(format!("malformed placeholder `{{{name}}}` in `{text}`"));
                }
                names.push(name.to_string());
                index = end + 1;
            }
            b'}' => return Err(format!("unexpected `}}` in `{text}`")),
            _ => index += 1,
        }
    }
    Ok(names)
}

fn substitute_placeholders(
    text: &str,
    captures: &BTreeMap<String, String>,
) -> Result<String, String> {
    let bytes = text.as_bytes();
    let mut output = String::new();
    let mut index = 0usize;
    let mut last = 0usize;
    while index < bytes.len() {
        match bytes[index] {
            b'{' => {
                let Some(offset) = bytes[index + 1..].iter().position(|byte| *byte == b'}') else {
                    return Err(format!("unterminated placeholder in `{text}`"));
                };
                let end = index + 1 + offset;
                let name = &text[index + 1..end];
                if !is_placeholder_name(name) {
                    return Err(format!("malformed placeholder `{{{name}}}` in `{text}`"));
                }
                let Some(value) = captures.get(name) else {
                    return Err(format!("undeclared placeholder `{{{name}}}` in emit"));
                };
                output.push_str(&text[last..index]);
                output.push_str(value);
                index = end + 1;
                last = index;
            }
            b'}' => return Err(format!("unexpected `}}` in `{text}`")),
            _ => index += 1,
        }
    }
    output.push_str(&text[last..]);
    Ok(output)
}

fn is_placeholder_name(name: &str) -> bool {
    let mut chars = name.chars();
    match chars.next() {
        Some(first) if first.is_ascii_alphabetic() || first == '_' => {}
        _ => return false,
    }
    chars.all(|character| character.is_ascii_alphanumeric() || character == '_')
}

// ── Resolution ───────────────────────────────────────────────────────────────────────────────

struct ResolvedStep {
    emit: serde_json::Value,
    binding_path: PathBuf,
    binding_line: usize,
}

fn resolve_step(
    bindings: &[Binding],
    kind: StepKind,
    text: &str,
) -> Result<Option<ResolvedStep>, ContractsError> {
    let text = text.trim();
    let exact: Vec<&Binding> = bindings
        .iter()
        .filter(|binding| {
            binding.kind == kind
                && !binding
                    .pieces
                    .iter()
                    .any(|piece| matches!(piece, Piece::Var(_)))
                && binding.pattern == text
        })
        .collect();
    if exact.len() > 1 {
        return Err(ambiguous_binding(kind, text, &exact));
    }
    if let Some(binding) = exact.first() {
        let captures = BTreeMap::new();
        let emit =
            convert_emit(&binding.emit, &captures).map_err(|message| ContractsError::Binding {
                path: binding.path.clone(),
                line: Some(binding.line),
                message: format!("emit substitution failed: {message}"),
            })?;
        return Ok(Some(ResolvedStep {
            emit,
            binding_path: binding.path.clone(),
            binding_line: binding.line,
        }));
    }

    let mut matches: Vec<(&Binding, BTreeMap<String, String>)> = Vec::new();
    for binding in bindings.iter().filter(|binding| {
        binding.kind == kind
            && binding
                .pieces
                .iter()
                .any(|piece| matches!(piece, Piece::Var(_)))
    }) {
        let mut captures = BTreeMap::new();
        if match_pieces(&binding.pieces, text, &mut captures) {
            matches.push((binding, captures));
        }
    }
    if matches.len() > 1 {
        let candidates: Vec<&Binding> = matches.iter().map(|(binding, _)| *binding).collect();
        return Err(ambiguous_binding(kind, text, &candidates));
    }
    let Some((binding, captures)) = matches.pop() else {
        return Ok(None);
    };
    for (name, param_type) in &binding.params {
        let value = captures.get(name).map(String::as_str).unwrap_or("");
        validate_param(*param_type, value).map_err(|reason| ContractsError::Binding {
            path: binding.path.clone(),
            line: Some(binding.line),
            message: format!(
                "parameter `{name}` value \"{value}\" {reason} for pattern \"{}\"",
                binding.pattern
            ),
        })?;
    }
    let emit =
        convert_emit(&binding.emit, &captures).map_err(|message| ContractsError::Binding {
            path: binding.path.clone(),
            line: Some(binding.line),
            message: format!("emit substitution failed: {message}"),
        })?;
    Ok(Some(ResolvedStep {
        emit,
        binding_path: binding.path.clone(),
        binding_line: binding.line,
    }))
}

fn ambiguous_binding(kind: StepKind, text: &str, candidates: &[&Binding]) -> ContractsError {
    let first = candidates[0];
    let list = candidates
        .iter()
        .map(|binding| {
            format!(
                "\"{}\" at {}:{}",
                binding.pattern,
                binding.path.display(),
                binding.line
            )
        })
        .collect::<Vec<_>>()
        .join(", ");
    ContractsError::Binding {
        path: first.path.clone(),
        line: Some(first.line),
        message: format!(
            "ambiguous binding for {} step \"{text}\": matches {list}",
            kind.as_str()
        ),
    }
}

fn match_pieces(pieces: &[Piece], text: &str, captures: &mut BTreeMap<String, String>) -> bool {
    let chars: Vec<char> = text.chars().collect();
    match_from(pieces, 0, &chars, 0, captures)
}

fn match_from(
    pieces: &[Piece],
    piece_index: usize,
    text: &[char],
    text_index: usize,
    captures: &mut BTreeMap<String, String>,
) -> bool {
    if piece_index == pieces.len() {
        return text_index == text.len();
    }
    match &pieces[piece_index] {
        Piece::Lit(literal) => {
            let literal_chars: Vec<char> = literal.chars().collect();
            let end = text_index + literal_chars.len();
            if end > text.len() || text[text_index..end] != literal_chars[..] {
                return false;
            }
            match_from(pieces, piece_index + 1, text, end, captures)
        }
        Piece::Var(name) => {
            if let Some(existing) = captures.get(name).cloned() {
                let existing_chars: Vec<char> = existing.chars().collect();
                let end = text_index + existing_chars.len();
                if existing_chars.is_empty()
                    || end > text.len()
                    || text[text_index..end] != existing_chars[..]
                {
                    return false;
                }
                return match_from(pieces, piece_index + 1, text, end, captures);
            }
            let remaining = text.len() - text_index;
            let minimum_rest = minimum_chars(&pieces[piece_index + 1..]);
            if remaining <= minimum_rest {
                return false;
            }
            let max_length = remaining - minimum_rest;
            for length in 1..=max_length {
                let candidate: String = text[text_index..text_index + length].iter().collect();
                captures.insert(name.clone(), candidate);
                if match_from(pieces, piece_index + 1, text, text_index + length, captures) {
                    return true;
                }
                captures.remove(name);
            }
            false
        }
    }
}

fn minimum_chars(pieces: &[Piece]) -> usize {
    pieces
        .iter()
        .map(|piece| match piece {
            Piece::Lit(literal) => literal.chars().count(),
            Piece::Var(_) => 1,
        })
        .sum()
}

fn validate_param(param_type: ParamType, value: &str) -> Result<(), String> {
    match param_type {
        ParamType::Action => {
            if is_action(value) {
                Ok(())
            } else {
                Err("is not a lowercase dotted action".to_string())
            }
        }
        ParamType::Int => {
            if !value.is_empty()
                && value.bytes().all(|byte| byte.is_ascii_digit())
                && value.parse::<u16>().is_ok()
            {
                Ok(())
            } else {
                Err("is not an int (u16)".to_string())
            }
        }
        ParamType::Entity | ParamType::String => {
            if value.is_empty() {
                Err("must not be empty".to_string())
            } else {
                Ok(())
            }
        }
    }
}

fn is_action(value: &str) -> bool {
    let mut parts = value.split('.');
    let Some(first) = parts.next() else {
        return false;
    };
    if !is_action_segment(first) {
        return false;
    }
    let mut segments = 0usize;
    for part in parts {
        if !is_action_segment(part) {
            return false;
        }
        segments += 1;
    }
    segments >= 1
}

fn is_action_segment(segment: &str) -> bool {
    let mut chars = segment.chars();
    match chars.next() {
        Some(first) if first.is_ascii_lowercase() => {}
        _ => return false,
    }
    chars.all(|character| {
        character.is_ascii_lowercase() || character.is_ascii_digit() || character == '_'
    })
}

fn convert_emit(
    value: &toml::Value,
    captures: &BTreeMap<String, String>,
) -> Result<serde_json::Value, String> {
    if let Some(text) = value.as_str() {
        return Ok(serde_json::Value::String(substitute_placeholders(
            text, captures,
        )?));
    }
    if let Some(integer) = value.as_integer() {
        return Ok(serde_json::Value::Number(integer.into()));
    }
    if let Some(float) = value.as_float() {
        return serde_json::Number::from_f64(float)
            .map(serde_json::Value::Number)
            .ok_or_else(|| format!("non-finite float `{float}` in emit"));
    }
    if let Some(boolean) = value.as_bool() {
        return Ok(serde_json::Value::Bool(boolean));
    }
    if let Some(datetime) = value.as_datetime() {
        return Ok(serde_json::Value::String(datetime.to_string()));
    }
    if let Some(array) = value.as_array() {
        let mut output = Vec::with_capacity(array.len());
        for item in array {
            output.push(convert_emit(item, captures)?);
        }
        return Ok(serde_json::Value::Array(output));
    }
    if let Some(table) = value.as_table() {
        let mut output = serde_json::Map::new();
        for (key, item) in table {
            output.insert(key.clone(), convert_emit(item, captures)?);
        }
        return Ok(serde_json::Value::Object(output));
    }
    Err("unsupported TOML value in emit".to_string())
}

// ── Contract compilation ─────────────────────────────────────────────────────────────────────

#[allow(clippy::large_enum_variant)] // a compiled Contract is the common outcome; rounding stays flat
enum ScenarioOutcome {
    Contract(Contract),
    Gap(String),
}

fn contract_error(verify: &str, message: String) -> ContractsError {
    ContractsError::Contract {
        verify: verify.to_string(),
        message,
    }
}

fn binding_ref(step: &ResolvedStep) -> String {
    format!(
        "binding {}:{}",
        step.binding_path.display(),
        step.binding_line
    )
}

fn clause_from_emit(
    step: &ResolvedStep,
    verify: &str,
    label: &str,
) -> Result<Clause, ContractsError> {
    let object = step
        .emit
        .as_object()
        .ok_or_else(|| contract_error(verify, format!("{label} emission is not a table")))?;
    let kind = object
        .get("kind")
        .and_then(|value| value.as_str())
        .ok_or_else(|| {
            contract_error(
                verify,
                format!(
                    "{label} emission has no string `kind` ({})",
                    binding_ref(step)
                ),
            )
        })?;
    let name = match object.get("name") {
        None => String::new(),
        Some(value) => value
            .as_str()
            .ok_or_else(|| {
                contract_error(verify, format!("{label} emission `name` is not a string"))
            })?
            .to_string(),
    };
    let args = if let Some(value) = object.get("args") {
        let table = value.as_object().ok_or_else(|| {
            contract_error(verify, format!("{label} emission `args` is not a table"))
        })?;
        table
            .iter()
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect::<BTreeMap<_, _>>()
    } else {
        let mut args = BTreeMap::new();
        for (key, value) in object {
            if key == "kind" || key == "name" {
                continue;
            }
            if value.is_string() || value.is_number() || value.is_boolean() || value.is_null() {
                args.insert(key.clone(), value.clone());
            }
        }
        args
    };
    Ok(Clause {
        kind: kind.to_string(),
        name,
        args,
    })
}

fn compile_scenario(
    scenario: &ParsedScenario,
    bindings: &[Binding],
) -> Result<ScenarioOutcome, ContractsError> {
    let mut resolved = Vec::with_capacity(scenario.steps.len());
    for (kind, text) in &scenario.steps {
        match resolve_step(bindings, *kind, text)? {
            Some(step) => resolved.push((*kind, text.clone(), step)),
            None => {
                return Ok(ScenarioOutcome::Gap(format!(
                    "no binding for {} step \"{}\"",
                    kind.as_str(),
                    text
                )));
            }
        }
    }
    let mut given_steps: Vec<(String, ResolvedStep)> = Vec::new();
    let mut when_steps: Vec<(String, ResolvedStep)> = Vec::new();
    let mut then_steps: Vec<(String, ResolvedStep)> = Vec::new();
    for (kind, text, step) in resolved {
        match kind {
            StepKind::Given => given_steps.push((text, step)),
            StepKind::When => when_steps.push((text, step)),
            StepKind::Then => then_steps.push((text, step)),
        }
    }
    if given_steps.is_empty() {
        return Err(contract_error(
            &scenario.verify,
            "contract has no Given step".to_string(),
        ));
    }
    if when_steps.is_empty() {
        return Err(contract_error(
            &scenario.verify,
            "contract has no When step".to_string(),
        ));
    }
    if then_steps.is_empty() {
        return Err(contract_error(
            &scenario.verify,
            "contract has no Then step".to_string(),
        ));
    }
    let mut actions = Vec::with_capacity(when_steps.len());
    for (_, when_step) in &when_steps {
        let when_object = when_step.emit.as_object().ok_or_else(|| {
            contract_error(&scenario.verify, "when emission is not a table".to_string())
        })?;
        let when_kind = when_object
            .get("kind")
            .and_then(|value| value.as_str())
            .ok_or_else(|| {
                contract_error(
                    &scenario.verify,
                    format!(
                        "when emission has no string `kind` ({})",
                        binding_ref(when_step)
                    ),
                )
            })?;
        if when_kind != "when" {
            return Err(contract_error(
                &scenario.verify,
                format!(
                    "when emission kind is `{when_kind}`, expected `when` ({})",
                    binding_ref(when_step)
                ),
            ));
        }
        let action = when_object
            .get("action")
            .and_then(|value| value.as_str())
            .map(str::trim)
            .filter(|action| !action.is_empty())
            .ok_or_else(|| {
                contract_error(
                    &scenario.verify,
                    format!(
                        "when emission has no non-empty string `action` ({})",
                        binding_ref(when_step)
                    ),
                )
            })?
            .to_string();
        actions.push(action);
    }
    let action = actions[0].clone();

    let mut given = Vec::with_capacity(given_steps.len());
    for (_, step) in &given_steps {
        given.push(clause_from_emit(step, &scenario.verify, "given")?);
    }
    let mut then = Vec::with_capacity(then_steps.len());
    for (_, step) in &then_steps {
        then.push(clause_from_emit(step, &scenario.verify, "then")?);
    }
    Ok(ScenarioOutcome::Contract(Contract {
        verify: scenario.verify.clone(),
        service: scenario.service.clone(),
        feature: scenario.feature.clone(),
        scenario: scenario.scenario.clone(),
        source: scenario.source.clone(),
        verification: scenario.verification.clone(),
        action,
        actions,
        given,
        then,
    }))
}

/// Build the acceptance-contracts document from `services_dir` and `bindings_dir`.
pub fn build_contracts(
    services_dir: &Path,
    bindings_dir: &Path,
    repo_root: &Path,
) -> Result<Contracts, ContractsError> {
    let root = canonical(repo_root)?;
    let directory = canonical(services_dir)?;
    let mut files = Vec::new();
    let entries = fs::read_dir(&directory).map_err(|source| ContractsError::Io {
        path: directory.clone(),
        source,
    })?;
    for entry in entries {
        let entry = entry.map_err(|source| ContractsError::Io {
            path: directory.clone(),
            source,
        })?;
        let path = entry.path();
        let name = path.file_name().and_then(OsStr::to_str).unwrap_or("");
        if name.starts_with("AS-") && path.extension() == Some(OsStr::new("md")) && path.is_file() {
            files.push(path);
        }
    }
    files.sort();
    if files.is_empty() {
        return Err(ContractsError::Document {
            path: directory.display().to_string(),
            message: "no AS-*.md documents".to_string(),
        });
    }
    let bindings = load_bindings(bindings_dir)?;

    let mut sources = Vec::with_capacity(files.len());
    let mut scenarios = Vec::new();
    for path in files {
        let (source, mut parsed) = parse_as_document(&path, &root)?;
        sources.push(source);
        scenarios.append(&mut parsed);
    }
    sources.sort_by(|left, right| left.path.cmp(&right.path));

    let mut seen = BTreeSet::new();
    let mut duplicates = Vec::new();
    for scenario in &scenarios {
        if !seen.insert(scenario.verify.clone()) {
            duplicates.push(scenario.verify.clone());
        }
    }
    if !duplicates.is_empty() {
        duplicates.sort();
        duplicates.dedup();
        return Err(ContractsError::Document {
            path: directory.display().to_string(),
            message: format!(
                "duplicate @verify ids across documents: {}",
                duplicates.join(", ")
            ),
        });
    }

    let mut contracts = Vec::new();
    let mut gaps = Vec::new();
    for scenario in &scenarios {
        match compile_scenario(scenario, &bindings)? {
            ScenarioOutcome::Contract(contract) => contracts.push(contract),
            ScenarioOutcome::Gap(reason) => gaps.push(ContractGap {
                verify: scenario.verify.clone(),
                service: scenario.service.clone(),
                scenario: scenario.scenario.clone(),
                reason,
            }),
        }
    }
    contracts.sort_by(|left, right| left.verify.cmp(&right.verify));
    gaps.sort_by(|left, right| left.verify.cmp(&right.verify));

    Ok(Contracts {
        schema: CONTRACTS_SCHEMA.to_string(),
        sources,
        contracts,
        gaps,
    })
}

// ── Work-package in-memory compilation ───────────────────────────────────────────────────────

/// The in-memory input to compile one work-package feature into contracts and Lean obligations.
#[derive(Clone, Debug)]
pub struct WorkPackageInput<'a> {
    /// A label for the owning card/spec, recorded as `Contract.service` (`work-package` default).
    pub service: Option<&'a str>,
    /// The Gherkin `Feature:` title.
    pub feature: &'a str,
    /// The scenarios returned by `conveyor_domain::work_package_spec::parse_feature`.
    pub scenarios: &'a [conveyor_domain::work_package_spec::Scenario],
    /// Optional source label recorded on every compiled contract.
    pub source: Option<&'a str>,
    /// Optional verification command recorded on every compiled contract.
    pub verification: Option<&'a str>,
}

/// One compiled work-package contract with its stable, Lean-safe identifier.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorkPackageContract {
    /// The scenario key from `parse_feature` (the stable id evidence cites).
    pub key: String,
    /// The scenario's `@verify` id.
    pub verify: String,
    /// The unique Lean identifier emitted for this scenario's `Scenario` definition.
    pub lean_ident: String,
    /// The compiled #2649 acceptance contract.
    pub contract: Contract,
}

/// The result of compiling one work-package feature in memory.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorkPackageCompilation {
    /// Compiled contracts, in authored scenario order.
    pub contracts: Vec<WorkPackageContract>,
    /// Scenarios whose steps could not be bound (or whose bound contract is malformed).
    pub gaps: Vec<ContractGap>,
    /// The Lean obligation source, importing `Conveyor.Contract`.
    pub lean_source: String,
}

/// Compile parsed work-package scenarios into #2649 contracts and a Lean obligation source.
///
/// The Gherkin is parsed by `conveyor_domain::work_package_spec::parse_feature` (never here), and
/// each scenario is compiled by the same [`compile_scenario`] the service-architecture compiler
/// uses. A scenario with an unbound step (or a malformed bound contract) becomes a named gap;
/// the card's other scenarios still compile. Arbitrary `@verify` ids are accepted and receive
/// stable, Lean-safe identifiers that are unique within the card/spec.
pub fn compile_work_package_scenarios(
    input: &WorkPackageInput<'_>,
    bindings: &Bindings,
) -> Result<WorkPackageCompilation, ContractsError> {
    let service = input.service.unwrap_or("work-package");
    let source = input.source.unwrap_or("");
    let verification = input.verification.unwrap_or("");
    let mut compiled: Vec<(String, String, Contract)> = Vec::new();
    let mut gaps = Vec::new();
    for scenario in input.scenarios {
        let steps = work_package_steps(scenario)?;
        let parsed = ParsedScenario {
            verify: scenario.verify.clone(),
            service: service.to_owned(),
            feature: input.feature.to_owned(),
            scenario: scenario.name.clone(),
            source: source.to_owned(),
            verification: verification.to_owned(),
            steps,
        };
        match compile_scenario(&parsed, &bindings.entries) {
            Ok(ScenarioOutcome::Contract(contract)) => {
                compiled.push((scenario.key.clone(), scenario.name.clone(), contract));
            }
            Ok(ScenarioOutcome::Gap(reason)) => gaps.push(ContractGap {
                verify: scenario.verify.clone(),
                service: service.to_owned(),
                scenario: scenario.name.clone(),
                reason,
            }),
            // A bound scenario whose emission is malformed is a gap on a card, never a
            // refusal of the whole card (unlike the committed AS compilation, which is strict).
            Err(ContractsError::Contract { verify, message }) => gaps.push(ContractGap {
                verify,
                service: service.to_owned(),
                scenario: scenario.name.clone(),
                reason: message,
            }),
            Err(other) => return Err(other),
        }
    }
    let identifiers = assign_work_package_identifiers(&compiled);
    let document = Contracts {
        schema: CONTRACTS_SCHEMA.to_owned(),
        sources: Vec::new(),
        contracts: compiled
            .iter()
            .map(|(_, _, contract)| contract.clone())
            .collect(),
        gaps: gaps.clone(),
    };
    let lean_source = String::from_utf8(emit_scenarios_lean_named(&document, &identifiers))
        .expect("Lean source is UTF-8");
    let contracts = compiled
        .into_iter()
        .zip(identifiers)
        .map(|((key, _, contract), lean_ident)| WorkPackageContract {
            key,
            verify: contract.verify.clone(),
            lean_ident,
            contract,
        })
        .collect();
    Ok(WorkPackageCompilation {
        contracts,
        gaps,
        lean_source,
    })
}

fn work_package_steps(
    scenario: &conveyor_domain::work_package_spec::Scenario,
) -> Result<Vec<(StepKind, String)>, ContractsError> {
    let mut steps = Vec::new();
    if !scenario.steps.is_empty() {
        for step in &scenario.steps {
            let kind = StepKind::parse(&step.kind).ok_or_else(|| ContractsError::Contract {
                verify: scenario.verify.clone(),
                message: format!("step kind `{}` is not one of given, when, then", step.kind),
            })?;
            steps.push((kind, step.text.clone()));
        }
        return Ok(steps);
    }
    for text in &scenario.given {
        steps.push((StepKind::Given, text.clone()));
    }
    for text in &scenario.when {
        steps.push((StepKind::When, text.clone()));
    }
    for text in &scenario.then {
        steps.push((StepKind::Then, text.clone()));
    }
    Ok(steps)
}

fn work_package_ident_base(verify: &str) -> String {
    let sanitized: String = verify
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || character == '_' {
                character
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = sanitized.trim_matches('_');
    if trimmed.is_empty() {
        "scenario_unnamed".to_owned()
    } else {
        format!("scenario_{trimmed}")
    }
}

fn assign_work_package_identifiers(items: &[(String, String, Contract)]) -> Vec<String> {
    let bases: Vec<String> = items
        .iter()
        .map(|(_, _, contract)| work_package_ident_base(&contract.verify))
        .collect();
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for base in &bases {
        *counts.entry(base.as_str()).or_default() += 1;
    }
    let mut used = BTreeSet::new();
    let mut identifiers = Vec::with_capacity(items.len());
    for ((key, scenario, contract), base) in items.iter().zip(&bases) {
        let mut identifier = if counts.get(base.as_str()).copied().unwrap_or(0) == 1 {
            base.clone()
        } else {
            let seed = format!("{}\0{key}\0{scenario}", contract.verify);
            format!("{base}_{}", &sha256_hex(seed.as_bytes())[..8])
        };
        let mut suffix = 2usize;
        while !used.insert(identifier.clone()) {
            identifier = format!("{base}_{suffix}");
            suffix += 1;
        }
        identifiers.push(identifier);
    }
    identifiers
}

// ── Rendering and Lean emission ──────────────────────────────────────────────────────────────

/// Render the contracts document: two-space pretty JSON, sorted maps, one trailing newline.
pub fn render_contracts(document: &Contracts) -> Result<Vec<u8>, ContractsError> {
    let mut text = serde_json::to_string_pretty(document).map_err(ContractsError::Serialize)?;
    text.push('\n');
    Ok(text.into_bytes())
}

/// The Approval domain-theory acceptance a compiled `svc-08.2` contract lowers to, if the
/// contract carries the recognised `gate_plan_by_job` precondition, the `refused` clause
/// `409 conflict` and the `row_count` clause `0` of entity `approval_decision`.
#[derive(Clone, Debug, PartialEq, Eq)]
struct ApprovalAcceptance {
    requires_gate_plan: bool,
    refused_status: u16,
    refused_code: String,
    row_count: u32,
    entity: String,
}

fn approval_acceptance(contract: &Contract) -> Option<ApprovalAcceptance> {
    if contract.action != "approvals.decide" {
        return None;
    }
    let gate_plan = contract.given.iter().any(|clause| {
        clause.kind == "precondition" && clause.name == "gate_plan_by_job" && clause.args.is_empty()
    });
    if !gate_plan {
        return None;
    }
    let (refused_status, refused_code) = contract.then.iter().find_map(|clause| {
        if clause.kind == "clause" && clause.name == "refused" {
            let status = clause.args.get("status")?.as_str()?.parse::<u16>().ok()?;
            let code = clause.args.get("code")?.as_str()?.to_owned();
            Some((status, code))
        } else {
            None
        }
    })?;
    if refused_status != 409 || refused_code != "conflict" {
        return None;
    }
    let (row_count, entity) = contract.then.iter().find_map(|clause| {
        if clause.kind == "clause" && clause.name == "row_count" {
            let count = clause
                .args
                .get("count")?
                .as_u64()
                .and_then(|value| u32::try_from(value).ok())?;
            let entity = clause.args.get("entity")?.as_str()?.to_owned();
            Some((count, entity))
        } else {
            None
        }
    })?;
    if row_count != 0 || entity != "approval_decision" {
        return None;
    }
    Some(ApprovalAcceptance {
        requires_gate_plan: true,
        refused_status,
        refused_code,
        row_count,
        entity,
    })
}

/// The Board domain-theory acceptance a compiled `svc-10.2` contract lowers to, if the
/// contract carries the recognised `card_unmovable` precondition and the `refused` +
/// `row_unchanged` clauses. Returns `(refused_status, row_unchanged)`.
fn board_acceptance(contract: &Contract) -> Option<(u16, bool)> {
    if contract.action != "cards.move" {
        return None;
    }
    let unmovable = contract.given.iter().any(|clause| {
        clause.kind == "precondition"
            && clause.name == "card_unmovable"
            && clause.args.get("target").and_then(|v| v.as_str()) == Some("requested")
    });
    if !unmovable {
        return None;
    }
    let refused_status = contract.then.iter().find_map(|clause| {
        if clause.kind == "clause" && clause.name == "refused" {
            clause
                .args
                .get("status")
                .and_then(|value| value.as_str())
                .and_then(|status| status.parse::<u16>().ok())
        } else {
            None
        }
    })?;
    let row_unchanged = contract.then.iter().any(|clause| {
        clause.kind == "clause"
            && clause.name == "row_unchanged"
            && clause.args.get("entity").and_then(|value| value.as_str()) == Some("card")
    });
    if !row_unchanged {
        return None;
    }
    Some((refused_status, row_unchanged))
}

/// Emit `proof/lean/Conveyor/Scenarios.lean` for the compiled contracts (gaps excluded).
pub fn emit_scenarios_lean(document: &Contracts) -> Vec<u8> {
    let identifiers: Vec<String> = document
        .contracts
        .iter()
        .map(|contract| lean_ident(&contract.verify))
        .collect();
    emit_scenarios_lean_named(document, &identifiers)
}

fn emit_scenarios_lean_named(document: &Contracts, identifiers: &[String]) -> Vec<u8> {
    let mut out = String::new();
    out.push_str("import Conveyor.Contract\n");
    if document
        .contracts
        .iter()
        .any(|contract| board_acceptance(contract).is_some())
    {
        out.push_str("import Conveyor.Domain.Board\n");
    }
    if document
        .contracts
        .iter()
        .any(|contract| approval_acceptance(contract).is_some())
    {
        out.push_str("import Conveyor.Domain.Approval\n");
    }
    out.push('\n');
    out.push_str("namespace Conveyor.Scenarios\n");
    out.push_str("open Conveyor.Contract\n");
    out.push('\n');
    let mut first = true;
    for (index, contract) in document.contracts.iter().enumerate() {
        if !first {
            out.push('\n');
        }
        first = false;
        let identifier = identifiers
            .get(index)
            .cloned()
            .unwrap_or_else(|| lean_ident(&contract.verify));
        out.push_str("def ");
        out.push_str(&identifier);
        out.push_str(" : Scenario :=\n");
        out.push_str("  { verify := ");
        out.push_str(&lean_string(&contract.verify));
        out.push('\n');
        out.push_str("    action := ");
        out.push_str(&lean_string(&contract.action));
        out.push('\n');
        out.push_str("    given := ");
        out.push_str(&lean_clause_list(&contract.given));
        out.push('\n');
        out.push_str("    thenClauses := ");
        out.push_str(&lean_clause_list(&contract.then));
        out.push_str(" }\n");
        out.push('\n');
        out.push_str("def ");
        out.push_str(&identifier);
        out.push_str("_wellFormed : Prop := Scenario.WellFormed ");
        out.push_str(&identifier);
        out.push('\n');
        if let Some((refused_status, row_unchanged)) = board_acceptance(contract) {
            out.push('\n');
            out.push_str("def ");
            out.push_str(&identifier);
            out.push_str("_boardAcceptance : Conveyor.Domain.Board.Acceptance :=\n");
            out.push_str("  { requiresUnmovable := true\n");
            out.push_str("    refusedStatus := ");
            out.push_str(&refused_status.to_string());
            out.push('\n');
            out.push_str("    rowUnchanged := ");
            out.push_str(if row_unchanged { "true" } else { "false" });
            out.push_str(" }\n");
            out.push('\n');
            out.push_str("def ");
            out.push_str(&identifier);
            out.push_str("_semantics (decide : Conveyor.Domain.Board.Facts → Conveyor.Domain.Board.Decision) : Prop :=\n");
            out.push_str("  Conveyor.Domain.Board.Acceptance.HoldsWith decide ");
            out.push_str(&identifier);
            out.push_str("_boardAcceptance\n");
        }
        if let Some(acceptance) = approval_acceptance(contract) {
            out.push('\n');
            out.push_str("def ");
            out.push_str(&identifier);
            out.push_str("_approvalAcceptance : Conveyor.Domain.Approval.Acceptance :=\n");
            out.push_str("  { requiresGatePlan := ");
            out.push_str(if acceptance.requires_gate_plan {
                "true"
            } else {
                "false"
            });
            out.push('\n');
            out.push_str("    refusedStatus := ");
            out.push_str(&acceptance.refused_status.to_string());
            out.push('\n');
            out.push_str("    refusedCode := ");
            out.push_str(&lean_string(&acceptance.refused_code));
            out.push('\n');
            out.push_str("    rowCount := ");
            out.push_str(&acceptance.row_count.to_string());
            out.push('\n');
            out.push_str("    entity := ");
            out.push_str(&lean_string(&acceptance.entity));
            out.push_str(" }\n");
            out.push('\n');
            out.push_str("def ");
            out.push_str(&identifier);
            out.push_str("_semantics (decide : Conveyor.Domain.Approval.Facts → Conveyor.Domain.Approval.Decision) : Prop :=\n");
            out.push_str("  Conveyor.Domain.Approval.Acceptance.HoldsWith decide ");
            out.push_str(&identifier);
            out.push_str("_approvalAcceptance\n");
        }
    }
    out.push_str("end Conveyor.Scenarios\n");
    out.into_bytes()
}

fn lean_ident(verify: &str) -> String {
    verify
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character
            } else {
                '_'
            }
        })
        .collect()
}

fn lean_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for character in value.chars() {
        match character {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            character if (character as u32) < 0x20 || character as u32 == 0x7f => {
                out.push_str(&format!("\\u{{{:x}}}", character as u32));
            }
            character => out.push(character),
        }
    }
    out.push('"');
    out
}

fn lean_clause_list(clauses: &[Clause]) -> String {
    let mut out = String::from("[");
    for (index, clause) in clauses.iter().enumerate() {
        if index > 0 {
            out.push_str(", ");
        }
        out.push_str("{ kind := ");
        out.push_str(&lean_string(&clause.kind));
        out.push_str(", name := ");
        out.push_str(&lean_string(&clause.name));
        out.push_str(", args := [");
        for (arg_index, (key, value)) in clause.args.iter().enumerate() {
            if arg_index > 0 {
                out.push_str(", ");
            }
            out.push('(');
            out.push_str(&lean_string(key));
            out.push_str(", ");
            out.push_str(&lean_string(&render_arg_value(value)));
            out.push(')');
        }
        out.push_str("] }");
    }
    out.push(']');
    out
}

fn render_arg_value(value: &serde_json::Value) -> String {
    match value {
        serde_json::Value::String(text) => text.clone(),
        serde_json::Value::Number(number) => number.to_string(),
        serde_json::Value::Bool(boolean) => boolean.to_string(),
        serde_json::Value::Null => "null".to_string(),
        serde_json::Value::Array(_) | serde_json::Value::Object(_) => {
            serde_json::to_string(value).unwrap_or_default()
        }
    }
}

/// Write both generated files, creating parent directories as needed.
pub fn write_contracts_outputs(
    document: &Contracts,
    json_out: &Path,
    lean_out: &Path,
) -> Result<(), ContractsError> {
    let json = render_contracts(document)?;
    let lean = emit_scenarios_lean(document);
    write_bytes(json_out, &json)?;
    write_bytes(lean_out, &lean)
}

/// Rebuild in memory and fail when either committed file is absent or differs; write nothing.
pub fn check_contracts_outputs(
    document: &Contracts,
    json_out: &Path,
    lean_out: &Path,
) -> Result<(), ContractsError> {
    let json = render_contracts(document)?;
    let lean = emit_scenarios_lean(document);
    for (path, fresh) in [(json_out, json), (lean_out, lean)] {
        match fs::read(path) {
            Ok(committed) => {
                if committed != fresh {
                    return Err(ContractsError::Stale {
                        path: path.to_path_buf(),
                        missing: false,
                    });
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Err(ContractsError::Stale {
                    path: path.to_path_buf(),
                    missing: true,
                });
            }
            Err(source) => {
                return Err(ContractsError::Io {
                    path: path.to_path_buf(),
                    source,
                });
            }
        }
    }
    Ok(())
}

// ── Small helpers ────────────────────────────────────────────────────────────────────────────

fn canonical(path: &Path) -> Result<PathBuf, ContractsError> {
    fs::canonicalize(path).map_err(|source| ContractsError::Io {
        path: path.to_path_buf(),
        source,
    })
}

fn write_bytes(path: &Path, bytes: &[u8]) -> Result<(), ContractsError> {
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent).map_err(|source| ContractsError::Io {
            path: parent.to_path_buf(),
            source,
        })?;
    }
    fs::write(path, bytes).map_err(|source| ContractsError::Io {
        path: path.to_path_buf(),
        source,
    })
}

fn sha256_hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;

    let digest = Sha256::digest(bytes);
    let mut encoded = String::with_capacity(64);
    for byte in digest.iter() {
        let _ = write!(encoded, "{byte:02x}");
    }
    encoded
}

fn line_of_offset(text: &str, offset: usize) -> usize {
    text[..offset.min(text.len())]
        .bytes()
        .filter(|byte| *byte == b'\n')
        .count()
        + 1
}

fn table_lines(text: &str, header: &str) -> Vec<usize> {
    text.lines()
        .enumerate()
        .filter(|(_, line)| line.trim() == header)
        .map(|(index, _)| index + 1)
        .collect()
}

/// The first line at or after `from_line` that assigns `key` a value (`key = ...`).
fn field_line(text: &str, key: &str, from_line: usize) -> Option<usize> {
    for (index, line) in text.lines().enumerate() {
        if index + 1 < from_line {
            continue;
        }
        let Some(rest) = line.trim_start().strip_prefix(key) else {
            continue;
        };
        if rest.trim_start().starts_with('=') {
            return Some(index + 1);
        }
    }
    None
}

/// The first `[<header>]` or `[<header>.*]` table header at or after `from_line`.
fn section_line(text: &str, header: &str, from_line: usize) -> Option<usize> {
    let exact = format!("[{header}]");
    let nested = format!("[{header}.");
    text.lines()
        .enumerate()
        .filter(|(index, _)| index + 1 >= from_line)
        .find(|(_, line)| {
            let trimmed = line.trim();
            trimmed == exact || trimmed.starts_with(&nested)
        })
        .map(|(index, _)| index + 1)
}

fn find_line_containing(text: &str, needle: &str, from_line: usize) -> Option<usize> {
    text.lines()
        .enumerate()
        .filter(|(index, _)| index + 1 >= from_line)
        .find(|(_, line)| line.contains(needle))
        .map(|(index, _)| index + 1)
}
