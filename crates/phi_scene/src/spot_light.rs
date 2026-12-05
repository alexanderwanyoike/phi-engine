use phi_core::Color;
use serde::{Deserialize, Serialize};

/// A light that shines along the local negative Z axis of its Transform3D.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SpotLight {
    pub color: Color,
    pub intensity: f32,
    pub range: f32,
    /// The half-angle of the fully lit cone, in radians.
    pub inner_angle: f32,
    /// The half-angle at which the light fades to zero, in radians.
    pub outer_angle: f32,
    #[serde(default)]
    pub shadows: bool,
}
