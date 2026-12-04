use phi_core::{Color, Vec3};

/// The directional light of a frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SunDesc {
    pub direction: Vec3,
    pub color: Color,
    pub intensity: f32,
}
