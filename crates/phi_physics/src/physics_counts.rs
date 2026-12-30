/// The numbers of Rapier bodies, colliders and impulse joints in a physics world. A body with a
/// drive adds its hidden body and the joint to it, and a soft body of cloth adds its hidden root
/// body.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhysicsCounts {
    pub bodies: usize,
    pub colliders: usize,
    pub joints: usize,
}
