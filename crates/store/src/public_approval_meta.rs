//! Approval metadata is published by reviewed field (#4720).
//!
//! `public_approval_meta.txt` lists every approval field the public projection may carry and the
//! form its value must have. A field that is not listed, and a value in another form, is withheld:
//! a new or unreadable field is never public before somebody has reviewed it. The stored approval
//! is not changed, because the server decides on it.
//!
//! `scripts/ci/check-public-approval-meta.py` reads a stored pack back with the same list and the
//! same forms; `tests/public_approval_meta_cases.json` holds both to one answer.

use std::collections::HashMap;
use std::sync::LazyLock;

use serde_json::{Map, Value, json};

/// `<group> <field> <form> [words]`, one line per reviewed field.
const LIST: &str = include_str!("public_approval_meta.txt");

/// Published in place of a listed value with another form. Some checks pass when a target or an id is
/// absent, so the field stays present; the word is no row id, target or channel and matches nothing.
const WITHHELD: &str = "withheld";

/// Published in place of a placeholder text in a demo credit, so the check that refuses placeholder
/// evidence still finds one.
const PLACEHOLDER: &str = "placeholder";

/// What `scripts/verify-project.py` calls placeholder evidence.
const PLACEHOLDER_TEXTS: [&str; 9] = [
    "not measured",
    "no instrument",
    "unknown",
    "tbd",
    "to be determined",
    "n/a",
    "na",
    "placeholder",
    "none",
];

/// The top folders a repository path starts with.
const FOLDERS: [&str; 8] = [
    "docs",
    "scripts",
    "crates",
    "apps",
    "acceptance",
    "migrations",
    "proof",
    "seed",
];

/// This repository's address, before the kind of record.
const REPOSITORY: &str = "https://github.com/nonagenticai/conveyor/";

static REVIEWED: LazyLock<HashMap<(&str, &str), Vec<&str>>> = LazyLock::new(|| {
    let mut reviewed: HashMap<_, Vec<_>> = HashMap::new();
    for line in LIST.lines().filter(|line| !line.starts_with('#')) {
        let mut words = line.split_whitespace();
        if let (Some(group), Some(field)) = (words.next(), words.next()) {
            reviewed.entry((group, field)).or_default().extend(words);
        }
    }
    reviewed
});

/// Keep the reviewed fields of each row's `meta`. A check fails on metadata that is no object, so
/// that is published with a target no check accepts.
pub(crate) fn publish_reviewed_meta(rows: &mut Value) {
    each_row(rows, |row| {
        if let Some(meta) = row.get_mut("meta") {
            *meta = match &*meta {
                Value::Null | Value::Object(_) => reviewed_fields("meta", meta),
                _ => json!({ "target": WITHHELD }),
            };
        }
    });
}

/// Keep the reviewed fields of each decision's `via`.
pub(crate) fn publish_reviewed_via(rows: &mut Value) {
    each_row(rows, |row| {
        if let Some(via) = row.get_mut("via") {
            *via = reviewed_fields("via", via);
        }
    });
}

/// Keep the references of each demo credit, and mark a placeholder text. A credit without any
/// reference has no evidence.
pub(crate) fn publish_reviewed_evidence(rows: &mut Value) {
    each_row(rows, |row| {
        if let Some(evidence) = row.get_mut("evidence") {
            *evidence = match &*evidence {
                Value::Array(items) => {
                    let items: Vec<Value> = items.iter().map(credit).collect();
                    if items.iter().all(|item| item == WITHHELD) {
                        json!([])
                    } else {
                        Value::Array(items)
                    }
                }
                item => match credit(item) {
                    public if public == WITHHELD => json!([]),
                    public => public,
                },
            };
        }
    });
}

