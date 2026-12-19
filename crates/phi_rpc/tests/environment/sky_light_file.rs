//! `render.environment` sets the sky light file of the scene.

use phi_asset::{AssetPath, AssetServer, LoadState};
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

    assert_eq!(result.get("sky_light_file"), None, "{result}");
    let sky = app.world.get_resource::<phi_scene::Sky>().unwrap();
    assert_eq!(sky.light_file, None);
    let scene = rpc.dispatch(&mut app, "scene.export", json!({})).unwrap();
    assert_eq!(scene["environment"].get("sky_light_file"), None, "{scene}");
}
