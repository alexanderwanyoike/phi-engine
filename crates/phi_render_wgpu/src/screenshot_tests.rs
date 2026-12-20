use std::path::{Path, PathBuf};

use image::RgbaImage;
use phi_core::{Color, Transform2D, Transform3D, Vec3, World};
use phi_render::{FrameDesc, Msaa, RenderLevel};
use phi_render_cpu::CpuRenderer;
use phi_scene::{
    Camera2D, Camera3D, CameraClear, DirectionalLight, Environment, Material3D, Mesh3D,
    MeshShape3D, PointLight, PostProcessSettings, SceneDocument, Shape2D, Sprite2D,
};

use super::HeadlessRenderer;
use crate::gpu::HeadlessGpu;
use phi_scene::Tonemap;

#[path = "../tests/support/tonemap_scene.rs"]
mod tonemap_scene;

#[path = "../tests/support/cascade_scene.rs"]
mod cascade_scene;
#[path = "../tests/support/marker_scene.rs"]
mod marker_scene;
#[path = "../tests/support/msaa_scene.rs"]
mod msaa_scene;
#[path = "../tests/support/point_shadow_scene.rs"]
mod point_shadow_scene;
#[path = "../tests/support/spot_scene.rs"]
mod spot_scene;
#[path = "../tests/support/spot_shadow_scene.rs"]
mod spot_shadow_scene;

#[path = "ao_screenshots.rs"]
mod ao_screenshots;
#[path = "particle_screenshots.rs"]
mod particle_screenshots;
#[path = "sky_screenshots.rs"]
mod sky_screenshots;

const WIDTH: u32 = 256;
const HEIGHT: u32 = 144;
const MEAN_RGB_LIMIT: f64 = 1.0;
const LARGE_CHANNEL_DELTA: u8 = 16;
const CHANGED_PIXEL_FRACTION_LIMIT: f64 = 0.01;

