//! Tenant search decisions for the Search screen (#3547 BGG.7).
//!
//! The contract is `apps/web/src/screens/search.rs`: one `search.query` read with a trimmed
//! query (at most 200 characters), optional arm/kind/status filters, results grouped by arm in
//! a fixed order and no client-side re-ranking. Only a requirement has a detail page; cards
//! link to their record route; a catalogue entry and other governed-asset kinds stay plain.

use serde_json::{Value, json};

/// The longest query `search.query` accepts after trimming (`MAX_Q_CHARS`).
pub const MAX_Q_CHARS: usize = 200;

/// The arm vocabulary, in the order the screen shows its groups.
pub const ARMS: [(&str, &str); 4] = [
    ("", "every arm"),
    ("governed_asset", "governed assets"),
    ("card", "cards"),
    ("catalogue_entry", "catalogue entries"),
];

/// `kind` and `status` narrow the governed-asset arm only.
pub const KINDS: [(&str, &str); 4] = [
    ("", "every kind"),
    ("requirement", "requirement"),
    ("principle", "principle"),
    ("adr", "adr"),
];
pub const STATUSES: [(&str, &str); 6] = [
    ("", "every status"),
    ("draft", "draft"),
    ("in_review", "in review"),
    ("approved", "approved"),
    ("superseded", "superseded"),
    ("archived", "archived"),
];

/// The group order: the arm that answers a design question first.
pub const GROUPS: [&str; 3] = ["governed_asset", "card", "catalogue_entry"];

/// The selected filters for one query.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Filters<'a> {
    pub arm: &'a str,
    pub kind: &'a str,
    pub status: &'a str,
}

/// Trims and validates a typed query. An empty query is a state, not an error to send.
pub fn validate_query(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Type at least one character to search.".to_string());
    }
    let length = trimmed.chars().count();
    if length > MAX_Q_CHARS {
        return Err(format!(
            "The query is {length} characters; search.query accepts at most {MAX_Q_CHARS} after trimming."
        ));
    }
    Ok(trimmed.to_string())
}

/// The `search.query` input for a validated query and the selected filters.
pub fn input(query: &str, filters: Filters<'_>) -> Value {
    let mut value = json!({"q": query, "limit": 50});
    if !filters.arm.is_empty() {
        value["types"] = json!([filters.arm]);
    }
    if !filters.kind.is_empty() {
        value["kind"] = json!(filters.kind);
    }
    if !filters.status.is_empty() {
        value["status"] = json!(filters.status);
    }
    value
}

/// The heading for an entity type; a fourth value is drawn rather than dropped.
pub fn group_label(entity_type: &str) -> &'static str {
    match entity_type {
        "governed_asset" => "Governed assets",
        "card" => "Cards",
        "catalogue_entry" => "Catalogue entries",
        _ => "Other results",
    }
}

/// Whether a group label is the fallback for an unknown arm.
pub fn is_other(entity_type: &str) -> bool {
    !GROUPS.contains(&entity_type)
}

