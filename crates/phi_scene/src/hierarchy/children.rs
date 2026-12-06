use phi_core::Entity;

/// The children of an entity, in their order. Only the functions of the `hierarchy` module
/// change it, so each child has a `ChildOf` that points back to this entity.
///
/// Code cannot clone it, so it cannot put a copy on another entity.
///
/// ```compile_fail,E0277
/// fn copy(children: &phi_scene::Children) -> phi_scene::Children {
///     Clone::clone(children)
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Children(Vec<Entity>);

impl Children {
    pub(super) fn new(first: Entity) -> Self {
        Self(vec![first])
    }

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
