use phi_core::{Color, Vec3};
use phi_scene::LayerMask;

/// The 3D pass gives each point light at least this range.
const MIN_POINT_LIGHT_RANGE: f32 = 0.5;

/// A point light of a frame, at its position in the world.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PointLightDesc {
    pub position: Vec3,
    pub color: Color,
    pub intensity: f32,
    pub radius: f32,
    pub shadows: bool,
    pub shadow_depth_bias: f32,
    pub shadow_normal_bias: f32,
    /// The view layers whose meshes cast shadows from this light.
    pub shadow_caster_mask: LayerMask,
}

impl PointLightDesc {
    /// The distance from the light at which its light stops.
    pub fn range(&self) -> f32 {
        self.radius.max(MIN_POINT_LIGHT_RANGE)
    }
}
