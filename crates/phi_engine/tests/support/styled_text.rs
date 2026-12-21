use phi_core::App;
use phi_engine::ui::{ElementProps, LayerProps, TextProps};

use super::visible_elements::visible_elements;

/// The first text of a visible layer that has this part, and that layer.
pub fn styled_text(app: &App, part: &str) -> Option<(TextProps, LayerProps)> {
    visible_elements(app, None).find_map(|(layer, elements)| {
        elements.into_iter().find_map(|element| match element {
            ElementProps::Text(text) if text.content.contains(part) => {
                Some((text.clone(), layer.clone()))
            }
            _ => None,
        })
    })
}
