#![cfg(not(target_arch = "wasm32"))]

#[path = "../../phi_scene/tests/gltf_fixture/glb.rs"]
mod glb;
#[path = "../../phi_scene/tests/gltf_fixture/material_maps.rs"]
mod material_maps;

use phi_asset::{AssetServer, LoadState, MemoryReader};
use phi_core::{Color, Vec3, World};
use phi_render::{FrameDesc, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::{
    spawn_model, Camera3D, DirectionalLight, Environment, GltfLoader, Model, ModelInstanceNode,
    PostProcessSettings,
};
use serde_json::json;

const FILE: &str = "assets/models/maps.glb";
const WIDTH: u32 = 320;
const HEIGHT: u32 = 180;

#[derive(Clone, Copy)]
enum Map {
    Base,
    Emissive,
}

fn world(map: Map) -> World {
    let (mut root, bin) = material_maps::textured_quad();
    match map {
        Map::Base => root["materials"][0]["emissiveFactor"] = json!([0, 0, 0]),
        Map::Emissive => {
            root["materials"][0]["pbrMetallicRoughness"]["baseColorFactor"] = json!([0, 0, 0, 1]);
        }
    }
    let reader = MemoryReader::default();
    reader.insert(FILE, glb::glb(root, bin)).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    let handle = server.load::<Model>(FILE).unwrap();
    server.poll();
    assert_eq!(server.handle_state(handle), Some(LoadState::Ready));
    let mut world = World::new();
    world.insert_resource(server);
    world.insert_resource(Camera3D {
        position: Vec3::new(0.0, 0.0, 4.0),
        target: Vec3::ZERO,
        ..Default::default()
    });
    world.insert_resource(DirectionalLight {
        direction: Vec3::NEG_Z,
        color: Color::WHITE,
        intensity: 2.0,
        ..Default::default()
    });
    world.insert_resource(Environment {
        sky_zenith: Color::BLACK,
        sky_horizon: Color::BLACK,
        sky_horizon_glow: Color::BLACK,
        sky_ambient: Color::WHITE,
        ground_ambient: Color::WHITE,
        ..Default::default()
    });
    world.insert_resource(PostProcessSettings {
        bloom_enabled: false,
        ..Default::default()
    });
    let node: ModelInstanceNode = serde_json::from_value(json!({ "model": FILE })).unwrap();
    spawn_model(&mut world, &node, None).unwrap();
    world
}

fn sample(pixels: &[u8], x: u32) -> [u8; 3] {
    let start = ((HEIGHT / 2 * WIDTH + x) * 4) as usize;
    pixels[start..start + 3].try_into().unwrap()
}

fn check(level: RenderLevel, map: Map) {
    let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
    assert_eq!(renderer.caps().level, level);
    let frame = FrameDesc::extract(&world(map));
    let pixels = renderer.render_to_rgba8(&frame, None).unwrap();
    let left = sample(&pixels, WIDTH / 2 - 30);
    let right = sample(&pixels, WIDTH / 2 + 30);
    match map {
        Map::Base => {
            assert!(
                left[0].saturating_sub(left[1]) > 40 && left[0].saturating_sub(left[2]) > 40,
                "left: {left:?}"
            );
            assert!(
                right[1].saturating_sub(right[0]) > 40 && right[1].saturating_sub(right[2]) > 40,
                "right: {right:?}"
            );
        }
        Map::Emissive => {
            assert!(
                left[2].saturating_sub(left[0]) > 40 && left[2].saturating_sub(left[1]) > 40,
                "left: {left:?}"
            );
            assert!(
                right[0].saturating_sub(right[2]) > 40 && right[1].saturating_sub(right[2]) > 40,
                "right: {right:?}"
            );
        }
    }
}

#[test]
fn full_draws_the_base_colour_map() {
    check(RenderLevel::Full, Map::Base);
}

#[test]
fn standard_draws_the_base_colour_map() {
    check(RenderLevel::Standard, Map::Base);
}

#[test]
fn full_draws_the_emissive_map() {
    check(RenderLevel::Full, Map::Emissive);
}

#[test]
fn standard_draws_the_emissive_map() {
    check(RenderLevel::Standard, Map::Emissive);
}
