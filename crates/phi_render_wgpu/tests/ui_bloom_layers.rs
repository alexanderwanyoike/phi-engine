//! Headless pictures of interface layers with and without bloom, on Full, Standard and Basic.

use phi_core::{App, Vec2};
use phi_render::RenderLevel;
use phi_ui::{ElementProps, LayerProps};

#[path = "support/ui_layer_scene.rs"]
mod ui_layer_scene;

use ui_layer_scene::{app, rect, render, text, WHITE, WIDTH};

/// A layer 40 UI units from the top left corner, with a white "HH" at title size.
fn text_app(bloom: bool) -> App {
    let layer = LayerProps {
        offset: Vec2::new(40.0, 40.0),
        bloom,
        ..LayerProps::default()
    };
    app(vec![
        (None, ElementProps::Layer(layer)),
        (Some(1), text(WHITE)),
    ])
}

/// The brightest green value of the picture with the bloom layer, at the pixels near the text
/// where the same text in a layer without bloom draws nothing, so outside its glyphs.
fn halo(level: RenderLevel) -> u8 {
    let [(normal, rect), (bloom, _)] = [false, true].map(|bloom| {
        let mut app = text_app(bloom);
        (render(&mut app, level), rect(&app, 2))
    });
    let near = |index: usize| {
        let (x, y) = ((index as u32 % WIDTH) as f32, (index as u32 / WIDTH) as f32);
        x >= rect.x - 12.0
            && x < rect.x + rect.width + 12.0
            && y >= rect.y - 12.0
            && y < rect.y + rect.height + 12.0
    };
    normal
        .as_chunks::<4>()
        .0
        .iter()
        .zip(bloom.as_chunks::<4>().0)
        .enumerate()
        .filter(|&(index, (normal, _))| near(index) && normal[..3] == [0, 0, 0])
        .map(|(_, (_, bloom))| bloom[1])
        .max()
        .unwrap_or_default()
}

#[test]
fn white_text_in_a_bloom_layer_has_bloom_pixels_outside_its_glyphs_on_full() {
    let halo = halo(RenderLevel::Full);
    assert!(halo >= 16, "the halo of the bloom layer is {halo}");
}
