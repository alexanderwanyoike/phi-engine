#![cfg(not(target_arch = "wasm32"))]

#[path = "../../phi_scene/tests/gltf_fixture/glb.rs"]
mod glb;
#[path = "../../phi_scene/tests/gltf_fixture/material_maps.rs"]
mod material_maps;
#[path = "material_maps/normal_maps.rs"]
mod normal_maps;
#[path = "material_maps/pbr_maps.rs"]
mod pbr_maps;
#[path = "material_maps/skinned.rs"]
mod skinned;

use phi_asset::{AssetServer, LoadState, MemoryReader};
use phi_core::{Color, Quat, Transform3D, Vec3, World};
use phi_render::{FrameDesc, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::{
    load_scene_into_world, spawn_model, Camera3D, DirectionalLight, Environment, GltfLoader, Image,
    ImageLoader, MaterialFile, Model, ModelInstanceNode, PostProcessSettings, PrefabDocument,
    PrefabLibrary, SceneDocument, TexturePath,
};
use serde_json::json;

const FILE: &str = "assets/models/maps.glb";
const BASE: &str = "assets/base.png";
const EMISSIVE: &str = "assets/emissive.png";
const WIDTH: u32 = 320;
const HEIGHT: u32 = 180;

#[derive(Clone, Copy, Debug)]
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
    model_world(glb::glb(root, bin))
}

fn model_world(bytes: Vec<u8>) -> World {
    let reader = MemoryReader::default();
    reader.insert(FILE, bytes).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    let handle = server.load::<Model>(FILE).unwrap();
    server.poll();
    assert_eq!(server.handle_state(handle), Some(LoadState::Ready));
    let mut world = World::new();
    world.insert_resource(server);
    let node: ModelInstanceNode = serde_json::from_value(json!({ "model": FILE })).unwrap();
    spawn_model(&mut world, &node, None).unwrap();
    configure_view(&mut world);
    world
}

fn configure_view(world: &mut World) {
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
    let mut factor_only = frame.clone();
    let material = &mut factor_only.meshes[0].material;
    material.base_color_texture = None;
    material.emissive_texture = None;
    match map {
        Map::Base => material.albedo = Color::rgba(0.5, 0.0, 0.0, 1.0),
        Map::Emissive => material.emissive = Color::rgb(0.0, 0.0, 0.5),
    }
    let reference = renderer.render_to_rgba8(&factor_only, None).unwrap();
    assert_eq!(
        sample(&pixels, WIDTH / 2 - 30),
        sample(&reference, WIDTH / 2 - 30),
        "{level:?} {map:?} does not multiply the map by the factor"
    );
    if let Some(directory) = std::env::var_os("PHI_MATERIAL_CAPTURE_DIR") {
        let directory = std::path::PathBuf::from(directory);
        std::fs::create_dir_all(&directory).unwrap();
        image::RgbaImage::from_raw(WIDTH, HEIGHT, pixels.clone())
            .unwrap()
            .save(directory.join(format!("{level:?}-{map:?}.png")))
            .unwrap();
    }
    assert_map_pixels(&pixels, map);
}

