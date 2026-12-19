#![forbid(unsafe_code)]
//! The `outputs` surface: the requested project's deliverables and their status.
//!
//! Declared event: `open` for each deliverable carrying a non-empty URL (a route or an https
//! link); an empty URL string is treated as absent.

use serde_json::Value;

use crate::surface::catalog::{self, TEXT_BODY, TEXT_CAPTION};

/// One deliverable listed by the outputs surface.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Deliverable {
    /// Deliverable title.
    pub title: String,
    /// Optional deliverable kind (e.g. `document`, `asset`, `dataset`).
    pub kind: Option<String>,
    /// Lifecycle status (e.g. `expected`, `delivered`, `accepted`).
    pub status: String,
    /// Optional note.
    pub note: Option<String>,
    /// Optional route or https link to open the deliverable; an empty string is omitted.
    pub url: Option<String>,
}

/// Typed input for the outputs surface.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OutputsInput {
    /// Surface heading.
    pub title: String,
    /// The deliverables in order.
    pub deliverables: Vec<Deliverable>,
}

/// Emit the outputs surface for `surface_id`, or `None` when the document does not validate.
pub fn emit(surface_id: &str, input: &OutputsInput) -> Option<Value> {
    let mut components: Vec<Value> = vec![catalog::card("root", "col")];
    let mut children: Vec<String> = Vec::new();

    components.push(catalog::text_with_variant(
        "title",
        input.title.as_str(),
        TEXT_BODY,
    ));
    children.push("title".to_owned());

    if input.deliverables.is_empty() {
        components.push(catalog::text_with_variant(
            "deliverables-empty",
            "No deliverables yet.",
            TEXT_CAPTION,
        ));
        children.push("deliverables-empty".to_owned());
    } else {
        let mut deliverable_ids: Vec<String> = Vec::new();
        for (index, deliverable) in input.deliverables.iter().enumerate() {
            let title_id = format!("deliverable-{index}-title");
            components.push(catalog::text_with_variant(
                &title_id,
                deliverable.title.as_str(),
                TEXT_BODY,
            ));
            let mut item_children = vec![title_id];

            let mut meta_parts: Vec<&str> = Vec::new();
            if let Some(kind) = &deliverable.kind {
                meta_parts.push(kind.as_str());
            }
            meta_parts.push(deliverable.status.as_str());
            let meta_id = format!("deliverable-{index}-meta");
            components.push(catalog::text_with_variant(
                &meta_id,
                meta_parts.join(" — "),
                TEXT_CAPTION,
            ));
            item_children.push(meta_id);

            if let Some(note) = &deliverable.note {
                let note_id = format!("deliverable-{index}-note");
                components.push(catalog::text_with_variant(
                    &note_id,
                    note.as_str(),
                    TEXT_CAPTION,
                ));
                item_children.push(note_id);
            }

            if let Some(url) = deliverable.url.as_deref().filter(|url| !url.is_empty()) {
                let button_id = format!("deliverable-open-{index}");
                super::action_button(
                    &mut components,
                    &button_id,
                    "Open deliverable",
                    "open",
                    catalog::context(&[("url", Value::from(url))]),
                );
                item_children.push(button_id);
            }

            let column_id = format!("deliverable-{index}");
            components.push(catalog::column(&column_id, &item_children));
            deliverable_ids.push(column_id);
        }
        components.push(catalog::list("deliverables", "vertical", &deliverable_ids));
        children.push("deliverables".to_owned());
    }

    components.push(catalog::column("col", &children));
    super::finish("outputs", surface_id, components, catalog::data_model(&[]))
}
