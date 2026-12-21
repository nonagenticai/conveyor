//! Demo-package manifests (#2748): the pure half of `produce.package`.
//!
//! The action in `conveyor-actions` reads stored documents and writes package rows; this module
//! fixes the manifest model, the readiness drift checks, the secret/private-reference scan and
//! the deterministic archive entry order. Nothing here performs IO or reads a clock: the same
//! inputs always produce the same manifest body, index text and archive entry list.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Write as _};
use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// The schema identifier every package manifest carries.
pub const SCHEMA: &str = "conveyor.package/1";

/// The package archive ceiling, in bytes: 256 MiB, aligned with the media runner's artefact cap
/// so a real HD film can travel in one deterministic package. Bounding the summed input bytes and
/// the built archive to this figure bounds peak memory to about twice the ceiling.
pub const MAX_PACKAGE_BYTES: usize = 256 * 1024 * 1024;

/// Whether `len` exceeds the package archive ceiling.
pub fn archive_too_large(len: usize) -> bool {
    len > MAX_PACKAGE_BYTES
}

/// The declared selector totals a package carries beside its selector corpus.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectorTotals {
    pub total: u32,
    pub proven: u32,
    pub pending: u32,
}

/// One scene in a film, with the status summary derived from the film's scenes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Scene {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_seconds: Option<u32>,
}

/// One film and its derived status summary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Film {
    pub key: String,
    pub persona: String,
    pub role: String,
    pub title: String,
    pub duration_seconds: u32,
    pub scenes: Vec<Scene>,
    pub status_summary: BTreeMap<String, u32>,
}

/// One resolved file-map entry: the stored document's id, size and content hash.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileEntry {
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_id: Option<String>,
    pub content_type: String,
    pub size_bytes: i64,
    pub content_hash: String,
    pub shared: bool,
}

/// One open gap in the package.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Gap {
    pub key: String,
    pub summary: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub severity: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

/// One action the package owner still has to take.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnerAction {
    pub key: String,
    pub action: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub due: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

/// The readiness block of the package.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Readiness {
    pub status: String,
    pub reasons: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deployed_sha: Option<String>,
}

/// The end-to-end status block of the package.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct E2e {
    pub status: String,
    pub checks: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

/// The next-version block of the package.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NextVersion {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    pub items: Vec<String>,
}

/// One secret or private-reference finding, naming its entry and rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Finding {
    /// The file-map path, `selector_corpus_document` or `package`.
    pub entry: String,
    /// `secret` or `private_reference`.
    pub category: String,
    /// The stable rule slug (e.g. `password_literal`).
    pub rule: String,
    /// The 1-based line within the scanned entry.
    pub line: usize,
}

/// The scan summary recorded in the manifest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScanReport {
    pub findings: Vec<Finding>,
    pub scanned_entries: usize,
}

/// The package manifest body.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    pub schema: String,
    pub name: String,
    pub version: String,
    pub date: String,
    pub target_duration_seconds: u32,
    pub live_url: String,
    pub deployed_sha: String,
    pub selector_corpus_document: String,
    pub selector_totals: SelectorTotals,
    pub films: Vec<Film>,
    pub file_map: Vec<FileEntry>,
    pub shared_files: Vec<String>,
    pub gaps: Vec<Gap>,
    pub owner_actions: Vec<OwnerAction>,
    pub consumer_order: Vec<String>,
    pub readiness: Readiness,
    pub e2e: E2e,
    pub next_version: NextVersion,
    pub scan: ScanReport,
}

impl Manifest {
    /// Build the manifest with its schema identifier set.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        name: String,
        version: String,
        date: String,
        target_duration_seconds: u32,
        live_url: String,
        deployed_sha: String,
        selector_corpus_document: String,
        selector_totals: SelectorTotals,
        films: Vec<Film>,
        file_map: Vec<FileEntry>,
        shared_files: Vec<String>,
        gaps: Vec<Gap>,
        owner_actions: Vec<OwnerAction>,
        consumer_order: Vec<String>,
        readiness: Readiness,
        e2e: E2e,
        next_version: NextVersion,
        scan: ScanReport,
    ) -> Manifest {
        Manifest {
            schema: SCHEMA.to_owned(),
            name,
            version,
            date,
            target_duration_seconds,
            live_url,
            deployed_sha,
            selector_corpus_document,
            selector_totals,
            films,
            file_map,
            shared_files,
            gaps,
            owner_actions,
            consumer_order,
            readiness,
            e2e,
            next_version,
            scan,
        }
    }
}

