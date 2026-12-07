use thiserror::Error;

/// Why `set_parent` refused a change. The tree stays as it was.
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
}
