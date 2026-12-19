#[path = "../../../phi_scene/tests/gltf_fixture/glb.rs"]
mod glb;
#[path = "../../../phi_scene/tests/gltf_fixture/skinned_mesh.rs"]
pub mod mesh;

use phi_asset::{AssetPath, AssetServer, MemoryReader};
use phi_core::World;
use phi_scene::{spawn_model, GltfLoader, Model, ModelInstanceNode};
use serde_json::{json, Value};

pub const FILE: &str = "assets/models/strip.glb";

pub fn placed(root: &Value, bin: &[u8]) -> (World, MemoryReader, ModelInstanceNode) {
    let reader = MemoryReader::default();
    reader
        .insert(FILE, glb::glb(root.clone(), bin.to_vec()))
        .unwrap();
    let mut server = AssetServer::new(reader.clone());
    server.add_loader(GltfLoader);
    server.load::<Model>(FILE).unwrap();
    server.poll();
    let mut world = World::new();
    world.insert_resource(server);
    let instance: ModelInstanceNode = serde_json::from_value(json!({"model": FILE})).unwrap();
    spawn_model(&mut world, &instance, None).unwrap();
    (world, reader, instance)
}

pub fn reload(world: &mut World, reader: &MemoryReader, root: Value, bin: Vec<u8>) {
    reader.insert(FILE, glb::glb(root, bin)).unwrap();
    let server = world.get_resource_mut::<AssetServer>().unwrap();
    server.reload(AssetPath::new(FILE).unwrap().file());
    server.poll();
}
