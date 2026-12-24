//! A 2D camera with `clear: "sky"` draws the game sky with the world position of each pixel.

use phi_asset::MemoryReader;
use phi_core::{Transform2D, Vec2, World};
use phi_render::{FrameDesc, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::{
    Camera2D, CameraClear, RenderTextureSize, RenderTextures, TextureCamera2D, CAMERA_LIMITS,
};
use serde_json::json;

use super::sky_world::{render, sky_world};
use super::{HEIGHT, LEVELS, WIDTH};

const PARALLAX_SKY: &str = include_str!("../fixtures/skies/parallax.wesl");
/// The world units in the height of the view.
const HALF_HEIGHT: f32 = 3.0;

fn look(world: &mut World, x: f32) {
    world.insert_resource(Camera2D {
        position: Vec2::new(x, 0.0),
        half_height: HALF_HEIGHT,
        clear: CameraClear::Sky,
        ..Default::default()
    });
}

/// The first bright column of the middle row.
fn edge(pixels: &[u8]) -> Option<u32> {
    let row = (HEIGHT / 2 * WIDTH * 4) as usize;
    (0..WIDTH).find(|x| pixels[row + *x as usize * 4] > 128)
}

#[test]
fn a_2d_parallax_sky_moves_by_a_quarter_of_the_camera_move() {
    let mut world = sky_world(MemoryReader::default(), PARALLAX_SKY, json!({}), json!({}));
    let pixels_per_unit = HEIGHT as f32 / (2.0 * HALF_HEIGHT);
    for level in LEVELS {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let mut draw = |x| {
            look(&mut world, x);
            edge(&render(&mut renderer, &world))
        };

        let still = draw(0.0);
        let moved = draw(4.0);

        // The camera moves 4 units, so a sprite moves 32 pixels and the sky moves 8.
        let sky_move = (pixels_per_unit * 4.0 * 0.25) as u32;
        assert_eq!(
            (still, moved),
            (Some(WIDTH / 2), Some(WIDTH / 2 - sky_move)),
            "{level:?}"
        );
    }
}

#[test]
fn the_main_2d_sky_has_the_smallest_half_height_of_the_sprites() {
    let mut world = sky_world(MemoryReader::default(), PARALLAX_SKY, json!({}), json!({}));
    for level in LEVELS {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let mut draw = |half_height| {
            world.insert_resource(Camera2D {
                position: Vec2::new(1.0, 0.0),
                half_height,
                clear: CameraClear::Sky,
                ..Default::default()
            });
            edge(&render(&mut renderer, &world))
        };

        // The sprites draw a half height of 0.1 as the limit 0.5. At the limit, the sky edge is
        // 0.25 units left of the view centre, at 48 pixels a unit, so 12 pixels.
        let limit = CAMERA_LIMITS.min_half_height;
        let edges = (draw(0.1), draw(limit));
        assert_eq!(
            edges,
            (Some(WIDTH / 2 - 12), Some(WIDTH / 2 - 12)),
            "{level:?}"
        );
    }
}

/// The first bright column of the middle row of a 2D texture view at `x` that clears to the sky.
fn texture_view_edge(level: RenderLevel, x: f32, half_height: f32) -> Option<u32> {
    let mut world = sky_world(MemoryReader::default(), PARALLAX_SKY, json!({}), json!({}));
    let textures =
        RenderTextures::new([("map".to_owned(), RenderTextureSize::Pixels(WIDTH, HEIGHT))].into())
            .unwrap();
    let target = textures.get("map").unwrap().0;
    world.insert_resource(textures);
    let camera = world.spawn();
    world.insert_component(
        camera,
        Transform2D {
            position: Vec2::new(x, 0.0),
            ..Default::default()
        },
    );
    world.insert_component(
        camera,
        TextureCamera2D {
            half_height,
            clear: CameraClear::Sky,
            ..TextureCamera2D::new(target)
        },
    );
    let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
    renderer
        .render_to_rgba8(&FrameDesc::extract(&world), None)
        .unwrap();
    let texture = renderer.read_render_texture(target).unwrap();
    let row = (HEIGHT / 2 * WIDTH) as usize;
    (0..WIDTH).find(|x| texture.pixels[row + *x as usize][0] > 0.5)
}

#[test]
fn a_2d_texture_view_that_clears_to_the_sky_shows_it_at_its_own_position() {
    for level in LEVELS {
        // The view is 4 units to the right, so its sky edge is 8 pixels left of the centre.
        assert_eq!(
            texture_view_edge(level, 4.0, HALF_HEIGHT),
            Some(WIDTH / 2 - 8),
            "{level:?}"
        );
    }
}

#[test]
fn a_2d_texture_view_keeps_a_half_height_below_the_limit_of_the_main_view() {
    for level in LEVELS {
        // The sky edge is 0.05 units left of the view centre. At 240 pixels a unit, that is 12
        // pixels. With the limit of the main view, it would be 2.4 pixels.
        assert_eq!(
            texture_view_edge(level, 0.2, 0.1),
            Some(WIDTH / 2 - 12),
            "{level:?}"
        );
    }
}
