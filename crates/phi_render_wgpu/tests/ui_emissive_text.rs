//! Headless pictures of emissive text in interface layers with and without bloom.

use phi_core::{App, Vec2};
use phi_render::RenderLevel;
use phi_scene::PostProcessSettings;
use phi_ui::{
    ContainerProps, Element, ElementId, ElementProps, FontPath, LayerProps, OwnerId, TextProps,
    UiFonts, UiRect, UiTree,
};

#[path = "support/ui_layer_scene.rs"]
mod ui_layer_scene;

use ui_layer_scene::{app, panel, rect, render, WHITE, WIDTH};

/// A layer 40 UI units from the top left corner.
fn layer(bloom: bool) -> ElementProps {
    ElementProps::Layer(LayerProps {
        offset: Vec2::new(40.0, 40.0),
        bloom,
        ..LayerProps::default()
    })
}

/// An "HH" at title size with this colour and emissive value.
fn text(color: u32, emissive: f32) -> ElementProps {
    let ElementProps::Text(props) = ui_layer_scene::text(color) else {
        unreachable!("the shared text helper makes a text")
    };
    ElementProps::Text(TextProps { emissive, ..props })
}

/// A layer with a white "HH" at title size.
fn text_app(bloom: bool, emissive: f32) -> App {
    app(vec![(None, layer(bloom)), (Some(1), text(WHITE, emissive))])
}

/// A grey that shows a change of brightness on Standard, where the 8-bit scene stops at 1.
const GREY: u32 = 0x404040;

/// The picture of the app with no bloom, so only the emissive pass changes the text.
fn render_without_bloom(app: &mut App, level: RenderLevel) -> Vec<u8> {
    app.world.insert_resource(PostProcessSettings {
        bloom_intensity: 0.0,
        ..PostProcessSettings::default()
    });
    render(app, level)
}

/// The brightest green value of the picture in this rectangle.
fn brightest(picture: &[u8], rect: UiRect) -> u8 {
    picture
        .as_chunks::<4>()
        .0
        .iter()
        .enumerate()
        .filter(|&(index, _)| inside(rect, index))
        .map(|(_, pixel)| pixel[1])
        .max()
        .unwrap_or_default()
}

fn inside(rect: UiRect, index: usize) -> bool {
    let (x, y) = ((index as u32 % WIDTH) as f32, (index as u32 / WIDTH) as f32);
    x >= rect.x && x < rect.x + rect.width && y >= rect.y && y < rect.y + rect.height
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

#[test]
fn two_emissive_values_in_one_bloom_layer_each_change_their_own_text_on_full_and_standard() {
    let row = ElementProps::Row(ContainerProps {
        gap: 16.0,
        ..ContainerProps::default()
    });
    let two_texts = |first: f32, second: f32| {
        app(vec![
            (None, layer(true)),
            (Some(1), row.clone()),
            (Some(2), text(GREY, first)),
            (Some(2), text(GREY, second)),
        ])
    };
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut plain = two_texts(1.0, 1.0);
        let plain_picture = render_without_bloom(&mut plain, level);
        let rects = [rect(&plain, 3), rect(&plain, 4)];
        let picture = render_without_bloom(&mut two_texts(4.0, 0.5), level);
        let [plain_bright, plain_dark] = rects.map(|rect| brightest(&plain_picture, rect));
        let [bright, dark] = rects.map(|rect| brightest(&picture, rect));
        assert!(
            bright > plain_bright + 32,
            "{level:?}: the text with emissive 4 is {bright}, and {plain_bright} with 1"
        );
        assert!(
            dark + 16 < plain_dark,
            "{level:?}: the text with emissive 0.5 is {dark}, and {plain_dark} with 1"
        );
    }
}

#[test]
fn a_panel_under_an_emissive_text_keeps_its_colour_on_full_and_standard() {
    const PANEL: u32 = 0x2060A0;
    let panel_app = |color: u32, emissive: f32| {
        app(vec![
            (None, layer(true)),
            (Some(1), panel(PANEL)),
            (Some(2), text(color, emissive)),
        ])
    };
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        // A text in the colour of the panel does not show, and keeps the size of the panel.
        let mut hidden = panel_app(PANEL, 1.0);
        let hidden_picture = render_without_bloom(&mut hidden, level);
        let panel_rect = rect(&hidden, 2);
        let plain = render_without_bloom(&mut panel_app(WHITE, 1.0), level);
        let emissive = render_without_bloom(&mut panel_app(WHITE, 4.0), level);
        let panel_pixels: Vec<usize> = (0..hidden_picture.len() / 4)
            .filter(|&index| {
                inside(panel_rect, index)
                    && plain[index * 4..][..3] == hidden_picture[index * 4..][..3]
            })
            .collect();
        assert!(
            panel_pixels.len() > 1000,
            "{level:?}: {}",
            panel_pixels.len()
        );
        let changed = panel_pixels
            .iter()
            .filter(|&&index| emissive[index * 4..][..3] != plain[index * 4..][..3])
            .count();
        assert_eq!(
            changed, 0,
            "{level:?}: the emissive text changes {changed} pixels of the panel outside its glyphs"
        );
    }
}

