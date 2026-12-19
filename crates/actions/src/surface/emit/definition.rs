#![forbid(unsafe_code)]
//! The `definition` surface: the drafted definition with its sections, assets, WBS and outputs.
//!
//! Tabs show Sections, Assets, WBS and Outputs. A feedback TextField is bound to `/feedback`.
//! Declared events: `feedback`, `approve`, `reject`, and `open` for each asset carrying a
//! non-empty URL; an empty URL string is treated as absent.

use serde_json::Value;

use crate::surface::catalog::{self, TEXT_BODY, TEXT_CAPTION};

/// One narrative section of the definition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DefinitionSection {
    /// Section heading.
    pub title: String,
    /// Section body text (plain text; never markup).
    pub body: String,
}

/// One governed asset supporting the definition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DefinitionAsset {
    /// Asset title.
    pub title: String,
    /// Asset kind (e.g. `project_brief`, `blueprint`).
    pub kind: String,
    /// Asset status (e.g. `draft`, `submitted`, `approved`).
    pub status: String,
    /// Optional route or https link to open the asset; an empty string is omitted.
    pub url: Option<String>,
}

/// One intermediate output the definition commits to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DefinitionOutput {
    /// Output title.
    pub title: String,
    /// Optional note shown beneath the title.
    pub note: Option<String>,
}

/// Typed input for the definition surface.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DefinitionInput {
    /// Surface heading.
    pub title: String,
    /// Optional executive summary.
    pub summary: Option<String>,
    /// Narrative sections of the definition.
    pub sections: Vec<DefinitionSection>,
    /// Supporting governed assets.
    pub assets: Vec<DefinitionAsset>,
    /// Optional WBS summary text.
    pub wbs_summary: Option<String>,
    /// The outputs the definition commits to.
    pub outputs: Vec<DefinitionOutput>,
    /// Optional `project_request.definition` approval id carried in approve/reject context.
    pub approval_id: Option<String>,
}

fn build_sections_panel(components: &mut Vec<Value>, sections: &[DefinitionSection]) {
    let mut ids: Vec<String> = Vec::new();
    for (index, section) in sections.iter().enumerate() {
        let title_id = format!("section-{index}-title");
        let body_id = format!("section-{index}-body");
        components.push(catalog::text_with_variant(
            &title_id,
            section.title.as_str(),
            TEXT_BODY,
        ));
        components.push(catalog::text_with_variant(
            &body_id,
            section.body.as_str(),
            TEXT_CAPTION,
        ));
        let column_id = format!("section-{index}");
        components.push(catalog::column(&column_id, &[title_id, body_id]));
        ids.push(column_id);
    }
    if ids.is_empty() {
        components.push(catalog::text_with_variant(
            "sections-empty",
            "No definition sections yet.",
            TEXT_CAPTION,
        ));
        components.push(catalog::column("sections-panel", &["sections-empty"]));
    } else {
        components.push(catalog::column("sections-panel", &ids));
    }
}

fn build_assets_panel(components: &mut Vec<Value>, assets: &[DefinitionAsset]) {
    let mut ids: Vec<String> = Vec::new();
    for (index, asset) in assets.iter().enumerate() {
        let title_id = format!("asset-{index}-title");
        let meta_id = format!("asset-{index}-meta");
        components.push(catalog::text_with_variant(
            &title_id,
            asset.title.as_str(),
            TEXT_BODY,
        ));
        let meta = format!("{} — {}", asset.kind, asset.status);
        components.push(catalog::text_with_variant(&meta_id, meta, TEXT_CAPTION));
        let mut asset_children = vec![title_id, meta_id];
        if let Some(url) = asset.url.as_deref().filter(|url| !url.is_empty()) {
            let button_id = format!("asset-open-{index}");
            super::action_button(
                components,
                &button_id,
                "Open asset",
                "open",
                catalog::context(&[("url", Value::from(url))]),
            );
            asset_children.push(button_id);
        }
        let column_id = format!("asset-{index}");
        components.push(catalog::column(&column_id, &asset_children));
        ids.push(column_id);
    }
    if ids.is_empty() {
        components.push(catalog::text_with_variant(
            "assets-empty",
            "No supporting assets yet.",
            TEXT_CAPTION,
        ));
        components.push(catalog::column("assets-panel", &["assets-empty"]));
    } else {
        components.push(catalog::column("assets-panel", &ids));
    }
}

