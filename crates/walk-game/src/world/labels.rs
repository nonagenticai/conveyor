//! World-space name labels (#1970 P3.2): a colleague is named over the head, the player is
//! marked "YOU". `Text2d` does not render under `Camera3d` (LOOK-3, measured), so a plate is a
//! `bevy_ui` text node repositioned every frame at the figure's projected head point — the same
//! projection the e2e bridge uses (`state.rs`), in the same pixel space the rest of the UI
//! lives in. A plate is `Pickable::IGNORE`: it names a figure, it never eats the click meant
//! for one.

use bevy::prelude::*;

use super::{ActiveFloor, Avatar};
use crate::building::scene::FigureMarker;
use crate::ui::render::focus::UiKey;

/// The label layer's z: above the world, below the game bar (`shell/hud.rs`, z 10).
const LAYER_Z: i32 = 8;
/// A plate's pixel width, and how far above the projected head point its top sits.
const PLATE_WIDTH: f32 = 120.0;
const PLATE_LIFT: f32 = 36.0;
/// The head anchor in figure-local space — above a 1.7–1.8 m figure.
const HEAD: Vec3 = Vec3::new(0.0, 1.9, 0.0);
/// The player's plate wears a brighter ink; both carry a shadow so they read over any floor.
const YOU_INK: Color = Color::srgb(0.98, 0.95, 0.82);
const NAME_INK: Color = Color::srgb(0.82, 0.85, 0.81);

/// A nameplate: the UI text node floating over one figure. It lives and dies with its figure —
/// a floor change despawns the figures, and with them their plates.
#[derive(Component)]
pub struct Nameplate {
    /// The figure this plate follows.
    pub figure: Entity,
}

/// The layer every plate is a child of: absolute, full-screen, never pickable.
#[derive(Component)]
pub(super) struct LabelsLayer;

