use serde_json::json;

use crate::{ElementFileProps, ElementProps, SizeToken, TextOutline, TextProps, TextSize, UiColor};

const INK: UiColor = UiColor::hex(0x15_191b);

fn outlined(width: f32, color: UiColor) -> ElementProps {
    ElementProps::Text(TextProps {
        emissive: 1.0,
        content: "GAME OVER".to_owned(),
        font: None,
        size: TextSize::Token(SizeToken::Title),
        color: UiColor::hex(0xff_ffff),
        outline: Some(TextOutline { width, color }),
    })
}

#[test]
fn a_text_reads_its_outline_from_the_wire_and_has_none_by_default() {
    let props: ElementFileProps = serde_json::from_value(json!({
        "kind": "text",
        "props": {
            "text": "GAME OVER",
            "size": "title",
            "color": [1.0, 1.0, 1.0, 1.0],
            "outline": { "width": 4.0, "color": [0.0, 0.0, 0.0, 1.0] },
        },
    }))
    .unwrap();
    let ElementFileProps::Text(text) = props else {
        panic!("a text");
    };
    assert_eq!(
        text.outline,
        Some(TextOutline {
            width: 4.0,
            color: UiColor::from([0.0, 0.0, 0.0, 1.0]),
        })
    );

    let plain: ElementFileProps = serde_json::from_value(json!({
        "kind": "text",
        "props": { "text": "Night 1", "size": "body", "color": [1.0, 1.0, 1.0, 1.0] },
    }))
    .unwrap();
    assert!(matches!(
        plain,
        ElementProps::Text(TextProps { outline: None, .. })
    ));
}

#[test]
fn an_outline_needs_a_width_above_0_and_up_to_16_and_a_finite_colour() {
    for width in [0.25, 4.0, 16.0] {
        assert_eq!(outlined(width, INK).check(), Ok(()), "width {width}");
    }
    for width in [0.0, -1.0, 16.5, f32::NAN, f32::INFINITY] {
        assert_eq!(
            outlined(width, INK).check(),
            Err("outline width needs a value above 0 and up to 16 UI units, such as 4"),
            "width {width}"
        );
    }
    assert_eq!(
        outlined(4.0, UiColor::from([0.0, f32::NAN, 0.0, 1.0])).check(),
        Err("outline color must be finite")
    );
}
