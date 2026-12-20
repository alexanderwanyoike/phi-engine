//! Tests that the sky light cubes show the game sky.
#![cfg(all(not(target_arch = "wasm32"), feature = "shader-composer"))]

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
