use phi_core::{Entity, Quat, Vec3};

#[derive(Debug)]
pub struct CharacterMove3D {
    pub entity: Entity,
    /// The local pose of the character in the script mirror.
    pub position: Vec3,
    pub rotation: Quat,
    /// The requested velocity in world space.
    pub velocity: Vec3,
    pub safe_margin: f32,
    pub floor_max_angle: f32,
    pub fixed_dt: f32,
}

#[derive(Debug)]
pub struct SlideCollision3D {
    pub entity: Entity,
    pub point: Vec3,
    pub normal: Vec3,
}

#[derive(Debug)]
pub struct CharacterMovement3D {
    /// The new local position. Velocity and collision facts are in world space.
    pub position: Vec3,
    pub velocity: Vec3,
    pub floor_normal: Option<Vec3>,
    pub wall_normal: Option<Vec3>,
    pub on_ceiling: bool,
    pub collisions: Vec<SlideCollision3D>,
}

#[derive(Debug, thiserror::Error)]
pub enum CharacterMoveError {
    #[error("CharacterBody3D.moveAndSlide needs a character with a collider in physics. Entity {0:?} joins at the next sync.")]
    MissingCharacter(Entity),
    #[error("CharacterBody3D.moveAndSlide needs finite position and velocity, a unit rotation, positive safeMargin and fixed time, and a finite floorMaxAngle.")]
    InvalidMovement,
}
