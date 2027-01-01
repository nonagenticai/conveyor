#![forbid(unsafe_code)]
//! The `approval` surface: one approval's subject, kind and required decision.
//!
//! Declared events: `approve` and `reject`; the action context carries the approval id (when
//! known) and the approval kind. An approval that may not be decided declares neither; the reason
//! stands in the place of the decision.

use serde_json::Value;

use crate::surface::catalog::{self, TEXT_BODY, TEXT_CAPTION};

/// Typed input for the approval surface.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ApprovalInput {
    /// The approval subject line.
    pub subject: String,
    /// The approval kind (e.g. `project_request.definition`, `project_request.clarify`).
    pub kind: String,
    /// The decision the approver is asked to take.
    pub required_decision: String,
    /// Optional supporting detail or evidence summary.
    pub detail: Option<String>,
    /// Optional approval row id carried in the action context.
    pub approval_id: Option<String>,
    /// Why the approval may not be decided, when it may not.
    pub refusal: Option<String>,
}

/// Emit the approval surface for `surface_id`, or `None` when the document does not validate.
pub fn emit(surface_id: &str, input: &ApprovalInput) -> Option<Value> {
    let mut components: Vec<Value> = vec![catalog::card("root", "col")];
    let mut children: Vec<String> = Vec::new();

    components.push(catalog::text_with_variant(
        "subject",
        input.subject.as_str(),
        TEXT_BODY,
    ));
    children.push("subject".to_owned());

    components.push(catalog::text_with_variant(
        "kind",
        format!("Approval kind: {}", input.kind),
        TEXT_CAPTION,
    ));
    children.push("kind".to_owned());

    components.push(catalog::text_with_variant(
        "decision",
        input
            .refusal
            .as_deref()
            .unwrap_or(input.required_decision.as_str()),
        TEXT_BODY,
    ));
    children.push("decision".to_owned());

    if let Some(detail) = &input.detail {
        components.push(catalog::text_with_variant(
            "detail",
            detail.as_str(),
            TEXT_CAPTION,
        ));
        children.push("detail".to_owned());
    }

    if input.refusal.is_none() {
        let mut decision_context: Vec<(&str, Value)> =
            vec![("kind", Value::from(input.kind.as_str()))];
        if let Some(approval_id) = &input.approval_id {
            decision_context.push(("approval_id", Value::from(approval_id.as_str())));
        }

        super::action_button(
            &mut components,
            "approve",
            "Approve",
            "approve",
            catalog::context(&decision_context),
        );
        children.push("approve".to_owned());

        super::action_button(
            &mut components,
            "reject",
            "Reject",
            "reject",
            catalog::context(&decision_context),
        );
        children.push("reject".to_owned());
    }

    components.push(catalog::column("col", &children));
    super::finish("approval", surface_id, components, catalog::data_model(&[]))
}