#[test]
fn emissive_has_no_effect_in_a_layer_without_bloom_or_on_basic() {
    for level in [RenderLevel::Full, RenderLevel::Standard, RenderLevel::Basic] {
        let blooms: &[bool] = if level == RenderLevel::Basic {
            &[false, true]
        } else {
            &[false]
        };
        for &bloom in blooms {
            let [plain, emissive] =
                [1.0, 4.0].map(|value| render(&mut text_app(bloom, value), level));
            assert!(
                plain == emissive,
                "{level:?}: emissive 4 changes the text in a layer with bloom {bloom}"
            );
        }
    }
}

const ITALIC_PATH: &str = "fonts/NotoSans-Italic.ttf";

/// A bloom layer with a grey "jf" at title size in Noto Sans Italic (SIL OFL 1.1). The hook of
/// the "j" draws left of the text box and the hook of the "f" draws right of it.
fn italic_app(emissive: f32) -> App {
    let mut app = app(Vec::new());
    let italic = include_bytes!("../../phi_ui/tests/fonts/NotoSans-Italic.ttf");
    let fonts = UiFonts::with_fonts([(ITALIC_PATH, italic.as_slice())]).expect("Noto Sans loads");
    app.world.insert_resource(fonts);
    let ElementProps::Text(props) = text(GREY, emissive) else {
        unreachable!("the text helper makes a text")
    };
    let italic_text = ElementProps::Text(TextProps {
        content: "jf".to_owned(),
        font: Some(FontPath::new(ITALIC_PATH)),
        ..props
    });
    let tree = app.world.get_resource_mut::<UiTree>().expect("the tree");
    for (id, parent, props) in [(1, None, layer(true)), (2, Some(1), italic_text)] {
        let element = Element {
            parent: parent.map(ElementId),
            owner: OwnerId(1),
            props,
        };
        tree.insert(ElementId(id), element)
            .expect("a valid element");
    }
    app.tick(1.0 / 60.0);
    app
}

#[test]
fn the_parts_of_an_emissive_text_outside_its_box_also_change_on_full_and_standard() {
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut plain_app = italic_app(1.0);
        let plain = render_without_bloom(&mut plain_app, level);
        let text_box = rect(&plain_app, 2);
        let brighter = render_without_bloom(&mut italic_app(4.0), level);
        let outside: Vec<usize> = (0..plain.len() / 4)
            .filter(|&index| {
                near(text_box, index) && !inside(text_box, index) && plain[index * 4 + 1] > 32
            })
            .collect();
        assert!(
            outside.len() > 10,
            "{level:?}: the italic text draws {} pixels outside its box",
            outside.len()
        );
        let same = outside
            .iter()
            .filter(|&&index| brighter[index * 4 + 1] <= plain[index * 4 + 1])
            .count();
        assert_eq!(
            same,
            0,
            "{level:?}: {same} of {} text pixels outside the box do not glow",
            outside.len()
        );
    }
}

#[test]
fn the_emissive_value_of_one_text_does_not_change_the_pixels_of_another_on_full_and_standard() {
    let row = ElementProps::Row(ContainerProps {
        gap: 16.0,
        ..ContainerProps::default()
    });
    let two_texts = |first: f32, second: f32| {
        app(vec![
            (None, layer(true)),
            (Some(1), row.clone()),
            (Some(2), text(GREY, first)),
            (Some(2), text(GREY, second)),
        ])
    };
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut alone = two_texts(1.0, 2.0);
        let alone_picture = render_without_bloom(&mut alone, level);
        let second = rect(&alone, 4);
        let both = render_without_bloom(&mut two_texts(4.0, 2.0), level);
        let changed = (0..alone_picture.len() / 4)
            .filter(|&index| {
                inside(second, index) && alone_picture[index * 4..][..3] != both[index * 4..][..3]
            })
            .count();
        assert_eq!(
            changed, 0,
            "{level:?}: emissive 4 on the first text changes {changed} pixels of the second"
        );
    }
}