fn build_wbs_panel(components: &mut Vec<Value>, wbs_summary: Option<&str>) {
    let summary = wbs_summary.unwrap_or("No WBS summary yet.");
    components.push(catalog::text_with_variant(
        "wbs-summary",
        summary,
        TEXT_CAPTION,
    ));
    components.push(catalog::column("wbs-panel", &["wbs-summary"]));
}

fn build_outputs_panel(components: &mut Vec<Value>, outputs: &[DefinitionOutput]) {
    let mut ids: Vec<String> = Vec::new();
    for (index, output) in outputs.iter().enumerate() {
        let title_id = format!("output-{index}-title");
        components.push(catalog::text_with_variant(
            &title_id,
            output.title.as_str(),
            TEXT_BODY,
        ));
        let mut output_children = vec![title_id];
        if let Some(note) = &output.note {
            let note_id = format!("output-{index}-note");
            components.push(catalog::text_with_variant(
                &note_id,
                note.as_str(),
                TEXT_CAPTION,
            ));
            output_children.push(note_id);
        }
        let column_id = format!("output-{index}");
        components.push(catalog::column(&column_id, &output_children));
        ids.push(column_id);
    }
    if ids.is_empty() {
        components.push(catalog::text_with_variant(
            "outputs-empty",
            "No outputs listed yet.",
            TEXT_CAPTION,
        ));
        components.push(catalog::column("outputs-panel", &["outputs-empty"]));
    } else {
        components.push(catalog::column("outputs-panel", &ids));
    }
}

/// Emit the definition surface for `surface_id`, or `None` when the document does not validate.
pub fn emit(surface_id: &str, input: &DefinitionInput) -> Option<Value> {
    let mut components: Vec<Value> = vec![catalog::card("root", "col")];
    let mut children: Vec<String> = Vec::new();

    components.push(catalog::text_with_variant(
        "title",
        input.title.as_str(),
        TEXT_BODY,
    ));
    children.push("title".to_owned());

    if let Some(summary) = &input.summary {
        components.push(catalog::text_with_variant(
            "summary",
            summary.as_str(),
            TEXT_CAPTION,
        ));
        children.push("summary".to_owned());
    }

    build_sections_panel(&mut components, &input.sections);
    build_assets_panel(&mut components, &input.assets);
    build_wbs_panel(&mut components, input.wbs_summary.as_deref());
    build_outputs_panel(&mut components, &input.outputs);

    components.push(catalog::tabs(
        "tabs",
        &[
            catalog::tab("Sections", "sections-panel"),
            catalog::tab("Assets", "assets-panel"),
            catalog::tab("WBS", "wbs-panel"),
            catalog::tab("Outputs", "outputs-panel"),
        ],
    ));
    children.push("tabs".to_owned());

    components.push(catalog::text_field(
        "feedback",
        "Feedback",
        catalog::path("/feedback"),
        Some("What should change in the definition?"),
    ));
    children.push("feedback".to_owned());

    let mut decision_context: Vec<(&str, Value)> = Vec::new();
    if let Some(approval_id) = &input.approval_id {
        decision_context.push(("approval_id", Value::from(approval_id.as_str())));
    }

    super::action_button(
        &mut components,
        "feedback-send",
        "Send feedback",
        "feedback",
        catalog::context(&[("feedback", catalog::path("/feedback"))]),
    );
    children.push("feedback-send".to_owned());

    super::action_button(
        &mut components,
        "approve",
        "Approve definition",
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

    components.push(catalog::column("col", &children));
    let data = catalog::data_model(&[("feedback", Value::from(""))]);
    super::finish("definition", surface_id, components, data)
}
