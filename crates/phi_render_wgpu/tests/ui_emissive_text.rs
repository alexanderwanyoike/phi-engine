//! Headless pictures of emissive text in interface layers with and without bloom.

use phi_core::{App, Vec2};
use phi_render::RenderLevel;
use phi_ui::{ElementProps, LayerProps, TextProps, UiRect};

#[path = "support/ui_layer_scene.rs"]
mod ui_layer_scene;

use ui_layer_scene::{app, rect, render, WHITE, WIDTH};

/// A layer 40 UI units from the top left corner.
fn layer(bloom: bool) -> ElementProps {
    ElementProps::Layer(LayerProps {
        offset: Vec2::new(40.0, 40.0),
        bloom,
        ..LayerProps::default()
    })
}

/// A white "HH" at title size with this emissive value.
fn text(emissive: f32) -> ElementProps {
    let ElementProps::Text(props) = ui_layer_scene::text(WHITE) else {
        unreachable!("the shared text helper makes a text")
    };
    ElementProps::Text(TextProps { emissive, ..props })
}

fn text_app(bloom: bool, emissive: f32) -> App {
    app(vec![(None, layer(bloom)), (Some(1), text(emissive))])
}

/// Whether the pixel at this index is at most 12 pixels from `rect`.
fn near(rect: UiRect, index: usize) -> bool {
    let (x, y) = ((index as u32 % WIDTH) as f32, (index as u32 / WIDTH) as f32);
    x >= rect.x - 12.0
        && x < rect.x + rect.width + 12.0
        && y >= rect.y - 12.0
        && y < rect.y + rect.height + 12.0
}

/// The sum of the green values of the picture near the text, at the pixels where the same text
/// in a layer without bloom draws nothing, so outside its glyphs.
fn halo(level: RenderLevel, emissive: f32) -> u32 {
    let mut normal_app = text_app(false, 1.0);
    let normal = render(&mut normal_app, level);
    let text_rect = rect(&normal_app, 2);
    let glowing = render(&mut text_app(true, emissive), level);
    normal
        .as_chunks::<4>()
        .0
        .iter()
        .zip(glowing.as_chunks::<4>().0)
        .enumerate()
        .filter(|&(index, (normal, _))| near(text_rect, index) && normal[..3] == [0, 0, 0])
        .map(|(_, (_, glowing))| u32::from(glowing[1]))
        .sum()
}

#[test]
fn text_with_emissive_4_in_a_bloom_layer_has_a_larger_halo_than_with_emissive_1_on_full() {
    let (one, four) = (halo(RenderLevel::Full, 1.0), halo(RenderLevel::Full, 4.0));
    assert!(
        four > one * 2,
        "the halo with emissive 4 is {four} and with emissive 1 is {one}"
    );
}