/// The public form of one item of a demo credit. A check refuses an item without any text, so such
/// an item never gains one here: it is published as null, which every check of a credit refuses.
fn credit(item: &Value) -> Value {
    let has_text = |item: &Value| {
        let text = |value: &Value| value.as_str().is_some_and(|text| !text.trim().is_empty());
        text(item) || item.as_object().is_some_and(|item| item.values().any(text))
    };
    let public = references(item, true).unwrap_or_else(|| json!(WITHHELD));
    if has_text(&public) && !has_text(item) {
        Value::Null
    } else {
        public
    }
}

/// Keep the references of each definition-of-done row, with the scenario it verifies. The caller
/// has verified the rows, so `verified` stays as it is. Every evidence item keeps its place, so a
/// check that refuses one still finds something to refuse.
pub(crate) fn publish_reviewed_dod(rows: &mut Value, scenarios: &Value) {
    each_row(rows, |row| {
        let key = row.get("scenario").cloned().unwrap_or(Value::Null);
        let verify = scenarios
            .as_array()
            .into_iter()
            .flatten()
            .find(|scenario| scenario.get("key") == Some(&key))
            .and_then(|scenario| scenario.get("verify"));
        let known = |value: &Value| value.is_string() && (*value == key || Some(value) == verify);
        let public = |item: &Value| proof(item, &known).unwrap_or_else(|| json!(WITHHELD));
        let items: Vec<Value> = match row.get("evidence") {
            None | Some(Value::Null) => Vec::new(),
            Some(Value::Array(items)) => items.iter().map(public).collect(),
            Some(item) => vec![public(item)],
        };
        row.insert("evidence".to_owned(), Value::Array(items));
        if let Some(source) = row.remove("source")
            && let Some(source) = reviewed("dod", "source", &source)
        {
            row.insert("source".to_owned(), source);
        }
    });
}

/// The references of one definition-of-done evidence item; `None` when there are none, or when a
/// field that says what the item proves has another form. Without that field the item could prove
/// something else.
fn proof(item: &Value, known: impl Fn(&Value) -> bool) -> Option<Value> {
    let references = references(item, false);
    let Some(fields) = item.as_object() else {
        return references;
    };
    let mut kept = match references {
        Some(Value::Object(kept)) => kept,
        _ => Map::new(),
    };
    for (field, value) in fields {
        match form("dod", field) {
            _ if value.is_null() => {}
            Some("scenario") if known(value) => {
                kept.insert(field.clone(), value.clone());
            }
            Some("scenario") => return None,
            Some("uuid") if value.as_str() != Some("") => {
                reviewed("dod", field, value)?;
            }
            _ => {}
        }
    }
    (!kept.is_empty()).then_some(Value::Object(kept))
}

/// Run `publish` on every row. Anything that is not an array of objects is withheld.
fn each_row(rows: &mut Value, publish: impl Fn(&mut Map<String, Value>)) {
    match rows {
        Value::Array(rows) => {
            rows.retain(Value::is_object);
            rows.iter_mut()
                .filter_map(Value::as_object_mut)
                .for_each(publish);
        }
        _ => *rows = json!([]),
    }
}

/// The form the list gives a field, or `None` when nobody reviewed it.
fn form(group: &str, field: &str) -> Option<&'static str> {
    REVIEWED.get(&(group, field))?.first().copied()
}

/// The reviewed fields of one object, [`WITHHELD`] where a value has another form; an empty object
/// when `value` is not one. A null or an empty text says as much as an absent field.
fn reviewed_fields(group: &str, value: &Value) -> Value {
    Value::Object(
        value
            .as_object()
            .into_iter()
            .flatten()
            .filter_map(|(field, value)| {
                let form = form(group, field)?;
                let public = match value {
                    Value::Null => return None,
                    Value::String(text) if text.is_empty() => return None,
                    Value::Array(items) if form == "evidence" => items
                        .iter()
                        .map(|item| references(item, false).unwrap_or_else(|| json!(WITHHELD)))
                        .collect(),
                    _ if form == "evidence" => {
                        references(value, false).unwrap_or_else(|| json!(WITHHELD))
                    }
                    _ => reviewed(group, field, value).unwrap_or_else(|| json!(WITHHELD)),
                };
                Some((field.clone(), public))
            })
            .collect(),
    )
}

