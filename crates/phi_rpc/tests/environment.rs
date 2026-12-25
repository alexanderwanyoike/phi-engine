//! Tests that RPC changes the environment of a game while it runs.

use std::{num::NonZeroUsize, path::Path};

use phi_asset::{AssetPath, AssetServer, FileReader, LoadState, MemoryReader, ReadResult};
use phi_core::{App, Color};
use phi_render::{MaterialState, MaterialStates, ShaderError};
use phi_rpc::{ProjectFolder, RpcDispatcher};
use phi_scene::{Environment, GameMaterial, ScenePlugin, Sky};
use serde_json::json;

#[path = "../../phi_scene/tests/cube_map_fixture/mod.rs"]
mod cube_map_fixture;
#[path = "environment/sky_light_file.rs"]
mod sky_light_file;

const SKY: &str = "assets/materials/space-sky.mat";
const STONE: &str = "assets/materials/stone.mat";
const SHADER: &str = "assets/shaders/space.wesl";

fn game() -> (App, RpcDispatcher) {
    let mut app = App::new();
    app.add_plugin(ScenePlugin);
    let folder = ProjectFolder::new(Path::new(env!("CARGO_TARGET_TMPDIR")));
    (app, RpcDispatcher::new(64, 64, folder))
}

/// A game with a sky material and a mesh material that it has not loaded yet.
fn game_with_materials() -> (App, RpcDispatcher) {
    game_with_reader(materials())
}

fn materials() -> MemoryReader {
    let reader = MemoryReader::default();
    for (path, kind) in [(SKY, "sky"), (STONE, "mesh")] {
        let file = json!({ "kind": kind, "shader": SHADER });
        reader.insert(path, file.to_string().into_bytes()).unwrap();
    }
    reader
        .insert(
            SHADER,
            b"fn sky(input: SkyInput) -> vec3<f32> { return vec3<f32>(0.0); }".to_vec(),
        )
        .unwrap();
    reader
}

fn game_with_reader(reader: impl FileReader) -> (App, RpcDispatcher) {
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader))
        .add_plugin(ScenePlugin);
    let folder = ProjectFolder::new(Path::new(env!("CARGO_TARGET_TMPDIR")));
    (app, RpcDispatcher::new(64, 64, folder))
}

#[test]
fn the_environment_method_sets_a_sky_material_and_clears_it_to_the_gradient() {
    let (mut app, mut rpc) = game_with_materials();
    let sky = json!({ "material": SKY, "params": { "starDensity": 1.4 } });

    let result = rpc.dispatch(
        &mut app,
        "render.environment",
        json!({ "sky": sky, "fog_density": 0.5 }),
    );

    let result = result.unwrap();
    assert_eq!(result["kind"], "environment_updated");
    assert_eq!(result["sky"], sky);
    assert_eq!(result["fog_density"], 0.5);
    let server = app.world.get_resource::<AssetServer>().unwrap();
    assert_eq!(
        server.state(&AssetPath::new(SKY).unwrap()),
        Some(&LoadState::Ready)
    );
    let live = app.world.get_resource::<Sky>().unwrap();
    assert_eq!(
        server.path(live.material.unwrap()).unwrap().to_string(),
        SKY
    );

    let result = rpc
        .dispatch(&mut app, "render.environment", json!({ "sky": "gradient" }))
        .unwrap();

    assert_eq!(result["sky"], "gradient", "{result}");
    assert_eq!(app.world.get_resource::<Sky>(), Some(&Sky::default()));
}

#[test]
fn the_scene_export_keeps_the_sky_that_render_environment_set() {
    let (mut app, mut rpc) = game_with_materials();
    let sky = json!({ "material": SKY, "params": { "starDensity": 1.4 } });
    rpc.dispatch(&mut app, "render.environment", json!({ "sky": sky }))
        .unwrap();

    let scene = rpc.dispatch(&mut app, "scene.export", json!({})).unwrap();

    assert_eq!(scene["environment"]["sky"], sky, "{scene}");
}

