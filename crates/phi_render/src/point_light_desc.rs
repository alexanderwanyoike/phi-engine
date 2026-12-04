use phi_core::{Color, Vec3};

/// A point light of a frame, at its position in the world.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PointLightDesc {
    pub position: Vec3,
    pub color: Color,
    pub intensity: f32,
    pub radius: f32,
}
