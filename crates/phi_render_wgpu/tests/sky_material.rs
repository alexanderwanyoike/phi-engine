//! Tests that a game sky shader draws the sky of the main 3D view.
#![cfg(all(not(target_arch = "wasm32"), feature = "shader-composer"))]

use std::{
    num::NonZeroUsize,
    sync::{Arc, Mutex},
    time::Duration,
};

use phi_asset::{AssetPath, AssetServer, MemoryReader};
use phi_core::{Color, Transform3D, Vec3, World};
use phi_render::{FrameDesc, MaterialState, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::{
    apply_scene_command, Camera3D, GameMaterialLoader, Material3D, Mesh3D, MeshShape3D,
    PostProcessSettings, RenderTextureSize, RenderTextures, SceneCommand, Sky,
};
use serde_json::{json, Value};

const MATERIAL: &str = "assets/materials/test-sky.mat";
const SHADER: &str = "assets/shaders/test-sky.wesl";
const RAY_SKY: &str = include_str!("fixtures/skies/ray.wesl");
const TINT_SKY: &str = include_str!("fixtures/skies/tint.wesl");
const RED_SKY: &str = include_str!("fixtures/skies/red.wesl");
const IMAGE_SKY: &str = include_str!("fixtures/skies/image.wesl");
const TYPE_ERROR_SKY: &str = include_str!("fixtures/skies/type-error.wesl");
const WIDTH: u32 = 64;
const HEIGHT: u32 = 48;
const LEVELS: [RenderLevel; 2] = [RenderLevel::Full, RenderLevel::Standard];

/// A world with the sky material of `shader` and `file_params`, with `params` in the scene, and a
/// cube far below the views, so the 3D pass draws and only the sky shows.
fn world(shader: &str, file_params: Value, params: Value) -> World {
    world_from(MemoryReader::default(), shader, file_params, params)
}

fn world_from(reader: MemoryReader, shader: &str, file_params: Value, params: Value) -> World {
    reader
        .insert(
            MATERIAL,
            json!({ "kind": "sky", "shader": SHADER, "params": file_params })
                .to_string()
                .into_bytes(),
        )
        .unwrap();
    reader.insert(SHADER, shader.as_bytes().to_vec()).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GameMaterialLoader);
    server.load::<phi_scene::GameMaterial>(MATERIAL).unwrap();
    server
        .wait_ready(&[AssetPath::new(MATERIAL).unwrap()], Duration::from_secs(2))
        .unwrap();
    let mut world = World::new();
    world.insert_resource(server);
    world.insert_resource(PostProcessSettings {
        bloom_enabled: false,
        ..Default::default()
    });
    let patch =
        serde_json::from_value(json!({ "sky": { "material": MATERIAL, "params": params } }))
            .unwrap();
    apply_scene_command(&mut world, SceneCommand::SetEnvironment(patch)).unwrap();
    let cube = world.spawn();
    world.insert_component(cube, Transform3D::from_xyz(0.0, -500.0, 0.0));
    world.insert_component(
        cube,
        Mesh3D::new(MeshShape3D::Cube, Material3D::pbr(Color::BLACK, 0.0, 1.0)),
    );
    world
}

fn look(world: &mut World, position: Vec3, direction: Vec3) {
    world.insert_resource(Camera3D {
        position,
        target: position + direction,
        ..Default::default()
    });
}

fn render(renderer: &mut HeadlessRenderer, world: &World) -> Vec<u8> {
    renderer
        .render_to_rgba8(&FrameDesc::extract(world), None)
        .unwrap()
}

#[test]
fn a_game_sky_turns_with_the_camera_and_does_not_move_with_it() {
    let mut world = world(RAY_SKY, json!({}), json!({}));
    let eye = Vec3::new(10.0, 0.0, 10.0);
    for level in LEVELS {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let mut draw = |position, direction| {
            look(&mut world, position, direction);
            render(&mut renderer, &world)
        };

        let ahead = draw(eye, Vec3::Z);
        let turned = draw(eye, Vec3::X);
        let moved = draw(eye * 2.0, Vec3::Z);

        assert!(ahead != turned, "{level:?}: the sky did not turn");
        assert!(ahead == moved, "{level:?}: the sky moved with the camera");
    }
}