/// Sets the sky material and the fog, then gives the environment and the sky after a bad call.
fn refuse_sky(sky: serde_json::Value) -> (String, App) {
    let (mut app, mut rpc) = game_with_materials();
    rpc.dispatch(
        &mut app,
        "render.environment",
        json!({ "sky": { "material": SKY }, "fog_density": 0.5 }),
    )
    .unwrap();
    let error = rpc
        .dispatch(
            &mut app,
            "render.environment",
            json!({ "sky": sky, "fog_density": 0.25 }),
        )
        .unwrap_err();
    assert_eq!(
        app.world.get_resource::<Environment>().unwrap().fog_density,
        0.5
    );
    let server = app.world.get_resource::<AssetServer>().unwrap();
    let live = app.world.get_resource::<Sky>().unwrap();
    assert_eq!(
        server.path(live.material.unwrap()).unwrap().to_string(),
        SKY
    );
    (error, app)
}

#[test]
fn a_mesh_material_as_the_sky_gives_an_error_and_keeps_the_environment() {
    let (error, _) = refuse_sky(json!({ "material": STONE }));

    assert!(
        error.starts_with(&format!("environment.sky: {STONE} is a mesh material.")),
        "{error}"
    );
}

#[test]
fn a_sky_material_that_cannot_load_gives_the_load_error_and_keeps_the_environment() {
    let missing = "assets/materials/missing-sky.mat";
    let (error, _) = refuse_sky(json!({ "material": missing }));

    assert!(error.contains(missing), "{error}");
}

#[test]
fn the_environment_method_changes_the_fog_while_the_game_runs() {
    let (mut app, mut rpc) = game();
    rpc.dispatch(&mut app, "playtest.step", json!({ "count": 2 }))
        .unwrap();

    let result = rpc
        .dispatch(
            &mut app,
            "render.environment",
            json!({
                "fog_color": { "r": 0.2, "g": 0.3, "b": 0.4, "a": 0.8 },
                "fog_density": 0.05
            }),
        )
        .unwrap();
    rpc.dispatch(&mut app, "playtest.step", json!({ "count": 1 }))
        .unwrap();

    let expected = Environment {
        fog_color: Color::rgba(0.2, 0.3, 0.4, 0.8),
        fog_density: 0.05,
        ..Default::default()
    };
    assert_eq!(result["kind"], "environment_updated");
    assert_eq!(app.world.get_resource::<Environment>(), Some(&expected));
}

#[test]
fn the_environment_method_refuses_an_unknown_name() {
    let (mut app, mut rpc) = game();

    let error = rpc
        .dispatch(&mut app, "render.environment", json!({ "fog": 0.1 }))
        .unwrap_err();

    assert!(error.contains("fog"), "{error}");
    assert_eq!(
        app.world.get_resource::<Environment>(),
        Some(&Environment::default())
    );
}

#[test]
fn the_state_of_the_engine_has_the_environment() {
    let (mut app, mut rpc) = game();

    let state = rpc.dispatch(&mut app, "engine.state", json!({})).unwrap();

    let mut expected = serde_json::to_value(Environment::default()).unwrap();
    expected["sky_turn"] = json!(0.0);
    expected["sky"] = json!("gradient");
    expected["sky_light_file"] = json!(null);
    expected["sky_state"] = json!(null);
    assert_eq!(state["environment"], expected);
}

