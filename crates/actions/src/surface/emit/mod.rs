#![forbid(unsafe_code)]
//! Deterministic A2UI surfaces for the eight conversation surface kinds.
//!
//! Each submodule converts typed rows — never SQL, never a clock, never a model's markup —
//! into one complete `createSurface` document. An emitter never fails a turn: when the built
//! document does not pass [`crate::surface::validate`] it logs a `tracing::warn!` naming the
//! kind and returns `None`, mirroring care-bus `a2ui.rs` (*a UI bug must never fail a reply*).
//!
//! Every document is emitted in the canonical English locale (`en`, `ltr`) with metadata
//! `{locale, direction}`. Each submodule documents the button events it declares; those are
//! the natural action names the server-side surface action map expects:
//!
//! | kind | declared events |
//! |---|---|
//! | `intake` | `submit` |
//! | `question` | `answer` (context carries `approval_id` when the question is an approval clarification) |
//! | `definition` | `feedback`, `approve`, `reject`, `open` (per non-empty asset URL) |
//! | `meeting` | `open` (when a meeting id is present) |
//! | `approval` | `approve`, `reject` |
//! | `outputs` | `open` (per non-empty deliverable URL) |
//! | `progress` | `open` (when a non-empty open URL is present) |
//! | `agent_roster` | `open` (per position) |
//!
//! An empty URL string is treated the same as `None` by the URL-bearing kinds so a surface
//! with an unset link is emitted rather than dropped. A `question` input with a blank or
//! duplicate field key is refused (`None` with a warning).

pub mod agent_roster;
pub mod approval;
pub mod definition;
pub mod intake;
pub mod meeting;
pub mod outputs;
pub mod progress;
pub mod question;

use serde_json::Value;

use crate::surface::catalog::{self, Direction};
use crate::surface::validate::validate;

/// The locale every emitted surface declares.
pub const DEFAULT_LOCALE: &str = "en";

/// Validate one emitted A2UI document and return it only when it validates.
///
/// A validation failure is logged with the kind, surface id and error and returns `None`: an
/// invalid document is dropped, never pushed and never able to fail a turn. Every emitted
/// document kind (`createSurface`, `updateComponents`, `updateDataModel`) goes through this
/// one gate, so the caps in [`crate::surface::validate`] hold at emission time.
pub fn finish_document(kind: &'static str, surface_id: &str, document: Value) -> Option<Value> {
    match validate(&document) {
        Ok(()) => Some(document),
        Err(error) => {
            tracing::warn!(
                surface_kind = kind,
                surface_id,
                %error,
                "dropping an invalid A2UI surface"
            );
            None
        }
    }
}

/// Build the `createSurface` document and return it only when it validates.
///
/// A validation failure is logged with the kind, surface id and error and returns `None`: an
/// invalid surface is dropped, never pushed and never able to fail a turn.
pub(crate) fn finish(
    kind: &'static str,
    surface_id: &str,
    components: Vec<Value>,
    data_model: Value,
) -> Option<Value> {
    let direction = Direction::for_locale(DEFAULT_LOCALE);
    let document = catalog::create_surface(
        surface_id,
        DEFAULT_LOCALE,
        direction,
        components,
        data_model,
    );
    finish_document(kind, surface_id, document)
}

