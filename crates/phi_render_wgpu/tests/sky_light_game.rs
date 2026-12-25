//! Tests that the sky light cubes show the game sky.
#![cfg(all(not(target_arch = "wasm32"), feature = "shader-composer"))]

use std::f32::consts::FRAC_PI_2;

use phi_core::{Color, Transform3D, Vec3, World};
use phi_render::RenderLevel;
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::{Camera3D, DirectionalLight, Environment, Material3D, Mesh3D, MeshShape3D};
use serde_json::json;

#[path = "support/sky_world.rs"]
mod sky_world;
use sky_world::{render, world};

const HALVES_SKY: &str = include_str!("fixtures/skies/halves.wesl");
const FRONT_BACK_SKY: &str = include_str!("fixtures/skies/front-back.wesl");
const FRONT_SKY: &str = include_str!("fixtures/skies/front.wesl");
const SUN_SKY: &str = include_str!("fixtures/skies/sun.wesl");
const WIDTH: u32 = 64;
const HEIGHT: u32 = 48;
const LEVELS: [RenderLevel; 2] = [RenderLevel::Full, RenderLevel::Standard];

/// A metal sphere of `roughness` in front of the camera, lit only by the sky light of the
/// two-colour `sky`. The cube of the sky world is far below the view.
fn sphere_world(sky: &str, roughness: f32) -> World {
    let mut world = world(sky, json!({}), json!({}));
    world.insert_resource(Camera3D {
        position: Vec3::new(0.0, 0.0, 4.0),
        target: Vec3::ZERO,
        ..Default::default()
    });
    world.insert_resource(DirectionalLight {
        intensity: 0.0,
        ..Default::default()
    });
    let environment = world.get_resource_mut::<Environment>().unwrap();
    environment.sky_ambient = Color::BLACK;
    environment.ground_ambient = Color::BLACK;
    environment.sky_light_intensity = 1.0;
    let sphere = world.spawn();
    world.insert_component(
        sphere,
        Transform3D::from_xyz(0.0, 0.0, 0.0).with_uniform_scale(2.0),
    );
    world.insert_component(
        sphere,
        Mesh3D::new(
            MeshShape3D::Sphere,
            Material3D::pbr(Color::WHITE, 1.0, roughness),
        ),
    );
    world
}

fn pixel(pixels: &[u8], x: u32, y: u32) -> [u8; 3] {
    let offset = ((y * WIDTH + x) * 4) as usize;
    pixels[offset..offset + 3].try_into().unwrap()
}

#[test]
fn a_smooth_sphere_reflects_the_two_colours_of_the_game_sky() {
    let world = sphere_world(HALVES_SKY, 0.0);
    for level in LEVELS {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let pixels = render(&mut renderer, &world);
        let [right_red, _, right_blue] = pixel(&pixels, WIDTH / 2 + 6, HEIGHT / 2);
        let [left_red, _, left_blue] = pixel(&pixels, WIDTH / 2 - 6, HEIGHT / 2);

        assert!(
            right_red > right_blue.saturating_add(60) && left_blue > left_red.saturating_add(60),
            "{level:?}: the sphere reflects {right_red}, {right_blue} on the right and \
             {left_red}, {left_blue} on the left"
        );
    }
}

#[test]
fn a_rough_sphere_gets_the_mean_colour_of_the_game_sky() {
    let world = sphere_world(HALVES_SKY, 1.0);
    for level in LEVELS {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let pixels = render(&mut renderer, &world);
        let [red, green, blue] = pixel(&pixels, WIDTH / 2, HEIGHT / 2);

        // The centre of the sphere faces the camera, so half of its light is red and half blue.
        assert!(
            red > 40 && red.abs_diff(blue) < red / 5 && green < red / 4,
            "{level:?}: the rough sphere is {red}, {green}, {blue}"
        );
    }
}

#[test]
fn a_rough_sphere_gets_the_sky_behind_the_camera_and_not_the_sky_behind_itself() {
    let world = sphere_world(FRONT_BACK_SKY, 1.0);
    for level in LEVELS {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let pixels = render(&mut renderer, &world);
        let [_, green, blue] = pixel(&pixels, WIDTH / 2, HEIGHT / 2);

        // The centre of the sphere faces the camera at +Z, so most of its light comes from the
        // green +Z half of the sky.
        assert!(
            green > blue.saturating_add(40),
            "{level:?}: the rough sphere is {green} green and {blue} blue"
        );
    }
}

/// The sun of the scene is at world +X. Its intensity is 0, so only the sky light shows.
fn sun_at_x(world: &mut World) {
    world.insert_resource(DirectionalLight {
        direction: Vec3::NEG_X,
        intensity: 0.0,
        ..Default::default()
    });
}

fn set_turn(world: &mut World, turn: f32) {
    world.get_resource_mut::<Environment>().unwrap().sky_turn = turn;
}

/// The same sky with no sphere and a camera at the origin that looks along world +X.
fn sky_to_x(sky: &str) -> World {
    let mut world = world(sky, json!({}), json!({}));
    world.insert_resource(Camera3D {
        position: Vec3::ZERO,
        target: Vec3::X,
        ..Default::default()
    });
    world
}

/// The red of the right and the left side of the sphere.
fn sides(pixels: &[u8]) -> (u8, u8) {
    (
        pixel(pixels, WIDTH / 2 + 11, HEIGHT / 2)[0],
        pixel(pixels, WIDTH / 2 - 11, HEIGHT / 2)[0],
    )
}

#[test]
fn a_turned_game_sky_draws_its_bright_side_where_it_lights_the_sphere() {
    let mut lit = sphere_world(FRONT_SKY, 1.0);
    set_turn(&mut lit, FRAC_PI_2);
    let mut drawn = sky_to_x(FRONT_SKY);
    set_turn(&mut drawn, FRAC_PI_2);
    for level in LEVELS {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let (right, left) = sides(&render(&mut renderer, &lit));
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let [red, green, _] = pixel(&render(&mut renderer, &drawn), WIDTH / 2, HEIGHT / 2);

        assert!(
            right > left.saturating_add(60),
            "{level:?}: the sphere is {right} red on the right and {left} red on the left"
        );
        assert!(
            red > green.saturating_add(100),
            "{level:?}: the sky at world +X is {red} red and {green} green"
        );
    }
}

#[test]
fn the_drawn_sun_and_its_light_stay_on_the_scene_sun_when_the_sky_turns() {
    let mut lit = sphere_world(SUN_SKY, 1.0);
    sun_at_x(&mut lit);
    let mut drawn = sky_to_x(SUN_SKY);
    sun_at_x(&mut drawn);
    for level in LEVELS {
        let mut lit_renderer =
            HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let mut drawn_renderer =
            HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        // The same renderers draw the sky with no turn first, so the turn must draw the sky
        // light again.
        for turn in [0.0, FRAC_PI_2] {
            set_turn(&mut lit, turn);
            set_turn(&mut drawn, turn);
            let (right, left) = sides(&render(&mut lit_renderer, &lit));
            let [red, ..] = pixel(&render(&mut drawn_renderer, &drawn), WIDTH / 2, HEIGHT / 2);

            assert!(
                right > left.saturating_add(60),
                "{level:?}, turn {turn}: the sphere is {right} red on the right and {left} red \
                 on the left"
            );
            assert!(
                red > 100,
                "{level:?}, turn {turn}: the sun at world +X is {red} red"
            );
        }
    }
}