/// Keeps one plate per figure on the active level, plus the player's "YOU", at the figure's
/// projected head point. A plate that cannot be put on screen — behind the camera, off the
/// edge — hides rather than lies about where its figure is.
#[allow(clippy::too_many_arguments)]
pub(super) fn nameplates(
    mut commands: Commands,
    active: Res<ActiveFloor>,
    figures: Query<(Entity, &FigureMarker, &GlobalTransform)>,
    avatar: Query<(Entity, &GlobalTransform), With<Avatar>>,
    camera: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    windows: Query<&Window>,
    mut plates: Query<(Entity, &Nameplate, &mut Node, &mut Text)>,
    layers: Query<Entity, With<LabelsLayer>>,
) {
    let Ok((camera, camera_transform)) = camera.single() else {
        return;
    };
    // Without a window (the native test app) there are no screen bounds to enforce; the
    // projection itself still fails for anything behind the camera.
    let (width, height) = windows
        .single()
        .map(|window| (window.width(), window.height()))
        .unwrap_or((f32::INFINITY, f32::INFINITY));

    // What the floor should wear this frame: every figure on the active level plus the player.
    // The key is the room for a colleague and `you` for the player, so the bridge's ui surface
    // names every plate the way the work sheet names its lines.
    let mut wanted: Vec<(Entity, String, String, bool, Vec3)> = Vec::new();
    for (entity, figure, transform) in figures.iter() {
        if figure.level == active.level {
            wanted.push((
                entity,
                figure.name.clone(),
                format!("world.label.{}", figure.room),
                false,
                transform.transform_point(HEAD),
            ));
        }
    }
    if let Ok((entity, transform)) = avatar.single() {
        wanted.push((
            entity,
            "YOU".to_owned(),
            "world.label.you".to_owned(),
            true,
            transform.transform_point(HEAD),
        ));
    }

    let layer = match layers.iter().next() {
        Some(entity) => entity,
        None => commands
            .spawn((
                LabelsLayer,
                GlobalZIndex(LAYER_Z),
                Pickable::IGNORE,
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
            ))
            .id(),
    };

    let mut kept: Vec<Entity> = Vec::with_capacity(wanted.len());
    for (plate_entity, plate, mut node, mut text) in plates.iter_mut() {
        let Some(&(_, ref name, _, _, head)) =
            wanted.iter().find(|(entity, ..)| *entity == plate.figure)
        else {
            commands.entity(plate_entity).despawn();
            continue;
        };
        kept.push(plate.figure);
        if text.0 != *name {
            text.0 = name.clone();
        }
        place(&mut node, camera, camera_transform, head, width, height);
    }
    for (entity, name, key, player, head) in wanted {
        if kept.contains(&entity) {
            continue;
        }
        let mut node = Node {
            position_type: PositionType::Absolute,
            width: Val::Px(PLATE_WIDTH),
            justify_content: JustifyContent::Center,
            ..default()
        };
        place(&mut node, camera, camera_transform, head, width, height);
        let plate = commands
            .spawn((
                Nameplate { figure: entity },
                UiKey::new(key),
                node,
                Text::new(name),
                TextFont::from_font_size(13.0),
                TextColor(if player { YOU_INK } else { NAME_INK }),
                TextShadow {
                    color: Color::srgba(0.0, 0.0, 0.0, 0.6),
                    offset: Vec2::new(1.0, 1.0),
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(layer).add_child(plate);
    }
}

/// Positions one plate at the figure's projected head point, or hides it when the projection
/// cannot put it on screen. The projection is the bridge's (`state.rs`): pixels, y down.
fn place(
    node: &mut Node,
    camera: &Camera,
    camera_transform: &GlobalTransform,
    head: Vec3,
    width: f32,
    height: f32,
) {
    match camera.world_to_viewport(camera_transform, head) {
        Ok(point) if point.x >= 0.0 && point.x <= width && point.y >= 0.0 && point.y <= height => {
            node.left = Val::Px(point.x - PLATE_WIDTH / 2.0);
            node.top = Val::Px(point.y - PLATE_LIFT);
            node.display = Display::Flex;
        }
        _ => {
            node.display = Display::None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn marker(name: &str, level: u32) -> FigureMarker {
        FigureMarker {
            phase: 0.0,
            level,
            room: "op9".into(),
            workstation: "op9".into(),
            name: name.into(),
            role: "Solution design agent".into(),
            task: "Designing the flow".into(),
            maya: false,
        }
    }

    fn app_with_camera() -> App {
        let mut app = App::new();
        app.insert_resource(ActiveFloor::default());
        app.add_systems(Update, nameplates);
        let camera_entity = app
            .world_mut()
            .spawn((
                Camera3d::default(),
                Transform::from_xyz(0.0, 2.0, 6.0).looking_at(Vec3::new(0.0, 1.5, 0.0), Vec3::Y),
            ))
            .id();
        // A headless camera still projects: an explicit physical viewport is what the
        // conversion reads (bevy_camera's `physical_viewport_size`). `Camera3d` is the
        // bundle; the viewport lives on the `Camera` it carries.
        let mut camera = app
            .world_mut()
            .get_mut::<Camera>(camera_entity)
            .expect("the Camera3d bundle carries a Camera");
        camera.viewport = Some(bevy::camera::Viewport {
            physical_size: UVec2::new(1280, 720),
            ..default()
        });
        app
    }

    #[test]
    fn a_figure_is_named_in_world_space_and_the_player_is_marked() {
        let mut app = app_with_camera();
        app.world_mut()
            .spawn((marker("Lily Banks", 0), Transform::from_xyz(1.0, 0.0, 0.0)));
        app.world_mut().spawn((
            marker("Hidden Floor", 3),
            Transform::from_xyz(-1.0, 0.0, 0.0),
        ));
        app.world_mut()
            .spawn((Avatar, Transform::from_xyz(0.0, 0.0, 2.0)));
        app.update();
        let mut query = app.world_mut().query::<&Text>();
        let plates: Vec<String> = query
            .iter(app.world_mut())
            .map(|text| text.0.clone())
            .collect();
        assert!(
            plates.iter().any(|name| name == "Lily Banks"),
            "the colleague is named in world space: {plates:?}"
        );
        assert!(
            plates.iter().any(|name| name == "YOU"),
            "the player is marked as the player: {plates:?}"
        );
        assert!(
            !plates.iter().any(|name| name == "Hidden Floor"),
            "a figure off the active level wears no plate: {plates:?}"
        );
    }

    #[test]
    fn a_plate_sits_at_its_figure_projected_point() {
        let mut app = app_with_camera();
        app.world_mut()
            .spawn((marker("Lily Banks", 0), Transform::from_xyz(1.0, 0.0, 0.0)));
        app.update();
        let mut query = app.world_mut().query::<(&Nameplate, &Node, &Text)>();
        let (_, node, _) = query
            .iter(app.world_mut())
            .find(|(_, _, plate_text)| plate_text.0 == "Lily Banks")
            .expect("the colleague's plate exists");
        assert_eq!(node.display, Display::Flex, "on screen the plate shows");
        let Val::Px(left) = node.left else {
            panic!("the plate is positioned in pixels: {:?}", node.left);
        };
        let Val::Px(top) = node.top else {
            panic!("the plate is positioned in pixels: {:?}", node.top);
        };
        assert!(
            (0.0..1280.0).contains(&left) && (0.0..720.0).contains(&top),
            "the plate sits inside the viewport: ({left}, {top})"
        );
    }

    #[test]
    fn a_plate_leaves_with_its_figure() {
        let mut app = app_with_camera();
        let figure = app
            .world_mut()
            .spawn((marker("Lily Banks", 0), Transform::from_xyz(1.0, 0.0, 0.0)))
            .id();
        let has_plate = |app: &mut App| {
            let mut query = app.world_mut().query::<&Nameplate>();
            query
                .iter(app.world_mut())
                .any(|plate| plate.figure == figure)
        };
        app.update();
        assert!(has_plate(&mut app), "the figure wears a plate");
        app.world_mut().entity_mut(figure).despawn();
        app.update();
        assert!(!has_plate(&mut app), "the plate leaves with its figure");
    }
}
