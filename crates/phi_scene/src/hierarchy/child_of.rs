use phi_core::Entity;

/// The parent of an entity. Only the functions of the `hierarchy` module make it, so the
/// parent always has the entity in its `Children`.
///
/// Code cannot clone it, so it cannot put a copy on another entity.
///
/// ```compile_fail,E0277
/// fn copy(child_of: &phi_scene::ChildOf) -> phi_scene::ChildOf {
///     Clone::clone(child_of)
/// }
/// ```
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
