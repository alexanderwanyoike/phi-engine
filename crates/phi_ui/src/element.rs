use crate::{ElementId, ElementProps, OwnerId};

/// One interface element. A layer has no parent. All other elements have one.
#[derive(Debug, Clone, PartialEq)]
pub struct Element {
    pub parent: Option<ElementId>,
    pub owner: OwnerId,
    pub props: ElementProps,
}
