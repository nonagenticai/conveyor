//! The deterministic spec IR, version 2 (conveyor#2335 cards C1 and C2).
//!
//! Committed Gherkin feature files under `proof/features/` are parsed by the domain crate's
//! [`conveyor_domain::work_package_spec::parse_feature`] and projected into one stable document,
//! `proof/generated/spec.ir.json`, that later cards generate Lean statements from. Version 2 adds
//! the per-repo vocabulary: each step carries the typed action the vocabulary binds to its exact
//! text, and each scenario carries the Lean obligation bound to its `@verify` id.
//!
//! Determinism is a contract, not a convenience: sources are sorted by path and scenarios by
//! `verify` (then key and file), JSON is pretty-printed with two spaces and LF, and the document
//! ends with exactly one newline. There are no timestamps and no absolute paths.

use std::collections::BTreeSet;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use conveyor_domain::work_package_spec::{SpecError, parse_feature};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub mod contracts;
pub mod rules;
mod vocabulary;

pub use contracts::{
    Bindings, CONTRACTS_SCHEMA, Clause, Contract, ContractGap, ContractSource, Contracts,
    ContractsError, EMBEDDED_BINDINGS, WorkPackageCompilation, WorkPackageContract,
    WorkPackageInput, build_contracts, check_contracts_outputs, compile_work_package_scenarios,
    emit_scenarios_lean, render_contracts, write_contracts_outputs,
};
pub use rules::{
    DECISION_TABLE_SCHEMA, DecisionTable, FactValue, InputKind, RULES_RUNTIME_SCHEMA,
    RULES_VECTORS_SCHEMA, Rule, RulesError, build_rules, check_rules_outputs, combinations,
    evaluate, lean_module_name, load_table, parse_table, render_lean, render_python,
    render_runtime_json, render_vectors_json, write_rules_outputs,
};
pub use vocabulary::{StepEntry, Vocabulary, load as load_vocabulary};

/// The IR schema version written into every document.
pub const IR_VERSION: u32 = 2;

/// One committed feature source and the SHA-256 of its bytes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Source {
    /// The repo-relative path of the feature file.
    pub path: String,
    /// The lowercase hex SHA-256 of the file's bytes.
    pub sha256: String,
}

/// One scenario step, with the structure Gherkin attaches to it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Step {
    /// The resolved step type: `given`, `when` or `then`.
    pub kind: String,
    /// The step text, outline placeholders substituted.
    pub text: String,
    /// The step's docstring, when it carries one.
    pub docstring: Option<String>,
    /// The step's data table rows, when it carries one.
    pub table: Option<Vec<Vec<String>>>,
    /// The typed action id the vocabulary binds to this step's exact text (v2).
    pub action: Option<String>,
    /// Whether a `[[step]]` matched this step's exact text (v2).
    pub formal: bool,
    /// Why no `[[step]]` matched this step, when none did (v2).
    pub reason: Option<String>,
}

/// The Lean declaration an obligation is linked to (v2).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Link {
    /// `extracted` (the Aeneas translation) or `model` (a spec-side definition).
    pub backend: String,
    /// The linked declaration, e.g. `Step.requires`.
    pub name: String,
    /// Its Lean type, e.g. `Step → Result (Slice Step)`.
    #[serde(rename = "type")]
    pub kind: String,
}

/// The Lean statement bound to one scenario's `@verify` id (v2).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Obligation {
    /// The `@verify=<id>` this obligation is bound to.
    pub verify: String,
    /// The Lean `Prop` expression the scenario asserts.
    pub statement: String,
    /// Lean declarations the statement needs, when it needs any.
    pub prologue: Option<String>,
    /// The hand-written theorem that proves `statement`, when the vocabulary names it. The
    /// generated `def` is named from the `@verify` id; this field names the proof, so a reader or
    /// the manifest never points at a `Prop` as if it were a theorem.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theorem: Option<String>,
    /// The declaration the statement is stated over.
    pub link: Link,
}

