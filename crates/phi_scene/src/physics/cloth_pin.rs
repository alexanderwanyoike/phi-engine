use phi_core::{Entity, Vec3};

/// Where a pinned particle of cloth goes in this step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ClothPin {
    /// The particle moves in a line to this world position over the step.
    Target(Vec3),
    /// The particle holds on to the dynamic body `body` at `place`, in the space of the physics
    /// pose of the body. That pose has no scale, so `place` has the world scale of the body in it.
    Attached { body: Entity, place: Vec3 },
}
