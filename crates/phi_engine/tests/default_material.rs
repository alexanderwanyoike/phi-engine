#[path = "../../phi_scene/tests/gltf_fixture/glb.rs"]
mod glb;
#[path = "../../phi_scene/tests/gltf_fixture/skinned_mesh.rs"]
mod mesh;

use phi_asset::{AssetServer, MemoryReader};
use phi_engine::{LoadedProject, ProjectError};
use phi_render::FrameDesc;
use phi_scene::{export_scene, MaterialFile};
use phi_script::ScriptSource;
use serde_json::{json, Value};
use std::path::Path;

const DEFAULT: &str = "assets/materials/shared.mat";
const OTHER: &str = "assets/materials/other.mat";
const SHADER: &str = "assets/shaders/main.wesl";
const MODEL: &str = "assets/models/strip.glb";

fn project(entities: Value) -> Result<LoadedProject, ProjectError> {
    let scripts =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/scene_change/scripts/index.ts");
    let scene = json!({"version":20, "entities":entities});
    LoadedProject::from_sources(
        &format!("[project]\nname = 'Default'\n[render]\ndefault_material = '{DEFAULT}'\n"),
        [("scenes/main.scn".to_owned(), scene.to_string())].into(),
        Default::default(),
        Default::default(),
        ScriptSource::Watched(scripts),
    )
}

fn cube(name: &str, file: Option<&str>) -> Value {
    let mut material = serde_json::to_value(MaterialFile::default()).unwrap();
    if let Some(file) = file {
        material["file"] = json!(file);
    }
    json!({"name":name, "transform3d":{"position":[0,0,0],"rotation":[0,0,0,1],"scale":[1,1,1]},
           "mesh3d":{"shape":"cube","material":material,"visible":true}})
}

fn reader(default: Value) -> MemoryReader {
    let reader = MemoryReader::default();
    reader
        .insert(DEFAULT, default.to_string().into_bytes())
        .unwrap();
    reader
        .insert(
            OTHER,
            json!({"kind":"mesh","shader":SHADER})
                .to_string()
                .into_bytes(),
        )
        .unwrap();
    reader.insert(SHADER, Vec::new()).unwrap();
    reader
}

#[test]
fn inherited_explicit_and_standard_materials_round_trip() {
    let mut inherited = cube("Inherited", None);
    inherited["mesh3d"]["material"]["params"] = json!({"width":4});
    let entities = json!([
        inherited,
        cube("Other", Some(OTHER)),
        cube("Standard", Some("standard"))
    ]);
    let project = project(entities.clone()).unwrap();
    project
        .check_assets(&[DEFAULT.to_owned(), OTHER.to_owned()].into())
        .unwrap();
    let reader = reader(json!({"kind":"mesh","shader":SHADER}));
    let app = project
        .build_app_with_assets(true, AssetServer::new(reader))
        .unwrap();
    let frame = FrameDesc::extract(&app.world);
    assert_eq!(frame.meshes.len(), 3);
    let exported = serde_json::to_value(export_scene(&app.world).unwrap()).unwrap();
    for mesh in &frame.meshes {
        let entity = mesh.entity.unwrap();
        let name = &app.world.get_component::<phi_core::Name>(entity).unwrap().0;
        let path = mesh
            .material
            .file
            .map(|file| frame.assets.materials.get(file).unwrap().path().to_string());
        let expected = match name.as_str() {
            "Inherited" => {
                assert!(frame.material_params[&entity].contains_key("width"));
                Some(DEFAULT)
            }
            "Other" => Some(OTHER),
            "Standard" => None,
            _ => panic!("unexpected mesh {name}"),
        };
        assert_eq!(path.as_deref(), expected);
        let by_name = |node: &&Value| node["name"].as_str() == Some(name.as_str());
        let actual = exported["entities"]
            .as_array()
            .unwrap()
            .iter()
            .find(by_name)
            .unwrap();
        let original = entities.as_array().unwrap().iter().find(by_name).unwrap();
        assert_eq!(actual["mesh3d"], original["mesh3d"]);
    }
}

