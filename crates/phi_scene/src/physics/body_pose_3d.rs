use phi_core::{Entity, Quat, Vec3};

/// The result of the most recent fixed simulation step for a dynamic body.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BodyPose3D {
    pub entity: Entity,
    pub position: Vec3,
    pub rotation: Quat,
    pub linear_velocity: Vec3,
    pub angular_velocity: Vec3,
}

/// Dynamic body poses in entity index order, available to the script bridge.
#[derive(Debug, Default)]
pub struct BodyPoses3D(pub Vec<BodyPose3D>);
