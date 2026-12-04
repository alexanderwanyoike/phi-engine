use phi_core::Vec3;

/// The 3D view of a frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera3DDesc {
    pub position: Vec3,
    pub target: Vec3,
    pub up: Vec3,
    pub fov_y_degrees: f32,
    pub near: f32,
    pub far: f32,
}
