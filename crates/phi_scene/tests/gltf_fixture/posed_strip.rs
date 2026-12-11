#[path = "glb.rs"]
pub mod glb;
#[path = "skinned_mesh.rs"]
pub mod mesh;

use phi_asset::{AssetServer, LoadState, MemoryReader};
use phi_core::{Color, Name, Quat, Transform3D, Vec3, World};
use phi_scene::{
    spawn_model, Camera3D, DirectionalLight, Environment, GltfLoader, Material3D, Mesh3D, Model,
    ModelInstanceNode, PostProcessSettings,
};
use serde_json::json;

pub const STRIP_PATH: &str = "assets/models/strip.glb";

pub const BENT_POSITIONS: [[f32; 3]; 12] = [
    [-0.5, 0.0, 0.0],
    [0.5, 0.0, 0.0],
    [-0.5, 0.5, 0.0],
    [0.5, 0.5, 0.0],
    [-0.25, 0.75, 0.0],
    [0.25, 1.25, 0.0],
    [-0.5, 0.5, 0.0],
    [-0.5, 1.5, 0.0],
    [-1.0, 0.5, 0.0],
    [-1.0, 1.5, 0.0],
    [-1.5, 0.5, 0.0],
    [-1.5, 1.5, 0.0],
];

pub fn strip_world(reference_pose: bool) -> World {
    let (mut root, mut bin) = mesh::skinned_mesh();
    if reference_pose {
        let bytes: Vec<_> = BENT_POSITIONS
            .into_iter()
            .flatten()
            .flat_map(f32::to_le_bytes)
            .collect();
        bin[..bytes.len()].copy_from_slice(&bytes);
        root["accessors"][0]["min"] = json!([-1.5, 0, 0]);
        root["accessors"][0]["max"] = json!([0.5, 1.5, 0]);
        root["nodes"] = json!([{"name": "Strip", "mesh": 0}]);
        root["scenes"] = json!([{"nodes": [0]}]);
        root.as_object_mut().unwrap().remove("skins");
        let attributes = root["meshes"][0]["primitives"][0]["attributes"]
            .as_object_mut()
            .unwrap();
        attributes.remove("JOINTS_0");
        attributes.remove("WEIGHTS_0");
    }
    let mut world = strip_world_from_glb(glb::glb(root, bin));
    let strip = world.query::<Mesh3D>()[0].0;
    if !reference_pose {
        let tip = world
            .query::<Name>()
            .into_iter()
            .find(|(_, name)| name.0 == "Tip")
            .unwrap()
            .0;
        world
            .get_component_mut::<Transform3D>(tip)
            .unwrap()
            .rotation = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
        world
            .get_component_mut::<Transform3D>(strip)
            .unwrap()
            .position = Vec3::new(0.25, 0.0, 0.0);
    }
    world
}

/// Builds the same camera, material and lighting for a custom strip GLB.
pub fn strip_world_from_glb(bytes: Vec<u8>) -> World {
    let reader = MemoryReader::default();
    reader.insert(STRIP_PATH, bytes).unwrap();
    strip_world_from_reader(reader)
}

pub fn strip_world_from_reader(reader: MemoryReader) -> World {
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    let handle = server.load::<Model>(STRIP_PATH).unwrap();
    server.poll();
    assert_eq!(server.handle_state(handle), Some(LoadState::Ready));
    let mut world = World::new();
    world.insert_resource(server);
    world.insert_resource(Camera3D {
        position: Vec3::new(-0.5, 1.0, 4.0),
        target: Vec3::new(-0.5, 1.0, 0.0),
        ..Default::default()
    });
    world.insert_resource(Environment {
        sky_zenith: Color::BLACK,
        sky_horizon: Color::BLACK,
        sky_ambient: Color::BLACK,
        ground_ambient: Color::BLACK,
        ..Default::default()
    });
    world.insert_resource(DirectionalLight {
        intensity: 0.0,
        ..Default::default()
    });
    world.insert_resource(PostProcessSettings {
        bloom_enabled: false,
        ..Default::default()
    });
    let instance: ModelInstanceNode =
        serde_json::from_value(json!({"name": "Fixture", "model": STRIP_PATH})).unwrap();
    spawn_model(&mut world, &instance, None).unwrap();
    let strip = world.query::<Mesh3D>()[0].0;
    let mesh = world.get_component_mut::<Mesh3D>(strip).unwrap();
    mesh.material = Material3D::emissive(Color::rgb(0.1, 0.8, 0.3), 2.0);
    mesh.material.double_sided = true;
    world
}
