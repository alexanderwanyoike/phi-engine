use phi_core::{Entity, Vec3};

/// An impulse that applies to a dynamic 3D body on the next fixed step.
#[derive(Debug, Clone, Copy)]
pub struct BodyImpulse3D {
    pub entity: Entity,
    pub impulse: Vec3,
    /// A point in the world, or `None` for the centre of mass.
    pub at: Option<Vec3>,
}

/// Commands can arrive in Update. The queue keeps them until the next fixed step.
#[derive(Debug, Default)]
pub struct BodyImpulses3D(pub Vec<BodyImpulse3D>);
