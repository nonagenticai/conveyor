//! Focus keys and the status snapshot the e2e spec reads (F-UI4).
//!
//! Every control that can take focus carries a [`UiKey`]: a stable, human-readable name
//! (`palette.search`, `lab.tab.form`, `hud.directory`, or `lab.form.name` for a schema field).
//! The key is what `ui_json` publishes as the focused control and what the node-rect map is
//! indexed by, so the spec never has to guess an entity id. Focus itself is Bevy's `InputFocus`
//! resource — this module only translates.

use bevy::input_focus::{FocusCause, InputFocus, InputFocusVisible};
use bevy::prelude::*;

/// A stable name for a focusable (or clickable) UI node.
#[derive(Component, Clone, Debug, PartialEq, Eq)]
pub struct UiKey(pub String);

impl UiKey {
    /// Builds a key from anything string-like.
    pub fn new(key: impl Into<String>) -> Self {
        Self(key.into())
    }
}

/// The focus facts published by `ui_json`.
#[derive(Resource, Default)]
pub struct FocusSnapshot {
    /// The focused node's key, when a keyed node has focus.
    pub key: Option<String>,
    /// Whether the focus indicator is visible (keyboard navigation), per `bevy_input_focus`.
    pub visible: bool,
}

/// The control a closed modal layer returns focus to (#3527 BGG.2), keyed by the layer that
/// closed. Unknown layers leave focus where it is.
fn opener_key(closed: &str) -> Option<&'static str> {
    match closed {
        "controls" => Some("hud.settings"),
        "notices" => Some("controls.notices"),
        "building-map" => Some("hud.map"),
        "inbox" => Some("hud.inbox"),
        "account" => Some("platform.account"),
        "palette" => Some("hud.palette"),
        "lift-panel" => Some("hud.prompt.F"),
        "directory" => Some("hud.directory"),
        _ => None,
    }
}

/// Remembers the open modal layers so that closing one returns focus to the control that opens
/// its surface. Keyed restoration keeps the focus visible for keyboard and screen-reader users
/// at any viewport size and zoom (#3527 BGG.2).
#[derive(Resource, Default)]
pub(crate) struct ModalFocusReturn {
    open: Vec<&'static str>,
}

/// Returns focus to the opening control when a modal layer closes.
pub(crate) fn return_focus(
    mut bookmark: ResMut<ModalFocusReturn>,
    mut focus: ResMut<InputFocus>,
    stack: Res<crate::ui::render::widgets::modal::ModalStack>,
    keys: Query<(Entity, &UiKey)>,
) {
    let open: Vec<&'static str> = stack.open.iter().map(|layer| layer.key).collect();
    // A close that lands focus on a live keyed control (e.g. the sheet's workstation button
    // taking `AutoFocus` when the directory chooses a room) keeps it: restoring the opener
    // would clobber that focus. Only a dead or empty focus falls back to the opener.
    let focused = focus.get().is_some_and(|entity| keys.get(entity).is_ok());
    if !focused
        && open.len() < bookmark.open.len()
        && let Some(key) = bookmark.open[open.len()..]
            .iter()
            .rev()
            .find_map(|closed| opener_key(closed))
        && let Some((entity, _)) = keys.iter().find(|(_, ui_key)| ui_key.0.as_str() == key)
    {
        // Choosing a directory result opens a non-modal station sheet.
        // Its autofocus takes precedence over the dismissed launcher.
        if key == "hud.directory" && keys.iter().any(|(_, k)| k.0 == "world.workstation") {
            bookmark.open = open;
            return;
        }
        focus.set(entity, FocusCause::Auto);
    }
    bookmark.open = open;
}

/// Copies the frame's focus facts into the snapshot.
pub(crate) fn track_focus(
    focus: Res<InputFocus>,
    visible: Res<InputFocusVisible>,
    keys: Query<&UiKey>,
    mut snapshot: ResMut<FocusSnapshot>,
) {
    snapshot.key = focus
        .get()
        .and_then(|entity| keys.get(entity).ok())
        .map(|key| key.0.clone());
    snapshot.visible = visible.0;
}
