//! Headless pictures of a text that is too large for glyph images at its size, at each place
//! where the interface draws.

use phi_core::Vec2;
use phi_render::RenderLevel;
use phi_scene::PostProcessSettings;
use phi_ui::{ElementProps, LayerProps, TextProps, TextSize, UiViewport};

#[path = "support/ui_layer_scene.rs"]
mod ui_layer_scene;

use ui_layer_scene::{app, panel, rect, render, text, HEIGHT, WHITE, WIDTH};

/// The picture of a part of a slanted stroke of a `W` on a dark panel, with capitals 2400 pixels
/// high. A line of this size is taller than a quarter of the largest texture of a device.
fn slanted_stroke(level: RenderLevel, bloom: bool, emissive: f32) -> Vec<u8> {
    let layer = ElementProps::Layer(LayerProps {
        offset: Vec2::new(-66.0, -198.0),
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
    app.world
        .insert_resource(UiViewport::new(WIDTH, HEIGHT, 20.0));
    // The halo and the vignette would change each row of the picture.
    app.world.insert_resource(PostProcessSettings {
        bloom_intensity: 0.0,
        vignette: 0.0,
        ..PostProcessSettings::default()
    });
    app.tick(1.0 / 60.0);
    let height = rect(&app, 3).height;
    assert!(height > 4096.0, "the line is {height} pixels high");
    render(&mut app, level)
}

#[test]
fn a_large_text_has_a_smooth_edge_in_normal_layers_bloom_layers_and_with_an_emissive_value() {
    let mut steps = Vec::new();
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        for (bloom, emissive) in [(false, 1.0), (true, 1.0), (true, 0.5)] {
            let picture = slanted_stroke(level, bloom, emissive);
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
