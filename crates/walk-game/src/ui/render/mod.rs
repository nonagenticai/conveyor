//! The Bevy render layer of the UI framework (F-UI4, plan §7.1 `bevy/ui`).
//!
//! The model half of the UI (tokens, schema forms, palette ranking, the keymap) is native and
//! tested by `cargo test -p walk-game`; this module is the wasm-only renderer that paints it:
//! the widget families the destinations build on, the focus and keyboard plumbing, and the
//! read-only `ui_json` surface the e2e spec drives.
//!
//! Framework choice (open question 2, issue #1283): `bevy_ui` plus the official headless
//! `bevy_ui_widgets` behaviour (button, list, tabs, dialog, scroll, text input) and a custom
//! styling layer driven by [`crate::ui::tokens`]. `bevy_feathers` is the editor's theme and was
//! rejected: it is 1 000+ lines of opinionated shell, not a token layer.

pub mod bridge;
pub mod focus;
pub mod style;
pub mod widgets;

use bevy::input_focus::InputFocus;
use bevy::input_focus::tab_navigation::TabNavigationPlugin;
use bevy::prelude::*;
use bevy::ui::UiSystems;
use bevy::ui_widgets::TextInput;

use crate::ui::tokens::{Contrast, Tokens};

/// The active contrast mode (the shell's F4 control).
#[derive(Resource)]
pub struct UiConfig {
    pub contrast: Contrast,
}

impl Default for UiConfig {
    fn default() -> Self {
        Self {
            contrast: Contrast::Normal,
        }
    }
}

/// The resolved token set for the active mode; every painter reads it.
#[derive(Resource, Clone, Copy)]
pub struct Theme {
    pub tokens: Tokens,
    pub contrast: Contrast,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            tokens: Tokens::standard(),
            contrast: Contrast::Normal,
        }
    }
}

/// Whether the world's keyboard input is captured by the UI this frame.
///
/// `blocked` is true while a modal is open or a text field has focus — the two cases where WASD,
/// E and the floor keys must not also act on the avatar. The world's input systems read it.
///
/// `typing` is the narrower half: a text field holds the keyboard. A character typed into a field
/// is text, so the shortcut keys gate on `typing` and not on `blocked` — a modal's own surfaces
/// (the palette's search box, the lab's fields) hold focus while they are open, and gating those
/// keys on `blocked` would also silence the toggles that close them (#1970 P4.3).
#[derive(Resource, Default)]
pub struct KeyboardCapture {
    /// A modal is open, or a text field has focus.
    pub blocked: bool,
    /// A text field has focus.
    pub typing: bool,
}

/// The UI framework plugin. Added by the app entry after `WorldPlugin` so its systems can see
/// the world's resources (`InputFocus` exists from `DefaultPlugins`).
pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<TabNavigationPlugin>() {
            app.add_plugins(TabNavigationPlugin);
        }
        app.init_resource::<UiConfig>()
            .init_resource::<Theme>()
            .init_resource::<KeyboardCapture>()
            .init_resource::<focus::FocusSnapshot>()
            .init_resource::<focus::ModalFocusReturn>()
            .init_resource::<widgets::modal::ModalStack>()
            .init_resource::<widgets::toast::Toasts>()
            .init_resource::<widgets::form::Forms>()
            .add_systems(Startup, resolve_theme)
            .add_systems(Update, resolve_theme)
            // PreUpdate reads the frame's focus and the open layers before the world's input
            // systems (Update) consult the capture flag; a one-frame lag at a modal's opening
            // is harmless, and the flag stays set while the layer is open.
            .add_systems(
                PreUpdate,
                (focus::track_focus, focus::return_focus, capture_keyboard).chain(),
            )
            .add_systems(
                Update,
                (
                    shortcuts,
                    widgets::form::process,
                    widgets::toast::expire,
                    widgets::toast::sync,
                    widgets::scroll::keyboard_scroll,
                    widgets::button::paint,
                    widgets::tabs::paint,
                    widgets::list::paint,
                    widgets::input::paint,
                    widgets::scroll::paint,
                    widgets::table::paint,
                    widgets::form::paint_errors,
                    widgets::form::paint_checkbox,
                ),
            )
            .add_systems(PostUpdate, bridge::publish.after(UiSystems::PostLayout));
    }
}

fn resolve_theme(config: Res<UiConfig>, mut theme: ResMut<Theme>) {
    if !config.is_changed() && !theme.is_added() {
        return;
    }
    theme.contrast = config.contrast;
    theme.tokens = Tokens::for_contrast(config.contrast);
}

fn capture_keyboard(
    focus: Res<InputFocus>,
    modal: Res<widgets::modal::ModalStack>,
    text_inputs: Query<(), With<TextInput>>,
    mut capture: ResMut<KeyboardCapture>,
) {
    let typing = focus
        .get()
        .is_some_and(|entity| text_inputs.get(entity).is_ok());
    capture.typing = typing;
    capture.blocked = typing || !modal.open.is_empty();
}

/// `[` / `]` zoom the interface and `F4` toggles contrast. The palette, directory and lab keys
/// belong to the shell (`crate::shell`), which owns those surfaces.
///
/// A bracket typed into a focused text field is text, not a zoom step (#1970 P4.3). Neither key
/// here is a toggle over an open surface, so both yield to any text focus — including the focus a
/// modal's own field holds.
fn shortcuts(
    keys: Res<ButtonInput<KeyCode>>,
    capture: Res<KeyboardCapture>,
    mut config: ResMut<UiConfig>,
    mut scale: ResMut<UiScale>,
) {
    if capture.typing {
        return;
    }
    let zoom = |scale: &mut UiScale, delta: f32| {
        scale.0 = (scale.0 + delta).clamp(0.7, 2.0);
    };
    if keys.just_pressed(KeyCode::BracketLeft) {
        zoom(&mut scale, -0.1);
    }
    if keys.just_pressed(KeyCode::BracketRight) {
        zoom(&mut scale, 0.1);
    }
    if keys.just_pressed(KeyCode::F4) {
        config.contrast = config.contrast.toggled();
    }
}

/// The `ui_json` surface contract version. Bumped when a field the e2e spec reads changes shape.
pub const UI_API_VERSION: u32 = 1;
