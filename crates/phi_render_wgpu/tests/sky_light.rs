use phi_core::Color;
use phi_render::RenderLevel;
use phi_render_wgpu::HeadlessRenderer;

#[path = "support/sky_light_scene.rs"]
mod sky_light_scene;

const WIDTH: u32 = 256;
const HEIGHT: u32 = 144;

#[test]
fn sky_light_illuminates_spheres_and_updates_when_colors_or_rotation_change() {
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let mut frame = sky_light_scene::frame();
        let off = renderer.render_to_rgba8(&frame, None).unwrap();
        frame.environment.sky_light_intensity = 1.0;
        let on = renderer.render_to_rgba8(&frame, None).unwrap();
        let sphere_pixels = |image: &[u8]| {
            let mut pixels = Vec::new();
            for y in 66..78 {
                for x in 122..134 {
                    let index = ((y * WIDTH + x) * 4) as usize;
                    pixels.extend_from_slice(&image[index..index + 3]);
                }
            }
            pixels
        };
        let sum = |image: &[u8]| {
            sphere_pixels(image)
                .iter()
                .map(|&p| u64::from(p))
                .sum::<u64>()
        };
        assert!(
            sum(&on) > sum(&off) + 5000,
            "{level:?} sky did not illuminate the sphere"
        );
        // The narrow reflected horizon band is sharper on the smooth sphere at the right.
        let blue_band = |x: u32| {
            (x - 2..=x + 2)
                .map(|x| {
                    let top = ((69 * WIDTH + x) * 4 + 2) as usize;
                    let bottom = ((75 * WIDTH + x) * 4 + 2) as usize;
                    u32::from(on[top].abs_diff(on[bottom]))
                })
                .sum::<u32>()
        };
        assert!(
            blue_band(209) > blue_band(47) * 3 / 2,
            "{level:?} roughness"
        );
        assert_eq!(on, renderer.render_to_rgba8(&frame, None).unwrap());
        frame.environment.sky_light_rotation = 1.0;
        let rotated = renderer.render_to_rgba8(&frame, None).unwrap();
        assert_ne!(
            sphere_pixels(&on),
            sphere_pixels(&rotated),
            "{level:?} rotation"
        );
        frame.environment.sky_zenith = Color::rgb(1.2, 0.02, 0.03);
        frame.environment.sky_horizon = Color::rgb(0.05, 0.8, 0.2);
        frame.environment.sky_horizon_glow = Color::BLACK;
        let recolored = renderer.render_to_rgba8(&frame, None).unwrap();
        assert_ne!(
            sphere_pixels(&rotated),
            sphere_pixels(&recolored),
            "{level:?} color update"
        );
        frame.environment.sky_light_intensity = 0.0;
        let disabled = renderer.render_to_rgba8(&frame, None).unwrap();
        assert_eq!(
            sphere_pixels(&off),
            sphere_pixels(&disabled),
            "{level:?} ambient restoration"
        );
        assert_eq!(renderer.frame_stats().pipelines_made_during_play, 0);
    }
}

#[test]
fn basic_keeps_its_ambient_light_when_sky_light_is_enabled() {
    let mut renderer = phi_render_cpu::CpuRenderer::new(WIDTH, HEIGHT).unwrap();
    let mut frame = sky_light_scene::frame();
    renderer.render(&frame, None).unwrap();
    let before = renderer.rgba().to_vec();
    frame.environment.sky_light_intensity = 1.0;
    frame.environment.sky_light_rotation = 1.0;
    renderer.render(&frame, None).unwrap();
    assert_eq!(renderer.rgba(), before);
}

#[test]
fn procedural_sky_light_also_illuminates_matte_dielectrics() {
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let mut frame = sky_light_scene::frame();
        for mesh in &mut frame.meshes {
            mesh.material.metallic = 0.0;
            mesh.material.roughness = 1.0;
        }
        let off = renderer.render_to_rgba8(&frame, None).unwrap();
        frame.environment.sky_light_intensity = 1.0;
        let on = renderer.render_to_rgba8(&frame, None).unwrap();
        let center = ((HEIGHT / 2 * WIDTH + WIDTH / 2) * 4) as usize;
        assert!(on[center] > off[center] + 20, "{level:?} matte sphere");
    }
}
