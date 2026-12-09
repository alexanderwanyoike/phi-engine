use phi_core::{Color, Vec3};

/// The directional light of a frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SunDesc {
    pub direction: Vec3,
    pub color: Color,
    pub intensity: f32,
    pub shadows: bool,
    pub shadow_depth_bias: f32,
    pub shadow_normal_bias: f32,
}
