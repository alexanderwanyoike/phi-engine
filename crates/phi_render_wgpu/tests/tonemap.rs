use image::RgbaImage;
use phi_render::RenderLevel;
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::Tonemap;

#[path = "support/tonemap_scene.rs"]
mod tonemap_scene;

const WIDTH: u32 = 256;
const HEIGHT: u32 = 144;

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
                    .render_to_rgba8(&tonemap_scene::color_scene(tonemap, bloom), None)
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
