use thiserror::Error;

use crate::ElementId;

/// A change that the interface tree refuses.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum UiTreeError {
    #[error("element {id} cannot be added, because the interface already has the limit of {limit} elements; remove elements first")]
    ElementLimit { id: ElementId, limit: usize },
    #[error("element {0} already exists")]
    DuplicateId(ElementId),
}
