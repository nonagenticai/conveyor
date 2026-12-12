//! The per-repo vocabulary (v1), read from `proof/vocabulary.toml`.
//!
//! A `[[step]]` binds one Gherkin step's exact, trimmed text to a typed action id; an
//! `[[obligation]]` binds one `@verify` id to a Lean statement and the declaration it links to.
//! The file's header comment is the schema. Matching is exact: no patterns, no placeholders.
//!
//! Every refusal names the vocabulary file and the line it objects to.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::{Error, Link, Obligation};

/// One `[[step]]`: a step's exact text and the typed action id it stands for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepEntry {
    /// The dotted action atom, e.g. `delivery.step_enum`.
    pub id: String,
    /// The step's exact text after trimming.
    pub text: String,
}

/// The parsed and validated vocabulary.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Vocabulary {
    steps: Vec<StepEntry>,
    obligations: Vec<Obligation>,
}

impl Vocabulary {
    /// The action id bound to `text`, exactly matched after trimming.
    pub fn action_for(&self, text: &str) -> Option<&str> {
        self.steps
            .iter()
            .find(|step| step.text == text)
            .map(|step| step.id.as_str())
    }

    /// The obligation bound to `verify`.
    pub fn obligation_for(&self, verify: &str) -> Option<&Obligation> {
        self.obligations
            .iter()
            .find(|obligation| obligation.verify == verify)
    }

    /// The vocabulary's step entries, in file order.
    pub fn steps(&self) -> &[StepEntry] {
        &self.steps
    }

    /// The vocabulary's obligations, in file order.
    pub fn obligations(&self) -> &[Obligation] {
        &self.obligations
    }
}

#[derive(Deserialize)]
struct RawFile {
    #[serde(default)]
    step: Vec<RawStep>,
    #[serde(default)]
    obligation: Vec<RawObligation>,
}

#[derive(Deserialize)]
struct RawStep {
    #[serde(default)]
    id: String,
    #[serde(default)]
    text: String,
}

#[derive(Deserialize)]
struct RawObligation {
    #[serde(default)]
    verify: String,
    #[serde(default)]
    statement: String,
    #[serde(default)]
    prologue: Option<String>,
    #[serde(default)]
    theorem: Option<String>,
    #[serde(default)]
    link: Option<RawLink>,
}

#[derive(Deserialize)]
struct RawLink {
    #[serde(default)]
    backend: Option<String>,
    #[serde(default)]
    name: Option<String>,
    #[serde(default, rename = "type")]
    kind: Option<String>,
}

