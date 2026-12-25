//! Tests that a sky light file lights the meshes in place of the drawn sky light cubes.
#![cfg(not(target_arch = "wasm32"))]

use std::{f32::consts::FRAC_PI_2, time::Duration};

use phi_asset::{AssetPath, AssetServer, MemoryReader};
use phi_core::{Color, Transform3D, Vec3, World};
use phi_render::{FrameDesc, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::{
    Camera3D, CubeMap, CubeMapLoader, DirectionalLight, Environment, Material3D, Mesh3D,
    MeshShape3D, PostProcessSettings, Sky, SkyLightFile,
};

#[path = "../../phi_scene/tests/cube_map_fixture/mod.rs"]
mod cube_map_fixture;
use cube_map_fixture::{FaceColors, Ktx2};

const WIDTH: u32 = 64;
const HEIGHT: u32 = 48;
const LEVELS: [RenderLevel; 2] = [RenderLevel::Full, RenderLevel::Standard];
const DIFFUSE: &str = "assets/sky/test-diffuse.ktx2";
const SPECULAR: &str = "assets/sky/test-specular.ktx2";

const BLACK: [f32; 4] = [0.0, 0.0, 0.0, 1.0];
const RED: [f32; 4] = [1.0, 0.0, 0.0, 1.0];
const GREEN: [f32; 4] = [0.0, 1.0, 0.0, 1.0];
const BLUE: [f32; 4] = [0.0, 0.0, 1.0, 1.0];

/// A white sphere of `roughness` in front of the camera, lit only by the sky light file with
/// `faces` in each level of both cubes.
fn sphere_world(faces: FaceColors, roughness: f32) -> World {
    sphere_world_of(faces, 0.0, roughness)
}

fn sphere_world_of(faces: FaceColors, metal: f32, roughness: f32) -> World {
    let reader = MemoryReader::default();
    reader
        .insert(DIFFUSE, Ktx2::cube(4, &[faces]).bytes())
        .unwrap();
    reader
        .insert(SPECULAR, Ktx2::cube(4, &[faces; 3]).bytes())
        .unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(CubeMapLoader);
    let file = SkyLightFile {
        diffuse: server.load::<CubeMap>(DIFFUSE).unwrap(),
        specular: server.load::<CubeMap>(SPECULAR).unwrap(),
    };
    server
        .wait_ready(
            &[DIFFUSE, SPECULAR].map(|path| AssetPath::new(path).unwrap()),
            Duration::from_secs(2),
        )
        .unwrap();
    let mut world = World::new();
    world.insert_resource(server);
    world.insert_resource(Sky {
        light_file: Some(file),
        ..Default::default()
    });
    world.insert_resource(PostProcessSettings {
        bloom_enabled: false,
        ..Default::default()
    });
    world.insert_resource(Camera3D {
        position: Vec3::new(0.0, 0.0, 4.0),
        target: Vec3::ZERO,
        ..Default::default()
    });
    world.insert_resource(DirectionalLight {
        intensity: 0.0,
        ..Default::default()
    });
    world.insert_resource(Environment {
        sky_ambient: Color::BLACK,
        ground_ambient: Color::BLACK,
        sky_light_intensity: 1.0,
        ..Default::default()
    });
    let sphere = world.spawn();
    world.insert_component(
        sphere,
        Transform3D::from_xyz(0.0, 0.0, 0.0).with_uniform_scale(2.0),
    );
    world.insert_component(
        sphere,
        Mesh3D::new(
            MeshShape3D::Sphere,
            Material3D::pbr(Color::WHITE, metal, roughness),
        ),
    );
    world
}

fn render(level: RenderLevel, world: &World) -> Vec<u8> {
    let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
    renderer
        .render_to_rgba8(&FrameDesc::extract(world), None)
        .unwrap()
}

fn pixel(pixels: &[u8], x: u32, y: u32) -> [u8; 3] {
    let offset = ((y * WIDTH + x) * 4) as usize;
    pixels[offset..offset + 3].try_into().unwrap()
}

#[test]
fn a_two_colour_file_lights_the_sides_of_a_sphere_on_full_and_standard() {
    let world = sphere_world([RED, BLUE, BLACK, BLACK, BLACK, BLACK], 1.0);
    for level in LEVELS {
        let pixels = render(level, &world);
        let [right_red, _, right_blue] = pixel(&pixels, WIDTH / 2 + 11, HEIGHT / 2);
        let [left_red, _, left_blue] = pixel(&pixels, WIDTH / 2 - 11, HEIGHT / 2);

        assert!(
            right_red > right_blue.saturating_add(60) && left_blue > left_red.saturating_add(60),
            "{level:?}: the sphere is {right_red}, {right_blue} on the right and \
             {left_red}, {left_blue} on the left"
        );
    }
}

#[test]
fn the_faces_of_a_file_cube_point_as_in_bevy_with_z_turned_for_the_left_handed_cube() {
    // +Y is green, +Z red and -Z blue. A cube file is left-handed, so the -Z face shows world +Z,
    // behind the camera that looks along world -Z. It lights the side of the sphere that faces
    // the camera.
    let world = sphere_world([BLACK, BLACK, GREEN, BLACK, RED, BLUE], 1.0);
    for level in LEVELS {
        let pixels = render(level, &world);
        let [front_red, _, front_blue] = pixel(&pixels, WIDTH / 2, HEIGHT / 2);
        // Near its top edge, the normal of the sphere points up more than to the camera.
        let [top_red, top_green, top_blue] = pixel(&pixels, WIDTH / 2, HEIGHT / 2 - 12);

        assert!(
            front_blue > front_red.saturating_add(60),
            "{level:?}: the front of the sphere is {front_red}, {front_blue} in red and blue"
        );
        assert!(
            top_green > 150 && top_green > top_red.saturating_add(60),
            "{level:?}: the top of the sphere is {top_red}, {top_green}, {top_blue}"
        );
    }
}

/// The -Z face of a cube file shows the sky at world +Z, the side of the sphere that faces the
/// camera. A turn of a quarter moves that sky to world +X, the right of the view.
const FRONT_RED: FaceColors = [BLACK, BLACK, BLACK, BLACK, BLACK, RED];

fn turned(mut world: World, turn: f32, tilt: f32) -> World {
    let environment = world.get_resource_mut::<Environment>().unwrap();
    environment.sky_turn = turn;
    environment.sky_light_rotation = tilt;
    world
}

#[test]
fn a_turn_of_a_quarter_moves_the_light_of_a_file_from_the_front_to_the_right() {
    let world = turned(sphere_world(FRONT_RED, 1.0), FRAC_PI_2, 0.0);
    for level in LEVELS {
        let pixels = render(level, &world);
        let [right, ..] = pixel(&pixels, WIDTH / 2 + 11, HEIGHT / 2);
        let [left, ..] = pixel(&pixels, WIDTH / 2 - 11, HEIGHT / 2);

        assert!(
            right > left.saturating_add(60),
            "{level:?}: the sphere is {right} red on the right and {left} red on the left"
        );
    }
}

#[test]
fn a_smooth_metal_sphere_reflects_the_turned_file() {
    let world = turned(sphere_world_of(FRONT_RED, 1.0, 0.0), FRAC_PI_2, 0.0);
    for level in LEVELS {
        let pixels = render(level, &world);
        // Here the reflection is about 20 degrees from world +X or -X.
        let [right, ..] = pixel(&pixels, WIDTH / 2 + 8, HEIGHT / 2);
        let [left, ..] = pixel(&pixels, WIDTH / 2 - 8, HEIGHT / 2);

        assert!(
            right > left.saturating_add(60),
            "{level:?}: the sphere reflects {right} red on the right and {left} red on the left"
        );
    }
}

#[test]
fn the_sky_turns_about_its_own_vertical_axis_before_the_tilt() {
    // With a quarter turn and then a quarter tilt, the sky at +X comes to world +Y. The other
    // order and the turn alone give world -Z, and the tilt alone gives world +X.
    let world = turned(
        sphere_world([RED, BLACK, BLACK, BLACK, BLACK, BLACK], 1.0),
        FRAC_PI_2,
        FRAC_PI_2,
    );
    for level in LEVELS {
        let pixels = render(level, &world);
        let [top, ..] = pixel(&pixels, WIDTH / 2, HEIGHT / 2 - 12);
        let [right, ..] = pixel(&pixels, WIDTH / 2 + 11, HEIGHT / 2);

        assert!(
            top > right.saturating_add(60),
            "{level:?}: the sphere is {top} red at the top and {right} red on the right"
        );
    }
}