#[test]
fn basic_matches_reference_images() {
    let mut renderer = CpuRenderer::new(WIDTH, HEIGHT).expect("Basic renderer");
    let mut failures = Vec::new();
    for (scene, frame) in scenes() {
        renderer.render(&frame, None).expect("draw Basic");
        compare("basic", scene, renderer.rgba().to_vec(), &mut failures);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn full_and_standard_match_reference_images() {
    let Some(gpu) = screenshot_gpu() else {
        return;
    };
    let mut failures = Vec::new();
    for (name, level) in [
        ("full", RenderLevel::Full),
        ("standard", RenderLevel::Standard),
    ] {
        let mut renderer = HeadlessRenderer::new_with_adapter(WIDTH, HEIGHT, Some(level), &gpu)
            .expect("headless GPU renderer");
        assert_eq!(renderer.caps().level, level);
        for (scene, mut frame) in scenes() {
            let supported = renderer.caps().msaa4_available;
            let fallback_name = match scene {
                "msaa-1" | "msaa-4" | "fxaa" => "fxaa".to_owned(),
                _ => format!("{scene}-fxaa"),
            };
            let pixels = renderer
                .render_to_rgba8(&frame, None)
                .expect("draw GPU frame");
            let expected = if supported { scene } else { &fallback_name };
            compare(name, expected, pixels, &mut failures);

            if supported && fallback_name != "fxaa" {
                frame.graphics.msaa = Msaa::Off;
                frame.graphics.fxaa = true;
                let pixels = renderer
                    .render_to_rgba8(&frame, None)
                    .expect("draw FXAA frame");
                compare(name, &fallback_name, pixels, &mut failures);
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

fn screenshot_gpu() -> Option<HeadlessGpu> {
    let require_lavapipe =
        cfg!(target_os = "linux") && std::env::var_os("PHI_SCREENSHOT_REQUIRE_LAVAPIPE").is_some();
    let gpu = if cfg!(target_os = "windows") {
        let mut descriptor = wgpu::InstanceDescriptor::new_without_display_handle();
        descriptor.backends = wgpu::Backends::DX12;
        let instance = wgpu::Instance::new(descriptor);
        let mut options = crate::gpu::preferred_adapter_options(None);
        options.force_fallback_adapter = true;
        let adapter = pollster::block_on(instance.request_adapter(&options))
            .expect("Windows screenshot tests need the DX12 WARP adapter");
        assert_eq!(adapter.get_info().device_type, wgpu::DeviceType::Cpu);
        assert_eq!(adapter.get_info().backend, wgpu::Backend::Dx12);
        HeadlessGpu::new(instance, adapter)
    } else {
        let primary = if cfg!(target_os = "macos") {
            wgpu::Backends::METAL
        } else {
            crate::gpu_fallback::GpuBackend::Primary.mask()
        };
        match crate::gpu::headless_gpu(primary) {
            Some(gpu) => gpu.clone(),
            None if cfg!(target_os = "macos") => {
                println!("Metal has no adapter. Only Basic screenshot checks run on this host.");
                return None;
            }
            None if cfg!(target_os = "linux") && !require_lavapipe => {
                println!("Vulkan has no adapter. Only Basic screenshot checks run on this host.");
                return None;
            }
            None => panic!("screenshot tests need a primary GPU adapter"),
        }
    };
    let adapter = &gpu.adapter;
    let info = adapter.get_info();
    if cfg!(target_os = "macos") {
        assert_eq!(info.backend, wgpu::Backend::Metal);
        if let Err(error) =
            pollster::block_on(adapter.request_device(&metal_probe_descriptor(adapter.limits())))
        {
            println!("Metal could not open a device with Standard limits: {error}. Only Basic screenshot checks run on this host.");
            return None;
        }
    }
    if require_lavapipe {
        assert_eq!(info.backend, wgpu::Backend::Vulkan);
        assert_eq!(info.device_type, wgpu::DeviceType::Cpu);
        assert!(
            info.name.contains("llvmpipe"),
            "expected lavapipe, got {}",
            info.name
        );
    }
    println!(
        "Screenshot adapter: {} ({:?}, {:?})",
        info.name, info.backend, info.device_type
    );
    Some(gpu)
}

fn metal_probe_descriptor(adapter_limits: wgpu::Limits) -> wgpu::DeviceDescriptor<'static> {
    wgpu::DeviceDescriptor {
        required_limits: crate::gpu::required_limits(RenderLevel::Standard, adapter_limits)
            .expect("Standard has GPU device limits"),
        ..Default::default()
    }
}

#[test]
fn the_metal_probe_accepts_the_standard_inter_stage_limit() {
    let adapter_limits = wgpu::Limits {
        max_inter_stage_shader_variables: wgpu::Limits::downlevel_webgl2_defaults()
            .max_inter_stage_shader_variables,
        ..wgpu::Limits::default()
    };
    assert!(metal_probe_descriptor(adapter_limits.clone())
        .required_limits
        .check_limits(&adapter_limits));
}

fn compare(level: &str, scene: &str, pixels: Vec<u8>, failures: &mut Vec<String>) {
    let file = format!("{level}-{scene}.png");
    let actual = RgbaImage::from_raw(WIDTH, HEIGHT, pixels).expect("RGBA image");
    if let Some(dir) = std::env::var_os("PHI_SCREENSHOT_DIR") {
        let dir = PathBuf::from(dir);
        std::fs::create_dir_all(&dir).expect("create screenshot output folder");
        actual
            .save(dir.join(&file))
            .expect("save actual screenshot");
    }

    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let reference = reference_path(&manifest.join("tests/references"), &file, platform_folder());
    let label = reference
        .strip_prefix(manifest)
        .unwrap_or(&reference)
        .display()
        .to_string();
    let reference = match image::open(&reference) {
        Ok(image) => image.into_rgba8(),
        Err(error) => {
            failures.push(format!("{label}: cannot read reference image: {error}"));
            return;
        }
    };
    compare_images(&label, &actual, &reference, failures);
}

/// GPUs round 8-bit values differently, so a platform can keep its own copy of a reference.
fn platform_folder() -> Option<&'static str> {
    if cfg!(target_os = "macos") {
        Some("macos")
    } else if cfg!(target_os = "windows") {
        Some("windows")
    } else {
        None
    }
}

fn reference_path(root: &Path, file: &str, platform: Option<&str>) -> PathBuf {
    platform
        .map(|platform| root.join(platform).join(file))
        .filter(|path| path.is_file())
        .unwrap_or_else(|| root.join(file))
}

fn reference_folder_with_macos_file(test: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("phi-{test}-{}", std::process::id()));
    std::fs::create_dir_all(root.join("macos")).expect("platform folder");
    std::fs::write(root.join("macos/standard-a.png"), []).expect("platform file");
    root
}

#[test]
fn a_platform_reference_replaces_the_shared_reference() {
    let root = reference_folder_with_macos_file("platform-reference");
    let path = reference_path(&root, "standard-a.png", Some("macos"));
    std::fs::remove_dir_all(&root).expect("remove temp folder");

    assert_eq!(path, root.join("macos/standard-a.png"));
}

#[test]
fn the_shared_reference_is_used_without_a_platform_file() {
    let root = reference_folder_with_macos_file("shared-reference");
    let other_file = reference_path(&root, "standard-b.png", Some("macos"));
    let no_platform = reference_path(&root, "standard-a.png", None);
    std::fs::remove_dir_all(&root).expect("remove temp folder");

    assert_eq!(other_file, root.join("standard-b.png"));
    assert_eq!(no_platform, root.join("standard-a.png"));
}

fn compare_images(
    file: &str,
    actual: &RgbaImage,
    reference: &RgbaImage,
    failures: &mut Vec<String>,
) {
    assert_eq!(actual.dimensions(), reference.dimensions(), "{file}");
    let mut rgb_delta = 0u64;
    let mut changed_pixels = 0u64;
    for (actual, reference) in actual.pixels().zip(reference.pixels()) {
        let delta = [0, 1, 2].map(|channel| actual[channel].abs_diff(reference[channel]));
        rgb_delta += delta.into_iter().map(u64::from).sum::<u64>();
        if delta.into_iter().any(|value| value > LARGE_CHANNEL_DELTA) {
            changed_pixels += 1;
        }
    }
    let pixel_count = f64::from(WIDTH * HEIGHT);
    let mean_delta = rgb_delta as f64 / (pixel_count * 3.0);
    let changed_fraction = changed_pixels as f64 / pixel_count;
    if mean_delta > MEAN_RGB_LIMIT || changed_fraction > CHANGED_PIXEL_FRACTION_LIMIT {
        failures.push(format!(
            "{file}: mean RGB delta {mean_delta:.2} (limit {MEAN_RGB_LIMIT:.2}); pixels with a channel delta above {LARGE_CHANNEL_DELTA}: {:.2}% (limit {:.2}%)",
            changed_fraction * 100.0,
            CHANGED_PIXEL_FRACTION_LIMIT * 100.0,
        ));
    }
}

#[test]
fn a_small_color_change_across_the_frame_fails_the_comparison() {
    let reference = RgbaImage::from_pixel(WIDTH, HEIGHT, image::Rgba([20, 20, 20, 255]));
    let actual = RgbaImage::from_fn(WIDTH, HEIGHT, |x, _| {
        let changed = if x % 2 == 0 { 21 } else { 22 };
        image::Rgba([changed, changed, changed, 255])
    });
    let mut failures = Vec::new();
    compare_images(
        "widespread color change",
        &actual,
        &reference,
        &mut failures,
    );
    assert!(
        !failures.is_empty(),
        "the mean RGB difference of 1.5 must fail"
    );
}

fn scenes() -> Vec<(&'static str, FrameDesc)> {
    let mut world = World::new();
    let sun_scene: SceneDocument =
        serde_json::from_str(include_str!("../tests/fixtures/sun-shadow.scn"))
            .expect("load the sun shadow scene");
    phi_scene::load_scene_into_world(&mut world, &sun_scene).unwrap();
    let mut mesh_tonemap = mesh_scene();
    mesh_tonemap.post.tonemap = Tonemap::TonyMcMapface;
    let mut previous = [
        ("tonemap-3d-tony", mesh_tonemap),
        ("2d", sprite_scene()),
        ("2d-sky", sky_sprite_scene()),
        ("3d", mesh_scene()),
        ("spot", spot_scene::frame(6.0)),
        ("sun-shadow", FrameDesc::extract(&world)),
        ("sun-cascades", cascade_scene::frame()),
        (
            "tonemap-aces",
            tonemap_scene::color_scene(Tonemap::Aces, true),
        ),
        (
            "tonemap-neutral",
            tonemap_scene::color_scene(Tonemap::PbrNeutral, true),
        ),
        (
            "tonemap-tony",
            tonemap_scene::color_scene(Tonemap::TonyMcMapface, true),
        ),
        ("shadow-markers", marker_scene::frame(true, true)),
        ("point-shadow", point_shadow_scene::frame(true)),
        ("spot-shadow", spot_shadow_scene::frame(true)),
    ];
    for (_, frame) in &mut previous {
        frame.graphics.msaa = Msaa::Off;
    }
    previous
        .into_iter()
        .chain([
            ("msaa-1", msaa_scene::frame(Msaa::Off)),
            ("msaa-4", msaa_scene::frame(Msaa::X4)),
            ("fxaa", {
                let mut frame = msaa_scene::frame(Msaa::Off);
                frame.graphics.fxaa = true;
                frame
            }),
        ])
        .map(|(name, mut frame)| {
            frame.graphics.ambient_occlusion = phi_render::AmbientOcclusion::Off;
            (name, frame)
        })
        .collect()
}

fn sprite_scene() -> FrameDesc {
    sprite_frame(Camera2D::default())
}

/// The sprites of the 2D scene over the default gradient sky.
fn sky_sprite_scene() -> FrameDesc {
    sprite_frame(Camera2D {
        clear: CameraClear::Sky,
        ..Camera2D::default()
    })
}

fn sprite_frame(camera: Camera2D) -> FrameDesc {
    let mut world = World::new();
    world.insert_resource(camera);
    for (x, y, color, shape) in [
        (-2.4, 0.0, Color::NEON_CYAN, Shape2D::Circle),
        (0.0, 0.8, Color::NEON_MAGENTA, Shape2D::Quad),
        (2.4, -0.4, Color::rgb(0.18, 1.0, 0.2), Shape2D::Triangle),
    ] {
        let sprite = world.spawn();
        world.insert_component(sprite, Transform2D::from_xy(x, y).with_scale(1.15, 1.15));
        world.insert_component(sprite, Sprite2D::neon(color, 2.0, shape));
    }
    FrameDesc::extract(&world)
}

fn mesh_scene() -> FrameDesc {
    let mut world = World::new();
    world.insert_resource(Camera3D {
        position: Vec3::new(0.0, 2.8, 7.0),
        target: Vec3::new(0.0, 0.4, 0.0),
        ..Default::default()
    });
    for (position, scale, shape, material) in [
        (
            Vec3::ZERO,
            13.0,
            MeshShape3D::Plane,
            Material3D::pbr(Color::rgb(0.2, 0.26, 0.34), 0.2, 0.6),
        ),
        (
            Vec3::new(-0.9, 0.55, 0.2),
            1.1,
            MeshShape3D::Cube,
            Material3D::pbr(Color::rgb(0.75, 0.24, 0.08), 0.1, 0.45),
        ),
        (
            Vec3::new(1.0, 0.7, -0.2),
            1.4,
            MeshShape3D::Sphere,
            Material3D::emissive(Color::rgb(0.1, 0.7, 0.95), 1.5),
        ),
    ] {
        let mesh = world.spawn();
        world.insert_component(
            mesh,
            Transform3D::from_xyz(position.x, position.y, position.z).with_uniform_scale(scale),
        );
        world.insert_component(mesh, Mesh3D::new(shape, material));
    }
    let light = world.spawn();
    world.insert_component(light, Transform3D::from_xyz(1.0, 1.3, -0.2));
    world.insert_component(light, PointLight::new(Color::NEON_CYAN, 7.0, 6.0));
    FrameDesc::extract(&world)
}

#[test]
fn the_sun_lights_rough_and_smooth_materials_at_both_gpu_levels() {
    let Some(gpu) = screenshot_gpu() else {
        return;
    };
    let mut frame = material_row();
    frame.graphics.ambient_occlusion = phi_render::AmbientOcclusion::Off;
    frame.graphics.msaa = Msaa::Off;
    let mut failures = Vec::new();
    let mut images = Vec::new();
    let mut fallback_images = Vec::new();
    let mut fallback = frame.clone();
    fallback.graphics.fxaa = true;
    for (name, level) in [
        ("full", RenderLevel::Full),
        ("standard", RenderLevel::Standard),
    ] {
        let mut renderer = HeadlessRenderer::new_with_adapter(WIDTH, HEIGHT, Some(level), &gpu)
            .expect("headless GPU renderer");
        assert_eq!(renderer.caps().level, level);
        let pixels = renderer
            .render_to_rgba8(&frame, None)
            .expect("draw material row");
        let image = RgbaImage::from_raw(WIDTH, HEIGHT, pixels.clone()).expect("RGBA image");
        let peak = (70..74)
            .flat_map(|y| (126..130).map(move |x| (x, y)))
            .map(|(x, y)| image.get_pixel(x, y)[0])
            .max()
            .unwrap();
        if peak < 200 {
            failures.push(format!(
                "{name}: smooth metal highlight is too dim ({peak})"
            ));
        }
        let fallback_pixels = if renderer.caps().msaa4_available {
            compare(name, "materials", pixels, &mut failures);
            images.push(image);
            renderer
                .render_to_rgba8(&fallback, None)
                .expect("draw materials with FXAA")
        } else {
            pixels
        };
        fallback_images.push(RgbaImage::from_raw(WIDTH, HEIGHT, fallback_pixels.clone()).unwrap());
        compare(name, "materials-fxaa", fallback_pixels, &mut failures);
    }
    if let [full, standard] = images.as_slice() {
        compare_images(
            "Full and Standard material row",
            full,
            standard,
            &mut failures,
        );
    }
    compare_images(
        "Full and Standard FXAA material row",
        &fallback_images[0],
        &fallback_images[1],
        &mut failures,
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

fn material_row() -> FrameDesc {
    let mut world = World::new();
    world.insert_resource(Camera3D {
        position: Vec3::new(0.0, 0.0, 9.0),
        target: Vec3::ZERO,
        fov_y_degrees: 35.0,
        ..Default::default()
    });
    world.insert_resource(DirectionalLight {
        direction: -Vec3::Z,
        color: Color::WHITE,
        intensity: 0.35,
        ..Default::default()
    });
    world.insert_resource(Environment {
        sky_ambient: Color::BLACK,
        ground_ambient: Color::BLACK,
        ..Default::default()
    });
    world.insert_resource(PostProcessSettings {
        bloom_enabled: false,
        exposure: 1.0,
        saturation: 1.0,
        vibrance: 0.0,
        contrast: 1.0,
        ..Default::default()
    });
    for (x, metallic, roughness) in [
        (-3.0, 0.0, 0.85),
        (-1.5, 0.0, 0.35),
        (0.0, 1.0, 0.10),
        (1.5, 1.0, 0.35),
        (3.0, 1.0, 0.85),
    ] {
        let sphere = world.spawn();
        world.insert_component(
            sphere,
            Transform3D::from_xyz(x, 0.0, 0.0).with_uniform_scale(1.4),
        );
        world.insert_component(
            sphere,
            Mesh3D::new(
                MeshShape3D::Sphere,
                Material3D::pbr(Color::rgb(0.8, 0.45, 0.22), metallic, roughness),
            ),
        );
    }
    FrameDesc::extract(&world)
}

#[test]
fn bright_smooth_metal_stays_bright_with_or_without_bloom() {
    let Some(gpu) = screenshot_gpu() else { return };
    let mut world = World::new();
    world.insert_resource(Camera3D {
        position: Vec3::new(0.0, 0.0, 9.0),
        target: Vec3::ZERO,
        fov_y_degrees: 35.0,
        ..Default::default()
    });
    world.insert_resource(DirectionalLight {
        direction: -Vec3::Z,
        color: Color::WHITE,
        intensity: 100.0,
        ..Default::default()
    });
    world.insert_resource(Environment {
        sky_ambient: Color::BLACK,
        ground_ambient: Color::BLACK,
        ..Default::default()
    });
    world.insert_resource(PostProcessSettings {
        exposure: 1.0,
        saturation: 1.0,
        vibrance: 0.0,
        contrast: 1.0,
        ..Default::default()
    });
    let metal = world.spawn();
    world.insert_component(
        metal,
        Transform3D::from_xyz(0.0, 0.0, 0.0).with_uniform_scale(2.0),
    );
    world.insert_component(
        metal,
        Mesh3D::new(MeshShape3D::Cube, Material3D::pbr(Color::WHITE, 1.0, 0.089)),
    );
    let mut frame = FrameDesc::extract(&world);

    // The odd-sized target gives one pixel with an aligned light, normal and view.
    let (width, height) = (WIDTH + 1, HEIGHT + 1);
    let mut failures = Vec::new();
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_adapter(width, height, Some(level), &gpu)
            .expect("headless GPU renderer");
        assert_eq!(renderer.caps().level, level);
        for bloom in [false, true] {
            frame.post.bloom_enabled = bloom;
            let pixels = renderer.render_to_rgba8(&frame, None).unwrap();
            let image = RgbaImage::from_raw(width, height, pixels).unwrap();
            let center = image.get_pixel(width / 2, height / 2);
            if center.0[..3].iter().any(|&channel| channel < 230) {
                failures.push(format!(
                    "{level:?}, bloom {bloom}: bright center {center:?}"
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[path = "hdr_storage_tests.rs"]
mod hdr_storage_tests;
#[path = "material_vertex_tests.rs"]
mod material_vertex_tests;
