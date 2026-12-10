//! The design of the light list for each object comes from the Compatibility renderer of
//! Godot Engine 4.4-stable (`drivers/gles3/rasterizer_scene_gles3.cpp`), MIT license.
//! THIRD_PARTY.md gives the entry, and docs/RENDERING.md gives the differences.

use glam::{Mat3, Vec3};

use crate::{FrameDesc, MeshInstanceDesc, RenderAssets};

/// The combined point and spot light limit for a frame.
pub const MAX_FRAME_LIGHTS: usize = 256;
const _: () = assert!(MAX_FRAME_LIGHTS <= 1 << u8::BITS);

/// The combined point and spot light limit for a mesh.
pub const MAX_MESH_LIGHTS: usize = 16;

/// The local lights that reach one mesh, as indices into the combined lights of the frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LightList {
    len: u8,
    indices: [u8; MAX_MESH_LIGHTS],
}

/// Precomputed per-frame local light bounds and cone parameters so culling against many
/// meshes avoids repeating light filtering, normalization, and trigonometry.
#[derive(Debug, Default)]
pub struct PreparedLights {
    lights: Vec<PreparedLight>,
}

#[derive(Debug, Clone, Copy)]
struct PreparedSpot {
    direction: Vec3,
    cos_outer: f32,
    sin_outer: f32,
}

#[derive(Debug, Clone, Copy)]
struct PreparedLight {
    index: u8,
    position: Vec3,
    range_sq: f32,
    min: Vec3,
    max: Vec3,
    spot: Option<PreparedSpot>,
}

impl PreparedLights {
    /// Precomputes culling data for the active local lights in `frame` (up to
    /// [`MAX_FRAME_LIGHTS`]).
    pub fn new(frame: &FrameDesc) -> Self {
        let mut lights = Vec::with_capacity(
            (frame.point_lights.len() + frame.spot_lights.len()).min(MAX_FRAME_LIGHTS),
        );
        for (light, index) in frame.local_lights().take(MAX_FRAME_LIGHTS).zip(0..=u8::MAX) {
            if light.intensity == 0.0 {
                continue;
            }
            let range = light.range.abs();
            let range_sq = range * range;
            let valid_range = range_sq > 0.0;
            if !valid_range {
                continue;
            }
            let extent = Vec3::splat(range);
            let spot = light.spot.and_then(|(direction, cone)| {
                let direction = direction.normalize_or_zero();
                if direction == Vec3::ZERO {
                    None
                } else {
                    let sin_outer = (1.0 - cone.cos_outer * cone.cos_outer).max(0.0).sqrt();
                    Some(PreparedSpot {
                        direction,
                        cos_outer: cone.cos_outer,
                        sin_outer,
                    })
                }
            });
            lights.push(PreparedLight {
                index,
                position: light.position,
                range_sq,
                min: light.position - extent,
                max: light.position + extent,
                spot,
            });
        }
        Self { lights }
    }

    /// Computes the local lights that reach the given world-space AABB.
    pub fn for_box(&self, min: Vec3, max: Vec3) -> LightList {
        let mut list = LightList::default();
        if self.lights.is_empty() {
            return list;
        }
        let mut box_sphere: Option<(Vec3, f32)> = None;
        for light in &self.lights {
            if max.x < light.min.x
                || min.x > light.max.x
                || max.y < light.min.y
                || min.y > light.max.y
                || max.z < light.min.z
                || min.z > light.max.z
            {
                continue;
            }
            let nearest = light.position.clamp(min, max);
            let in_range = nearest.distance_squared(light.position) < light.range_sq;
            if !in_range {
                continue;
            }
            if let Some(spot) = light.spot {
                let (box_centre, radius) = *box_sphere
                    .get_or_insert_with(|| ((min + max) * 0.5, ((max - min) * 0.5).length()));
                // The sphere around the box encloses the mesh. In the cone's axial plane the
                // signed distance from the sphere centre to the cone side must not exceed its radius.
                let centre = box_centre - light.position;
                let axial = centre.dot(spot.direction);
                let in_front = axial >= -radius;
                if !in_front {
                    continue;
                }
                let radial = (centre - axial * spot.direction).length();
                let in_cone = radial * spot.cos_outer - axial * spot.sin_outer <= radius;
                if !in_cone {
                    continue;
                }
            }
            list.indices[usize::from(list.len)] = light.index;
            list.len += 1;
            if usize::from(list.len) == MAX_MESH_LIGHTS {
                break;
            }
        }
        list
    }
}

impl LightList {
    /// The point and spot light list of each mesh, in the order of the meshes. A light is
    /// in a mesh list when its range reaches the box, its intensity is not 0, and its
    /// spot cone can reach the box.
    pub fn for_frame(frame: &FrameDesc) -> Vec<Self> {
        let prepared = PreparedLights::new(frame);
        frame
            .meshes
            .iter()
            .map(|mesh| {
                let Some((min, max)) = mesh_world_box(mesh, &frame.assets) else {
                    return Self::default();
                };
                prepared.for_box(min, max)
            })
            .collect()
    }

    /// The indices of the lights, in the order of the frame.
    pub fn indices(&self) -> &[u8] {
        &self.indices[..usize::from(self.len)]
    }
}

/// The smallest box along the world axes that holds the box of the primitive after the
/// transform of the mesh.
pub fn mesh_world_box(mesh: &MeshInstanceDesc, assets: &RenderAssets) -> Option<(Vec3, Vec3)> {
    let (min, max) = mesh.bounds(assets)?;
    let centre = mesh.transform.transform_point3((min + max) * 0.5);
    let axes = Mat3::from_mat4(mesh.transform);
    let half = axes.abs() * ((max - min) * 0.5);
    Some((centre - half, centre + half))
}
