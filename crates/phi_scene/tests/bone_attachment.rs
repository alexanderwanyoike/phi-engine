#[path = "gltf_fixture/clip_name_model.rs"]
mod clip_name_model;
#[path = "gltf_fixture/glb.rs"]
mod glb;

use std::collections::BTreeMap;

use phi_asset::{AssetServer, LoadState, MemoryReader};
use phi_core::{Name, Transform3D, Vec3, World};
use phi_scene::{
    spawn_prefab, ChildOf, GltfLoader, Model, PrefabDocument, PrefabInstanceNode, PrefabLibrary,
};
use serde_json::json;

const MODEL: &str = "assets/models/actor.glb";
const PREFAB: &str = "prefabs/actor.pfb";

fn model_world() -> World {
    let (root, bytes) = clip_name_model::model_with_clip_names(&[Some("Move")]);
    let reader = MemoryReader::default();
    reader.insert(MODEL, glb::glb(root, bytes)).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    let handle = server.load::<Model>(MODEL).unwrap();
    server.poll();
    assert_eq!(server.handle_state(handle), Some(LoadState::Ready));
    let mut world = World::new();
    world.insert_resource(server);
    world
}

#[test]
fn a_prefab_entity_attaches_to_its_sibling_models_bone() {
    let prefab: PrefabDocument = serde_json::from_value(json!({
        "version": 16,
        "root": {
            "name": "Character",
            "children": [
                {
                    "name": "Mount",
                    "bone_attachment": {"model": "Body", "bone": "Tip"},
                    "transform3d": {"position": [0.25, 0, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1]}
                },
                {"model": MODEL, "name": "Body"}
            ]
        }
    }))
    .unwrap();
    let library = PrefabLibrary::new(BTreeMap::from([(PREFAB.to_owned(), prefab)])).unwrap();
    let instance: PrefabInstanceNode = serde_json::from_value(json!({"prefab": PREFAB})).unwrap();
    let mut world = model_world();
    let root = spawn_prefab(&mut world, &library, &instance, None).unwrap();
    let entities = phi_scene::descendants(&world, root);
    let named = |name: &str| {
        *entities
            .iter()
            .find(|&&entity| {
                world
                    .get_component::<Name>(entity)
                    .is_some_and(|n| n.0 == name)
            })
            .unwrap()
    };
    let mount = named("Mount");
    assert_eq!(
        world.get_component::<ChildOf>(mount).unwrap().parent(),
        named("Tip")
    );
    assert_eq!(
        world.get_component::<Transform3D>(mount).unwrap().position,
        Vec3::new(0.25, 0.0, 0.0)
    );
}
