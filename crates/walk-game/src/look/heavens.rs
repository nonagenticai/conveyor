//! The sky vault and its clouds. The vault wears the same material as the
//! backdrop plate, so the photograph and the lighting changes reach both.
use crate::{
    building::materials::{Art, image},
    model::sky::vault::{self, Vault},
    world::lighting::Lighting,
};
use bevy::{asset::RenderAssetUsages, light::NotShadowCaster, mesh::PrimitiveTopology, prelude::*};

#[derive(Resource)]
pub(super) struct Clouds(Handle<StandardMaterial>);

fn mesh(shell: Vault) -> Mesh {
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, shell.points)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, shell.colors)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, shell.uvs)
    .with_computed_flat_normals()
}

/// Built once, as soon as the material library exists.
pub(super) fn raise(
    mut commands: Commands,
    art: Option<Res<Art>>,
    raised: Option<Res<Clouds>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let (Some(art), None) = (art, raised) else {
        return;
    };
    let clouds = materials.add(StandardMaterial {
        base_color_texture: Some(images.add(image(
            1024,
            256,
            vault::clouds(1024, 256),
            true,
            false,
        ))),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        // First of the blended layers: behind the glass and the rain.
        depth_bias: -800.,
        ..default()
    });
    for (shell, material) in [
        (vault::vault(), art.city.clone()),
        (vault::canopy(), clouds.clone()),
    ] {
        commands.spawn((
            Mesh3d(meshes.add(mesh(shell))),
            MeshMaterial3d(material),
            NotShadowCaster,
            Pickable::IGNORE,
        ));
    }
    commands.insert_resource(Clouds(clouds));
}

pub(super) fn weather(
    clouds: Option<Res<Clouds>>,
    lighting: Res<Lighting>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let Some(clouds) = clouds else {
        return;
    };
    // Town light catches the undersides after the sun has gone.
    let night = lighting.night.blend();
    let color = Color::linear_rgb(1. - 0.88 * night, 1. - 0.87 * night, 1. - 0.79 * night);
    if materials
        .get(&clouds.0)
        .is_some_and(|material| material.base_color != color)
        && let Some(mut material) = materials.get_mut(&clouds.0)
    {
        material.base_color = color;
    }
}
