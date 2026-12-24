#![forbid(unsafe_code)]
//! The `meeting` surface: the decision meeting's title, status, agenda items and positions.
//!
//! Declared event: `open` when a meeting id is present (routes to `/meetings/{id}`).

use serde_json::Value;

use crate::surface::catalog::{self, TEXT_BODY, TEXT_CAPTION};

/// One agenda item of a meeting.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgendaItem {
    /// Agenda item title.
    pub title: String,
    /// Item status (e.g. `open`, `closed`).
    pub status: String,
    /// Optional recorded resolution (e.g. a decision summary).
    pub resolution: Option<String>,
}

/// One recorded position in the meeting.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MeetingPosition {
    /// The attendee (display name or seat title).
    pub attendee: String,
    /// The stance recorded (e.g. `support`, `oppose`, `abstain`).
    pub stance: String,
    /// Optional note attached to the position.
    pub note: Option<String>,
}

/// Typed input for the meeting surface.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MeetingInput {
    /// Meeting title.
    pub title: String,
    /// Meeting status (e.g. `scheduled`, `open`, `closed`).
    pub status: String,
    /// Meeting id; when present the surface offers an `open` button to `/meetings/{id}`.
    pub meeting_id: Option<String>,
    /// Agenda items in order.
    pub agenda: Vec<AgendaItem>,
    /// Positions recorded so far.
    pub positions: Vec<MeetingPosition>,
}

/// Emit the meeting surface for `surface_id`, or `None` when the document does not validate.
pub fn emit(surface_id: &str, input: &MeetingInput) -> Option<Value> {
    let mut components: Vec<Value> = vec![catalog::card("root", "col")];
    let mut children: Vec<String> = Vec::new();

    components.push(catalog::text_with_variant(
        "title",
        input.title.as_str(),
        TEXT_BODY,
    ));
    children.push("title".to_owned());

    components.push(catalog::text_with_variant(
        "status",
        format!("Status: {}", input.status),
        TEXT_CAPTION,
    ));
    children.push("status".to_owned());

    components.push(catalog::text_with_variant(
        "agenda-heading",
        "Agenda",
        TEXT_BODY,
    ));
    children.push("agenda-heading".to_owned());

    if input.agenda.is_empty() {
        components.push(catalog::text_with_variant(
            "agenda-empty",
            "No agenda items yet.",
            TEXT_CAPTION,
        ));
        children.push("agenda-empty".to_owned());
    } else {
        let mut item_ids: Vec<String> = Vec::new();
        for (index, item) in input.agenda.iter().enumerate() {
            let title_id = format!("agenda-{index}-title");
            let status_id = format!("agenda-{index}-status");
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
            if let Some(resolution) = &item.resolution {
                let resolution_id = format!("agenda-{index}-resolution");
                components.push(catalog::text_with_variant(
                    &resolution_id,
                    resolution.as_str(),
                    TEXT_CAPTION,
                ));
                item_children.push(resolution_id);
            }
            let column_id = format!("agenda-{index}");
            components.push(catalog::column(&column_id, &item_children));
            item_ids.push(column_id);
        }
        components.push(catalog::list("agenda", "vertical", &item_ids));
        children.push("agenda".to_owned());
    }

    components.push(catalog::text_with_variant(
        "positions-heading",
        "Positions",
        TEXT_BODY,
    ));
    children.push("positions-heading".to_owned());

    if input.positions.is_empty() {
        components.push(catalog::text_with_variant(
            "positions-empty",
            "No positions recorded yet.",
            TEXT_CAPTION,
        ));
        children.push("positions-empty".to_owned());
    } else {
        let mut position_ids: Vec<String> = Vec::new();
        for (index, position) in input.positions.iter().enumerate() {
            let attendee_id = format!("position-{index}-attendee");
            let stance_id = format!("position-{index}-stance");
            components.push(catalog::text_with_variant(
                &attendee_id,
                position.attendee.as_str(),
                TEXT_BODY,
            ));
            components.push(catalog::text_with_variant(
                &stance_id,
                format!("Stance: {}", position.stance),
                TEXT_CAPTION,
            ));
            let mut position_children = vec![attendee_id, stance_id];
            if let Some(note) = &position.note {
                let note_id = format!("position-{index}-note");
                components.push(catalog::text_with_variant(
                    &note_id,
                    note.as_str(),
                    TEXT_CAPTION,
                ));
                position_children.push(note_id);
            }
            let column_id = format!("position-{index}");
            components.push(catalog::column(&column_id, &position_children));
            position_ids.push(column_id);
        }
        components.push(catalog::list("positions", "vertical", &position_ids));
        children.push("positions".to_owned());
    }

    if let Some(meeting_id) = &input.meeting_id {
        let url = format!("/meetings/{meeting_id}");
        super::action_button(
            &mut components,
            "open",
            "Open meeting",
            "open",
            catalog::context(&[("url", Value::from(url))]),
        );
        children.push("open".to_owned());
    }

    components.push(catalog::column("col", &children));
    let data = catalog::data_model(&[]);
    super::finish("meeting", surface_id, components, data)
}
