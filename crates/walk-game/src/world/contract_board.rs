//! The guest's physical contract board on Operations 1: a dark glass stand
//! with a drawn face and light beams to the desks the sample contract touches.
//! It opens the local demo contract. A signed-in session has no board.
use bevy::asset::RenderAssetUsages;
use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use super::monitor::glyph;
use super::{
    ActiveFloor, Avatar, Boom, BuildingData, FloorCollision, FloorRoot, LookStats, Selection,
    WorldPrompt,
};
use crate::building::materials::image;
use crate::building::scene::FigureMarker;
use crate::building::{colleague_body, plan_floor};
use crate::model::collision::{AVATAR_RADIUS, COLLEAGUE_RADIUS, CharacterBody, CollisionMap};
use crate::model::mission::{
    BOARD, BOARD_SIZE, BOARD_YAW, DESK_ROOM, Facts, HOME, Mission, board_normal, board_solid,
    board_stand, reads_board,
};
use crate::model::navigation::ClickWalk;
use crate::model::seating::PlayerSeat;
use crate::model::simulation::{Press, Presses};
use crate::platform::runtime;
use crate::ui::render::KeyboardCapture;
use crate::ui::render::focus::UiKey;
use crate::ui::render::widgets::modal::ModalStack;

const HINT: &str = "E  Open Contract 813";
/// How close to the stand a walk must end to count as a visit.
const ARRIVAL: f32 = 0.45;
/// The board's centre above the slab.
const CENTRE: f32 = 1.33;
/// Customer home, domain modelling and the engineering team.
const LINKED: [&str; 3] = ["customer", "op8", "team2"];

const CYAN: [u8; 3] = [92, 240, 255];
const PINK: [u8; 3] = [255, 92, 190];
const GREEN: [u8; 3] = [112, 255, 168];
const INK: [u8; 3] = [232, 246, 255];
const GLASS: [u8; 3] = [7, 12, 25];

#[derive(Component)]
pub(super) struct ContractBoard;

/// The visitor's current business with the board.
#[derive(Resource, Default)]
pub(super) struct BoardVisit {
    /// Close enough to read it, with nothing else holding the prompt.
    near: bool,
    /// Walking over after a click from farther away.
    approaching: bool,
    open: bool,
}

#[derive(Clone)]
pub(super) struct Kit {
    cube: Handle<Mesh>,
    face: Handle<Mesh>,
    frame: Handle<Mesh>,
    beams: Handle<Mesh>,
    glass: Handle<StandardMaterial>,
    print: Handle<StandardMaterial>,
    neon: Handle<StandardMaterial>,
    light: Handle<StandardMaterial>,
}

/// Attach the board to every guest Operations 1 root, including a preview seen
/// from the stairs, and take it away with its solid when a session starts.
#[allow(clippy::too_many_arguments)]
pub(super) fn sync(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    active: Res<ActiveFloor>,
    building: Res<BuildingData>,
    mut colliders: ResMut<CollisionMap>,
    mut look: ResMut<LookStats>,
    mut roots: Query<(Entity, &FloorRoot, &mut FloorCollision)>,
    boards: Query<(Entity, &ChildOf), With<ContractBoard>>,
    avatar: Query<&Transform, With<Avatar>>,
    mut kit: Local<Option<Kit>>,
) {
    let guest = runtime::demo_available();
    let solid = board_solid();
    for (root, floor, mut saved) in &mut roots {
        if floor.level != HOME {
            continue;
        }
        let board = boards.iter().find(|(_, parent)| parent.parent() == root);
        let here = active.level == HOME;
        match (board, guest) {
            (None, true) => {
                // Never close the glass around a visitor who is standing there.
                let occupied = here
                    && avatar.single().is_ok_and(|pose| {
                        let p = pose.translation;
                        solid.expand(AVATAR_RADIUS + 0.05).contains(p.x, p.z)
                    });
                if occupied {
                    continue;
                }
                let kit = kit.get_or_insert_with(|| {
                    build(&mut meshes, &mut materials, &mut images, &building)
                });
                spawn(&mut commands, root, kit);
                saved.0.add(solid);
                if here {
                    colliders.add(solid);
                    look.colliders = colliders.len();
                }
            }
            (Some((board, _)), false) => {
                commands.entity(board).despawn();
                saved.0.solids.retain(|other| *other != solid);
                if here {
                    colliders.solids.retain(|other| *other != solid);
                    look.colliders = colliders.len();
                }
            }
            _ => {}
        }
    }
}

