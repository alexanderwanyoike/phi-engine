use super::support::{child, layer, text, tree_of};
use crate::{
    ContainerProps, Element, ElementId, ElementKind, ElementProps, LayerProps, OwnerId, SizeToken,
    SpacerProps, UiTree, UiTreeError,
};

#[test]
fn the_tree_keeps_each_layer_and_its_children_in_order() {
    let tree = tree_of(vec![
        layer(LayerProps::default()),
        child(1, ElementProps::Column(ContainerProps::default())),
        child(
            2,
            ElementProps::Spacer(SpacerProps {
                size: 8.0,
                grow: false,
            }),
        ),
        child(
            2,
            ElementProps::Spacer(SpacerProps {
                size: 16.0,
                grow: false,
            }),
        ),
        layer(LayerProps::default()),
    ]);

    assert_eq!(layer_ids(&tree), [ElementId(1), ElementId(5)]);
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
            child(
                1,
                ElementProps::Spacer(SpacerProps {
                    size: 1.0,
                    grow: false,
                }),
            ),
        )
        .expect("the elements up to the limit are accepted");
    }

    let error = tree
        .insert(
            ElementId(4097),
            child(
                1,
                ElementProps::Spacer(SpacerProps {
                    size: 1.0,
                    grow: false,
                }),
            ),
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
    assert_eq!(
        tree.insert(
            ElementId(2),
            child(
                1,
                ElementProps::Spacer(SpacerProps {
                    size: 1.0,
                    grow: false
                })
            )
        ),
        Err(UiTreeError::DuplicateId(ElementId(2))),
        "a full tree still gives the real error of a wrong element"
    );
}

#[test]
fn the_tree_refuses_an_element_that_breaks_the_tree_structure() {
    let mut tree = tree_of(vec![
        layer(LayerProps::default()),
        child(
            1,
            ElementProps::Spacer(SpacerProps {
                size: 8.0,
                grow: false,
            }),
        ),
    ]);
    let spacer = || {
        ElementProps::Spacer(SpacerProps {
            size: 8.0,
            grow: false,
        })
    };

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

#[test]
fn an_update_replaces_the_properties_but_keeps_the_kind() {
    let mut tree = tree_of(vec![
        layer(LayerProps::default()),
        child(
            1,
            ElementProps::Spacer(SpacerProps {
                size: 8.0,
                grow: false,
            }),
        ),
    ]);

    tree.update(
        ElementId(2),
        ElementProps::Spacer(SpacerProps {
            size: 0.0,
            grow: true,
        }),
    )
    .expect("a spacer can change its size");
    assert_eq!(
        tree.get(ElementId(2)).map(|element| &element.props),
        Some(&ElementProps::Spacer(SpacerProps {
            size: 0.0,
            grow: true
        }))
    );
    assert_eq!(
        tree.update(ElementId(2), ElementProps::Row(ContainerProps::default())),
        Err(UiTreeError::KindChange {
            id: ElementId(2),
            from: ElementKind::Spacer,
            to: ElementKind::Row
        })
    );
    assert_eq!(
        tree.update(
            ElementId(9),
            ElementProps::Spacer(SpacerProps {
                size: 0.0,
                grow: true
            })
        ),
        Err(UiTreeError::UnknownElement(ElementId(9)))
    );
}

#[test]
fn a_remove_also_removes_all_descendants() {
    let mut tree = tree_of(vec![
        layer(LayerProps::default()),
        child(1, ElementProps::Column(ContainerProps::default())),
        child(
            2,
            ElementProps::Spacer(SpacerProps {
                size: 8.0,
                grow: false,
            }),
        ),
        child(
            1,
            ElementProps::Spacer(SpacerProps {
                size: 8.0,
                grow: false,
            }),
        ),
        layer(LayerProps::default()),
        child(
            5,
            ElementProps::Spacer(SpacerProps {
                size: 8.0,
                grow: false,
            }),
        ),
    ]);

    tree.remove(ElementId(2)).expect("the column exists");
    assert!(tree.get(ElementId(2)).is_none());
    assert!(tree.get(ElementId(3)).is_none());
    assert_eq!(tree.children(ElementId(1)), &[ElementId(4)]);

    tree.remove(ElementId(1)).expect("the layer exists");
    assert!(tree.get(ElementId(4)).is_none());
    assert_eq!(layer_ids(&tree), [ElementId(5)]);
    assert_eq!(
        tree.remove(ElementId(1)),
        Err(UiTreeError::UnknownElement(ElementId(1)))
    );
}

fn layer_ids(tree: &UiTree) -> Vec<ElementId> {
    tree.layers().map(|(id, _)| id).collect()
}

#[test]
fn the_errors_name_the_kinds_in_plain_words() {
    let kind_change = UiTreeError::KindChange {
        id: ElementId(2),
        from: ElementKind::Icon,
        to: ElementKind::Row,
    };
    let not_a_container = UiTreeError::NotAContainer {
        id: ElementId(3),
        parent: ElementId(2),
        parent_kind: ElementKind::Icon,
    };

    assert_eq!(
        kind_change.to_string(),
        "element 2 cannot change from the icon kind to the row kind"
    );
    assert_eq!(
        not_a_container.to_string(),
        "element 3 cannot be in element 2, because elements of the icon kind cannot have children"
    );
}

#[test]
fn the_tree_refuses_a_child_of_an_element_that_another_owner_made() {
    let mut tree = tree_of(vec![layer(LayerProps::default())]);
    let other_owner = Element {
        owner: OwnerId(2),
        ..child(1, ElementProps::Column(ContainerProps::default()))
    };

    assert_eq!(
        tree.insert(ElementId(2), other_owner),
        Err(UiTreeError::OtherOwner {
            id: ElementId(2),
            parent: ElementId(1),
        })
    );
    assert!(tree.get(ElementId(2)).is_none());
}

#[test]
fn the_tree_refuses_a_text_whose_emissive_value_is_below_0_or_not_finite() {
    let emissive_text = |emissive: f32| {
        let ElementProps::Text(props) = text("Path Found", SizeToken::Title) else {
            unreachable!("the support helper makes a text")
        };
        ElementProps::Text(crate::TextProps { emissive, ..props })
    };
    let mut tree = tree_of(vec![layer(LayerProps::default())]);
    for emissive in [-0.5, f32::NAN, f32::INFINITY] {
        let error = tree
            .insert(ElementId(2), child(1, emissive_text(emissive)))
            .expect_err("a wrong emissive value");
        assert!(
            error
                .to_string()
                .contains("emissive needs a finite value of 0 or more, such as 4"),
            "{emissive}: {error}"
        );
    }
    for emissive in [0.0, 1.0, 4.0] {
        tree.insert(ElementId(2), child(1, emissive_text(emissive)))
            .expect("a good emissive value");
        tree.remove(ElementId(2)).expect("the text is in the tree");
    }
}
