//! Every handler's `json!` response field carries the spec's vocabulary, not an internal policy key.
//!
//! The measured gap (#1493): the earned auto-merge and auto-publication policy documents are
//! stored as an approval decision's `via` and carry the internal gate name
//! (`development_projects.merge_gate`, `tool_authoring.publish`) as their `action`. The spec's
//! development vocabulary is `review` / `merge` / `deploy` (SPEC_V2 §10.4, §12 T6/D34); the
//! `dev.*` gate responses that restore it are response-vocab.1's subject. This file is the guard:
//!
//! - scan every `json!({ ... })` object under `crates/actions/src`;
//! - for each field, scan its whole value expression, so a bare string literal, `&CONST`,
//!   `String::from(CONST)` and a nested expression are all seen;
//! - resolve a `*_GATE` identifier through the same file's constants, or through the crate-wide
//!   names whose every declared value is an internal key (`PUBLISH_GATE` is ambiguous between
//!   `tool_authoring.` and `processes.`, and both are policy keys, so the name still resolves);
//! - fail when a field's value contains an internal policy key (a `development_projects.`,
//!   `tool_authoring.` or `processes.` dotted name);
//! - every exception is an allowlist entry with its reason and its expected site count, so a new
//!   echo in the same file cannot hide behind a stale entry.
//!
//! The rule is deliberately narrow: a dotted value outside the internal prefixes (an action
//! name, `gate.precheck`, a filename) is the spec's own vocabulary, not an internal policy key.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use regex::Regex;

/// The internal policy-key prefixes the specification's response vocabulary replaces.
const INTERNAL_PREFIXES: [&str; 3] = ["development_projects.", "tool_authoring.", "processes."];

/// A file's `&str` constants, by name.
type FileConsts = HashMap<String, String>;
/// The crate-wide `*_GATE` policy names: the unique value, or `None` when the name is ambiguous.
type PolicyNames = HashMap<String, Option<String>>;

/// The measured exceptions: (file, field, key, expected sites, reason). `key` is the constant
/// name, or `literal:<value>` for a bare string. The two policy documents are the audit record of
/// the gate a rule resolved; the approvals screen reads `via.channel` (#285), not `via.action` as
/// the spec vocabulary. `registered_by` records the action's own name.
const ALLOWED: [(&str, &str, &str, usize, &str); 3] = [
    (
        "development.rs",
        "action",
        "MERGE_GATE",
        1,
        "the earned auto-merge decision stores the gate the rule resolved in `via.action`; `via` is the audit record and the approvals screen reads `via.channel` (#285), not this field as the spec vocabulary",
    ),
    (
        "tool_authoring.rs",
        "action",
        "PUBLISH_GATE",
        1,
        "the earned auto-publication decision stores the gate the rule resolved in `via.action`; `via` is the audit record and the approvals screen reads `via.channel` (#285), not this field as the spec vocabulary",
    ),
    (
        "tool_authoring.rs",
        "registered_by",
        "literal:tool_authoring.publish",
        1,
        "the tool draft's `meta.registered_by` records the action's own registered name, not a gate policy key",
    ),
];

/// The response fields built directly from the approval row's gate: (file, expected sites,
/// reason). `DevelopmentGateOut.gate` and `ApprovalOut.gate` carry the recorded gate, which by
/// the approval contract is the action's name; the `dev.*` mapping is #1553 and the approvals
/// screen renders the action (#285).
const GATE_RESPONSE_ALLOWED: [(&str, usize, &str); 2] = [
    (
        "development.rs",
        1,
        "DevelopmentGateOut.gate is the recorded approval gate; the development_projects.* responses keep the row's gate and the dev.* response is mapped to review/merge/deploy by #1553",
    ),
    (
        "control/approvals.rs",
        1,
        "ApprovalOut.gate is the gate name, which by the approval contract is the action's name; the approvals screen renders it as the action (#285)",
    ),
];