fn spawn(commands: &mut Commands, root: Entity, kit: &Kit) {
    let board = commands
        .spawn((
            ContractBoard,
            Transform::from_xyz(BOARD.x, 0., BOARD.y)
                .with_rotation(Quat::from_rotation_y(BOARD_YAW)),
            Visibility::default(),
        ))
        .observe(on_click)
        .id();
    commands.entity(root).add_child(board);
    let (w, h) = (BOARD_SIZE.x, BOARD_SIZE.y);
    let foot = w * 0.5 - 0.24;
    commands.entity(board).with_children(|parent| {
        for (at, size) in [
            (Vec3::new(0., CENTRE, 0.), Vec3::new(w, h, 0.05)),
            (Vec3::new(-foot, 0.32, 0.), Vec3::new(0.05, 0.62, 0.05)),
            (Vec3::new(foot, 0.32, 0.), Vec3::new(0.05, 0.62, 0.05)),
            (Vec3::new(-foot, 0.015, 0.), Vec3::new(0.12, 0.03, 0.42)),
            (Vec3::new(foot, 0.015, 0.), Vec3::new(0.12, 0.03, 0.42)),
        ] {
            parent.spawn((
                Mesh3d(kit.cube.clone()),
                MeshMaterial3d(kit.glass.clone()),
                Transform::from_translation(at).with_scale(size),
            ));
        }
        parent.spawn((
            Mesh3d(kit.face.clone()),
            MeshMaterial3d(kit.print.clone()),
            Transform::from_xyz(0., CENTRE, 0.028),
            NotShadowCaster,
        ));
        for (mesh, material) in [(&kit.frame, &kit.neon), (&kit.beams, &kit.light)] {
            parent.spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform::default(),
                NotShadowCaster,
                Pickable::IGNORE,
            ));
        }
    });
}

fn on_click(
    mut click: On<PointerClick>,
    active: Res<ActiveFloor>,
    seat: Res<PlayerSeat>,
    mut visit: ResMut<BoardVisit>,
    mut walk: ResMut<ClickWalk>,
    mut prompt: ResMut<WorldPrompt>,
    mut selection: ResMut<Selection>,
) {
    click.propagate(false);
    if active.level != HOME || !seat.walks() {
        return;
    }
    if visit.near {
        visit.open = true;
    } else {
        selection.room = None;
        prompt.clear_dialogue();
        walk.request(HOME, board_stand());
        visit.approaching = true;
    }
}

/// Take E or Use before the floor's own handler while the board holds the prompt.
pub(super) fn claim(mut presses: ResMut<Presses>, mut visit: ResMut<BoardVisit>) {
    if !visit.near || presses.0.is_empty() {
        return;
    }
    let before = presses.0.len();
    presses.0.retain(|press| !matches!(press, Press::Interact));
    visit.open |= presses.0.len() < before;
}

/// Offer the board on the standard prompt. A colleague, the lift, the stairs
/// and a walk in progress keep theirs. The desk behind the glass gives way.
#[allow(clippy::too_many_arguments)]
pub(super) fn offer(
    mut commands: Commands,
    active: Res<ActiveFloor>,
    capture: Res<KeyboardCapture>,
    stack: Res<ModalStack>,
    selection: Res<Selection>,
    seat: Res<PlayerSeat>,
    boom: Res<Boom>,
    walk: Res<ClickWalk>,
    avatar: Query<&Transform, With<Avatar>>,
    boards: Query<(), With<ContractBoard>>,
    keys: Query<(Entity, &UiKey)>,
    mut prompt: ResMut<WorldPrompt>,
    mut visit: ResMut<BoardVisit>,
) {
    let position = avatar.single().ok().map(|pose| pose.translation.xz());
    let forward = (Quat::from_rotation_y(boom.yaw) * Vec3::NEG_Z).xz();
    let free = active.level == HOME
        && !boards.is_empty()
        && !capture.blocked
        && stack.top().is_none()
        && selection.room.is_none()
        && seat.walks()
        && prompt.speaking.is_none()
        && prompt.nearby.is_none()
        && (prompt.hint.is_empty() || prompt.station_target.is_some())
        && position.is_some_and(reads_board);
    let near = free && (!boom.first_person || forward.dot(board_normal()) < -0.5);
    if visit.near != near {
        visit.near = near;
    }
    if near {
        prompt.station_target = None;
        if prompt.hint != HINT {
            prompt.hint = HINT.into();
        }
    }
    // A cancelled walk also has no target left: only reaching the stand counts, whichever way
    // a first-person visitor faces.
    let ended = visit.approaching && walk.target(active.level).is_none();
    let arrived = ended && position.is_some_and(|at| at.distance(board_stand()) < ARRIVAL);
    if ended {
        visit.approaching = false;
    }
    if (visit.open && near) || (arrived && free) {
        // The HUD's Demo button owns opening the sample contract.
        if let Some((entity, _)) = keys.iter().find(|(_, key)| key.0 == "hud.demo") {
            commands.trigger(Activate { entity });
        }
    }
    if visit.open {
        visit.open = false;
    }
}

