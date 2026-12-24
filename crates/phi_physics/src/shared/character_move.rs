use phi_core::Entity;
use phi_scene::{CharacterBody, CharacterSettingsError};

use super::dim::{Rot, Vect, MOVE_AND_SLIDE, POSITION_EXAMPLE, VALID_ROTATION, VELOCITY_EXAMPLE};

#[derive(Debug)]
pub struct CharacterMove {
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
pub struct SlideCollision {
    pub entity: Entity,
    pub point: Vect,
    pub normal: Vect,
}

#[derive(Debug)]
pub struct CharacterMovement {
    /// The new local position. Velocity and collision facts are in world space.
    pub position: Vect,
    pub velocity: Vect,
    pub floor_normal: Option<Vect>,
    pub wall_normal: Option<Vect>,
    pub on_ceiling: bool,
    pub collisions: Vec<SlideCollision>,
}

impl CharacterMovement {
    /// Adds a wall or a ceiling that the platform carried the character into. As in Godot, it
    /// sets a flag, but it does not change the velocity.
    pub(crate) fn add_carry_hit(&mut self, collision: SlideCollision, floor_threshold: f32) {
        let normal = collision.normal;
        if normal.y >= floor_threshold {
            return;
        }
        if normal.y <= -floor_threshold {
            self.on_ceiling = true;
        } else {
            self.wall_normal = Some(normal);
        }
        self.collisions.push(collision);
    }
}

#[derive(Debug, thiserror::Error)]
pub enum CharacterMoveError {
    #[error("{MOVE_AND_SLIDE} needs a character with a collider in physics. Entity {0:?} joins at the next sync.")]
    MissingCharacter(Entity),
    #[error("{MOVE_AND_SLIDE} needs a finite position, such as {POSITION_EXAMPLE}. It got {0:?}.")]
    InvalidPosition(Vect),
    #[error("{MOVE_AND_SLIDE} needs a finite velocity, such as {VELOCITY_EXAMPLE}. It got {0:?}.")]
    InvalidVelocity(Vect),
    #[error("{MOVE_AND_SLIDE} needs {VALID_ROTATION}. It got {0:?}.")]
    InvalidRotation(Rot),
    #[error("{MOVE_AND_SLIDE}: {0}")]
    InvalidSettings(#[from] CharacterSettingsError),
    #[error("{MOVE_AND_SLIDE} needs a positive fixed step time, such as 0.0167. It got {0}.")]
    InvalidFixedDt(f32),
    #[error("{MOVE_AND_SLIDE} cannot calculate the ground contact of entity {0:?}.")]
    UnsupportedGroundContact(Entity),
}
