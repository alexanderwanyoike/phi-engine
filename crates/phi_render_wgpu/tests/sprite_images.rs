use std::time::Duration;

use image::{codecs::png::PngEncoder, ExtendedColorType, ImageEncoder};
use phi_asset::{AssetPath, AssetServer, MemoryReader};
use phi_core::{App, Color};
use phi_render::{FrameDesc, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::{
    load_scene_into_world, Camera2D, ImageFilter, ImageRegion, PostProcessSettings, SceneDocument,
    ScenePlugin,
};

const SIZE: u32 = 64;
const PATH: &str = "assets/images/sheet.png";

fn frame() -> FrameDesc {
    frame_from_sheet(2, &[255, 0, 0, 255, 0, 255, 0, 255])
}

fn frame_from_sheet(width: u32, pixels: &[u8]) -> FrameDesc {
    let mut png = Vec::new();
    PngEncoder::new(&mut png)
        .write_image(pixels, width, 1, ExtendedColorType::Rgba8)
        .unwrap();
    let reader = MemoryReader::default();
    reader.insert(PATH, png).unwrap();
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader))
        .add_plugin(ScenePlugin);
    let path = AssetPath::new(PATH).unwrap();
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    server.hold([path.clone()]);
    server.wait_ready(&[path], Duration::from_secs(2)).unwrap();
    let scene: SceneDocument = serde_json::from_value(serde_json::json!({
        "version": 8,
        "entities": [{
            "name": "Region",
            "transform2d": { "position": [0,0], "rotation": 0, "scale": [1,1], "z": 0 },
            "sprite2d": {
                "color": Color::WHITE, "emissive": 1.0, "shape": "quad", "visible": true,
                "image": PATH, "region": { "x": 1, "y": 0, "width": 1, "height": 1 },
                "filter": "pixelated"
            }
        }]
    }))
    .unwrap();
    load_scene_into_world(&mut app.world, &scene).unwrap();
    app.world.insert_resource(Camera2D {
        half_height: 2.0,
        clear: phi_scene::CameraClear::Color(Color::BLACK),
        ..Default::default()
    });
    app.world.insert_resource(PostProcessSettings {
        bloom_enabled: false,
        exposure: 1.0,
        saturation: 1.0,
        vibrance: 0.0,
        contrast: 1.0,
        ..Default::default()
    });
    FrameDesc::extract(&app.world)
}

#[test]
fn a_pixelated_sprite_draws_the_selected_sheet_region_on_both_gpu_levels() {
    let frame = frame();
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(SIZE, SIZE, Some(level)).unwrap();
        let rgba = renderer.render_to_rgba8(&frame, None).unwrap();
        let center = ((SIZE / 2 * SIZE + SIZE / 2) * 4) as usize;
        let pixel = &rgba[center..center + 4];
        assert!(
            pixel[1] > 180 && pixel[0] < 20 && pixel[2] < 20,
            "{level:?}: {pixel:?}"
        );
    }
}

#[test]
fn extraction_keeps_the_image_handle_region_and_filter() {
    let frame = frame();
    let sprite = &frame.sprites[0];
    let handle = sprite
        .image
        .expect("an extracted image link")
        .image_handle()
        .unwrap();
    assert!(frame.assets.images.get(handle).is_some());
    assert_eq!(
        sprite.region,
        Some(ImageRegion {
            x: 1,
            y: 0,
            width: 1,
            height: 1
        })
    );
    assert_eq!(sprite.filter, ImageFilter::Pixelated);
}

fn pixel(rgba: &[u8], x: u32, y: u32) -> &[u8] {
    let index = ((y * SIZE + x) * 4) as usize;
    &rgba[index..index + 4]
}

