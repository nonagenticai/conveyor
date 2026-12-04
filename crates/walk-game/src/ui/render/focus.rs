//! Focus keys and the status snapshot the e2e spec reads (F-UI4).
//!
//! Every control that can take focus carries a [`UiKey`]: a stable, human-readable name
//! (`palette.search`, `lab.tab.form`, `hud.directory`, or `lab.form.name` for a schema field).
//! The key is what `ui_json` publishes as the focused control and what the node-rect map is
//! indexed by, so the spec never has to guess an entity id. Focus itself is Bevy's `InputFocus`
//! resource — this module only translates.

use bevy::input_focus::{InputFocus, InputFocusVisible};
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
