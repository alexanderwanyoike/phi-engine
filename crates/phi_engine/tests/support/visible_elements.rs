use phi_core::App;
use phi_engine::ui::{Anchor, ElementId, ElementProps, LayerProps, UiTree};

/// Gives each visible layer at this anchor, or at each anchor when it is `None`, with its
/// elements in the order of the interface tree, the layer first.
pub fn visible_elements(
    app: &App,
    anchor: Option<Anchor>,
) -> impl Iterator<Item = (&LayerProps, Vec<&ElementProps>)> {
    let tree = app
        .world
        .get_resource::<UiTree>()
        .expect("the app has an interface tree");
    tree.layers()
        .filter(move |(_, layer)| layer.visible && anchor.is_none_or(|a| a == layer.anchor))
        .map(|(id, layer)| {
            let mut elements = Vec::new();
            add(tree, id, &mut elements);
            (layer, elements)
        })
}

fn add<'a>(tree: &'a UiTree, id: ElementId, elements: &mut Vec<&'a ElementProps>) {
    elements.push(&tree.get(id).expect("each child is in the tree").props);
    for &child in tree.children(id) {
        add(tree, child, elements);
    }
}
