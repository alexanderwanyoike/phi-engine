use phi_core::Entity;

/// The parent of an entity. Only the functions of the `hierarchy` module make it, so the
/// parent always has the entity in its `Children`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChildOf(Entity);

impl ChildOf {
    pub(super) fn new(parent: Entity) -> Self {
        Self(parent)
    }

    pub fn parent(&self) -> Entity {
        self.0
    }
}
