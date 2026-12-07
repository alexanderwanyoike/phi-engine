use serde::{Deserialize, Serialize};

/// Determines who controls the pose of a physics body.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BodyKind {
    /// The scene sets the pose of a fixed object.
    #[default]
    Static,
    /// The game moves the body and physics uses its motion.
    Kinematic,
    /// Physics moves the body.
    Dynamic,
}

/// Movement settings for a 2D or 3D physics body.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Body {
    pub kind: BodyKind,
    pub linear_damping: f32,
    pub angular_damping: f32,
    pub gravity_scale: f32,
    /// Enables continuous collision detection for fast movement.
    pub ccd: bool,
    pub lock_rotation: bool,
}

impl Default for Body {
    fn default() -> Self {
        Self {
            kind: BodyKind::Static,
            linear_damping: 0.0,
            angular_damping: 0.0,
            gravity_scale: 1.0,
            ccd: false,
            lock_rotation: false,
        }
    }
}
