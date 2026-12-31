//! A clear view of the live world for a walk or a portrait. Hide just the
//! walking layers. A dialog, destination or room sheet takes priority.
use crate::ui::render::{focus::UiKey, widgets::modal::ModalStack};
use bevy::{input_focus::InputFocus, prelude::*};

#[derive(Resource, Default)]
pub(crate) struct CleanView {
    pub active: bool,
    pub orbit: bool,
}

#[derive(Component)]
pub(super) struct ZoneRoot;

#[derive(Component, Default)]
pub(super) struct Backdrop {
    dragged: bool,
}

type WalkingLayers = Or<(
    With<crate::shell::hud::HudLayout>,
    With<crate::shell::hud::PromptHud>,
    With<crate::platform::panel::PlatformRoot>,
    With<crate::building::scene::TooltipLine>,
    With<super::input::SeatControls>,
    With<super::labels::LabelsLayer>,
    With<ZoneRoot>,
)>;

#[allow(clippy::too_many_arguments)]
pub(super) fn sync(
    mut commands: Commands,
    mut view: ResMut<CleanView>,
    mut focus: ResMut<InputFocus>,
    stack: Res<ModalStack>,
    selection: Res<super::Selection>,
    keys: Res<ButtonInput<KeyCode>>,
    windows: Query<&Window>,
    backdrop: Query<Entity, With<Backdrop>>,
    mut layers: Query<&mut Visibility, WalkingLayers>,
) {
    if !view.active {
        view.orbit = false;
    }
    if !view.active && backdrop.is_empty() {
        return;
    }
    if stack.top().is_some()
        || crate::destinations::state::is_open()
        || selection.room.is_some()
        || windows.single().is_ok_and(|window| !window.focused)
        || keys.any_just_pressed([KeyCode::Tab, KeyCode::Escape, KeyCode::KeyE])
    {
        view.active = false;
        view.orbit = false;
    }
    for mut visibility in &mut layers {
        visibility.set_if_neq(if view.active {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
    if !view.active {
        for entity in &backdrop {
            commands.entity(entity).despawn();
        }
    } else if backdrop.is_empty() {
        focus.clear();
        // Catch the first tap so restoring the HUD never also picks a desk
        // or sends the walker to the floor underneath the pointer.
        commands
            .spawn((
                Backdrop::default(),
                UiKey::new("world.clean"),
                GlobalZIndex(60),
                Node {
                    position_type: PositionType::Absolute,
                    width: percent(100),
                    height: percent(100),
                    ..default()
                },
            ))
            .observe(|press: On<PointerPress>, mut layer: Query<&mut Backdrop>| {
                if let Ok(mut layer) = layer.get_mut(press.entity) {
                    layer.dragged = false;
                }
            })
            .observe(|drag: On<PointerDrag>, mut layer: Query<&mut Backdrop>| {
                if let Ok(mut layer) = layer.get_mut(drag.entity) {
                    layer.dragged |= drag.distance.length_squared() > 64.;
                }
            })
            .observe(
                |mut click: On<PointerClick>,
                 layer: Query<&Backdrop>,
                 mut view: ResMut<CleanView>| {
                    click.propagate(false);
                    if layer.get(click.entity).is_ok_and(|layer| !layer.dragged) {
                        view.active = false;
                    }
                },
            );
    }
}
