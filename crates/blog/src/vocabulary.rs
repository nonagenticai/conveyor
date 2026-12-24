//! The vocabulary loader — reads the pinned homepage contract files, vendors nothing.
//!
//! The taxonomy, the role map, the research-question register, the source registry and the
//! `I18N_PAGES` basename set are homepage data. conveyor reads them **at the pinned
//! `content_ref`** (B01's commit), records a sha256 for each, and never writes or copies them.
//! This module is pure: the file contents arrive as [`VocabularyInput`] strings and are parsed
//! here, so the loader can be tested without a filesystem and the pipeline never forks the
//! vocabulary. Malformed input is an error, never an empty set.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use regex::Regex;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// The pinned files, verbatim, plus the ref they were read at.
///
/// `content_ref` names the homepage commit. The five byte strings are the files at that commit;
/// their sha256 become the digests the evidence records.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct VocabularyInput {
    /// The homepage commit the files were read at (B01's pin).
    pub content_ref: String,
    /// `docs/blog/taxonomy.json`.
    pub taxonomy_json: String,
    /// `docs/blog/role-map.md`.
    pub role_map_md: String,
    /// `docs/blog/research-questions.md`.
    pub research_questions_md: String,
    /// `docs/blog/sources.toml`.
    pub sources_toml: String,
    /// `scripts/build.py` — only its `I18N_PAGES` block is read.
    pub build_py: String,
}

/// The taxonomy's id sets and word bands, exactly as the checker reads them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Taxonomy {
    /// `beats.order` — the seven argument beats, in order.
    pub beats: Vec<String>,
    /// `beats.labels` — the template beat labels `blog_check.py` rejects as `<h2>` headings
    /// (BLOG-SPEC §8.1: a heading phrased as the beat label is scaffolding, not the question).
    #[serde(default)]
    pub beat_labels: BTreeMap<String, String>,
    /// `series` ids mapped to their `[min, max]` word band.
    pub series: BTreeMap<String, [u64; 2]>,
    /// `audience` ids.
    pub audience: BTreeSet<String>,
    /// `evidence` ids.
    pub evidence: BTreeSet<String>,
    /// `stance` ids (RQs).
    pub stance: BTreeSet<String>,
    /// `relevance` ids (roles).
    pub relevance: BTreeSet<String>,
    /// `topics` ids.
    pub topics: BTreeSet<String>,
}

impl Taxonomy {
    /// Whether `audience` names a taxonomy audience id (`leader`, `consultant`, `technical`).
    ///
    /// This is the set the manifest's `audience:` field and a commission's `audience` are checked
    /// against; an id outside it is an unknown label, never a new one.
    pub fn knows_audience(&self, audience: &str) -> bool {
        self.audience.contains(audience)
    }

    /// The `[min, max]` word band `series` selects, or `None` when the series is not defined.
    pub fn word_band(&self, series: &str) -> Option<[u64; 2]> {
        self.series.get(series).copied()
    }
}

/// The registry metadata the dossier ledger reads for one source (`sources.toml` table).
///
/// `kind` and `form` keep the raw TOML value (as JSON, preserving strings, integers, booleans,
/// arrays and tables) rather than coercing a non-string to `None`: the ledger's fallback
/// registry must observe the same malformed value an explicit `sources.toml` does, so a
/// malformed `form = 3` emits the homepage `has form 3; form must be paper or book` finding.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SourceMetadata {
    /// The source's declared `kind` (`primary`/`secondary`), as its raw value, when present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<serde_json::Value>,
    /// The source's declared `form` (`paper`/`book`), as its raw value, when present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub form: Option<serde_json::Value>,
}

/// The parsed vocabulary and the sha256 of each source file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Vocabulary {
    /// The homepage commit these files were read at.
    pub content_ref: String,
    /// `taxonomy.json`, `role-map.md`, `research-questions.md`, `sources.toml`, `build.py` → hex.
    pub digests: BTreeMap<String, String>,
    /// The taxonomy's id sets and word bands.
    pub taxonomy: Taxonomy,
    /// Role ids: the backticked-kebab first cells of `role-map.md`'s tables.
    pub roles: BTreeSet<String>,
    /// Research-question ids mapped to their register status (`open`, `partial`, …).
    pub rqs: BTreeMap<String, String>,
    /// Source ids: the top-level table names of `sources.toml`.
    pub sources: BTreeSet<String>,
    /// The parsed `sources.toml` registry metadata (`kind`, `form`, raw) per source id.
    ///
    /// The dossier ledger's fallback registry uses this when a caller supplies no `sources.toml`
    /// (the live `blog.check` path), so a `form = "paper"` source, a `kind = "secondary"` source
    /// and a malformed value such as `form = 3` keep their registry rules without a second copy
    /// of the file. Defaulted so a vocabulary stored before this field existed still
    /// deserializes; its fallback metadata is then empty, while `sources` still resolves the ids.
    #[serde(default)]
    pub sources_metadata: BTreeMap<String, SourceMetadata>,
    /// `I18N_PAGES` basenames read out of `build.py`.
    pub i18n_basenames: BTreeSet<String>,
}

