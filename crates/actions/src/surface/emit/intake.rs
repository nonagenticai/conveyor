#![forbid(unsafe_code)]
//! The `intake` surface: the request conversation's objective, estimate and outputs form.
//!
//! Bound fields: `/objective` (TextField), `/size_estimate`, `/complexity`, `/autonomy`
//! (ChoicePickers over the contract vocabularies) and `/outputs` (a List of CheckBoxes over
//! `{name, selected}` rows). Declared event: `submit`.

use serde_json::Value;

use crate::surface::catalog::{self, ChoiceOption, ChoiceVariant, TEXT_BODY, TEXT_CAPTION};

/// The size-estimate vocabulary (`xs | s | m | l | xl`).
pub const SIZE_ESTIMATES: [(&str, &str); 5] = [
    ("xs", "XS"),
    ("s", "S"),
    ("m", "M"),
    ("l", "L"),
    ("xl", "XL"),
];

/// The complexity vocabulary (`low | moderate | high | unknown`).
pub const COMPLEXITIES: [(&str, &str); 4] = [
    ("low", "Low"),
    ("moderate", "Moderate"),
    ("high", "High"),
    ("unknown", "Unknown"),
];

/// The autonomy vocabulary (`off | assist | approval | automatic`).
pub const AUTONOMIES: [(&str, &str); 4] = [
    ("off", "Off — drafts and proposals only"),
    ("assist", "Assist — write effects become proposals"),
    ("approval", "Approval — approvals required"),
    ("automatic", "Automatic — proceed within grants"),
];

/// Typed input for the intake surface (from the `project_request` row).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IntakeInput {
    /// The request objective (`project_request.objective`).
    pub objective: String,
    /// One of [`SIZE_ESTIMATES`], or `None` until set.
    pub size_estimate: Option<String>,
    /// One of [`COMPLEXITIES`], or `None` while unknown.
    pub complexity: Option<String>,
    /// One of [`AUTONOMIES`], or `None` until chosen.
    pub autonomy: Option<String>,
    /// The intermediate outputs requested so far.
    pub outputs: Vec<String>,
    /// One of `opened | clarifying | scoping | proposed | accepted | declined`.
    pub stage: String,
}

fn options(table: &[(&str, &str)]) -> Vec<ChoiceOption> {
    table
        .iter()
        .map(|(value, label)| catalog::choice_option(*label, *value))
        .collect()
}

fn selection(value: Option<&str>) -> Value {
    match value {
        Some(value) if !value.is_empty() => Value::Array(vec![Value::from(value)]),
        _ => Value::Array(Vec::new()),
    }
}

/// Emit the intake surface for `surface_id`, or `None` when the document does not validate.
pub fn emit(surface_id: &str, input: &IntakeInput) -> Option<Value> {
    let mut components: Vec<Value> = vec![catalog::card("root", "col")];
    let mut children: Vec<String> = Vec::new();

    components.push(catalog::text_with_variant(
        "title",
        "Project request",
        TEXT_BODY,
    ));
    children.push("title".to_owned());

    components.push(catalog::text_with_variant(
        "stage",
        format!("Stage: {}", input.stage),
        TEXT_CAPTION,
    ));
    children.push("stage".to_owned());

    components.push(catalog::text_field(
        "objective",
        "Objective",
        catalog::path("/objective"),
        Some("What should this programme or project achieve?"),
    ));
    children.push("objective".to_owned());

    components.push(catalog::choice_picker(
        "size-estimate",
        "Estimated size",
        &options(&SIZE_ESTIMATES),
        catalog::path("/size_estimate"),
        ChoiceVariant::MutuallyExclusive,
    ));
    children.push("size-estimate".to_owned());

    components.push(catalog::choice_picker(
        "complexity",
        "Complexity",
        &options(&COMPLEXITIES),
        catalog::path("/complexity"),
        ChoiceVariant::MutuallyExclusive,
    ));
    children.push("complexity".to_owned());

    components.push(catalog::choice_picker(
        "autonomy",
        "Autonomy",
        &options(&AUTONOMIES),
        catalog::path("/autonomy"),
        ChoiceVariant::MutuallyExclusive,
    ));
    children.push("autonomy".to_owned());

    components.push(catalog::text_with_variant(
        "outputs-heading",
        "Outputs",
        TEXT_BODY,
    ));
    children.push("outputs-heading".to_owned());

    let output_rows: Vec<Value> = input
        .outputs
        .iter()
        .map(|name| {
            catalog::data_model(&[
                ("name", Value::from(name.as_str())),
                ("selected", Value::from(true)),
            ])
        })
        .collect();

    if input.outputs.is_empty() {
        components.push(catalog::text_with_variant(
            "outputs-empty",
            "No outputs proposed yet.",
            TEXT_CAPTION,
        ));
        children.push("outputs-empty".to_owned());
    } else {
        let mut output_ids: Vec<String> = Vec::with_capacity(input.outputs.len());
        for index in 0..input.outputs.len() {
            let checkbox_id = format!("output-{index}");
            components.push(catalog::checkbox(
                &checkbox_id,
                catalog::path(&format!("/outputs/{index}/name")),
                catalog::path(&format!("/outputs/{index}/selected")),
            ));
            output_ids.push(checkbox_id);
        }
        components.push(catalog::list("outputs", "vertical", &output_ids));
        children.push("outputs".to_owned());
    }

    let submit_context = [
        ("objective", catalog::path("/objective")),
        ("size_estimate", catalog::path("/size_estimate")),
        ("complexity", catalog::path("/complexity")),
        ("autonomy", catalog::path("/autonomy")),
        ("outputs", catalog::path("/outputs")),
        ("stage", catalog::path("/stage")),
    ];
    super::action_button(
        &mut components,
        "submit",
        "Update request",
        "submit",
        catalog::context(&submit_context),
    );
    children.push("submit".to_owned());

    components.push(catalog::column("col", &children));

    let data = catalog::data_model(&[
        ("objective", Value::from(input.objective.as_str())),
        ("size_estimate", selection(input.size_estimate.as_deref())),
        ("complexity", selection(input.complexity.as_deref())),
        ("autonomy", selection(input.autonomy.as_deref())),
        ("outputs", Value::Array(output_rows)),
        ("stage", Value::from(input.stage.as_str())),
    ]);
    super::finish("intake", surface_id, components, data)
}
