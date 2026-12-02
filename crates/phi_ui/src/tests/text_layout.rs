use super::support::{child, layer, layout_of, rect_of, text, tree_of};
use crate::{LayerProps, TextSize, UiFonts, UiRect, UiViewport};

/// The rectangle of one text element in a layer at the top left of a window of this size.
fn text_rect(content: &str, size: TextSize, width: u32, height: u32) -> UiRect {
    let tree = tree_of(vec![
        layer(LayerProps::default()),
        child(1, text(content, size)),
    ]);
    rect_of(&layout_of(&tree, width, height), 2)
}

fn line_height(size: TextSize, viewport: UiViewport) -> f32 {
    UiFonts::new().metrics(size, &viewport).line_height
}

#[test]
fn a_text_element_gets_the_size_of_its_text_from_the_layout() {
    let rect = text_rect("Night 1 of 3", TextSize::Body, 1920, 1080);
    assert!(rect.width > 0.0, "no width: {rect:?}");
    assert_eq!(
        rect.height,
        line_height(TextSize::Body, UiViewport::default()).round(),
        "{rect:?}"
    );
}

#[test]
fn a_larger_size_token_gives_a_larger_text_element() {
    let body = text_rect("Paused", TextSize::Body, 1920, 1080);
    let title = text_rect("Paused", TextSize::Title, 1920, 1080);
    assert!(title.width > body.width, "body {body:?}, title {title:?}");
    assert!(title.height > body.height, "body {body:?}, title {title:?}");
}

#[test]
fn a_line_break_starts_a_new_line() {
    let rect = text_rect("Paused\nPress Escape", TextSize::Body, 1920, 1080);
    assert_eq!(
        rect.height,
        (2.0 * line_height(TextSize::Body, UiViewport::default())).round(),
        "{rect:?}"
    );
}

#[test]
fn long_text_wraps_in_the_width_of_the_screen() {
    let long = "The lamps go out one by one, and the warden must light each lamp again before the Glooms reach the gates of the courtyard";
    // At 640x360 the scale is 0.75, so the layer has 640 - 2 x 24 pixels.
    let rect = text_rect(long, TextSize::Body, 640, 360);
    assert!(
        rect.width <= 592.0,
        "the text is wider than the screen: {rect:?}"
    );
    assert!(rect.height > 33.0, "the text has only one line: {rect:?}");
}
