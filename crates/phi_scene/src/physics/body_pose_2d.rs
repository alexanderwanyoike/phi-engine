use phi_core::{Entity, Vec2};

/// The local pose from the most recent fixed step for a dynamic body or a child character.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BodyPose2D {
    pub entity: Entity,
    pub position: Vec2,
    pub rotation: f32,
    pub linear_velocity: Vec2,
    pub angular_velocity: f32,
}

/// Physics body poses in entity index order, available to the script bridge.
#[derive(Debug, Default)]
pub struct BodyPoses2D(pub Vec<BodyPose2D>);