#[derive(Debug, Clone, PartialEq, Eq)]
struct Hit {
    file: String,
    line: usize,
    field: String,
    key: String,
    value: String,
}

fn internal(value: &str) -> bool {
    INTERNAL_PREFIXES
        .iter()
        .any(|prefix| value.starts_with(prefix))
}

fn source_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src")
}

fn rust_files(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(path) = stack.pop() {
        let Ok(entries) = fs::read_dir(&path) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().and_then(|extension| extension.to_str()) == Some("rs") {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}

fn constants(text: &str) -> HashMap<String, String> {
    let re = Regex::new(r#"(?:pub\s+)?const\s+([A-Z][A-Z0-9_]*)\s*:\s*&str\s*=\s*"([^"]*)""#)
        .expect("the constants pattern");
    re.captures_iter(text)
        .map(|capture| (capture[1].to_owned(), capture[2].to_owned()))
        .collect()
}

/// The `json!({ ... })` objects in a source file, as (byte offset of `{`, object text). Braces
/// inside strings and line comments are skipped, so a format string cannot end a block early.
fn json_objects(text: &str) -> Vec<(usize, String)> {
    let re = Regex::new(r"json!\s*\(\s*\{").expect("the json! pattern");
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    for start_match in re.find_iter(text) {
        let Some(offset) = text[start_match.start()..].find('{') else {
            continue;
        };
        let start = start_match.start() + offset;
        let mut depth = 0i32;
        let mut index = start;
        let mut in_string = false;
        let mut escaped = false;
        let mut end = None;
        while index < bytes.len() {
            let byte = bytes[index];
            if in_string {
                if escaped {
                    escaped = false;
                } else if byte == b'\\' {
                    escaped = true;
                } else if byte == b'"' {
                    in_string = false;
                }
            } else if byte == b'"' {
                in_string = true;
            } else if byte == b'/' && index + 1 < bytes.len() && bytes[index + 1] == b'/' {
                while index < bytes.len() && bytes[index] != b'\n' {
                    index += 1;
                }
                continue;
            } else if byte == b'{' {
                depth += 1;
            } else if byte == b'}' {
                depth -= 1;
                if depth == 0 {
                    end = Some(index);
                    break;
                }
            }
            index += 1;
        }
        if let Some(end) = end {
            out.push((start, text[start..=end].to_owned()));
        }
    }
    out
}

/// A string literal starting at `start`, as (content, index after the closing quote).
fn string_at(text: &str, start: usize) -> Option<(&str, usize)> {
    let bytes = text.as_bytes();
    if bytes.get(start) != Some(&b'"') {
        return None;
    }
    let mut index = start + 1;
    let mut escaped = false;
    while index < bytes.len() {
        if escaped {
            escaped = false;
        } else if bytes[index] == b'\\' {
            escaped = true;
        } else if bytes[index] == b'"' {
            return Some((&text[start + 1..index], index + 1));
        }
        index += 1;
    }
    None
}

/// The end of a field's value expression: the next top-level comma or the object's closing brace.
fn value_end(block: &str, start: usize) -> usize {
    let bytes = block.as_bytes();
    let mut index = start;
    let mut depth = 0i32;
    let mut in_string = false;
    let mut escaped = false;
    while index < bytes.len() {
        let byte = bytes[index];
        if in_string {
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                in_string = false;
            }
        } else if byte == b'"' {
            in_string = true;
        } else if matches!(byte, b'{' | b'[' | b'(') {
            depth += 1;
        } else if matches!(byte, b'}' | b']' | b')') {
            if depth == 0 {
                return index;
            }
            depth -= 1;
        } else if byte == b',' && depth == 0 {
            return index;
        }
        index += 1;
    }
    bytes.len()
}

/// Blank every line comment outside a string, preserving byte offsets. A `//` inside a string is
/// content, not a comment.
fn mask_comments(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut masked = bytes.to_vec();
    let mut index = 0;
    let mut in_string = false;
    let mut escaped = false;
    while index < bytes.len() {
        let byte = bytes[index];
        if in_string {
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                in_string = false;
            }
        } else if byte == b'"' {
            in_string = true;
        } else if byte == b'/' && index + 1 < bytes.len() && bytes[index + 1] == b'/' {
            while index < bytes.len() && bytes[index] != b'\n' {
                masked[index] = b' ';
                index += 1;
            }
            continue;
        }
        index += 1;
    }
    String::from_utf8(masked).expect("the comment mask keeps valid UTF-8")
}

/// The top-level fields of a `json!` object: (key, value expression, key offset in the block).
fn entries(block: &str) -> Vec<(String, String, usize)> {
    let block = mask_comments(block);
    let bytes = block.as_bytes();
    let Some(open) = block.find('{') else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut index = open + 1;
    let mut depth = 0i32;
    while index < bytes.len() {
        match bytes[index] {
            b'{' | b'[' | b'(' => {
                depth += 1;
                index += 1;
            }
            b'}' | b']' | b')' => {
                if depth == 0 {
                    break;
                }
                depth -= 1;
                index += 1;
            }
            b'"' => {
                let Some((content, after)) = string_at(&block, index) else {
                    index += 1;
                    continue;
                };
                if depth == 0 {
                    let mut colon = after;
                    while colon < bytes.len() && bytes[colon].is_ascii_whitespace() {
                        colon += 1;
                    }
                    if bytes.get(colon) == Some(&b':') {
                        let start = colon + 1;
                        let end = value_end(&block, start);
                        out.push((
                            content.to_owned(),
                            block[start..end].trim().to_owned(),
                            index,
                        ));
                        index = end;
                        continue;
                    }
                }
                index = after;
            }
            _ => index += 1,
        }
    }
    out
}

/// The string literals in a value expression, unescaped by the source's own `\` rule.
fn literals(expression: &str) -> Vec<&str> {
    let re = Regex::new(r#""((?:[^"\\]|\\.)*)""#).expect("the literal pattern");
    re.captures_iter(expression)
        .map(|capture| capture.get(1).expect("the literal capture").as_str())
        .collect()
}

/// The identifier paths in a value expression, with string literals blanked so a value string
/// cannot be read as a name. The byte offsets still address the original expression.
fn identifiers(expression: &str) -> Vec<&str> {
    let bytes = expression.as_bytes();
    let mut masked = bytes.to_vec();
    let mut index = 0;
    let mut in_string = false;
    let mut escaped = false;
    while index < bytes.len() {
        let byte = bytes[index];
        if in_string {
            if escaped {
                masked[index] = b' ';
                escaped = false;
            } else if byte == b'\\' {
                masked[index] = b' ';
                escaped = true;
            } else if byte == b'"' {
                in_string = false;
            } else {
                masked[index] = b' ';
            }
        } else if byte == b'"' {
            in_string = true;
        }
        index += 1;
    }
    let masked = String::from_utf8(masked).expect("the mask keeps valid UTF-8");
    let re = Regex::new(r"[A-Za-z_][A-Za-z0-9_]*(?:::[A-Za-z_][A-Za-z0-9_]*)*")
        .expect("the identifier pattern");
    re.find_iter(&masked)
        .map(|found| &expression[found.start()..found.end()])
        .collect()
}

fn const_name(path: &str) -> &str {
    path.rsplit("::").next().unwrap_or(path)
}

/// Per file, its `&str` constants; and crate-wide, the `*_GATE` names with at least one internal
/// value. `None` marks a name whose declarations differ (`PUBLISH_GATE` names two gate prefixes),
/// so a cross-file reference is treated as a policy name and stays fail-closed.
fn const_index(sources: &[(String, String)]) -> (HashMap<String, FileConsts>, PolicyNames) {
    let mut by_file = HashMap::new();
    let mut values: HashMap<String, Vec<String>> = HashMap::new();
    for (file, text) in sources {
        let consts = constants(text);
        for (name, value) in &consts {
            values.entry(name.clone()).or_default().push(value.clone());
        }
        by_file.insert(file.clone(), consts);
    }
    let mut policy = HashMap::new();
    for (name, declared) in values {
        if !name.ends_with("_GATE") || !declared.iter().any(|value| internal(value)) {
            continue;
        }
        let first = declared.first().cloned();
        let unique = declared
            .iter()
            .all(|value| Some(value) == first.as_ref())
            .then_some(first)
            .flatten();
        policy.insert(name, unique);
    }
    (by_file, policy)
}

fn hit_in_field(
    file: &str,
    field: &str,
    expression: &str,
    line: usize,
    file_consts: &FileConsts,
    policy: &PolicyNames,
) -> Option<Hit> {
    for literal in literals(expression) {
        if internal(literal) {
            return Some(Hit {
                file: file.to_owned(),
                line,
                field: field.to_owned(),
                key: format!("literal:{literal}"),
                value: literal.to_owned(),
            });
        }
    }
    for identifier in identifiers(expression) {
        let name = const_name(identifier);
        if let Some(value) = file_consts.get(name) {
            if name.ends_with("_GATE") && internal(value) {
                return Some(Hit {
                    file: file.to_owned(),
                    line,
                    field: field.to_owned(),
                    key: name.to_owned(),
                    value: value.clone(),
                });
            }
            continue;
        }
        if let Some(value) = policy.get(name) {
            return Some(Hit {
                file: file.to_owned(),
                line,
                field: field.to_owned(),
                key: name.to_owned(),
                value: value
                    .clone()
                    .unwrap_or_else(|| "<ambiguous internal gate>".to_owned()),
            });
        }
    }
    None
}

fn scan_text(file: &str, text: &str, file_consts: &FileConsts, policy: &PolicyNames) -> Vec<Hit> {
    let mut hits = Vec::new();
    for (start, block) in json_objects(text) {
        for (field, expression, offset) in entries(&block) {
            let line = text[..start + offset]
                .bytes()
                .filter(|byte| *byte == b'\n')
                .count()
                + 1;
            if let Some(hit) = hit_in_field(file, &field, &expression, line, file_consts, policy) {
                hits.push(hit);
            }
        }
    }
    hits
}

fn scan_crate() -> Vec<Hit> {
    let root = source_root();
    let sources: Vec<(String, String)> = rust_files(&root)
        .into_iter()
        .map(|path| {
            let file = path
                .strip_prefix(&root)
                .expect("a path under the crate's src")
                .to_string_lossy()
                .replace('\\', "/");
            let text = fs::read_to_string(&path).unwrap_or_default();
            (file, text)
        })
        .collect();
    let (by_file, policy) = const_index(&sources);
    sources
        .iter()
        .flat_map(|(file, text)| scan_text(file, text, &by_file[file], &policy))
        .collect()
}

fn scan_fixture(text: &str) -> Vec<Hit> {
    let sources = vec![("fixture.rs".to_owned(), text.to_owned())];
    let (by_file, policy) = const_index(&sources);
    scan_text("fixture.rs", text, &by_file["fixture.rs"], &policy)
}

/// The response fields built from the approval row's gate: (line, expression). A new one is a
/// response carrying the internal key and must be classified.
fn approval_gate_sites(text: &str) -> Vec<(usize, String)> {
    let re = Regex::new(r"gate:\s*((?:record\.approval|approval)\.gate\.clone\(\))")
        .expect("the approval-gate field pattern");
    re.captures_iter(text)
        .map(|capture| {
            let start = capture.get(0).expect("the field match").start();
            let line = text[..start].bytes().filter(|byte| *byte == b'\n').count() + 1;
            (line, capture[1].to_owned())
        })
        .collect()
}

/// The allowlist as a verdict: an unlisted hit, a site-count mismatch, or an empty reason.
fn allowlist_problems(hits: &[Hit], allowed: &[(&str, &str, &str, usize, &str)]) -> Vec<String> {
    let mut problems = Vec::new();
    for hit in hits {
        let listed = allowed.iter().any(|(file, field, key, _, _)| {
            *file == hit.file && *field == hit.field && *key == hit.key
        });
        if !listed {
            problems.push(format!(
                "{}:{} field `{}` carries `{}` ({}) — map it to the spec's vocabulary or add an \
                 allowlist entry with a reason",
                hit.file, hit.line, hit.field, hit.key, hit.value
            ));
        }
    }
    for (file, field, key, expected, reason) in allowed {
        let observed = hits
            .iter()
            .filter(|hit| hit.file == *file && hit.field == *field && hit.key == *key)
            .count();
        if observed != *expected {
            problems.push(format!(
                "allowlist entry {file} `{field}` {key}: expected {expected} site(s), found \
                 {observed}"
            ));
        }
        if reason.trim().is_empty() {
            problems.push(format!("allowlist entry {file} `{field}` {key}: no reason"));
        }
    }
    problems
}

// @verify=response-vocab.2
#[test]
fn every_handler_field_carries_the_spec_vocabulary() {
    let problems = allowlist_problems(&scan_crate(), &ALLOWED);
    assert!(
        problems.is_empty(),
        "no handler response may echo an internal policy key:\n{}",
        problems.join("\n")
    );
}

// @verify=response-vocab.2
#[test]
fn a_planted_gate_echo_is_caught_and_the_allowlist_excuses_it() {
    let fixture = r#"
        const FAKE_GATE: &str = "development_projects.review";
        fn response() {
            let doc = json!({
                "action": &FAKE_GATE,
                "literal": "processes.some_gate",
                "nested": String::from(FAKE_GATE),
                "approver_kind": "rule",
            });
        }
    "#;
    let hits = scan_fixture(fixture);
    let fields: Vec<(&str, &str)> = hits
        .iter()
        .map(|hit| (hit.field.as_str(), hit.key.as_str()))
        .collect();
    assert_eq!(
        fields,
        vec![
            ("action", "FAKE_GATE"),
            ("literal", "literal:processes.some_gate"),
            ("nested", "FAKE_GATE"),
        ],
        "the literal, the &CONST and the call-wrapped constant are all caught: {hits:?}"
    );
    assert_eq!(hits[0].line, 5, "the hit names the field's own line");
    assert!(
        !allowlist_problems(&hits, &[]).is_empty(),
        "an unallowlisted echo must fail the check"
    );
    let allowed = [
        ("fixture.rs", "action", "FAKE_GATE", 1, "audit record"),
        (
            "fixture.rs",
            "literal",
            "literal:processes.some_gate",
            1,
            "audit record",
        ),
        ("fixture.rs", "nested", "FAKE_GATE", 1, "audit record"),
    ];
    assert!(
        allowlist_problems(&hits, &allowed).is_empty(),
        "the allowlist must excuse exactly the planted echoes"
    );
}

// @verify=response-vocab.2
#[test]
fn a_stale_allowlist_count_is_a_failure() {
    let fixture = r#"
        const FAKE_GATE: &str = "development_projects.review";
        fn response() { let doc = json!({ "action": FAKE_GATE }); }
    "#;
    let hits = scan_fixture(fixture);
    let problems = allowlist_problems(&hits, &[("fixture.rs", "action", "FAKE_GATE", 2, "reason")]);
    assert!(
        problems
            .iter()
            .any(|problem| problem.contains("expected 2 site(s), found 1")),
        "a site-count mismatch must fail: {problems:?}"
    );
}

// @verify=response-vocab.2
#[test]
fn an_ambiguous_policy_name_still_resolves() {
    let sources = vec![
        (
            "tool.rs".to_owned(),
            r#"const PUBLISH_GATE: &str = "tool_authoring.publish";"#.to_owned(),
        ),
        (
            "processes.rs".to_owned(),
            r#"const PUBLISH_GATE: &str = "processes.publish";"#.to_owned(),
        ),
    ];
    let (_by_file, policy) = const_index(&sources);
    assert_eq!(
        policy.get("PUBLISH_GATE"),
        Some(&None),
        "two internal values make the name ambiguous, not irrelevant"
    );
    let empty = HashMap::new();
    let hit = hit_in_field(
        "elsewhere.rs",
        "action",
        "crate::tool::PUBLISH_GATE",
        1,
        &empty,
        &policy,
    )
    .expect("the cross-file ambiguous name resolves");
    assert_eq!(hit.key, "PUBLISH_GATE");
    assert_eq!(hit.value, "<ambiguous internal gate>");
}

// @verify=response-vocab.2
#[test]
fn a_same_file_non_policy_constant_shadows_the_crate_name() {
    let file_consts = HashMap::from([("MERGE_GATE".to_owned(), "custom.review".to_owned())]);
    let policy = HashMap::from([(
        "MERGE_GATE".to_owned(),
        Some("development_projects.merge_gate".to_owned()),
    )]);
    assert!(
        hit_in_field("x.rs", "action", "MERGE_GATE", 1, &file_consts, &policy).is_none(),
        "a local definition wins over the crate-wide policy name"
    );
}

// @verify=response-vocab.3
#[test]
fn the_measured_policy_echoes_are_allowlisted_with_a_reason() {
    let hits = scan_crate();
    for (file, field, key, expected, reason) in ALLOWED {
        assert!(!reason.trim().is_empty(), "{file} {key}: no reason");
        let observed = hits
            .iter()
            .filter(|hit| hit.file == file && hit.field == field && hit.key == key)
            .count();
        assert_eq!(
            observed, expected,
            "{file} `{field}` {key}: the allowlist entry no longer matches a live hit"
        );
    }
    let measured: Vec<(&str, &str, &str)> = hits
        .iter()
        .map(|hit| (hit.file.as_str(), hit.field.as_str(), hit.key.as_str()))
        .collect();
    assert_eq!(
        measured,
        vec![
            ("development.rs", "action", "MERGE_GATE"),
            ("tool_authoring.rs", "action", "PUBLISH_GATE"),
            (
                "tool_authoring.rs",
                "registered_by",
                "literal:tool_authoring.publish"
            ),
        ],
        "the measured class changed; re-measure and update the allowlist with a reason"
    );
}

// @verify=response-vocab.3
#[test]
fn the_response_gate_fields_are_classified() {
    let root = source_root();
    let mut problems = Vec::new();
    let mut seen: HashMap<String, usize> = HashMap::new();
    for path in rust_files(&root) {
        let file = path
            .strip_prefix(&root)
            .expect("a path under the crate's src")
            .to_string_lossy()
            .replace('\\', "/");
        let text = fs::read_to_string(&path).unwrap_or_default();
        let sites = approval_gate_sites(&text);
        if !sites.is_empty() {
            seen.insert(file.clone(), sites.len());
        }
        match GATE_RESPONSE_ALLOWED
            .iter()
            .find(|(allowed, _, _)| *allowed == file)
        {
            Some((_, expected, reason)) => {
                if sites.len() != *expected {
                    problems.push(format!(
                        "{file}: expected {expected} approval-gate response field(s), found {}",
                        sites.len()
                    ));
                }
                if reason.trim().is_empty() {
                    problems.push(format!(
                        "{file}: the approval-gate allowlist entry has no reason"
                    ));
                }
            }
            None => {
                for (line, expression) in sites {
                    problems.push(format!(
                        "{file}:{line} response field `gate: {expression}` is built from the \
                         approval row and is not classified"
                    ));
                }
            }
        }
    }
    for (file, expected, _) in GATE_RESPONSE_ALLOWED {
        if seen.get(file).copied().unwrap_or(0) != expected {
            problems.push(format!(
                "{file}: the approval-gate allowlist entry no longer matches a live site"
            ));
        }
    }
    assert!(
        problems.is_empty(),
        "the response gate fields must be classified:\n{}",
        problems.join("\n")
    );
}
