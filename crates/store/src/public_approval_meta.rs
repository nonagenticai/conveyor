//! Approval evidence follows the origin of its card (#4720).
//!
//! The origin of an approval is shown when the approval belongs to a programme project, cites a
//! programme contract, is a decision of a governance body, or names a card the projection
//! describes. Then every known field is published as it is stored. A withheld card that the
//! approval names anywhere takes precedence. Without a shown origin only ids, counts, dates, kinds
//! and commits stay, and every other value is replaced by a mark.
//!
//! `public_approval_meta.txt` lists the known fields. Any other field is absent, whatever the
//! origin is, and the report of the build counts it. The stored approval is not changed, because
//! the server decides on it.
//!
//! `scripts/ci/check-public-approval-meta.py` reads a stored pack back with the same list and the
//! same forms; `tests/public_approval_meta_cases.json` holds both to one answer.

use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use conveyor_domain::TenantId;
use serde_json::{Map, Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::public_report::PublicReport;
use crate::snapshot::SnapshotData;

/// `<group> <place> <form> [words]`, one line per known field.
const LIST: &str = include_str!("public_approval_meta.txt");

/// Published in place of a known value whose origin is not shown. Some checks pass when a target
/// or an id is absent, so the field stays present; the word is no row id, target or channel and
/// matches nothing.
const WITHHELD: &str = "withheld";

/// Published in place of a placeholder text, so the check that refuses placeholder evidence still
/// finds one.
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

/// A known field whose place has this part may have any key there.
const ANY_KEY: &str = "<key>";

/// The places a group knows, and every place on the way to one.
#[derive(Default)]
struct Known {
    fields: HashMap<&'static str, Vec<&'static str>>,
    containers: HashSet<&'static str>,
}

/// The known fields per group, and the words of a target per kind.
type Listed = (
    HashMap<&'static str, Known>,
    HashMap<&'static str, Vec<&'static str>>,
);

static LISTED: LazyLock<Listed> = LazyLock::new(|| {
    let mut groups: HashMap<&str, Known> = HashMap::new();
    let mut words: HashMap<&str, Vec<&str>> = HashMap::new();
    for line in LIST.lines().filter(|line| !line.starts_with('#')) {
        let mut parts = line.split_whitespace();
        let (Some(group), Some(place)) = (parts.next(), parts.next()) else {
            continue;
        };
        if group == "words" {
            words.entry(place).or_default().extend(parts);
            continue;
        }
        let known = groups.entry(group).or_default();
        known.fields.insert(place, parts.collect());
        for (at, _) in place.match_indices(['.', '[']) {
            known.containers.insert(&place[..at]);
        }
    }
    (groups, words)
});

/// One pass over the values of one approval.
struct Pass<'a> {
    known: &'static Known,
    /// The table and the row, for the report.
    table: &'static str,
    row: &'a str,
    /// Whether the origin of the approval is shown.
    shown: bool,
    report: &'a mut PublicReport,
}

impl<'a> Pass<'a> {
    fn new(
        group: &'static str,
        table: &'static str,
        row: &'a str,
        shown: bool,
        report: &'a mut PublicReport,
    ) -> Self {
        static NONE: LazyLock<Known> = LazyLock::new(Known::default);
        Self {
            known: LISTED.0.get(group).unwrap_or(&NONE),
            table,
            row,
            shown,
            report,
        }
    }

    /// The public form of the value at a place the list leads to.
    fn publish(&mut self, place: &str, value: &Value) -> Value {
        match value {
            Value::Object(fields) => self.object(place, fields),
            Value::Array(items) => {
                let inside = format!("{place}[]");
                if self.leads(&inside) {
                    items
                        .iter()
                        .map(|item| self.publish(&inside, item))
                        .collect()
                } else if items.is_empty() {
                    value.clone()
                } else {
                    self.unreadable(&inside)
                }
            }
            // It says as much as an absent field, and a check that refuses it still can.
            Value::Null => Value::Null,
            Value::String(text) if text.is_empty() => value.clone(),
            _ => match self.known.fields.get(place) {
                Some(_) if self.shown => value.clone(),
                Some(form) if is_structure(form, value) => value.clone(),
                Some(_) => mark(value),
                None => self.unreadable(place),
            },
        }
    }

