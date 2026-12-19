//! Each 3D texture view with `clear: "sky"` shows the game sky in its own direction.

use phi_core::{Color, Entity, Quat, Transform3D, Vec3, World};
use phi_render::FrameDesc;
use phi_render_wgpu::{HeadlessRenderer, RenderTextureReadback};
use phi_scene::{
    CameraClear, ClipPlane, RenderTextureId, RenderTextureSize, RenderTextures, TextureCamera3D,
};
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

#[test]
fn a_texture_view_with_a_colour_clear_has_no_sky() {
    let mut world = world(RAY_SKY, json!({}), json!({}));
    let [target] = targets(&mut world, &["view"])[..] else {
        unreachable!()
    };
    let clear = Color::rgb(0.25, 0.5, 0.75);
    camera(
        &mut world,
        TextureCamera3D {
            clear: CameraClear::Color(clear),
            ..TextureCamera3D::new(target)
        },
        0.0,
    );
    let frame = FrameDesc::extract(&world);
    for level in LEVELS {
        let mut renderer = HeadlessRenderer::new_with_level(SIZE, SIZE, Some(level)).unwrap();
        renderer.render_to_rgba8(&frame, None).unwrap();

        let texture = renderer.read_render_texture(target).unwrap();

        for pixel in texture.pixels {
            for (actual, expected) in pixel.into_iter().zip(clear.to_array()) {
                assert!((actual - expected).abs() < 0.01, "{level:?}: {pixel:?}");
            }
        }
    }
}

#[test]
fn a_portal_view_with_a_clip_plane_shows_the_sky_of_the_same_camera_with_no_clip_plane() {
    let mut world = world(RAY_SKY, json!({}), json!({}));
    let [open, portal] = targets(&mut world, &["open", "portal"])[..] else {
        unreachable!()
    };
    let angle = 0.6;
    camera(&mut world, TextureCamera3D::new(open), angle);
    camera(
        &mut world,
        TextureCamera3D {
            clip_plane: Some(ClipPlane {
                point: Vec3::new(0.0, 0.0, -2.0),
                normal: Vec3::new(0.4, 0.3, -1.0),
            }),
            ..TextureCamera3D::new(portal)
        },
        angle,
    );
    let frame = FrameDesc::extract(&world);
    for level in LEVELS {
        let mut renderer = HeadlessRenderer::new_with_level(SIZE, SIZE, Some(level)).unwrap();
        renderer.render_to_rgba8(&frame, None).unwrap();

        let open = renderer.read_render_texture(open).unwrap();
        let portal = renderer.read_render_texture(portal).unwrap();

        assert!(
            open.pixels == portal.pixels,
            "{level:?}: the clip plane bent the sky"
        );
    }
}
