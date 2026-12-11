#![cfg(all(not(target_arch = "wasm32"), feature = "shader-composer"))]

use std::time::Duration;

use phi_asset::{AssetPath, AssetServer, MemoryReader};
use phi_core::{Color, Transform3D, Vec3, World};
use phi_render::{FrameDesc, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::{
    Camera3D, DirectionalLight, Environment, GameMaterial, GameMaterialLoader, Material3D, Mesh3D,
    MeshShape3D, PostProcessSettings,
};

const MATERIAL: &str = "assets/materials/green.mat";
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
    let reader = MemoryReader::default();
    reader
        .insert(
            MATERIAL,
            format!(r#"{{"kind":"mesh","shader":"{SHADER}"}}"#).into_bytes(),
        )
        .unwrap();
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
