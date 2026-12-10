use std::ops::Range;

use phi_core::{Mat4, Vec3};
use phi_render::{FrameDesc, MeshInstanceDesc, RenderAssets, ShadowQuality};

pub(crate) const MAX_CASCADES: usize = 4;
pub(crate) const OVERLAP_FACTOR: f32 = 0.8;

// Bevy 0.18.1, cascade.rs (MIT or Apache-2.0). See THIRD_PARTY.md.
pub(crate) fn cascade_depths(count: usize) -> impl Iterator<Item = Range<f32>> {
    const NEAR: f32 = 0.1;
    const FIRST_FAR: f32 = 10.0;
    const LAST_FAR: f32 = 150.0;

    let ratio = (LAST_FAR / FIRST_FAR).powf(1.0 / count.saturating_sub(1).max(1) as f32);
    let mut near = NEAR;
    (0..count).map(move |index| {
        let far = if index + 1 == count {
            LAST_FAR
        } else {
            FIRST_FAR * ratio.powi(index as i32)
        };
        let depth = near..far;
        near = far * OVERLAP_FACTOR;
        depth
    })
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct SunCascadeContext {
    light_from_world: Mat4,
    light_from_view: Mat4,
    tangent: f32,
    margin: f32,
    max_caster_z: f32,
}

impl SunCascadeContext {
    pub(crate) fn new(frame: &FrameDesc) -> Option<Self> {
        let camera = frame.camera_3d;
        let direction = frame.sun.direction.try_normalize()?;
        let light_up = if direction.y.abs() < 0.99 {
            Vec3::Y
        } else {
            Vec3::X
        };
        let light_from_world = Mat4::look_to_rh(Vec3::ZERO, direction, light_up);
        let world_from_view = Mat4::look_at_rh(camera.position, camera.target, camera.up).inverse();
        let light_from_view = light_from_world * world_from_view;
        let tangent = (camera.fov_y_degrees.to_radians() * 0.5).tan();
        // Reserve space for the snap, receiver offset and the comparison filter footprint.
        let filter_margin = if frame.graphics.shadow_quality == ShadowQuality::High {
            3.0
        } else {
            0.5
        };
        let margin = 1.0 + normal_bias_texels(frame.sun.shadow_normal_bias).abs() + filter_margin;
        let max_caster_z = frame
            .meshes
            .iter()
            .filter(|mesh| mesh.casts_shadow())
            .filter_map(|mesh| closest_depth(mesh, light_from_world, &frame.assets))
            .fold(f32::NEG_INFINITY, f32::max);
        Some(Self {
            light_from_world,
            light_from_view,
            tangent,
            margin,
            max_caster_z,
        })
    }

    pub(crate) fn fit_cascade(
        self,
        aspect: f32,
        depth: Range<f32>,
        resolution: u32,
    ) -> Option<SunProjection> {
        if depth.start <= 0.0 || depth.end <= depth.start || resolution <= 2 {
            return None;
        }
        let aspect = aspect.max(0.1);
        let corners = [depth.start, depth.end].into_iter().flat_map(|distance| {
            let h = distance * self.tangent;
            let w = h * aspect;
            [
                Vec3::new(-w, -h, -distance),
                Vec3::new(-w, h, -distance),
                Vec3::new(w, h, -distance),
                Vec3::new(w, -h, -distance),
            ]
        });
        let (min, max) = corners
            .map(|corner| self.light_from_view.transform_point3(corner))
            .fold(
                (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)),
                |(min, max), corner| (min.min(corner), max.max(corner)),
            );

        // One of the far-plane or body diagonals bounds the projection width at any camera angle.
        // Bevy 0.18.1, cascade.rs (MIT or Apache-2.0). See THIRD_PARTY.md.
        let far_plane = Vec3::new(
            2.0 * depth.end * self.tangent * aspect,
            2.0 * depth.end * self.tangent,
            0.0,
        );
        let sides = (depth.start + depth.end) * self.tangent;
        let diagonal = Vec3::new(sides * aspect, sides, depth.end - depth.start);
        let interior_fraction = 1.0 - 2.0 * self.margin / resolution as f32;
        if interior_fraction <= 0.0 {
            return None;
        }
        let diameter = (far_plane.length().max(diagonal.length()) / interior_fraction).ceil();
        if !min.is_finite() || !max.is_finite() || !diameter.is_finite() || diameter <= 0.0 {
            return None;
        }
        let texel_size = diameter / resolution as f32;
        // Move the box only by whole texels so sub-texel camera motion keeps the same grid.
        let centre = ((((min + max) * 0.5) / texel_size).floor()) * texel_size;
        let half = diameter * 0.5;
        let caster_near = max.z.max(self.max_caster_z);
        let clip_from_light = Mat4::orthographic_rh(
            centre.x - half,
            centre.x + half,
            centre.y - half,
            centre.y + half,
            -caster_near - 0.01,
            -min.z + 0.01,
        );
        Some(SunProjection {
            clip_from_world: clip_from_light * self.light_from_world,
            texel_size,
        })
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct SunProjection {
    pub(crate) clip_from_world: Mat4,
    pub(crate) texel_size: f32,
}

impl SunProjection {
    pub(crate) fn normal_offset(self, normal_bias: f32) -> f32 {
        self.texel_size * normal_bias_texels(normal_bias)
    }

    #[cfg(test)]
    pub(crate) fn fit(
        frame: &FrameDesc,
        aspect: f32,
        depth: Range<f32>,
        resolution: u32,
    ) -> Option<Self> {
        SunCascadeContext::new(frame)?.fit_cascade(aspect, depth, resolution)
    }
}

fn normal_bias_texels(normal_bias: f32) -> f32 {
    // Bevy 0.18.1 uses the longest distance across a texel (MIT or Apache-2.0).
    normal_bias * std::f32::consts::SQRT_2
}

fn closest_depth(
    mesh: &MeshInstanceDesc,
    light_from_world: Mat4,
    assets: &RenderAssets,
) -> Option<f32> {
    let (min, max) = mesh.bounds(assets)?;
    let transform = light_from_world * mesh.transform;
    let centre = transform.transform_point3((min + max) * 0.5).z;
    let axis = Vec3::new(transform.x_axis.z, transform.y_axis.z, transform.z_axis.z);
    Some(centre + axis.abs().dot((max - min) * 0.5))
}
