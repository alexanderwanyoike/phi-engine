use thiserror::Error;

use crate::ElementId;

/// A change that the interface tree refuses.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum UiTreeError {
    #[error("element {0} already exists")]
    DuplicateId(ElementId),
}
