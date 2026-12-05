use std::f32::consts::FRAC_PI_2;

use image::RgbaImage;
use phi_core::{Color, Quat, Transform3D, Vec3, World};
use phi_render::{FrameDesc, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::{
    Camera3D, DirectionalLight, Environment, Material3D, Mesh3D, MeshShape3D, PostProcessSettings,
    SpotLight,
};

const SIDE: u32 = 256;

fn frame(range: f32) -> FrameDesc {
    let mut world = World::new();
    world.insert_resource(Camera3D {
        position: Vec3::new(0.0, 8.0, 0.0),
        target: Vec3::ZERO,
        up: Vec3::Z,
        fov_y_degrees: 60.0,
        ..Default::default()
    });
    world.insert_resource(DirectionalLight {
        intensity: 0.0,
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
    let plane = world.spawn();
    world.insert_component(
        plane,
        Transform3D::default().with_scale(Vec3::new(12.0, 1.0, 12.0)),
    );
    world.insert_component(
        plane,
        Mesh3D::new(
            MeshShape3D::Plane,
            Material3D {
                albedo: Color::WHITE,
                roughness: 1.0,
                metallic: 0.0,
                ..Default::default()
            },
        ),
    );
    let spot = world.spawn();
    world.insert_component(
        spot,
        Transform3D::from_xyz(0.0, 3.0, 0.0).with_rotation(Quat::from_rotation_x(-FRAC_PI_2)),
    );
    world.insert_component(
        spot,
        SpotLight {
            color: Color::WHITE,
            range,
            intensity: 12.0,
            inner_angle: 0.2,
            outer_angle: 0.6,
            shadows: false,
        },
    );
    FrameDesc::extract(&world)
}

fn capture(renderer: &mut HeadlessRenderer, range: f32) -> RgbaImage {
    let pixels = renderer.render_to_rgba8(&frame(range), None).unwrap();
    RgbaImage::from_raw(SIDE, SIDE, pixels).unwrap()
}

#[test]
fn a_spot_light_lights_a_soft_cone_on_full_and_standard() {
    let mut images = Vec::new();
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(SIDE, SIDE, Some(level)).unwrap();
        assert_eq!(renderer.caps().level, level);
        let lit = capture(&mut renderer, 6.0);
        let short = capture(&mut renderer, 2.0);
        if let Some(dir) = std::env::var_os("PHI_SPOT_SCREENSHOT_DIR") {
            let dir = std::path::PathBuf::from(dir);
            std::fs::create_dir_all(&dir).unwrap();
            lit.save(dir.join(format!("{level:?}.png"))).unwrap();
        }
        images.push((level, lit, short));
    }

    for (level, lit, short) in images {
        let sample = |image: &RgbaImage, dx| image.get_pixel(SIDE / 2 + dx, SIDE / 2)[0];
        let center = sample(&lit, 0);
        let edge = sample(&lit, 32);
        let outside = sample(&lit, 80);
        assert!(
            center > edge + 20,
            "{level:?}: center {center}, edge {edge}"
        );
        assert!(
            edge > outside + 20,
            "{level:?}: edge {edge}, outside {outside}"
        );
        assert_eq!(outside, sample(&short, 80), "{level:?}: outside the cone");
        assert_eq!(sample(&short, 0), outside, "{level:?}: range limits light");
    }
}
