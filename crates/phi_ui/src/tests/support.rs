use crate::{Element, ElementId, ElementProps, LayerProps, OwnerId, UiTree};

pub const OWNER: OwnerId = OwnerId(1);

pub fn layer(props: LayerProps) -> Element {
    Element {
        parent: None,
        owner: OWNER,
        props: ElementProps::Layer(props),
    }
}

pub fn child(parent: u32, props: ElementProps) -> Element {
    Element {
        parent: Some(ElementId(parent)),
        owner: OWNER,
        props,
    }
}

/// Inserts each element with the next ID, from 1.
pub fn tree_of(elements: Vec<Element>) -> UiTree {
    let mut tree = UiTree::new();
    for (index, element) in elements.into_iter().enumerate() {
        let id = ElementId(index as u32 + 1);
        tree.insert(id, element).expect("the test tree is valid");
    }
    tree
}
