use phi_core::{Entity, Vec2};

/// An impulse that applies to a dynamic 2D body on the next fixed step.
#[derive(Debug, Clone, Copy)]
pub struct BodyImpulse2D {
    pub entity: Entity,
    pub impulse: Vec2,
    /// A point in the world, or `None` for the centre of mass.
    pub at: Option<Vec2>,
}

/// Commands can arrive in Update. The queue keeps them until the next fixed step.
#[derive(Debug, Default)]
pub struct BodyImpulses2D(pub Vec<BodyImpulse2D>);
