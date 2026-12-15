//! The design of the light list for each object comes from the Compatibility renderer of
//! Godot Engine 4.4-stable (`drivers/gles3/rasterizer_scene_gles3.cpp`), MIT license.
//! THIRD_PARTY.md gives the entry, and docs/RENDERING.md gives the differences.

use glam::Vec3;

use crate::{
    mesh_instance_desc::transform_box, FrameDesc, LocalLightDesc, MeshInstanceDesc, RenderAssets,
};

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

impl LightList {
    /// The point and spot light list of each mesh, in the order of the meshes. A light is
    /// in a mesh list when its range reaches the box, its intensity is not 0, and its
    /// spot cone can reach the box.
    pub fn for_frame(frame: &FrameDesc) -> Vec<Self> {
        if frame.meshes.is_empty() {
            return Vec::new();
        }
        // Keep the original indices because the shader reads the complete light buffer.
        let lights: Vec<_> = frame
            .local_lights()
            .take(MAX_FRAME_LIGHTS)
            .zip(0..=u8::MAX)
            .filter(|(light, _)| light.intensity != 0.0)
            .map(|(light, index)| (PreparedLight::new(light), index))
            .collect();
        frame
            .meshes
            .iter()
            .map(|mesh| {
                let Some((min, max)) = world_box(mesh, &frame.assets) else {
                    return Self::default();
                };
                let mut list = Self::default();
                let reaching = lights
                    .iter()
                    .filter(|(light, _)| reaches(light, min, max))
                    .take(MAX_MESH_LIGHTS);
                for &(_, index) in reaching {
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
fn world_box(mesh: &MeshInstanceDesc, assets: &RenderAssets) -> Option<(Vec3, Vec3)> {
    Some(transform_box(mesh.bounds(assets)?, mesh.transform))
}

struct PreparedLight {
    position: Vec3,
    range_squared: f32,
    spot: Option<PreparedSpot>,
}

struct PreparedSpot {
    direction: Vec3,
    cos_outer: f32,
    sin_outer: f32,
}

impl PreparedLight {
    fn new(light: LocalLightDesc) -> Self {
        let spot = light.spot.and_then(|(direction, cone)| {
            #[cfg(test)]
            tests::SPOT_PREPARATIONS.set(tests::SPOT_PREPARATIONS.get() + 1);
            let direction = direction.normalize_or_zero();
            (direction != Vec3::ZERO).then(|| PreparedSpot {
                direction,
                cos_outer: cone.cos_outer,
                sin_outer: (1.0 - cone.cos_outer * cone.cos_outer).max(0.0).sqrt(),
            })
        });
        Self {
            position: light.position,
            range_squared: light.range * light.range,
            spot,
        }
    }
}

fn reaches(light: &PreparedLight, min: Vec3, max: Vec3) -> bool {
    let nearest = light.position.clamp(min, max);
    let reaches_range = nearest.distance_squared(light.position) < light.range_squared;
    if !reaches_range {
        return false;
    }
    let Some(spot) = &light.spot else {
        return true;
    };
    let direction = spot.direction;
    // The sphere around the box encloses the mesh. In the cone's axial plane the
    // signed distance from the sphere centre to the cone side must not exceed its radius.
    let centre = (min + max) * 0.5 - light.position;
    let radius = ((max - min) * 0.5).length();
    let axial = centre.dot(direction);
    let radial = (centre - axial * direction).length();
    axial >= -radius && radial * spot.cos_outer - axial * spot.sin_outer <= radius
}

#[cfg(test)]
mod tests;
