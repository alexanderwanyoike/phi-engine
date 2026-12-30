//! A saved shader changes each mesh material and each screen effect that uses it while the game
//! runs. A broken save keeps the last good look.

#![cfg(not(target_arch = "wasm32"))]

#[path = "support/reload_project.rs"]
mod reload_project;

use phi_asset::AssetPath;
use phi_render::{MaterialState, RenderLevel, ShaderError};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::MaterialFile;
use reload_project::{project, save, start, wait_for_colours, SIZE};
use serde_json::{json, Value};

const SHADER: &str = "assets/shaders/shared.wesl";
/// Each material shows its colour in one half of the frame.
const MATERIALS: [&str; 2] = ["assets/materials/left.mat", "assets/materials/right.mat"];
const HALVES: [u32; 2] = [SIZE / 4, SIZE * 3 / 4];

const GREEN: &str = "vec3<f32>(0.0, 1.0, 0.0)";
const BLUE: &str = "vec3<f32>(0.0, 0.0, 1.0)";

fn is_green([r, g, b]: [u8; 3]) -> bool {
    g > r.saturating_add(60) && g > b.saturating_add(60)
}

fn is_blue([r, g, b]: [u8; 3]) -> bool {
    b > r.saturating_add(60) && b > g.saturating_add(60)
}

fn mesh_shader(colour: &str) -> String {
    format!(
        "import phi::material::hooks::{{Surface, SurfaceInput}};

fn surface(input: SurfaceInput) -> Surface {{
    var surface = input.surface;
    surface.albedo = vec4<f32>(0.0, 0.0, 0.0, 1.0);
    surface.emissive = {colour};
    return surface;
}}
"
    )
}

fn screen_shader(colour: &str) -> String {
    format!(
        "import phi::screen::ScreenInput;

struct Params {{ start: f32 }}
@group(3) @binding(10) var<uniform> params: Params;

fn screen(input: ScreenInput) -> vec4<f32> {{
    let inside = input.uv.x >= params.start && input.uv.x < params.start + 0.5;
    return vec4<f32>(select(input.color.rgb, {colour}, inside), 1.0);
}}
"
    )
}

/// The error of each material when both failed.
fn errors(renderer: &HeadlessRenderer) -> Option<[ShaderError; 2]> {
    let states = renderer.material_states();
    let error = |material| match states.get(&AssetPath::new(material).unwrap()) {
        Some(MaterialState::Failed(error)) => Some(error.clone()),
        _ => None,
    };
    Some([error(MATERIALS[0])?, error(MATERIALS[1])?])
}

fn all_ready(renderer: &HeadlessRenderer) -> bool {
    let states = renderer.material_states();
    MATERIALS.iter().all(|material| {
        states.get(&AssetPath::new(material).unwrap()) == Some(&MaterialState::Ready)
    })
}

/// Saves the shader of both materials in a running game: good, broken in two ways, then good.
/// Then saves one material file broken and good.
fn check_saves(scene: &Value, materials: [Value; 2], shader: fn(&str) -> String) {
    let [left, right] = materials.map(|material| material.to_string());
    let project = project(
        scene,
        &[
            (MATERIALS[0], left.as_bytes()),
            (MATERIALS[1], right.as_bytes()),
            (SHADER, shader(GREEN).as_bytes()),
        ],
    );
    let file = project.path().join(SHADER);
    let mut app = start(project.path());
    let mut renderer =
        HeadlessRenderer::new_with_level(SIZE, SIZE, Some(RenderLevel::Standard)).unwrap();
    wait_for_colours(
        &mut app,
        &mut renderer,
        HALVES,
        "the first shader did not show",
        |colours, renderer| colours.into_iter().all(is_green) && all_ready(renderer),
    );

    let syntax_error = shader(BLUE) + "fn broken( {\n";
    // WESL and Naga accept an override with no value. Only the pipeline of wgpu refuses it.
    let pipeline_error = shader("vec3<f32>(0.0, 0.0, level)") + "override level: f32;\n";
    for (source, message) in [(syntax_error, "expected"), (pipeline_error, "level")] {
        let log = phi_test_log::log_text(|| {
            save(&file, source.as_bytes());
            wait_for_colours(
                &mut app,
                &mut renderer,
                HALVES,
                "the broken shader did not fail",
                |colours, renderer| {
                    let errors = errors(renderer);
                    assert!(
                        colours.into_iter().all(is_green),
                        "the last good look is gone: {colours:?} {errors:?}"
                    );
                    errors.is_some_and(|errors| {
                        errors.iter().all(|error| {
                            error.file.to_string() == SHADER && error.message.contains(message)
                        })
                    })
                },
            );
        });
        let [error, _] = errors(&renderer).unwrap();
        let error = error.to_string();
        let line = error.lines().next().unwrap();
        assert_eq!(log.matches(line).count(), 2, "{error}\n{log}");
    }

    save(&file, shader(BLUE).as_bytes());
    wait_for_colours(
        &mut app,
        &mut renderer,
        HALVES,
        "the good save did not show",
        |colours, renderer| colours.into_iter().all(is_blue) && all_ready(renderer),
    );

    let file = project.path().join(MATERIALS[0]);
    let log = phi_test_log::log_text(|| {
        save(&file, b"{");
        wait_for_colours(
            &mut app,
            &mut renderer,
            HALVES,
            "the broken material file did not fail",
            |colours, renderer| {
                let states = renderer.material_states();
                let state = states.get(&AssetPath::new(MATERIALS[0]).unwrap());
                assert!(
                    colours.into_iter().all(is_blue),
                    "the last good look is gone: {colours:?} {state:?}"
                );
                matches!(state, Some(MaterialState::LoadFailed(_)))
            },
        );
    });
    assert!(log.contains(MATERIALS[0]), "{log}");
    save(&file, left.as_bytes());
    wait_for_colours(
        &mut app,
        &mut renderer,
        HALVES,
        "the good material file did not clear the error",
        |colours, renderer| colours.into_iter().all(is_blue) && all_ready(renderer),
    );
}

#[test]
fn a_saved_mesh_shader_changes_each_material_and_a_broken_save_keeps_the_last_good_look() {
    let cube = |x: f32, file: &str| {
        let mut material = json!(MaterialFile::default());
        material["file"] = json!(file);
        json!({
            "name": file,
            "transform3d": { "position": [x, 0, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1] },
            "mesh3d": { "shape": "cube", "material": material, "visible": true }
        })
    };
    let scene = json!({
        "version": 24,
        "camera3d": {
            "position": [0, 0, 4], "target": [0, 0, 0], "up": [0, 1, 0],
            "fov_y_degrees": 60, "near": 0.1, "far": 100
        },
        "entities": [cube(-1.1, MATERIALS[0]), cube(1.1, MATERIALS[1])]
    });
    let material = json!({ "kind": "mesh", "shader": SHADER });
    check_saves(&scene, [material.clone(), material], mesh_shader);
}

#[test]
fn a_saved_screen_shader_changes_each_effect_and_a_broken_save_keeps_the_last_good_look() {
    let scene = json!({
        "version": 24,
        "environment": { "screen_effects": MATERIALS },
        "entities": []
    });
    let effect = |stage: &str, start: f32| json!({ "kind": "screen", "stage": stage, "shader": SHADER, "params": { "start": start } });
    check_saves(
        &scene,
        [effect("before-tonemap", 0.0), effect("after-tonemap", 0.5)],
        screen_shader,
    );
}