/// A malformed pinned file. The loader refuses rather than falling back to an empty set.
#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    /// `field` (the file or key) is not what the contract requires.
    #[error("{field}: {detail}")]
    Invalid {
        /// The file or key that failed.
        field: &'static str,
        /// What was wrong.
        detail: String,
    },
}

impl LoadError {
    fn invalid(field: &'static str, detail: impl Into<String>) -> Self {
        Self::Invalid {
            field,
            detail: detail.into(),
        }
    }

    /// The file or key that failed, for an action's `errors[].field`.
    pub fn field(&self) -> &'static str {
        match self {
            Self::Invalid { field, .. } => field,
        }
    }
}

/// Parse the pinned files into a [`Vocabulary`], recording a sha256 for each.
pub fn load_vocabulary(input: &VocabularyInput) -> Result<Vocabulary, LoadError> {
    let taxonomy = parse_taxonomy(&input.taxonomy_json)?;
    let (sources, sources_metadata) = parse_sources(&input.sources_toml)?;
    let roles = parse_roles(&input.role_map_md);
    let rqs = parse_rqs(&input.research_questions_md);
    let i18n_basenames = parse_i18n_basenames(&input.build_py);

    let mut digests = BTreeMap::new();
    digests.insert(
        "taxonomy.json".to_string(),
        sha256_hex(input.taxonomy_json.as_bytes()),
    );
    digests.insert(
        "role-map.md".to_string(),
        sha256_hex(input.role_map_md.as_bytes()),
    );
    digests.insert(
        "research-questions.md".to_string(),
        sha256_hex(input.research_questions_md.as_bytes()),
    );
    digests.insert(
        "sources.toml".to_string(),
        sha256_hex(input.sources_toml.as_bytes()),
    );
    digests.insert(
        "build.py".to_string(),
        sha256_hex(input.build_py.as_bytes()),
    );

    Ok(Vocabulary {
        content_ref: input.content_ref.clone(),
        digests,
        taxonomy,
        roles,
        rqs,
        sources,
        sources_metadata,
        i18n_basenames,
    })
}

