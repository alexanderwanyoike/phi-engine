use phi_asset::{AssetServer, LoadState, MemoryReader};
use phi_core::{Color, Quat, Transform3D, Vec3, World};
use phi_render::{AmbientOcclusion, FrameDesc, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::{
    load_scene_into_world, DirectionalLight, Environment, Image, ImageLoader, MaterialFile,
    SceneDocument,
};
use serde_json::{json, Value};

use super::{configure_view, material_maps, sample, HEIGHT, WIDTH};

const LEVELS: [RenderLevel; 2] = [RenderLevel::Full, RenderLevel::Standard];
const METAL_ROUGH: &str = "assets/metal-rough.png";

/// A plane that faces the camera, with a material of these values and the given image files.
fn plane_world(images: &[(&str, [u8; 8])], material: Value) -> World {
    let reader = MemoryReader::default();
    for (path, pixels) in images {
        reader.insert(path, material_maps::png(*pixels)).unwrap();
    }
    let mut server = AssetServer::new(reader);
    server.add_loader(ImageLoader);
    let handles: Vec<_> = images
        .iter()
        .map(|(path, _)| server.load::<Image>(path).unwrap())
        .collect();
    server.poll();
    for handle in handles {
        assert_eq!(server.handle_state(handle), Some(LoadState::Ready));
    }
    let mut world = World::new();
    world.insert_resource(server);
    let plane = json!({
        "transform3d": Transform3D {
            position: Vec3::ZERO,
            rotation: Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
            scale: Vec3::splat(2.0),
        },
        "mesh3d": {"shape": "plane", "material": material, "visible": true}
    });
    let scene = serde_json::from_value::<SceneDocument>(json!({
        "version": 22,
        "entities": [plane]
    }));
    assert!(
        scene.is_ok(),
        "the scene does not load: {:?}",
        scene.as_ref().err().map(ToString::to_string)
    );
    load_scene_into_world(&mut world, &scene.unwrap()).unwrap();
    configure_view(&mut world);
    // Dim light keeps the specular peak of the centre below white.
    world.insert_resource(DirectionalLight {
        direction: Vec3::NEG_Z,
        intensity: 0.5,
        ..Default::default()
    });
    world.insert_resource(Environment {
        sky_zenith: Color::BLACK,
        sky_horizon: Color::BLACK,
        sky_horizon_glow: Color::BLACK,
        sky_ambient: Color::rgb(0.3, 0.3, 0.3),
        ground_ambient: Color::rgb(0.3, 0.3, 0.3),
        ..Default::default()
    });
    world
}

/// A dull red material with these factors and the extra map fields.
fn material(metallic: f32, roughness: f32, maps: Value) -> Value {
    let mut value = serde_json::to_value(MaterialFile {
        albedo: Color::rgb(0.8, 0.3, 0.2),
        metallic,
        roughness,
        ..MaterialFile::default()
    })
    .unwrap();
    value
        .as_object_mut()
        .unwrap()
        .extend(maps.as_object().unwrap().clone());
    value
}

fn centre(renderer: &mut HeadlessRenderer, world: &World) -> [u8; 3] {
    let pixels = renderer
        .render_to_rgba8(&FrameDesc::extract(world), None)
        .unwrap();
    sample(&pixels, WIDTH / 2)
}

fn close(actual: [u8; 3], expected: [u8; 3]) -> bool {
    actual.iter().zip(expected).all(|(a, e)| a.abs_diff(e) <= 1)
}

fn distance(a: [u8; 3], b: [u8; 3]) -> u32 {
    a.iter().zip(b).map(|(a, b)| u32::from(a.abs_diff(b))).sum()
}

#[test]
fn a_metal_and_rough_map_scales_the_factors_on_full_and_standard() {
    // Blue holds the metal and green holds the roughness, as glTF says. The map is linear data,
    // so 128 and 204 give 128/255 and 204/255.
    let map = [0, 128, 204, 255, 0, 128, 204, 255];
    let mapped = plane_world(
        &[(METAL_ROUGH, map)],
        material(0.5, 0.9, json!({"metallic_roughness_texture": METAL_ROUGH})),
    );
    let factors = plane_world(
        &[],
        material(0.5 * 204.0 / 255.0, 0.9 * 128.0 / 255.0, json!({})),
    );
    let unmapped = plane_world(&[], material(0.5, 0.9, json!({})));
    for level in LEVELS {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        assert_eq!(renderer.caps().level, level);
        let actual = centre(&mut renderer, &mapped);
        let expected = centre(&mut renderer, &factors);
        let plain = centre(&mut renderer, &unmapped);
        assert!(
            distance(plain, expected) > 12,
            "{level:?}: the map values do not change the picture: {plain:?} and {expected:?}"
        );
        assert!(
            close(actual, expected),
            "{level:?}: the mapped plane shows {actual:?}, the factors give {expected:?}"
        );
    }
}

const OCCLUSION: &str = "assets/occlusion.png";

/// Sets a sun of this intensity and grey ambient light of this level. The sky stays black, so
/// it gives no sky light.
fn light(world: &mut World, sun: f32, ambient: f32) {
    world.insert_resource(DirectionalLight {
        direction: Vec3::NEG_Z,
        intensity: sun,
        ..Default::default()
    });
    world.insert_resource(Environment {
        sky_zenith: Color::BLACK,
        sky_horizon: Color::BLACK,
        sky_horizon_glow: Color::BLACK,
        sky_ambient: Color::rgb(ambient, ambient, ambient),
        ground_ambient: Color::rgb(ambient, ambient, ambient),
        ..Default::default()
    });
}

fn centre_without_ao(renderer: &mut HeadlessRenderer, world: &World) -> [u8; 3] {
    let mut frame = FrameDesc::extract(world);
    frame.graphics.ambient_occlusion = AmbientOcclusion::Off;
    sample(&renderer.render_to_rgba8(&frame, None).unwrap(), WIDTH / 2)
}

#[test]
fn an_occlusion_map_darkens_only_indirect_light_on_full_and_standard() {
    // Red 128 with a strength of 0.5 gives 1 + 0.5 * (128/255 - 1).
    let occlusion = 1.0 + 0.5 * (128.0 / 255.0 - 1.0);
    let map = [128, 0, 0, 255, 128, 0, 0, 255];
    let mapped = |sun: f32, ambient: f32| {
        let mut world = plane_world(
            &[(OCCLUSION, map)],
            material(
                0.2,
                0.5,
                json!({"occlusion_texture": OCCLUSION, "occlusion_strength": 0.5}),
            ),
        );
        light(&mut world, sun, ambient);
        world
    };
    let unmapped = |sun: f32, ambient: f32| {
        let mut world = plane_world(&[], material(0.2, 0.5, json!({})));
        light(&mut world, sun, ambient);
        world
    };
    for level in LEVELS {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        assert_eq!(renderer.caps().level, level);

        let indirect = centre_without_ao(&mut renderer, &mapped(0.0, 0.6));
        let darker = centre_without_ao(&mut renderer, &unmapped(0.0, 0.6 * occlusion));
        let plain = centre_without_ao(&mut renderer, &unmapped(0.0, 0.6));
        assert!(
            distance(plain, darker) > 12,
            "{level:?}: the occlusion does not change the picture: {plain:?} and {darker:?}"
        );
        assert!(
            close(indirect, darker),
            "{level:?}: the occluded ambient light gives {indirect:?}, expected {darker:?}"
        );

        let direct = centre_without_ao(&mut renderer, &mapped(0.5, 0.0));
        let open = centre_without_ao(&mut renderer, &unmapped(0.5, 0.0));
        assert!(
            close(direct, open),
            "{level:?}: the occlusion map darkens the sun: {direct:?}, expected {open:?}"
        );
    }
}