fn centre(pixels: &[u8]) -> [u8; 3] {
    let offset = ((HEIGHT / 2 * WIDTH + WIDTH / 2) * 4) as usize;
    pixels[offset..offset + 3].try_into().unwrap()
}

#[test]
fn scene_params_change_the_colour_of_the_sky() {
    let red = json!({ "tint": [1.0, 0.0, 0.0, 1.0] });
    let blue = json!({ "tint": [0.0, 0.0, 1.0, 1.0] });
    for level in LEVELS {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let mut draw = |params: &Value| {
            let mut world = world(TINT_SKY, red.clone(), params.clone());
            look(&mut world, Vec3::ZERO, Vec3::Z);
            centre(&render(&mut renderer, &world))
        };

        let [r, _, b] = draw(&json!({}));
        assert!(
            r > b.saturating_add(100),
            "{level:?}: file params gave {r}, {b}"
        );
        let [r, _, b] = draw(&blue);
        assert!(
            b > r.saturating_add(100),
            "{level:?}: scene params gave {r}, {b}"
        );
    }
}

#[test]
fn a_bad_sky_shader_draws_the_gradient_and_gives_its_file_and_line() {
    let mut world = world(TYPE_ERROR_SKY, json!({}), json!({}));
    look(&mut world, Vec3::ZERO, Vec3::Z);
    let sky = world.get_resource::<Sky>().unwrap().clone();
    for level in LEVELS {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();

        let pixels = render(&mut renderer, &world);

        let state = renderer
            .material_states()
            .get(&AssetPath::new(MATERIAL).unwrap())
            .cloned();
        assert!(
            matches!(&state, Some(MaterialState::Failed(error))
                if error.file.to_string() == SHADER && error.line == NonZeroUsize::new(4)),
            "{level:?}: {state:?}"
        );
        world.insert_resource(Sky::default());
        let gradient = render(&mut renderer, &world);
        world.insert_resource(sky.clone());
        assert!(
            pixels == gradient,
            "{level:?}: a bad sky did not draw the gradient"
        );
    }
}

#[test]
fn a_save_that_fixes_the_sky_shader_shows_the_game_sky_again() {
    let reader = MemoryReader::default();
    let mut world = world_from(reader.clone(), TYPE_ERROR_SKY, json!({}), json!({}));
    look(&mut world, Vec3::ZERO, Vec3::Z);
    let material = AssetPath::new(MATERIAL).unwrap();
    let shader = AssetPath::new(SHADER).unwrap();
    for level in LEVELS {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        reader
            .insert(SHADER, TYPE_ERROR_SKY.as_bytes().to_vec())
            .unwrap();
        let server = world.get_resource_mut::<AssetServer>().unwrap();
        server.reload_changed([shader.file()]);
        server
            .wait_ready(std::slice::from_ref(&material), Duration::from_secs(2))
            .unwrap();
        let gradient = render(&mut renderer, &world);
        assert!(
            matches!(
                renderer.material_states().get(&material),
                Some(MaterialState::Failed(_))
            ),
            "{level:?}"
        );

        reader.insert(SHADER, RED_SKY.as_bytes().to_vec()).unwrap();
        let server = world.get_resource_mut::<AssetServer>().unwrap();
        server.reload_changed([shader.file()]);
        server
            .wait_ready(std::slice::from_ref(&material), Duration::from_secs(2))
            .unwrap();
        let fixed = render(&mut renderer, &world);

        assert_eq!(
            renderer.material_states().get(&material),
            Some(&MaterialState::Ready),
            "{level:?}"
        );
        let [r, _, b] = centre(&fixed);
        assert!(
            fixed != gradient && r > b.saturating_add(100),
            "{level:?}: {r}, {b}"
        );
    }
}

