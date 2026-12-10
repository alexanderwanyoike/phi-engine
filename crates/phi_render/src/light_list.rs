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

struct PreparedLight {
    min: Vec3,
    max: Vec3,
    position: Vec3,
    range_sq: f32,
    spot: Option<(Vec3, f32, f32)>, // (unit_dir, cos_outer, sin_outer)
    index: u8,
}

impl LightList {
    /// The point and spot light list of each mesh, in the order of the meshes. A light is
    /// in a mesh list when its range reaches the box, its intensity is not 0, and its
    /// spot cone can reach the box.
    pub fn for_frame(frame: &FrameDesc) -> Vec<Self> {
        if frame.meshes.is_empty() {
            return Vec::new();
        }
        let prepared: Vec<PreparedLight> = frame
            .local_lights()
            .take(MAX_FRAME_LIGHTS)
            .enumerate()
            .filter_map(|(idx, light)| {
                let valid = light.intensity != 0.0 && light.range > 0.0;
                if !valid {
                    return None;
                }
                let r = Vec3::splat(light.range);
                let spot = light.spot.and_then(|(direction, cone)| {
                    let dir = direction.normalize_or_zero();
                    if dir == Vec3::ZERO {
                        None
                    } else {
                        let sin_outer = (1.0 - cone.cos_outer * cone.cos_outer).max(0.0).sqrt();
                        Some((dir, cone.cos_outer, sin_outer))
                    }
                });
                Some(PreparedLight {
                    min: light.position - r,
                    max: light.position + r,
                    position: light.position,
                    range_sq: light.range * light.range,
                    spot,
                    index: idx as u8,
                })
            })
            .collect();
        if prepared.is_empty() {
            return vec![Self::default(); frame.meshes.len()];
        }
        Self::for_prepared_lights(&frame.meshes, &prepared, &frame.assets)
    }

    fn for_prepared_lights(
        meshes: &[MeshInstanceDesc],
        lights: &[PreparedLight],
        assets: &RenderAssets,
    ) -> Vec<Self> {
        let mut out = Vec::with_capacity(meshes.len());
        for mesh in meshes {
            let Some((min, max)) = world_box(mesh, assets) else {
                out.push(Self::default());
                continue;
            };
            let mut list = Self::default();
            for light in lights {
                // Fast AABB rejection before exact sphere-box / spot-cone test.
                if max.x <= light.min.x
                    || min.x >= light.max.x
                    || max.y <= light.min.y
                    || min.y >= light.max.y
                    || max.z <= light.min.z
                    || min.z >= light.max.z
                {
                    continue;
                }
                let nearest = light.position.clamp(min, max);
                let in_range = nearest.distance_squared(light.position) < light.range_sq;
                if !in_range {
                    continue;
                }
                if let Some((direction, cos_outer, sin_outer)) = light.spot {
                    let centre = (min + max) * 0.5 - light.position;
                    let radius = ((max - min) * 0.5).length();
                    let axial = centre.dot(direction);
                    let in_front = axial >= -radius;
                    if !in_front {
                        continue;
                    }
                    let radial = (centre - axial * direction).length();
                    let in_cone = radial * cos_outer - axial * sin_outer <= radius;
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
            out.push(list);
        }
        out
    }

    /// The indices of the lights, in the order of the frame.
    pub fn indices(&self) -> &[u8] {
        &self.indices[..usize::from(self.len)]
    }
}

/// The smallest box along the world axes that holds the box of the primitive after the
/// transform of the mesh.
#[inline]
fn world_box(mesh: &MeshInstanceDesc, assets: &RenderAssets) -> Option<(Vec3, Vec3)> {
    let (min, max) = mesh.bounds(assets)?;
    let centre = mesh.transform.transform_point3((min + max) * 0.5);
    let axes = Mat3::from_mat4(mesh.transform);
    let half = axes.abs() * ((max - min) * 0.5);
    Some((centre - half, centre + half))
}
