use super::cube::*;
use phi_core::Vec3;

#[test]
fn cube_faces_follow_the_gpu_cube_coordinate_order() {
    let expected = [
        (Vec3::X, -Vec3::Z, -Vec3::Y),
        (-Vec3::X, Vec3::Z, -Vec3::Y),
        (Vec3::Y, Vec3::X, Vec3::Z),
        (-Vec3::Y, Vec3::X, -Vec3::Z),
        (Vec3::Z, Vec3::X, -Vec3::Y),
        (-Vec3::Z, -Vec3::X, -Vec3::Y),
    ];
    for (index, (forward, right, down)) in expected.into_iter().enumerate() {
        let actual = CubeFace::at(index);
        assert_eq!(actual.direction, forward);
        assert_eq!(actual.right, right);
        assert_eq!(actual.down, down);
    }
}

#[test]
fn each_specular_mip_has_its_perceptual_roughness() {
    for (size, last) in [(64, 6), (128, 7)] {
        assert_eq!(last_mip(size), last);
        assert_eq!(roughness_for_mip(0, last), 0.0);
        assert_eq!(roughness_for_mip(last, last), 1.0);
        for level in 0..=last {
            assert_eq!(
                (roughness_for_mip(level, last) * last as f32).round() as u32,
                level
            );
        }
    }
}

#[test]
fn sky_maps_update_for_colors_but_not_for_intensity_rotation_turn_or_unchanged_frames() {
    use super::SkyLight;
    use crate::{engine_shaders::EngineShaders, gpu, RenderCaps};
    use phi_render::RenderLevel;
    use phi_scene::Environment;

    let adapter = gpu::headless_adapter(wgpu::Backends::PRIMARY).expect("headless GPU adapter");
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let caps = RenderCaps::from_adapter(adapter, Some(level)).unwrap();
        let (device, queue) = pollster::block_on(
            adapter.request_device(&gpu::device_descriptor("sky_cache_test", &caps)),
        )
        .unwrap();
        let shaders = EngineShaders::for_level(level).unwrap();
        let mut sky = SkyLight::new(&device, level, shaders.sky_cube_filter, shaders.sky);
        let sun = phi_render::FrameDesc::extract(&phi_core::World::new()).sun;
        let mut environment = Environment::default();
        let mut update = |environment: &Environment| {
            let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
            sky.prepare(&device, &queue, environment, &sun, None, None);
            let mut encoder = device.create_command_encoder(&Default::default());
            sky.update(&mut encoder);
            queue.submit([encoder.finish()]);
            assert!(pollster::block_on(scope.pop()).is_none());
            sky.generations
        };
        assert_eq!(update(&environment), 0);
        environment.sky_light_intensity = 1.0;
        assert_eq!(update(&environment), 1);
        assert_eq!(update(&environment), 1);
        environment.sky_light_rotation = 1.0;
        environment.sky_light_intensity = 0.6;
        assert_eq!(update(&environment), 1);
        environment.sky_turn = 1.0;
        assert_eq!(update(&environment), 1);
        environment.fog_density = 0.2;
        assert_eq!(update(&environment), 1);
        environment.sky_horizon = phi_core::Color::rgb(1.0, 0.0, 0.0);
        assert_eq!(update(&environment), 2);
        assert_eq!(update(&environment), 2);
        environment.sky_light_intensity = 0.0;
        environment.sky_zenith = phi_core::Color::WHITE;
        assert_eq!(update(&environment), 2);
        environment.sky_light_intensity = 1.0;
        assert_eq!(update(&environment), 3);
    }
}

#[cfg(feature = "shader-composer")]
mod game_sky {
    use std::time::Duration;

    use phi_asset::{AssetPath, AssetServer, MemoryReader};
    use phi_core::{Color, Transform3D, World};
    use phi_render::{FrameDesc, RenderLevel};
    use phi_scene::{
        apply_scene_command, Environment, GameMaterial, GameMaterialLoader, Material3D, Mesh3D,
        MeshShape3D, SceneCommand,
    };
    use serde_json::json;

    use crate::HeadlessRenderer;

    const MATERIAL: &str = "assets/materials/tint-sky.mat";
    const SHADER: &str = "assets/shaders/tint-sky.wesl";
    const TINT_SKY: &str = include_str!("../../tests/fixtures/skies/tint.wesl");
    const TYPE_ERROR_SKY: &str = include_str!("../../tests/fixtures/skies/type-error.wesl");

    fn save_shader(reader: &MemoryReader, world: &mut World, text: &str) {
        reader.insert(SHADER, text.as_bytes().to_vec()).unwrap();
        let server = world.get_resource_mut::<AssetServer>().unwrap();
        server.reload_changed([AssetPath::new(SHADER).unwrap().file()]);
        server
            .wait_ready(&[AssetPath::new(MATERIAL).unwrap()], Duration::from_secs(2))
            .unwrap();
    }