/// Feed the mission what the world shows, and plan its trail while walking.
#[allow(clippy::too_many_arguments)]
pub(super) fn track(
    time: Res<Time>,
    active: Res<ActiveFloor>,
    building: Res<BuildingData>,
    stack: Res<ModalStack>,
    colliders: Res<CollisionMap>,
    avatar: Query<&Transform, With<Avatar>>,
    figures: Query<(&Transform, &FigureMarker), Without<Avatar>>,
    lines: Query<(&UiKey, &Text)>,
    mut mission: ResMut<Mission>,
    mut desk: Local<Option<Vec2>>,
    mut guest: Local<bool>,
) {
    if !runtime::demo_available() {
        if std::mem::take(&mut *guest) {
            *mission = default();
        }
        return;
    }
    *guest = true;
    let Ok(pose) = avatar.single() else {
        return;
    };
    let desk = *desk.get_or_insert_with(|| {
        plan_floor(&building.0, HOME)
            .and_then(|plan| {
                let station = plan.stations.iter().find(|s| s.room == DESK_ROOM)?;
                let body = colleague_body(station);
                Some(Vec2::new(body.x, body.z))
            })
            .unwrap_or_else(board_stand)
    });
    // The contract view publishes its own progress line while it is on screen.
    let progress = stack
        .is_open("showcase")
        .then(|| {
            lines
                .iter()
                .find(|(key, _)| key.0 == "showcase.bdd.progress")
        })
        .flatten()
        .map(|(_, text)| text.0.as_str());
    let facts = Facts {
        floor: active.level,
        position: pose.translation.xz(),
        contract_open: progress.is_some(),
        cleared: progress.is_some_and(|line| line.contains("4 / 4")),
        desk: Some(desk),
    };
    mission.observe(&facts, time.delta_secs());
    if stack.top().is_some() {
        return;
    }
    let people: Vec<_> = figures
        .iter()
        .filter(|(_, figure)| figure.level == active.level)
        .map(|(pose, _)| CharacterBody {
            x: pose.translation.x,
            z: pose.translation.z,
            radius: COLLEAGUE_RADIUS,
        })
        .collect();
    mission.route(&facts, &colliders, &people);
}

fn build(
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
    building: &BuildingData,
) -> Kit {
    let print = images.add(image(W as u32, H as u32, face(), true, false));
    Kit {
        cube: meshes.add(Cuboid::new(1., 1., 1.)),
        face: meshes.add(Rectangle::new(BOARD_SIZE.x, BOARD_SIZE.y)),
        frame: meshes.add(frame()),
        beams: meshes.add(beams(building)),
        glass: materials.add(StandardMaterial {
            base_color: Color::srgb_u8(GLASS[0], GLASS[1], GLASS[2]),
            perceptual_roughness: 0.16,
            ..default()
        }),
        print: materials.add(StandardMaterial {
            base_color_texture: Some(print.clone()),
            emissive_texture: Some(print),
            emissive: LinearRgba::rgb(0.95, 0.95, 0.95),
            perceptual_roughness: 0.16,
            ..default()
        }),
        neon: materials.add(StandardMaterial {
            unlit: true,
            fog_enabled: false,
            ..default()
        }),
        light: materials.add(StandardMaterial {
            alpha_mode: AlphaMode::Add,
            unlit: true,
            fog_enabled: false,
            cull_mode: None,
            ..default()
        }),
    }
}

