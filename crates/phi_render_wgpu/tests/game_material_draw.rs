#![cfg(all(not(target_arch = "wasm32"), feature = "shader-composer"))]

#[path = "game_material_draw/lights.rs"]
mod lights;
#[path = "game_material_draw/passes.rs"]
mod passes;
#[path = "game_material_draw/variants.rs"]
mod variants;
#[path = "game_material_draw/vertices.rs"]
mod vertices;

use std::time::Duration;

use phi_asset::{AssetError, AssetPath, AssetServer, LoadState, MemoryReader};
use phi_core::{Color, Transform3D, Vec3, World};
use phi_render::{FrameDesc, MaterialState, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::{
    Camera3D, DirectionalLight, Environment, GameMaterial, GameMaterialLoader, Material3D, Mesh3D,
    MeshShape3D, PostProcessSettings,
};
use serde_json::{json, Value};

const MATERIAL: &str = "assets/materials/green.mat";
const SECOND_MATERIAL: &str = "assets/materials/another.mat";
const SHADER: &str = "assets/shaders/green.wesl";
const GREEN: &str = r#"
import phi::material::hooks::{Surface, SurfaceInput};

fn surface(input: SurfaceInput) -> Surface {
    var s = input.surface;
    s.albedo = vec4<f32>(0.0, 0.0, 0.0, 1.0);
    s.emissive = vec3<f32>(0.0, 1.5, 0.0);
    return s;
}
"#;
const WIDTH: u32 = 320;
const HEIGHT: u32 = 180;

fn world(source: &str) -> World {
    world_with_params(source, json!({}))
}

fn world_with_params(source: &str, params: Value) -> World {
    let reader = MemoryReader::default();
    for path in [MATERIAL, SECOND_MATERIAL] {
        reader
            .insert(
                path,
                json!({"kind":"mesh","shader":SHADER,"params":params})
                    .to_string()
                    .into_bytes(),
            )
            .unwrap();
    }
    reader.insert(SHADER, source.as_bytes().to_vec()).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GameMaterialLoader);
    let file = server.load::<GameMaterial>(MATERIAL).unwrap();
    server
        .wait_ready(&[AssetPath::new(MATERIAL).unwrap()], Duration::from_secs(2))
        .unwrap();
    let mut world = World::new();
    world.insert_resource(server);
    world.insert_resource(Camera3D {
        position: Vec3::new(0.0, 0.0, 4.0),
        target: Vec3::ZERO,
        ..Default::default()
    });
    world.insert_resource(DirectionalLight {
        intensity: 0.0,
        ..Default::default()
    });
    world.insert_resource(Environment {
        sky_zenith: Color::BLACK,
        sky_horizon: Color::BLACK,
        sky_horizon_glow: Color::BLACK,
        sky_ambient: Color::BLACK,
        ground_ambient: Color::BLACK,
        sky_light_intensity: 0.0,
        fog_density: 0.0,
        ..Default::default()
    });
    world.insert_resource(PostProcessSettings {
        bloom_enabled: false,
        ..Default::default()
    });
    let material = Material3D::emissive(Color::rgb(1.0, 0.0, 0.0), 1.5);
    for (x, material_file) in [(-0.85, Some(file)), (0.85, None)] {
        let entity = world.spawn();
        world.insert_component(entity, Transform3D::from_xyz(x, 0.0, 0.0));
        world.insert_component(
            entity,
            Mesh3D::new(MeshShape3D::Cube, material.with_file(material_file)),
        );
    }
    world
}

fn sample(pixels: &[u8], x: u32) -> [u8; 3] {
    let offset = ((HEIGHT / 2 * WIDTH + x) * 4) as usize;
    pixels[offset..offset + 3].try_into().unwrap()
}

#[test]
fn a_game_surface_shader_draws_next_to_the_builtin_material_on_both_levels() {
    let frame = FrameDesc::extract(&world(GREEN));
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        assert_eq!(renderer.caps().level, level);
        let pixels = renderer.render_to_rgba8(&frame, None).unwrap();
        let left = sample(&pixels, WIDTH / 2 - 32);
        let right = sample(&pixels, WIDTH / 2 + 32);
        assert!(
            left[1] > left[0].saturating_add(60),
            "{level:?} custom cube: {left:?}"
        );
        assert!(
            right[0] > right[1].saturating_add(60),
            "{level:?} built-in cube: {right:?}"
        );
    }
}

#[test]
fn game_material_pipelines_are_ready_before_a_mesh_uses_them() {
    let frame = FrameDesc::extract(&world(GREEN));
    let mut empty = frame.clone();
    empty.meshes.clear();
    let mut renderer =
        HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(RenderLevel::Full)).unwrap();
    renderer.render_to_rgba8(&empty, None).unwrap();
    let path = AssetPath::new(MATERIAL).unwrap();
    assert_eq!(
        renderer.material_states().get(&path),
        Some(&MaterialState::Ready)
    );
    let created = renderer.frame_stats().pipelines_made_during_play;
    renderer.render_to_rgba8(&frame, None).unwrap();
    assert_eq!(renderer.frame_stats().pipelines_made_during_play, created);
}

