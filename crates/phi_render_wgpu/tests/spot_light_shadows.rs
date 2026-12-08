use image::RgbaImage;
use phi_render::{RenderLevel, ShadowQuality};
use phi_render_wgpu::HeadlessRenderer;

#[path = "support/point_shadow_scene.rs"]
mod point_shadow_scene;
#[path = "support/spot_shadow_scene.rs"]
mod spot_shadow_scene;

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
fn both_gpu_levels_cast_spot_light_shadows() {
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let mut frame = spot_shadow_scene::frame(true);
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
            .render_to_rgba8(&spot_shadow_scene::frame(false), None)
            .unwrap();
        assert!(lit == unshadowed, "{level:?} an unshadowed spot");

        if let Some(dir) = std::env::var_os("PHI_SPOT_SHADOW_SCREENSHOT_DIR") {
            let path = std::path::Path::new(&dir).join(format!("{level:?}.png"));
            RgbaImage::from_raw(WIDTH, HEIGHT, high)
                .unwrap()
                .save(path)
                .unwrap();
        }
    }
}

#[test]
fn basic_keeps_the_spot_light_without_shadows() {
    let mut renderer = phi_render_cpu::CpuRenderer::new(WIDTH, HEIGHT).unwrap();
    renderer
        .render(&spot_shadow_scene::frame(true), None)
        .unwrap();
    let shadowed = renderer.rgba().to_vec();
    renderer
        .render(&spot_shadow_scene::frame(false), None)
        .unwrap();
    assert!(shadowed == renderer.rgba());
    if let Some(dir) = std::env::var_os("PHI_SPOT_SHADOW_SCREENSHOT_DIR") {
        let path = std::path::Path::new(&dir).join("Basic.png");
        RgbaImage::from_raw(WIDTH, HEIGHT, shadowed)
            .unwrap()
            .save(path)
            .unwrap();
    }
}

#[test]
fn nearest_spot_shadows_follow_camera_motion_with_point_lights_present() {
    use phi_core::Vec3;

    let mut renderer =
        HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(RenderLevel::Standard)).unwrap();
    let mut frame = spot_shadow_scene::frame(true);
    let spot = frame.spot_lights[0];
    let mut point = point_shadow_scene::frame(false).point_lights[0];
    point.intensity = 0.00001;
    frame.point_lights.push(point);
    for index in 0..4 {
        frame.spot_lights.push(phi_render::SpotLightDesc {
            position: frame.camera_3d.position + Vec3::Y * index as f32 * 0.1,
            intensity: 0.00001,
            ..spot
        });
    }
    frame.graphics.shadow_quality = ShadowQuality::Off;
    let lit = renderer.render_to_rgba8(&frame, None).unwrap();
    frame.graphics.shadow_quality = ShadowQuality::High;
    let far = renderer.render_to_rgba8(&frame, None).unwrap();
    assert!(darkened_pixels(&lit, &far) < 10);

    frame.camera_3d.position = Vec3::new(-5.5, 5.0, 6.0);
    frame.graphics.shadow_quality = ShadowQuality::Off;
    let lit = renderer.render_to_rgba8(&frame, None).unwrap();
    frame.graphics.shadow_quality = ShadowQuality::High;
    let near = renderer.render_to_rgba8(&frame, None).unwrap();
    assert!(darkened_pixels(&lit, &near) > 100);
}
