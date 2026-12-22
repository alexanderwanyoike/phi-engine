use super::support::{child, layer, tree_of};
use crate::{
    BarProps, ContainerProps, ElementId, ElementProps, LayerProps, SizeToken, TextProps, TextSize,
    UiColor,
};

const PANEL: UiColor = UiColor::hex(0x15191B);
const LIGHT: UiColor = UiColor::hex(0xF2EEE6);
// On the panel, DIM has a contrast of 2.74 and GREY of 3.69.
const DIM: UiColor = UiColor::hex(0x5A5F62);
const GREY: UiColor = UiColor::hex(0x6E7377);

fn text(size: SizeToken, color: UiColor) -> ElementProps {
    text_of_size(TextSize::Token(size), color)
}

fn text_of_size(size: TextSize, color: UiColor) -> ElementProps {
    ElementProps::Text(text_props(size, color))
}

fn text_props(size: TextSize, color: UiColor) -> TextProps {
    TextProps {
        font: None,
        content: "Night 1 of 3".to_string(),
        size,
        color,
        outline: None,
        emissive: 1.0,
    }
}

fn bar(fill: UiColor, track: UiColor) -> ElementProps {
    ElementProps::Bar(BarProps {
        value: 0.5,
        width: 100.0,
        height: 10.0,
        fill,
        track,
    })
}

#[test]
fn the_contrast_report_finds_text_and_bars_under_the_wcag_minimum() {
    let tree = tree_of(vec![
        layer(LayerProps::default()),
        child(
            1,
            ElementProps::Column(ContainerProps {
                background: Some(PANEL),
                ..ContainerProps::default()
            }),
        ),
        child(2, text(SizeToken::Body, DIM)),
        child(2, text(SizeToken::Heading, GREY)),
        child(2, text(SizeToken::Body, LIGHT)),
        child(2, text(SizeToken::Title, DIM)),
        child(2, bar(UiColor::hex(0x3A3F42), PANEL)),
        child(2, bar(UiColor::hex(0xD98A4E), PANEL)),
        child(2, ElementProps::Row(ContainerProps::default())),
        child(9, text(SizeToken::Body, DIM)),
        layer(LayerProps {
            visible: false,
            ..LayerProps::default()
        }),
        child(
            11,
            ElementProps::Column(ContainerProps {
                background: Some(PANEL),
                ..ContainerProps::default()
            }),
        ),
        child(12, text(SizeToken::Body, DIM)),
    ]);

    let report = tree.contrast_report();

    let found: Vec<(ElementId, f32)> = report
        .iter()
        .map(|issue| (issue.element, issue.minimum))
        .collect();
    assert_eq!(
        found,
        vec![
            (ElementId(3), 4.5),
            (ElementId(6), 3.0),
            (ElementId(7), 3.0),
            (ElementId(10), 4.5),
            (ElementId(13), 4.5),
        ]
    );
    assert!(report.iter().all(|issue| issue.ratio < issue.minimum));
}

#[test]
fn the_contrast_report_skips_text_with_no_background_in_the_interface() {
    let tree = tree_of(vec![
        layer(LayerProps::default()),
        child(1, text(SizeToken::Body, DIM)),
    ]);

    assert_eq!(tree.contrast_report(), vec![]);
}

#[test]
fn a_letter_height_of_24_3_or_more_is_large_text() {
    let tree = tree_of(vec![
        layer(LayerProps::default()),
        child(
            1,
            ElementProps::Column(ContainerProps {
                background: Some(PANEL),
                ..ContainerProps::default()
            }),
        ),
        child(2, text_of_size(TextSize::Height(24.2), GREY)),
        child(2, text_of_size(TextSize::Height(24.3), GREY)),
        child(2, text_of_size(TextSize::Height(64.0), DIM)),
    ]);

    let report = tree.contrast_report();

    let found: Vec<(ElementId, f32)> = report
        .iter()
        .map(|issue| (issue.element, issue.minimum))
        .collect();
    assert_eq!(found, vec![(ElementId(3), 4.5), (ElementId(5), 3.0)]);
}

