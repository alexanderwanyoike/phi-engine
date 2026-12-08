use image::RgbaImage;
use phi_render::{RenderLevel, ShadowQuality};
use phi_render_wgpu::HeadlessRenderer;

#[path = "support/point_shadow_scene.rs"]
mod point_shadow_scene;

const WIDTH: u32 = 320;
const HEIGHT: u32 = 192;

fn darkened_pixels(lit: &[u8], shadowed: &[u8]) -> usize {
    lit.as_chunks::<4>()
        .0
        .iter()
        .zip(shadowed.as_chunks::<4>().0)
        .filter(|(a, b)| i16::from(a[0]) - i16::from(b[0]) > 20)
        .count()
}

#[test]
fn both_gpu_levels_cast_point_light_shadows() {
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let mut frame = point_shadow_scene::frame(true);
        frame.graphics.shadow_quality = ShadowQuality::Off;
        let lit = renderer.render_to_rgba8(&frame, None).unwrap();
        frame.graphics.shadow_quality = ShadowQuality::High;
        let high = renderer.render_to_rgba8(&frame, None).unwrap();
        assert!(darkened_pixels(&lit, &high) > 100, "{level:?} shadow");
        frame.graphics.shadow_quality = ShadowQuality::Low;
        let low = renderer.render_to_rgba8(&frame, None).unwrap();
        assert!(darkened_pixels(&lit, &low) > 100, "{level:?} low shadow");
        assert_ne!(high, low, "{level:?} filter setting");
        let unshadowed = renderer
            .render_to_rgba8(&point_shadow_scene::frame(false), None)
            .unwrap();
        assert!(lit == unshadowed, "{level:?} an unshadowed lamp");

        if let Some(dir) = std::env::var_os("PHI_POINT_SHADOW_SCREENSHOT_DIR") {
            let path = std::path::Path::new(&dir).join(format!("{level:?}.png"));
            RgbaImage::from_raw(WIDTH, HEIGHT, high)
                .unwrap()
                .save(path)
                .unwrap();
        }
    }
}

#[test]
fn basic_keeps_the_point_light_without_shadows() {
    let mut renderer = phi_render_cpu::CpuRenderer::new(WIDTH, HEIGHT).unwrap();
    renderer
        .render(&point_shadow_scene::frame(true), None)
        .unwrap();
    let shadowed = renderer.rgba().to_vec();
    renderer
        .render(&point_shadow_scene::frame(false), None)
        .unwrap();
    assert!(shadowed == renderer.rgba());
    if let Some(dir) = std::env::var_os("PHI_POINT_SHADOW_SCREENSHOT_DIR") {
        let path = std::path::Path::new(&dir).join("Basic.png");
        RgbaImage::from_raw(WIDTH, HEIGHT, shadowed)
            .unwrap()
            .save(path)
            .unwrap();
    }
}

#[test]
fn point_shadows_follow_each_face_and_a_diagonal() {
    use phi_core::{Mat4, Quat, Vec3};

    let mut renderer =
        HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(RenderLevel::Standard)).unwrap();
    for axis in [
        Vec3::X,
        Vec3::NEG_X,
        Vec3::Y,
        Vec3::NEG_Y,
        Vec3::Z,
        Vec3::NEG_Z,
        Vec3::new(1.0, -1.0, 0.0).normalize(),
    ] {
        let rotation = Quat::from_rotation_arc(Vec3::NEG_Y, axis);
        let mut frame = point_shadow_scene::frame(true);
        frame.camera_3d.position = rotation * frame.camera_3d.position;
        frame.camera_3d.target = rotation * frame.camera_3d.target;
        frame.camera_3d.up = rotation * frame.camera_3d.up;
        for mesh in &mut frame.meshes {
            mesh.transform = Mat4::from_quat(rotation) * mesh.transform;
        }
        frame.point_lights[0].position = rotation * frame.point_lights[0].position;
        frame.graphics.shadow_quality = ShadowQuality::Off;
        let lit = renderer.render_to_rgba8(&frame, None).unwrap();
        frame.graphics.shadow_quality = ShadowQuality::High;
        let shadowed = renderer.render_to_rgba8(&frame, None).unwrap();
        assert!(darkened_pixels(&lit, &shadowed) > 100, "face {axis:?}");
    }
}

#[test]
fn camera_motion_changes_the_four_lights_that_cast_shadows_on_standard() {
    use phi_core::Vec3;

    let mut renderer =
        HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(RenderLevel::Standard)).unwrap();
    let mut frame = point_shadow_scene::frame(true);
    let lamp = frame.point_lights[0];
    for index in 0..4 {
        frame.point_lights.push(phi_render::PointLightDesc {
            position: frame.camera_3d.position + Vec3::Y * index as f32 * 0.1,
            intensity: 0.00001,
            ..lamp
        });
    }
    frame.graphics.shadow_quality = ShadowQuality::Off;
    let lit = renderer.render_to_rgba8(&frame, None).unwrap();
    frame.graphics.shadow_quality = ShadowQuality::High;
    let far = renderer.render_to_rgba8(&frame, None).unwrap();
    assert!(
        darkened_pixels(&lit, &far) < 10,
        "the fifth light does not cast shadows"
    );

    frame.camera_3d.position = Vec3::new(-5.5, 5.0, 6.0);
    frame.graphics.shadow_quality = ShadowQuality::Off;
    let lit = renderer.render_to_rgba8(&frame, None).unwrap();
    frame.graphics.shadow_quality = ShadowQuality::High;
    let near = renderer.render_to_rgba8(&frame, None).unwrap();
    assert!(
        darkened_pixels(&lit, &near) > 100,
        "the lamp casts shadows when it becomes nearer"
    );
}