#[test]
fn the_state_of_the_engine_has_the_sky_and_its_load_state() {
    let (mut app, mut rpc) = game_with_materials();
    let sky = json!({ "material": SKY, "params": { "starDensity": 1.4 } });
    rpc.dispatch(&mut app, "render.environment", json!({ "sky": sky }))
        .unwrap();

    let state = rpc.dispatch(&mut app, "engine.state", json!({})).unwrap();

    assert_eq!(state["environment"]["sky"], sky);
    assert_eq!(
        state["environment"]["sky_state"],
        json!({ "state": "ready" })
    );

    let missing = "assets/materials/missing-sky.mat";
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    let material = server.load::<GameMaterial>(missing).unwrap();
    let _ = server.wait_ready(
        &[AssetPath::new(missing).unwrap()],
        std::time::Duration::from_secs(2),
    );
    app.insert_resource(Sky {
        material: Some(material),
        ..Sky::default()
    });

    let state = rpc.dispatch(&mut app, "engine.state", json!({})).unwrap();

    let sky_state = &state["environment"]["sky_state"];
    assert_eq!(sky_state["state"], "failed", "{sky_state}");
    assert!(
        sky_state["error"].as_str().unwrap().contains(missing),
        "{sky_state}"
    );
}

#[test]
fn the_state_of_the_engine_gives_a_sky_it_cannot_write_as_failed() {
    let (mut app, mut rpc) = game_with_materials();
    let mut other = AssetServer::new(MemoryReader::default());
    let material = other.load::<GameMaterial>(SKY).unwrap();
    app.insert_resource(Sky {
        material: Some(material),
        ..Sky::default()
    });

    let state = rpc.dispatch(&mut app, "engine.state", json!({}));

    assert!(state.is_ok(), "{state:?}");
    let environment = &state.unwrap()["environment"];
    assert_eq!(environment["sky"], json!(null), "{environment}");
    assert_eq!(environment["sky_state"]["state"], "failed", "{environment}");
    assert!(
        !environment["sky_state"]["error"]
            .as_str()
            .unwrap()
            .is_empty(),
        "{environment}"
    );
    assert_eq!(environment["fog_density"], 0.0);
}

#[test]
fn the_state_of_the_engine_checks_the_kind_of_a_sky_material_when_it_loads() {
    let (mut app, mut rpc) = game_with_materials();
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    server.hold([AssetPath::new(STONE).unwrap()]);
    let patch = serde_json::from_value(json!({ "sky": { "material": STONE } })).unwrap();
    phi_scene::apply_scene_command(
        &mut app.world,
        phi_scene::SceneCommand::SetEnvironment(patch),
    )
    .unwrap();
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    server.complete_held().unwrap();

    let state = rpc.dispatch(&mut app, "engine.state", json!({})).unwrap();

    let sky_state = &state["environment"]["sky_state"];
    assert_eq!(sky_state["state"], "failed", "{sky_state}");
    assert!(
        sky_state["error"]
            .as_str()
            .unwrap()
            .starts_with(&format!("environment.sky: {STONE} is a mesh material.")),
        "{sky_state}"
    );
}

/// The files of `materials`, where an image never finishes its load.
struct ImageThatLoads(MemoryReader);

const STARS: &str = "assets/images/stars.png";

impl FileReader for ImageThatLoads {
    fn start(&mut self, path: &AssetPath) {
        if path.to_string() != STARS {
            self.0.start(path);
        }
    }

    fn poll(&mut self) -> Vec<ReadResult> {
        self.0.poll()
    }
}

#[test]
fn the_state_of_the_engine_checks_the_kind_of_a_sky_material_while_its_images_load() {
    let (mut app, mut rpc) = game_with_reader(ImageThatLoads(materials()));
    let patch = serde_json::from_value(json!({
        "sky": { "material": STONE, "params": { "stars": STARS } }
    }))
    .unwrap();
    phi_scene::apply_scene_command(
        &mut app.world,
        phi_scene::SceneCommand::SetEnvironment(patch),
    )
    .unwrap();
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    server
        .wait_ready(
            &[AssetPath::new(STONE).unwrap()],
            std::time::Duration::from_secs(5),
        )
        .unwrap();

    let state = rpc.dispatch(&mut app, "engine.state", json!({})).unwrap();

    let sky_state = &state["environment"]["sky_state"];
    assert_eq!(sky_state["state"], "failed", "{sky_state}");
    assert!(
        sky_state["error"]
            .as_str()
            .unwrap()
            .starts_with(&format!("environment.sky: {STONE} is a mesh material.")),
        "{sky_state}"
    );
}

