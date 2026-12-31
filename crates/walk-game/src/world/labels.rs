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
fn plate_width(name: &str) -> f32 {
    let count = name.lines().map(str::len).max().unwrap_or_default();
    (count as f32 * 7. + 20.).clamp(48., 218.)
}
/// The head anchor in figure-local space — above a 1.7–1.8 m figure.
const HEAD: Vec3 = Vec3::new(0.0, 1.9, 0.0);
/// Name the few colleagues within speaking range. Job alerts and the chosen colleague show
/// at any distance; other names would pile up over the signs on the far wall.
const NEARBY: f32 = 8.5;
const NEARBY_PLATES: usize = 4;
/// The player's plate wears a brighter ink; both carry a shadow so they read over any floor.
const YOU_INK: Color = Color::srgb(0.98, 0.95, 0.82);
const NAME_INK: Color = Color::srgb(0.96, 0.98, 0.99);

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
    pulse: Option<Res<super::pulse::Pulse>>,
    walk: Option<Res<crate::model::navigation::ClickWalk>>,
    boom: Option<Res<super::Boom>>,
    prompt: Option<Res<super::WorldPrompt>>,
    selection: Option<Res<super::Selection>>,
    figures: Query<(Entity, &FigureMarker, &GlobalTransform)>,
    avatar: Query<(Entity, &Transform, &Visibility), With<Avatar>>,
    camera: Query<(&Camera, &Transform), With<Camera3d>>,
    windows: Query<&Window>,
    (scale, map, travel): (
        Option<Res<UiScale>>,
        Option<Res<crate::model::collision::CollisionMap>>,
        Option<Res<super::travel::Travel>>,
    ),
    mut plates: Query<(Entity, &Nameplate, &mut Node, &mut Text)>,
    layers: Query<Entity, With<LabelsLayer>>,
) {
    let Ok((camera, camera_transform)) = camera.single() else {
        return;
    };
    // Camera and avatar are scene roots. Their GlobalTransform still belongs
    // to the previous frame until PostUpdate, causing labels to trail turns.
    let camera_transform = &GlobalTransform::from(*camera_transform);
    // Without a window (the native test app) there are no screen bounds to enforce; the
    // projection itself still fails for anything behind the camera.
    let (width, height) = windows
        .single()
        .map(|window| (window.width(), window.height()))
        .unwrap_or((f32::INFINITY, f32::INFINITY));

    let zoom = scale.map_or(1., |s| s.0);
    let viewport = Vec2::new(width, height) / zoom;
    // While talking or inspecting a desk, keep only the chosen colleague in view.
    // The key is the room for a colleague and `you` for the player, so the bridge's ui surface
    // names every plate the way the work sheet names its lines.
    let mut wanted: Vec<(Entity, String, String, bool, Vec3)> = Vec::new();
    let speaking = prompt.as_ref().and_then(|p| p.speaking);
    let first_person = boom.as_ref().is_some_and(|b| b.first_person);
    let inspecting = boom
        .as_ref()
        .is_some_and(|b| b.framing.zoom_weight() > 0.15);
    let focus = speaking.or_else(|| prompt.as_ref().and_then(|p| p.nearby));
    let room = selection
        .as_ref()
        .and_then(|s| s.room.as_deref())
        .or_else(|| walk.as_ref().and_then(|w| w.visiting()));
    for (entity, figure, transform) in figures.iter() {
        // The conversation card already identifies the speaker. Leave
        // space above their head for the tighter portrait crop.
        if inspecting && speaking == Some(entity) && !first_person {
            continue;
        }
        if figure.level == active.level
            && (room.is_some() || focus.is_none_or(|id| id == entity))
            && room.is_none_or(|id| id == figure.room)
        {
            let status = pulse.as_ref().and_then(|p| p.status(&figure.room));
            // While sighting past a crowd, retain job alerts and the current
            // interaction, but drop background labels near the frame edges.
            if inspecting && focus.is_none() && room.is_none() && status.is_none() {
                let Some(point) = camera
                    .world_to_viewport(camera_transform, transform.transform_point(HEAD))
                    .ok()
                else {
                    continue;
                };
                let relative = point / zoom / viewport;
                if !(0.22..=0.78).contains(&relative.x) || relative.y < 0.26 {
                    continue;
                }
            }
            wanted.push((
                entity,
                if focus == Some(entity) {
                    format!("{}\n{}", figure.name, figure.role)
                } else {
                    match status {
                        Some("running") => format!("{}\nJob running", figure.name),
                        Some("waiting_approval") => format!("{}\nJob awaits approval", figure.name),
                        _ => figure.name.clone(),
                    }
                },
                format!("world.label.{}", figure.room),
                false,
                if first_person && focus == Some(entity) {
                    transform.translation() + Vec3::Y * 1.43
                } else {
                    transform.transform_point(HEAD)
                },
            ));
        }
    }
    if !first_person
        && !inspecting
        && speaking.is_none()
        && room.is_none()
        && let Ok((entity, transform, visibility)) = avatar.single()
        && *visibility != Visibility::Hidden
    {
        wanted.push((
            entity,
            match crate::shell::role::assumed_title() {
                Some(title) => format!("YOU · {title}"),
                None => "YOU".to_owned(),
            },
            "world.label.you".to_owned(),
            true,
            transform.transform_point(HEAD),
        ));
    }

    // Keep the focused colleague readable when the player stands directly
    // in front of them. Reserve the player's label before background names.
    let eye = camera_transform.translation();
    let priority = |entity, player| {
        if Some(entity) == focus {
            0
        } else if player {
            1
        } else {
            2
        }
    };
    wanted.sort_by(|a, b| {
        priority(a.0, a.3).cmp(&priority(b.0, b.3)).then_with(|| {
            eye.distance_squared(a.4)
                .total_cmp(&eye.distance_squared(b.4))
        })
    });
    let you = avatar.single().ok().map(|(_, pose, _)| pose.translation);
    let mut background = 0;
    let mut occupied: Vec<Rect> = Vec::new();
    let wanted: Vec<_> = wanted
        .into_iter()
        .filter_map(|(entity, name, key, player, head)| {
            // A second line is a role or a job alert, never an idle background name.
            let idle = !player && focus != Some(entity) && room.is_none() && !name.contains('\n');
            if idle
                && (background == NEARBY_PLATES
                    || you.is_some_and(|you| you.xz().distance(head.xz()) > NEARBY))
            {
                return None;
            }
            let point = camera.world_to_viewport(camera_transform, head).ok()? / zoom;
            if point.min_element() < 0. || point.x > viewport.x || point.y > viewport.y {
                return None;
            }
            // Trace from the person's head to avoid their own chair footprint.
            // Never project a destination on the other side of a closed lift.
            if !player && let (Some(map), Some(travel)) = (&map, &travel) {
                if travel.lifts.locks_movement() || travel.stairs.is_some() {
                    return None;
                }
                let clear = crate::model::camera::clear_reach_lifts(
                    head,
                    eye,
                    map,
                    active.level,
                    false,
                    &[&travel.lifts.main, &travel.lifts.kata],
                );
                if clear + 0.02 < eye.distance(head) {
                    return None;
                }
            }
            let size = Vec2::new(
                plate_width(&name),
                if name.contains('\n') { 46. } else { 29. },
            );
            let mut origin = (point - Vec2::new(size.x * 0.5, size.y))
                .clamp(Vec2::ZERO, (viewport - size).max(Vec2::ZERO));
            let mut area = Rect::from_corners(origin, origin + size);
            if occupied.iter().any(|r| !r.intersect(area).is_empty()) {
                if !player || origin.y < size.y + 5. {
                    return None;
                }
                origin.y -= size.y + 5.;
                area = Rect::from_corners(origin, origin + size);
                if occupied.iter().any(|r| !r.intersect(area).is_empty()) {
                    return None;
                }
            }
            occupied.push(area.inflate(2.));
            background += usize::from(idle);
            Some((entity, name, key, player, area))
        })
        .collect();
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
        place(&mut node, head);
    }
    for (entity, name, key, player, head) in wanted {
        if kept.contains(&entity) {
            continue;
        }
        let mut node = Node {
            position_type: PositionType::Absolute,
            border_radius: BorderRadius::all(Val::Px(5.)),
            border: UiRect::bottom(Val::Px(2.)),
            padding: UiRect::axes(Val::Px(4.), Val::Px(3.)),
            justify_content: JustifyContent::Center,
            ..default()
        };
        place(&mut node, head);
        let plate = commands
            .spawn((
                Nameplate { figure: entity },
                UiKey::new(key),
                node,
                Text::new(name),
                TextLayout::justify(Justify::Center),
                TextFont::from_font_size(if player { 12. } else { 14. }),
                crate::look::CondensedFont,
                BackgroundColor(Color::srgba(0.025, 0.038, 0.073, 0.82)),
                BorderColor::all(if player {
                    YOU_INK
                } else {
                    Color::srgb(0.36, 0.90, 0.84)
                }),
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

fn place(node: &mut Node, area: Rect) {
    node.width = Val::Px(area.width());
    node.left = Val::Px(area.min.x);
    node.top = Val::Px(area.min.y);
    node.display = Display::Flex;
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
    fn only_colleagues_within_speaking_range_are_named() {
        let mut app = app_with_camera();
        app.world_mut()
            .spawn((Avatar, Transform::from_xyz(0.0, 0.0, 2.0)));
        for (name, z) in [("Near Desk", -1.0), ("Far Wall", -12.0)] {
            app.world_mut()
                .spawn((marker(name, 0), Transform::from_xyz(1.5, 0.0, z)));
        }
        app.update();
        let mut query = app.world_mut().query::<&Text>();
        let plates: Vec<_> = query
            .iter(app.world_mut())
            .map(|text| text.0.clone())
            .collect();
        assert!(plates.iter().any(|name| name == "Near Desk"), "{plates:?}");
        assert!(!plates.iter().any(|name| name == "Far Wall"), "{plates:?}");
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
