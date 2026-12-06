use phi_core::Entity;

/// The parent of an entity. The design comes from Bevy (see the credit in `hierarchy.rs`).
///
/// Only the functions of the `hierarchy` module can make it. Other code must not move it
/// with `World::remove_component` and `World::insert_component`, so that the parent has the
/// entity in its `Children`. Code cannot clone it, so it cannot put a copy on another entity.
///
/// ```compile_fail,E0277
/// fn copy(child_of: &phi_scene::ChildOf) -> phi_scene::ChildOf {
///     Clone::clone(child_of)
/// }
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct ChildOf(Entity);

impl ChildOf {
    pub(super) fn new(parent: Entity) -> Self {
        Self(parent)
    }

    /// The parent entity. It is not alive when other code removed it with `World::despawn`.
    /// `ancestors(world, entity).next()` gives the parent only when it is alive.
    pub fn parent(&self) -> Entity {
        self.0
    }
}
