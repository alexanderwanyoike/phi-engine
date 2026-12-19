use phi_core::{Quat, Transform3D, Vec3, World};
use phi_render::{FrameDesc, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::{DirectionalLight, Mesh3D};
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

fn texels(renderer: &mut HeadlessRenderer, world: &World) -> [[u8; 3]; 2] {
    let pixels = renderer
        .render_to_rgba8(&FrameDesc::extract(world), None)
        .unwrap();
    [
        sample(&pixels, WIDTH / 2 - TEXEL_OFFSET),
        sample(&pixels, WIDTH / 2 + TEXEL_OFFSET),
    ]
}

#[test]
fn a_normal_scale_of_0_equals_no_map_and_a_negative_scale_turns_the_ridge_inside_out() {
    for level in LEVELS {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let flat = texels(
            &mut renderer,
            &ridge_world(json!({"normal_texture": NORMAL, "normal_scale": 0.0}), true),
        );
        let plain = texels(&mut renderer, &ridge_world(json!({}), true));
        for (actual, expected) in flat.into_iter().zip(plain) {
            assert!(
                actual.iter().zip(expected).all(|(a, e)| a.abs_diff(e) <= 1),
                "{level:?}: a scale of 0 gives {actual:?}, no map gives {expected:?}"
            );
        }
        let inside_out = left_minus_right(
            &mut renderer,
            &ridge_world(
                json!({"normal_texture": NORMAL, "normal_scale": -1.0}),
                true,
            ),
        );
        assert!(
            inside_out < -60,
            "{level:?}: with a scale of -1 and the sun on the left, the right side is not brighter: {inside_out}"
        );
    }
}

#[test]
fn the_back_face_of_a_double_sided_ridge_is_a_valley() {
    for level in LEVELS {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let mut world = ridge_world(
            json!({"normal_texture": NORMAL, "double_sided": true}),
            true,
        );
        turn_plane(
            &mut world,
            Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2),
        );
        let back = left_minus_right(&mut renderer, &world);
        // From behind, the left texel still shows on the left, but the bump is a dent, so the
        // side that faced the sun now faces away from it.
        assert!(
            back < -60,
            "{level:?}: the back face with the sun on the left does not light the right side: {back}"
        );
    }
}

fn turn_plane(world: &mut World, rotation: Quat) {
    let entity = world
        .query::<Mesh3D>()
        .first()
        .map(|(entity, _)| *entity)
        .unwrap();
    world
        .get_component_mut::<Transform3D>(entity)
        .unwrap()
        .rotation = rotation;
}

const GREEN_UP: &str = "assets/green-up.png";
/// Both texels lean to the top of the image, which glTF names green up: (0, 0.6, 0.8).
const TILT_UP: [u8; 8] = [128, 204, 230, 255, 128, 204, 230, 255];

/// The brightness of the middle of the green-up plane under a sun from above, less the
/// brightness under a sun from below.
fn top_lit_minus_bottom_lit(renderer: &mut HeadlessRenderer, mut world: World) -> i32 {
    let mut centre = |down: f32| {
        world.insert_resource(DirectionalLight {
            direction: Vec3::new(0.0, down, -1.0).normalize(),
            intensity: 1.0,
            ..Default::default()
        });
        let pixels = renderer
            .render_to_rgba8(&FrameDesc::extract(&world), None)
            .unwrap();
        brightness(sample(&pixels, WIDTH / 2))
    };
    centre(-1.0) - centre(1.0)
}

#[test]
fn green_leans_the_normal_to_the_top_of_the_image_on_the_built_in_plane() {
    for level in LEVELS {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let mut world = plane_world(
            &[(GREEN_UP, TILT_UP)],
            material(0.0, 0.8, json!({"normal_texture": GREEN_UP})),
        );
        light(&mut world, 0.0, 0.05);
        // The plane shows its image upright: u grows to the right and v grows down.
        let difference = top_lit_minus_bottom_lit(&mut renderer, world);
        assert!(
            difference > 60,
            "{level:?}: a sun from above does not light the green-up plane more: {difference}"
        );
    }
}

#[test]
fn a_mirrored_plane_keeps_its_green_up_bumps_on_full_and_standard() {
    for level in LEVELS {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let mut world = plane_world(
            &[(GREEN_UP, TILT_UP)],
            material(0.0, 0.8, json!({"normal_texture": GREEN_UP})),
        );
        light(&mut world, 0.0, 0.05);
        let entity = world
            .query::<Mesh3D>()
            .first()
            .map(|(entity, _)| *entity)
            .unwrap();
        // A negative x scale shows the image mirrored, but its top stays at the top.
        world
            .get_component_mut::<Transform3D>(entity)
            .unwrap()
            .scale = Vec3::new(-2.0, 2.0, 2.0);
        let difference = top_lit_minus_bottom_lit(&mut renderer, world);
        assert!(
            difference > 60,
            "{level:?}: a sun from above does not light the mirrored green-up plane more: {difference}"
        );
    }
}
