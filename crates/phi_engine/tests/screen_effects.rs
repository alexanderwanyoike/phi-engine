use phi_asset::{AssetServer, MemoryReader};
use phi_engine::{LoadedProject, ProjectError};
use phi_scene::{export_scene, load_scene_into_world, SceneDocument};
use phi_script::ScriptSource;
use serde_json::{json, Value};
use std::path::Path;

const FX: &str = "assets/ink.mat";
const MESH: &str = "assets/stone.mat";

fn project(render: &str, environment: Value) -> Result<LoadedProject, ProjectError> {
    let scripts =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/scene_change/scripts/index.ts");
    let scene = json!({"version":20,"environment":environment});
    LoadedProject::from_sources(
        &format!("[project]\nname='Screen'\n[render]\n{render}"),
        [("scenes/main.scn".to_string(), scene.to_string())].into(),
        Default::default(),
        Default::default(),
        ScriptSource::Watched(scripts),
    )
}

fn assets() -> AssetServer {
    let reader = MemoryReader::default();
    reader
        .insert(
            FX,
            br#"{"kind":"screen","stage":"before-tonemap","shader":"assets/ink.wesl"}"#.to_vec(),
        )
        .unwrap();
    reader
        .insert(
            MESH,
            br#"{"kind":"mesh","shader":"assets/ink.wesl"}"#.to_vec(),
        )
        .unwrap();
    reader.insert("assets/ink.wesl", Vec::new()).unwrap();
    AssetServer::new(reader)
}

#[test]
fn screen_effects_preserve_the_difference_between_an_empty_list_and_an_inherited_list() {
    let project = project(&format!("screen_effects = ['{FX}']"), json!({})).unwrap();
    let error = project
        .check_assets(&Default::default())
        .unwrap_err()
        .to_string();
    assert!(error.contains(FX) && error.contains("phi.toml"), "{error}");
    let mut app = project.build_app_with_assets(true, assets()).unwrap();
    for environment in [
        json!({"screen_effects":[]}),
        json!({"screen_effects":[FX,FX]}),
        json!({}),
    ] {
        let scene: SceneDocument =
            serde_json::from_value(json!({"version":20,"environment":environment})).unwrap();
        load_scene_into_world(&mut app.world, &scene).unwrap();
        let written = serde_json::to_value(export_scene(&app.world).unwrap()).unwrap();
        assert_eq!(
            written["environment"].get("screen_effects"),
            environment.get("screen_effects")
        );
    }
}

#[test]
fn scene_effects_are_asset_dependencies() {
    let project = project("", json!({"screen_effects":[FX]})).unwrap();
    let error = project
        .check_assets(&Default::default())
        .unwrap_err()
        .to_string();
    assert!(error.contains(FX) && error.contains("main.scn"), "{error}");
}

#[test]
fn a_project_cannot_swap_mesh_and_screen_materials() {
    for (render, path) in [
        (format!("default_material='{FX}'"), FX),
        (format!("screen_effects=['{MESH}']"), MESH),
    ] {
        let error = project(&render, json!({}))
            .unwrap()
            .build_app_with_assets(true, assets())
            .err()
            .expect("wrong material kind")
            .to_string();
        assert!(
            error.contains(path) && error.contains("mesh") && error.contains("screen"),
            "{error}"
        );
    }
}
