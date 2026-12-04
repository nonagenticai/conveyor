//! Every handler's `json!` response field carries the spec's vocabulary, not an internal policy key.
//!
//! The measured gap (#1493): the earned auto-merge and auto-publication policy documents are
//! stored as an approval decision's `via` and echo the internal gate constant
//! (`development_projects.merge_gate`, `tool_authoring.publish`) as their `action`. The spec's
//! development vocabulary is `review` / `merge` / `deploy` (SPEC_V2 §10.4, §12 T6/D34); the
//! `dev.*` gate responses that restore it are response-vocab.1's subject. This file is the guard:
//!
//! - scan every `json!({ ... })` object under `crates/actions/src`;
//! - resolve a value that names a same-file (or uniquely named crate-wide) `*_GATE` constant;
//! - fail when the resolved value is an internal policy key (a `development_projects.`,
//!   `tool_authoring.` or `processes.` dotted name);
//! - every exception is an allowlist entry with its reason and its expected site count, so a new
//!   echo in the same file cannot hide behind a stale entry.
//!
//! The rule is deliberately narrow: action names (`cards.move`, `registered_by:
//! "tool_authoring.publish"`), evaluation gate names (`gate.precheck`) and other dotted data are
//! the spec's own vocabulary, not internal policy keys. A bare-dotted rule would flag them all.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use regex::Regex;

/// The internal policy-key prefixes the specification's response vocabulary replaces.
const INTERNAL_PREFIXES: [&str; 3] = ["development_projects.", "tool_authoring.", "processes."];

/// The measured exceptions, each with the reason it stays and the number of sites in its file.
/// The approvals screen renders `via.action` as the recorded gate (#285); changing the stored
/// policy document's vocabulary would rewrite the audit record. These are audit echoes, not the
/// `dev.*` gate response response-vocab.1 owns.
const ALLOWED: [(&str, &str, &str, usize, &str); 2] = [
    (
        "development.rs",
        "action",
        "MERGE_GATE",
        1,
        "the earned auto-merge decision's `via.action` is the recorded gate the approvals screen renders (#285); it is an audit record, not the dev.* gate response",
    ),
    (
        "tool_authoring.rs",
        "action",
        "PUBLISH_GATE",
        1,
        "the earned auto-publication decision's `via.action` is the recorded gate the approvals screen renders (#285); it is an audit record, not a spec-vocabulary response field",
    ),
];

#[derive(Debug, Clone, PartialEq, Eq)]
struct Hit {
    file: String,
    line: usize,
    field: String,
    constant: String,
    value: String,
}

enum Raw<'a> {
    Literal,
    Ident(&'a str),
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

/// `"field": VALUE` entries in a `json!` object. Only a string literal or an identifier path is
/// returned: a method call or a computed expression is not a constant echo.
fn entries(block: &str) -> Vec<(String, Raw<'_>)> {
    let re = Regex::new(r#""([A-Za-z_][A-Za-z0-9_.]*)"\s*:\s*([A-Za-z_][A-Za-z0-9_:]*|"[^"]*")"#)
        .expect("the entries pattern");
    re.captures_iter(block)
        .map(|capture| {
            let field = capture[1].to_owned();
            let raw = capture.get(2).expect("the value capture").as_str();
            if raw.starts_with('"') {
                (field, Raw::Literal)
            } else {
                (field, Raw::Ident(raw))
            }
        })
        .collect()
}

fn const_name(path: &str) -> &str {
    path.rsplit("::").next().unwrap_or(path)
}

fn resolve<'a>(
    name: &str,
    file_consts: &'a HashMap<String, String>,
    crate_consts: &'a HashMap<String, Option<String>>,
) -> Option<&'a str> {
    let name = const_name(name);
    if let Some(value) = file_consts.get(name) {
        return Some(value);
    }
    match crate_consts.get(name) {
        Some(Some(value)) => Some(value),
        _ => None,
    }
}

fn is_internal_policy_key(name: &str, value: &str) -> bool {
    const_name(name).ends_with("_GATE")
        && INTERNAL_PREFIXES
            .iter()
            .any(|prefix| value.starts_with(prefix))
}

