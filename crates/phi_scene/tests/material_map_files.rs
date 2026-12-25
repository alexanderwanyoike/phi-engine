use std::collections::BTreeMap;
use std::time::Duration;

use image::{codecs::png::PngEncoder, ExtendedColorType, ImageEncoder};
use phi_asset::{AssetPath, AssetServer, MemoryReader};
use phi_core::App;
use phi_scene::{
    export_scene, load_scene_into_world, MaterialFile, Mesh3D, PrefabDocument, PrefabLibrary,
    SceneDocument, ScenePlugin, TextureLink,
};
use serde_json::{json, Value};

const BASE: &str = "assets/base.png";
const EMISSIVE: &str = "assets/emissive.png";
const PREFAB: &str = "prefabs/mapped.pfb";

fn mesh() -> Value {
    let mut material = serde_json::to_value(MaterialFile::default()).unwrap();
    material["base_color_texture"] = json!(BASE);
    material["emissive_texture"] = json!(EMISSIVE);
    json!({"shape":"cube", "material":material, "visible":true})
}

fn app() -> App {
    let mut bytes = Vec::new();
    PngEncoder::new(&mut bytes)
        .write_image(&[255; 16], 2, 2, ExtendedColorType::Rgba8)
        .unwrap();
    let reader = MemoryReader::default();
    reader.insert(BASE, bytes.clone()).unwrap();
    reader.insert(EMISSIVE, bytes).unwrap();
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader))
        .add_plugin(ScenePlugin);
    let paths = [
        AssetPath::new(BASE).unwrap(),
        AssetPath::new(EMISSIVE).unwrap(),
    ];
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    server.hold(paths.clone());
    server.wait_ready(&paths, Duration::from_secs(2)).unwrap();
    app
}

fn assert_material(app: &App, entity: phi_core::Entity) {
    let mesh = app.world.get_component::<Mesh3D>(entity).unwrap();
    let server = app.world.get_resource::<AssetServer>().unwrap();
    for (link, path) in [
        (mesh.material.base_color_texture, BASE),
        (mesh.material.emissive_texture, EMISSIVE),
    ] {
        let TextureLink::Image(handle) = link.unwrap() else {
            panic!("expected an image link")
        };
        assert_eq!(server.path(handle).unwrap().to_string(), path);
    }
}

#[test]
fn scene_material_paths_resolve_and_export_in_current_version() {
    let document: SceneDocument = serde_json::from_value(json!({
        "version":18, "entities":[{"name":"mapped","mesh3d":mesh()}]
    }))
    .unwrap();
    let paths = document
        .asset_paths(
            &PrefabLibrary::default(),
            &phi_scene::CollisionLayerNames::default(),
        )
        .unwrap();
    assert_eq!(
        paths,
        [
            AssetPath::new(BASE).unwrap(),
            AssetPath::new(EMISSIVE).unwrap()
        ]
        .into_iter()
        .collect()
    );
    let mut app = app();
    let entity = load_scene_into_world(&mut app.world, &document).unwrap()[0];
    assert_material(&app, entity);
    let exported = serde_json::to_value(export_scene(&app.world).unwrap()).unwrap();
    assert_eq!(exported["version"], phi_scene::SCENE_VERSION);
    assert_eq!(exported["entities"][0]["mesh3d"], mesh());
}

#[test]
fn a_prefab_material_resolves_both_texture_paths() {
    let prefab: PrefabDocument = serde_json::from_value(json!({
        "version":18, "root":{"mesh3d":mesh()}
    }))
    .unwrap();
    let library = PrefabLibrary::new(BTreeMap::from([(PREFAB.to_owned(), prefab)])).unwrap();
    let document: SceneDocument = serde_json::from_value(json!({
        "version":18, "entities":[{"prefab":PREFAB}]
    }))
    .unwrap();
    assert_eq!(
        document
            .asset_paths(&library, &phi_scene::CollisionLayerNames::default())
            .unwrap()
            .len(),
        2
    );
    let mut app = app();
    app.insert_resource(library);
    let entity = load_scene_into_world(&mut app.world, &document).unwrap()[0];
    assert_material(&app, entity);
}

#[test]
fn a_non_image_material_path_is_refused() {
    let mut value = mesh();
    value["material"]["emissive_texture"] = json!("assets/model.glb#Mesh0/Primitive0");
    let error = serde_json::from_value::<SceneDocument>(json!({
        "version":18,"entities":[{"mesh3d":value}]
    }))
    .unwrap_err()
    .to_string();
    assert!(error.contains("emissive_texture"), "{error}");
    assert!(
        error.contains("assets/model.glb#Mesh0/Primitive0"),
        "{error}"
    );
}

#[test]
fn version_seventeen_materials_do_not_get_texture_links() {
    let document: SceneDocument = serde_json::from_value(json!({
        "version":17,"entities":[{"mesh3d":{"shape":"cube","material":MaterialFile::default(),"visible":true}}]
    })).unwrap();
    assert_eq!(document.version, phi_scene::SCENE_VERSION);
    let encoded = serde_json::to_value(document).unwrap();
    assert!(encoded["entities"][0]["mesh3d"]["material"]
        .get("base_color_texture")
        .is_none());
    assert!(encoded["entities"][0]["mesh3d"]["material"]
        .get("emissive_texture")
        .is_none());
}