/// Parse `docs/blog/taxonomy.json` into the [`Taxonomy`] the checker reads.
///
/// Public so a producer that needs only the vocabulary's ids and word bands (a commission's
/// audience and word target) validates against the same pinned taxonomy instead of forking it.
pub fn parse_taxonomy(text: &str) -> Result<Taxonomy, LoadError> {
    let value: serde_json::Value = serde_json::from_str(text)
        .map_err(|error| LoadError::invalid("taxonomy.json", format!("not valid JSON: {error}")))?;
    let object = value
        .as_object()
        .ok_or_else(|| LoadError::invalid("taxonomy.json", "top level is not an object"))?;

    let id_set = |key: &str| -> Result<BTreeSet<String>, LoadError> {
        object
            .get(key)
            .and_then(|value| value.as_object())
            .map(|table| table.keys().cloned().collect())
            .ok_or_else(|| LoadError::invalid("taxonomy.json", format!("'{key}' is not an object")))
    };

    let beats_object = object
        .get("beats")
        .and_then(|value| value.as_object())
        .ok_or_else(|| LoadError::invalid("taxonomy.json", "'beats' is not an object"))?;
    let order = beats_object
        .get("order")
        .and_then(|value| value.as_array())
        .ok_or_else(|| LoadError::invalid("taxonomy.json", "'beats.order' is not an array"))?;
    let beats: Vec<String> = order
        .iter()
        .map(|value| value.as_str().map(str::to_string))
        .collect::<Option<Vec<_>>>()
        .ok_or_else(|| LoadError::invalid("taxonomy.json", "'beats.order' has a non-string"))?;

    let labels = beats_object
        .get("labels")
        .and_then(|value| value.as_object())
        .ok_or_else(|| LoadError::invalid("taxonomy.json", "'beats.labels' is not an object"))?;
    if labels.is_empty() {
        return Err(LoadError::invalid(
            "taxonomy.json",
            "'beats.labels' must not be empty: the homepage taxonomy_problems requires the \
             beat labels the heading rule rejects",
        ));
    }
    let mut beat_labels = BTreeMap::new();
    for (id, label) in labels {
        let label = label.as_str().ok_or_else(|| {
            LoadError::invalid(
                "taxonomy.json",
                format!("'beats.labels.{id}' is not a string"),
            )
        })?;
        beat_labels.insert(id.clone(), label.to_owned());
    }

    let series_object = object
        .get("series")
        .and_then(|value| value.as_object())
        .ok_or_else(|| LoadError::invalid("taxonomy.json", "'series' is not an object"))?;
    let mut series = BTreeMap::new();
    for (id, definition) in series_object {
        let words = definition
            .get("words")
            .and_then(|value| value.as_array())
            .ok_or_else(|| {
                LoadError::invalid("taxonomy.json", format!("series '{id}' has no words array"))
            })?;
        let lo = words
            .first()
            .and_then(serde_json::Value::as_u64)
            .ok_or_else(|| {
                LoadError::invalid(
                    "taxonomy.json",
                    format!("series '{id}' words[0] is not a number"),
                )
            })?;
        let hi = words
            .get(1)
            .and_then(serde_json::Value::as_u64)
            .ok_or_else(|| {
                LoadError::invalid(
                    "taxonomy.json",
                    format!("series '{id}' words[1] is not a number"),
                )
            })?;
        series.insert(id.clone(), [lo, hi]);
    }

    Ok(Taxonomy {
        beats,
        beat_labels,
        series,
        audience: id_set("audience")?,
        evidence: id_set("evidence")?,
        stance: id_set("stance")?,
        relevance: id_set("relevance")?,
        topics: id_set("topics")?,
    })
}

fn parse_sources(
    text: &str,
) -> Result<(BTreeSet<String>, BTreeMap<String, SourceMetadata>), LoadError> {
    let value: toml::Value = toml::from_str(text)
        .map_err(|error| LoadError::invalid("sources.toml", format!("not valid TOML: {error}")))?;
    let table = value
        .as_table()
        .ok_or_else(|| LoadError::invalid("sources.toml", "top level is not a table"))?;
    let mut ids = BTreeSet::new();
    let mut metadata = BTreeMap::new();
    for (id, value) in table {
        ids.insert(id.clone());
        let entry = value.as_table();
        metadata.insert(
            id.clone(),
            SourceMetadata {
                kind: entry.and_then(|entry| entry.get("kind")).map(toml_to_json),
                form: entry.and_then(|entry| entry.get("form")).map(toml_to_json),
            },
        );
    }
    Ok((ids, metadata))
}

/// Preserve a raw `sources.toml` metadata value in the JSON shape the vocabulary serializes.
/// Non-string values (`form = 3`, booleans, arrays, tables) stay distinguishable so the ledger
/// can format the same malformed-registry finding an explicit `sources.toml` emits.
fn toml_to_json(value: &toml::Value) -> serde_json::Value {
    match value {
        toml::Value::String(text) => serde_json::Value::String(text.clone()),
        toml::Value::Integer(number) => serde_json::Value::from(*number),
        toml::Value::Float(number) => serde_json::Number::from_f64(*number)
            .map(serde_json::Value::Number)
            .unwrap_or(serde_json::Value::Null),
        toml::Value::Boolean(flag) => serde_json::Value::Bool(*flag),
        toml::Value::Datetime(datetime) => serde_json::Value::String(datetime.to_string()),
        toml::Value::Array(items) => {
            serde_json::Value::Array(items.iter().map(toml_to_json).collect())
        }
        toml::Value::Table(table) => serde_json::Value::Object(
            table
                .iter()
                .map(|(key, value)| (key.clone(), toml_to_json(value)))
                .collect(),
        ),
    }
}

