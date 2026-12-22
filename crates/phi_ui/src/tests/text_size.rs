use super::support::{child, layer};
use crate::{
    ElementId, ElementProps, LayerProps, TextProps, TextSize, UiColor, UiTree, UiTreeError,
};

const SIZE_RANGE: &str = "size needs a letter height from 18 to 160 UI units, such as 24";

fn text_of_size(size: TextSize) -> ElementProps {
    ElementProps::Text(TextProps {
        content: "Night 1 of 3".to_owned(),
        font: None,
        size,
        color: UiColor::hex(0xF2EEE6),
        outline: None,
        emissive: 1.0,
    })
}

#[test]
fn a_letter_height_outside_18_to_160_or_not_finite_is_refused() {
    for height in [12.0, 17.9, 160.1, 161.0, f32::NAN, f32::INFINITY] {
        let mut tree = UiTree::new();
        tree.insert(ElementId(1), layer(LayerProps::default()))
            .expect("a layer is valid");
        let error = tree
            .insert(
                ElementId(2),
                child(1, text_of_size(TextSize::Height(height))),
            )
            .expect_err("the size is refused");
        assert_eq!(
            error,
            UiTreeError::InvalidProps {
                id: ElementId(2),
                reason: SIZE_RANGE
            },
            "height {height}"
        );
        assert_eq!(
            error.to_string(),
            format!("element 2 has wrong properties: {SIZE_RANGE}")
        );
    }
    for height in [18.0, 24.3, 64.0, 160.0] {
        let mut tree = UiTree::new();
        tree.insert(ElementId(1), layer(LayerProps::default()))
            .expect("a layer is valid");
        tree.insert(
            ElementId(2),
            child(1, text_of_size(TextSize::Height(height))),
        )
        .unwrap_or_else(|error| panic!("height {height}: {error}"));
    }
}

#[test]
fn the_wire_value_of_a_size_is_a_token_or_a_number() {
    let token: TextSize = serde_json::from_str("\"heading\"").unwrap();
    let height: TextSize = serde_json::from_str("64").unwrap();
    assert_eq!(token, TextSize::Token(crate::SizeToken::Heading));
    assert_eq!(height, TextSize::Height(64.0));
    assert_eq!(serde_json::to_string(&token).unwrap(), "\"heading\"");
    assert_eq!(serde_json::to_string(&height).unwrap(), "64.0");
}

#[test]
fn a_misspelt_size_token_gives_the_tokens_and_the_range() {
    let error = serde_json::from_str::<TextSize>("\"heding\"").expect_err("the token is refused");
    assert!(
        error.to_string().starts_with(
            "size needs body, heading, title or a letter height from 18 to 160 UI units, such as 24"
        ),
        "{error}"
    );
}