/// Groups hits by `entity_type` in [`GROUPS`] order, keeping unknown types last.
pub fn grouped(hits: &[Value]) -> Vec<(&'static str, Vec<&Value>)> {
    let mut groups: Vec<(&'static str, Vec<&Value>)> = Vec::new();
    for entity_type in GROUPS {
        let rows: Vec<&Value> = hits
            .iter()
            .filter(|hit| hit.get("entity_type").and_then(Value::as_str) == Some(entity_type))
            .collect();
        if !rows.is_empty() {
            groups.push((group_label(entity_type), rows));
        }
    }
    let other: Vec<&Value> = hits
        .iter()
        .filter(|hit| {
            hit.get("entity_type")
                .and_then(Value::as_str)
                .is_none_or(is_other)
        })
        .collect();
    if !other.is_empty() {
        groups.push((group_label(""), other));
    }
    groups
}

/// The stable record route for a hit, when one exists.
///
/// Only a requirement has a governed-asset page: a principle or ADR has no detail route, so it
/// stays a plain row rather than linking somewhere that would 404. A card links to its record;
/// a catalogue entry has no page.
pub fn hit_route(hit: &Value) -> Option<String> {
    let id = hit.get("id").and_then(Value::as_str)?.trim();
    if id.is_empty() {
        return None;
    }
    match hit.get("entity_type").and_then(Value::as_str)? {
        "card" => Some(format!("/card/{id}")),
        "governed_asset" if hit.get("kind").and_then(Value::as_str) == Some("requirement") => {
            Some(format!("/design/requirements/{id}"))
        }
        _ => None,
    }
}

/// A hit's title, falling back to its key or id.
pub fn hit_title(hit: &Value) -> String {
    for field in ["title", "key", "id"] {
        if let Some(text) = hit.get(field).and_then(Value::as_str)
            && !text.trim().is_empty()
        {
            return text.trim().to_string();
        }
    }
    "Untitled result".to_string()
}

/// The plain detail line for a hit: its kind and status, or its score note.
pub fn hit_detail(hit: &Value) -> String {
    let mut parts: Vec<String> = Vec::new();
    for field in ["key", "kind", "status"] {
        if let Some(text) = hit.get(field).and_then(Value::as_str)
            && !text.trim().is_empty()
        {
            parts.push(text.trim().to_string());
        }
    }
    if let Some(snippet) = hit.get("snippet").and_then(Value::as_str)
        && !snippet.trim().is_empty()
    {
        parts.push(snippet.trim().to_string());
    }
    if parts.is_empty() {
        return String::new();
    }
    parts.join(" · ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_query_is_not_sent_and_a_long_query_is_refused() {
        assert!(validate_query("   ").is_err());
        let ok = validate_query("  WP-101 delivery  ").expect("trimmed query");
        assert_eq!(ok, "WP-101 delivery");
        let long = "x".repeat(MAX_Q_CHARS + 1);
        assert!(
            validate_query(&long)
                .unwrap_err()
                .contains("201 characters")
        );
        assert!(validate_query(&"x".repeat(MAX_Q_CHARS)).is_ok());
    }

    #[test]
    fn the_input_names_the_query_and_only_the_selected_filters() {
        assert_eq!(
            input("wp", Filters::default()),
            json!({"q": "wp", "limit": 50})
        );
        let filtered = input(
            "wp",
            Filters {
                arm: "governed_asset",
                kind: "requirement",
                status: "approved",
            },
        );
        assert_eq!(
            filtered,
            json!({
                "q": "wp",
                "limit": 50,
                "types": ["governed_asset"],
                "kind": "requirement",
                "status": "approved"
            })
        );
    }

    #[test]
    fn hits_group_in_a_fixed_order_and_unknown_types_land_last() {
        let hits = vec![
            json!({"entity_type": "card", "id": "c1", "title": "Card one"}),
            json!({"entity_type": "mystery", "id": "x1", "title": "Odd"}),
            json!({"entity_type": "catalogue_entry", "id": "e1", "title": "Entry"}),
            json!({"entity_type": "governed_asset", "id": "r1", "kind": "requirement", "title": "REQ-1"}),
        ];
        let labels: Vec<&str> = grouped(&hits).into_iter().map(|(label, _)| label).collect();
        assert_eq!(
            labels,
            vec![
                "Governed assets",
                "Cards",
                "Catalogue entries",
                "Other results"
            ]
        );
    }

    #[test]
    fn only_a_requirement_and_a_card_have_record_routes() {
        assert_eq!(
            hit_route(&json!({"entity_type": "governed_asset", "id": "r1", "kind": "requirement"})),
            Some("/design/requirements/r1".to_string())
        );
        assert_eq!(
            hit_route(&json!({"entity_type": "governed_asset", "id": "a1", "kind": "adr"})),
            None
        );
        assert_eq!(
            hit_route(&json!({"entity_type": "card", "id": "c1"})),
            Some("/card/c1".to_string())
        );
        assert_eq!(
            hit_route(&json!({"entity_type": "catalogue_entry", "id": "cat1"})),
            None
        );
        assert_eq!(hit_route(&json!({"entity_type": "card", "id": " "})), None);
    }

    #[test]
    fn hit_titles_and_details_fall_back_plainly() {
        let hit = json!({
            "entity_type": "card",
            "id": "c1",
            "key": "WP-101",
            "title": "Delivery package",
            "kind": "work_package",
            "status": "in_progress",
            "snippet": "The work package story."
        });
        assert_eq!(hit_title(&hit), "Delivery package");
        assert_eq!(
            hit_detail(&hit),
            "WP-101 · work_package · in_progress · The work package story."
        );
        assert_eq!(hit_title(&json!({})), "Untitled result");
        assert_eq!(hit_detail(&json!({})), "");
    }
}
