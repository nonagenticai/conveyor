//! R7 of the research capability (`docs/plans/research-capability/README.md` §4.3 item 10;
//! tracking issue #3423): the pre-ADR regulatory-model denylist.
//!
//! The canonical regulatory model — `research_normative_work`, `research_normative_edition`,
//! `research_recommendation`, `research_regulatory_provision`, `research_regulatory_effect` and
//! `research_mapping` — is **design only** until the regulatory ADR is accepted by the
//! architecture owner and a seated legal-governance owner. No table, migration, action, event or
//! profile activation carries those identifiers before then.
//!
//! While the gate is closed, this module is the refusal: [`find_denied_identifier`] walks a JSON
//! request or profile definition and names the first denied identifier it finds as an object key
//! or as a token-bounded word in a string value. The action layer runs it on **every** research
//! action's input (`research_deny_guard` in `crates/actions/src/research.rs`, emitted for every
//! `research.*` action by `crates/actions-derive`), and the contract test in
//! `crates/store/tests/research_legal.rs` scans the migrations, the action registry and the data
//! architecture catalogue so a denied identifier cannot appear as a schema name either.
//!
//! Ordinary legal sources (statutes, regulations, guidelines) remain capturable as
//! `research_source` + `document` + `research_evidence` — this denylist names the canonical
//! regulatory entities, never ordinary legal content.

use serde_json::Value;

/// The six identifiers of the canonical regulatory model that stay design-only until the
/// regulatory ADR is accepted by the architecture owner and a seated legal-governance owner.
pub const REGULATORY_DENYLIST: [&str; 6] = [
    "research_normative_work",
    "research_normative_edition",
    "research_recommendation",
    "research_regulatory_provision",
    "research_regulatory_effect",
    "research_mapping",
];

/// The first denied identifier found in one request or definition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeniedIdentifier {
    /// The denied identifier from [`REGULATORY_DENYLIST`].
    pub token: &'static str,
    /// Where it was found (`$` for the root, `$.meta.key` for nested keys/values).
    pub path: String,
}

impl std::fmt::Display for DeniedIdentifier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} is reserved for the gated regulatory model (found at {})",
            self.token, self.path
        )
    }
}

/// Normalise a candidate: lowercase and treat `-` as `_`, so `research-mapping` reads the same
/// as `research_mapping`.
fn normalise(value: &str) -> String {
    value.to_ascii_lowercase().replace('-', "_")
}

/// Whether `haystack` contains `token` at a boundary that is not a letter or digit on either
/// side (so `research_mapping_v2` matches, `xresearch_mapping` and `research_mappings` do not).
fn contains_token(haystack: &str, token: &str) -> bool {
    for (start, _) in haystack.match_indices(token) {
        let end = start + token.len();
        let before_ok = start == 0
            || !haystack[..start]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_ascii_alphanumeric());
        let after_ok = end == haystack.len()
            || !haystack[end..]
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_alphanumeric());
        if before_ok && after_ok {
            return true;
        }
    }
    false
}

/// The denied identifier `candidate` names, if any.
pub fn denied_identifier_in(candidate: &str) -> Option<&'static str> {
    let normalised = normalise(candidate);
    REGULATORY_DENYLIST
        .iter()
        .copied()
        .find(|token| contains_token(&normalised, token))
}

fn walk(value: &Value, path: &str, found: &mut Option<DeniedIdentifier>) {
    if found.is_some() {
        return;
    }
    match value {
        Value::Object(map) => {
            for (key, child) in map {
                if found.is_some() {
                    return;
                }
                let child_path = format!("{path}.{key}");
                if let Some(token) = denied_identifier_in(key) {
                    *found = Some(DeniedIdentifier {
                        token,
                        path: child_path,
                    });
                    return;
                }
                walk(child, &child_path, found);
            }
        }
        Value::Array(items) => {
            for (index, child) in items.iter().enumerate() {
                if found.is_some() {
                    return;
                }
                let child_path = format!("{path}[{index}]");
                walk(child, &child_path, found);
            }
        }
        Value::String(text) => {
            if let Some(token) = denied_identifier_in(text) {
                *found = Some(DeniedIdentifier {
                    token,
                    path: path.to_owned(),
                });
            }
        }
        _ => {}
    }
}

/// The first denied identifier in `value` (object keys and string values), if any.
pub fn find_denied_identifier(value: &Value) -> Option<DeniedIdentifier> {
    let mut found = None;
    walk(value, "$", &mut found);
    found
}

/// Refuse `value` when it names a denied identifier anywhere in its keys or string values.
pub fn ensure_no_denied_identifier(value: &Value) -> Result<(), DeniedIdentifier> {
    match find_denied_identifier(value) {
        Some(denied) => Err(denied),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn matches_at_token_boundaries() {
        assert_eq!(
            denied_identifier_in("research_normative_work"),
            Some("research_normative_work")
        );
        assert_eq!(
            denied_identifier_in("Research-Normative-Work"),
            Some("research_normative_work")
        );
        assert_eq!(
            denied_identifier_in("research_mapping_v2"),
            Some("research_mapping")
        );
        assert_eq!(denied_identifier_in("xresearch_mapping"), None);
        assert_eq!(denied_identifier_in("research_mappings"), None);
        assert_eq!(denied_identifier_in("research_claim"), None);
    }

    #[test]
    fn finds_tokens_in_keys_and_strings() {
        let clean = json!({"statement": "regulation 2024/1 applies", "meta": {"x": 1}});
        assert!(ensure_no_denied_identifier(&clean).is_ok());
        let in_key = json!({"meta": {"research_mapping": {}}});
        let denied = ensure_no_denied_identifier(&in_key).expect_err("denied");
        assert_eq!(denied.token, "research_mapping");
        assert_eq!(denied.path, "$.meta.research_mapping");
        let in_array = json!({"items": ["ok", "a research_regulatory_effect row"]});
        let denied = ensure_no_denied_identifier(&in_array).expect_err("denied");
        assert_eq!(denied.token, "research_regulatory_effect");
        assert_eq!(denied.path, "$.items[1]");
    }
}
