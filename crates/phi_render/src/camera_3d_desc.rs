use phi_core::{Mat4, Vec3};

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

impl Camera3DDesc {
    /// Projects world points into clip space for the target aspect ratio.
    pub fn view_projection(&self, aspect: f32) -> Mat4 {
        let view = Mat4::look_at_rh(self.position, self.target, self.up);
        let projection = Mat4::perspective_rh(
            self.fov_y_degrees.to_radians(),
            aspect.max(0.1),
            self.near,
            self.far,
        );
        projection * view
    }
}
