use std::time::Duration;

use image::{codecs::png::PngEncoder, ExtendedColorType, ImageEncoder};
use phi_asset::{AssetPath, AssetServer, MemoryReader};
use phi_core::{App, Color, Transform3D, Vec3};
use phi_render::{map_tone, FrameDesc, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::{
    Camera2D, CameraClear, Image, PostProcessSettings, RenderTextureSize, RenderTextures,
    ScenePlugin, TextureCamera3D, TextureLink, Tonemap,
};
use phi_ui::{
    DrawLayer, ElementId, ShapeKind, UiColor, UiDrawList, UiGraphic, UiImage, UiRect, UiShape,
};

const SIZE: u32 = 64;
const FILE_COLOR: [u8; 4] = [128, 64, 192, 255];
const PATH: &str = "assets/panel.png";
const VIEW_COLOR: Color = Color::rgb(0.2, 0.5, 0.8);

fn shape(rect: UiRect, color: UiColor) -> UiGraphic {
    UiShape {
        kind: ShapeKind::Rect,
        rect,
        color,
        corner_radius: 0.0,
    }
    .into()
}

fn image(source: TextureLink, rect: UiRect, tint: UiColor) -> UiGraphic {
    UiGraphic::Image(UiImage { source, rect, tint })
}

fn frame() -> FrameDesc {
    frame_with_file_color(FILE_COLOR)
}

fn frame_with_file_color(file_color: [u8; 4]) -> FrameDesc {
    let mut png = Vec::new();
    PngEncoder::new(&mut png)
        .write_image(&file_color, 1, 1, ExtendedColorType::Rgba8)
        .unwrap();
    let reader = MemoryReader::default();
    reader.insert(PATH, png).unwrap();
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader))
        .add_plugin(ScenePlugin);
    let path = AssetPath::new(PATH).unwrap();
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    let handle = server.load::<Image>(PATH).unwrap();
    server.wait_ready(&[path], Duration::from_secs(2)).unwrap();
    let textures =
        RenderTextures::new([("view".to_owned(), RenderTextureSize::Scale(0.5))].into()).unwrap();
    let target = textures.get("view").unwrap().0;
    app.world.insert_resource(textures);
    app.world.insert_resource(Camera2D {
        clear: phi_scene::CameraClear::Color(Color::BLACK),
        ..Default::default()
    });
    app.world.insert_resource(PostProcessSettings {
        bloom_enabled: false,
        exposure: 1.5,
        saturation: 0.25,
        contrast: 1.4,
        vibrance: 0.3,
        vignette: 0.1,
        tonemap: Tonemap::Aces,
        ..Default::default()
    });
    let camera = app.world.spawn();
    app.world
        .insert_component(camera, Transform3D::from_xyz(0.0, 0.0, 4.0));
    app.world.insert_component(
        camera,
        TextureCamera3D {
            clear: CameraClear::Color(VIEW_COLOR),
            ..TextureCamera3D::new(target)
        },
    );
    app.world.insert_resource(UiDrawList {
        layers: vec![DrawLayer {
            layer: ElementId(1),
            order: 0,
            bloom: false,
            graphics: vec![
                shape(UiRect::new(0.0, 0.0, 32.0, 32.0), UiColor::hex(0xFF0000)),
                image(
                    TextureLink::Image(handle),
                    UiRect::new(0.0, 0.0, 32.0, 32.0),
                    UiColor::hex(0xFFFFFF),
                ),
                image(
                    TextureLink::Render(target),
                    UiRect::new(32.0, 0.0, 32.0, 32.0),
                    UiColor::from([0.5, 1.0, 1.0, 1.0]),
                ),
                shape(UiRect::new(0.0, 0.0, 8.0, 8.0), UiColor::hex(0x00FF00)),
            ],
            texts: Vec::new(),
        }],
    });
    FrameDesc::extract(&app.world)
}

fn pixel(rgba: &[u8], width: u32, x: u32, y: u32) -> [u8; 4] {
    let index = ((y * width + x) * 4) as usize;
    rgba[index..index + 4].try_into().unwrap()
}

fn srgb(value: f32) -> u8 {
    let value = value.clamp(0.0, 1.0);
    let channel = if value <= 0.0031308 {
        value * 12.92
    } else {
        1.055 * value.powf(1.0 / 2.4) - 0.055
    };
    (channel * 255.0).round() as u8
}

fn target_color(view: Color, frame: &FrameDesc) -> [u8; 4] {
    let tint = Vec3::from(Color::from_srgba(0.5, 1.0, 1.0, 1.0).to_rgb_array());
    let rgb = map_tone(
        Vec3::from(view.to_rgb_array()) * frame.post.exposure,
        frame.post.tonemap,
    ) * tint;
    [srgb(rgb.x), srgb(rgb.y), srgb(rgb.z), 255]
}

