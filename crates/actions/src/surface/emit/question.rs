#![forbid(unsafe_code)]
//! The `question` surface: a prompt and the answer fields the user fills in.
//!
//! Each field is a TextField bound to `/{key}`; the answer button resolves every field at
//! click time into its action context. When the question is an approval clarification the
//! answer button's context also carries the approval id as a literal string (never a binding),
//! so the server can dispatch the answer to exactly the approval the surface showed. Field keys
//! must be non-blank and unique; an input that breaks that is refused (`None` with a warning)
//! because a blank key binds the root model and duplicate keys overwrite one another. Declared
//! event: `answer`.

use std::collections::HashSet;

use serde_json::Value;

use crate::surface::catalog::{self, TEXT_BODY, TEXT_CAPTION};

/// One answer field of a question surface.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestionField {
    /// Data-model key and action-context key (e.g. `answer` or `scope`).
    pub key: String,
    /// Label shown beside the input.
    pub label: String,
    /// Optional placeholder.
    pub placeholder: Option<String>,
    /// Whether the field accepts long multi-line text.
    pub multiline: bool,
}

/// Typed input for the question surface.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QuestionInput {
    /// The question prompt shown at the top.
    pub prompt: String,
    /// Optional supporting context shown below the prompt.
    pub context: Option<String>,
    /// The answer fields, in order. Without one the surface declares no `answer` event.
    pub fields: Vec<QuestionField>,
    /// The approval the answer decides, when this question is an approval clarification. It is
    /// carried in the answer button's action context as a literal string.
    pub approval_id: Option<String>,
}

fn pointer(key: &str) -> String {
    format!("/{}", key.replace('~', "~0").replace('/', "~1"))
}

fn valid_keys(fields: &[QuestionField]) -> bool {
    let mut seen: HashSet<&str> = HashSet::with_capacity(fields.len());
    fields
        .iter()
        .all(|field| !field.key.trim().is_empty() && seen.insert(field.key.as_str()))
}

/// Emit the question surface for `surface_id`, or `None` when the input is unusable or the
/// document does not validate.
pub fn emit(surface_id: &str, input: &QuestionInput) -> Option<Value> {
    if !valid_keys(&input.fields) {
        tracing::warn!(
            surface_kind = "question",
            surface_id,
            "dropping a question surface with a blank or duplicate field key"
        );
        return None;
    }
    let mut components: Vec<Value> = vec![catalog::card("root", "col")];
    let mut children: Vec<String> = Vec::new();

    components.push(catalog::text_with_variant(
        "prompt",
        input.prompt.as_str(),
        TEXT_BODY,
    ));
    children.push("prompt".to_owned());

    if let Some(context) = &input.context {
        components.push(catalog::text_with_variant(
            "context",
            context.as_str(),
            TEXT_CAPTION,
        ));
        children.push("context".to_owned());
    }

    let mut data_entries: Vec<(&str, Value)> = Vec::new();
    let mut answer_context: Vec<(&str, Value)> = Vec::new();
    for (index, field) in input.fields.iter().enumerate() {
        let field_id = format!("field-{index}");
        let binding = catalog::path(&pointer(&field.key));
        let component = if field.multiline {
            catalog::text_field_with_variant(
                &field_id,
                field.label.as_str(),
                binding.clone(),
                field.placeholder.as_deref(),
                "longText",
            )
        } else {
            catalog::text_field(
                &field_id,
                field.label.as_str(),
                binding.clone(),
                field.placeholder.as_deref(),
            )
        };
        components.push(component);
        children.push(field_id);
        data_entries.push((field.key.as_str(), Value::from("")));
        answer_context.push((field.key.as_str(), binding));
    }
    if let Some(approval_id) = input
        .approval_id
        .as_deref()
        .map(str::trim)
        .filter(|id| !id.is_empty())
    {
        answer_context.push(("approval_id", Value::from(approval_id)));
    }

    if !input.fields.is_empty() {
        super::action_button(
            &mut components,
            "answer",
            "Answer",
            "answer",
            catalog::context(&answer_context),
        );
        children.push("answer".to_owned());
    }

    components.push(catalog::column("col", &children));
    let data = catalog::data_model(&data_entries);
    super::finish("question", surface_id, components, data)
}
