use phi_core::{Mat4, Vec3};
use phi_scene::LayerMask;

/// The 3D view of a frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera3DDesc {
    pub position: Vec3,
    pub target: Vec3,
    pub up: Vec3,
    pub fov_y_degrees: f32,
    pub near: f32,
    pub far: f32,
    pub layer_mask: LayerMask,
}

/// The view and projection matrices and the frustum size for this projection.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraProjection {
    pub view: Mat4,
    pub projection: Mat4,
    pub aspect: f32,
    pub tangent: f32,
}

impl CameraProjection {
    /// Projects world points into clip space.
    pub fn view_projection(self) -> Mat4 {
        self.projection * self.view
    }
}

impl Camera3DDesc {
    /// The view matrix. It does not depend on the aspect ratio of the target.
    pub fn view(&self) -> Mat4 {
        Mat4::look_at_rh(self.position, self.target, self.up)
    }

    /// Calculates the perspective and frustum for the target aspect ratio.
    pub fn projection(&self, aspect: f32) -> CameraProjection {
        let aspect = aspect.max(0.1);
        let fov = self.fov_y_degrees.to_radians();
        CameraProjection {
            view: self.view(),
            projection: Mat4::perspective_rh(fov, aspect, self.near, self.far),
            aspect,
            tangent: (fov * 0.5).tan(),
        }
    }

    /// Projects world points into clip space for the target aspect ratio.
    pub fn view_projection(&self, aspect: f32) -> Mat4 {
        self.projection(aspect).view_projection()
    }
}
