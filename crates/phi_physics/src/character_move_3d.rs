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
    #[error(
        "CharacterBody3D.moveAndSlide needs a finite position, such as (0, 0, 0). It got {0:?}."
    )]
    InvalidPosition(Vec3),
    #[error(
        "CharacterBody3D.moveAndSlide needs a finite velocity, such as (0, 1, 0). It got {0:?}."
    )]
    InvalidVelocity(Vec3),
    #[error(
        "CharacterBody3D.moveAndSlide needs a unit rotation, such as (0, 0, 0, 1). It got {0:?}."
    )]
    InvalidRotation(Quat),
    #[error("CharacterBody3D.moveAndSlide needs a positive safeMargin, such as 0.01. It got {0}.")]
    InvalidSafeMargin(f32),
    #[error("CharacterBody3D.moveAndSlide needs floorMaxAngle from 0 to pi/2, such as 0.7854. It got {0}.")]
    InvalidFloorMaxAngle(f32),
    #[error("CharacterBody3D.moveAndSlide needs a positive fixed step time, such as 0.0167. It got {0}.")]
    InvalidFixedDt(f32),
    #[error("CharacterBody3D.moveAndSlide cannot calculate the ground contact of entity {0:?}.")]
    UnsupportedGroundContact(Entity),
}
