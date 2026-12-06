use phi_core::Entity;

/// The children of an entity, in their order. The design comes from Bevy (see the credit in
/// `hierarchy.rs`).
///
/// Only the functions of the `hierarchy` module can change it. Other code must not move it
/// with `World::remove_component` and `World::insert_component`, so that each child has a
/// `ChildOf` that points back to this entity. Code cannot clone it, so it cannot put a copy
/// on another entity.
///
/// ```compile_fail,E0277
/// fn copy(children: &phi_scene::Children) -> phi_scene::Children {
///     Clone::clone(children)
/// }
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct Children(Vec<Entity>);

impl Children {
    pub(super) fn new(first: Entity) -> Self {
        Self(vec![first])
    }

    /// The children in their order. The list can have a child that other code removed with
    /// `World::despawn`. `descendants` gives only the children that are alive.
    pub fn as_slice(&self) -> &[Entity] {
        &self.0
    }

    pub(super) fn push(&mut self, child: Entity) {
        self.0.push(child);
    }

    pub(super) fn remove(&mut self, child: Entity) {
        self.0.retain(|&entity| entity != child);
    }

    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}
