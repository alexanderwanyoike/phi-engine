//! A 2D camera with `clear: "sky"` draws the game sky with the world position of each pixel.

use phi_asset::MemoryReader;
use phi_core::{Vec2, World};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::{Camera2D, CameraClear};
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
