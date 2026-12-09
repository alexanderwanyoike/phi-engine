use phi_asset::{AssetServer, MemoryReader};
use phi_core::{Vec3, World};
use phi_render::FrameDesc;
use phi_scene::{load_scene_into_world, GltfLoader, Model, SceneDocument};

#[path = "../../phi_scene/tests/gltf_fixture/mod.rs"]
mod gltf_fixture;

#[test]
fn a_model_root_transform_reaches_the_rendered_mesh() {
    let file = "assets/models/placed.glb";
    let (mut root, bin) = gltf_fixture::indexed_mesh(3, &[0, 1, 2]);
    root["nodes"][0]["translation"] = serde_json::json!([1, 0, 0]);
    let reader = MemoryReader::default();
    reader.insert(file, gltf_fixture::glb(root, bin)).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    server.load::<Model>(file).unwrap();
    server.poll();
    let mut world = World::new();
    world.insert_resource(server);
    let document: SceneDocument = serde_json::from_value(serde_json::json!({
        "version": 16,
        "entities": [{"model": file, "transform3d": {"position": [2, 0, 0], "scale": [2, 2, 2]}}]
    }))
    .unwrap();
    load_scene_into_world(&mut world, &document).unwrap();
    let frame = FrameDesc::extract(&world);
    assert_eq!(frame.meshes.len(), 1);
    assert_eq!(
        frame.meshes[0].transform.transform_point3(Vec3::ZERO),
        Vec3::new(4.0, 0.0, 0.0)
    );
}
