use super::support::{bar, button, child, layer, layout_of, rect_of, tree_of, BUTTON_BACKGROUND};
use crate::{
    ElementProps, LayerProps, ShapeKind, SizeToken, TextProps, TextSize, UiColor, UiDrawList,
    UiRect,
};

#[test]
fn a_button_holds_its_label_inside_its_padding() {
    let tree = tree_of(vec![
        layer(LayerProps::default()),
        child(1, button(false)),
        child(2, bar(100.0, 20.0)),
    ]);
    let layout = layout_of(&tree, 3840, 2160);

    assert_eq!(rect_of(&layout, 2), UiRect::new(64.0, 64.0, 240.0, 80.0));
    assert_eq!(rect_of(&layout, 3), UiRect::new(84.0, 84.0, 200.0, 40.0));
}

#[test]
fn a_button_draws_its_background_under_its_label() {
    let tree = tree_of(vec![
        layer(LayerProps::default()),
        child(1, button(false)),
        child(2, bar(100.0, 20.0)),
    ]);
    let layout = layout_of(&tree, 3840, 2160);

    let draw_list = UiDrawList::build(&tree, &layout, None);

    let first = draw_list.layers[0].shapes().next().unwrap();
    assert_eq!(first.kind, ShapeKind::Rect);
    assert_eq!(first.rect, UiRect::new(64.0, 64.0, 240.0, 80.0));
    assert_eq!(first.color, BUTTON_BACKGROUND);
    assert_eq!(first.corner_radius, 16.0);
    assert_eq!(
        draw_list.layers[0].shapes().count(),
        3,
        "the button and the bar"
    );
}

#[test]
fn the_contrast_report_checks_a_label_against_its_button() {
    let label = |color| {
        ElementProps::Text(TextProps {
            font: None,
            content: "Resume".to_owned(),
            size: TextSize::Token(SizeToken::Body),
            color,
            outline: None,
            emissive: 1.0,
        })
    };
    let tree = tree_of(vec![
        layer(LayerProps::default()),
        child(1, button(false)),
        child(2, label(UiColor::hex(0x4A5054))),
        child(1, button(false)),
        child(4, label(UiColor::hex(0xF2EEE6))),
    ]);

    let report = tree.contrast_report();

    assert_eq!(report.len(), 1);
    assert_eq!(report[0].element.0, 3);
}
