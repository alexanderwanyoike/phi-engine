use std::path::Path;

use image::RgbaImage;
use phi_core::World;
use phi_render::{FrameDesc, RenderLevel, ShadowAtlasSize, ShadowQuality};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::{load_scene_into_world, SceneDocument};

const WIDTH: u32 = 320;
const HEIGHT: u32 = 192;

fn frame() -> FrameDesc {
    let mut world = World::new();
    let doc: SceneDocument = serde_json::from_str(include_str!("fixtures/sun-shadow.scn"))
        .expect("load the sun shadow scene");
    load_scene_into_world(&mut world, &doc).unwrap();
    FrameDesc::extract(&world)
}

fn darkened_pixels(lit: &[u8], shadowed: &[u8]) -> usize {
    lit.as_chunks::<4>()
        .0
        .iter()
        .zip(shadowed.as_chunks::<4>().0)
        .filter(|(a, b)| i16::from(a[0]) - i16::from(b[0]) > 20)
        .count()
}

#[test]
fn both_gpu_levels_cast_sun_shadows_and_apply_live_settings() {
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        assert_eq!(renderer.caps().level, level);
        let mut frame = frame();
        frame.graphics.shadow_quality = ShadowQuality::Off;
        let lit = renderer.render_to_rgba8(&frame, None).unwrap();

        frame.graphics.shadow_quality = ShadowQuality::High;
        let high = renderer.render_to_rgba8(&frame, None).unwrap();
        assert!(darkened_pixels(&lit, &high) > 100, "{level:?} soft shadow");

        frame.graphics.shadow_quality = ShadowQuality::Low;
        let low = renderer.render_to_rgba8(&frame, None).unwrap();
        assert!(darkened_pixels(&lit, &low) > 100, "{level:?} low shadow");
        assert!(high != low, "{level:?} changes filter");

        frame.graphics.shadow_atlas_size = ShadowAtlasSize::try_from(256).unwrap();
        let small = renderer.render_to_rgba8(&frame, None).unwrap();
        let small_shadow_pixels = darkened_pixels(&lit, &small);
        assert!(
            small_shadow_pixels > 50,
            "{level:?} smaller map shadow has {small_shadow_pixels} pixels"
        );
        assert!(small != low, "{level:?} changes atlas size");

        if let Some(dir) = std::env::var_os("PHI_SUN_SHADOW_SCREENSHOT_DIR") {
            RgbaImage::from_raw(WIDTH, HEIGHT, high)
                .unwrap()
                .save(Path::new(&dir).join(format!("{level:?}.png")))
                .unwrap();
        }
    }
}

#[test]
fn basic_draws_the_scene_with_the_same_picture_for_each_quality() {
    let mut frame = frame();
    let mut renderer = phi_render_cpu::CpuRenderer::new(WIDTH, HEIGHT).unwrap();
    renderer.render(&frame, None).unwrap();
    let high = renderer.rgba().to_vec();

    frame.graphics.shadow_quality = ShadowQuality::Off;
    renderer.render(&frame, None).unwrap();

    assert!(high == renderer.rgba());
    assert!(high.as_chunks::<4>().0.iter().any(|pixel| pixel[0] > 100));
}