/// One acceptance scenario in the IR.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Scenario {
    /// The scenario's `@verify=<id>` tag.
    pub verify: String,
    /// The slug of the expanded scenario name.
    pub key: String,
    /// The `Feature:` title the scenario is stated under.
    pub feature: String,
    /// The repo-relative path of the feature file.
    pub file: String,
    /// The scenario's steps in authored order.
    pub steps: Vec<Step>,
    /// Whether every step matched and this scenario's verify id has an obligation (v2).
    pub formal: bool,
    /// The Lean obligation bound to this scenario's verify id, when one exists (v2).
    pub obligation: Option<Obligation>,
}

/// One complete IR document.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ir {
    /// The schema version; always [`IR_VERSION`].
    pub ir_version: u32,
    /// The feature sources, sorted by path.
    pub sources: Vec<Source>,
    /// The scenarios, sorted by `verify` then key then file.
    pub scenarios: Vec<Scenario>,
    /// The vocabulary the scenarios were built against, for line-named refusals. It is not part
    /// of the IR document: the committed JSON carries no absolute path and no build input.
    #[serde(skip)]
    pub vocabulary: Option<PathBuf>,
}

/// The manifest schema version written into every manifest.
pub const MANIFEST_VERSION: u32 = 1;

/// The command that discharges one manifest entry.
pub const EVIDENCE_COMMAND: &str = "bash proof/scripts/check.sh";

/// One generated statement and the evidence that pins it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManifestEntry {
    /// The scenario's `@verify=<id>`.
    pub verify: String,
    /// The name of the hand-written theorem that proves `statement`, when the vocabulary names
    /// one. `null` says the proof is not named; it never falls back to the generated `Prop`
    /// (`ProofOrder`), which is a proposition, not a proof.
    pub theorem: Option<String>,
    /// The Lean `Prop` expression the declaration is defined as.
    pub statement: String,
    /// The declaration the statement is stated over.
    pub link: Link,
    /// `extracted` for an Aeneas-backed link, `assumed` otherwise.
    pub grade: String,
    /// The command that discharges the entry.
    pub evidence_command: String,
    /// The lowercase hex SHA-256 of the generated Lean file.
    pub lean_sha256: String,
    /// The lowercase hex SHA-256 of `proof/extracted/ProofCore.lean`.
    pub extracted_sha256: String,
}

/// One scenario that has no generated statement, and why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Gap {
    /// The scenario's `@verify=<id>`.
    pub verify: String,
    /// The first unmatched step's reason, or the missing obligation.
    pub reason: String,
}

/// The machine-readable companion to the generated Lean file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    /// The schema version; always [`MANIFEST_VERSION`].
    pub version: u32,
    /// One entry per formal scenario, in IR order.
    pub scenarios: Vec<ManifestEntry>,
    /// One entry per non-formal scenario, in IR order.
    pub gaps: Vec<Gap>,
}