#[test]
fn invalid_game_shader_draws_the_builtin_material_and_records_the_error() {
    let frame = FrameDesc::extract(&world(
        "// invalid shader
fn surface( {",
    ));
    let mut builtin = frame.clone();
    for mesh in &mut builtin.meshes {
        mesh.material.file = None;
    }
    let path = AssetPath::new(MATERIAL).unwrap();
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let actual = renderer.render_to_rgba8(&frame, None).unwrap();
        let expected = renderer.render_to_rgba8(&builtin, None).unwrap();
        assert_eq!(
            actual, expected,
            "{level:?} fallback differs from the built-in material"
        );
        let states = renderer.material_states();
        let Some(MaterialState::Failed(error)) = states.get(&path) else {
            panic!("expected a material error: {states:?}");
        };
        assert_eq!(error.file.to_string(), SHADER);
        assert_eq!(error.line.map(|line| line.get()), Some(2));
    }
}

#[test]
fn asset_load_errors_remain_visible_in_the_game_material_states() {
    let path = AssetPath::new(MATERIAL).unwrap();
    let link = format!(r#"{{"kind":"mesh","shader":"{SHADER}"}}"#);
    let mut renderer =
        HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(RenderLevel::Standard)).unwrap();
    for (material, shader, failed_file) in [
        (None, None, MATERIAL),
        (Some(b"{".as_slice()), None, MATERIAL),
        (Some(link.as_bytes()), None, SHADER),
        (Some(link.as_bytes()), Some(b"\xff".as_slice()), SHADER),
    ] {
        let reader = MemoryReader::default();
        if let Some(bytes) = material {
            reader.insert(MATERIAL, bytes.to_vec()).unwrap();
        }
        if let Some(bytes) = shader {
            reader.insert(SHADER, bytes.to_vec()).unwrap();
        }
        let mut server = AssetServer::new(reader);
        server.add_loader(GameMaterialLoader);
        server.hold([path.clone()]);
        server.complete_held().unwrap();
        let mut world = World::new();
        world.insert_resource(server);
        renderer
            .render_to_rgba8(&FrameDesc::extract(&world), None)
            .unwrap();
        let states = renderer.material_states();
        assert!(
            matches!(
                states.get(&path),
                Some(MaterialState::LoadFailed(AssetError::Missing { path }
                    | AssetError::Parse { path, .. })) if path == failed_file
            ),
            "{states:?}"
        );
    }
}

#[test]
fn a_material_load_error_stays_until_a_retry_succeeds() {
    let path = AssetPath::new(MATERIAL).unwrap();
    let changed_files = [path.file().clone()];
    let bytes = format!(r#"{{"kind":"mesh","shader":"{SHADER}"}}"#).into_bytes();
    let reader = MemoryReader::default();
    reader.insert(MATERIAL, bytes.clone()).unwrap();
    reader.insert(SHADER, GREEN.as_bytes().to_vec()).unwrap();
    let mut server = AssetServer::new(reader.clone());
    server.add_loader(GameMaterialLoader);
    server.hold([path.clone()]);
    server.complete_held().unwrap();
    let mut world = World::new();
    world.insert_resource(server);
    let mut renderer =
        HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(RenderLevel::Standard)).unwrap();
    renderer
        .render_to_rgba8(&FrameDesc::extract(&world), None)
        .unwrap();
    assert_eq!(
        renderer.material_states().get(&path),
        Some(&MaterialState::Ready)
    );

    reader.insert(MATERIAL, b"{".to_vec()).unwrap();
    let server = world.get_resource_mut::<AssetServer>().unwrap();
    server.reload_changed(&changed_files);
    assert!(server
        .wait_ready(std::slice::from_ref(&path), Duration::from_secs(2))
        .is_err());
    renderer
        .render_to_rgba8(&FrameDesc::extract(&world), None)
        .unwrap();
    let states = renderer.material_states();
    let failure = states.get(&path).unwrap();
    assert!(matches!(
        failure,
        MaterialState::LoadFailed(AssetError::Parse { .. })
    ));

    reader.insert(MATERIAL, bytes).unwrap();
    let server = world.get_resource_mut::<AssetServer>().unwrap();
    server.reload_changed(&changed_files);
    assert_eq!(server.state(&path), Some(&LoadState::Loading));
    renderer
        .render_to_rgba8(&FrameDesc::extract(&world), None)
        .unwrap();
    assert_eq!(renderer.material_states().get(&path), Some(failure));

    world
        .get_resource_mut::<AssetServer>()
        .unwrap()
        .wait_ready(std::slice::from_ref(&path), Duration::from_secs(2))
        .unwrap();
    renderer
        .render_to_rgba8(&FrameDesc::extract(&world), None)
        .unwrap();
    assert_eq!(
        renderer.material_states().get(&path),
        Some(&MaterialState::Ready)
    );
}

#[test]
fn basic_draws_the_builtin_values_and_reports_each_game_material_once() {
    use phi_render_cpu::CpuRenderer;
    use std::{
        io::{self, Write},
        sync::{Arc, Mutex},
    };

    struct Log(Arc<Mutex<Vec<u8>>>);

    impl Write for Log {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.0.lock().unwrap().write(bytes)
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    let frame = FrameDesc::extract(&world(GREEN));
    let mut builtin = frame.clone();
    for mesh in &mut builtin.meshes {
        mesh.material.file = None;
    }
    let log = Arc::new(Mutex::new(Vec::new()));
    let output = log.clone();
    let subscriber = tracing_subscriber::fmt()
        .without_time()
        .with_ansi(false)
        .with_writer(move || Log(output.clone()))
        .finish();
    let mut renderer = CpuRenderer::new(WIDTH, HEIGHT).unwrap();
    tracing::subscriber::with_default(subscriber, || {
        renderer.render(&frame, None).unwrap();
        let custom = renderer.rgba().to_vec();
        renderer.render(&frame, None).unwrap();
        renderer.render(&builtin, None).unwrap();
        assert_eq!(custom, renderer.rgba());
    });
    let log = String::from_utf8(log.lock().unwrap().clone()).unwrap();
    assert_eq!(
        log.matches(&format!("Basic draws {MATERIAL} with its built-in values"))
            .count(),
        1,
        "{log}"
    );
}
