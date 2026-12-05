use image::RgbaImage;
use phi_core::{Color, Transform2D, World};
use phi_render::{FrameDesc, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::{Camera2D, PostProcessSettings, Shape2D, Sprite2D, Tonemap};

const WIDTH: u32 = 256;
const HEIGHT: u32 = 144;

fn color_scene(tonemap: Tonemap, bloom_enabled: bool) -> FrameDesc {
    let mut world = World::new();
    world.insert_resource(Camera2D {
        half_height: 4.0,
        clear_color: Color::rgb(0.08, 0.09, 0.1),
        ..Default::default()
    });
    world.insert_resource(PostProcessSettings {
        tonemap,
        bloom_enabled,
        exposure: 1.0,
        saturation: 1.0,
        contrast: 1.0,
        vibrance: 0.0,
        ..Default::default()
    });
    for (x, y, color, energy) in [
        (-3.5, 1.5, Color::rgb(1.0, 0.12, 0.05), 3.5),
        (0.0, 1.5, Color::rgb(0.05, 1.0, 0.4), 3.0),
        (3.5, 1.5, Color::rgb(0.1, 0.3, 1.0), 4.0),
        (-3.5, -1.5, Color::rgb(0.1, 0.1, 0.1), 1.0),
        (0.0, -1.5, Color::rgb(0.5, 0.5, 0.5), 1.0),
        (3.5, -1.5, Color::WHITE, 2.0),
    ] {
        let sprite = world.spawn();
        world.insert_component(sprite, Transform2D::from_xy(x, y).with_scale(2.4, 2.4));
        world.insert_component(sprite, Sprite2D::neon(color, energy, Shape2D::Quad));
    }
    FrameDesc::extract(&world)
}

#[test]
fn each_tonemap_gives_its_own_image_on_full_and_standard() {
    let mut results = Vec::new();
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        assert_eq!(renderer.caps().level, level);
        for bloom in [false, true] {
            let mut pictures = Vec::new();
            for (name, tonemap) in [
                ("aces", Tonemap::Aces),
                ("pbr-neutral", Tonemap::PbrNeutral),
                ("tony", Tonemap::TonyMcMapface),
            ] {
                let pixels = renderer
                    .render_to_rgba8(&color_scene(tonemap, bloom), None)
                    .unwrap();
                if let Some(dir) = std::env::var_os("PHI_TONEMAP_SCREENSHOT_DIR") {
                    let dir = std::path::PathBuf::from(dir);
                    std::fs::create_dir_all(&dir).unwrap();
                    RgbaImage::from_raw(WIDTH, HEIGHT, pixels.clone())
                        .unwrap()
                        .save(dir.join(format!("{level:?}-{bloom}-{name}.png")))
                        .unwrap();
                }
                pictures.push(pixels);
            }
            results.push((level, bloom, pictures));
        }
    }
    for (level, bloom, pictures) in results {
        assert!(
            pictures[0] != pictures[1],
            "{level:?}, bloom {bloom}: ACES and PBR Neutral"
        );
        assert!(
            pictures[0] != pictures[2],
            "{level:?}, bloom {bloom}: ACES and TonyMcMapface"
        );
        assert!(
            pictures[1] != pictures[2],
            "{level:?}, bloom {bloom}: PBR Neutral and TonyMcMapface"
        );
    }
}
