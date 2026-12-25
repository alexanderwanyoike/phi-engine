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
        document
            .asset_paths(
                &PrefabLibrary::default(),
                &phi_scene::CollisionLayerNames::default()
            )
            .unwrap(),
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
    assert_eq!(exported["version"], phi_scene::SCENE_VERSION);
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
        document
            .asset_paths(&library, &phi_scene::CollisionLayerNames::default())
            .unwrap(),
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
    assert_eq!(encoded["version"], phi_scene::SCENE_VERSION);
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
    let mat = json!({"kind":"mesh","shader":SHADER,"passes":[{"shader":SHADER}]});
    let mut app = target_with_material(Some(mat.to_string().into_bytes()));
    let scene = blended_scene();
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
    let scene = blended_scene();
    let old = app.world.spawn();
    assert!(matches!(
        load_scene_into_world(&mut app.world, &scene),
        Err(phi_scene::ScenePrepareError::Assets(phi_scene::SceneError::AssetNotReady(path))) if path == MATERIAL
    ));
    assert!(app.world.is_alive(old));
}

fn blended_scene() -> SceneDocument {
    let mut cube = mesh();
    cube["material"]["alpha_mode"] = json!("blend");
    serde_json::from_value(json!({"version":20, "entities":[{"mesh3d":cube}]})).unwrap()
}

fn target_with_material(bytes: Option<Vec<u8>>) -> App {
    let reader = MemoryReader::default();
    if let Some(bytes) = bytes {
        reader.insert(MATERIAL, bytes).unwrap();
        reader.insert(SHADER, Vec::new()).unwrap();
    }
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader))
        .add_plugin(ScenePlugin);
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    server.hold([AssetPath::new(MATERIAL).unwrap()]);
    server.complete_held().unwrap();
    app
}

#[test]
fn a_blended_mesh_can_use_the_builtin_fallback_after_a_failed_load() {
    for source in [None, Some(b"invalid".to_vec())] {
        let mut target = target_with_material(source);
        let entities = load_scene_into_world(&mut target.world, &blended_scene()).unwrap();
        assert_eq!(entities.len(), 1);
    }
}

#[test]
fn a_prepared_blended_mesh_checks_the_material_in_the_destination() {
    let mut source = app();
    let scene = blended_scene();
    let prepared = scene.prepare(&mut source.world).unwrap();
    let mat = json!({"kind":"mesh","shader":SHADER,"passes":[{"shader":SHADER}]});
    let mut target = target_with_material(Some(mat.to_string().into_bytes()));
    let old = target.world.spawn();
    assert!(
        matches!(prepared.load(&mut target.world), Err(phi_scene::SceneError::BlendedMaterialPasses(path)) if path == MATERIAL)
    );
    assert!(target.world.is_alive(old));
}

#[test]
fn a_pending_reload_cannot_approve_a_blended_mesh_from_cached_data() {
    let mut app = app();
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    server.reload(AssetPath::new(MATERIAL).unwrap().file());
    assert!(matches!(
        load_scene_into_world(&mut app.world, &blended_scene()),
        Err(phi_scene::ScenePrepareError::Assets(phi_scene::SceneError::AssetNotReady(path))) if path == MATERIAL
    ));
}

#[test]
fn a_failed_reload_does_not_apply_an_old_pass_list_to_a_new_blended_mesh() {
    let reader = MemoryReader::default();
    let mat = json!({"kind":"mesh","shader":SHADER,"passes":[{"shader":SHADER}]});
    reader
        .insert(MATERIAL, mat.to_string().into_bytes())
        .unwrap();
    reader.insert(SHADER, Vec::new()).unwrap();
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader.clone()))
        .add_plugin(ScenePlugin);
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    let path = AssetPath::new(MATERIAL).unwrap();
    server.hold([path.clone()]);
    server.wait_held(Duration::from_secs(2)).unwrap();
    reader.insert(MATERIAL, b"invalid".to_vec()).unwrap();
    server.reload(path.file());
    server.complete_held().unwrap();
    assert!(matches!(
        server.state(&path),
        Some(phi_asset::LoadState::Failed(_))
    ));
    load_scene_into_world(&mut app.world, &blended_scene()).unwrap();
}

#[test]
fn an_opaque_mesh_waits_for_the_material_kind_before_replacing_the_scene() {
    let reader = MemoryReader::default();
    reader
        .insert(
            MATERIAL,
            json!({"kind":"screen","shader":SHADER})
                .to_string()
                .into_bytes(),
        )
        .unwrap();
    reader.insert(SHADER, Vec::new()).unwrap();
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader))
        .add_plugin(ScenePlugin);
    let scene: SceneDocument =
        serde_json::from_value(json!({"version":20,"entities":[{"mesh3d":mesh()}]})).unwrap();
    let old = app.world.spawn();
    assert!(matches!(load_scene_into_world(&mut app.world,&scene),
        Err(phi_scene::ScenePrepareError::Assets(phi_scene::SceneError::AssetNotReady(path))) if path==MATERIAL));
    assert!(app.world.is_alive(old));
    app.world
        .get_resource_mut::<AssetServer>()
        .unwrap()
        .wait_ready(&[AssetPath::new(MATERIAL).unwrap()], Duration::from_secs(2))
        .unwrap();
    assert!(matches!(load_scene_into_world(&mut app.world,&scene),
        Err(phi_scene::ScenePrepareError::Assets(phi_scene::SceneError::ExpectedMesh { path, .. })) if path==MATERIAL));
    assert!(app.world.is_alive(old));
}
