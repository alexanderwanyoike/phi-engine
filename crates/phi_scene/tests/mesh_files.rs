use phi_asset::{AssetServer, MemoryReader};
use phi_core::World;
use phi_scene::{
    export_scene, load_scene_into_world, GltfLoader, Material3D, Mesh3D, SceneDocument,
};
use serde_json::{json, Value};

const FILE: &str = "assets/models/triangle.glb";
const MESH: &str = "assets/models/triangle.glb#Mesh0/Primitive0";

fn scene(source: Value) -> Value {
    let mut mesh = json!({"material": phi_scene::MaterialFile::default(), "visible": true});
    mesh.as_object_mut()
        .unwrap()
        .extend(source.as_object().unwrap().clone());
    json!({"version": 14, "entities": [{"name": "triangle", "mesh3d": mesh}]})
}

#[test]
fn a_mesh_path_round_trips_through_world_components() {
    let document: SceneDocument = serde_json::from_value(scene(json!({"mesh": MESH}))).unwrap();
    let reader = MemoryReader::default();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    let mut world = World::new();
    world.insert_resource(server);
    load_scene_into_world(&mut world, &document).unwrap();
    let entity = world.entities()[0];
    assert!(world.get_component::<Mesh3D>(entity).is_some());
    let exported = serde_json::to_value(export_scene(&world).unwrap()).unwrap();
    assert_eq!(exported["entities"][0]["mesh3d"]["mesh"], MESH);
    assert!(exported["entities"][0]["mesh3d"].get("shape").is_none());
}

#[test]
fn a_mesh_needs_exactly_one_source() {
    for source in [json!({}), json!({"shape": "cube", "mesh": MESH})] {
        let error = serde_json::from_value::<SceneDocument>(scene(source))
            .unwrap_err()
            .to_string();
        assert!(error.contains("entities[0].mesh3d"), "{error}");
        assert!(error.contains("shape") && error.contains("mesh"), "{error}");
    }
}

#[test]
fn a_mesh_path_must_name_a_primitive() {
    for path in [
        FILE,
        "assets/models/triangle.glb#Scene0",
        "assets/sprite.png#Mesh0/Primitive0",
    ] {
        let error = serde_json::from_value::<SceneDocument>(scene(json!({"mesh": path})))
            .unwrap_err()
            .to_string();
        assert!(error.contains("entities[0].mesh3d"), "{error}");
        assert!(error.contains(path), "{error}");
    }
}

#[test]
fn a_builtin_shape_keeps_the_shape_field() {
    let document: SceneDocument = serde_json::from_value(scene(json!({"shape": "cube"}))).unwrap();
    let mut world = World::new();
    load_scene_into_world(&mut world, &document).unwrap();
    let exported = serde_json::to_value(export_scene(&world).unwrap()).unwrap();
    assert_eq!(exported["entities"][0]["mesh3d"]["shape"], "cube");
    assert!(exported["entities"][0]["mesh3d"].get("mesh").is_none());
}

#[test]
fn a_mesh_source_field_cannot_be_null() {
    for source in [
        json!({"shape": null, "mesh": MESH}),
        json!({"shape": "cube", "mesh": null}),
    ] {
        let error = serde_json::from_value::<SceneDocument>(scene(source))
            .unwrap_err()
            .to_string();
        assert!(error.contains("entities[0].mesh3d"), "{error}");
    }
}

#[test]
fn export_and_listing_report_an_invalid_mesh_handle_path() {
    let mut server = AssetServer::new(MemoryReader::default());
    server.add_loader(GltfLoader);
    let handle = server.load::<phi_scene::Mesh>(FILE).unwrap();
    let mut world = World::new();
    world.insert_resource(server);
    let entity = world.spawn();
    world.insert_component(
        entity,
        Mesh3D {
            source: phi_scene::MeshSource3D::Asset(handle),
            material: Material3D::default(),
            visible: true,
        },
    );

    let export_error = export_scene(&world).unwrap_err().to_string();
    assert!(export_error.contains(FILE), "{export_error}");
    let listing_error = phi_scene::snapshot_entities(&world)
        .unwrap_err()
        .to_string();
    assert_eq!(export_error, listing_error);
}
