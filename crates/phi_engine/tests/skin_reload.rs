#[path = "../../phi_scene/tests/gltf_fixture/glb.rs"]
mod glb;
#[path = "../../phi_scene/tests/gltf_fixture/skinned_mesh.rs"]
mod mesh;

use phi_asset::{AssetPath, AssetServer, MemoryReader};
use phi_core::World;
use phi_render::FrameDesc;
use phi_scene::{spawn_model, GltfLoader, Model, ModelInstanceNode};
use serde_json::{json, Value};
use std::io::{self, Write};
use std::sync::{Arc, Mutex};

const FILE: &str = "assets/models/strip.glb";

struct Log(Arc<Mutex<Vec<u8>>>);

impl Write for Log {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn placed(root: &Value, bin: &[u8]) -> (World, MemoryReader, ModelInstanceNode) {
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

fn reload(world: &mut World, reader: &MemoryReader, root: Value, bin: Vec<u8>) {
    reader.insert(FILE, glb::glb(root, bin)).unwrap();
    let server = world.get_resource_mut::<AssetServer>().unwrap();
    server.reload(AssetPath::new(FILE).unwrap().file());
    server.poll();
}
#[test]
fn a_changed_skin_binding_needs_a_new_scene_placement() {
    for joints in [json!([1, 3]), json!([3, 1, 2])] {
        let (root, bin) = mesh::skinned_mesh();
        let (mut world, reader, instance) = placed(&root, &bin);
        assert_eq!(FrameDesc::extract(&world).meshes.len(), 1);

        let mut changed = root;
        changed["skins"][0]["joints"] = joints;
        changed["skins"][0]
            .as_object_mut()
            .unwrap()
            .remove("inverseBindMatrices");
        reload(&mut world, &reader, changed, bin);

        let buffer = Arc::new(Mutex::new(Vec::new()));
        let output = buffer.clone();
        let subscriber = tracing_subscriber::fmt()
            .without_time()
            .with_ansi(false)
            .with_writer(move || Log(output.clone()))
            .finish();
        tracing::subscriber::with_default(subscriber, || {
            for _ in 0..3 {
                let frame = FrameDesc::extract(&world);
                assert!(frame.meshes.is_empty());
                assert!(frame.joint_matrices.is_empty());
            }
        });
        let log = String::from_utf8(buffer.lock().unwrap().clone()).unwrap();
        assert_eq!(log.matches("next scene load").count(), 1, "{log}");
        assert!(log.contains(FILE), "{log}");

        spawn_model(&mut world, &instance, None).unwrap();
        let frame = FrameDesc::extract(&world);
        assert_eq!(frame.meshes.len(), 1);
    }
}

#[test]
fn a_new_unrelated_node_does_not_break_the_live_skin_binding() {
    let (mut root, bin) = mesh::skinned_mesh();
    let (mut world, reader, _) = placed(&root, &bin);
    let before = FrameDesc::extract(&world);
    let nodes = root["nodes"].as_array_mut().unwrap();
    let index = nodes.len();
    nodes.push(json!({"name": "Unrelated"}));
    root["scenes"][0]["nodes"]
        .as_array_mut()
        .unwrap()
        .insert(0, json!(index));
    reload(&mut world, &reader, root, bin);
    let after = FrameDesc::extract(&world);
    assert_eq!(after.meshes, before.meshes);
    assert_eq!(after.joint_matrices, before.joint_matrices);
}

#[test]
fn a_changed_joint_order_is_detected_even_for_duplicate_joint_paths() {
    let (mut root, bin) = mesh::skinned_mesh();
    root["nodes"]
        .as_array_mut()
        .unwrap()
        .push(json!({"name": "Root"}));
    root["nodes"][2]["children"]
        .as_array_mut()
        .unwrap()
        .push(json!(4));
    root["skins"][0]["joints"] = json!([3, 4]);
    let (mut world, reader, _) = placed(&root, &bin);
    assert_eq!(FrameDesc::extract(&world).meshes.len(), 1);
    root["skins"][0]["joints"] = json!([4, 3]);
    reload(&mut world, &reader, root, bin);
    assert!(FrameDesc::extract(&world).meshes.is_empty());
}