/// The manifest body as compact JSON in the struct's field order.
pub fn body_json(manifest: &Manifest) -> String {
    serde_json::to_string(manifest).expect("the package manifest is plain data")
}

/// The lowercase hex sha256 of `bytes`.
pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Derive a film's status summary from its scenes' statuses.
pub fn derive_status_summary<'a>(
    statuses: impl IntoIterator<Item = &'a str>,
) -> BTreeMap<String, u32> {
    let mut summary = BTreeMap::new();
    for status in statuses {
        *summary.entry(status.to_owned()).or_insert(0) += 1;
    }
    summary
}

/// Why a file-map path is not a safe relative path inside the package root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PathError {
    Empty,
    TooLong,
    Absolute,
    Rooted,
    Backslash,
    Control,
    Escape,
    NonCanonical,
}

impl fmt::Display for PathError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("the path is empty"),
            Self::TooLong => f.write_str("the path is capped at 512 characters"),
            Self::Absolute => f.write_str("an absolute path escapes the package root"),
            Self::Rooted => f.write_str("a drive-rooted path escapes the package root"),
            Self::Backslash => f.write_str("a backslash is not a portable package path"),
            Self::Control => f.write_str("a control character is not allowed in a path"),
            Self::Escape => f.write_str("the path escapes the package root with `..`"),
            Self::NonCanonical => f.write_str("a path segment must be a file or directory name"),
        }
    }
}

impl PathError {
    /// The refusal slug the action reports for this error.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Absolute | Self::Rooted | Self::Escape => "path_escape",
            _ => "invalid_path",
        }
    }
}

/// Validate a file-map path as a canonical relative path inside the package root.
pub fn validate_path(path: &str) -> Result<(), PathError> {
    if path.is_empty() {
        return Err(PathError::Empty);
    }
    if path.chars().count() > 512 {
        return Err(PathError::TooLong);
    }
    if path.chars().any(char::is_control) {
        return Err(PathError::Control);
    }
    if path.starts_with('/') {
        return Err(PathError::Absolute);
    }
    if path.contains('\\') {
        return Err(PathError::Backslash);
    }
    let bytes = path.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        return Err(PathError::Rooted);
    }
    for segment in path.split('/') {
        if segment == ".." {
            return Err(PathError::Escape);
        }
        if segment.is_empty() || segment == "." {
            return Err(PathError::NonCanonical);
        }
    }
    Ok(())
}

/// Derive the selector totals from a selector corpus JSON document.
///
/// The corpus is either an array of selectors or an object with a `selectors` array; each
/// selector is a status string or an object carrying a string `status`. A malformed corpus is a
/// named refusal, never a silently short count.
pub fn parse_selector_corpus(json: &str) -> Result<SelectorTotals, String> {
    let value: serde_json::Value =
        serde_json::from_str(json).map_err(|error| format!("the corpus is not JSON: {error}"))?;
    let selectors = match &value {
        serde_json::Value::Array(items) => items.as_slice(),
        serde_json::Value::Object(map) => map
            .get("selectors")
            .and_then(serde_json::Value::as_array)
            .map(Vec::as_slice)
            .ok_or_else(|| "the corpus needs a `selectors` array".to_owned())?,
        _ => {
            return Err(
                "the corpus must be a JSON array or an object with a `selectors` array".to_owned(),
            );
        }
    };
    let mut total: usize = 0;
    let mut proven: usize = 0;
    let mut pending: usize = 0;
    for (index, selector) in selectors.iter().enumerate() {
        let status = match selector {
            serde_json::Value::String(status) => status.as_str(),
            serde_json::Value::Object(map) => map
                .get("status")
                .and_then(serde_json::Value::as_str)
                .ok_or_else(|| format!("selector {index} has no string `status`"))?,
            _ => {
                return Err(format!(
                    "selector {index} is neither a status string nor an object with a `status`"
                ));
            }
        };
        let status = status.trim();
        if status.is_empty() {
            return Err(format!("selector {index} has an empty `status`"));
        }
        total += 1;
        match status {
            "proven" => proven += 1,
            "pending" => pending += 1,
            _ => {}
        }
    }
    Ok(SelectorTotals {
        total: u32::try_from(total).map_err(|_| "selector corpus is too large".to_owned())?,
        proven: u32::try_from(proven).map_err(|_| "selector corpus is too large".to_owned())?,
        pending: u32::try_from(pending).map_err(|_| "selector corpus is too large".to_owned())?,
    })
}

