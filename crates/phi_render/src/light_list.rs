//! The design of the light list for each object comes from the Compatibility renderer of
//! Godot Engine 4.4-stable (`drivers/gles3/rasterizer_scene_gles3.cpp`), MIT license.
//! THIRD_PARTY.md gives the entry, and docs/RENDERING.md gives the differences.

use glam::{Mat3, Vec3};

use crate::mesh_gen::primitive_bounds;
use crate::{FrameDesc, LocalLightDesc, MeshInstanceDesc, PointLightDesc};

/// The combined point and spot light limit for a frame.
pub const MAX_FRAME_LIGHTS: usize = 256;
const _: () = assert!(MAX_FRAME_LIGHTS <= 1 << u8::BITS);

/// The combined point and spot light limit for a mesh.
pub const MAX_MESH_LIGHTS: usize = 16;

pub const MAX_FRAME_POINT_LIGHTS: usize = MAX_FRAME_LIGHTS;
pub const MAX_MESH_POINT_LIGHTS: usize = MAX_MESH_LIGHTS;

/// The local lights that reach one mesh, as indices into the combined lights of the frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LightList {
    len: u8,
    indices: [u8; MAX_MESH_LIGHTS],
}

impl LightList {
    /// The light list of each mesh, in the order of the meshes. A light is in the list of a
    /// mesh when its range reaches the box, its intensity is not 0, and its spot cone
    /// can reach the box.
    pub fn for_each_mesh(meshes: &[MeshInstanceDesc], lights: &[PointLightDesc]) -> Vec<Self> {
        let lights: Vec<_> = lights
            .iter()
            .copied()
            .take(MAX_FRAME_LIGHTS)
            .map(LocalLightDesc::from)
            .collect();
        Self::for_local_lights(meshes, &lights)
    }

    /// The light lists of the frame, including both point and spot lights.
    pub fn for_frame(frame: &FrameDesc) -> Vec<Self> {
        let lights: Vec<_> = frame.local_lights().take(MAX_FRAME_LIGHTS).collect();
        Self::for_local_lights(&frame.meshes, &lights)
    }

    fn for_local_lights(meshes: &[MeshInstanceDesc], lights: &[LocalLightDesc]) -> Vec<Self> {
        meshes
            .iter()
            .map(|mesh| {
                let (min, max) = world_box(mesh);
                let mut list = Self::default();
                let reaching = lights
                    .iter()
                    .zip(0..=u8::MAX)
                    .filter(|(light, _)| light.intensity != 0.0 && reaches(light, min, max))
                    .take(MAX_MESH_LIGHTS);
                for (_, index) in reaching {
                    list.indices[usize::from(list.len)] = index;
                    list.len += 1;
                }
                list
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
fn world_box(mesh: &MeshInstanceDesc) -> (Vec3, Vec3) {
    let (min, max) = primitive_bounds(mesh.shape);
    let centre = mesh.transform.transform_point3((min + max) * 0.5);
    let axes = Mat3::from_mat4(mesh.transform);
    let half = axes.abs() * ((max - min) * 0.5);
    (centre - half, centre + half)
}

fn reaches(light: &LocalLightDesc, min: Vec3, max: Vec3) -> bool {
    let nearest = light.position.clamp(min, max);
    let reaches_range = nearest.distance_squared(light.position) < light.range * light.range;
    if !reaches_range {
        return false;
    }
    let Some((direction, cone)) = light.spot else {
        return true;
    };
    let direction = direction.normalize_or_zero();
    if direction == Vec3::ZERO {
        return true;
    }
    // The sphere around the box encloses the mesh. In the cone's axial plane the
    // signed distance from the sphere centre to the cone side must not exceed its radius.
    let centre = (min + max) * 0.5 - light.position;
    let radius = ((max - min) * 0.5).length();
    let axial = centre.dot(direction);
    let radial = (centre - axial * direction).length();
    let sin_outer = (1.0 - cone.cos_outer * cone.cos_outer).max(0.0).sqrt();
    axial >= -radius && radial * cone.cos_outer - axial * sin_outer <= radius
}