#[test]
fn the_state_of_the_engine_gives_a_sky_that_still_loads() {
    let (mut app, mut rpc) = game_with_materials();
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    server.hold([AssetPath::new(SKY).unwrap()]);
    let material = server.load::<GameMaterial>(SKY).unwrap();
    app.insert_resource(Sky {
        material: Some(material),
        ..Sky::default()
    });

    let state = rpc.dispatch(&mut app, "engine.state", json!({})).unwrap();

    assert_eq!(
        state["environment"]["sky_state"],
        json!({ "state": "loading" })
    );
}

#[test]
fn the_environment_method_changes_and_preserves_sky_light_settings() {
    let (mut app, mut rpc) = game();
    rpc.dispatch(
        &mut app,
        "render.environment",
        json!({
            "sky_light_intensity": 0.8, "sky_light_rotation": 1.0
        }),
    )
    .unwrap();
    rpc.dispatch(
        &mut app,
        "render.environment",
        json!({"sky_light_intensity": 1.2}),
    )
    .unwrap();
    let state = rpc.dispatch(&mut app, "engine.state", json!({})).unwrap();
    assert_eq!(
        state["environment"]["sky_light_intensity"]
            .as_f64()
            .unwrap() as f32,
        1.2
    );
    assert_eq!(state["environment"]["sky_light_rotation"], 1.0);
}

#[test]
fn the_state_of_the_engine_gives_the_shader_and_param_errors_of_the_sky() {
    let shader_error = ShaderError {
        line: NonZeroUsize::new(4),
        ..ShaderError::at_file(&AssetPath::new(SHADER).unwrap(), "a type error")
    };
    let param_error = ShaderError::at_file(
        &AssetPath::new(SKY).unwrap(),
        "no shader of this material has a parameter \"starDensty\". \
         Its parameters are planetDirection, starDensity",
    );
    for error in [shader_error, param_error] {
        let (mut app, mut rpc) = game_with_materials();
        rpc.dispatch(
            &mut app,
            "render.environment",
            json!({ "sky": { "material": SKY } }),
        )
        .unwrap();
        app.insert_resource(MaterialStates::from_iter([(
            AssetPath::new(SKY).unwrap(),
            MaterialState::Failed(error.clone()),
        )]));

        let state = rpc.dispatch(&mut app, "engine.state", json!({})).unwrap();

        assert_eq!(
            state["environment"]["sky_state"],
            json!({ "state": "failed", "error": error.to_string() })
        );
    }
}

#[test]
fn the_environment_method_turns_the_sky_and_the_state_gives_the_turn() {
    let (mut app, mut rpc) = game();

    rpc.dispatch(&mut app, "render.environment", json!({ "sky_turn": 1.5 }))
        .unwrap();
    let state = rpc.dispatch(&mut app, "engine.state", json!({})).unwrap();

    assert_eq!(state["environment"]["sky_turn"], 1.5);
}

#[test]
fn the_environment_method_refuses_a_turn_that_is_not_a_finite_number() {
    let (mut app, mut rpc) = game();

    let error = rpc
        .dispatch(&mut app, "render.environment", json!({ "sky_turn": 1e39 }))
        .unwrap_err();

    assert!(
        error.contains("sky_turn must be a finite number of radians"),
        "{error}"
    );
    let state = rpc.dispatch(&mut app, "engine.state", json!({})).unwrap();
    assert_eq!(state["environment"]["sky_turn"], 0.0);
}

#[test]
fn the_environment_result_gives_a_turn_of_0() {
    let (mut app, mut rpc) = game();

    let result = rpc
        .dispatch(
            &mut app,
            "render.environment",
            json!({ "fog_density": 0.1 }),
        )
        .unwrap();

    assert_eq!(result["sky_turn"], 0.0, "{result}");
}