fn scan_text(
    file: &str,
    text: &str,
    file_consts: &HashMap<String, String>,
    crate_consts: &HashMap<String, Option<String>>,
) -> Vec<Hit> {
    let mut hits = Vec::new();
    for (start, block) in json_objects(text) {
        let line = text[..start].bytes().filter(|byte| *byte == b'\n').count() + 1;
        for (field, raw) in entries(&block) {
            let Raw::Ident(name) = raw else {
                continue;
            };
            let Some(value) = resolve(name, file_consts, crate_consts) else {
                continue;
            };
            if is_internal_policy_key(name, value) {
                hits.push(Hit {
                    file: file.to_owned(),
                    line,
                    field,
                    constant: const_name(name).to_owned(),
                    value: value.to_owned(),
                });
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

    let mut by_file: HashMap<String, HashMap<String, String>> = HashMap::new();
    let mut crate_consts: HashMap<String, Option<String>> = HashMap::new();
    for (file, text) in &sources {
        let consts = constants(text);
        for (name, value) in &consts {
            match crate_consts.get(name) {
                None => {
                    crate_consts.insert(name.clone(), Some(value.clone()));
                }
                Some(Some(existing)) if existing == value => {}
                Some(_) => {
                    crate_consts.insert(name.clone(), None);
                }
            }
        }
        by_file.insert(file.clone(), consts);
    }

    sources
        .iter()
        .flat_map(|(file, text)| scan_text(file, text, &by_file[file], &crate_consts))
        .collect()
}

fn scan_fixture(text: &str) -> Vec<Hit> {
    let consts = constants(text);
    let crate_consts = consts
        .iter()
        .map(|(name, value)| (name.clone(), Some(value.clone())))
        .collect();
    scan_text("fixture.rs", text, &consts, &crate_consts)
}

fn unallowlisted<'a>(hits: &'a [Hit], allowed: &[(&str, &str, &str, usize)]) -> Vec<&'a Hit> {
    hits.iter()
        .filter(|hit| {
            !allowed.iter().any(|(file, field, constant, _)| {
                *file == hit.file && *field == hit.field && *constant == hit.constant
            })
        })
        .collect()
}

// @verify=response-vocab.2
#[test]
fn every_handler_field_carries_the_spec_vocabulary() {
    let hits = scan_crate();
    let mut problems = Vec::new();
    for hit in unallowlisted(
        &hits,
        &ALLOWED.map(|(file, field, constant, count, _)| (file, field, constant, count)),
    ) {
        problems.push(format!(
            "{}:{} field `{}` carries `{}` ({}) — map it to the spec's vocabulary or add an \
             allowlist entry with a reason",
            hit.file, hit.line, hit.field, hit.constant, hit.value
        ));
    }
    for (file, field, constant, expected, reason) in ALLOWED {
        let observed = hits
            .iter()
            .filter(|hit| hit.file == file && hit.field == field && hit.constant == constant)
            .count();
        if observed != expected {
            problems.push(format!(
                "allowlist entry {file} `{field}` {constant}: expected {expected} site(s), found \
                 {observed}"
            ));
        }
        if reason.trim().is_empty() {
            problems.push(format!(
                "allowlist entry {file} `{field}` {constant}: no reason"
            ));
        }
    }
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
            let doc = json!({ "action": FAKE_GATE, "approver_kind": "rule" });
        }
    "#;
    let hits = scan_fixture(fixture);
    assert_eq!(hits.len(), 1, "the planted echo is not caught: {hits:?}");
    assert_eq!(hits[0].field, "action");
    assert_eq!(hits[0].constant, "FAKE_GATE");
    assert_eq!(
        unallowlisted(&hits, &[]).len(),
        1,
        "an unallowlisted echo must fail the check"
    );
    assert!(
        unallowlisted(&hits, &[("fixture.rs", "action", "FAKE_GATE", 1)]).is_empty(),
        "the allowlist must excuse exactly the planted echo"
    );
}

// @verify=response-vocab.3
#[test]
fn the_measured_policy_echoes_are_allowlisted_with_a_reason() {
    let hits = scan_crate();
    for (file, field, constant, expected, reason) in ALLOWED {
        assert!(!reason.trim().is_empty(), "{file} {constant}: no reason");
        let observed = hits
            .iter()
            .filter(|hit| hit.file == file && hit.field == field && hit.constant == constant)
            .count();
        assert_eq!(
            observed, expected,
            "{file} `{field}` {constant}: the allowlist entry no longer matches a live hit"
        );
    }
    let measured: Vec<(&str, &str, &str)> = hits
        .iter()
        .map(|hit| (hit.file.as_str(), hit.field.as_str(), hit.constant.as_str()))
        .collect();
    assert_eq!(
        measured,
        vec![
            ("development.rs", "action", "MERGE_GATE"),
            ("tool_authoring.rs", "action", "PUBLISH_GATE"),
        ],
        "the measured class changed; re-measure and update the allowlist with a reason"
    );
}
