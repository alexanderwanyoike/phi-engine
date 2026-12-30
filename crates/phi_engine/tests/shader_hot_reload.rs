//! A saved shader changes each mesh material and each screen effect that uses it while the game
//! runs. A broken save keeps the last good look.

#![cfg(not(target_arch = "wasm32"))]

#[path = "support/reload_project.rs"]
mod reload_project;

use phi_asset::AssetPath;
use phi_core::App;
use phi_render::{MaterialState, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::MaterialFile;
use reload_project::{project, save, start, wait_for_colours, SIZE};
use serde_json::{json, Value};

const SHADER: &str = "assets/shaders/shared.wesl";
/// Each material shows its colour in one half of the frame.
const MATERIALS: [&str; 2] = ["assets/materials/left.mat", "assets/materials/right.mat"];
const HALVES: [u32; 2] = [SIZE / 4, SIZE * 3 / 4];
/// The second pass of the left mesh material draws a red outline here, next to its cube.
const OUTLINE: u32 = 2;
const OUTLINE_SHADER: &str = "assets/shaders/hull.wesl";
const HULL: &str = include_str!("../../phi_render_wgpu/tests/game_material_draw/hull.wesl");

const GREEN: &str = "vec3<f32>(0.0, 1.0, 0.0)";
const BLUE: &str = "vec3<f32>(0.0, 0.0, 1.0)";

fn is_red([r, g, b]: [u8; 3]) -> bool {
    r > g.saturating_add(60) && r > b.saturating_add(60)
}

fn is_green([r, g, b]: [u8; 3]) -> bool {
    g > r.saturating_add(60) && g > b.saturating_add(60)
}

fn is_blue([r, g, b]: [u8; 3]) -> bool {
    b > r.saturating_add(60) && b > g.saturating_add(60)
}

/// Each half has `colour`, and the columns after the halves have the outline.
fn is_look(colours: &[[u8; 3]], colour: fn([u8; 3]) -> bool) -> bool {
    let (halves, outline) = colours.split_at(HALVES.len());
    halves.iter().copied().all(colour) && outline.iter().copied().all(is_red)
}

fn mesh_shader(colour: &str) -> String {
    format!(
        "import phi::material::hooks::{{Surface, SurfaceInput}};

struct Params {{ glow: f32 }}
@group(3) @binding(10) var<uniform> params: Params;

fn surface(input: SurfaceInput) -> Surface {{
    var surface = input.surface;
    surface.albedo = vec4<f32>(0.0, 0.0, 0.0, 1.0);
    surface.emissive = {colour} * params.glow;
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

fn error(renderer: &HeadlessRenderer, material: &str) -> Option<String> {
    match renderer
        .material_states()
        .get(&AssetPath::new(material).unwrap())?
    {
        MaterialState::Ready => None,
        MaterialState::Failed(error) => Some(error.to_string()),
        MaterialState::LoadFailed(error) => Some(error.to_string()),
    }
}

fn all_ready(renderer: &HeadlessRenderer) -> bool {
    let states = renderer.material_states();
    MATERIALS.iter().all(|material| {
        states.get(&AssetPath::new(material).unwrap()) == Some(&MaterialState::Ready)
    })
}

/// A running game with two materials that share a shader, and the pixel columns to look at.
struct Game<const N: usize> {
    project: tempfile::TempDir,
    app: App,
    renderer: HeadlessRenderer,
    columns: [u32; N],
}

impl<const N: usize> Game<N> {
    fn start(scene: &Value, materials: [&Value; 2], shader: &str, columns: [u32; N]) -> Self {
        let [left, right] = materials.map(|material| material.to_string());
        let project = project(
            scene,
            &[
                (MATERIALS[0], left.as_bytes()),
                (MATERIALS[1], right.as_bytes()),
                (SHADER, shader.as_bytes()),
                (OUTLINE_SHADER, HULL.as_bytes()),
            ],
        );
        let app = start(project.path());
        let renderer =
            HeadlessRenderer::new_with_level(SIZE, SIZE, Some(RenderLevel::Standard)).unwrap();
        let mut game = Self {
            project,
            app,
            renderer,
            columns,
        };
        game.wait_for_good(is_green);
        game
    }

    fn wait_for_good(&mut self, colour: fn([u8; 3]) -> bool) {
        wait_for_colours(
            &mut self.app,
            &mut self.renderer,
            self.columns,
            "the good files did not show",
            |colours, renderer| is_look(&colours, colour) && all_ready(renderer),
        );
    }

    fn save_good(&mut self, file: &str, text: &str, colour: fn([u8; 3]) -> bool) {
        save(&self.project.path().join(file), text.as_bytes());
        self.wait_for_good(colour);
    }

    /// Saves a broken file. Each frame keeps the look of `colour` until each material of `failed`
    /// has an error with `message`, and the log gives the error one time for each of them.
    fn save_broken(
        &mut self,
        (file, text): (&str, &str),
        colour: fn([u8; 3]) -> bool,
        failed: &[&str],
        message: &str,
    ) {
        let log = phi_test_log::log_text(|| {
            save(&self.project.path().join(file), text.as_bytes());
            wait_for_colours(
                &mut self.app,
                &mut self.renderer,
                self.columns,
                "the broken file did not fail",
                |colours, renderer| {
                    let errors: Vec<_> = failed
                        .iter()
                        .filter_map(|material| error(renderer, material))
                        .collect();
                    assert!(
                        is_look(&colours, colour),
                        "the last good look is gone: {colours:?} {errors:?}"
                    );
                    let expected =
                        |error: &&String| error.starts_with(file) && error.contains(message);
                    errors.iter().filter(expected).count() == failed.len()
                },
            );
        });
        let error = error(&self.renderer, failed[0]).unwrap();
        let line = error.lines().next().unwrap();
        assert_eq!(log.matches(line).count(), failed.len(), "{error}\n{log}");
    }

    fn check_shader_saves(&mut self, shader: fn(&str) -> String) {
        let syntax_error = shader(BLUE) + "fn broken( {\n";
        // WESL and Naga accept an override with no value. Only the pipeline of wgpu refuses it.
        let pipeline_error = shader("vec3<f32>(0.0, 0.0, level)") + "override level: f32;\n";
        self.save_broken((SHADER, &syntax_error), is_green, &MATERIALS, "expected");
        self.save_broken((SHADER, &pipeline_error), is_green, &MATERIALS, "level");
        self.save_good(SHADER, &shader(BLUE), is_blue);
    }

    /// `wrong` has an unknown param `typo` and other values that must not show.
    fn check_left_material_saves(
        &mut self,
        wrong: &Value,
        good: &Value,
        colour: fn([u8; 3]) -> bool,
    ) {
        let left = MATERIALS[0];
        self.save_broken((left, "{"), colour, &[left], "EOF");
        self.save_broken((left, &wrong.to_string()), colour, &[left], "typo");
        self.save_good(left, &good.to_string(), colour);
    }
}

fn mesh_scene() -> Value {
    let cube = |x: f32, file: &str| {
        let mut material = json!(MaterialFile::default());
        material["file"] = json!(file);
        material["albedo"] = json!({ "r": 0, "g": 0, "b": 0, "a": 1 });
        json!({
            "name": file,
            "transform3d": { "position": [x, 0, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1] },
            "mesh3d": { "shape": "cube", "material": material, "visible": true }
        })
    };
    json!({
        "version": 24,
        "camera3d": {
            "position": [0, 0, 4], "target": [0, 0, 0], "up": [0, 1, 0],
            "fov_y_degrees": 60, "near": 0.1, "far": 100
        },
        "entities": [cube(-1.1, MATERIALS[0]), cube(1.1, MATERIALS[1])]
    })
}

fn mesh_material() -> Value {
    json!({ "kind": "mesh", "shader": SHADER, "params": { "glow": 1 } })
}

#[test]
fn a_saved_mesh_shader_changes_each_material_and_a_broken_save_keeps_the_last_good_look() {
    let material = mesh_material();
    let materials = [&material, &material];
    let mut game = Game::start(&mesh_scene(), materials, &mesh_shader(GREEN), HALVES);

    game.check_shader_saves(mesh_shader);
}

#[test]
fn a_broken_mesh_material_file_keeps_the_last_good_params_and_passes() {
    let right = mesh_material();
    let mut left = right.clone();
    left["passes"] = json!([{
        "shader": OUTLINE_SHADER, "cull": "front", "params": { "tint": [1, 0, 0, 1], "width": 3 }
    }]);
    // The new params would make the cube black, and the new passes would remove the outline.
    let mut wrong = right.clone();
    wrong["params"] = json!({ "glow": 0, "typo": 1 });
    let [left_half, right_half] = HALVES;
    let columns = [left_half, right_half, OUTLINE];
    let shader = mesh_shader(GREEN);
    let mut game = Game::start(&mesh_scene(), [&left, &right], &shader, columns);

    game.check_left_material_saves(&wrong, &left, is_green);
}

#[test]
fn a_saved_screen_shader_changes_each_effect_and_a_broken_save_keeps_the_last_good_look() {
    let scene = json!({
        "version": 24,
        "environment": { "screen_effects": MATERIALS },
        "entities": []
    });
    let effect = |stage: &str, start: f32| {
        json!({
            "kind": "screen", "stage": stage, "shader": SHADER, "params": { "start": start }
        })
    };
    let left = effect("before-tonemap", 0.0);
    let right = effect("after-tonemap", 0.5);
    // The new start would move the colour out of the frame.
    let mut wrong = effect("before-tonemap", 1.0);
    wrong["params"]["typo"] = json!(1);
    let mut game = Game::start(&scene, [&left, &right], &screen_shader(GREEN), HALVES);

    game.check_shader_saves(screen_shader);
    game.check_left_material_saves(&wrong, &left, is_blue);
}