/// Coloured quads batched into one draw.
#[derive(Default)]
struct Quads {
    positions: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl Quads {
    /// Corners run counter-clockwise as seen from the front.
    fn add(&mut self, corners: [Vec3; 4], colors: [Vec4; 4]) {
        let base = self.positions.len() as u32;
        self.positions.extend(corners.map(|p| p.to_array()));
        self.colors.extend(colors.map(|c| c.to_array()));
        self.indices
            .extend([0, 1, 2, 0, 2, 3].map(|index| base + index));
    }

    fn mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_NORMAL,
            vec![Vec3::Z.to_array(); self.positions.len()],
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        .with_inserted_indices(Indices::U32(self.indices))
    }
}

fn glow(color: [u8; 3], strength: f32) -> Vec4 {
    let linear = LinearRgba::from(Color::srgb_u8(color[0], color[1], color[2]));
    Vec4::new(
        linear.red * strength,
        linear.green * strength,
        linear.blue * strength,
        1.,
    )
}

/// A neon tube with cut corners, cyan on the left and pink on the right.
/// Values above one feed the bloom pass.
fn frame() -> Mesh {
    let (x, y, cut) = (BOARD_SIZE.x * 0.5 - 0.03, BOARD_SIZE.y * 0.5 - 0.03, 0.13);
    let outline = [
        Vec2::new(-x + cut, -y),
        Vec2::new(x - cut, -y),
        Vec2::new(x, -y + cut),
        Vec2::new(x, y - cut),
        Vec2::new(x - cut, y),
        Vec2::new(-x + cut, y),
        Vec2::new(-x, y - cut),
        Vec2::new(-x, -y + cut),
    ];
    let mut quads = Quads::default();
    for (i, &a) in outline.iter().enumerate() {
        let b = outline[(i + 1) % outline.len()];
        let along = (b - a).normalize_or_zero();
        let side = along.perp() * 0.013;
        let (a, b) = (a - along * 0.005, b + along * 0.005);
        let at = |p: Vec2| Vec3::new(p.x, CENTRE + p.y, 0.034);
        let tint = |p: Vec2| glow(CYAN, 1.7).lerp(glow(PINK, 1.7), (p.x / x + 1.) * 0.5);
        quads.add(
            [at(a - side), at(b - side), at(b + side), at(a + side)],
            [tint(a), tint(b), tint(b), tint(a)],
        );
    }
    quads.mesh()
}

/// Thin crossed ribbons from the board's right edge to the linked desks. They
/// are additive geometry, not lights.
fn beams(building: &BuildingData) -> Mesh {
    let mut quads = Quads::default();
    let Some(plan) = plan_floor(&building.0, HOME) else {
        return quads.mesh();
    };
    let into_board = Quat::from_rotation_y(-BOARD_YAW);
    for (i, (room, color)) in LINKED.into_iter().zip([CYAN, PINK, GREEN]).enumerate() {
        let Some(station) = plan.stations.iter().find(|s| s.room == room) else {
            continue;
        };
        let from = Vec3::new(
            BOARD_SIZE.x * 0.5 - 0.03,
            CENTRE + 0.42 - i as f32 * 0.3,
            0.034,
        );
        let to = into_board
            * Vec3::new(
                station.x - BOARD.x,
                station.kind.height() + 0.05,
                station.z - BOARD.y,
            );
        let along = (to - from).normalize_or_zero();
        let flat = along.cross(Vec3::Y).normalize_or_zero();
        let upright = flat.cross(along);
        for axis in [flat, upright] {
            for (half, start, end) in [(0.007, 0.85, 0.5), (0.035, 0.12, 0.04)] {
                let side = axis * half;
                let (near, far) = (glow(color, start), glow(color, end));
                quads.add(
                    [from - side, to - side, to + side, from + side],
                    [near, far, far, near],
                );
            }
        }
        // A small landing mark on the desk's highest edge.
        let (x, z) = (Vec3::X * 0.09, Vec3::Z * 0.09);
        quads.add([to - x, to + z, to + x, to - z], [glow(color, 0.7); 4]);
    }
    quads.mesh()
}

const W: i32 = 1024;
const H: i32 = 768;

/// A small RGBA canvas for the board's face.
struct Painter(Vec<u8>);

impl Painter {
    fn dot(&mut self, x: i32, y: i32, color: [u8; 3]) {
        if (0..W).contains(&x) && (0..H).contains(&y) {
            let at = ((y * W + x) * 4) as usize;
            self.0[at..at + 3].copy_from_slice(&color);
        }
    }

