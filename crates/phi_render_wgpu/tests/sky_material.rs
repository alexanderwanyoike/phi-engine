//! Tests that a game sky shader draws the sky of the main 3D view.
#![cfg(all(not(target_arch = "wasm32"), feature = "shader-composer"))]

use std::time::Duration;

use phi_asset::{AssetPath, AssetServer, MemoryReader};
use phi_core::{Color, Transform3D, Vec3, World};
use phi_render::{FrameDesc, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::{
    apply_scene_command, Camera3D, GameMaterialLoader, Material3D, Mesh3D, MeshShape3D,
    PostProcessSettings, SceneCommand,
};
use serde_json::{json, Value};

const MATERIAL: &str = "assets/materials/test-sky.mat";
const SHADER: &str = "assets/shaders/test-sky.wesl";
const RAY_SKY: &str = include_str!("fixtures/skies/ray.wesl");
const TINT_SKY: &str = include_str!("fixtures/skies/tint.wesl");
const WIDTH: u32 = 64;
const HEIGHT: u32 = 48;
const LEVELS: [RenderLevel; 2] = [RenderLevel::Full, RenderLevel::Standard];

/// A world with the sky material of `shader` and `file_params`, with `params` in the scene, and a
/// cube far below the views, so the 3D pass draws and only the sky shows.
fn world(shader: &str, file_params: Value, params: Value) -> World {
    let reader = MemoryReader::default();
    reader
        .insert(
            MATERIAL,
            json!({ "kind": "sky", "shader": SHADER, "params": file_params })
                .to_string()
                .into_bytes(),
        )
        .unwrap();
    reader.insert(SHADER, shader.as_bytes().to_vec()).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GameMaterialLoader);
    server.load::<phi_scene::GameMaterial>(MATERIAL).unwrap();
    server
        .wait_ready(&[AssetPath::new(MATERIAL).unwrap()], Duration::from_secs(2))
        .unwrap();
    let mut world = World::new();
    world.insert_resource(server);
    world.insert_resource(PostProcessSettings {
        bloom_enabled: false,
        ..Default::default()
    });
    let patch =
        serde_json::from_value(json!({ "sky": { "material": MATERIAL, "params": params } }))
            .unwrap();
    apply_scene_command(&mut world, SceneCommand::SetEnvironment(patch)).unwrap();
    let cube = world.spawn();
    world.insert_component(cube, Transform3D::from_xyz(0.0, -500.0, 0.0));
    world.insert_component(
        cube,
        Mesh3D::new(MeshShape3D::Cube, Material3D::pbr(Color::BLACK, 0.0, 1.0)),
    );
    world
}

fn look(world: &mut World, position: Vec3, direction: Vec3) {
    world.insert_resource(Camera3D {
        position,
        target: position + direction,
        ..Default::default()
    });
}

fn render(renderer: &mut HeadlessRenderer, world: &World) -> Vec<u8> {
    renderer
        .render_to_rgba8(&FrameDesc::extract(world), None)
        .unwrap()
}

#[test]
fn a_game_sky_turns_with_the_camera_and_does_not_move_with_it() {
    let mut world = world(RAY_SKY, json!({}), json!({}));
    let eye = Vec3::new(10.0, 0.0, 10.0);
    for level in LEVELS {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let mut draw = |position, direction| {
            look(&mut world, position, direction);
            render(&mut renderer, &world)
        };

        let ahead = draw(eye, Vec3::Z);
        let turned = draw(eye, Vec3::X);
        let moved = draw(eye * 2.0, Vec3::Z);

        assert!(ahead != turned, "{level:?}: the sky did not turn");
        assert!(ahead == moved, "{level:?}: the sky moved with the camera");
    }
}

fn centre(pixels: &[u8]) -> [u8; 3] {
    let offset = ((HEIGHT / 2 * WIDTH + WIDTH / 2) * 4) as usize;
    pixels[offset..offset + 3].try_into().unwrap()
}

#[test]
fn scene_params_change_the_colour_of_the_sky() {
    let red = json!({ "tint": [1.0, 0.0, 0.0, 1.0] });
    let blue = json!({ "tint": [0.0, 0.0, 1.0, 1.0] });
    for level in LEVELS {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let mut draw = |params: &Value| {
            let mut world = world(TINT_SKY, red.clone(), params.clone());
            look(&mut world, Vec3::ZERO, Vec3::Z);
            centre(&render(&mut renderer, &world))
        };

        let [r, _, b] = draw(&json!({}));
        assert!(
            r > b.saturating_add(100),
            "{level:?}: file params gave {r}, {b}"
        );
        let [r, _, b] = draw(&blue);
        assert!(
            b > r.saturating_add(100),
            "{level:?}: scene params gave {r}, {b}"
        );
    }
}