    fn object(&mut self, place: &str, fields: &Map<String, Value>) -> Value {
        if !self.known.containers.contains(place) {
            return if fields.is_empty() {
                json!({})
            } else {
                self.unreadable(place)
            };
        }
        let any = format!("{place}.{ANY_KEY}");
        let any = self.leads(&any).then_some(any);
        let mut public = Map::new();
        for (number, (field, value)) in fields.iter().enumerate() {
            if let Some(any) = &any {
                // The key is a value too: a scenario name.
                let key = if self.shown {
                    field.clone()
                } else {
                    format!("{WITHHELD}-{}", number + 1)
                };
                public.insert(key, self.publish(any, value));
                continue;
            }
            let inside = format!("{place}.{field}");
            let is_name = !field.contains(['.', '[']);
            let form = self.known.fields.get(inside.as_str());
            if form.is_some_and(|form| form.first() == Some(&"never")) {
                continue;
            }
            if is_name && self.leads(&inside) {
                public.insert(field.clone(), self.publish(&inside, value));
            } else {
                self.report.unknown_field(self.table, &inside, self.row);
            }
        }
        Value::Object(public)
    }

    fn leads(&self, place: &str) -> bool {
        self.known.fields.contains_key(place) || self.known.containers.contains(place)
    }

    /// A shape that the list does not lead to.
    fn unreadable(&mut self, place: &str) -> Value {
        self.report.unknown_field(self.table, place, self.row);
        json!(WITHHELD)
    }
}

/// The public form of `approval.meta`. A check fails on metadata that is no object, so that is
/// published with a target no check accepts.
fn public_meta(row: &str, meta: &Value, shown: bool, report: &mut PublicReport) -> Value {
    match meta {
        Value::Null => json!({}),
        Value::Object(_) => {
            Pass::new("meta", "approval.meta", row, shown, report).publish("", meta)
        }
        _ => {
            report.unknown_field("approval.meta", "", row);
            json!({ "target": WITHHELD })
        }
    }
}

/// The public form of `approval_decision.via`.
fn public_via(row: &str, via: &Value, shown: bool, report: &mut PublicReport) -> Value {
    if via.is_object() {
        Pass::new("via", "approval_decision.via", row, shown, report).publish("", via)
    } else {
        json!({})
    }
}

/// The public form of the evidence of an approval, `approval.meta -> 'evidence'`.
fn public_evidence(row: &str, evidence: &Value, shown: bool, report: &mut PublicReport) -> Value {
    Pass::new("meta", "approval.meta", row, shown, report).publish(".evidence", evidence)
}

/// The public form of a demo credit. What a check of a credit refuses stays refusable: an item
/// that names a placeholder in a field that is left out keeps a mark of its own, and an item
/// without any text never gains one.
fn public_credit(row: &str, evidence: &Value, shown: bool, report: &mut PublicReport) -> Value {
    let public = public_evidence(row, evidence, shown, report);
    match (evidence, public) {
        (Value::Array(items), Value::Array(public)) => items
            .iter()
            .zip(public)
            .map(|(item, public)| credit(item, public))
            .collect(),
        (item, public) => credit(item, public),
    }
}

fn credit(item: &Value, mut public: Value) -> Value {
    let has_text = |item: &Value| {
        let text = |value: &Value| value.as_str().is_some_and(|text| !text.trim().is_empty());
        text(item) || item.as_object().is_some_and(|item| item.values().any(text))
    };
    if names_placeholder(item) && !names_placeholder(&public) {
        match public.as_object_mut() {
            Some(fields) => {
                fields.insert(WITHHELD.to_owned(), json!(PLACEHOLDER));
            }
            None => public = json!(PLACEHOLDER),
        }
    }
    if has_text(&public) && !has_text(item) {
        Value::Null
    } else {
        public
    }
}

