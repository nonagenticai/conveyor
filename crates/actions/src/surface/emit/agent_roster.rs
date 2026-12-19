#![forbid(unsafe_code)]
//! The `agent_roster` surface: the tenant's conversational positions, each askable directly.
//!
//! Declared event: `open` per position (routes to `/copilot?position={position_id}`).

use serde_json::Value;

use crate::surface::catalog::{self, TEXT_BODY, TEXT_CAPTION};

/// One conversational position in the roster.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RosterPosition {
    /// The position id (UUID from the store).
    pub position_id: String,
    /// Position title (e.g. `Programme Manager`).
    pub title: String,
    /// Optional job key (e.g. `programme_manager`).
    pub job_key: Option<String>,
    /// Optional scope label (e.g. the programme or project name).
    pub scope: Option<String>,
}

/// Typed input for the agent roster surface.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AgentRosterInput {
    /// Surface heading (defaults to "Agents" when empty).
    pub title: String,
    /// The positions that can be asked, in order.
    pub positions: Vec<RosterPosition>,
}

/// Emit the agent roster surface for `surface_id`, or `None` when the document does not validate.
pub fn emit(surface_id: &str, input: &AgentRosterInput) -> Option<Value> {
    let mut components: Vec<Value> = vec![catalog::card("root", "col")];
    let mut children: Vec<String> = Vec::new();

    let title = if input.title.is_empty() {
        "Agents"
    } else {
        input.title.as_str()
    };
    components.push(catalog::text_with_variant("title", title, TEXT_BODY));
    children.push("title".to_owned());

    if input.positions.is_empty() {
        components.push(catalog::text_with_variant(
            "positions-empty",
            "No conversational agents are available.",
            TEXT_CAPTION,
        ));
        children.push("positions-empty".to_owned());
    } else {
        let mut position_ids: Vec<String> = Vec::new();
        for (index, position) in input.positions.iter().enumerate() {
            let title_id = format!("position-{index}-title");
            components.push(catalog::text_with_variant(
                &title_id,
                position.title.as_str(),
                TEXT_BODY,
            ));
            let mut position_children = vec![title_id];
            let mut meta_parts: Vec<&str> = Vec::new();
            if let Some(job_key) = &position.job_key {
                meta_parts.push(job_key.as_str());
            }
            if let Some(scope) = &position.scope {
                meta_parts.push(scope.as_str());
            }
            if !meta_parts.is_empty() {
                let meta_id = format!("position-{index}-meta");
                components.push(catalog::text_with_variant(
                    &meta_id,
                    meta_parts.join(" — "),
                    TEXT_CAPTION,
                ));
                position_children.push(meta_id);
            }
            let route = format!("/copilot?position={}", position.position_id);
            let button_id = format!("position-{index}-open");
            super::action_button(
                &mut components,
                &button_id,
                "Ask",
                "open",
                catalog::context(&[("url", Value::from(route))]),
            );
            position_children.push(button_id);
            let column_id = format!("position-{index}");
            components.push(catalog::column(&column_id, &position_children));
            position_ids.push(column_id);
        }
        components.push(catalog::list("positions", "vertical", &position_ids));
        children.push("positions".to_owned());
    }

    components.push(catalog::column("col", &children));
    super::finish(
        "agent_roster",
        surface_id,
        components,
        catalog::data_model(&[]),
    )
}
