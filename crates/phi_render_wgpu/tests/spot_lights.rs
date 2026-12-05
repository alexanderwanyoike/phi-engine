use image::RgbaImage;
use phi_render::RenderLevel;
use phi_render_wgpu::HeadlessRenderer;

#[path = "support/spot_scene.rs"]
mod spot_scene;

const SIDE: u32 = 256;

fn capture(renderer: &mut HeadlessRenderer, range: f32) -> RgbaImage {
    let pixels = renderer
        .render_to_rgba8(&spot_scene::frame(range), None)
        .unwrap();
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
        let sample = |image: &RgbaImage, dx| u16::from(image.get_pixel(SIDE / 2 + dx, SIDE / 2)[0]);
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

#[test]
fn a_mesh_receives_both_point_and_spot_lights() {
    use phi_core::{Color, Vec3};
    use phi_render::PointLightDesc;
    let mut frame = spot_scene::frame(6.0);
    let spot = frame.spot_lights[0];
    frame.point_lights.push(PointLightDesc {
        position: Vec3::new(2.0, 3.0, 0.0),
        color: Color::rgb(1.0, 0.0, 0.0),
        intensity: 12.0,
        radius: 6.0,
    });
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(SIDE, SIDE, Some(level)).unwrap();
        let mixed = renderer.render_to_rgba8(&frame, None).unwrap();
        frame.spot_lights.clear();
        let point = renderer.render_to_rgba8(&frame, None).unwrap();
        let mut spot_only = frame.clone();
        spot_only.point_lights.clear();
        spot_only.spot_lights.push(spot);
        let spot_image = renderer.render_to_rgba8(&spot_only, None).unwrap();
        assert!(
            mixed != point && mixed != spot_image,
            "{level:?}: both lights must contribute"
        );
        frame.spot_lights.push(spot);
    }
}
