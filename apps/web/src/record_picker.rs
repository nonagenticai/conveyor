//! What a person sees for each field of an action: a choice of names where the field points at a
//! record, plain words for the label, and the rarely needed fields behind "More options" (#4711).
//!
//! The action schema says a field is a UUID; it cannot say which list the UUID comes from. This
//! module holds that knowledge once, for every generated form. It has no DOM and no client, so
//! `tests/record_picker.rs` checks it on the host; `sheet.rs` renders it.

use serde_json::Value;

use crate::schema::{FieldKind, field_kind, property_map};

/// Where a choice reads its rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadFrom {
    /// A list action and its fixed input, as JSON text.
    Action {
        name: &'static str,
        input: &'static str,
    },
    /// A paged list route; the path already carries its query string.
    Path(&'static str),
}

/// One kind of record a person chooses by name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RecordSource {
    /// The schema properties that hold this record.
    pub properties: &'static [&'static str],
    /// The words used in sentences: "a programme", "the programmes".
    pub one: &'static str,
    pub many: &'static str,
    pub read: ReadFrom,
    /// The row member that is sent.
    pub value: &'static str,
    /// The row member that is shown.
    pub label: &'static str,
    /// A second row member that tells two equal names apart.
    pub detail: Option<&'static str>,
    /// Another field of the same form whose value the list needs, under the same name.
    pub needs: Option<&'static str>,
}

/// Every record a generated form offers by name.
pub const SOURCES: &[RecordSource] = &[
    RecordSource {
        properties: &["programme_id"],
        one: "programme",
        many: "programmes",
        read: ReadFrom::Action {
            name: "programmes.list",
            input: r#"{"limit":200}"#,
        },
        value: "id",
        label: "name",
        detail: None,
        needs: None,
    },
    RecordSource {
        properties: &["tranche_id"],
        one: "tranche",
        many: "tranches",
        read: ReadFrom::Action {
            name: "tranches.list",
            input: "{}",
        },
        value: "id",
        label: "name",
        detail: Some("number"),
        needs: Some("programme_id"),
    },
    RecordSource {
        properties: &["portfolio_id"],
        one: "portfolio",
        many: "portfolios",
        read: ReadFrom::Action {
            name: "portfolios.list",
            input: r#"{"limit":200}"#,
        },
        value: "id",
        label: "name",
        detail: Some("key"),
        needs: None,
    },
    RecordSource {
        properties: &["project_id", "parent_project_id"],
        one: "project",
        many: "projects",
        read: ReadFrom::Path("/api/projects?limit=200"),
        value: "id",
        label: "name",
        detail: Some("key"),
        needs: None,
    },
    RecordSource {
        properties: &["project_type_code"],
        one: "project type",
        many: "project types",
        read: ReadFrom::Action {
            name: "catalogues.list",
            input: r#"{"kind":"project_type","include_inactive":false,"limit":200}"#,
        },
        value: "code",
        label: "label",
        detail: None,
        needs: None,
    },
];

/// The control one field gets.
#[derive(Clone, Debug, PartialEq)]
pub enum Control {
    /// The control the schema's own type asks for.
    Schema(FieldKind),
    /// A fixed set of values, each with its words.
    Choice(&'static [(&'static str, &'static str)]),
    /// A record chosen by name.
    Record(RecordSource),
}

/// Whether a field is shown at once or behind "More options".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Main,
    More,
}

/// One field of a form, in the order a person meets it.
#[derive(Clone, Debug, PartialEq)]
pub struct PlannedField {
    pub property: String,
    pub label: String,
    pub group: Group,
    pub control: Control,
}

/// The words and the field order of one action's form.
#[derive(Clone, Copy, Debug)]
pub struct Presentation {
    pub action: &'static str,
    pub title: &'static str,
    /// The submit button, and the sentence shown once the server accepted.
    pub submit: &'static str,
    pub done: &'static str,
    /// Property, label and group, in reading order.
    pub fields: &'static [(&'static str, &'static str, Group)],
    /// Properties the form does not offer. They stay reachable through the JSON view.
    pub left_out: &'static [&'static str],
}

