//! Pure redesign logic: the prompt, the answer shape and its validation (#1725 P8/S11).
//!
//! `produce.redesign` asks the inference router to propose a typed redesign of a captured site.
//! The model writes the proposals; the conveyor owns their shape and their floor. Nothing here
//! touches the network, so the refusal rules are testable without a model.
//!
//! The change ids are the join key a later phase uses to apply the changes, so an empty or a
//! repeated id is refused before any change can be applied. [`validate`] returns the changes in
//! the order the model proposed them: that order is the application order.
//!
//! The action mirrors [`Answer`] for its wire schema rather than deriving `JsonSchema` here, so
//! this crate keeps its dependency set (no `schemars`).

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

/// One proposed change to the captured site.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Change {
    /// The stable id of the change (`c1`, `c2`, …), unique within the answer.
    pub id: String,
    /// The section of the captured document the change rewrites.
    pub section: String,
    /// What to change, in the imperative.
    pub instruction: String,
    /// Why the change serves the brief.
    pub rationale: String,
}

/// What the model answered.
///
/// Every field defaults, because a model that omits a key must reach [`validate`] as an empty
/// value — a deserialisation error would hide which field is missing.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answer {
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub changes: Vec<Change>,
}

/// Why a model answer is not usable as a redesign.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RedesignError {
    /// The model returned no title.
    #[error("the redesign has no title")]
    EmptyTitle,
    /// The model returned no summary.
    #[error("the redesign has no summary")]
    EmptySummary,
    /// The model proposed nothing, so there is no redesign.
    #[error("the redesign proposes no changes")]
    NoChanges,
    /// A change without an id cannot be joined to the change it applies.
    #[error("change {position} has no id")]
    EmptyChangeId { position: usize },
    /// Two changes sharing an id make the application order ambiguous.
    #[error("the change id {0:?} appears more than once")]
    DuplicateChangeId(String),
    /// A change with no section has nothing to rewrite.
    #[error("change {position} names no section")]
    EmptySection { position: usize },
    /// A change with no instruction has nothing to do.
    #[error("change {position} has no instruction")]
    EmptyInstruction { position: usize },
}

/// The system turn: the role, the exact JSON shape, and the rules the answer must keep.
pub fn system_prompt() -> &'static str {
    "You propose redesigns of captured web pages. Answer with a single JSON object and nothing \
     else: {\"title\": \"<the redesign's working title>\", \"summary\": \"<one paragraph saying \
     what changes and why>\", \"changes\": [{\"id\": \"c1\", \"section\": \"<the section of the \
     captured document the change rewrites>\", \"instruction\": \"<what to change, in the \
     imperative>\", \"rationale\": \"<why it serves the brief>\"}]}. Every change carries an id \
     that is unique within the answer (c1, c2, …), and the changes are listed in the order they \
     should be applied. Each change addresses one section. Do not add, drop or rename a key."
}

/// The user turn. Sent as JSON so a test stub can read the document and the brief without
/// guessing at prose.
pub fn user_prompt(document_text: &str, brief: &str, constraints: &[String]) -> String {
    serde_json::json!({
        "document": document_text,
        "brief": brief,
        "constraints": constraints,
    })
    .to_string()
}

/// Bind a model answer to the redesign's floor, or name what makes it unusable.
///
/// Whitespace is trimmed everywhere. The title and the summary are required, at least one change
/// is required, and every change needs a non-empty, unique id, a section and an instruction. The
/// returned changes keep the model's order — that order is the application order.
pub fn validate(answer: Answer) -> Result<Answer, RedesignError> {
    let title = answer.title.trim().to_string();
    if title.is_empty() {
        return Err(RedesignError::EmptyTitle);
    }
    let summary = answer.summary.trim().to_string();
    if summary.is_empty() {
        return Err(RedesignError::EmptySummary);
    }
    if answer.changes.is_empty() {
        return Err(RedesignError::NoChanges);
    }

    let mut seen = HashSet::with_capacity(answer.changes.len());
    let mut changes = Vec::with_capacity(answer.changes.len());
    for (index, change) in answer.changes.into_iter().enumerate() {
        let position = index + 1;
        let id = change.id.trim().to_string();
        if id.is_empty() {
            return Err(RedesignError::EmptyChangeId { position });
        }
        if !seen.insert(id.clone()) {
            return Err(RedesignError::DuplicateChangeId(id));
        }
        let section = change.section.trim().to_string();
        if section.is_empty() {
            return Err(RedesignError::EmptySection { position });
        }
        let instruction = change.instruction.trim().to_string();
        if instruction.is_empty() {
            return Err(RedesignError::EmptyInstruction { position });
        }
        changes.push(Change {
            id,
            section,
            instruction,
            rationale: change.rationale.trim().to_string(),
        });
    }

    Ok(Answer {
        title,
        summary,
        changes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn change(id: &str) -> Change {
        Change {
            id: id.to_owned(),
            section: "hero".to_owned(),
            instruction: "rewrite the headline".to_owned(),
            rationale: "reads faster".to_owned(),
        }
    }

    fn answer(changes: Vec<Change>) -> Answer {
        Answer {
            title: "Signup redesign".to_owned(),
            summary: "Simplifies the hero and the form.".to_owned(),
            changes,
        }
    }

    #[test]
    fn a_duplicate_change_id_is_refused() {
        let error = validate(answer(vec![change("c1"), change("c1")]))
            .expect_err("a repeated id cannot be applied");
        assert_eq!(error, RedesignError::DuplicateChangeId("c1".to_owned()));
    }

    #[test]
    fn an_answer_without_changes_is_refused() {
        let error = validate(answer(Vec::new())).expect_err("no changes is no redesign");
        assert_eq!(error, RedesignError::NoChanges);
    }

    #[test]
    fn an_empty_change_id_is_refused() {
        let error = validate(answer(vec![change("  ")]))
            .expect_err("an id is the join key and cannot be blank");
        assert_eq!(error, RedesignError::EmptyChangeId { position: 1 });
    }

    #[test]
    fn a_valid_answer_round_trips_and_keeps_its_order() {
        let original = answer(vec![change("c3"), change("c1"), change("c2")]);

        let json = serde_json::to_string(&original).expect("the answer serialises");
        let parsed: Answer = serde_json::from_str(&json).expect("the answer deserialises");
        assert_eq!(parsed, original);

        let validated = validate(parsed).expect("a complete answer is usable");
        let ids: Vec<&str> = validated
            .changes
            .iter()
            .map(|change| change.id.as_str())
            .collect();
        assert_eq!(ids, ["c3", "c1", "c2"]);
    }

    #[test]
    fn the_prompts_carry_the_shape_and_the_brief() {
        let system = system_prompt();
        assert!(system.contains("\"id\""));
        assert!(system.contains("\"changes\""));

        let user = user_prompt(
            "<html>a captured page</html>",
            "make the signup simpler",
            &["no new fonts".to_owned()],
        );
        let parsed: serde_json::Value = serde_json::from_str(&user).expect("the user turn is JSON");
        assert_eq!(parsed["document"], "<html>a captured page</html>");
        assert_eq!(parsed["brief"], "make the signup simpler");
        assert_eq!(parsed["constraints"][0], "no new fonts");
    }
}
