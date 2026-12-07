use serde::{Deserialize, Serialize};

/// Movement limits for a character in 2D or 3D. Distances use engine units.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CharacterBody {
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
            floor_max_angle: std::f32::consts::FRAC_PI_4,
            floor_snap_length: 0.1,
            // Rapier's character-offset example uses this gap (Apache 2.0).
            safe_margin: 0.01,
            max_step_height: 0.3,
            min_step_width: 0.1,
        }
    }
}
