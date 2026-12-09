use thiserror::Error;

use super::TransformKind;

/// Why a hierarchy operation refused a change.
#[derive(Debug, Error)]
pub enum HierarchyError {
    #[error("entity {0} does not exist or was despawned")]
    EntityNotFound(u64),
    #[error("the parent {0} does not exist or was despawned")]
    ParentNotFound(u64),
    #[error("entity {parent} is in the tree of entity {child}, so it cannot be its parent")]
    Cycle { child: u64, parent: u64 },
    #[error(
        "entity {0} cannot keep its world transform, because its world transform or that of the \
         new parent has a scale of zero, or a scale so small that the matrix cannot be inverted"
    )]
    SingularTransform(u64),
    #[error("entity {id} has no {kind} transform")]
    NoTransform { id: u64, kind: TransformKind },
    #[error("the {kind} position of entity {id} must be finite")]
    NonFinitePosition { id: u64, kind: TransformKind },
    #[error("the {kind} world transform of parent {id} cannot give a finite local position")]
    SingularParent { id: u64, kind: TransformKind },
}