    fn set_sky_params(world: &mut World, tint: [f32; 4]) {
        let patch = serde_json::from_value(
            json!({ "sky": { "material": MATERIAL, "params": { "tint": tint } } }),
        )
        .unwrap();
        apply_scene_command(world, SceneCommand::SetEnvironment(patch)).unwrap();
    }

    /// A world with the tint sky, a sky light and a cube, so the frame draws the 3D scene.
    fn world(reader: &MemoryReader) -> World {
        reader
            .insert(
                MATERIAL,
                json!({ "kind": "sky", "shader": SHADER, "params": { "tint": [1.0, 0.0, 0.0, 1.0] } })
                    .to_string()
                    .into_bytes(),
            )
            .unwrap();
        reader.insert(SHADER, TINT_SKY.as_bytes().to_vec()).unwrap();
        let mut server = AssetServer::new(reader.clone());
        server.add_loader(GameMaterialLoader);
        server.load::<GameMaterial>(MATERIAL).unwrap();
        server
            .wait_ready(&[AssetPath::new(MATERIAL).unwrap()], Duration::from_secs(2))
            .unwrap();
        let mut world = World::new();
        world.insert_resource(server);
        set_sky_params(&mut world, [1.0, 0.0, 0.0, 1.0]);
        world
            .get_resource_mut::<Environment>()
            .unwrap()
            .sky_light_intensity = 1.0;
        let cube = world.spawn();
        world.insert_component(cube, Transform3D::default());
        world.insert_component(
            cube,
            Mesh3D::new(MeshShape3D::Cube, Material3D::pbr(Color::WHITE, 1.0, 0.2)),
        );
        world
    }

    #[test]
    fn game_sky_cubes_draw_again_when_the_sky_turns() {
        for level in [RenderLevel::Full, RenderLevel::Standard] {
            let world = world(&MemoryReader::default());
            let mut renderer = HeadlessRenderer::new_with_level(16, 16, Some(level)).unwrap();
            let mut draw = |turn: f32| {
                let mut frame = FrameDesc::extract(&world);
                frame.environment.sky_turn = turn;
                renderer.render_to_rgba8(&frame, None).unwrap();
                renderer.sky_light_generations()
            };

            assert_eq!(draw(0.0), 1, "{level:?}: first frame");
            assert_eq!(draw(0.5), 2, "{level:?}: turn");
            assert_eq!(draw(0.5), 2, "{level:?}: same turn");
        }
    }

    #[test]
    fn game_sky_cubes_draw_again_for_params_reload_failure_and_colours_but_not_for_time_or_sun() {
        for level in [RenderLevel::Full, RenderLevel::Standard] {
            let reader = MemoryReader::default();
            let mut world = world(&reader);
            let mut renderer = HeadlessRenderer::new_with_level(16, 16, Some(level)).unwrap();
            // The redraw count and the pixels of the frame.
            let mut draw = |frame: FrameDesc| {
                let pixels = renderer.render_to_rgba8(&frame, None).unwrap();
                (renderer.sky_light_generations(), pixels)
            };

            assert_eq!(
                draw(FrameDesc::extract(&world)).0,
                1,
                "{level:?}: first frame"
            );
            let mut later = FrameDesc::extract(&world);
            later.time += 2.5;
            later.sun.direction = -later.sun.direction;
            assert_eq!(draw(later).0, 1, "{level:?}: time and sun");

            set_sky_params(&mut world, [0.0, 0.0, 1.0, 1.0]);
            assert_eq!(draw(FrameDesc::extract(&world)).0, 2, "{level:?}: params");
            assert_eq!(
                draw(FrameDesc::extract(&world)).0,
                2,
                "{level:?}: same params"
            );

            save_shader(
                &reader,
                &mut world,
                &format!("{TINT_SKY}\n// Saved again.\n"),
            );
            assert_eq!(draw(FrameDesc::extract(&world)).0, 3, "{level:?}: reload");

            save_shader(&reader, &mut world, TYPE_ERROR_SKY);
            let failed = FrameDesc::extract(&world);
            let (count, failed_pixels) = draw(failed.clone());
            assert_eq!(count, 4, "{level:?}: failed shader");
            assert_eq!(draw(failed.clone()).0, 4, "{level:?}: still failed");
            let mut gradient = failed;
            gradient.sky.material = None;
            let gradient_pixels = HeadlessRenderer::new_with_level(16, 16, Some(level))
                .unwrap()
                .render_to_rgba8(&gradient, None)
                .unwrap();
            assert!(
                failed_pixels == gradient_pixels,
                "{level:?}: a failed sky does not light the scene as the gradient does"
            );

            world.get_resource_mut::<Environment>().unwrap().sky_horizon =
                Color::rgb(0.2, 0.9, 0.1);
            assert_eq!(
                draw(FrameDesc::extract(&world)).0,
                5,
                "{level:?}: sky colours"
            );
        }
    }
}