/// Why the IR could not be built, read or compared.
#[derive(Debug)]
pub enum Error {
    /// A filesystem read or write failed.
    Io {
        /// The path the operation addressed.
        path: PathBuf,
        /// The underlying error.
        source: std::io::Error,
    },
    /// A feature file is not valid UTF-8.
    NotUtf8(PathBuf),
    /// A feature file has no non-blank `Feature:` title.
    MissingTitle(PathBuf),
    /// The feature directory holds no `.feature` file.
    NoFeatureFiles(PathBuf),
    /// A file lies outside the repository root, so no repo-relative path exists.
    OutsideRoot {
        /// The file that could not be relativised.
        path: PathBuf,
        /// The repository root it was measured against.
        root: PathBuf,
    },
    /// A feature file failed to parse or validate.
    Feature {
        /// The file that failed.
        path: PathBuf,
        /// The parser's refusal.
        source: SpecError,
    },
    /// The IR could not be serialised.
    Serialize(serde_json::Error),
    /// The vocabulary is malformed or does not validate.
    Vocabulary {
        /// The vocabulary file the refusal names.
        path: PathBuf,
        /// The 1-based line it names, when one is known.
        line: Option<usize>,
        /// What is wrong.
        message: String,
    },
    /// The committed document differs from a fresh build.
    Differs,
    /// A generated file differs from a fresh emission.
    Stale(PathBuf),
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => write!(formatter, "{}: {source}", path.display()),
            Self::NotUtf8(path) => write!(formatter, "{} is not UTF-8", path.display()),
            Self::MissingTitle(path) => {
                write!(formatter, "{} has no Feature: title", path.display())
            }
            Self::NoFeatureFiles(dir) => {
                write!(formatter, "no .feature files in {}", dir.display())
            }
            Self::OutsideRoot { path, root } => {
                write!(
                    formatter,
                    "{} is not under {}",
                    path.display(),
                    root.display()
                )
            }
            Self::Feature { path, source } => write!(formatter, "{}: {source}", path.display()),
            Self::Serialize(source) => write!(formatter, "cannot render the IR: {source}"),
            Self::Vocabulary {
                path,
                line: Some(line),
                message,
            } => write!(formatter, "{}:{line}: {message}", path.display()),
            Self::Vocabulary {
                path,
                line: None,
                message,
            } => write!(formatter, "{}: {message}", path.display()),
            Self::Differs => write!(formatter, "the output differs from a fresh build"),
            Self::Stale(path) => write!(
                formatter,
                "{} differs from a fresh emission; run `spec-ir emit-lean`",
                path.display()
            ),
        }
    }
}

impl std::error::Error for Error {}

/// Build the IR from every `*.feature` file in `features_dir`, applying `vocabulary`.
///
/// `repo_root` anchors the repo-relative `path`/`file` values; both directories are canonicalised
/// first. Sources are sorted by path and scenarios by `verify`, then key, then file. The
/// vocabulary is validated against the committed scenarios before any step is annotated.
pub fn build(features_dir: &Path, repo_root: &Path, vocabulary: &Path) -> Result<Ir, Error> {
    let root = canonical(repo_root)?;
    let dir = canonical(features_dir)?;

    let mut files = Vec::new();
    for entry in fs::read_dir(&dir).map_err(|source| Error::Io {
        path: dir.clone(),
        source,
    })? {
        let entry = entry.map_err(|source| Error::Io {
            path: dir.clone(),
            source,
        })?;
        let path = entry.path();
        if path
            .extension()
            .is_some_and(|extension| extension == "feature")
        {
            files.push(path);
        }
    }
    files.sort();
    if files.is_empty() {
        return Err(Error::NoFeatureFiles(dir));
    }

    let mut sources = Vec::with_capacity(files.len());
    let mut scenarios = Vec::new();
    for path in files {
        let bytes = fs::read(&path).map_err(|source| Error::Io {
            path: path.clone(),
            source,
        })?;
        let text = std::str::from_utf8(&bytes).map_err(|_| Error::NotUtf8(path.clone()))?;
        let feature = feature_title(text)
            .ok_or_else(|| Error::MissingTitle(path.clone()))?
            .to_owned();
        let file = path
            .strip_prefix(&root)
            .map_err(|_| Error::OutsideRoot {
                path: path.clone(),
                root: root.clone(),
            })?
            .to_string_lossy()
            .replace('\\', "/");

        let parsed = parse_feature(text).map_err(|source| Error::Feature {
            path: path.clone(),
            source,
        })?;
        for scenario in parsed {
            scenarios.push(Scenario {
                verify: scenario.verify,
                key: scenario.key,
                feature: feature.clone(),
                file: file.clone(),
                steps: scenario.steps.into_iter().map(step).collect(),
                formal: false,
                obligation: None,
            });
        }
        sources.push(Source {
            path: file,
            sha256: sha256_hex(&bytes),
        });
    }

    sources.sort_by(|left, right| left.path.cmp(&right.path));
    scenarios.sort_by(|left, right| {
        left.verify
            .cmp(&right.verify)
            .then_with(|| left.key.cmp(&right.key))
            .then_with(|| left.file.cmp(&right.file))
    });

    let known_verifies: BTreeSet<String> = scenarios
        .iter()
        .map(|scenario| scenario.verify.clone())
        .collect();
    let vocabulary_path = vocabulary.to_path_buf();
    let vocabulary = vocabulary::load(vocabulary, &known_verifies)?;

    for scenario in &mut scenarios {
        let mut all_matched = true;
        for step in &mut scenario.steps {
            match vocabulary.action_for(&step.text) {
                Some(action) => {
                    step.action = Some(action.to_string());
                    step.formal = true;
                }
                None => {
                    all_matched = false;
                    step.reason = Some(format!(
                        "no [[step]] in the vocabulary matches \"{}\"",
                        step.text
                    ));
                }
            }
        }
        scenario.obligation = vocabulary.obligation_for(&scenario.verify).cloned();
        scenario.formal = all_matched && scenario.obligation.is_some();
    }

    Ok(Ir {
        ir_version: IR_VERSION,
        sources,
        scenarios,
        vocabulary: Some(vocabulary_path),
    })
}

