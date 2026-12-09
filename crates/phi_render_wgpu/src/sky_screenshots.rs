use super::{compare, screenshot_gpu, CpuRenderer, HeadlessRenderer, HEIGHT, WIDTH};
use phi_render::{Msaa, RenderLevel};

#[path = "../tests/support/sky_light_scene.rs"]
mod sky_light_scene;

#[test]
fn rough_to_smooth_spheres_match_reference_images_at_each_level() {
    let mut frame = sky_light_scene::frame();
    frame.graphics.msaa = Msaa::Off;
    let mut failures = Vec::new();
    let mut basic = CpuRenderer::new(WIDTH, HEIGHT).unwrap();
    for (intensity, name) in [(0.0, "sky-off"), (1.0, "sky-on")] {
        frame.environment.sky_light_intensity = intensity;
        basic.render(&frame, None).unwrap();
        compare("basic", name, basic.rgba().to_vec(), &mut failures);
    }
    if let Some(gpu) = screenshot_gpu() {
        for (name, level) in [
            ("full", RenderLevel::Full),
            ("standard", RenderLevel::Standard),
        ] {
            let mut renderer =
                HeadlessRenderer::new_with_adapter(WIDTH, HEIGHT, Some(level), &gpu).unwrap();
            for (intensity, reference) in [(0.0, "sky-off"), (1.0, "sky-on")] {
                frame.environment.sky_light_intensity = intensity;
                for fxaa in [false, true] {
                    if !fxaa && !renderer.caps().msaa4_available {
                        continue;
                    }
                    frame.graphics.fxaa = fxaa;
                    let pixels = renderer.render_to_rgba8(&frame, None).unwrap();
                    let reference = if fxaa {
                        format!("{reference}-fxaa")
                    } else {
                        reference.to_owned()
                    };
                    compare(name, &reference, pixels, &mut failures);
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
