//! `render.environment` sets the sky light file of the scene.

use phi_asset::{AssetPath, AssetServer, LoadState};
use phi_scene::Environment;
use serde_json::json;

use super::{cube_map_fixture::Ktx2, game_with_reader, materials};

pub(super) const DIFFUSE: &str = "assets/sky/storm-diffuse.ktx2";
pub(super) const SPECULAR: &str = "assets/sky/storm-specular.ktx2";

/// The sky material files of `materials` and two loadable sky light cubes.
pub(super) fn game_with_cubes() -> (phi_core::App, phi_rpc::RpcDispatcher) {
    let reader = materials();
    let cube = Ktx2::cube(2, &[[[0.5; 4]; 6]; 2]).bytes();
    reader.insert(DIFFUSE, cube.clone()).unwrap();
    reader.insert(SPECULAR, cube).unwrap();
    game_with_reader(reader)
}

pub(super) fn light_file() -> serde_json::Value {
    json!({ "diffuse": DIFFUSE, "specular": SPECULAR })
}

#[test]
fn the_environment_method_sets_a_sky_light_file_and_waits_for_its_cubes() {
    let (mut app, mut rpc) = game_with_cubes();

    let result = rpc
        .dispatch(
            &mut app,
            "render.environment",
            json!({ "sky_light_file": light_file(), "sky_light_intensity": 0.5 }),
        )
        .unwrap();

    assert_eq!(result["sky_light_file"], light_file(), "{result}");
    assert_eq!(result["sky_light_intensity"], 0.5);
    let server = app.world.get_resource::<AssetServer>().unwrap();
    for path in [DIFFUSE, SPECULAR] {
        assert_eq!(
            server.state(&AssetPath::new(path).unwrap()),
            Some(&LoadState::Ready),
            "{path}"
        );
    }
    let scene = rpc.dispatch(&mut app, "scene.export", json!({})).unwrap();
    assert_eq!(
        scene["environment"]["sky_light_file"],
        light_file(),
        "{scene}"
    );
}

#[test]
fn a_sky_light_file_of_null_removes_the_file() {
    let (mut app, mut rpc) = game_with_cubes();
    rpc.dispatch(
        &mut app,
        "render.environment",
        json!({ "sky_light_file": light_file() }),
    )
    .unwrap();

    let result = rpc
        .dispatch(
            &mut app,
            "render.environment",
            json!({ "sky_light_file": null }),
        )
        .unwrap();

    // The result has the shape of the environment of engine.state.
    assert_eq!(result.get("sky_light_file"), Some(&json!(null)), "{result}");
    let sky = app.world.get_resource::<phi_scene::Sky>().unwrap();
    assert_eq!(sky.light_file, None);
    let scene = rpc.dispatch(&mut app, "scene.export", json!({})).unwrap();
    assert_eq!(scene["environment"].get("sky_light_file"), None, "{scene}");
}

#[test]
fn a_sky_light_file_that_cannot_load_gives_the_load_error_and_keeps_the_environment() {
    let missing = "assets/sky/missing-specular.ktx2";
    let flat = "assets/sky/flat-diffuse.ktx2";
    let (mut app, mut rpc) = game_with_cubes();
    let one_face = super::cube_map_fixture::Ktx2 {
        face_count: 1,
        ..Ktx2::cube(2, &[[[0.5; 4]; 6]])
    };
    rpc.dispatch(
        &mut app,
        "render.environment",
        json!({ "sky_light_file": light_file(), "fog_density": 0.5 }),
    )
    .unwrap();
    let (mut flat_app, mut flat_rpc) = {
        let reader = super::materials();
        reader.insert(flat, one_face.bytes()).unwrap();
        reader
            .insert(SPECULAR, Ktx2::cube(2, &[[[0.5; 4]; 6]; 2]).bytes())
            .unwrap();
        super::game_with_reader(reader)
    };

    let error = rpc
        .dispatch(
            &mut app,
            "render.environment",
            json!({
                "sky_light_file": { "diffuse": DIFFUSE, "specular": missing },
                "fog_density": 0.25
            }),
        )
        .unwrap_err();
    let flat_error = flat_rpc
        .dispatch(
            &mut flat_app,
            "render.environment",
            json!({ "sky_light_file": { "diffuse": flat, "specular": SPECULAR } }),
        )
        .unwrap_err();

    assert!(error.contains(missing), "{error}");
    assert!(
        flat_error.starts_with(&format!("{flat}: needs a cube")),
        "{flat_error}"
    );
    assert_eq!(
        app.world.get_resource::<Environment>().unwrap().fog_density,
        0.5
    );
    let scene = rpc.dispatch(&mut app, "scene.export", json!({})).unwrap();
    assert_eq!(
        scene["environment"]["sky_light_file"],
        light_file(),
        "{scene}"
    );
    assert_eq!(
        flat_app
            .world
            .get_resource::<phi_scene::Sky>()
            .and_then(|sky| sky.light_file),
        None
    );
}

#[test]
fn the_state_of_the_engine_gives_the_sky_light_file() {
    let (mut app, mut rpc) = game_with_cubes();
    let state = rpc.dispatch(&mut app, "engine.state", json!({})).unwrap();
    assert_eq!(
        state["environment"]["sky_light_file"],
        json!(null),
        "{state}"
    );

    rpc.dispatch(
        &mut app,
        "render.environment",
        json!({ "sky_light_file": light_file() }),
    )
    .unwrap();
    let state = rpc.dispatch(&mut app, "engine.state", json!({})).unwrap();

    assert_eq!(
        state["environment"]["sky_light_file"],
        light_file(),
        "{state}"
    );
}

#[test]
fn a_patch_with_no_sky_light_file_keeps_the_file() {
    let (mut app, mut rpc) = game_with_cubes();
    rpc.dispatch(
        &mut app,
        "render.environment",
        json!({ "sky_light_file": light_file() }),
    )
    .unwrap();

    for patch in [json!({ "fog_density": 0.25 }), json!({ "sky": "gradient" })] {
        let result = rpc
            .dispatch(&mut app, "render.environment", patch.clone())
            .unwrap();
        assert_eq!(result["sky_light_file"], light_file(), "{patch}");
        let scene = rpc.dispatch(&mut app, "scene.export", json!({})).unwrap();
        assert_eq!(
            scene["environment"]["sky_light_file"],
            light_file(),
            "{patch}"
        );
    }
}