fn assert_map_pixels(pixels: &[u8], map: Map) {
    let left = sample(pixels, WIDTH / 2 - 30);
    let right = sample(pixels, WIDTH / 2 + 30);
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

#[test]
fn basic_ignores_material_maps_and_draws_the_same_factors() {
    let mut frame = FrameDesc::extract(&world(Map::Base));
    let material = &mut frame.meshes[0].material;
    assert!(material.base_color_texture.is_some());
    assert!(material.emissive_texture.is_some());
    material.metallic_roughness_texture = material.base_color_texture;
    material.occlusion_texture = material.emissive_texture;
    material.occlusion_strength = 0.5;
    let mut no_maps = frame.clone();
    let material = &mut no_maps.meshes[0].material;
    material.base_color_texture = None;
    material.emissive_texture = None;
    material.metallic_roughness_texture = None;
    material.occlusion_texture = None;
    let mut renderer = phi_render_cpu::CpuRenderer::new(WIDTH, HEIGHT).unwrap();
    renderer.render(&frame, None).unwrap();
    let picture = renderer.rgba().to_vec();
    renderer.render(&no_maps, None).unwrap();
    assert_eq!(picture, renderer.rgba());
}

#[test]
fn opaque_instances_of_the_same_mesh_do_not_share_different_maps() {
    use phi_core::Mat4;
    let mut frame = FrameDesc::extract(&world(Map::Base));
    let first = &mut frame.meshes[0];
    first.transform = Mat4::from_translation(Vec3::new(-1.15, 0.0, 0.0));
    let mut second = *first;
    second.transform = Mat4::from_translation(Vec3::new(1.15, 0.0, 0.0));
    second.material.base_color_texture = first.material.emissive_texture;
    frame.meshes.push(second);
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let pixels = renderer.render_to_rgba8(&frame, None).unwrap();
        let left = sample(&pixels, WIDTH / 2 - 70);
        let right = sample(&pixels, WIDTH / 2 + 20);
        assert!(
            left[0].saturating_sub(left[1]) > 40,
            "{level:?} left: {left:?}"
        );
        assert!(
            right[2].saturating_sub(right[0]) > 40,
            "{level:?} right: {right:?}"
        );
    }
}

fn map_reader(base: [u8; 8], emissive: [u8; 8]) -> MemoryReader {
    let reader = MemoryReader::default();
    reader.insert(BASE, material_maps::png(base)).unwrap();
    reader
        .insert(EMISSIVE, material_maps::png(emissive))
        .unwrap();
    reader
}

fn world_from_file(reader: MemoryReader, map: Map, prefab: bool) -> World {
    const PREFAB: &str = "prefabs/mapped.pfb";
    let mut server = AssetServer::new(reader);
    server.add_loader(ImageLoader);
    let base = server.load::<Image>(BASE).unwrap();
    let emissive = server.load::<Image>(EMISSIVE).unwrap();
    server.poll();
    assert_eq!(server.handle_state(base), Some(LoadState::Ready));
    assert_eq!(server.handle_state(emissive), Some(LoadState::Ready));
    let mut world = World::new();
    world.insert_resource(server);
    let material = MaterialFile {
        albedo: match map {
            Map::Base => Color::rgb(0.5, 0.5, 0.5),
            Map::Emissive => Color::BLACK,
        },
        emissive: match map {
            Map::Base => Color::BLACK,
            Map::Emissive => Color::rgb(0.5, 0.5, 0.5),
        },
        emissive_strength: 1.0,
        metallic: 0.0,
        roughness: 1.0,
        base_color_texture: Some(TexturePath::new(BASE).unwrap().into()),
        emissive_texture: Some(TexturePath::new(EMISSIVE).unwrap().into()),
        ..MaterialFile::default()
    };
    let plane = json!({
        "transform3d": Transform3D {
            position: Vec3::ZERO,
            rotation: Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
            scale: Vec3::splat(2.0),
        },
        "mesh3d": {"shape": "plane", "material": material, "visible":true}
    });
    let entity = if prefab {
        let file: PrefabDocument =
            serde_json::from_value(json!({"version":18, "root":plane})).unwrap();
        let library =
            PrefabLibrary::new([(PREFAB.to_owned(), file)].into_iter().collect()).unwrap();
        world.insert_resource(library);
        json!({"prefab":PREFAB})
    } else {
        plane
    };
    let scene: SceneDocument =
        serde_json::from_value(json!({"version":18,"entities":[entity]})).unwrap();
    load_scene_into_world(&mut world, &scene).unwrap();
    configure_view(&mut world);
    world
}

#[test]
fn scene_and_prefab_image_files_draw_both_maps_on_each_gpu_level() {
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        assert_eq!(renderer.caps().level, level);
        for prefab in [false, true] {
            for map in [Map::Base, Map::Emissive] {
                let reader = map_reader(
                    [255, 0, 0, 255, 0, 255, 0, 255],
                    [0, 0, 255, 255, 255, 255, 0, 255],
                );
                let frame = FrameDesc::extract(&world_from_file(reader, map, prefab));
                assert_eq!(frame.meshes.len(), 1);
                assert!(frame.meshes[0].material.base_color_texture.is_some());
                assert!(frame.meshes[0].material.emissive_texture.is_some());
                let pixels = renderer.render_to_rgba8(&frame, None).unwrap();
                assert_map_pixels(&pixels, map);
            }
        }
    }
}

