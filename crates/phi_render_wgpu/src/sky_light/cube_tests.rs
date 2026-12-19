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
fn sky_maps_update_for_colors_but_not_for_intensity_rotation_or_unchanged_frames() {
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
            sky.prepare(&queue, environment, &sun);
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

#[test]
fn a_face_ray_has_the_bits_of_the_old_direction() {
    use crate::sky_view::SkyView;
    use phi_core::Vec2;

    let frame = phi_render::FrameDesc::extract(&phi_core::World::new());
    for index in 0..6 {
        let face = CubeFace::at(index);
        let view = SkyView::face(
            [face.direction, face.right, face.down],
            &frame.environment,
            &frame.sun,
            1.0,
        );
        for screen in [Vec2::ZERO, Vec2::new(0.25, 0.75), Vec2::new(1.0, 0.5)] {
            let p = screen * 2.0 - 1.0;
            let old = (face.direction + face.right * p.x + face.down * p.y).normalize();
            assert_eq!(
                view.face_ray(screen).to_array().map(f32::to_bits),
                old.to_array().map(f32::to_bits),
                "face {index} at {screen}"
            );
        }
    }
}