const PRESENTATIONS: &[Presentation] = &[
    Presentation {
        action: "projects.create",
        title: "New project",
        submit: "Create project",
        done: "Project created",
        fields: &[
            ("title", "Title", Group::Main),
            ("project_type_code", "Project type", Group::Main),
            ("programme_id", "Programme", Group::Main),
            ("tranche_id", "Tranche", Group::Main),
            ("description", "Description", Group::Main),
            (
                "problem_statement",
                "What problem does it solve?",
                Group::Main,
            ),
            ("desired_outcome", "What should be true after?", Group::Main),
            ("parent_project_id", "Part of project", Group::More),
            ("portfolio_id", "Portfolio", Group::More),
            ("repo_url", "Repository address", Group::More),
            ("key", "Short code (made for you when empty)", Group::More),
            ("test_row", "This is only a test", Group::More),
        ],
        left_out: &[],
    },
    Presentation {
        action: "projects.update",
        title: "Edit project",
        submit: "Save changes",
        done: "Changes saved",
        fields: &[
            ("name", "Name", Group::Main),
            ("project_type_code", "Project type", Group::Main),
            ("programme_stage", "Stage", Group::Main),
            ("description", "Description", Group::Main),
            ("repo_url", "Repository address", Group::Main),
        ],
        // The server refuses `status` here (each transition is its own action), and `meta` is a
        // free-form object no person fills by hand.
        left_out: &["status", "meta"],
    },
    Presentation {
        action: "projects.activate",
        title: "Activate project",
        submit: "Activate project",
        done: "Project activated",
        fields: &[],
        left_out: &[],
    },
    Presentation {
        action: "projects.pause",
        title: "Pause project",
        submit: "Pause project",
        done: "Project paused",
        fields: &[],
        left_out: &[],
    },
    Presentation {
        action: "projects.archive",
        title: "Archive project",
        submit: "Archive project",
        done: "Project archived",
        fields: &[],
        left_out: &[],
    },
];

const PROGRAMME_STAGES: &[(&str, &str)] = &[
    ("definition", "Definition"),
    ("capability", "Capability"),
    ("delivery", "Delivery"),
];

/// The words for one action's form, when it has them.
pub fn presentation(action: &str) -> Option<&'static Presentation> {
    PRESENTATIONS.iter().find(|known| known.action == action)
}

/// The list a property's record is chosen from.
pub fn source_for(property: &str) -> Option<RecordSource> {
    SOURCES
        .iter()
        .find(|source| source.properties.contains(&property))
        .copied()
}

/// `programme_id` → `Programme`: the label of a record field on a form without its own words.
fn record_label(property: &str) -> String {
    let words = property
        .trim_end_matches("_id")
        .trim_end_matches("_code")
        .replace('_', " ");
    let mut letters = words.chars();
    match letters.next() {
        Some(first) => first.to_uppercase().collect::<String>() + letters.as_str(),
        None => words,
    }
}

/// The fields of an action's form. `bound` names the properties the page already fills.
pub fn form_plan(action: &str, input: &Value, bound: &[String]) -> Vec<PlannedField> {
    let properties = property_map(input, input);
    let has =
        |name: &str| properties.contains_key(name) || bound.iter().any(|property| property == name);
    let words = presentation(action);
    let mut fields: Vec<(usize, PlannedField)> = Vec::new();
    for (property, schema) in &properties {
        if bound.contains(property)
            || words.is_some_and(|words| words.left_out.contains(&property.as_str()))
        {
            continue;
        }
        let kind = field_kind(input, schema);
        let source = source_for(property)
            .filter(|_| kind == FieldKind::Text)
            .filter(|source| source.needs.is_none_or(&has));
        let place = words.and_then(|words| {
            words
                .fields
                .iter()
                .position(|(name, _, _)| name == property)
                .map(|index| (index, words.fields[index]))
        });
        let (order, label, group) = match (place, source) {
            (Some((index, (_, label, group))), _) => (index, label.to_owned(), group),
            (None, Some(_)) => (usize::MAX, record_label(property), Group::Main),
            (None, None) => (
                usize::MAX,
                schema
                    .get("title")
                    .and_then(Value::as_str)
                    .unwrap_or(property)
                    .to_owned(),
                Group::Main,
            ),
        };
        let control = match source {
            Some(source) => Control::Record(source),
            None if words.is_some() && property == "programme_stage" => {
                Control::Choice(PROGRAMME_STAGES)
            }
            None => Control::Schema(kind),
        };
        fields.push((
            order,
            PlannedField {
                property: property.clone(),
                label,
                group,
                control,
            },
        ));
    }
    // A stable sort: a form without its own order keeps the schema's.
    fields.sort_by_key(|(order, _)| *order);
    fields.into_iter().map(|(_, field)| field).collect()
}

/// One row as `(value, words)`; a row without a value cannot be chosen and is dropped.
pub fn option_of(source: &RecordSource, row: &Value) -> Option<(String, String)> {
    let text = |member: &str| match row.get(member) {
        Some(Value::String(text)) if !text.trim().is_empty() => Some(text.trim().to_owned()),
        Some(Value::Number(number)) => Some(number.to_string()),
        _ => None,
    };
    let value = text(source.value)?;
    let detail = source.detail.and_then(text);
    let words = match (text(source.label), detail) {
        (Some(name), Some(detail)) => format!("{name} ({detail})"),
        (Some(name), None) => name,
        (None, Some(detail)) => format!("{} {detail}", record_label(source.one)),
        (None, None) => format!("Unnamed {}", source.one),
    };
    Some((value, words))
}
