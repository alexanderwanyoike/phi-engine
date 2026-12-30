use serde::{Deserialize, Serialize};

/// How `moveAndSlide` moves a character.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MotionMode {
    /// The character has a floor, walls and a ceiling, takes steps and snaps to the floor.
    #[default]
    Grounded,
    /// Each surface is a wall, as for a top-down or flying character.
    Floating,
}

/// Movement limits for a character in 2D or 3D. Distances use engine units.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CharacterBody {
    pub motion_mode: MotionMode,
    /// The steepest floor angle in radians.
    pub floor_max_angle: f32,
    pub floor_snap_length: f32,
    /// The gap that the character keeps between its collider and a surface.
    pub safe_margin: f32,
    pub max_step_height: f32,
    pub min_step_width: f32,
}

impl Default for CharacterBody {
    fn default() -> Self {
        // The floor angle and snap length use Godot's CharacterBody3D defaults (MIT).
        Self {
            motion_mode: MotionMode::Grounded,
            floor_max_angle: std::f32::consts::FRAC_PI_4,
            floor_snap_length: 0.1,
            // Rapier's character-offset example uses this gap (Apache 2.0).
            safe_margin: 0.01,
            max_step_height: 0.3,
            min_step_width: 0.1,
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum CharacterSettingsError {
    #[error("floorMaxAngle must be from 0 to pi/2, such as 0.7854. It got {0}.")]
    FloorMaxAngle(f32),
    #[error("floorSnapLength must be finite and nonnegative, such as 0.1. It got {0}.")]
    FloorSnapLength(f32),
    #[error("safeMargin must be positive and finite, such as 0.01. It got {0}.")]
    SafeMargin(f32),
    #[error("maxStepHeight must be finite and nonnegative, such as 0.3. It got {0}.")]
    MaxStepHeight(f32),
    #[error("minStepWidth must be finite and nonnegative, such as 0.1. It got {0}.")]
    MinStepWidth(f32),
}

impl CharacterSettingsError {
    pub(crate) fn field(&self) -> &'static str {
        match self {
            Self::FloorMaxAngle(_) => "floor_max_angle",
            Self::FloorSnapLength(_) => "floor_snap_length",
            Self::SafeMargin(_) => "safe_margin",
            Self::MaxStepHeight(_) => "max_step_height",
            Self::MinStepWidth(_) => "min_step_width",
        }
    }
}

impl CharacterBody {
    pub fn validate(&self) -> Result<(), CharacterSettingsError> {
        let nonnegative = |value: f32| value.is_finite() && value >= 0.0;
        if !nonnegative(self.floor_max_angle) || self.floor_max_angle > std::f32::consts::FRAC_PI_2
        {
            return Err(CharacterSettingsError::FloorMaxAngle(self.floor_max_angle));
        }
        if !nonnegative(self.floor_snap_length) {
            return Err(CharacterSettingsError::FloorSnapLength(
                self.floor_snap_length,
            ));
        }
        if !self.safe_margin.is_finite() || self.safe_margin <= 0.0 {
            return Err(CharacterSettingsError::SafeMargin(self.safe_margin));
        }
        if !nonnegative(self.max_step_height) {
            return Err(CharacterSettingsError::MaxStepHeight(self.max_step_height));
        }
        if !nonnegative(self.min_step_width) {
            return Err(CharacterSettingsError::MinStepWidth(self.min_step_width));
        }
        Ok(())
    }
}
