use thiserror::Error;

use crate::{ElementId, ElementKind};

/// A change that the interface tree refuses.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum UiTreeError {
    #[error("element {id} cannot be added, because the interface already has the limit of {limit} elements; remove elements first")]
    ElementLimit { id: ElementId, limit: usize },
    #[error("element {0} already exists")]
    DuplicateId(ElementId),
    #[error("element {id} cannot be added, because its parent {parent} does not exist")]
    UnknownParent { id: ElementId, parent: ElementId },
    #[error(
        "element {id} cannot be in element {parent}, because elements of the {parent_kind} kind cannot have children"
    )]
    NotAContainer {
        id: ElementId,
        parent: ElementId,
        parent_kind: ElementKind,
    },
    #[error(
        "element {id} cannot be in element {parent}, because another owner made element {parent}"
    )]
    OtherOwner { id: ElementId, parent: ElementId },
    #[error("layer {0} cannot have a parent, because a layer is the root of a tree")]
    LayerWithParent(ElementId),
    #[error("element {0} does not exist")]
    UnknownElement(ElementId),
    #[error("element {id} cannot change from the {from} kind to the {to} kind")]
    KindChange {
        id: ElementId,
        from: ElementKind,
        to: ElementKind,
    },
    #[error("element {id} has wrong properties: {reason}")]
    InvalidProps { id: ElementId, reason: &'static str },
    #[error("element {0} must have a parent, because only a layer can be the root of a tree")]
    MissingParent(ElementId),
}