/// One readiness reason whose cited selector count disagrees with the corpus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StaleCount {
    /// The zero-based index into the readiness reasons.
    pub index: usize,
    /// What the reason claimed.
    pub claimed: String,
    /// What the corpus counts give.
    pub actual: String,
}

static OF_TOTAL_SELECTORS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(\d+)\s+(?:of|/)\s+(\d+)\s+selectors?\b").expect("static pattern")
});
static PROVEN_PENDING_SELECTORS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(\d+)\s+proven\s*(?:,|and|;)?\s*(\d+)\s+pending").expect("static pattern")
});

/// Readiness reasons that cite a selector count disagreeing with the corpus.
pub fn readiness_stale_counts(reasons: &[String], totals: SelectorTotals) -> Vec<StaleCount> {
    let mut stale = Vec::new();
    for (index, reason) in reasons.iter().enumerate() {
        for captures in OF_TOTAL_SELECTORS.captures_iter(reason) {
            let claimed_proven: u32 = captures[1].parse().unwrap_or(u32::MAX);
            let claimed_total: u32 = captures[2].parse().unwrap_or(u32::MAX);
            if claimed_proven != totals.proven || claimed_total != totals.total {
                stale.push(StaleCount {
                    index,
                    claimed: format!("{claimed_proven} of {claimed_total} selectors"),
                    actual: format!("{} of {} selectors", totals.proven, totals.total),
                });
            }
        }
        for captures in PROVEN_PENDING_SELECTORS.captures_iter(reason) {
            let claimed_proven: u32 = captures[1].parse().unwrap_or(u32::MAX);
            let claimed_pending: u32 = captures[2].parse().unwrap_or(u32::MAX);
            if claimed_proven != totals.proven || claimed_pending != totals.pending {
                stale.push(StaleCount {
                    index,
                    claimed: format!("{claimed_proven} proven and {claimed_pending} pending"),
                    actual: format!("{} proven and {} pending", totals.proven, totals.pending),
                });
            }
        }
    }
    stale
}

static HEX_TOKEN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\b[0-9a-f]{7,40}\b").expect("static pattern"));

/// The first readiness reason citing a SHA-shaped token that is not the deployed SHA.
///
/// A token must carry both a hex letter and a digit so ordinary English words and dates are not
/// mistaken for a stale SHA.
pub fn readiness_stale_sha(reasons: &[String], deployed_sha: &str) -> Option<(usize, String)> {
    let deployed = deployed_sha.trim().to_ascii_lowercase();
    for (index, reason) in reasons.iter().enumerate() {
        for found in HEX_TOKEN.find_iter(reason) {
            let token = found.as_str().to_ascii_lowercase();
            let has_letter = token.chars().any(|c| c.is_ascii_alphabetic());
            let has_digit = token.chars().any(|c| c.is_ascii_digit());
            if !has_letter || !has_digit {
                continue;
            }
            if deployed == token || deployed.starts_with(&token) {
                continue;
            }
            return Some((index, token));
        }
    }
    None
}

/// One scan rule: a category, a stable slug and the pattern.
struct Rule {
    category: &'static str,
    name: &'static str,
    pattern: Regex,
}

