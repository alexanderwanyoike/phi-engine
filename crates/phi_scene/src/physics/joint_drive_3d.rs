use phi_core::{Quat, Vec3};

/// A drive that pulls a dynamic body toward a pose with critical damping. `phi_ragdoll` writes it
/// on each powered part in each fixed step, and removes it from each entity with no `PoweredPart`.
/// `phi_physics` makes it a second Rapier joint with motors. For an entity with an enabled joint,
/// the pose is in the space of the joined body, and the locked axes of the joint take it too. For
/// any other entity, it is in the world.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JointDrive3D {
    pub position: Vec3,
    pub rotation: Quat,
    /// In hertz.
    pub frequency: f32,
    /// The target turns against the weight of the part and of the driven parts below it, so a
    /// still pose does not sag. It is false for a `HangingPart`.
    pub holds_weight: bool,
}
