use phi_core::{Vec3, World};
use phi_render::{FrameDesc, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::DirectionalLight;
use serde_json::{json, Value};

use super::{
    pbr_maps::{light, material, plane_world},
    sample, HEIGHT, WIDTH,
};

const LEVELS: [RenderLevel; 2] = [RenderLevel::Full, RenderLevel::Standard];
const NORMAL: &str = "assets/normal.png";
/// The left texel leans to the left (minus u) and the right texel leans to the right, as the two
/// sides of a ridge. Each holds the linear normal (x, 0, 0.8) as (n + 1) / 2.
const RIDGE: [u8; 8] = [51, 128, 230, 255, 204, 128, 230, 255];
/// The plane is 2 units wide at 4 units from a camera with a 50 degree field of view, so the
/// texel centres at u = 0.25 and u = 0.75 are 24 pixels from the middle.
const TEXEL_OFFSET: u32 = 24;

/// The ridge plane with these extra map fields, under a sun that comes from the left or the right.
fn ridge_world(maps: Value, sun_from_left: bool) -> World {
    let mut world = plane_world(&[(NORMAL, RIDGE)], material(0.0, 0.8, maps));
    light(&mut world, 0.0, 0.05);
    let across = if sun_from_left { 1.0 } else { -1.0 };
    world.insert_resource(DirectionalLight {
        direction: Vec3::new(across, 0.0, -1.0).normalize(),
        intensity: 1.0,
        ..Default::default()
    });
    world
}

fn brightness(pixel: [u8; 3]) -> i32 {
    pixel.iter().map(|&value| i32::from(value)).sum()
}

/// The brightness of the left texel less the brightness of the right texel.
fn left_minus_right(renderer: &mut HeadlessRenderer, world: &World) -> i32 {
    let pixels = renderer
        .render_to_rgba8(&FrameDesc::extract(world), None)
        .unwrap();
    brightness(sample(&pixels, WIDTH / 2 - TEXEL_OFFSET))
        - brightness(sample(&pixels, WIDTH / 2 + TEXEL_OFFSET))
}

#[test]
fn the_bright_side_of_a_ridge_map_follows_the_sun_on_full_and_standard() {
    let maps = json!({"normal_texture": NORMAL});
    for level in LEVELS {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        assert_eq!(renderer.caps().level, level);
        let sun_left = left_minus_right(&mut renderer, &ridge_world(maps.clone(), true));
        let sun_right = left_minus_right(&mut renderer, &ridge_world(maps.clone(), false));
        assert!(
            sun_left > 60,
            "{level:?}: with the sun on the left, the left side is not brighter: {sun_left}"
        );
        assert!(
            sun_right < -60,
            "{level:?}: with the sun on the right, the right side is not brighter: {sun_right}"
        );
    }
}
