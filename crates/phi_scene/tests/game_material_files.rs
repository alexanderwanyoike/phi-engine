use std::collections::BTreeMap;
use std::time::Duration;

use phi_asset::{AssetPath, AssetServer, MemoryReader};
use phi_core::App;
use phi_scene::{
    export_scene, load_scene_into_world, GameMaterial, MaterialFile, Mesh3D, PrefabDocument,
    PrefabLibrary, SceneDocument, ScenePlugin,
};
use serde_json::{json, Value};

const MATERIAL: &str = "assets/materials/stone.mat";
const SHADER: &str = "assets/shaders/stone.wesl";
const PREFAB: &str = "prefabs/stone.pfb";

fn mesh() -> Value {
    let mut material = serde_json::to_value(MaterialFile::default()).unwrap();
    material["file"] = json!(MATERIAL);
    json!({"shape": "cube", "material": material, "visible": true})
}

fn app() -> App {
    let reader = MemoryReader::default();
    reader
        .insert(
            MATERIAL,
            format!(r#"{{"kind":"mesh","shader":"{SHADER}"}}"#).into_bytes(),
        )
        .unwrap();
    reader
        .insert(
            SHADER,
            b"fn surface(s: SurfaceInput) -> Surface { return s.surface; }".to_vec(),
        )
        .unwrap();
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader))
        .add_plugin(ScenePlugin);
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    let paths = [AssetPath::new(MATERIAL).unwrap()];
    server.hold(paths.clone());
    server.wait_ready(&paths, Duration::from_secs(2)).unwrap();
    app
}

#[test]
fn a_scene_resolves_and_exports_a_game_material_file() {
    let document: SceneDocument = serde_json::from_value(json!({
        "version":19, "entities":[{"name":"stone","mesh3d":mesh()}]
    }))
    .unwrap();
    assert_eq!(
        document.asset_paths(&PrefabLibrary::default()).unwrap(),
        [AssetPath::new(MATERIAL).unwrap()].into_iter().collect()
    );
    let mut app = app();
    let entity = load_scene_into_world(&mut app.world, &document).unwrap()[0];
    let live = app.world.get_component::<Mesh3D>(entity).unwrap();
    let server = app.world.get_resource::<AssetServer>().unwrap();
    let handle = live.material.file.unwrap();
    assert_eq!(server.path(handle).unwrap().to_string(), MATERIAL);
    assert_eq!(
        server
            .assets::<GameMaterial>()
            .get(handle)
            .unwrap()
            .shader()
            .path()
            .to_string(),
        SHADER
    );
    let exported = serde_json::to_value(export_scene(&app.world).unwrap()).unwrap();
    assert_eq!(exported["entities"][0]["mesh3d"], mesh());
    assert_eq!(exported["version"], 20);
}

#[test]
fn a_prefab_resolves_its_game_material_file() {
    let prefab: PrefabDocument = serde_json::from_value(json!({
        "version":20, "root":{"mesh3d":mesh()}
    }))
    .unwrap();
    let library = PrefabLibrary::new(BTreeMap::from([(PREFAB.to_owned(), prefab)])).unwrap();
    let document: SceneDocument = serde_json::from_value(json!({
        "version":20, "entities":[{"prefab":PREFAB}]
    }))
    .unwrap();
    assert_eq!(
        document.asset_paths(&library).unwrap(),
        [AssetPath::new(MATERIAL).unwrap()].into_iter().collect()
    );
    let mut app = app();
    app.insert_resource(library);
    load_scene_into_world(&mut app.world, &document).unwrap();
    let exported = serde_json::to_value(export_scene(&app.world).unwrap()).unwrap();
    assert_eq!(exported["entities"][0]["mesh3d"], mesh());
}

#[test]
fn version_nineteen_materials_keep_the_builtin_shader() {
    let document: SceneDocument = serde_json::from_value(json!({
        "version":19, "entities":[{"mesh3d":{"shape":"cube","material":MaterialFile::default(),"visible":true}}]
    })).unwrap();
    let encoded = serde_json::to_value(document).unwrap();
    assert_eq!(encoded["version"], 20);
    assert!(encoded["entities"][0]["mesh3d"]["material"]
        .get("file")
        .is_none());
}

#[test]
fn a_mesh_material_file_rejects_the_wrong_extension_or_label() {
    for path in ["assets/stone.wesl", "assets/stone.mat#part", "../stone.mat"] {
        let mut value = mesh();
        value["material"]["file"] = json!(path);
        let error = serde_json::from_value::<SceneDocument>(json!({
            "version":20,"entities":[{"mesh3d":value}]
        }))
        .unwrap_err()
        .to_string();
        assert!(error.contains("material.file"), "{error}");
        assert!(error.contains(path), "{error}");
    }
}

#[test]
fn a_blended_mesh_refuses_passes_before_it_replaces_the_scene() {
    let reader = MemoryReader::default();
    let mat = json!({"kind":"mesh","shader":SHADER,"passes":[{"shader":SHADER}]});
    reader
        .insert(MATERIAL, mat.to_string().into_bytes())
        .unwrap();
    reader.insert(SHADER, Vec::new()).unwrap();
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader))
        .add_plugin(ScenePlugin);
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    let paths = [AssetPath::new(MATERIAL).unwrap()];
    server.hold(paths);
    server.complete_held().unwrap();
    let mut cube = mesh();
    cube["material"]["alpha_mode"] = json!("blend");
    let scene: SceneDocument = serde_json::from_value(json!({
        "version":20, "entities":[{"mesh3d":cube}]
    }))
    .unwrap();
    let old = app.world.spawn();
    let error = load_scene_into_world(&mut app.world, &scene)
        .unwrap_err()
        .to_string();
    assert!(
        error.contains(&format!(
            "{MATERIAL}: a material with alpha mode blend cannot have passes"
        )),
        "{error}"
    );
    assert!(app.world.is_alive(old));
}

#[test]
fn a_blended_mesh_waits_for_its_material_before_replacing_the_scene() {
    let reader = MemoryReader::default();
    reader
        .insert(
            MATERIAL,
            json!({"kind":"mesh","shader":SHADER,"passes":[{"shader":SHADER}]})
                .to_string()
                .into_bytes(),
        )
        .unwrap();
    reader.insert(SHADER, Vec::new()).unwrap();
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader))
        .add_plugin(ScenePlugin);
    let mut cube = mesh();
    cube["material"]["alpha_mode"] = json!("blend");
    let scene: SceneDocument = serde_json::from_value(json!({
        "version":20, "entities":[{"mesh3d":cube}]
    }))
    .unwrap();
    let old = app.world.spawn();
    assert!(matches!(
        load_scene_into_world(&mut app.world, &scene),
        Err(phi_scene::ScenePrepareError::Assets(phi_scene::SceneError::AssetNotReady(path))) if path == MATERIAL
    ));
    assert!(app.world.is_alive(old));
}
