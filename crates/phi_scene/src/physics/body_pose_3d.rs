use phi_core::{Entity, Quat, Vec3};

/// The local pose from the most recent fixed step for a dynamic body or a child character.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BodyPose3D {
    pub entity: Entity,
    pub position: Vec3,
    pub rotation: Quat,
    pub linear_velocity: Vec3,
    pub angular_velocity: Vec3,
}

/// Physics body poses in entity index order, available to the script bridge.
#[derive(Debug, Default)]
pub struct BodyPoses3D(pub Vec<BodyPose3D>);