/// Publish the definition-of-done rows of a described card. Without a shown origin the evidence is
/// marked and the row is not reported as proven.
pub(crate) fn publish_dod(rows: &mut Value, card: Uuid, shown: bool, report: &mut PublicReport) {
    let card = card.to_string();
    for row in rows.as_array_mut().into_iter().flatten() {
        let evidence = row.get("evidence").cloned().unwrap_or_else(|| json!([]));
        row["evidence"] = public_evidence(&card, &evidence, shown, report);
        if !shown {
            row["verified"] = json!(false);
            if let Some(fields) = row.as_object_mut() {
                fields.remove("source");
            }
        }
    }
}

/// The approvals whose origin is shown, and the ids that lead to a withheld card.
pub(crate) struct Origins {
    shown: HashSet<String>,
    withheld: HashSet<Uuid>,
}

/// One approval with what [`origins_tx`] asks about it: id, card, card of its run, metadata, and
/// whether its project, a contract or a governance body shows the origin.
type OriginRow = (Uuid, Option<Uuid>, Option<Uuid>, Option<Uuid>, Value, bool);

/// Read the origin of every approval of the tenant.
pub(crate) async fn origins_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    described: &HashSet<Uuid>,
) -> Result<Origins, sqlx::Error> {
    let described_ids: Vec<Uuid> = described.iter().copied().collect();
    // A withheld card, and the rows by which an approval names one.
    let withheld: HashSet<Uuid> = sqlx::query_scalar(
        "WITH hidden AS (
             SELECT id FROM card WHERE tenant_id = $1 AND NOT (id = ANY($2))
         ), hidden_run AS (
             SELECT r.id FROM run r JOIN hidden h ON h.id = r.card_id WHERE r.tenant_id = $1
         )
         SELECT id FROM hidden
         UNION SELECT id FROM hidden_run
         UNION SELECT s.id FROM run_step s JOIN hidden_run r ON r.id = s.run_id
                WHERE s.tenant_id = $1
         UNION SELECT i.id FROM coach_interruption i
                WHERE i.tenant_id = $1
                  AND (i.coach_card_id IN (SELECT id FROM hidden)
                       OR i.interrupted_card_id IN (SELECT id FROM hidden))",
    )
    .bind(tenant.as_uuid())
    .bind(&described_ids)
    .fetch_all(&mut *conn)
    .await?
    .into_iter()
    .collect();
    let approvals: Vec<OriginRow> = sqlx::query_as(
        "SELECT a.id, a.card_id, a.run_id, r.card_id, a.meta,
                (EXISTS (SELECT 1 FROM project p
                          WHERE p.tenant_id = a.tenant_id AND p.id = a.project_id
                            AND p.programme_id IS NOT NULL)
                 OR EXISTS (SELECT 1 FROM architecture_contract c
                              JOIN project p ON p.id = c.project_id AND p.tenant_id = c.tenant_id
                             WHERE c.tenant_id = a.tenant_id AND p.programme_id IS NOT NULL
                               AND (c.approval_id = a.id
                                    OR c.id::text = a.meta ->> 'subject_id'))
                 OR (a.gate IN ('architecture_board', 'design_board', 'board')
                     AND EXISTS (SELECT 1 FROM governance_body g
                                  WHERE g.tenant_id = a.tenant_id
                                    AND g.id::text = a.meta ->> 'body_id')))
           FROM approval a
           LEFT JOIN run r ON r.id = a.run_id AND r.tenant_id = a.tenant_id
          WHERE a.tenant_id = $1",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await?;
    let mut origins = Origins {
        shown: HashSet::new(),
        withheld,
    };
    for (id, card, run, run_card, meta, known) in approvals {
        let is_described = |id: &Uuid| described.contains(id);
        let names_described = card.iter().chain(&run_card).any(is_described)
            || named_cards(&meta).iter().any(is_described);
        let names_withheld = card
            .iter()
            .chain(&run)
            .any(|id| origins.withheld.contains(id))
            || origins.names_withheld(&meta);
        if (known || names_described) && !names_withheld {
            origins.shown.insert(id.to_string());
        }
    }
    Ok(origins)
}

/// The ids an approval names as the card it is about: its target and its proposed input.
fn named_cards(meta: &Value) -> Vec<Uuid> {
    let target = meta["target"]
        .as_str()
        .and_then(|target| target.strip_prefix("card/"))
        .and_then(|rest| rest.split('/').next());
    let input = meta["proposed_input"]["id"].as_str();
    target
        .into_iter()
        .chain(input)
        .filter_map(|id| Uuid::parse_str(id).ok())
        .collect()
}

