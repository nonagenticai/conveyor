#![forbid(unsafe_code)]
//! The `progress` surface: the current subject's work items and their status.
//!
//! Declared event: `open` when a non-empty open URL is given (a route or an https link).

use serde_json::Value;

use crate::surface::catalog::{self, TEXT_BODY, TEXT_CAPTION};

/// One work item shown on the progress surface.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProgressItem {
    /// Work item title.
    pub title: String,
    /// Status (e.g. `todo`, `in_progress`, `done`, `blocked`).
    pub status: String,
    /// Optional detail (e.g. owner, due date, percentage).
    pub detail: Option<String>,
}

/// Typed input for the progress surface.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProgressInput {
    /// Surface heading.
    pub title: String,
    /// The work items in order.
    pub items: Vec<ProgressItem>,
    /// Optional route or https link opened by the `open` button; an empty string is omitted.
    pub open_url: Option<String>,
}

/// Emit the progress surface for `surface_id`, or `None` when the document does not validate.
pub fn emit(surface_id: &str, input: &ProgressInput) -> Option<Value> {
    let mut components: Vec<Value> = vec![catalog::card("root", "col")];
    let mut children: Vec<String> = Vec::new();

    components.push(catalog::text_with_variant(
        "title",
        input.title.as_str(),
        TEXT_BODY,
    ));
    children.push("title".to_owned());

    if input.items.is_empty() {
        components.push(catalog::text_with_variant(
            "items-empty",
            "No work items yet.",
            TEXT_CAPTION,
        ));
        children.push("items-empty".to_owned());
    } else {
        let mut item_ids: Vec<String> = Vec::new();
        for (index, item) in input.items.iter().enumerate() {
            let title_id = format!("item-{index}-title");
            let status_id = format!("item-{index}-status");
            components.push(catalog::text_with_variant(
                &title_id,
                item.title.as_str(),
                TEXT_BODY,
            ));
            components.push(catalog::text_with_variant(
                &status_id,
                format!("Status: {}", item.status),
                TEXT_CAPTION,
            ));
            let mut item_children = vec![title_id, status_id];
            if let Some(detail) = &item.detail {
                let detail_id = format!("item-{index}-detail");
                components.push(catalog::text_with_variant(
                    &detail_id,
                    detail.as_str(),
                    TEXT_CAPTION,
                ));
                item_children.push(detail_id);
            }
            let column_id = format!("item-{index}");
            components.push(catalog::column(&column_id, &item_children));
            item_ids.push(column_id);
        }
        components.push(catalog::list("items", "vertical", &item_ids));
        children.push("items".to_owned());
    }

    if let Some(url) = input.open_url.as_deref().filter(|url| !url.is_empty()) {
        super::action_button(
            &mut components,
            "open",
            "Open board",
            "open",
            catalog::context(&[("url", Value::from(url))]),
        );
        children.push("open".to_owned());
    }

    components.push(catalog::column("col", &children));
    super::finish("progress", surface_id, components, catalog::data_model(&[]))
}