static RULES: LazyLock<Vec<Rule>> = LazyLock::new(|| {
    let rules: [(&str, &str, &str); 14] = [
        (
            "secret",
            "password_literal",
            r#"(?i)\b(?:password|passwd|pwd|passphrase)\b\s*(?:[:=]|is)\s*["']?[^\s"',;]{3,}"#,
        ),
        (
            "secret",
            "token_literal",
            r#"(?i)\b(?:api[_-]?key|access[_-]?token|auth[_-]?token|refresh[_-]?token|secret[_-]?key|client[_-]?secret|session[_-]?token|token)\b\s*[:=]\s*["']?[A-Za-z0-9_./+\-]{6,}"#,
        ),
        (
            "secret",
            "bearer_token",
            r"(?i)\bbearer\s+[A-Za-z0-9._\-]{8,}",
        ),
        (
            "secret",
            "known_key_prefix",
            r"(?i)\b(?:ghp_[A-Za-z0-9]{20,}|sk-[A-Za-z0-9]{16,}|xox[baprs]-[A-Za-z0-9-]{10,}|AKIA[0-9A-Z]{16})\b",
        ),
        (
            "secret",
            "jwt",
            r"\beyJ[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{8,}\b",
        ),
        (
            "secret",
            "one_time_secret",
            r"(?i)(?:\botpauth://|\b(?:otp|totp|hotp)[_-]?(?:secret|seed|key)\b\s*[:=]|\bbackup[_-]?codes?\b\s*[:=]|\bone[_-]?time[_-]?(?:secret|code|password|token)\b\s*[:=])",
        ),
        (
            "secret",
            "private_key_block",
            r"-----BEGIN (?:RSA |EC |OPENSSH |DSA |PGP )?PRIVATE KEY-----",
        ),
        (
            "secret",
            "session_cookie",
            r"(?i)(?:\bset-cookie\s*:|\bcookie\s*:\s*\S|\bsession[_-]?(?:id|cookie|token)\b\s*[:=]|\b(?:jsessionid|phpsessid|connect\.sid|_session)\b\s*[:=])",
        ),
        (
            "secret",
            "keychain_service",
            r"(?i)(?:\bsecurity\s+find-(?:generic|internet)-password\b|\bfind-generic-password\b|\bkeychain\b[^\n]{0,60}\b(?:service|password|secret|item|account)\b)",
        ),
        (
            "private_reference",
            "private_hostname",
            r"(?i)\b(?:localhost|[a-z0-9][a-z0-9-]*(?:\.[a-z0-9-]+)*\.(?:internal|local|lan|home\.arpa|intranet|corp|svc\.cluster\.local))\b",
        ),
        (
            "private_reference",
            "private_ip",
            r"\b(?:10\.\d{1,3}\.\d{1,3}\.\d{1,3}|192\.168\.\d{1,3}\.\d{1,3}|172\.(?:1[6-9]|2\d|3[01])\.\d{1,3}\.\d{1,3}|100\.(?:6[4-9]|[7-9]\d|1[01]\d|12[0-7])\.\d{1,3}\.\d{1,3}|127\.0\.0\.1|169\.254\.\d{1,3}\.\d{1,3})\b",
        ),
        (
            "private_reference",
            "home_path",
            r"(?m)(?:/Users/[A-Za-z0-9._-]+|/home/[A-Za-z0-9._-]+|[A-Za-z]:\\Users\\[A-Za-z0-9._-]+|(?:^|\s)~/[A-Za-z0-9._-]+)",
        ),
        (
            "private_reference",
            "estate_secret_file",
            r"(?i)\b(?:id_rsa|id_ed25519|strato-vps|kubeconfig|\.env\b)",
        ),
        (
            "private_reference",
            "hardcoded_credential_uri",
            r"(?i)\b[a-z][a-z0-9+.-]*://[^/\s:@]+:[^/\s@]+@",
        ),
    ];
    rules
        .into_iter()
        .map(|(category, name, pattern)| Rule {
            category,
            name,
            pattern: Regex::new(pattern).expect("static scan pattern"),
        })
        .collect()
});

/// Whether a package entry's declared content type is text we scan for secrets/private references.
///
/// Binary containers (video, images, audio, PDF, ZIP) are skipped: running the regexes over
/// `String::from_utf8_lossy` bytes of an MP4 produces false positives. JSON and caption formats
/// stay in scope, as do plain text/markdown/CSV/XML/SVG/HTML.
pub fn is_text_content_type(content_type: &str) -> bool {
    let normalized = content_type.trim().to_ascii_lowercase();
    if normalized.starts_with("text/") {
        return true;
    }
    matches!(
        normalized.as_str(),
        "application/json" | "application/xml" | "application/x-subrip" | "image/svg+xml"
    )
}