impl Origins {
    /// Whether a text or a key anywhere in `value` has the id of a withheld card, or of a run, a
    /// step or an interruption of one.
    pub(crate) fn names_withheld(&self, value: &Value) -> bool {
        match value {
            Value::String(text) => self.text_names_withheld(text),
            Value::Array(items) => items.iter().any(|item| self.names_withheld(item)),
            Value::Object(fields) => fields.iter().any(|(field, value)| {
                self.text_names_withheld(field) || self.names_withheld(value)
            }),
            _ => false,
        }
    }

    fn text_names_withheld(&self, text: &str) -> bool {
        let whole = (text.len() == 32)
            .then(|| Uuid::try_parse(text).ok())
            .flatten();
        let inside = text.match_indices('-').filter_map(|(at, _)| {
            let start = at.checked_sub(8)?;
            Uuid::try_parse(text.get(start..start + 36)?).ok()
        });
        whole
            .into_iter()
            .chain(inside)
            .any(|id| self.withheld.contains(&id))
    }

    fn is_shown(&self, row: &Value, key: &str) -> bool {
        row[key].as_str().is_some_and(|id| self.shown.contains(id))
    }

    /// Publish every copy of the approval evidence in the assembled sections.
    pub(crate) fn publish(&self, data: &mut SnapshotData, report: &mut PublicReport) {
        for rows in [
            &mut data.work["approvals"],
            &mut data.architecture["board_decisions"],
        ] {
            each_row(rows, |row| {
                let shown = self.is_shown(row, "id");
                let id = text(row, "id");
                row["meta"] = public_meta(&id, &row["meta"], shown, report);
                // The note of a board decision stands in the decision itself.
                for decision in row
                    .get_mut("decisions")
                    .and_then(Value::as_array_mut)
                    .into_iter()
                    .flatten()
                {
                    if !shown
                        && decision["note"]
                            .as_str()
                            .is_some_and(|note| !note.is_empty())
                    {
                        decision["note"] = mark(&decision["note"]);
                    }
                }
            });
        }
        each_row(&mut data.work["approval_decisions"], |row| {
            let shown = self.is_shown(row, "approval_id");
            row["via"] = public_via(&text(row, "id"), &row["via"], shown, report);
        });
        each_row(&mut data.msp["demo_credits"], |row| {
            let shown = self.is_shown(row, "id");
            row["evidence"] = public_credit(&text(row, "id"), &row["evidence"], shown, report);
        });
    }
}

fn text(row: &Value, key: &str) -> String {
    row[key].as_str().unwrap_or_default().to_owned()
}

/// Run `publish` on every row. Anything that is not an array of objects is withheld.
fn each_row(rows: &mut Value, mut publish: impl FnMut(&mut Value)) {
    match rows {
        Value::Array(rows) => {
            rows.retain(Value::is_object);
            rows.iter_mut().for_each(&mut publish);
        }
        _ => *rows = json!([]),
    }
}

/// The mark of a value that is not published.
fn mark(value: &Value) -> Value {
    let placeholder = value.as_str().is_some_and(is_placeholder);
    json!(if placeholder { PLACEHOLDER } else { WITHHELD })
}

