//! Headless pictures of a text that is too large for glyph images at its size, at each place
//! where the interface draws.

use phi_core::Vec2;
use phi_render::RenderLevel;
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::PostProcessSettings;
use phi_ui::{ElementProps, LayerProps, TextProps, TextSize, UiViewport};

#[path = "support/ui_layer_scene.rs"]
mod ui_layer_scene;

use ui_layer_scene::{app, panel, rect, render, text, HEIGHT, WHITE, WIDTH};

/// The side of the largest texture of the renderer that `render` makes on this level.
fn largest_texture(level: RenderLevel) -> f32 {
    let renderer =
        HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).expect("headless renderer");
    renderer.caps().limits.max_texture_dimension_2d as f32
}

/// The picture of a part of a slanted stroke of a `W` on a dark panel. The size of the text
/// follows the largest texture of the renderer, so that its line is always taller than a
/// quarter of that texture and its glyph images are smaller than the text.
fn slanted_stroke(level: RenderLevel, largest: f32, bloom: bool, emissive: f32) -> Vec<u8> {
    let viewport = UiViewport::new(WIDTH, HEIGHT, largest / 800.0);
    let layer = ElementProps::Layer(LayerProps {
        // The edge of the stroke is 76 UI units from here, and 150 pixels from the left side.
        offset: Vec2::new(150.0 / viewport.scale() - 76.0, -198.0),
        bloom,
        ..LayerProps::default()
    });
    let ElementProps::Text(props) = text(WHITE) else {
        unreachable!("the shared text helper makes a text")
    };
    let large = ElementProps::Text(TextProps {
        content: "W".to_owned(),
        size: TextSize::Height(160.0),
        emissive,
        ..props
    });
    let mut app = app(vec![
        (None, layer),
        (Some(1), panel(0x202020)),
        (Some(2), large),
    ]);
    app.world.insert_resource(viewport);
    // The halo and the vignette would change each row of the picture.
    app.world.insert_resource(PostProcessSettings {
        bloom_intensity: 0.0,
        vignette: 0.0,
        ..PostProcessSettings::default()
    });
    app.tick(1.0 / 60.0);
    let height = rect(&app, 3).height;
    assert!(
        height > largest / 4.0,
        "the line is {height} pixels high, and the largest texture is {largest}"
    );
    render(&mut app, level)
}

#[test]
fn a_large_text_has_a_smooth_edge_in_normal_layers_bloom_layers_and_with_an_emissive_value() {
    let mut steps = Vec::new();
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let largest = largest_texture(level);
        for (bloom, emissive) in [(false, 1.0), (true, 1.0), (true, 0.5)] {
            let picture = slanted_stroke(level, largest, bloom, emissive);
            let rows: Vec<_> = picture.chunks_exact(WIDTH as usize * 4).collect();
            let same = rows.windows(2).filter(|pair| pair[0] == pair[1]).count();
            if same > HEIGHT as usize / 20 {
                steps.push((level, bloom, emissive, same));
            }
        }
    }
    assert!(
        steps.is_empty(),
        "many of the {HEIGHT} rows are the same as the row above them (level, bloom, emissive, \
         rows): {steps:?}"
    );
}
