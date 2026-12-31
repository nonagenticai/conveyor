//! Who owns which `project.meta` key.
//!
//! The gates that start and close a project read their facts from `project.meta`. This is the one
//! list of the keys a general write must not touch: `projects.update`, `projects.programme_meta`
//! and `projects.clone` all follow it, so a new protected key is added here and nowhere else.

use serde_json::{Map, Value};

/// The process that writes a protected key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MetaOwner {
    /// The programme: the seed and `projects.programme_meta`.
    Programme,
    /// The start lifecycle: `projects.start` and `projects.execute` (#2609).
    Start,
    /// The closure lifecycle: `projects.close`, `pm.close` and `projects.reopen`.
    Closure,
}

impl MetaOwner {
    /// The word a refusal uses: `programme`, `start` or `closure`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Programme => "programme",
            Self::Start => "start",
            Self::Closure => "closure",
        }
    }
}

/// When the project was last reopened, as `projects.reopen` records it.
pub const REOPENED_AT: &str = "reopened_at";

/// The two lists of outputs a project declares. The closure gate requires each named output.
pub const OUTPUT_DECLARATIONS: [&str; 2] = ["expected_outputs", "closure_outputs"];

const PROTECTED: [(&str, MetaOwner); 26] = [
    ("tranche", MetaOwner::Programme),
    ("adm_phase", MetaOwner::Programme),
    // Selects the ADM track, and with it the artefacts a closure requires.
    ("adm_profile", MetaOwner::Programme),
    // Retired (0138): the programme stage is the `project.programme_stage` column. It stays listed
    // so a general edit cannot resurrect the key after the migration removed it.
    ("plateau", MetaOwner::Programme),
    ("expected_outputs", MetaOwner::Programme),
    ("closure_outputs", MetaOwner::Programme),
    ("output_class", MetaOwner::Programme),
    ("track", MetaOwner::Programme),
    ("measured_status", MetaOwner::Programme),
    ("depends_on", MetaOwner::Programme),
    ("plan", MetaOwner::Programme),
    ("plan_status", MetaOwner::Programme),
    ("status_source", MetaOwner::Programme),
    // The retrospective's verdict, which `projects.reopen` and the closure gate read.
    ("viability", MetaOwner::Programme),
    ("start_state", MetaOwner::Start),
    ("start_reason", MetaOwner::Start),
    ("start_detail", MetaOwner::Start),
    // When an unattended pass last tried to start the project; orders the next pass.
    ("start_attempted_at", MetaOwner::Start),
    ("start_card_id", MetaOwner::Start),
    ("start_run_id", MetaOwner::Start),
    ("close_reason", MetaOwner::Closure),
    ("reopen_reason", MetaOwner::Closure),
    ("reopen_decision_ref", MetaOwner::Closure),
    ("reopen_cost", MetaOwner::Closure),
    ("reopen_scope", MetaOwner::Closure),
    (REOPENED_AT, MetaOwner::Closure),
];

/// The programme's verdicts about one project's own work; they say nothing about a copy of it.
const VERDICTS: [&str; 2] = ["measured_status", "viability"];

/// The owner of a protected key, or `None` for a key any project edit may write.
pub fn owner(key: &str) -> Option<MetaOwner> {
    PROTECTED
        .iter()
        .find(|(name, _)| *name == key)
        .map(|(_, owner)| *owner)
}

/// The first key of `patch` that is protected and not owned by `writer`, with its owner.
pub fn foreign_key(
    patch: &Map<String, Value>,
    writer: Option<MetaOwner>,
) -> Option<(&str, MetaOwner)> {
    patch.keys().find_map(|key| {
        owner(key)
            .filter(|owner| Some(*owner) != writer)
            .map(|owner| (key.as_str(), owner))
    })
}

/// The keys a copy of a project starts without: its source's start, closure and verdicts.
pub fn not_copied() -> Vec<&'static str> {
    PROTECTED
        .iter()
        .filter(|(key, owner)| *owner != MetaOwner::Programme || VERDICTS.contains(key))
        .map(|(key, _)| *key)
        .collect()
}

/// `true` when an output declaration can be read as one: `null` (nothing declared) or a list of
/// non-blank names.
pub fn is_output_declaration(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::Array(items) => items
            .iter()
            .all(|item| item.as_str().is_some_and(|name| !name.trim().is_empty())),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn every_protected_key_is_listed_once() {
        for (index, (key, _)) in PROTECTED.iter().enumerate() {
            assert!(
                PROTECTED[index + 1..].iter().all(|(other, _)| other != key),
                "{key} is listed twice"
            );
        }
    }

    #[test]
    fn a_writer_may_only_touch_its_own_keys() {
        let patch = json!({"note": 1, "tranche": 1});
        let patch = patch.as_object().expect("an object");
        assert_eq!(
            foreign_key(patch, None),
            Some(("tranche", MetaOwner::Programme))
        );
        assert_eq!(foreign_key(patch, Some(MetaOwner::Programme)), None);
        assert_eq!(
            foreign_key(patch, Some(MetaOwner::Closure)),
            Some(("tranche", MetaOwner::Programme))
        );
    }

    #[test]
    fn a_copy_keeps_the_programme_plan_but_not_the_verdicts() {
        let dropped = not_copied();
        for key in ["start_card_id", REOPENED_AT, "close_reason", "viability"] {
            assert!(dropped.contains(&key), "{key}");
        }
        for key in ["tranche", "track", "adm_profile", "closure_outputs"] {
            assert!(!dropped.contains(&key), "{key}");
        }
    }

    #[test]
    fn an_output_declaration_is_a_list_of_names() {
        for value in [json!(null), json!([]), json!(["evidence"])] {
            assert!(is_output_declaration(&value), "{value}");
        }
        for value in [json!("evidence"), json!({}), json!([1]), json!([" "])] {
            assert!(!is_output_declaration(&value), "{value}");
        }
    }
}