/// Append a Button and its Text label; the label component id is `<id>-label`.
pub(crate) fn action_button(
    components: &mut Vec<Value>,
    id: &str,
    label: &str,
    event: &str,
    context: Value,
) {
    let label_id = format!("{id}-label");
    components.push(catalog::text(&label_id, label));
    components.push(catalog::button(id, &label_id, event, context));
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    fn declared_events(document: &Value) -> BTreeSet<String> {
        let mut events = BTreeSet::new();
        if let Some(components) = document["createSurface"]["components"].as_array() {
            for component in components {
                if component["component"].as_str() == Some("Button")
                    && let Some(name) = component["action"]["event"]["name"].as_str()
                {
                    events.insert(name.to_owned());
                }
            }
        }
        events
    }

    fn events(names: &[&str]) -> BTreeSet<String> {
        names.iter().map(|name| (*name).to_owned()).collect()
    }

    #[test]
    fn intake_surface_is_valid_and_declares_submit() {
        let input = intake::IntakeInput {
            objective: "Launch the customer portal".to_owned(),
            size_estimate: Some("m".to_owned()),
            complexity: Some("moderate".to_owned()),
            autonomy: Some("approval".to_owned()),
            outputs: vec!["Business case".to_owned(), "Delivery plan".to_owned()],
            stage: "clarifying".to_owned(),
        };
        let document = intake::emit("surface-intake-1", &input).expect("valid intake surface");
        assert_eq!(validate(&document), Ok(()));
        assert_eq!(document["createSurface"]["surfaceId"], "surface-intake-1");
        assert_eq!(declared_events(&document), events(&["submit"]));

        let empty = intake::emit("surface-intake-empty", &intake::IntakeInput::default())
            .expect("valid empty intake surface");
        assert_eq!(validate(&empty), Ok(()));
    }

    #[test]
    fn question_surface_is_valid_and_declares_answer() {
        let input = question::QuestionInput {
            prompt: "What is the deadline?".to_owned(),
            context: Some("The meeting needs a target date.".to_owned()),
            fields: vec![
                question::QuestionField {
                    key: "deadline".to_owned(),
                    label: "Deadline".to_owned(),
                    placeholder: Some("YYYY-MM-DD".to_owned()),
                    multiline: false,
                },
                question::QuestionField {
                    key: "details".to_owned(),
                    label: "Details".to_owned(),
                    placeholder: None,
                    multiline: true,
                },
            ],
            approval_id: Some("approval-1".to_owned()),
        };
        let document =
            question::emit("surface-question-1", &input).expect("valid question surface");
        assert_eq!(validate(&document), Ok(()));
        assert_eq!(declared_events(&document), events(&["answer"]));
        let answer_button = document["createSurface"]["components"]
            .as_array()
            .expect("components")
            .iter()
            .find(|component| component["id"] == "answer")
            .expect("answer button");
        assert_eq!(
            answer_button["action"]["event"]["context"]["approval_id"], "approval-1",
            "the answer context carries the approval id as a literal string: {answer_button}"
        );
        assert_eq!(
            answer_button["action"]["event"]["context"]["deadline"],
            serde_json::json!({"@path": "/deadline"}),
            "field values stay @path bindings: {answer_button}"
        );

        let empty_key = question::QuestionInput {
            prompt: "Why?".to_owned(),
            context: None,
            fields: vec![question::QuestionField {
                key: String::new(),
                label: "Answer".to_owned(),
                placeholder: None,
                multiline: false,
            }],
            approval_id: None,
        };
        assert!(question::emit("surface-question-empty-key", &empty_key).is_none());

        let duplicate_keys = question::QuestionInput {
            prompt: "Why?".to_owned(),
            context: None,
            fields: vec![
                question::QuestionField {
                    key: "answer".to_owned(),
                    label: "First".to_owned(),
                    placeholder: None,
                    multiline: false,
                },
                question::QuestionField {
                    key: "answer".to_owned(),
                    label: "Second".to_owned(),
                    placeholder: None,
                    multiline: false,
                },
            ],
            approval_id: None,
        };
        assert!(question::emit("surface-question-duplicate-key", &duplicate_keys).is_none());
    }

    #[test]
    fn definition_surface_is_valid_and_declares_its_events() {
        let input = definition::DefinitionInput {
            title: "Customer portal definition".to_owned(),
            summary: Some("A portal for account self-service.".to_owned()),
            sections: vec![definition::DefinitionSection {
                title: "Objectives".to_owned(),
                body: "Reduce support volume by a quarter.".to_owned(),
            }],
            assets: vec![definition::DefinitionAsset {
                title: "Project brief".to_owned(),
                kind: "project_brief".to_owned(),
                status: "draft".to_owned(),
                url: Some("/documents/brief".to_owned()),
            }],
            wbs_summary: Some("Three phases, twelve work packages.".to_owned()),
            outputs: vec![definition::DefinitionOutput {
                title: "Business case".to_owned(),
                note: Some("Approved by the board.".to_owned()),
            }],
            approval_id: Some("approval-1".to_owned()),
        };
        let document =
            definition::emit("surface-definition-1", &input).expect("valid definition surface");
        assert_eq!(validate(&document), Ok(()));
        assert_eq!(
            declared_events(&document),
            events(&["approve", "feedback", "open", "reject"])
        );

        let bare = definition::emit(
            "surface-definition-empty",
            &definition::DefinitionInput::default(),
        )
        .expect("valid empty definition surface");
        assert_eq!(validate(&bare), Ok(()));

        let empty_url = definition::DefinitionInput {
            title: "Definition".to_owned(),
            assets: vec![definition::DefinitionAsset {
                title: "Brief".to_owned(),
                kind: "project_brief".to_owned(),
                status: "draft".to_owned(),
                url: Some(String::new()),
            }],
            ..definition::DefinitionInput::default()
        };
        let document = definition::emit("surface-definition-empty-url", &empty_url)
            .expect("valid definition surface with an empty asset URL");
        assert_eq!(validate(&document), Ok(()));
        assert_eq!(
            declared_events(&document),
            events(&["approve", "feedback", "reject"])
        );
    }

    #[test]
    fn meeting_surface_is_valid_and_declares_open() {
        let input = meeting::MeetingInput {
            title: "Definition meeting".to_owned(),
            status: "open".to_owned(),
            meeting_id: Some("meeting-1".to_owned()),
            agenda: vec![meeting::AgendaItem {
                title: "Approve the definition".to_owned(),
                status: "open".to_owned(),
                resolution: Some("Awaiting the approval.".to_owned()),
            }],
            positions: vec![meeting::MeetingPosition {
                attendee: "Solution Architect".to_owned(),
                stance: "support".to_owned(),
                note: Some("One open risk.".to_owned()),
            }],
        };
        let document = meeting::emit("surface-meeting-1", &input).expect("valid meeting surface");
        assert_eq!(validate(&document), Ok(()));
        assert_eq!(declared_events(&document), events(&["open"]));

        let without_id = meeting::MeetingInput {
            meeting_id: None,
            ..input
        };
        let bare = meeting::emit("surface-meeting-2", &without_id).expect("valid meeting surface");
        assert_eq!(validate(&bare), Ok(()));
        assert_eq!(declared_events(&bare), events(&[]));
    }

    #[test]
    fn approval_surface_is_valid_and_declares_approve_and_reject() {
        let input = approval::ApprovalInput {
            subject: "Customer portal definition".to_owned(),
            kind: "project_request.definition".to_owned(),
            required_decision: "Approve the definition to start delivery.".to_owned(),
            detail: Some("The brief and WBS are attached.".to_owned()),
            approval_id: Some("approval-1".to_owned()),
            refusal: None,
        };
        let document =
            approval::emit("surface-approval-1", &input).expect("valid approval surface");
        assert_eq!(validate(&document), Ok(()));
        assert_eq!(declared_events(&document), events(&["approve", "reject"]));

        let refused = approval::ApprovalInput {
            refusal: Some("It cannot be decided here.".to_owned()),
            ..input
        };
        let document = approval::emit("surface-approval-2", &refused).expect("valid surface");
        assert_eq!(validate(&document), Ok(()));
        assert_eq!(declared_events(&document), events(&[]));
        assert!(
            document.to_string().contains("It cannot be decided here."),
            "the surface says why: {document}"
        );
    }

    #[test]
    fn outputs_surface_is_valid_and_declares_open() {
        let input = outputs::OutputsInput {
            title: "Deliverables".to_owned(),
            deliverables: vec![
                outputs::Deliverable {
                    title: "Business case".to_owned(),
                    kind: Some("document".to_owned()),
                    status: "delivered".to_owned(),
                    note: Some("Ready for review.".to_owned()),
                    url: Some("https://example.com/deliverables/business-case".to_owned()),
                },
                outputs::Deliverable {
                    title: "Delivery plan".to_owned(),
                    kind: None,
                    status: "expected".to_owned(),
                    note: None,
                    url: None,
                },
            ],
        };
        let document = outputs::emit("surface-outputs-1", &input).expect("valid outputs surface");
        assert_eq!(validate(&document), Ok(()));
        assert_eq!(declared_events(&document), events(&["open"]));

        let empty_url = outputs::OutputsInput {
            title: "Deliverables".to_owned(),
            deliverables: vec![outputs::Deliverable {
                title: "Business case".to_owned(),
                kind: None,
                status: "expected".to_owned(),
                note: None,
                url: Some(String::new()),
            }],
        };
        let document = outputs::emit("surface-outputs-empty-url", &empty_url)
            .expect("valid outputs surface with an empty URL");
        assert_eq!(validate(&document), Ok(()));
        assert_eq!(declared_events(&document), events(&[]));
    }

    #[test]
    fn progress_surface_is_valid_and_declares_open() {
        let input = progress::ProgressInput {
            title: "Delivery progress".to_owned(),
            items: vec![progress::ProgressItem {
                title: "Draft the brief".to_owned(),
                status: "in_progress".to_owned(),
                detail: Some("Owning seat: Business Analyst".to_owned()),
            }],
            open_url: Some("/projects/project-1".to_owned()),
        };
        let document =
            progress::emit("surface-progress-1", &input).expect("valid progress surface");
        assert_eq!(validate(&document), Ok(()));
        assert_eq!(declared_events(&document), events(&["open"]));

        let bare_input = progress::ProgressInput {
            open_url: None,
            ..input
        };
        let bare =
            progress::emit("surface-progress-2", &bare_input).expect("valid progress surface");
        assert_eq!(validate(&bare), Ok(()));
        assert_eq!(declared_events(&bare), events(&[]));

        let empty_url = progress::ProgressInput {
            title: "Delivery progress".to_owned(),
            items: Vec::new(),
            open_url: Some(String::new()),
        };
        let document = progress::emit("surface-progress-empty-url", &empty_url)
            .expect("valid progress surface with an empty open URL");
        assert_eq!(validate(&document), Ok(()));
        assert_eq!(declared_events(&document), events(&[]));
    }

    #[test]
    fn agent_roster_surface_is_valid_and_declares_open() {
        let input = agent_roster::AgentRosterInput {
            title: "Agents".to_owned(),
            positions: vec![agent_roster::RosterPosition {
                position_id: "position-1".to_owned(),
                title: "Programme Manager".to_owned(),
                job_key: Some("programme_manager".to_owned()),
                scope: Some("Customer portal".to_owned()),
            }],
        };
        let document =
            agent_roster::emit("surface-roster-1", &input).expect("valid roster surface");
        assert_eq!(validate(&document), Ok(()));
        assert_eq!(declared_events(&document), events(&["open"]));
    }

    #[test]
    fn an_invalid_emit_returns_none() {
        assert!(intake::emit("", &intake::IntakeInput::default()).is_none());
        assert!(question::emit("", &question::QuestionInput::default()).is_none());
        assert!(meeting::emit("", &meeting::MeetingInput::default()).is_none());
        assert!(approval::emit("", &approval::ApprovalInput::default()).is_none());
        assert!(definition::emit("", &definition::DefinitionInput::default()).is_none());
        assert!(outputs::emit("", &outputs::OutputsInput::default()).is_none());
        assert!(progress::emit("", &progress::ProgressInput::default()).is_none());
        assert!(agent_roster::emit("", &agent_roster::AgentRosterInput::default()).is_none());

        let bad_outputs = outputs::OutputsInput {
            title: "Deliverables".to_owned(),
            deliverables: vec![outputs::Deliverable {
                title: "Bad link".to_owned(),
                kind: None,
                status: "expected".to_owned(),
                note: None,
                url: Some("javascript:alert(1)".to_owned()),
            }],
        };
        assert!(outputs::emit("surface-outputs-bad", &bad_outputs).is_none());

        let bad_progress = progress::ProgressInput {
            title: "Progress".to_owned(),
            items: Vec::new(),
            open_url: Some("//evil.example/board".to_owned()),
        };
        assert!(progress::emit("surface-progress-bad", &bad_progress).is_none());

        let bad_definition = definition::DefinitionInput {
            title: "Definition".to_owned(),
            assets: vec![definition::DefinitionAsset {
                title: "Brief".to_owned(),
                kind: "project_brief".to_owned(),
                status: "draft".to_owned(),
                url: Some("javascript:alert(1)".to_owned()),
            }],
            ..definition::DefinitionInput::default()
        };
        assert!(definition::emit("surface-definition-bad", &bad_definition).is_none());
    }
}