    fn fill(&mut self, [x, y, w, h]: [i32; 4], color: [u8; 3]) {
        for row in y..y + h {
            for col in x..x + w {
                self.dot(col, row, color);
            }
        }
    }

    fn outline(&mut self, [x, y, w, h]: [i32; 4], line: i32, color: [u8; 3]) {
        self.fill([x, y, w, line], color);
        self.fill([x, y + h - line, w, line], color);
        self.fill([x, y, line, h], color);
        self.fill([x + w - line, y, line, h], color);
    }

    fn text(&mut self, x: i32, y: i32, scale: i32, text: &str, color: [u8; 3]) {
        for (i, c) in text.bytes().enumerate() {
            let columns = if c == b'#' {
                [20, 127, 20, 127, 20]
            } else {
                glyph(c)
            };
            for (col, bits) in (0..).zip(columns) {
                for row in 0..7 {
                    if bits >> row & 1 == 1 {
                        let left = x + (i as i32 * 6 + col) * scale;
                        self.fill([left, y + row * scale, scale, scale], color);
                    }
                }
            }
        }
    }

    fn centred(&mut self, area: [i32; 4], y: i32, scale: i32, text: &str, color: [u8; 3]) {
        let width = (text.len() as i32 * 6 - 1) * scale;
        self.text(area[0] + (area[2] - width) / 2, y, scale, text, color);
    }

    /// Head and shoulders on an evidence photograph.
    fn portrait(&mut self, [x, y, w, h]: [i32; 4], color: [u8; 3]) {
        let (cx, head) = (x + w / 2, y + h * 2 / 5);
        for row in y..y + h {
            for col in x..x + w {
                let (dx, dy) = (col - cx, row - head);
                let face = dx * dx + dy * dy < 19 * 19;
                let (sx, sy) = (dx, row - (y + h));
                let shoulders = sx * sx * 9 + sy * sy * 16 < 36 * 36 * 16;
                if face || shoulders {
                    self.dot(col, row, color);
                }
            }
        }
    }
}

fn face() -> Vec<u8> {
    let mut art = Painter([GLASS[0], GLASS[1], GLASS[2], 255].repeat((W * H) as usize));
    for x in (32..W).step_by(32) {
        art.fill([x, 0, 1, H], [12, 22, 42]);
    }
    for y in (32..H).step_by(32) {
        art.fill([0, y, W, 1], [12, 22, 42]);
    }
    art.text(76, 54, 11, "CONTRACT #813", INK);
    art.text(76, 152, 7, "USER AUTHENTICATION", CYAN);
    art.fill([76, 218, 872, 4], PINK);

    let clauses = [
        ("GIVEN", "AN ACCOUNT", CYAN),
        ("WHEN", "THEY SIGN IN", PINK),
        ("THEN", "ACCESS IS SAFE", GREEN),
    ];
    // Wires first, so every card and clause covers its own ends.
    for i in 0..4 {
        let from = 161 + i * 234;
        let to = 212 + i * 200;
        let turn = 424 + (i % 2) * 14;
        art.fill([from, 370, 4, turn - 370], [150, 60, 128]);
        art.fill(
            [from.min(to), turn, (from - to).abs() + 4, 4],
            [150, 60, 128],
        );
        art.fill([to, turn, 4, 480 - turn], [150, 60, 128]);
    }
    art.fill([76, 550, 872, 4], [62, 150, 176]);
    for (i, name) in (0..).zip(["SIGN IN", "WRONG KEY", "LOCKED", "EXPIRED"]) {
        let card = [76 + i * 234, 246, 170, 152];
        art.fill(card, [198, 212, 224]);
        let photo = [card[0] + 9, card[1] + 9, card[2] - 18, 102];
        art.fill(photo, [34, 52, 84]);
        art.portrait(
            photo,
            if i == 0 {
                [96, 214, 226]
            } else {
                [214, 122, 168]
            },
        );
        art.centred(card, card[1] + 122, 3, name, [16, 24, 42]);
    }
    for (i, (word, line, color)) in (0..).zip(clauses) {
        let area = [76 + i * 301, 472, 270, 160];
        art.fill(area, [11, 22, 44]);
        art.outline(area, 5, color);
        art.centred(area, area[1] + 36, 8, word, color);
        art.centred(area, area[1] + 116, 3, line, INK);
    }
    art.text(76, 676, 5, "LOCAL DEMO / 4 SCENARIOS", [176, 200, 224]);
    art.0
}
