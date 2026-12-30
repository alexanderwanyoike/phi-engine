//! A saved sky material, sky shader or param image changes the running desktop game, and a sky
//! error of the renderer shows in `engine.state`. A broken save keeps the last good sky.

#![cfg(not(target_arch = "wasm32"))]

#[path = "support/reload_project.rs"]
mod reload_project;

use phi_asset::AssetPath;
use phi_core::App;
use phi_render::{MaterialState, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::MaterialFile;
use reload_project::{save, start, wait_for_colours, SIZE};
use serde_json::{json, Value};

const MATERIAL: &str = "assets/materials/test-sky.mat";
const SHADER: &str = "assets/shaders/test-sky.wesl";
const IMAGE: &str = "assets/images/sky.png";
const RED: &[u8] = include_bytes!("fixtures/asset_reload/red.png");
const BLUE: &[u8] = include_bytes!("fixtures/asset_reload/blue.png");

/// A test sky of the colour of its image times `gain`.
const IMAGE_SKY: &str = r#"
import phi::sky::SkyInput;

struct Params { gain: f32 }
@group(3) @binding(10) var<uniform> params: Params;
@group(3) @binding(11) var sky_map: texture_2d<f32>;
@group(3) @binding(15) var sky_sampler: sampler;

fn sky(input: SkyInput) -> vec3<f32> {
    return textureSample(sky_map, sky_sampler, vec2<f32>(0.5)).rgb * params.gain;
}
"#;

fn material(gain: f32) -> Value {
    json!({ "kind": "sky", "shader": SHADER, "params": { "skyMap": IMAGE, "gain": gain } })
}

/// A project with the image sky and a cube far below the default camera, so the 3D pass draws.
fn project() -> tempfile::TempDir {
    let scene = json!({
        "version": 21,
        "environment": { "sky": { "material": MATERIAL } },
        "entities": [
            {
                "name": "Floor",
                "transform3d": {
                    "position": [0.0, -500.0, 0.0], "rotation": [0.0, 0.0, 0.0, 1.0], "scale": [1.0, 1.0, 1.0]
                },
                "mesh3d": {
                    "shape": "cube", "material": MaterialFile::default(), "visible": true
                }
            }
        ]
    });
    reload_project::project(
        &scene,
        &[
            (MATERIAL, material(1.0).to_string().as_bytes()),
            (SHADER, IMAGE_SKY.as_bytes()),
            (IMAGE, RED),
        ],
    )
}

fn wait_for_sky(
    app: &mut App,
    renderer: &mut HeadlessRenderer,
    description: &str,
    test: impl Fn([u8; 3]) -> bool,
) {
    wait_for_colours(app, renderer, [SIZE / 2], description, |[colour], _| {
        test(colour)
    });
}

fn red([r, g, b]: [u8; 3]) -> bool {
    r > 120 && r > g.saturating_add(60) && r > b.saturating_add(60)
}

fn sky_error(renderer: &HeadlessRenderer) -> Option<String> {
    let states = renderer.material_states();
    match states.get(&AssetPath::new(MATERIAL).unwrap()).unwrap() {
        MaterialState::Ready => None,
        MaterialState::Failed(error) => Some(error.to_string()),
        MaterialState::LoadFailed(error) => Some(error.to_string()),
    }
}

#[test]
fn a_saved_sky_material_shader_or_param_image_changes_the_running_game() {
    let project = project();
    let path = project.path();
    let mut app = start(path);
    let mut renderer =
        HeadlessRenderer::new_with_level(SIZE, SIZE, Some(RenderLevel::Standard)).unwrap();
    wait_for_sky(&mut app, &mut renderer, "the red sky did not show", red);

    save(&path.join(MATERIAL), material(0.0).to_string().as_bytes());
    wait_for_sky(
        &mut app,
        &mut renderer,
        "the saved gain did not show",
        |colour| colour.iter().all(|channel| *channel < 20),
    );

    save(&path.join(MATERIAL), material(1.0).to_string().as_bytes());
    wait_for_sky(&mut app, &mut renderer, "the gain of 1 did not show", red);
    save(&path.join(IMAGE), BLUE);
    wait_for_sky(
        &mut app,
        &mut renderer,
        "the saved image did not show",
        |[r, _, b]| b > r.saturating_add(60),
    );

    let green = IMAGE_SKY.replace(
        "textureSample(sky_map, sky_sampler, vec2<f32>(0.5)).rgb",
        "vec3<f32>(0.0, 1.0, 0.0)",
    );
    save(&path.join(SHADER), green.as_bytes());
    wait_for_sky(
        &mut app,
        &mut renderer,
        "the saved shader did not show",
        |[r, g, b]| g > r.saturating_add(60) && g > b.saturating_add(60),
    );
}

#[test]
fn a_broken_sky_save_keeps_the_last_good_sky_and_the_next_good_save_clears_its_error() {
    let project = project();
    let path = project.path();
    let mut app = start(path);
    let mut renderer =
        HeadlessRenderer::new_with_level(SIZE, SIZE, Some(RenderLevel::Standard)).unwrap();
    wait_for_sky(&mut app, &mut renderer, "the red sky did not show", red);

    // WESL and Naga accept an override with no value. Only the pipeline of wgpu refuses it.
    let pipeline_error =
        IMAGE_SKY.replace("params.gain;", "params.gain * level;") + "override level: f32;\n";
    let mut wrong_param = material(1.0);
    wrong_param["params"]["gian"] = json!(1.0);
    for (file, text, message) in [
        (
            SHADER,
            IMAGE_SKY.to_owned() + "fn broken( {\n",
            Some("expected"),
        ),
        (SHADER, pipeline_error, Some("level")),
        (SHADER, IMAGE_SKY.to_owned(), None),
        (MATERIAL, wrong_param.to_string(), Some("gian")),
        (MATERIAL, "{".to_owned(), Some("EOF")),
    ] {
        let log = phi_test_log::log_text(|| {
            save(&path.join(file), text.as_bytes());
            wait_for_colours(
                &mut app,
                &mut renderer,
                [SIZE / 2],
                "the save did not change the state of the sky",
                |[colour], renderer| {
                    let error = sky_error(renderer);
                    assert!(
                        red(colour),
                        "the last good sky is gone: {colour:?} {error:?}"
                    );
                    match (&error, message) {
                        (Some(error), Some(message)) => error.contains(message),
                        (error, message) => error.is_none() && message.is_none(),
                    }
                },
            );
        });
        if let Some(error) = sky_error(&renderer) {
            let line = error.lines().next().unwrap();
            assert_eq!(log.matches(line).count(), 1, "{error}\n{log}");
        }
    }

    save(&path.join(MATERIAL), material(0.0).to_string().as_bytes());
    wait_for_colours(
        &mut app,
        &mut renderer,
        [SIZE / 2],
        "the good save did not show",
        |[colour], renderer| {
            colour.iter().all(|channel| *channel < 20) && sky_error(renderer).is_none()
        },
    );
}

#[cfg(feature = "live_tools")]
#[test]
fn a_bad_sky_shader_from_the_renderer_shows_in_the_sky_state_of_the_engine() {
    use phi_rpc::{ProjectFolder, RpcDispatcher};
    /// A sky shader with a type error in `fn sky` on line 3.
    const BAD_SKY: &str = "import phi::sky::SkyInput;\n\nfn sky(input: SkyInput) -> vec3<f32> {\n    return input.ray.x;\n}\n";

    let project = project();
    let path = project.path();
    let mut app = start(path);
    let mut renderer =
        HeadlessRenderer::new_with_level(SIZE, SIZE, Some(RenderLevel::Standard)).unwrap();
    wait_for_sky(&mut app, &mut renderer, "the red sky did not show", red);
    let mut rpc = RpcDispatcher::new(64, 64, ProjectFolder::new(path));
    let material = AssetPath::new(MATERIAL).unwrap();

    save(&path.join(SHADER), BAD_SKY.as_bytes());
    wait_for_colours(
        &mut app,
        &mut renderer,
        [],
        "the bad shader did not fail",
        |[], renderer| {
            matches!(
                renderer.material_states().get(&material),
                Some(MaterialState::Failed(_))
            )
        },
    );
    // The desktop host gives the renderer states to the world after each frame.
    app.world.insert_resource(renderer.material_states());

    let state = rpc.dispatch(&mut app, "engine.state", json!({})).unwrap();

    let sky_state = &state["environment"]["sky_state"];
    assert_eq!(sky_state["state"], "failed", "{sky_state}");
    let error = sky_state["error"].as_str().unwrap();
    assert!(
        error.starts_with(&format!("{SHADER}: in fn sky (line 3): ")),
        "{error}"
    );
}
