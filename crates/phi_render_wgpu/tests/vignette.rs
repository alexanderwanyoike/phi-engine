use std::path::Path;

use image::RgbaImage;
use phi_core::World;
use phi_render::{FrameDesc, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::{load_scene_from_file, PostProcessSettings};

const WIDTH: u32 = 256;
const HEIGHT: u32 = 144;

fn frames() -> (FrameDesc, FrameDesc) {
    let mut world = World::new();
    load_scene_from_file(
        &mut world,
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/vignette-off.scene.json"),
    )
    .unwrap();
    let off = FrameDesc::extract(&world);

    world.insert_resource(PostProcessSettings {
        bloom_enabled: false,
        exposure: 1.0,
        saturation: 1.0,
        vibrance: 0.0,
        contrast: 1.0,
        ..Default::default()
    });
    (FrameDesc::extract(&world), off)
}

fn check_picture(level: RenderLevel, default: RgbaImage, off: RgbaImage) {
    let center = |image: &RgbaImage| u16::from(image.get_pixel(WIDTH / 2, HEIGHT / 2)[0]);
    let corner = |image: &RgbaImage| u16::from(image.get_pixel(5, 5)[0]);
    if let Some(dir) = std::env::var_os("PHI_VIGNETTE_SCREENSHOT_DIR") {
        let dir = std::path::PathBuf::from(dir);
        std::fs::create_dir_all(&dir).unwrap();
        default
            .save(dir.join(format!("{level:?}-default.png")))
            .unwrap();
        off.save(dir.join(format!("{level:?}-off.png"))).unwrap();
    }
    assert!(
        center(&default) > corner(&default) + 10,
        "{level:?}: default edges are darker"
    );
    assert!(
        center(&off).abs_diff(corner(&off)) <= 1,
        "{level:?}: off must not darken the edges"
    );
}

#[test]
fn zero_vignette_removes_dark_edges_on_both_gpu_levels() {
    let (default, off) = frames();
    let mut pictures = Vec::new();
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        assert_eq!(renderer.caps().level, level);
        let before = renderer.render_to_rgba8(&default, None).unwrap();
        let after = renderer.render_to_rgba8(&off, None).unwrap();
        pictures.push((level, before, after));
    }
    for (level, before, after) in pictures {
        check_picture(
            level,
            RgbaImage::from_raw(WIDTH, HEIGHT, before).unwrap(),
            RgbaImage::from_raw(WIDTH, HEIGHT, after).unwrap(),
        );
    }
}

#[test]
fn basic_draws_the_scene_with_or_without_the_vignette() {
    let (default, off) = frames();
    let mut renderer = phi_render_cpu::CpuRenderer::new(WIDTH, HEIGHT).unwrap();
    renderer.render(&default, None).unwrap();
    let before = RgbaImage::from_raw(WIDTH, HEIGHT, renderer.rgba().to_vec()).unwrap();
    renderer.render(&off, None).unwrap();
    let after = RgbaImage::from_raw(WIDTH, HEIGHT, renderer.rgba().to_vec()).unwrap();
    check_picture(RenderLevel::Basic, before, after);
}