#[test]
fn mid_grey_maps_use_srgb_on_both_gpu_levels() {
    let grey = [188, 188, 188, 255, 188, 188, 188, 255];
    // The sRGB transfer function for a channel of 188/255 gives 0.5028865.
    let linear_grey = Color::rgb(0.5028865, 0.5028865, 0.5028865);
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        assert_eq!(renderer.caps().level, level);
        for map in [Map::Base, Map::Emissive] {
            let mut frame =
                FrameDesc::extract(&world_from_file(map_reader(grey, grey), map, false));
            let material = &mut frame.meshes[0].material;
            match map {
                Map::Base => material.albedo = Color::WHITE,
                Map::Emissive => material.emissive = Color::WHITE,
            }
            let mapped = renderer.render_to_rgba8(&frame, None).unwrap();
            let material = &mut frame.meshes[0].material;
            material.base_color_texture = None;
            material.emissive_texture = None;
            match map {
                Map::Base => material.albedo = linear_grey,
                Map::Emissive => material.emissive = linear_grey,
            }
            let factor_only = renderer.render_to_rgba8(&frame, None).unwrap();
            let actual = sample(&mapped, WIDTH / 2);
            let expected = sample(&factor_only, WIDTH / 2);
            assert!(
                actual
                    .iter()
                    .zip(expected)
                    .all(|(&a, b)| a.abs_diff(b) <= 1),
                "{level:?} {map:?} sRGB: {actual:?} != {expected:?}"
            );
        }
    }
}

#[test]
fn an_image_reload_replaces_the_cached_material_group_on_both_gpu_levels() {
    use phi_asset::AssetPath;
    use phi_scene::TextureLink;

    let red = [255, 0, 0, 255, 255, 0, 0, 255];
    let blue = [0, 0, 255, 255, 0, 0, 255, 255];
    let black = [0, 0, 0, 255, 0, 0, 0, 255];
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        for map in [Map::Base, Map::Emissive] {
            let (reader, file) = match map {
                Map::Base => (map_reader(red, black), BASE),
                Map::Emissive => (map_reader(black, red), EMISSIVE),
            };
            let link = |frame: &FrameDesc| match map {
                Map::Base => frame.meshes[0].material.base_color_texture,
                Map::Emissive => frame.meshes[0].material.emissive_texture,
            };
            let mut world = world_from_file(reader.clone(), map, false);
            let before = FrameDesc::extract(&world);
            let TextureLink::Image(handle) = link(&before).unwrap() else {
                panic!("expected an image link")
            };
            let version = before.assets.images.version(handle).unwrap();
            // The previous frame selects the per-frame asset check that must detect a reload.
            world.insert_resource(before.clone());
            let mut renderer =
                HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
            assert_eq!(renderer.caps().level, level);
            let original = renderer.render_to_rgba8(&before, None).unwrap();
            let original = sample(&original, WIDTH / 2);
            assert!(
                original[0].saturating_sub(original[2]) > 40,
                "{level:?} {map:?}: {original:?}"
            );

            reader.insert(file, material_maps::png(blue)).unwrap();
            let path = AssetPath::new(file).unwrap();
            let server = world.get_resource_mut::<AssetServer>().unwrap();
            server.reload(path.file());
            server.poll();
            assert_eq!(server.handle_state(handle), Some(LoadState::Ready));

            let after = FrameDesc::extract(&world);
            assert_eq!(link(&after), link(&before));
            assert!(after.assets.images.version(handle).unwrap() > version);
            let reloaded = renderer.render_to_rgba8(&after, None).unwrap();
            let reloaded = sample(&reloaded, WIDTH / 2);
            assert!(
                reloaded[2].saturating_sub(reloaded[0]) > 40,
                "{level:?} {map:?}: {reloaded:?}"
            );
        }
    }
}
