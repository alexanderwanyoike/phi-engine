use phi_render::{AmbientOcclusion, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;

#[path = "support/ao_scene.rs"]
mod ao_scene;

const WIDTH: u32 = 256;
const HEIGHT: u32 = 144;

#[test]
fn full_darkens_contacts_and_each_quality_changes_the_image() {
    let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(RenderLevel::Full))
        .expect("Full renderer");
    if renderer.caps().limits.max_storage_textures_per_shader_stage < 5 {
        return;
    }
    let mut frame = ao_scene::frame();
    assert_eq!(frame.graphics.ambient_occlusion, AmbientOcclusion::High);
    let high = renderer.render_to_rgba8(&frame, None).unwrap();
    frame.graphics.ambient_occlusion = AmbientOcclusion::Off;
    let off = renderer.render_to_rgba8(&frame, None).unwrap();
    let darker = off
        .as_chunks::<4>()
        .0
        .iter()
        .zip(high.as_chunks::<4>().0)
        .filter(|(a, b)| a[0].saturating_sub(b[0]) > 8)
        .count();
    assert!(darker > 100, "only {darker} darker pixels");
    let mut images = vec![off.clone(), high];
    for quality in [
        AmbientOcclusion::Low,
        AmbientOcclusion::Medium,
        AmbientOcclusion::Ultra,
    ] {
        frame.graphics.ambient_occlusion = quality;
        let image = renderer.render_to_rgba8(&frame, None).unwrap();
        assert!(
            !images.contains(&image),
            "{quality:?} must change the image"
        );
        images.push(image);
    }
    frame.graphics.ambient_occlusion = AmbientOcclusion::Off;
    assert_eq!(off, renderer.render_to_rgba8(&frame, None).unwrap());
    assert_eq!(renderer.frame_stats().pipelines_made_during_play, 0);
}

#[test]
fn lower_levels_ignore_screen_space_ao() {
    let mut frame = ao_scene::frame();
    let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(RenderLevel::Standard))
        .expect("Standard renderer");
    let standard = renderer.render_to_rgba8(&frame, None).unwrap();
    let mut basic = phi_render_cpu::CpuRenderer::new(WIDTH, HEIGHT).unwrap();
    basic.render(&frame, None).unwrap();
    let pixels = basic.rgba().to_vec();
    frame.graphics.ambient_occlusion = AmbientOcclusion::Off;
    assert_eq!(standard, renderer.render_to_rgba8(&frame, None).unwrap());
    basic.render(&frame, None).unwrap();
    assert_eq!(pixels, basic.rgba());
}
