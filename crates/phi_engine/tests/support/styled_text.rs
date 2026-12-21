use phi_core::App;
use phi_engine::ui::{ElementId, ElementProps, LayerProps, TextProps, UiTree};

/// A text of the interface and the layer that shows it.
#[derive(Debug, Clone)]
pub struct StyledText {
    pub text: TextProps,
    pub layer: LayerProps,
}

/// The first text of a visible layer that has this part.
pub fn styled_text(app: &App, part: &str) -> Option<StyledText> {
    let tree = app
        .world
        .get_resource::<UiTree>()
        .expect("the app has an interface tree");
    tree.layers()
        .filter(|(_, layer)| layer.visible)
        .find_map(|(id, layer)| {
            text_in(tree, id, part).map(|text| StyledText {
                text,
                layer: layer.clone(),
            })
        })
}

fn text_in(tree: &UiTree, id: ElementId, part: &str) -> Option<TextProps> {
    match &tree.get(id).expect("each child is in the tree").props {
        ElementProps::Text(text) if text.content.contains(part) => Some(text.clone()),
        _ => tree
            .children(id)
            .iter()
            .find_map(|&child| text_in(tree, child, part)),
    }
}