/// Scan one package entry's bytes for credentials and private infrastructure references.
///
/// Only text content types with valid UTF-8 are scanned; binary footage (MP4) and other
/// containers return no findings rather than matching arbitrary byte sequences.
pub fn scan_bytes(entry: &str, content_type: &str, bytes: &[u8]) -> Vec<Finding> {
    if !is_text_content_type(content_type) {
        return Vec::new();
    }
    let Ok(text) = std::str::from_utf8(bytes) else {
        return Vec::new();
    };
    scan(entry, text)
}

/// Scan one entry's text for credentials and private infrastructure references.
///
/// Each finding names the entry, a category (`secret` or `private_reference`), a stable rule and
/// the 1-based line. The matched value is deliberately never copied into a finding.
pub fn scan(entry: &str, text: &str) -> Vec<Finding> {
    let mut findings = Vec::new();
    for rule in RULES.iter() {
        let mut lines = BTreeSet::new();
        for found in rule.pattern.find_iter(text) {
            let line = 1 + text[..found.start()]
                .bytes()
                .filter(|byte| *byte == b'\n')
                .count();
            if lines.insert(line) {
                findings.push(Finding {
                    entry: entry.to_owned(),
                    category: rule.category.to_owned(),
                    rule: rule.name.to_owned(),
                    line,
                });
            }
        }
    }
    findings.sort_by(|left, right| {
        (left.line, &left.category, &left.rule).cmp(&(right.line, &right.category, &right.rule))
    });
    findings
}

/// The archive spec: entry names paired with their bytes, in the manifest file-map order.
pub fn archive_spec<'a>(
    file_map: &'a [FileEntry],
    bytes: &'a [Vec<u8>],
) -> Vec<(&'a str, &'a [u8])> {
    file_map
        .iter()
        .zip(bytes.iter())
        .map(|(entry, data)| (entry.path.as_str(), data.as_slice()))
        .collect()
}