/// Render the IR: pretty JSON, LF, one trailing newline.
pub fn render(ir: &Ir) -> Result<Vec<u8>, Error> {
    let mut text = serde_json::to_string_pretty(ir).map_err(Error::Serialize)?;
    text.push('\n');
    Ok(text.into_bytes())
}

/// Write the IR to `out`, creating its parent directory when needed.
pub fn write(ir: &Ir, out: &Path) -> Result<(), Error> {
    if let Some(parent) = out.parent().filter(|parent| !parent.as_os_str().is_empty()) {
        fs::create_dir_all(parent).map_err(|source| Error::Io {
            path: parent.to_path_buf(),
            source,
        })?;
    }
    fs::write(out, render(ir)?).map_err(|source| Error::Io {
        path: out.to_path_buf(),
        source,
    })
}

/// Compare a fresh build with the committed bytes.
///
/// Returns [`Error::Differs`] when they are not byte-identical. The caller names the path.
pub fn check_committed(ir: &Ir, committed: &[u8]) -> Result<(), Error> {
    if render(ir)? == committed {
        Ok(())
    } else {
        Err(Error::Differs)
    }
}

/// Generate `proof/generated/Spec.lean` from the IR.
///
/// The file is byte-stable: every formal scenario contributes its prologue verbatim and one
/// `def <Theorem> : Prop`, every distinct link contributes one `#check`, and every non-formal
/// scenario contributes only a `-- GAP` comment. LF only, one trailing newline.
pub fn emit_lean(ir: &Ir) -> Result<Vec<u8>, Error> {
    let mut out = String::new();
    out.push_str("/- generated by `cargo run -p conveyor-spec-ir -- emit-lean`; do not edit -/\n");
    out.push_str("import ProofCore\n");
    out.push_str("open Aeneas Aeneas.Std Result ControlFlow Error\n");
    out.push_str("open conveyor_proof_core\n");
    out.push_str("namespace Spec\n");

    // One `def` per formal scenario, with its prologue, in IR order.
    let mut links: Vec<(&str, &str)> = Vec::new();
    for scenario in ir.scenarios.iter().filter(|scenario| scenario.formal) {
        let obligation = formal_obligation(ir, scenario)?;
        let theorem = theorem_name(&scenario.verify)
            .map_err(|candidate| invalid_identifier(ir, &scenario.verify, &candidate))?;

        out.push('\n');
        if let Some(prologue) = obligation.prologue.as_deref() {
            let prologue = prologue.trim_end();
            if !prologue.is_empty() {
                out.push_str(prologue);
                out.push('\n');
                out.push('\n');
            }
        }
        out.push_str("def ");
        out.push_str(&theorem);
        out.push_str(" : Prop := ");
        out.push_str(obligation.statement.trim());
        out.push('\n');

        if !links.iter().any(|(name, kind)| {
            *name == obligation.link.name.as_str() && *kind == obligation.link.kind.as_str()
        }) {
            links.push((&obligation.link.name, &obligation.link.kind));
        }
    }

    // One `#check` per distinct link (name and type), after the definitions.
    if !links.is_empty() {
        out.push('\n');
        for (name, kind) in links {
            out.push_str("#check (");
            out.push_str(name);
            out.push_str(" : ");
            out.push_str(kind);
            out.push_str(")\n");
        }
    }

    // Gaps are comments only, never a `def`: the machine-readable list is the manifest.
    let gaps: Vec<&Scenario> = ir
        .scenarios
        .iter()
        .filter(|scenario| !scenario.formal)
        .collect();
    if !gaps.is_empty() {
        out.push('\n');
        for scenario in gaps {
            out.push_str("-- GAP ");
            out.push_str(&scenario.verify);
            out.push_str(": ");
            out.push_str(&gap_reason(scenario));
            out.push('\n');
        }
    }

    out.push_str("end Spec\n");
    Ok(out.into_bytes())
}