#[test]
fn a_model_inherits_the_shader_and_keeps_its_imported_material() {
    let project = project(json!([{"model":MODEL}])).unwrap();
    let reader = reader(json!({"kind":"mesh","shader":SHADER}));
    let (mut root, bin) = mesh::skinned_mesh();
    root["materials"] = json!([{"pbrMetallicRoughness":{"roughnessFactor":0.25}}]);
    root["meshes"][0]["primitives"][0]["material"] = json!(0);
    reader.insert(MODEL, glb::glb(root, bin)).unwrap();
    let app = project
        .build_app_with_assets(true, AssetServer::new(reader))
        .unwrap();
    let frame = FrameDesc::extract(&app.world);
    let material = frame.meshes[0].material;
    assert_eq!(
        frame
            .assets
            .materials
            .get(material.file.unwrap())
            .unwrap()
            .path()
            .to_string(),
        DEFAULT
    );
    assert_eq!(material.roughness, 0.25);
}

#[test]
fn the_project_file_list_includes_the_default_even_with_no_meshes() {
    let project = project(json!([])).unwrap();
    let error = project
        .check_assets(&Default::default())
        .unwrap_err()
        .to_string();
    assert!(
        error.contains(DEFAULT) && error.contains("phi.toml"),
        "{error}"
    );
}

#[test]
fn the_default_cannot_add_passes_to_a_blended_mesh_or_model() {
    let mut cube = cube("Glass", None);
    cube["mesh3d"]["material"]["alpha_mode"] = json!("blend");
    for entity in [cube, json!({"model":MODEL})] {
        let reader = reader(json!({"kind":"mesh","shader":SHADER,"passes":[{"shader":SHADER}]}));
        let (mut root, bin) = mesh::skinned_mesh();
        root["materials"] = json!([{"alphaMode":"BLEND"}]);
        root["meshes"][0]["primitives"][0]["material"] = json!(0);
        reader.insert(MODEL, glb::glb(root, bin)).unwrap();
        let error = project(json!([entity]))
            .unwrap()
            .build_app_with_assets(true, AssetServer::new(reader))
            .err()
            .expect("blend with passes")
            .to_string();
        assert!(
            error.contains(DEFAULT) && error.contains("blend"),
            "{error}"
        );
    }
}

#[test]
fn loading_a_prepared_model_checks_the_current_project_default() {
    let project = project(json!([])).unwrap();
    let source = reader(json!({"kind":"mesh","shader":SHADER}));
    let (mut root, bin) = mesh::skinned_mesh();
    root["materials"] = json!([{"alphaMode":"BLEND"}]);
    root["meshes"][0]["primitives"][0]["material"] = json!(0);
    source.insert(MODEL, glb::glb(root, bin)).unwrap();
    let mut app = project
        .build_app_with_assets(true, AssetServer::new(source.clone()))
        .unwrap();
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    server.hold([phi_asset::AssetPath::new(MODEL).unwrap()]);
    server.complete_held().unwrap();
    let scene: phi_scene::SceneDocument =
        serde_json::from_value(json!({"version":20,"entities":[{"model":MODEL}]})).unwrap();
    let prepared = scene.prepare(&mut app.world).unwrap();
    source
        .insert(
            DEFAULT,
            json!({"kind":"mesh","shader":SHADER,"passes":[{"shader":SHADER}]})
                .to_string()
                .into_bytes(),
        )
        .unwrap();
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    let path = phi_asset::AssetPath::new(DEFAULT).unwrap();
    server.reload(path.file());
    server
        .wait_ready(&[path], std::time::Duration::from_secs(2))
        .unwrap();
    let original = app.world.spawn();
    let result = prepared.load(&mut app.world);
    assert!(
        matches!(&result, Err(phi_scene::SceneError::BlendedMaterialPasses(path)) if path == DEFAULT),
        "{result:?}"
    );
    assert!(app.world.is_alive(original));
}