#[test]
fn tint_filter_and_draw_order_are_preserved_on_both_gpu_levels() {
    let selected = frame();
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(SIZE, SIZE, Some(level)).unwrap();
        let full = renderer.render_to_rgba8(&selected, None).unwrap();
        let mut tinted = selected.clone();
        tinted.sprites[0].color = Color::rgba(1.0, 0.25, 1.0, 1.0);
        let dim = renderer.render_to_rgba8(&tinted, None).unwrap();
        assert!(pixel(&dim, 32, 32)[1] < pixel(&full, 32, 32)[1]);

        let mut whole = selected.clone();
        whole.sprites[0].region = None;
        let crisp = renderer.render_to_rgba8(&whole, None).unwrap();
        assert!(pixel(&crisp, 24, 32)[0] > 180 && pixel(&crisp, 24, 32)[1] < 20);
        assert!(pixel(&crisp, 40, 32)[1] > 180 && pixel(&crisp, 40, 32)[0] < 20);
        whole.sprites[0].filter = ImageFilter::Smooth;
        let smooth = renderer.render_to_rgba8(&whole, None).unwrap();
        let mixed = pixel(&smooth, 32, 32);
        assert!(mixed[0] > 80 && mixed[1] > 80, "{level:?}: {mixed:?}");

        let mut layered = selected.clone();
        let mut shape = layered.sprites[0];
        shape.image = None;
        shape.region = None;
        shape.color = Color::rgb(0.0, 0.0, 1.0);
        layered.sprites.push(shape);
        let over = renderer.render_to_rgba8(&layered, None).unwrap();
        assert!(pixel(&over, 32, 32)[2] > 180);
        layered.sprites.reverse();
        let under = renderer.render_to_rgba8(&layered, None).unwrap();
        assert!(pixel(&under, 32, 32)[1] > 180 && pixel(&under, 32, 32)[2] < 20);
    }
}

#[test]
fn smooth_filter_samples_original_texels_at_native_size() {
    let mut frame = frame();
    frame.sprites[0].region = None;
    frame.sprites[0].filter = ImageFilter::Smooth;
    frame.sprites[0].transform.scale = phi_core::Vec2::new(1.0 / 16.0, 0.5 / 16.0);
    frame.sprites[0].transform.position.y = -0.5 / 16.0;
    let mut renderer =
        HeadlessRenderer::new_with_level(SIZE, SIZE, Some(RenderLevel::Full)).unwrap();
    let rgba = renderer.render_to_rgba8(&frame, None).unwrap();
    let left = pixel(&rgba, 31, 32);
    let right = pixel(&rgba, 32, 32);
    assert!(left[0] > 180 && left[1] < 20, "{left:?}");
    assert!(right[1] > 180 && right[0] < 20, "{right:?}");
}

#[test]
fn a_region_narrower_than_a_reduced_texel_samples_its_center() {
    let mut renderer =
        HeadlessRenderer::new_with_level(SIZE, SIZE, Some(RenderLevel::Standard)).unwrap();
    let width = renderer.caps().limits.max_texture_dimension_2d * 2;
    let mut pixels = [255, 0, 0, 255].repeat(width as usize);
    pixels[8..16].copy_from_slice(&[0, 255, 0, 255, 0, 255, 0, 255]);
    let mut frame = frame_from_sheet(width, &pixels);
    frame.sprites[0].region = Some(ImageRegion {
        x: 2,
        y: 0,
        width: 1,
        height: 1,
    });
    frame.sprites[0].filter = ImageFilter::Smooth;
    let rgba = renderer.render_to_rgba8(&frame, None).unwrap();
    let center = pixel(&rgba, 32, 32);
    assert!(
        (140..195).contains(&center[0])
            && center[1] > 200
            && center[1].saturating_sub(center[0]) > 30,
        "{center:?}"
    );
}

