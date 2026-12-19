use bytemuck::{Pod, Zeroable};
use phi_core::Vec3;
use phi_render::{Camera3DDesc, FrameDesc, SunDesc};
use phi_scene::Environment;

/// The uniform of the sky template for one view or one face of the sky light cube.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub(crate) struct SkyView {
    inverse_view_projection: [[f32; 4]; 4],
    camera_position: [f32; 4],
    face_direction: [f32; 4],
    face_right: [f32; 4],
    face_down: [f32; 4],
    zenith: [f32; 4],
    horizon: [f32; 4],
    horizon_glow: [f32; 4],
    sun_direction: [f32; 4],
    sun_color: [f32; 4],
    plane: [f32; 4],
    time_scale: [f32; 4],
}

// The size of `SkyView` in material/sky.wesl.
const _: () = assert!(size_of::<SkyView>() == 240);

impl SkyView {
    /// A uniform buffer for one `SkyView`.
    pub(crate) fn buffer(device: &wgpu::Device, label: &str) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size: size_of::<Self>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    /// A face of the sky light cube. `scale` divides the colours, so Standard can keep them in
    /// 8-bit channels.
    pub(crate) fn face(
        [direction, right, down]: [Vec3; 3],
        environment: &Environment,
        sun: &SunDesc,
        scale: f32,
    ) -> Self {
        Self {
            face_direction: direction.extend(0.0).to_array(),
            face_right: right.extend(0.0).to_array(),
            face_down: down.extend(0.0).to_array(),
            time_scale: [0.0, scale, 0.0, 0.0],
            ..Self::sky(environment, sun)
        }
    }

    /// The main 3D view.
    pub(crate) fn view(camera: &Camera3DDesc, aspect: f32, frame: &FrameDesc) -> Self {
        let projection = camera.projection(aspect);
        // Only the rotation of the view, so a move of the camera does not change the ray.
        let mut rotation = projection.view;
        rotation.w_axis = phi_core::Vec4::W;
        Self {
            inverse_view_projection: (projection.projection * rotation)
                .inverse()
                .to_cols_array_2d(),
            camera_position: camera.position.extend(1.0).to_array(),
            time_scale: [frame.time, 1.0, 0.0, 0.0],
            ..Self::sky(&frame.environment, &frame.sun)
        }
    }

    fn sky(environment: &Environment, sun: &SunDesc) -> Self {
        let colour = |color: phi_core::Color| [color.r, color.g, color.b, 0.0];
        let to_sun = -sun.direction.normalize_or_zero();
        Self {
            zenith: colour(environment.sky_zenith),
            horizon: colour(environment.sky_horizon),
            horizon_glow: colour(environment.sky_horizon_glow),
            sun_direction: to_sun.extend(0.0).to_array(),
            sun_color: [
                sun.color.r * sun.intensity,
                sun.color.g * sun.intensity,
                sun.color.b * sun.intensity,
                0.0,
            ],
            ..Self::zeroed()
        }
    }
}

#[cfg(test)]
impl SkyView {
    /// The ray of `fs_sky` at a point in normalized device coordinates.
    pub(crate) fn view_ray(&self, ndc: phi_core::Vec2) -> Vec3 {
        let p = phi_core::Mat4::from_cols_array_2d(&self.inverse_view_projection)
            * phi_core::Vec4::new(ndc.x, ndc.y, 0.5, 1.0);
        (p.truncate() / p.w).normalize()
    }

    /// The ray of `fs_sky_light` at a face position from 0 to 1.
    pub(crate) fn face_ray(&self, screen: phi_core::Vec2) -> Vec3 {
        let p = screen * 2.0 - 1.0;
        let vector = |v: [f32; 4]| Vec3::new(v[0], v[1], v[2]);
        (vector(self.face_direction) + vector(self.face_right) * p.x + vector(self.face_down) * p.y)
            .normalize()
    }
}

#[cfg(test)]
mod tests;