fn close(actual: [u8; 4], expected: [u8; 4]) {
    for (a, e) in actual.into_iter().zip(expected) {
        assert!(a.abs_diff(e) <= 3, "{actual:?} differs from {expected:?}");
    }
}

#[test]
fn gpu_interface_images_keep_file_colour_and_tone_map_the_render_texture_once() {
    let frame = frame();
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(SIZE, SIZE, Some(level)).unwrap();
        assert_eq!(renderer.caps().level, level);
        let rgba = renderer.render_to_rgba8(&frame, None).unwrap();
        close(pixel(&rgba, SIZE, 16, 16), FILE_COLOR);
        close(pixel(&rgba, SIZE, 48, 16), target_color(VIEW_COLOR, &frame));
        close(pixel(&rgba, SIZE, 4, 4), [0, 255, 0, 255]);

        let mut changed = frame.clone();
        let phi_render::ViewCamera::ThreeD(ref mut view) = changed.views[0].camera else {
            panic!("expected 3D camera");
        };
        let color = Color::rgb(0.8, 0.25, 0.1);
        view.clear = CameraClear::Color(color);
        renderer.resize(96, 96).unwrap();
        let rgba = renderer.render_to_rgba8(&changed, None).unwrap();
        close(pixel(&rgba, 96, 48, 16), target_color(color, &changed));
        close(pixel(&rgba, 96, 16, 16), FILE_COLOR);
    }
}

#[test]
fn basic_interface_draws_image_files_and_uses_the_tint_for_render_textures() {
    let frame = frame();
    let mut renderer = phi_render_cpu::CpuRenderer::new(SIZE, SIZE).unwrap();
    renderer.render(&frame, None).unwrap();
    close(pixel(renderer.rgba(), SIZE, 16, 16), FILE_COLOR);
    close(pixel(renderer.rgba(), SIZE, 48, 16), [128, 255, 255, 255]);
    close(pixel(renderer.rgba(), SIZE, 4, 4), [0, 255, 0, 255]);
}

#[test]
fn image_file_alpha_and_tint_alpha_both_affect_the_interface_blend() {
    let mut frame = frame_with_file_color([128, 64, 192, 128]);
    let graphics = &mut frame.ui.draw_list.layers[0].graphics;
    graphics[0] = shape(UiRect::new(0.0, 0.0, 32.0, 32.0), UiColor::hex(0));
    let UiGraphic::Image(ref mut image) = graphics[1] else {
        panic!("expected image");
    };
    image.tint = UiColor::from([1.0, 1.0, 1.0, 0.5]);
    let opacity = 128.0 / 255.0 * 0.5;
    let color = Color::from_srgba(128.0 / 255.0, 64.0 / 255.0, 192.0 / 255.0, 1.0);
    let expected = [
        srgb(color.r * opacity),
        srgb(color.g * opacity),
        srgb(color.b * opacity),
        255,
    ];
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(SIZE, SIZE, Some(level)).unwrap();
        let rgba = renderer.render_to_rgba8(&frame, None).unwrap();
        close(pixel(&rgba, SIZE, 16, 16), expected);
    }
    let mut basic = phi_render_cpu::CpuRenderer::new(SIZE, SIZE).unwrap();
    basic.render(&frame, None).unwrap();
    // Basic blends interface colours in its 8-bit picture, as it does for text and shapes.
    close(
        pixel(basic.rgba(), SIZE, 16, 16),
        [
            (128.0 * opacity).round() as u8,
            (64.0 * opacity).round() as u8,
            (192.0 * opacity).round() as u8,
            255,
        ],
    );
}

/// The Full scene is linear colour, and its post pass applies the exposure and the tone map.
#[test]
fn a_render_texture_in_a_bloom_layer_on_full_gets_the_tone_map_once() {
    let mut frame = frame();
    frame.post = PostProcessSettings {
        bloom_enabled: false,
        saturation: 1.0,
        contrast: 1.0,
        vibrance: 0.0,
        vignette: 0.0,
        ..frame.post
    };
    let UiGraphic::Image(ref mut view) = frame.ui.draw_list.layers[0].graphics[2] else {
        panic!("expected the render texture image");
    };
    view.tint = UiColor::hex(0xFFFFFF);
    let mut renderer =
        HeadlessRenderer::new_with_level(SIZE, SIZE, Some(RenderLevel::Full)).unwrap();
    let normal = pixel(
        &renderer.render_to_rgba8(&frame, None).unwrap(),
        SIZE,
        48,
        16,
    );
    frame.ui.draw_list.layers[0].bloom = true;
    let bloom = pixel(
        &renderer.render_to_rgba8(&frame, None).unwrap(),
        SIZE,
        48,
        16,
    );
    for (got, want) in bloom.into_iter().zip(normal) {
        assert!(
            got.abs_diff(want) <= 2,
            "the render texture is {bloom:?} in a bloom layer and {normal:?} in a normal layer"
        );
    }
}