#[test]
fn a_wrong_sky_param_name_gives_the_material_file_and_the_known_names() {
    let file = json!({ "tnt": [1.0, 0.0, 0.0, 1.0] });
    let scene = json!({ "tnt": [1.0, 0.0, 0.0, 1.0] });
    for (file_params, params) in [(file, json!({})), (json!({}), scene)] {
        let mut world = world(TINT_SKY, file_params, params);
        look(&mut world, Vec3::ZERO, Vec3::Z);
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, None).unwrap();

        render(&mut renderer, &world);

        let state = renderer
            .material_states()
            .get(&AssetPath::new(MATERIAL).unwrap())
            .cloned();
        let Some(MaterialState::Failed(error)) = state else {
            panic!("the wrong name did not fail: {state:?}");
        };
        assert_eq!(
            error.to_string(),
            format!(
                "{MATERIAL}: no shader of this material has a parameter \"tnt\". \
                 Its parameters are tint"
            )
        );
    }
}

struct Log(Arc<Mutex<Vec<u8>>>);

impl std::io::Write for Log {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().write(bytes)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// The lines that `draw` logs.
fn log_lines(draw: impl FnOnce()) -> Vec<String> {
    let log = Arc::new(Mutex::new(Vec::new()));
    let output = log.clone();
    let subscriber = tracing_subscriber::fmt()
        .without_time()
        .with_ansi(false)
        .with_writer(move || Log(output.clone()))
        .finish();
    tracing::subscriber::with_default(subscriber, draw);
    let output = String::from_utf8(log.lock().unwrap().clone()).unwrap();
    output.lines().map(str::to_owned).collect()
}

#[test]
fn a_failed_sky_logs_its_error_once_with_the_file() {
    let bad_shader = world(TYPE_ERROR_SKY, json!({}), json!({}));
    let bad_param = world(TINT_SKY, json!({}), json!({ "tnt": [1.0, 0.0, 0.0, 1.0] }));
    for (world, file) in [
        (bad_shader, format!("{SHADER}: in fn sky (line 4)")),
        (bad_param, format!("{MATERIAL}:")),
    ] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, None).unwrap();

        let lines = log_lines(|| {
            for _ in 0..3 {
                render(&mut renderer, &world);
            }
        });

        let failures: Vec<_> = lines
            .iter()
            .filter(|line| line.contains("Draw the gradient sky"))
            .collect();
        assert_eq!(failures.len(), 1, "{lines:#?}");
        assert!(failures[0].contains(&file), "{failures:?}");
        assert!(
            failures[0].contains(&format!("material={MATERIAL} ")),
            "{failures:?}"
        );
    }
}

#[test]
fn a_sky_param_texture_that_the_renderer_cannot_bind_fails_the_sky_and_not_the_frame() {
    let mut world = world(IMAGE_SKY, json!({}), json!({}));
    world.insert_resource(
        RenderTextures::new([("map".to_owned(), RenderTextureSize::Pixels(4, 4))].into()).unwrap(),
    );
    let patch = serde_json::from_value(json!({ "sky": {
        "material": MATERIAL, "params": { "skyMap": { "render_texture": "map" } }
    } }))
    .unwrap();
    apply_scene_command(&mut world, SceneCommand::SetEnvironment(patch)).unwrap();
    look(&mut world, Vec3::ZERO, Vec3::Z);
    // The scene links a render texture that the frame no longer has.
    let mut frame = FrameDesc::extract(&world);
    frame.render_textures.clear();
    let mut gradient = frame.clone();
    gradient.sky = Sky::default();
    for level in LEVELS {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();

        let pixels = renderer.render_to_rgba8(&frame, None);

        let state = renderer
            .material_states()
            .get(&AssetPath::new(MATERIAL).unwrap())
            .cloned();
        assert!(
            matches!(&state, Some(MaterialState::Failed(error)) if error.file.to_string() == MATERIAL),
            "{level:?}: {state:?}"
        );
        assert_eq!(
            pixels.unwrap(),
            renderer.render_to_rgba8(&gradient, None).unwrap(),
            "{level:?}: the sky did not draw the gradient"
        );
    }
}