/// Whether a value says nothing but an id, a commit, or what the form of its field allows.
fn is_structure(form: &[&str], value: &Value) -> bool {
    let (kind, words) = form.split_first().unwrap_or((&"text", &[]));
    match value {
        Value::Number(_) => *kind == "count",
        Value::String(text) => {
            is_uuid(text)
                || is_hash(text)
                || match *kind {
                    "date" => is_date(text),
                    "kind" => words.contains(&text.as_str()),
                    "target" => is_target(text),
                    _ => false,
                }
        }
        _ => false,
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

/// `<noun>/<row id>[/<verb>]` in the listed words.
fn is_target(text: &str) -> bool {
    let listed = |kind: &str, word: &str| {
        LISTED
            .1
            .get(kind)
            .is_some_and(|words| words.contains(&word))
    };
    match text.split('/').collect::<Vec<_>>().as_slice() {
        [noun, id] => listed("noun", noun) && is_uuid(id),
        [noun, id, verb] => listed("noun", noun) && is_uuid(id) && listed("verb", verb),
        _ => false,
    }
}

/// A row id as Postgres and the actions write it, or its 32 digits.
fn is_uuid(text: &str) -> bool {
    matches!(text.len(), 32 | 36) && Uuid::try_parse(text).is_ok()
}

/// A git commit or a SHA-256, with or without its `sha256:` prefix.
fn is_hash(text: &str) -> bool {
    let digits = text.strip_prefix("sha256:").unwrap_or(text);
    matches!(digits.len(), 40 | 64)
        && digits
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

/// `YYYY-MM-DD`, alone or with a time.
fn is_date(text: &str) -> bool {
    let bytes = text.as_bytes();
    (10..=40).contains(&bytes.len())
        && bytes.iter().enumerate().all(|(at, byte)| match at {
            4 | 7 => *byte == b'-',
            0..=9 => byte.is_ascii_digit(),
            10 => matches!(byte, b'T' | b' '),
            _ => byte.is_ascii_digit() || matches!(byte, b':' | b'.' | b'+' | b'-' | b'Z'),
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The cases the stored-pack check answers too (`scripts/ci/tests/public_approval_meta.sh`).
    #[test]
    fn every_shared_case_has_its_answer() {
        let cases: Value =
            serde_json::from_str(include_str!("../tests/public_approval_meta_cases.json"))
                .expect("the shared cases");
        let cases = cases.as_array().expect("an array of cases");
        assert!(!cases.is_empty());
        for case in cases {
            let publish = match case["door"].as_str() {
                Some("meta") => public_meta,
                Some("via") => public_via,
                Some("demo") => public_credit,
                other => panic!("no such door: {other:?}"),
            };
            for (origin, shown) in [("shown", true), ("unknown", false)] {
                let Some(expected) = case.get(origin) else {
                    continue;
                };
                let mut report = PublicReport::default();
                let public = publish("row", &case["in"], shown, &mut report);
                assert_eq!(public, *expected, "{} ({origin})", case["name"]);
                let places: Vec<&str> = report
                    .unknown_fields()
                    .into_iter()
                    .map(|(_, place, _)| place)
                    .collect();
                assert_eq!(json!(places), case["unknown_fields"], "{}", case["name"]);
                // What is published is published again as it is.
                let again = publish("row", &public, shown, &mut PublicReport::default());
                assert_eq!(again, public, "a second pass: {} ({origin})", case["name"]);
            }
        }
    }

    #[test]
    fn rows_of_an_unknown_shape_are_withheld() {
        for shape in [json!(null), json!("text"), json!({"meta": "text"})] {
            let mut rows = shape;
            each_row(&mut rows, |_| panic!("no row"));
            assert_eq!(rows, json!([]));
        }
        let mut rows = json!(["text", {"id": "1"}]);
        each_row(&mut rows, |row| row["seen"] = json!(true));
        assert_eq!(rows, json!([{"id": "1", "seen": true}]));
    }

    #[test]
    fn every_line_of_the_list_has_a_known_form() {
        for known in LISTED.0.values() {
            for (place, form) in &known.fields {
                assert!(
                    matches!(
                        form.first(),
                        Some(&("text" | "count" | "date" | "kind" | "target" | "never"))
                    ),
                    "{place}: {form:?}"
                );
            }
        }
        assert!(LISTED.0["meta"].fields.len() > 100);
    }

    #[test]
    fn an_id_is_found_inside_a_text() {
        let hidden = Uuid::now_v7();
        let origins = Origins {
            shown: HashSet::new(),
            withheld: [hidden].into(),
        };
        for value in [
            json!(hidden.to_string()),
            json!(hidden.simple().to_string()),
            json!({"evidence": [{"note": format!("see card/{hidden}/done \u{2014} now")}]}),
            json!({hidden.to_string(): 1}),
        ] {
            assert!(origins.names_withheld(&value), "{value}");
        }
        let other = Uuid::now_v7();
        assert!(!origins.names_withheld(&json!([other.to_string(), "a-b-c", 5, null])));
    }
}