#[test]
fn basic_draws_the_same_sprite_sheet_region_as_full() {
    use phi_render_cpu::CpuRenderer;

    let selected = frame();
    let mut full = HeadlessRenderer::new_with_level(SIZE, SIZE, Some(RenderLevel::Full)).unwrap();
    let mut basic = CpuRenderer::new(SIZE, SIZE).unwrap();
    let gpu = full.render_to_rgba8(&selected, None).unwrap();
    basic.render(&selected, None).unwrap();
    let cpu = basic.rgba();
    let active = cpu
        .chunks_exact(4)
        .zip(gpu.chunks_exact(4))
        .filter(|(a, b)| a[1] > 20 || b[1] > 20);
    let (error, channels) = active.fold((0_u32, 0_u32), |(error, channels), (a, b)| {
        (
            error
                + a[..3]
                    .iter()
                    .zip(&b[..3])
                    .map(|(x, y)| u32::from(x.abs_diff(*y)))
                    .sum::<u32>(),
            channels + 3,
        )
    });
    assert!(
        channels > 0 && error as f32 / (channels as f32) < 15.0,
        "sprite mean RGB error: {}",
        error as f32 / channels as f32
    );

    for (x, y) in [(24, 24), (32, 32), (39, 39)] {
        let expected = pixel(&gpu, x, y);
        let actual = pixel(cpu, x, y);
        assert!(
            actual[..3]
                .iter()
                .zip(&expected[..3])
                .all(|(a, b)| a.abs_diff(*b) <= 8),
            "({x},{y}) Basic {actual:?}, Full {expected:?}"
        );
    }
}

#[test]
fn basic_samples_both_colours_and_blends_tint_in_draw_order() {
    use phi_render_cpu::CpuRenderer;

    let mut frame = frame();
    let mut basic = CpuRenderer::new(SIZE, SIZE).unwrap();
    frame.sprites[0].region = None;
    basic.render(&frame, None).unwrap();
    assert!(pixel(basic.rgba(), 24, 32)[0] > 180 && pixel(basic.rgba(), 24, 32)[1] < 20);
    assert!(pixel(basic.rgba(), 40, 32)[1] > 180 && pixel(basic.rgba(), 40, 32)[0] < 20);
    frame.sprites[0].filter = ImageFilter::Smooth;
    basic.render(&frame, None).unwrap();
    assert!(pixel(basic.rgba(), 32, 32)[0] > 80 && pixel(basic.rgba(), 32, 32)[1] > 80);

    frame.sprites[0].region = Some(ImageRegion {
        x: 1,
        y: 0,
        width: 1,
        height: 1,
    });
    frame.sprites[0].color = Color::rgba(1.0, 0.25, 1.0, 0.5);
    let mut full = HeadlessRenderer::new_with_level(SIZE, SIZE, Some(RenderLevel::Full)).unwrap();
    let gpu = full.render_to_rgba8(&frame, None).unwrap();
    basic.render(&frame, None).unwrap();
    let cpu = basic.rgba();
    let expected = pixel(&gpu, 32, 32);
    let actual = pixel(cpu, 32, 32);
    assert!(
        actual[..3]
            .iter()
            .zip(&expected[..3])
            .all(|(a, b)| a.abs_diff(*b) <= 8),
        "Basic {actual:?}, Full {expected:?}"
    );

    let mut shape = frame.sprites[0];
    shape.image = None;
    shape.region = None;
    shape.color = Color::rgb(0.0, 0.0, 1.0);
    frame.sprites.push(shape);
    basic.render(&frame, None).unwrap();
    assert!(pixel(basic.rgba(), 32, 32)[2] > 180 && pixel(basic.rgba(), 32, 32)[1] < 20);
    frame.sprites.reverse();
    basic.render(&frame, None).unwrap();
    assert!(pixel(basic.rgba(), 32, 32)[1] > 40 && pixel(basic.rgba(), 32, 32)[2] > 120);
}

