//! The light list design comes from the Compatibility renderer of Godot Engine (MIT). See
//! THIRD_PARTY.md.

use glam::{Mat3, Vec3};

use crate::{MeshInstanceDesc, PointLightDesc};

/// The 3D pass sends this many point lights of a frame to the GPU, so that an 8-bit index
/// can name each one.
pub const MAX_FRAME_POINT_LIGHTS: usize = 256;

/// A mesh gets this many point lights at most.
pub const MAX_MESH_POINT_LIGHTS: usize = 16;

/// Each primitive of `mesh_gen` fits in a cube from -0.5 to 0.5 on each axis.
const PRIMITIVE_HALF_SIZE: f32 = 0.5;

/// The point lights that reach one mesh, as indices into the point lights of the frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LightList {
    len: u8,
    indices: [u8; MAX_MESH_POINT_LIGHTS],
}

impl LightList {
    /// The light list of each mesh, in the order of the meshes. A light is in the list of a
    /// mesh when its range reaches the box around the mesh and its intensity is not 0.
    pub fn for_each_mesh(meshes: &[MeshInstanceDesc], lights: &[PointLightDesc]) -> Vec<Self> {
        let lights = &lights[..lights.len().min(MAX_FRAME_POINT_LIGHTS)];
        meshes
            .iter()
            .map(|mesh| {
                let (min, max) = world_box(mesh);
                let mut list = Self::default();
                let reaching = lights
                    .iter()
                    .enumerate()
                    .filter(|(_, light)| light.intensity != 0.0 && reaches(light, min, max))
                    .take(MAX_MESH_POINT_LIGHTS);
                for (index, _) in reaching {
                    list.indices[usize::from(list.len)] = index as u8;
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

/// The smallest box along the world axes that holds the mesh.
fn world_box(mesh: &MeshInstanceDesc) -> (Vec3, Vec3) {
    let centre = mesh.transform.w_axis.truncate();
    let axes = Mat3::from_mat4(mesh.transform);
    let half = (axes.x_axis.abs() + axes.y_axis.abs() + axes.z_axis.abs()) * PRIMITIVE_HALF_SIZE;
    (centre - half, centre + half)
}

fn reaches(light: &PointLightDesc, min: Vec3, max: Vec3) -> bool {
    let nearest = light.position.clamp(min, max);
    nearest.distance_squared(light.position) < light.range() * light.range()
}