fn parse_roles(text: &str) -> BTreeSet<String> {
    let mut ids = BTreeSet::new();
    for line in text.split('\n') {
        if !line.starts_with('|') {
            continue;
        }
        let cells: Vec<&str> = line
            .trim()
            .trim_matches('|')
            .split('|')
            .map(str::trim)
            .collect();
        if cells.len() < 2 {
            continue;
        }
        if let Some(id) = backticked_role(cells[0]) {
            ids.insert(id.to_string());
        }
    }
    ids
}

/// `^\`([a-z0-9][a-z0-9-]+)\`$` — the checker's `load_roles` cell rule.
fn backticked_role(cell: &str) -> Option<&str> {
    let inner = cell.strip_prefix('`')?.strip_suffix('`')?;
    let bytes = inner.as_bytes();
    if bytes.len() < 2 {
        return None;
    }
    let first = bytes[0];
    let rest = &bytes[1..];
    let valid_first = first.is_ascii_lowercase() || first.is_ascii_digit();
    let valid_rest = rest
        .iter()
        .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || *byte == b'-');
    (valid_first && valid_rest).then_some(inner)
}

fn parse_rqs(text: &str) -> BTreeMap<String, String> {
    static HEADING: OnceLock<Regex> = OnceLock::new();
    static STATUS: OnceLock<Regex> = OnceLock::new();
    let heading = HEADING
        .get_or_init(|| Regex::new(r"^(?:#{1,6}\s+)?(RQ-\d+)\s+[—–-]").expect("rq heading regex"));
    let status = STATUS.get_or_init(|| Regex::new(r"^status:\s*(\w+)").expect("rq status regex"));

    let mut found: BTreeMap<String, String> = BTreeMap::new();
    let mut current: Option<String> = None;
    for line in text.split('\n') {
        if let Some(caps) = heading.captures(line) {
            let id = caps
                .get(1)
                .map(|m| m.as_str().to_string())
                .unwrap_or_default();
            found
                .entry(id.clone())
                .or_insert_with(|| "unknown".to_string());
            current = Some(id);
            continue;
        }
        if let Some(id) = current.as_ref()
            && let Some(caps) = status.captures(line.trim())
        {
            if let Some(value) = caps.get(1) {
                found.insert(id.clone(), value.as_str().to_string());
            }
            current = None;
        }
    }
    found
}

fn parse_i18n_basenames(text: &str) -> BTreeSet<String> {
    static BLOCK: OnceLock<Regex> = OnceLock::new();
    static NAME: OnceLock<Regex> = OnceLock::new();
    let block = BLOCK.get_or_init(|| {
        Regex::new(r"(?s)I18N_PAGES:\s*set\[str\]\s*=\s*\{(.*?)\n\}").expect("i18n block regex")
    });
    let name = NAME.get_or_init(|| Regex::new(r#""([^"]+)""#).expect("i18n name regex"));
    match block.captures(text) {
        Some(caps) => {
            let inner = caps.get(1).map(|m| m.as_str()).unwrap_or("");
            name.captures_iter(inner)
                .filter_map(|caps| caps.get(1).map(|m| m.as_str().to_string()))
                .collect()
        }
        None => BTreeSet::new(),
    }
}

/// sha256, lowercase hex. Public so the tests can assert the pinned fixtures' digests.
pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn taxonomy_json(beats: &str) -> String {
        format!(
            r#"{{"beats": {beats}, "series": {{}}, "audience": {{}}, "evidence": {{}}, "stance": {{}}, "relevance": {{}}, "topics": {{}}}}"#
        )
    }

    #[test]
    fn missing_or_empty_beat_labels_are_refused() {
        for (case, beats) in [
            ("missing labels", r#"{"order": ["claim"]}"#),
            ("empty labels", r#"{"order": ["claim"], "labels": {}}"#),
            ("non-object labels", r#"{"order": ["claim"], "labels": []}"#),
        ] {
            let error = parse_taxonomy(&taxonomy_json(beats)).expect_err(case);
            assert_eq!(error.field(), "taxonomy.json", "{case}: {error}");
            assert!(
                error.to_string().contains("beats.labels"),
                "{case}: the typed finding names beats.labels: {error}"
            );
        }
    }

    #[test]
    fn non_empty_beat_labels_load() {
        let taxonomy = parse_taxonomy(&taxonomy_json(
            r#"{"order": ["claim"], "labels": {"claim": "The claim"}}"#,
        ))
        .expect("a labels map loads");
        assert_eq!(
            taxonomy.beat_labels.get("claim").map(String::as_str),
            Some("The claim")
        );
    }
}
