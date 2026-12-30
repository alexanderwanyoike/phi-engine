use phi_core::{Color, Vec3};
use phi_scene::LayerMask;

/// The directional light of a frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SunDesc {
    pub direction: Vec3,
    pub color: Color,
    pub intensity: f32,
    pub shadows: bool,
    pub shadow_depth_bias: f32,
    pub shadow_normal_bias: f32,
    /// The view layers whose meshes cast shadows from this light.
    pub shadow_caster_mask: LayerMask,
}
