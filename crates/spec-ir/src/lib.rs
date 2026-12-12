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

mod vocabulary;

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
