use super::support::{child, layer, tree_of};
use crate::{ContainerProps, ElementId, ElementKind, ElementProps, LayerProps, Spacer};

#[test]
fn the_tree_keeps_each_layer_and_its_children_in_order() {
    let tree = tree_of(vec![
        layer(LayerProps::default()),
        child(1, ElementProps::Column(ContainerProps::default())),
        child(2, ElementProps::Spacer(Spacer::Fixed(8.0))),
        child(2, ElementProps::Spacer(Spacer::Fixed(16.0))),
        layer(LayerProps::default()),
    ]);

    assert_eq!(tree.layers(), &[ElementId(1), ElementId(5)]);
    assert_eq!(tree.children(ElementId(2)), &[ElementId(3), ElementId(4)]);
    let spacer = tree.get(ElementId(4)).expect("the spacer is in the tree");
    assert_eq!(spacer.parent, Some(ElementId(2)));
    assert_eq!(spacer.props.kind(), ElementKind::Spacer);
}