/// Read and validate `path`; `known_verifies` is the set of committed scenario tags.
pub fn load(path: &Path, known_verifies: &BTreeSet<String>) -> Result<Vocabulary, Error> {
    let source = fs::read_to_string(path).map_err(|source| Error::Io {
        path: path.to_path_buf(),
        source,
    })?;
    let raw: RawFile = toml::from_str(&source).map_err(|error| Error::Vocabulary {
        path: path.to_path_buf(),
        line: error.span().map(|span| line_of_offset(&source, span.start)),
        message: format!("not valid TOML: {error}"),
    })?;

    let step_headers = table_lines(&source, "[[step]]");
    let obligation_headers = table_lines(&source, "[[obligation]]");
    let mut texts: BTreeMap<&str, usize> = BTreeMap::new();
    let mut ids: BTreeMap<&str, usize> = BTreeMap::new();
    let mut steps = Vec::with_capacity(raw.step.len());
    for (index, entry) in raw.step.iter().enumerate() {
        let header = step_headers.get(index).copied();
        let id = entry.id.trim();
        let text = entry.text.trim();
        if id.is_empty() {
            return Err(refusal(
                path,
                header,
                "a [[step]] has an empty `id`".to_string(),
            ));
        }
        if text.is_empty() {
            return Err(refusal(
                path,
                header.or_else(|| assignment_line_from(&source, "id", id, 1)),
                format!("step `{id}` has an empty `text`"),
            ));
        }
        if let Some(first) = texts.insert(text, index) {
            let line = assignment_line_from(&source, "text", text, header.unwrap_or(1));
            return Err(refusal(
                path,
                line.or(header),
                format!(
                    "duplicate step text \"{text}\" (also declared at entry {})",
                    first + 1
                ),
            ));
        }
        if let Some(first) = ids.insert(id, index) {
            let line = assignment_line_from(&source, "id", id, header.unwrap_or(1));
            return Err(refusal(
                path,
                line.or(header),
                format!(
                    "duplicate step id `{id}` (also declared at entry {})",
                    first + 1
                ),
            ));
        }
        steps.push(StepEntry {
            id: id.to_string(),
            text: text.to_string(),
        });
    }

    let mut obligations = Vec::with_capacity(raw.obligation.len());
    for (index, entry) in raw.obligation.iter().enumerate() {
        let header = obligation_headers.get(index).copied();
        let verify = entry.verify.trim();
        let verify_line = assignment_line_from(&source, "verify", verify, header.unwrap_or(1));
        if !known_verifies.contains(verify) {
            return Err(refusal(
                path,
                verify_line.or(header),
                format!("obligation verify `{verify}` matches no scenario"),
            ));
        }
        if entry.statement.trim().is_empty() {
            return Err(refusal(
                path,
                verify_line.or(header),
                format!("obligation `{verify}` has an empty `statement`"),
            ));
        }
        let Some(link) = entry.link.as_ref() else {
            return Err(refusal(
                path,
                verify_line.or(header),
                format!("obligation `{verify}` has no [obligation.link]"),
            ));
        };
        let backend = link.backend.as_deref().unwrap_or("").trim();
        let name = link.name.as_deref().unwrap_or("").trim();
        let kind = link.kind.as_deref().unwrap_or("").trim();
        if backend.is_empty() || name.is_empty() || kind.is_empty() {
            let missing = if backend.is_empty() {
                "backend"
            } else if name.is_empty() {
                "name"
            } else {
                "type"
            };
            let line = link_header_line(&source, header.unwrap_or(1));
            return Err(refusal(
                path,
                line.or(verify_line).or(header),
                format!("obligation `{verify}` link is missing `{missing}`"),
            ));
        }
        if backend != "extracted" && backend != "model" {
            let line = link_header_line(&source, header.unwrap_or(1));
            return Err(refusal(
                path,
                line.or(verify_line).or(header),
                format!(
                    "obligation `{verify}` link backend `{backend}` is neither `extracted` nor `model`"
                ),
            ));
        }
        obligations.push(Obligation {
            verify: verify.to_string(),
            statement: entry.statement.clone(),
            prologue: entry.prologue.clone(),
            theorem: entry
                .theorem
                .as_deref()
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .map(str::to_string),
            link: Link {
                backend: backend.to_string(),
                name: name.to_string(),
                kind: kind.to_string(),
            },
        });
    }

    Ok(Vocabulary { steps, obligations })
}

fn refusal(path: &Path, line: Option<usize>, message: String) -> Error {
    Error::Vocabulary {
        path: PathBuf::from(path),
        line,
        message,
    }
}

fn line_of_offset(text: &str, offset: usize) -> usize {
    text[..offset.min(text.len())]
        .bytes()
        .filter(|byte| *byte == b'\n')
        .count()
        + 1
}

/// The 1-based line numbers of each exact `header` line (`[[step]]`, `[[obligation]]`).
fn table_lines(text: &str, header: &str) -> Vec<usize> {
    text.lines()
        .enumerate()
        .filter(|(_, line)| line.trim() == header)
        .map(|(index, _)| index + 1)
        .collect()
}

/// The first line at or after `from_line` that assigns `value` to `key` (`text = "..."`).
fn assignment_line_from(text: &str, key: &str, value: &str, from_line: usize) -> Option<usize> {
    for (index, line) in text.lines().enumerate() {
        if index + 1 < from_line {
            continue;
        }
        let Some(rest) = line.trim_start().strip_prefix(key) else {
            continue;
        };
        if rest.trim_start().starts_with('=') && rest.contains(value) {
            return Some(index + 1);
        }
    }
    None
}

/// The first `[obligation.link]` header at or after `from_line`.
fn link_header_line(text: &str, from_line: usize) -> Option<usize> {
    text.lines()
        .enumerate()
        .filter(|(index, _)| index + 1 >= from_line)
        .find(|(_, line)| line.trim() == "[obligation.link]")
        .map(|(index, _)| index + 1)
}
