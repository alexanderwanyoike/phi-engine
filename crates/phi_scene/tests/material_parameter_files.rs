use std::collections::BTreeMap;
use std::io::Cursor;

use phi_asset::{AssetPath, AssetServer, LoadState, MemoryReader};
use phi_core::App;
use phi_scene::{
    export_scene, load_scene_into_world, material_kind_of, GameMaterial, MaterialFile,
    MaterialParamValue, PrefabDocument, PrefabLibrary, SceneDocument, ScenePlugin,
};
use serde_json::{json, Value};

const MATERIAL: &str = "assets/materials/paint.mat";
const SHADER: &str = "assets/shaders/paint.wesl";
const PREFAB: &str = "prefabs/paint.pfb";
const TEXTURE: &str = "assets/images/paint.png";

fn app(material: Value) -> App {
    app_with_reader(material, MemoryReader::default())
}

fn app_with_reader(material: Value, reader: MemoryReader) -> App {
    reader
        .insert(MATERIAL, material.to_string().into_bytes())
        .unwrap();
    reader
        .insert(
            SHADER,
            b"// The default surface hook draws the mesh.\n".to_vec(),
        )
        .unwrap();
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader))
        .add_plugin(ScenePlugin);
    app.world
        .get_resource_mut::<AssetServer>()
        .unwrap()
        .hold([AssetPath::new(MATERIAL).unwrap()]);
    app
}

#[test]
fn a_material_file_loads_its_parameter_defaults() {
    let mut app = app(json!({
        "kind": "mesh",
        "shader": SHADER,
        "params": {"gain": 2.5, "tint": [0.4, 0.3, 0.2, 1.0]}
    }));
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    let handle = server.load::<GameMaterial>(MATERIAL).unwrap();
    let path = AssetPath::new(MATERIAL).unwrap();
    server
        .wait_ready(&[path], std::time::Duration::from_secs(2))
        .unwrap();
    let assets = server.assets::<GameMaterial>();
    let params = assets.get(handle).unwrap().params();
    assert_eq!(
        params["gain"],
        MaterialParamValue::Number(serde_json::Number::from_f64(2.5).unwrap())
    );
    assert_eq!(
        params["tint"],
        MaterialParamValue::Color([0.4, 0.3, 0.2, 1.0])
    );
}

#[test]
fn an_invalid_material_parameter_value_names_its_file_and_key() {
    let mut app = app(json!({"kind": "mesh", "shader": SHADER, "params": {"paintTint": true}}));
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    let path = AssetPath::new(MATERIAL).unwrap();
    let error = server
        .wait_ready(&[path], std::time::Duration::from_secs(2))
        .unwrap_err()
        .to_string();
    assert!(
        error.contains(MATERIAL) && error.contains("paintTint"),
        "{error}"
    );
}

#[test]
fn a_held_material_loads_its_texture_parameter_as_an_image_asset() {
    let reader = MemoryReader::default();
    let mut bytes = Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(
        1,
        1,
        image::Rgba([9, 26, 54, 255]),
    ))
    .write_to(&mut bytes, image::ImageFormat::Png)
    .unwrap();
    reader.insert(TEXTURE, bytes.into_inner()).unwrap();
    let mut app = app_with_reader(
        json!({"kind":"mesh", "shader":SHADER, "params":{"paintMap":TEXTURE}}),
        reader,
    );
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    server.complete_held().unwrap();
    assert_eq!(
        server.state(&AssetPath::new(TEXTURE).unwrap()),
        Some(&LoadState::Ready)
    );
}

#[test]
fn per_mesh_parameters_round_trip_through_scenes_and_prefabs() {
    let values = json!({"gain": 1.5, "tint": [0.2, 0.3, 0.4, 1.0]});
    let mut material = serde_json::to_value(MaterialFile::default()).unwrap();
    material["file"] = json!(MATERIAL);
    material["params"] = values.clone();
    let node = json!({"mesh3d": {"shape": "cube", "material": material, "visible": true}});
    let prefab: PrefabDocument =
        serde_json::from_value(json!({"version": 20, "root": node})).unwrap();
    let library = PrefabLibrary::new(BTreeMap::from([(PREFAB.to_owned(), prefab)])).unwrap();
    let document: SceneDocument = serde_json::from_value(json!({
        "version": 20,
        "entities": [node, {"prefab": PREFAB}]
    }))
    .unwrap();
    let mut app = app(json!({"kind": "mesh", "shader": SHADER}));
    app.world
        .get_resource_mut::<AssetServer>()
        .unwrap()
        .complete_held()
        .unwrap();
    app.insert_resource(library);
    load_scene_into_world(&mut app.world, &document).unwrap();
    let exported = serde_json::to_value(export_scene(&app.world).unwrap()).unwrap();
    let entities = exported["entities"].as_array().unwrap();
    assert_eq!(entities.len(), 2);
    for entity in entities {
        assert_eq!(entity["mesh3d"]["material"]["params"], values);
    }
}

#[test]
fn a_material_file_refuses_a_key_two_times_with_its_json_path() {
    let text = format!(
        "{{\"kind\": \"mesh\", \"shader\": \"{SHADER}\",\n \"params\": {{\"tint\": [1, 0, 0, 1], \"tint\": [0, 1, 0, 1]}}}}"
    );
    let error = material_kind_of(text.as_bytes(), &AssetPath::new(MATERIAL).unwrap())
        .expect_err("a key two times is an error")
        .to_string();
    assert!(
        error.contains(MATERIAL)
            && error.contains("params.tint: the object has the key \"tint\" two times at line 2"),
        "{error}"
    );
}

#[test]
fn a_material_file_refuses_text_after_the_material() {
    let text = format!("{{\"kind\": \"mesh\", \"shader\": \"{SHADER}\"}} x");
    let error = material_kind_of(text.as_bytes(), &AssetPath::new(MATERIAL).unwrap())
        .expect_err("text after the material is an error")
        .to_string();
    assert!(
        error.contains(MATERIAL) && error.contains("trailing characters"),
        "{error}"
    );
}
