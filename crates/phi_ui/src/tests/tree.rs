use super::support::{child, layer, tree_of};
use crate::{
    ContainerProps, ElementId, ElementKind, ElementProps, LayerProps, Spacer, UiTree, UiTreeError,
};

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

#[test]
fn the_tree_refuses_an_element_over_the_limit_with_a_clear_error() {
    let mut tree = tree_of(vec![layer(LayerProps::default())]);
    for id in 2..=UiTree::MAX_ELEMENTS as u32 {
        tree.insert(
            ElementId(id),
            child(1, ElementProps::Spacer(Spacer::Fixed(1.0))),
        )
        .expect("the elements up to the limit are accepted");
    }

    let error = tree
        .insert(
            ElementId(4097),
            child(1, ElementProps::Spacer(Spacer::Fixed(1.0))),
        )
        .expect_err("element 4097 is over the limit");

    assert_eq!(
        error,
        UiTreeError::ElementLimit {
            id: ElementId(4097),
            limit: 4096
        }
    );
    assert_eq!(
        error.to_string(),
        "element 4097 cannot be added, because the interface already has the limit of 4096 elements; remove elements first"
    );
    assert!(tree.get(ElementId(4097)).is_none());
}

#[test]
fn the_tree_refuses_an_element_that_breaks_the_tree_structure() {
    let mut tree = tree_of(vec![
        layer(LayerProps::default()),
        child(1, ElementProps::Spacer(Spacer::Fixed(8.0))),
    ]);
    let spacer = || ElementProps::Spacer(Spacer::Fixed(8.0));

    assert_eq!(
        tree.insert(ElementId(2), child(1, spacer())),
        Err(UiTreeError::DuplicateId(ElementId(2)))
    );
    assert_eq!(
        tree.insert(ElementId(3), child(9, spacer())),
        Err(UiTreeError::UnknownParent {
            id: ElementId(3),
            parent: ElementId(9)
        })
    );
    assert_eq!(
        tree.insert(ElementId(3), child(2, spacer())),
        Err(UiTreeError::NotAContainer {
            id: ElementId(3),
            parent: ElementId(2),
            parent_kind: ElementKind::Spacer
        })
    );
    assert_eq!(
        tree.insert(
            ElementId(3),
            child(1, ElementProps::Layer(LayerProps::default()))
        ),
        Err(UiTreeError::LayerWithParent(ElementId(3)))
    );
    let mut orphan = child(1, spacer());
    orphan.parent = None;
    assert_eq!(
        tree.insert(ElementId(3), orphan),
        Err(UiTreeError::MissingParent(ElementId(3)))
    );
    assert!(tree.get(ElementId(3)).is_none());
}
