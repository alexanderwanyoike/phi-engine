use std::path::Path;

use phi_asset::{AssetPath, AssetPlugin, AssetServer, MemoryReader};
use phi_core::{App, Entity, Name, Transform2D, Transform3D};
use phi_scene::{
    ChildOf, Mesh3D, PrefabDocument, PrefabLibrary, ScenePlugin, ScriptAttachment, ScriptComponents,
};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

const PREFAB: &str = "prefabs/model-room.pfb";
const MODEL: &str = "assets/models/assembly.gltf";

fn model_bytes() -> Vec<u8> {
    serde_json::to_vec(&serde_json::json!({
        "asset": {"version": "2.0"},
        "buffers": [{"byteLength":36,"uri":"data:application/octet-stream;base64,AAAAAAAAAAAAAAAAAACAPwAAAAAAAAAAAAAAAAAAgD8AAAAA"}],
        "bufferViews": [{"buffer":0,"byteLength":36}],
        "accessors": [{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":[0,0,0],"max":[1,1,0]}],
        "materials": [{"alphaMode":"MASK","alphaCutoff":0.25}],
        "meshes": [{"primitives": [
            {"attributes":{"POSITION":0},"material":0},
            {"attributes":{"POSITION":0}}
        ]}],
        "scenes": [{"nodes":[0]}],
        "nodes": [
            {"name":"Body", "translation":[2,0,0], "children":[1]},
            {"name":"Arm", "mesh":0}
        ],
        "scene": 0
    })).unwrap()
}

fn start(component: &str, ready: bool) -> (App, Entity, MemoryReader) {
    let reader = MemoryReader::default();
    reader.insert(MODEL, model_bytes()).unwrap();
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader.clone()))
        .add_plugin(AssetPlugin)
        .add_plugin(ScenePlugin);
    let prefab: PrefabDocument = serde_json::from_value(serde_json::json!({
        "version": 16,
        "root": {"name": "room", "children": [
            {"model": MODEL, "name": "model"},
            {"name": "after"}
        ]}
    }))
    .unwrap();
    if ready {
        let assets = app.world.get_resource_mut::<AssetServer>().unwrap();
        assets.hold(prefab.asset_paths());
        assets.poll();
        assert_eq!(
            assets.state(&AssetPath::new(MODEL).unwrap()),
            Some(&phi_asset::LoadState::Ready)
        );
    }
    app.insert_resource(PrefabLibrary::new([(PREFAB.to_owned(), prefab)].into()).unwrap())
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/model_prefab/index.ts"),
        )));
    let actor = app.world.spawn();
    app.world.insert_component(actor, Transform2D::default());
    app.world.insert_component(
        actor,
        ScriptComponents(vec![ScriptAttachment {
            component: component.to_owned(),
            props: Default::default(),
        }]),
    );
    (app, actor, reader)
}

fn named(app: &App, name: &str) -> Entity {
    app.world
        .query::<Name>()
        .into_iter()
        .find(|(_, value)| value.0 == name)
        .unwrap()
        .0
}

#[test]
fn a_preloaded_model_prefab_spawns_its_full_tree_in_one_step() {
    let (mut app, actor, _) = start("SpawnModelPrefab", true);
    app.tick(0.0);
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .first_error(),
        None
    );
    assert_eq!(
        app.world.get_component::<Transform2D>(actor).unwrap().z,
        1.0
    );
    let parent = |name: &str| {
        app.world
            .get_component::<ChildOf>(named(&app, name))
            .unwrap()
            .parent()
    };
    assert_eq!(parent("copy"), actor);
    assert_eq!(parent("model"), named(&app, "copy"));
    assert_eq!(parent("Body"), named(&app, "model"));
    assert_eq!(parent("Arm"), named(&app, "Body"));
    assert_eq!(parent("Arm.primitive0"), named(&app, "Arm"));
    assert_eq!(parent("Arm.primitive1"), named(&app, "Arm"));
    assert_eq!(parent("after"), named(&app, "copy"));
    let primitive = named(&app, "Arm.primitive0");
    assert_eq!(
        app.world
            .get_component::<Transform3D>(primitive)
            .unwrap()
            .position
            .x,
        4.0
    );
    assert_eq!(
        app.world
            .get_component::<Mesh3D>(primitive)
            .unwrap()
            .material
            .alpha_cutoff,
        0.25
    );
}

#[test]
fn a_model_prefab_is_not_sent_until_its_preload_finishes() {
    let (mut app, actor, _) = start("PreloadModelPrefab", false);
    app.tick(0.0);
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .first_error(),
        None
    );
    assert_eq!(app.world.entities(), vec![actor]);
    assert_eq!(
        app.world.get_resource::<phi_core::Time>().unwrap().paused,
        Some(phi_core::PauseReason::Loading)
    );
    assert_eq!(
        app.world.get_component::<Transform2D>(actor).unwrap().z,
        0.0
    );

    app.tick(1.0 / 60.0);
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .first_error(),
        None
    );
    assert_eq!(
        app.world.get_resource::<phi_core::Time>().unwrap().paused,
        None
    );
    assert_eq!(
        app.world.get_component::<Transform2D>(actor).unwrap().z,
        1.0
    );
    let primitive = named(&app, "Arm.primitive1");
    assert!(app.world.get_component::<Mesh3D>(primitive).is_some());
}

#[test]
fn a_ready_prefab_tree_refreshes_after_a_model_reload_between_steps() {
    assert_refresh(|app, _, path| {
        app.world
            .get_resource_mut::<AssetServer>()
            .unwrap()
            .reload(path.file());
    });
}

#[test]
fn replacing_the_asset_server_refreshes_a_model_at_the_same_version() {
    assert_refresh(|app, reader, path| {
        let mut replacement = AssetServer::new(reader);
        replacement.add_loader(phi_scene::GltfLoader);
        replacement.hold([path.clone()]);
        app.insert_resource(replacement);
    });
}

fn assert_refresh(refresh: impl FnOnce(&mut App, MemoryReader, &AssetPath)) {
    let (mut app, actor, reader) = start("ReloadedModelPrefab", true);
    app.tick(0.0);
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .first_error(),
        None
    );
    let mut data: serde_json::Value = serde_json::from_slice(&model_bytes()).unwrap();
    data["nodes"][0]["children"] = serde_json::json!([1, 2]);
    data["nodes"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({"name": "Tail"}));
    reader
        .insert(MODEL, serde_json::to_vec(&data).unwrap())
        .unwrap();
    let path = AssetPath::new(MODEL).unwrap();
    refresh(&mut app, reader, &path);
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    server.poll();
    assert_eq!(server.state(&path), Some(&phi_asset::LoadState::Ready));

    app.tick(0.0);
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .first_error(),
        None
    );
    assert_eq!(
        app.world.get_component::<Transform2D>(actor).unwrap().z,
        1.0
    );
    let tail = named(&app, "Tail");
    assert_eq!(
        app.world.get_component::<ChildOf>(tail).unwrap().parent(),
        named(&app, "Body")
    );
}
