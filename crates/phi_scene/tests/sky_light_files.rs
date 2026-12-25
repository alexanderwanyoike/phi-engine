//! Tests that a scene names its sky light file, waits for its cubes and keeps it on export.

use std::time::Duration;

use phi_asset::{AssetPath, AssetServer, MemoryReader};
use phi_core::App;
use phi_scene::{
    apply_scene_command, export_scene, load_scene_into_world, PrefabLibrary, SceneCommand,
    SceneDocument, SceneError, ScenePlugin, ScenePrepareError, Sky,
};
use serde_json::{json, Value};

#[path = "cube_map_fixture/mod.rs"]
mod cube_map_fixture;
use cube_map_fixture::Ktx2;

const DIFFUSE: &str = "assets/sky/storm-diffuse.ktx2";
const SPECULAR: &str = "assets/sky/storm-specular.ktx2";

fn light_file() -> Value {
    json!({ "diffuse": DIFFUSE, "specular": SPECULAR })
}

fn scene(environment: Value) -> SceneDocument {
    serde_json::from_value(json!({ "version": 22, "environment": environment }))
        .unwrap_or_else(|error| panic!("the scene must read: {error}"))
}

fn app() -> App {
    let reader = MemoryReader::default();
    let cube = Ktx2::cube(2, &[[[1.0; 4]; 6]; 2]).bytes();
    reader.insert(DIFFUSE, cube.clone()).unwrap();
    reader.insert(SPECULAR, cube).unwrap();
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader))
        .add_plugin(ScenePlugin);
    app
}

fn ready_app() -> App {
    let mut app = app();
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    let paths: Vec<_> = [DIFFUSE, SPECULAR]
        .into_iter()
        .map(|path| AssetPath::new(path).unwrap())
        .collect();
    server.hold(paths.clone());
    server.wait_ready(&paths, Duration::from_secs(2)).unwrap();
    app
}

#[test]
fn the_scene_load_waits_for_both_cubes_of_the_sky_light_file() {
    let scene = scene(json!({ "sky_light_file": light_file() }));
    assert_eq!(
        scene
            .asset_paths(
                &PrefabLibrary::default(),
                &phi_scene::CollisionLayerNames::default()
            )
            .unwrap(),
        [DIFFUSE, SPECULAR]
            .into_iter()
            .map(|path| AssetPath::new(path).unwrap())
            .collect()
    );
    let mut app = app();
    let old = app.world.spawn();
    assert!(matches!(
        load_scene_into_world(&mut app.world, &scene),
        Err(ScenePrepareError::Assets(SceneError::AssetNotReady(_)))
    ));
    assert!(app.world.is_alive(old));
}

#[test]
fn a_loaded_scene_has_the_two_cubes_and_export_keeps_the_file() {
    let mut app = ready_app();
    load_scene_into_world(
        &mut app.world,
        &scene(json!({ "sky_light_file": light_file(), "sky_light_intensity": 0.5 })),
    )
    .unwrap();

    let sky = app.world.get_resource::<Sky>().unwrap();
    let file = sky.light_file.as_ref().expect("the sky has its light file");
    let server = app.world.get_resource::<AssetServer>().unwrap();
    assert_eq!(server.path(file.diffuse).unwrap().to_string(), DIFFUSE);
    assert_eq!(server.path(file.specular).unwrap().to_string(), SPECULAR);
    let exported = serde_json::to_value(export_scene(&app.world).unwrap()).unwrap();
    assert_eq!(exported["environment"]["sky_light_file"], light_file());
    assert_eq!(exported["environment"]["sky_light_intensity"], 0.5);
}

#[test]
fn export_leaves_out_a_sky_light_file_that_the_scene_does_not_name() {
    let mut app = ready_app();
    load_scene_into_world(&mut app.world, &scene(json!({}))).unwrap();
    let exported = serde_json::to_value(export_scene(&app.world).unwrap()).unwrap();
    assert_eq!(exported["environment"].get("sky_light_file"), None);
}

#[test]
fn a_change_of_the_sky_keeps_the_sky_light_file() {
    let mut app = ready_app();
    load_scene_into_world(
        &mut app.world,
        &scene(json!({ "sky_light_file": light_file() })),
    )
    .unwrap();
    let patch = serde_json::from_value(json!({ "sky": "gradient" })).unwrap();
    apply_scene_command(&mut app.world, SceneCommand::SetEnvironment(patch)).unwrap();

    let exported = serde_json::to_value(export_scene(&app.world).unwrap()).unwrap();
    assert_eq!(exported["environment"]["sky_light_file"], light_file());
}

#[test]
fn a_bad_sky_light_file_gives_an_error_at_its_field() {
    for (file, path) in [
        (json!({ "diffuse": DIFFUSE }), "environment.sky_light_file"),
        (
            json!({ "diffuse": "assets/sky/storm.png", "specular": SPECULAR }),
            "environment.sky_light_file.diffuse",
        ),
        (
            json!({ "diffuse": DIFFUSE, "specular": SPECULAR, "spec": SPECULAR }),
            "environment.sky_light_file",
        ),
    ] {
        let error = serde_json::from_value::<SceneDocument>(json!({
            "version": 22,
            "environment": { "sky_light_file": file }
        }))
        .unwrap_err()
        .to_string();
        assert!(error.starts_with(path), "{error}");
    }
}

#[test]
fn a_sky_light_file_that_cannot_resolve_leaves_the_sky_as_it_was() {
    // A world with no asset server cannot load the cubes.
    let mut world = phi_core::World::new();
    let patch =
        serde_json::from_value(json!({ "sky": "gradient", "sky_light_file": light_file() }))
            .unwrap();

    let error = apply_scene_command(&mut world, SceneCommand::SetEnvironment(patch)).unwrap_err();

    assert!(matches!(error, SceneError::CubeMapAssetStore(_)), "{error}");
    assert_eq!(world.get_resource::<Sky>(), None);
}
