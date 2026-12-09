use std::path::Path;

use image::RgbaImage;
use phi_core::{Mat4, Vec3};
use phi_render::{FrameDesc, RenderLevel, ShadowQuality};
use phi_render_wgpu::HeadlessRenderer;
#[path = "support/cascade_scene.rs"]
mod cascade_scene;

const WIDTH: u32 = 720;
const HEIGHT: u32 = 432;
const ASPECT: f32 = WIDTH as f32 / HEIGHT as f32;

fn red_at(pixels: &[u8], frame: &FrameDesc, position: Vec3) -> u8 {
    let camera = frame.camera_3d;
    let clip_from_world = Mat4::perspective_rh(
        camera.fov_y_degrees.to_radians(),
        ASPECT,
        camera.near,
        camera.far,
    ) * Mat4::look_at_rh(camera.position, camera.target, camera.up);
    let clip = clip_from_world.project_point3(position);
    let x = ((0.5 + 0.5 * clip.x) * WIDTH as f32) as usize;
    let y = ((0.5 - 0.5 * clip.y) * HEIGHT as f32) as usize;
    assert!(x < WIDTH as usize && y < HEIGHT as usize, "{position:?}");
    pixels[4 * (y * WIDTH as usize + x)]
}

#[test]
fn full_and_standard_draw_sharp_near_shadows_and_stop_at_the_far_bound() {
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let mut frame = cascade_scene::frame();
        frame.graphics.shadow_quality = ShadowQuality::Off;
        let lit = renderer.render_to_rgba8(&frame, None).unwrap();
        frame.graphics.shadow_quality = ShadowQuality::High;
        let shadows = renderer.render_to_rgba8(&frame, None).unwrap();

        let darkening =
            |p| i16::from(red_at(&lit, &frame, p)) - i16::from(red_at(&shadows, &frame, p));
        assert!(
            darkening(Vec3::new(3.0, 0.0, -3.8)) > 110,
            "{level:?} inside near shadow edge"
        );
        assert!(
            darkening(Vec3::new(3.0, 0.0, -4.2)).abs() < 15,
            "{level:?} outside near shadow edge"
        );
        assert!(
            darkening(Vec3::new(3.0, 0.0, -121.0)) > 25,
            "{level:?} far shadow"
        );
        assert!(
            darkening(Vec3::new(3.0, 0.0, -160.0)).abs() < 3,
            "{level:?} beyond 150"
        );

        if let Some(dir) = std::env::var_os("PHI_CASCADE_SCREENSHOT_DIR") {
            let dir = Path::new(&dir);
            let save = |name, pixels| {
                RgbaImage::from_raw(WIDTH, HEIGHT, pixels)
                    .unwrap()
                    .save(dir.join(format!("{level:?}-{name}.png")))
                    .unwrap();
            };
            save("pillars", shadows);
            frame.camera_3d.position.x += 0.002;
            frame.camera_3d.target.x += 0.002;
            save("moved", renderer.render_to_rgba8(&frame, None).unwrap());
        }
    }
}
