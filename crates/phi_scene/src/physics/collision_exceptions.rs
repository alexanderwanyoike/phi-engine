use phi_core::Entity;

/// The bodies that never touch the body of this entity. One of the two bodies has the other in its
/// list. An engine plugin writes it, so it has no form in a scene file or in a script.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct CollisionExceptions(pub Vec<Entity>);