/// Generate `proof/generated/manifest.json` for the Lean bytes `lean_bytes` was built from.
///
/// `extracted` is the Aeneas output (`proof/extracted/ProofCore.lean`); its SHA-256 pins the
/// code the statements are stated over. Pretty JSON, LF, one trailing newline.
pub fn emit_manifest(ir: &Ir, lean_bytes: &[u8], extracted: &Path) -> Result<Vec<u8>, Error> {
    let extracted_bytes = fs::read(extracted).map_err(|source| Error::Io {
        path: extracted.to_path_buf(),
        source,
    })?;
    let lean_sha256 = sha256_hex(lean_bytes);
    let extracted_sha256 = sha256_hex(&extracted_bytes);

    let mut scenarios = Vec::new();
    for scenario in ir.scenarios.iter().filter(|scenario| scenario.formal) {
        let obligation = formal_obligation(ir, scenario)?;
        let theorem = match obligation.theorem.as_deref() {
            Some(name) if is_lean_identifier(name) => Some(name.to_string()),
            Some(name) => return Err(invalid_identifier(ir, &scenario.verify, name)),
            None => None,
        };
        let grade = if obligation.link.backend == "extracted" {
            "extracted"
        } else {
            "assumed"
        };
        scenarios.push(ManifestEntry {
            verify: scenario.verify.clone(),
            theorem,
            statement: obligation.statement.trim().to_string(),
            link: obligation.link.clone(),
            grade: grade.to_string(),
            evidence_command: EVIDENCE_COMMAND.to_string(),
            lean_sha256: lean_sha256.clone(),
            extracted_sha256: extracted_sha256.clone(),
        });
    }
    let gaps = ir
        .scenarios
        .iter()
        .filter(|scenario| !scenario.formal)
        .map(|scenario| Gap {
            verify: scenario.verify.clone(),
            reason: gap_reason(scenario),
        })
        .collect();

    let manifest = Manifest {
        version: MANIFEST_VERSION,
        scenarios,
        gaps,
    };
    let mut text = serde_json::to_string_pretty(&manifest).map_err(Error::Serialize)?;
    text.push('\n');
    Ok(text.into_bytes())
}

/// Write both generated files, creating their parent directories when needed.
pub fn write_generated(
    ir: &Ir,
    lean_out: &Path,
    manifest_out: &Path,
    extracted: &Path,
) -> Result<(), Error> {
    let lean = emit_lean(ir)?;
    let manifest = emit_manifest(ir, &lean, extracted)?;
    write_bytes(lean_out, &lean)?;
    write_bytes(manifest_out, &manifest)
}

