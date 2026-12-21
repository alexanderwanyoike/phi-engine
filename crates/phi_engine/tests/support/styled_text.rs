use phi_core::App;
use phi_engine::ui::{ElementId, ElementProps, LayerProps, TextProps, UiTree};

/// The first text of a visible layer that has this part, and that layer.
pub fn styled_text(app: &App, part: &str) -> Option<(TextProps, LayerProps)> {
    let tree = app
        .world
        .get_resource::<UiTree>()
        .expect("the app has an interface tree");
    tree.layers()
        .filter(|(_, layer)| layer.visible)
        .find_map(|(id, layer)| text_in(tree, id, part).map(|text| (text, layer.clone())))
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
