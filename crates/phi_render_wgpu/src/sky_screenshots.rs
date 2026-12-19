use super::{compare, screenshot_gpu, CpuRenderer, HeadlessRenderer, HEIGHT, WIDTH};
use phi_render::{Msaa, RenderLevel};

#[path = "../../phi_render_cpu/tests/support/game_sky.rs"]
mod game_sky;

#[path = "../tests/support/sky_light_scene.rs"]
mod sky_light_scene;
#[path = "../tests/support/sky_view_scene.rs"]
mod sky_view_scene;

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

#[test]
fn basic_draws_the_gradient_for_a_game_sky() {
    let mut frame = sky_light_scene::frame();
    frame.graphics.msaa = Msaa::Off;
    frame.environment.sky_light_intensity = 0.0;
    game_sky::add_game_sky(&mut frame);
    let mut basic = CpuRenderer::new(WIDTH, HEIGHT).unwrap();
    basic.render(&frame, None).unwrap();
    let mut failures = Vec::new();
    compare("basic", "sky-off", basic.rgba().to_vec(), &mut failures);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn a_gradient_texture_view_that_looks_to_the_side_matches_its_references() {
    let Some(gpu) = screenshot_gpu() else {
        return;
    };
    let mut frame = sky_view_scene::frame();
    let mut failures = Vec::new();
    for (name, level) in [
        ("full", RenderLevel::Full),
        ("standard", RenderLevel::Standard),
    ] {
        let mut renderer =
            HeadlessRenderer::new_with_adapter(WIDTH, HEIGHT, Some(level), &gpu).unwrap();
        for msaa in [Msaa::X4, Msaa::Off] {
            if msaa == Msaa::X4 && !renderer.caps().msaa4_available {
                continue;
            }
            frame.graphics.msaa = msaa;
            frame.graphics.fxaa = msaa == Msaa::Off;
            let pixels = renderer.render_to_rgba8(&frame, None).unwrap();
            let reference = match msaa {
                Msaa::X4 => "sky-texture-view".to_owned(),
                Msaa::Off => "sky-texture-view-fxaa".to_owned(),
            };
            compare(name, &reference, pixels, &mut failures);
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
