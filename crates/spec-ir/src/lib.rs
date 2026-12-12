//! The deterministic spec IR, version 1 (conveyor#2335 card C1).
//!
//! Committed Gherkin feature files under `proof/features/` are parsed by the domain crate's
//! [`conveyor_domain::work_package_spec::parse_feature`] and projected into one stable document,
//! `proof/generated/spec.ir.json`, that later cards generate Lean statements from. The IR carries
//! no vocabulary and no Lean work; it is only the scenario skeleton.
//!
//! Determinism is a contract, not a convenience: sources are sorted by path and scenarios by
//! `verify` (then key and file), JSON is pretty-printed with two spaces and LF, and the document
//! ends with exactly one newline. There are no timestamps and no absolute paths.

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use conveyor_domain::work_package_spec::{SpecError, parse_feature};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// The IR schema version written into every document.
pub const IR_VERSION: u32 = 1;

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
            Self::Differs => write!(formatter, "the output differs from a fresh build"),
        }
    }
}

impl std::error::Error for Error {}

/// Build the IR from every `*.feature` file in `features_dir`.
///
/// `repo_root` anchors the repo-relative `path`/`file` values; both directories are canonicalised
/// first. Sources are sorted by path and scenarios by `verify`, then key, then file.
pub fn build(features_dir: &Path, repo_root: &Path) -> Result<Ir, Error> {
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
