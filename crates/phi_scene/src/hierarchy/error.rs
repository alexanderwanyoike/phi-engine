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
}