/// Compare both generated files with a fresh emission, naming the first stale file.
pub fn check_generated(
    ir: &Ir,
    lean_out: &Path,
    manifest_out: &Path,
    extracted: &Path,
) -> Result<(), Error> {
    let lean = emit_lean(ir)?;
    let manifest = emit_manifest(ir, &lean, extracted)?;
    for (path, fresh) in [(lean_out, lean), (manifest_out, manifest)] {
        let committed = fs::read(path).map_err(|source| Error::Io {
            path: path.to_path_buf(),
            source,
        })?;
        if committed != fresh {
            return Err(Error::Stale(path.to_path_buf()));
        }
    }
    Ok(())
}

fn formal_obligation<'a>(ir: &Ir, scenario: &'a Scenario) -> Result<&'a Obligation, Error> {
    scenario
        .obligation
        .as_ref()
        .ok_or_else(|| Error::Vocabulary {
            path: vocabulary_path(ir),
            line: None,
            message: format!(
                "scenario `{}` is formal but has no obligation",
                scenario.verify
            ),
        })
}

/// The first unmatched step's reason, else the missing obligation.
fn gap_reason(scenario: &Scenario) -> String {
    scenario
        .steps
        .iter()
        .find_map(|step| step.reason.as_deref())
        .map_or_else(
            || {
                format!(
                    "no [[obligation]] in the vocabulary for {}",
                    scenario.verify
                )
            },
            str::to_owned,
        )
}

/// `PROOF-ORDER` → `ProofOrder`: split on `-`/`_`, capitalise each segment, join.
///
/// Returns the candidate in the error when it is not a valid Lean identifier (first character an
/// ASCII letter, the rest ASCII alphanumerics, `_` or `'`).
fn theorem_name(verify: &str) -> Result<String, String> {
    let candidate: String = verify.split(['-', '_']).map(capitalise).collect();
    if is_lean_identifier(&candidate) {
        Ok(candidate)
    } else {
        Err(candidate)
    }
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

fn is_lean_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    matches!(chars.next(), Some(first) if first.is_ascii_alphabetic())
        && chars.all(|character| {
            character.is_ascii_alphanumeric() || character == '_' || character == '\''
        })
}

fn invalid_identifier(ir: &Ir, verify: &str, candidate: &str) -> Error {
    let path = vocabulary_path(ir);
    Error::Vocabulary {
        path: path.clone(),
        line: vocabulary_line(&path, verify),
        message: format!("`{verify}` does not produce a valid Lean identifier (got `{candidate}`)"),
    }
}

fn vocabulary_path(ir: &Ir) -> PathBuf {
    ir.vocabulary
        .clone()
        .unwrap_or_else(|| PathBuf::from("proof/vocabulary.toml"))
}

/// The first line that assigns `value` to `verify`, as the vocabulary declares it.
fn vocabulary_line(path: &Path, verify: &str) -> Option<usize> {
    let source = fs::read_to_string(path).ok()?;
    source.lines().enumerate().find_map(|(index, line)| {
        let rest = line.trim_start().strip_prefix("verify")?;
        (rest.trim_start().starts_with('=') && rest.contains(verify)).then_some(index + 1)
    })
}

fn write_bytes(path: &Path, bytes: &[u8]) -> Result<(), Error> {
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent).map_err(|source| Error::Io {
            path: parent.to_path_buf(),
            source,
        })?;
    }
    fs::write(path, bytes).map_err(|source| Error::Io {
        path: path.to_path_buf(),
        source,
    })
}

fn step(step: conveyor_domain::work_package_spec::ScenarioStep) -> Step {
    Step {
        kind: step.kind,
        text: step.text,
        docstring: step.docstring,
        table: step.table,
        action: None,
        formal: false,
        reason: None,
    }
}

fn feature_title(text: &str) -> Option<&str> {
    text.lines()
        .find_map(|line| line.strip_prefix("Feature:"))
        .map(str::trim)
        .filter(|title| !title.is_empty())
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

fn canonical(path: &Path) -> Result<PathBuf, Error> {
    fs::canonicalize(path).map_err(|source| Error::Io {
        path: path.to_path_buf(),
        source,
    })
}