/// The value of one field when it has the reviewed form.
fn reviewed(group: &str, field: &str, value: &Value) -> Option<Value> {
    let form = form(group, field)?;
    let text = value.as_str()?;
    let public = match form {
        "uuid" => is_uuid(text),
        "target" => is_target(text),
        "reference" => is_reference(text),
        "word" => REVIEWED
            .get(&(group, field))
            .is_some_and(|rule| rule[1..].contains(&text)),
        _ => false,
    };
    public.then(|| value.clone())
}

/// The references inside an evidence value, at any depth; `None` when there are none. With `mark`,
/// a withheld placeholder text leaves [`PLACEHOLDER`] behind.
fn references(value: &Value, mark: bool) -> Option<Value> {
    match value {
        Value::Array(items) => {
            let kept: Vec<Value> = items
                .iter()
                .filter_map(|item| references(item, mark))
                .collect();
            (!kept.is_empty()).then_some(Value::Array(kept))
        }
        Value::Object(fields) => {
            let mut kept = Map::new();
            for (field, value) in fields {
                if form("evidence", field).is_none() {
                    if mark && (is_placeholder(field) || names_placeholder(value)) {
                        kept.insert(WITHHELD.to_owned(), json!(PLACEHOLDER));
                    }
                    continue;
                }
                let public = match value {
                    Value::Array(_) | Value::Object(_) => references(value, mark),
                    _ => reviewed("evidence", field, value)
                        .or_else(|| (mark && names_placeholder(value)).then(|| json!(PLACEHOLDER))),
                };
                if let Some(public) = public {
                    kept.insert(field.clone(), public);
                }
            }
            (!kept.is_empty()).then_some(Value::Object(kept))
        }
        Value::String(text) if is_reference(text) => Some(value.clone()),
        _ => (mark && names_placeholder(value)).then(|| json!(PLACEHOLDER)),
    }
}

/// Whether a value holds a placeholder text, as `scripts/verify-project.py` reads it: a null counts,
/// and so does a field name.
fn names_placeholder(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::String(text) => is_placeholder(text),
        Value::Array(items) => items.iter().any(names_placeholder),
        Value::Object(fields) => fields
            .iter()
            .any(|(field, value)| is_placeholder(field) || names_placeholder(value)),
        Value::Bool(_) | Value::Number(_) => false,
    }
}

/// Whether one of [`PLACEHOLDER_TEXTS`] stands in `text` as a word of its own.
fn is_placeholder(text: &str) -> bool {
    let text = text.to_ascii_lowercase();
    PLACEHOLDER_TEXTS.iter().any(|placeholder| {
        text.match_indices(placeholder).any(|(start, found)| {
            let part_of_word = |at: Option<&u8>| at.is_some_and(u8::is_ascii_alphanumeric);
            let bytes = text.as_bytes();
            !part_of_word(start.checked_sub(1).and_then(|before| bytes.get(before)))
                && !part_of_word(bytes.get(start + found.len()))
        })
    })
}

/// `<noun>/<row id>[/<verb>]`, or a row id.
fn is_target(text: &str) -> bool {
    let listed = |kind: &str, word: &str| {
        REVIEWED
            .get(&("words", kind))
            .is_some_and(|words| words.contains(&word))
    };
    match text.split('/').collect::<Vec<_>>().as_slice() {
        [id] => is_uuid(id),
        [noun, id] => listed("noun", noun) && is_uuid(id),
        [noun, id, verb] => listed("noun", noun) && is_uuid(id) && listed("verb", verb),
        _ => false,
    }
}

fn is_reference(text: &str) -> bool {
    is_uuid(text) || is_hash(text) || is_number(text) || is_address(text) || is_path(text)
}

/// A row id as Postgres and the actions write it, or its 32 digits.
fn is_uuid(text: &str) -> bool {
    matches!(text.len(), 32 | 36) && uuid::Uuid::try_parse(text).is_ok()
}

