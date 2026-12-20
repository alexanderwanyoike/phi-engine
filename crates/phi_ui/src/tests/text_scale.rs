use super::support::{button, child, choice, layer, slider, text, toggle, tree_of};
use crate::{
    Align, Anchor, ContainerProps, ElementId, ElementProps, LayerProps, SizeToken, TextScaleError,
    UiColor, UiFonts, UiLayout, UiViewport,
};

#[test]
fn the_text_scale_of_the_player_is_from_1_to_2() {
    let mut viewport = UiViewport::default();
    for scale in [1.0, 1.5, 2.0] {
        assert_eq!(viewport.set_text_scale(scale), Ok(()));
        assert_eq!(viewport.text_scale, scale);
    }
    for scale in [0.5, 2.5, f32::NAN, f32::INFINITY] {
        let error = viewport
            .set_text_scale(scale)
            .expect_err("the scale is outside 1 to 2");
        assert!(matches!(error, TextScaleError(_)));
        assert!(error.to_string().contains("must be from 1 to 2"), "{error}");
        assert_eq!(viewport.text_scale, 2.0, "a wrong scale changes nothing");
    }
}

#[test]
fn a_settings_menu_at_text_scale_2_fits_a_1280_by_720_window_with_enough_contrast() {
    let panel = ElementProps::Column(ContainerProps {
        gap: 16.0,
        padding: 32.0,
        align: Align::Stretch,
        background: Some(UiColor::hex(0x15191B)),
        corner_radius: 8.0,
        ..ContainerProps::default()
    });
    let tree = tree_of(vec![
        layer(LayerProps {
            anchor: Anchor::Center,
            modal: true,
            ..LayerProps::default()
        }),
        child(1, panel),
        child(2, text("Settings", SizeToken::Title)),
        child(2, toggle(true)),
        child(4, text("Subtitles", SizeToken::Body)),
        child(2, slider(0.0, 100.0, 10.0, 80.0)),
        child(6, text("Music volume", SizeToken::Body)),
        child(2, choice(&["100%", "150%", "200%"], 2)),
        child(8, text("Text size", SizeToken::Body)),
        child(2, button(false)),
        child(10, text("Back", SizeToken::Body)),
    ]);
    let mut viewport = UiViewport::new(1280, 720, 1.0);
    viewport.set_text_scale(2.0).unwrap();
    let mut layout = UiLayout::default();
    layout.update(&tree, &viewport, &mut UiFonts::new());

    assert_eq!(layout.overflow_report(), []);
    assert_eq!(tree.contrast_report(), []);
    let text_size = layout.rect(ElementId(9)).unwrap();
    assert!(
        text_size.height >= 2.0 * 18.0 * 0.75,
        "the label has twice the letter height"
    );
}
