//! Ground each foot in the ambient light of the office. Project the posed
//! ankle onto the floor in its actor's space, including during a lift ride.
use super::{Avatar, character::DemoModel, travel::Travel};
use crate::building::{
    materials::image,
    scene::{PlayerSeatDrop, SeatedAgent},
};
use bevy::{animation::AnimatedBy, light::NotShadowCaster, prelude::*};

#[derive(Component)]
pub(super) struct FootContact(Entity);

#[derive(Resource)]
pub(super) struct ContactArt(Handle<Mesh>, Handle<StandardMaterial>);

pub(super) fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut pixels = Vec::with_capacity(32 * 32 * 4);
    for y in 0..32 {
        for x in 0..32 {
            let radius = (Vec2::new(x as f32, y as f32) - Vec2::splat(15.5)) / 15.5;
            let density = (1. - radius.length_squared()).max(0.);
            pixels.extend_from_slice(&[11, 9, 16, (158. * density * density) as u8]);
        }
    }
    let ink = materials.add(StandardMaterial {
        base_color_texture: Some(images.add(image(32, 32, pixels, true, false))),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    commands.insert_resource(ContactArt(
        meshes.add(Plane3d::default().mesh().size(1., 1.)),
        ink,
    ));
}

pub(super) fn attach(
    mut commands: Commands,
    art: Res<ContactArt>,
    joints: Query<(Entity, &Name), Added<AnimatedBy>>,
    parents: Query<&ChildOf>,
    actors: Query<(), With<DemoModel>>,
) {
    for (foot, name) in &joints {
        if !matches!(name.as_str(), "foot_l" | "foot_r") {
            continue;
        }
        let Some(actor) = parents.iter_ancestors(foot).find(|id| actors.contains(*id)) else {
            continue;
        };
        commands.spawn((
            ChildOf(actor),
            FootContact(foot),
            Mesh3d(art.0.clone()),
            MeshMaterial3d(art.1.clone()),
            Transform::default(),
            Visibility::Hidden,
            NotShadowCaster,
            Pickable::IGNORE,
        ));
    }
}

pub(super) fn project(
    travel: Res<Travel>,
    seat: Res<PlayerSeatDrop>,
    actors: Query<(Has<Avatar>, Option<&SeatedAgent>), With<DemoModel>>,
    bones: Query<(&Transform, &ChildOf), Without<FootContact>>,
    mut contacts: Query<(&FootContact, &ChildOf, &mut Transform, &mut Visibility)>,
) {
    for (foot, parent, mut shadow, mut visibility) in &mut contacts {
        let Ok((player, agent)) = actors.get(parent.parent()) else {
            continue;
        };
        let drop = if player {
            seat.drop
        } else {
            agent.map_or(0., |a| a.drop)
        };
        // The GLB roots include the unit conversion and basis rotation.
        let mut joint = foot.0;
        let mut ankle = Vec3::ZERO;
        while joint != parent.parent() {
            let Ok((pose, next)) = bones.get(joint) else {
                break;
            };
            ankle = pose.transform_point(ankle);
            joint = next.parent();
        }
        let height = (ankle.y - drop - 0.09).max(0.);
        let weight = (1. - height / 0.21).clamp(0., 1.);
        if joint != parent.parent() || weight < 0.1 || (player && travel.stairs.is_some()) {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        }
        visibility.set_if_neq(Visibility::Inherited);
        shadow.translation = Vec3::new(ankle.x, drop + 0.034, ankle.z + 0.058);
        shadow.scale = Vec3::new(0.39 * weight, 1., 0.61 * weight);
    }
}