/// The package's human-readable index document (Markdown), deterministic for a manifest.
pub fn index_markdown(manifest: &Manifest) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "# {} {}", manifest.name, manifest.version);
    let _ = writeln!(out);
    let _ = writeln!(out, "- Date: {}", manifest.date);
    let _ = writeln!(out, "- Live URL: {}", manifest.live_url);
    let _ = writeln!(out, "- Deployed SHA: {}", manifest.deployed_sha);
    let _ = writeln!(
        out,
        "- Target duration: {}s",
        manifest.target_duration_seconds
    );
    let _ = writeln!(
        out,
        "- Selectors: {} proven, {} pending of {}",
        manifest.selector_totals.proven,
        manifest.selector_totals.pending,
        manifest.selector_totals.total
    );
    let _ = writeln!(out, "- Schema: {}", manifest.schema);

    let _ = writeln!(out, "\n## Films\n");
    for film in &manifest.films {
        let _ = writeln!(
            out,
            "### {} (`{}`) — {} / {} — {}s",
            film.title, film.key, film.persona, film.role, film.duration_seconds
        );
        let summary: Vec<String> = film
            .status_summary
            .iter()
            .map(|(status, count)| format!("{status}={count}"))
            .collect();
        let _ = writeln!(out, "- Status: {}", summary.join(", "));
        for scene in &film.scenes {
            match &scene.title {
                Some(title) => {
                    let _ = writeln!(out, "- [{}] `{}` {}", scene.status, scene.id, title);
                }
                None => {
                    let _ = writeln!(out, "- [{}] `{}`", scene.status, scene.id);
                }
            }
        }
        let _ = writeln!(out);
    }

    let _ = writeln!(out, "## Files\n");
    for entry in &manifest.file_map {
        let _ = writeln!(
            out,
            "- `{}` — {} bytes — `{}` — {}",
            entry.path,
            entry.size_bytes,
            entry.content_hash,
            entry.document_id.as_deref().unwrap_or("inline")
        );
    }

    let _ = writeln!(out, "\n## Gaps\n");
    if manifest.gaps.is_empty() {
        let _ = writeln!(out, "- none");
    } else {
        for gap in &manifest.gaps {
            let _ = writeln!(
                out,
                "- `{}` {} {}",
                gap.key,
                gap.summary,
                gap.severity.as_deref().unwrap_or("")
            );
        }
    }

    let _ = writeln!(out, "\n## Owner actions\n");
    if manifest.owner_actions.is_empty() {
        let _ = writeln!(out, "- none");
    } else {
        for action in &manifest.owner_actions {
            let _ = writeln!(out, "- `{}` {}", action.key, action.action);
        }
    }

    let _ = writeln!(out, "\n## Consumer order\n");
    for (index, item) in manifest.consumer_order.iter().enumerate() {
        let _ = writeln!(out, "{}. {}", index + 1, item);
    }

    let _ = writeln!(out, "\n## Readiness\n");
    let _ = writeln!(out, "- Status: {}", manifest.readiness.status);
    for reason in &manifest.readiness.reasons {
        let _ = writeln!(out, "- {reason}");
    }

    let _ = writeln!(out, "\n## End-to-end\n");
    let _ = writeln!(out, "- Status: {}", manifest.e2e.status);
    for check in &manifest.e2e.checks {
        let _ = writeln!(out, "- {check}");
    }
    if let Some(notes) = &manifest.e2e.notes {
        let _ = writeln!(out, "- Notes: {notes}");
    }

    let _ = writeln!(out, "\n## Next version\n");
    if let Some(title) = &manifest.next_version.title {
        let _ = writeln!(out, "### {title}\n");
    }
    for item in &manifest.next_version.items {
        let _ = writeln!(out, "- {item}");
    }

    let _ = writeln!(out, "\n## Scan\n");
    let _ = writeln!(
        out,
        "{} findings across {} scanned entries",
        manifest.scan.findings.len(),
        manifest.scan.scanned_entries
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_inside_the_package_root_are_accepted_and_escapes_refused() {
        assert!(validate_path("assets/hero.png").is_ok());
        assert_eq!(
            validate_path("../escape.md").unwrap_err(),
            PathError::Escape
        );
        assert_eq!(
            validate_path("/etc/passwd").unwrap_err(),
            PathError::Absolute
        );
        assert_eq!(
            validate_path("a//b.md").unwrap_err(),
            PathError::NonCanonical
        );
        assert_eq!(validate_path("a\\b.md").unwrap_err(), PathError::Backslash);
        assert_eq!(PathError::Escape.code(), "path_escape");
    }

    #[test]
    fn the_corpus_counts_and_stale_readiness_reasons_are_derived() {
        let corpus = r#"{"selectors":[{"id":"1","status":"proven"},{"id":"2","status":"proven"},{"id":"3","status":"proven"},{"id":"4","status":"pending"}]}"#;
        let totals = parse_selector_corpus(corpus).expect("corpus parses");
        assert_eq!(
            totals,
            SelectorTotals {
                total: 4,
                proven: 3,
                pending: 1
            }
        );
        let stale = readiness_stale_counts(&["2 of 4 selectors proven".to_owned()], totals);
        assert_eq!(stale.len(), 1);
        assert_eq!(stale[0].index, 0);
        assert!(readiness_stale_counts(&["3 of 4 selectors proven".to_owned()], totals).is_empty());
    }

    #[test]
    fn the_scan_finds_secrets_and_private_references_and_clears_clean_text() {
        let clean = "Role: operator. Demo URL https://demo.example.com/watch";
        assert!(scan("README.md", clean).is_empty());
        let password = scan("notes.md", "admin password: hunter2");
        assert_eq!(password[0].category, "secret");
        assert_eq!(password[0].rule, "password_literal");
        let host = scan("env.md", "database at postgres.internal:5432");
        assert_eq!(host[0].category, "private_reference");
        assert_eq!(host[0].rule, "private_hostname");
        let cookie = scan("cookie.md", "Cookie: sessionid=abc123def456");
        assert_eq!(cookie[0].category, "secret");
        assert_eq!(cookie[0].rule, "session_cookie");
    }
}