#[test]
fn basic_smooth_sampling_matches_full_for_transparent_texels() {
    use phi_render_cpu::CpuRenderer;

    let mut frame = frame_from_sheet(2, &[255, 255, 255, 255, 0, 0, 0, 0]);
    frame.sprites[0].region = None;
    frame.sprites[0].filter = ImageFilter::Smooth;
    let mut full = HeadlessRenderer::new_with_level(SIZE, SIZE, Some(RenderLevel::Full)).unwrap();
    let gpu = full.render_to_rgba8(&frame, None).unwrap();
    let mut basic = CpuRenderer::new(SIZE, SIZE).unwrap();
    basic.render(&frame, None).unwrap();
    let expected = pixel(&gpu, 32, 32);
    let actual = pixel(basic.rgba(), 32, 32);
    assert!(
        actual[..3]
            .iter()
            .zip(&expected[..3])
            .all(|(a, b)| a.abs_diff(*b) <= 12),
        "Basic {actual:?}, Full {expected:?}"
    );
}

#[test]
fn basic_keeps_the_linear_precision_of_dark_emissive_images() {
    use phi_render_cpu::CpuRenderer;

    let mut frame = frame_from_sheet(2, &[6, 6, 6, 255, 6, 6, 6, 255]);
    frame.sprites[0].emissive = 50.0;
    let mut full = HeadlessRenderer::new_with_level(SIZE, SIZE, Some(RenderLevel::Full)).unwrap();
    let gpu = full.render_to_rgba8(&frame, None).unwrap();
    let mut basic = CpuRenderer::new(SIZE, SIZE).unwrap();
    basic.render(&frame, None).unwrap();
    let expected = pixel(&gpu, 32, 32);
    let actual = pixel(basic.rgba(), 32, 32);
    assert!(
        actual[..3]
            .iter()
            .zip(&expected[..3])
            .all(|(a, b)| a.abs_diff(*b) <= 12),
        "Basic {actual:?}, Full {expected:?}"
    );
}

#[test]
fn basic_rotates_a_nonuniform_image_sprite_like_full() {
    use phi_render_cpu::CpuRenderer;

    let mut frame = frame();
    frame.sprites[0].region = None;
    frame.sprites[0].transform.scale.y = 0.5;
    frame.sprites[0].transform.rotation = std::f32::consts::FRAC_PI_2;
    let mut full = HeadlessRenderer::new_with_level(SIZE, SIZE, Some(RenderLevel::Full)).unwrap();
    let gpu = full.render_to_rgba8(&frame, None).unwrap();
    let mut basic = CpuRenderer::new(SIZE, SIZE).unwrap();
    basic.render(&frame, None).unwrap();
    for (y, channel) in [(24, 1), (40, 0)] {
        let expected = pixel(&gpu, 32, y);
        let actual = pixel(basic.rgba(), 32, y);
        assert!(expected[channel] > 180 && actual[channel] > 180);
        assert!(
            actual[..3]
                .iter()
                .zip(&expected[..3])
                .all(|(a, b)| a.abs_diff(*b) <= 8),
            "Basic {actual:?}, Full {expected:?}"
        );
    }
}

#[test]
fn basic_smoothly_interpolates_unequal_dark_emissive_texels() {
    use phi_render_cpu::CpuRenderer;

    let mut frame = frame_from_sheet(2, &[0, 0, 0, 255, 13, 13, 13, 255]);
    frame.sprites[0].region = None;
    frame.sprites[0].filter = ImageFilter::Smooth;
    frame.sprites[0].emissive = 50.0;
    let mut full = HeadlessRenderer::new_with_level(SIZE, SIZE, Some(RenderLevel::Full)).unwrap();
    let gpu = full.render_to_rgba8(&frame, None).unwrap();
    let mut basic = CpuRenderer::new(SIZE, SIZE).unwrap();
    basic.render(&frame, None).unwrap();
    for x in [24, 28, 30, 32, 36, 40] {
        let expected = pixel(&gpu, x, 32);
        let actual = pixel(basic.rgba(), x, 32);
        assert!(
            actual[..3]
                .iter()
                .zip(&expected[..3])
                .all(|(a, b)| a.abs_diff(*b) <= 12),
            "x={x}: Basic {actual:?}, Full {expected:?}"
        );
    }
}
