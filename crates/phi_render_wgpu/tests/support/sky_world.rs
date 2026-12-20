//! A world with a game sky material, for the sky tests.

use std::time::Duration;

use phi_asset::{AssetPath, AssetServer, MemoryReader};
use phi_core::{Color, Transform3D, World};
use phi_render::FrameDesc;
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::{
    apply_scene_command, GameMaterialLoader, Material3D, Mesh3D, MeshShape3D, PostProcessSettings,
    SceneCommand,
};
use serde_json::{json, Value};

pub const MATERIAL: &str = "assets/materials/test-sky.mat";
pub const SHADER: &str = "assets/shaders/test-sky.wesl";

/// A world with the sky material of `shader` and `file_params`, with `params` in the scene, and a
/// cube far below the views, so the 3D pass draws and only the sky shows.
pub fn world(shader: &str, file_params: Value, params: Value) -> World {
    world_from(MemoryReader::default(), shader, file_params, params)
}

pub fn world_from(reader: MemoryReader, shader: &str, file_params: Value, params: Value) -> World {
    let mut world = sky_world(reader, shader, file_params, params);
    let cube = world.spawn();
    world.insert_component(cube, Transform3D::from_xyz(0.0, -500.0, 0.0));
    world.insert_component(
        cube,
        Mesh3D::new(MeshShape3D::Cube, Material3D::pbr(Color::BLACK, 0.0, 1.0)),
    );
    world
}

/// A world with only the sky material of `shader`, so a frame of it has no 3D scene.
pub fn sky_world(reader: MemoryReader, shader: &str, file_params: Value, params: Value) -> World {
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
    world
}

pub fn render(renderer: &mut HeadlessRenderer, world: &World) -> Vec<u8> {
    renderer
        .render_to_rgba8(&FrameDesc::extract(world), None)
        .unwrap()
}
