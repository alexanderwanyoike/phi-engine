use phi_core::Entity;
use phi_scene::{CharacterBody, CharacterSettingsError};

use crate::dim::{Rot, Vect};

#[derive(Debug)]
pub struct CharacterMove3D {
    pub entity: Entity,
    /// The local pose of the character in the script mirror.
    pub position: Vect,
    pub rotation: Rot,
    /// The requested velocity in world space.
    pub velocity: Vect,
    pub settings: CharacterBody,
    pub fixed_dt: f32,
}

#[derive(Debug)]
pub struct SlideCollision3D {
    pub entity: Entity,
    pub point: Vect,
    pub normal: Vect,
}

#[derive(Debug)]
pub struct CharacterMovement3D {
    /// The new local position. Velocity and collision facts are in world space.
    pub position: Vect,
    pub velocity: Vect,
    pub floor_normal: Option<Vect>,
    pub wall_normal: Option<Vect>,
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
    InvalidPosition(Vect),
    #[error(
        "CharacterBody3D.moveAndSlide needs a finite velocity, such as (0, 1, 0). It got {0:?}."
    )]
    InvalidVelocity(Vect),
    #[error(
        "CharacterBody3D.moveAndSlide needs a unit rotation, such as (0, 0, 0, 1). It got {0:?}."
    )]
    InvalidRotation(Rot),
    #[error("CharacterBody3D.moveAndSlide: {0}")]
    InvalidSettings(#[from] CharacterSettingsError),
    #[error("CharacterBody3D.moveAndSlide needs a positive fixed step time, such as 0.0167. It got {0}.")]
    InvalidFixedDt(f32),
    #[error("CharacterBody3D.moveAndSlide cannot calculate the ground contact of entity {0:?}.")]
    UnsupportedGroundContact(Entity),
}