fn is_lower_hex(text: &str) -> bool {
    text.bytes()
        .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

/// A git commit or a SHA-256, with or without its `sha256:` prefix.
fn is_hash(text: &str) -> bool {
    let digits = text.strip_prefix("sha256:").unwrap_or(text);
    matches!(digits.len(), 40 | 64) && is_lower_hex(digits)
}

/// `#` and an issue or pull-request number. A bare number could be anybody's telephone number.
fn is_number(text: &str) -> bool {
    text.strip_prefix('#').is_some_and(|digits| {
        (1..=6).contains(&digits.len()) && digits.bytes().all(|byte| byte.is_ascii_digit())
    })
}

/// The address of an issue, a pull request, a commit or a run of this repository.
fn is_address(text: &str) -> bool {
    text.strip_prefix(REPOSITORY).is_some_and(|record| {
        ["issues/", "pull/", "commit/", "actions/runs/"]
            .iter()
            .filter_map(|kind| record.strip_prefix(kind))
            .any(|id| (1..=40).contains(&id.len()) && is_lower_hex(id))
    })
}

/// A path that starts at a top folder of this repository.
fn is_path(text: &str) -> bool {
    let parts: Vec<&str> = text.split('/').collect();
    text.len() <= 200
        && parts.len() > 1
        && FOLDERS.contains(&parts[0])
        && parts.iter().all(|part| {
            !matches!(*part, "" | "." | "..")
                && part
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn publish_example_dod(rows: &mut Value) {
        let scenarios = json!([{"key": "the-list-decides", "verify": "FIXTURE.1"}]);
        publish_reviewed_dod(rows, &scenarios);
    }

    /// The cases the stored-pack check answers too (`scripts/ci/tests/public_approval_meta.sh`).
    #[test]
    fn every_shared_case_has_its_answer() {
        let cases: Value =
            serde_json::from_str(include_str!("../tests/public_approval_meta_cases.json"))
                .expect("the shared cases");
        let cases = cases.as_array().expect("an array of cases");
        assert!(!cases.is_empty());
        for case in cases {
            let (field, publish): (&str, fn(&mut Value)) = match case["door"].as_str() {
                Some("meta") => ("meta", publish_reviewed_meta),
                Some("via") => ("via", publish_reviewed_via),
                Some("demo") => ("evidence", publish_reviewed_evidence),
                Some("dod") => ("evidence", publish_example_dod),
                other => panic!("no such door: {other:?}"),
            };
            let mut rows = json!([{ "scenario": "the-list-decides", field: case["in"].clone() }]);
            publish(&mut rows);
            assert_eq!(rows[0][field], case["out"], "{}", case["name"]);
            let once = rows.clone();
            publish(&mut rows);
            assert_eq!(
                rows, once,
                "a second pass changes nothing: {}",
                case["name"]
            );
        }
    }

    #[test]
    fn rows_of_an_unknown_shape_are_withheld() {
        for shape in [json!(null), json!("text"), json!({"meta": "text"})] {
            let mut rows = shape;
            publish_reviewed_meta(&mut rows);
            assert_eq!(rows, json!([]));
        }
        let mut rows = json!(["text", {"meta": "text"}, {"meta": ["text"]}]);
        publish_reviewed_meta(&mut rows);
        assert_eq!(
            rows,
            json!([{"meta": {"target": "withheld"}}, {"meta": {"target": "withheld"}}])
        );
    }

    #[test]
    fn a_line_with_an_unknown_form_publishes_nothing() {
        for ((group, field), rule) in REVIEWED.iter() {
            let known = matches!(
                rule.first(),
                Some(&("uuid" | "word" | "reference" | "target" | "evidence" | "scenario"))
            );
            assert!(known || *group == "words", "{group} {field}: {rule:?}");
        }
        assert_eq!(reviewed("words", "verb", &json!("archive")), None);
    }
}