#[test]
fn a_text_with_an_outline_is_checked_against_its_outline_colour() {
    const CREAM: UiColor = UiColor::hex(0xFFF2CF);
    const INK: UiColor = UiColor::hex(0x0D0F1A);
    let outlined = |color: UiColor| {
        ElementProps::Text(TextProps {
            outline: Some(crate::TextOutline { width: 4.0, color }),
            ..text_props(TextSize::Token(SizeToken::Body), CREAM)
        })
    };
    let tree = tree_of(vec![
        layer(LayerProps::default()),
        child(1, outlined(CREAM)),
        child(1, outlined(INK)),
        child(
            1,
            ElementProps::Column(ContainerProps {
                background: Some(CREAM),
                ..ContainerProps::default()
            }),
        ),
        child(4, outlined(INK)),
    ]);

    let found: Vec<(ElementId, f32)> = tree
        .contrast_report()
        .iter()
        .map(|issue| (issue.element, issue.minimum))
        .collect();
    assert_eq!(found, vec![(ElementId(2), 4.5)]);
}

#[test]
fn a_large_text_with_an_outline_needs_3_to_1_against_its_outline_colour() {
    const CREAM: UiColor = UiColor::hex(0xFFF2CF);
    // On cream, a contrast of 3.63.
    const STONE: UiColor = UiColor::hex(0x7A7F83);
    let outlined = |size: SizeToken| {
        ElementProps::Text(TextProps {
            outline: Some(crate::TextOutline {
                width: 4.0,
                color: STONE,
            }),
            ..text_props(TextSize::Token(size), CREAM)
        })
    };
    let tree = tree_of(vec![
        layer(LayerProps::default()),
        child(1, outlined(SizeToken::Title)),
        child(1, outlined(SizeToken::Body)),
    ]);

    let found: Vec<(ElementId, f32)> = tree
        .contrast_report()
        .iter()
        .map(|issue| (issue.element, issue.minimum))
        .collect();
    assert_eq!(found, vec![(ElementId(3), 4.5)]);
}

#[test]
fn a_text_with_a_semi_transparent_outline_is_also_checked_against_its_background() {
    const CREAM: UiColor = UiColor::hex(0xFFF2CF);
    let faint_ink = UiColor {
        a: 0.1,
        ..UiColor::hex(0x0D0F1A)
    };
    let outlined = |color: UiColor| {
        ElementProps::Text(TextProps {
            outline: Some(crate::TextOutline { width: 4.0, color }),
            ..text_props(TextSize::Token(SizeToken::Body), CREAM)
        })
    };
    let tree = tree_of(vec![
        layer(LayerProps::default()),
        child(
            1,
            ElementProps::Column(ContainerProps {
                background: Some(CREAM),
                ..ContainerProps::default()
            }),
        ),
        child(2, outlined(faint_ink)),
        // With no background, the interface knows only the outline under the letters.
        child(1, outlined(faint_ink)),
    ]);

    let found: Vec<(ElementId, f32)> = tree
        .contrast_report()
        .iter()
        .map(|issue| (issue.element, issue.minimum))
        .collect();
    assert_eq!(found, vec![(ElementId(3), 4.5)]);
}

#[test]
fn a_text_is_checked_against_its_semi_transparent_outline_over_its_background() {
    // #767676 has 4.62:1 on black and 4.54:1 on white, but black at half alpha over white is a
    // light grey of 2.38:1, next to which the letters fade.
    let half_black = UiColor {
        a: 0.5,
        ..UiColor::hex(0x000000)
    };
    let tree = tree_of(vec![
        layer(LayerProps::default()),
        child(
            1,
            ElementProps::Column(ContainerProps {
                background: Some(UiColor::hex(0xFFFFFF)),
                ..ContainerProps::default()
            }),
        ),
        child(
            2,
            ElementProps::Text(TextProps {
                outline: Some(crate::TextOutline {
                    width: 4.0,
                    color: half_black,
                }),
                ..text_props(TextSize::Token(SizeToken::Body), UiColor::hex(0x767676))
            }),
        ),
    ]);

    let found: Vec<(ElementId, f32)> = tree
        .contrast_report()
        .iter()
        .map(|issue| (issue.element, issue.minimum))
        .collect();
    assert_eq!(found, vec![(ElementId(3), 4.5)]);
}
