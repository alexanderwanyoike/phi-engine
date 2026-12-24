use phi_core::{Color, Vec3};
use phi_scene::LayerMask;

use crate::SpotCone;

/// A spot light of a frame, with its position and direction in world space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpotLightDesc {
    pub position: Vec3,
    pub direction: Vec3,
    pub color: Color,
    pub intensity: f32,
    pub range: f32,
    pub cone: SpotCone,
    pub shadows: bool,
    pub shadow_depth_bias: f32,
    pub shadow_normal_bias: f32,
    /// The view layers whose meshes cast shadows from this light.
    pub shadow_caster_mask: LayerMask,
}
