//! Each 3D texture view with `clear: "sky"` shows the game sky in its own direction.

use phi_core::{Entity, Quat, Transform3D, World};
use phi_render::FrameDesc;
use phi_render_wgpu::{HeadlessRenderer, RenderTextureReadback};
use phi_scene::{RenderTextureId, RenderTextureSize, RenderTextures, TextureCamera3D};
use serde_json::json;

use super::{world, LEVELS, RAY_SKY};

const SIZE: u32 = 32;

/// Adds one render texture of `SIZE` for each name.
fn targets(world: &mut World, names: &[&str]) -> Vec<RenderTextureId> {
    let textures = RenderTextures::new(
        names
            .iter()
            .map(|name| ((*name).to_owned(), RenderTextureSize::Pixels(SIZE, SIZE)))
            .collect(),
    )
    .unwrap();
    let ids = names
        .iter()
        .map(|name| textures.get(name).unwrap().0)
        .collect();
    world.insert_resource(textures);
    ids
}

/// A texture camera at the origin that turns `angle` radians about +Y from -Z.
fn camera(world: &mut World, camera: TextureCamera3D, angle: f32) -> Entity {
    let entity = world.spawn();
    world.insert_component(
        entity,
        Transform3D {
            rotation: Quat::from_rotation_y(angle),
            ..Default::default()
        },
    );
    world.insert_component(entity, camera);
    entity
}

fn centre(texture: &RenderTextureReadback) -> [f32; 4] {
    texture.pixels[(texture.height / 2 * texture.width + texture.width / 2) as usize]
}

#[test]
fn two_texture_views_that_look_in_opposite_directions_show_different_colours_of_the_sky() {
    let mut world = world(RAY_SKY, json!({}), json!({}));
    let [east, west] = targets(&mut world, &["east", "west"])[..] else {
        unreachable!()
    };
    camera(
        &mut world,
        TextureCamera3D::new(east),
        -std::f32::consts::FRAC_PI_2,
    );
    camera(
        &mut world,
        TextureCamera3D::new(west),
        std::f32::consts::FRAC_PI_2,
    );
    let frame = FrameDesc::extract(&world);
    for level in LEVELS {
        let mut renderer = HeadlessRenderer::new_with_level(SIZE, SIZE, Some(level)).unwrap();
        renderer.render_to_rgba8(&frame, None).unwrap();

        let [east_red, ..] = centre(&renderer.read_render_texture(east).unwrap());
        let [west_red, ..] = centre(&renderer.read_render_texture(west).unwrap());

        // The ray sky is red where the ray points to +X.
        assert!(
            east_red > west_red + 0.5,
            "{level:?}: the east view has red {east_red} and the west view {west_red}"
        );
    }
}
