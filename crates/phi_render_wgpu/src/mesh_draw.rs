use std::ops::Range;

use bytemuck::{Pod, Zeroable};
use phi_core::{Mat4, Vec3};
use phi_render::{
    CameraProjection, FrameDesc, LightList, MeshInstanceDesc, SkinningError, SkinningWarnings,
    MAX_MESH_LIGHTS,
};
use phi_scene::{AlphaMode, LayerMask, MeshSource3D, TextureMapping};

use crate::first_seen_groups::FirstSeenGroups;
use crate::frustum::{Bounds, Frustum};
use crate::joint_buffer::{append_palette, JointMatrix};
use crate::material_bindings::DrawMaterial;
use crate::mesh_store::MeshStore;
use crate::shadow_view::ShadowView;

pub(crate) const MAX_INSTANCES_3D: usize = 4096;
const _: () = assert!(MAX_MESH_LIGHTS == 16);
const LIGHT_INDEX_WORDS: usize = MAX_MESH_LIGHTS / 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum MeshCull {
    Back,
    Front,
    None,
}

impl MeshCull {
    pub(crate) const ALL: [Self; 3] = [Self::Back, Self::Front, Self::None];

    pub(crate) fn face(self) -> Option<wgpu::Face> {
        match self {
            Self::Back => Some(wgpu::Face::Back),
            Self::Front => Some(wgpu::Face::Front),
            Self::None => None,
        }
    }

    fn for_instance(mesh: &MeshInstanceDesc, mirrored: bool) -> Self {
        if mesh.material.double_sided {
            Self::None
        } else if mirrored {
            Self::Front
        } else {
            Self::Back
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct MeshPass {
    pub(crate) cull: MeshCull,
    pub(crate) transparent: bool,
    pub(crate) visible: bool,
    pub(crate) material: DrawMaterial,
}

pub(crate) struct MeshDrawRange {
    pub(crate) mesh: MeshSource3D,
    pub(crate) pass: MeshPass,
    pub(crate) instances: Range<u32>,
    pub(crate) casters: Vec<(u64, Range<u32>)>,
    pub(crate) joint_offset: Option<u32>,
    /// The view depth of the mesh centre in a transparent range, for the far-to-near order with
    /// particles. Opaque ranges have 0.
    pub(crate) depth: f32,
}

/// Bits of `material_flags[0]`. docs/RENDERING.md gives the layout and the reason for it.
const ALPHA_MASK: u32 = 1;
const ALPHA_BLEND: u32 = 2;
const MIRRORED_FLAG: u32 = 1 << 2;
const SCREEN_MAPPING_FLAG: u32 = 1 << 3;
const UNLIT_FLAG: u32 = 1 << 4;
const NORMAL_MAP_FLAG: u32 = 1 << 5;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(crate) struct MeshInstance3D {
    model: [[f32; 4]; 4],
    albedo: [f32; 4],
    emissive_str: [f32; 4],
    pbr_params: [f32; 4],
    light_indices: [u32; LIGHT_INDEX_WORDS],
    material_flags: [u32; 4],
}

impl MeshInstance3D {
    fn new(mesh: &MeshInstanceDesc, lights: &LightList, mirrored: bool) -> Self {
        let material = mesh.material;
        Self {
            model: mesh.transform.to_cols_array_2d(),
            albedo: material.albedo.to_array(),
            emissive_str: [
                material.emissive.r,
                material.emissive.g,
                material.emissive.b,
                material.emissive_strength,
            ],
            pbr_params: [
                material.metallic,
                material.roughness,
                f32::from(u8::from(mesh.not_shadow_receiver)),
                material.alpha_cutoff,
            ],
            light_indices: packed_light_indices(lights),
            material_flags: [
                match material.alpha_mode {
                    AlphaMode::Opaque => 0,
                    AlphaMode::Mask => ALPHA_MASK,
                    AlphaMode::Blend => ALPHA_BLEND,
                } | if mirrored { MIRRORED_FLAG } else { 0 }
                    | if material.texture_mapping == TextureMapping::Screen {
                        SCREEN_MAPPING_FLAG
                    } else {
                        0
                    }
                    | if material.unlit { UNLIT_FLAG } else { 0 }
                    | if material.normal_texture.is_some() {
                        NORMAL_MAP_FLAG
                    } else {
                        0
                    },
                material.normal_scale.to_bits(),
                material.occlusion_strength.to_bits(),
                lights.indices().len() as u32,
            ],
        }
    }
}

pub(crate) struct MeshViewFilter<'a> {
    pub(crate) mask: LayerMask,
    pub(crate) shadow_views: &'a [ShadowView],
    pub(crate) bounds: &'a [Option<Bounds>],
}

impl MeshDrawRange {
    pub(crate) fn shadow_ranges(&self, slot: usize) -> impl Iterator<Item = Range<u32>> + '_ {
        self.casters
            .iter()
            .filter(move |(mask, _)| mask & (1 << slot) != 0)
            .map(|(_, instances)| instances.clone())
    }
}

pub(crate) struct MeshBatches {
    pub(crate) instances: Vec<MeshInstance3D>,
    pub(crate) ranges: Vec<MeshDrawRange>,
    pub(crate) joints: Vec<JointMatrix>,
}

impl MeshBatches {
    pub(crate) fn prepare(
        frame: &FrameDesc,
        store: &MeshStore,
        projection: CameraProjection,
        light_lists: &[LightList],
        warnings: &mut SkinningWarnings,
        filter: MeshViewFilter<'_>,
        mut include: impl FnMut(usize, &MeshInstanceDesc) -> bool,
    ) -> Self {
        let frustum = Frustum::new(projection.view_projection());
        let mut opaque = FirstSeenGroups::new();
        let mut shadow_opaque = FirstSeenGroups::new();
        let mut skinned = Vec::new();
        let mut shadow_skinned = Vec::new();
        let mut transparent = Vec::new();
        for (index, (mesh, lights)) in frame.meshes.iter().zip(light_lists).enumerate() {
            let in_layer = filter.mask.includes(mesh.layer_bit);
            let casts = mesh.casts_shadow();
            if !(in_layer || !filter.shadow_views.is_empty() && casts) || !include(index, mesh) {
                continue;
            }
            let bounds = &filter.bounds[index];
            let visible = in_layer && bounds.as_ref().is_none_or(|bounds| frustum.touches(bounds));
            let mut slots = 0_u64;
            if casts {
                for (slot, view) in filter.shadow_views.iter().enumerate() {
                    if view.casters.includes(mesh.layer_bit)
                        && bounds
                            .as_ref()
                            .is_none_or(|bounds| view.frustum.touches(bounds))
                    {
                        slots |= 1 << slot;
                    }
                }
            }
            if !visible && slots == 0 {
                continue;
            }
            let Some(gpu_mesh) = store.get(mesh.mesh) else {
                continue;
            };
            let joints = match mesh.skin {
                Some(skin) => {
                    let validated = skin.matrices(&frame.joint_matrices).and_then(|joints| {
                        gpu_mesh
                            .skin
                            .as_ref()
                            .ok_or(SkinningError::InvalidAttributes)?
                            .validate_range(joints.len())?;
                        Ok(joints)
                    });
                    match validated {
                        Ok(joints) => Some(joints),
                        Err(error) => {
                            warnings.warn_once(mesh.mesh, error);
                            continue;
                        }
                    }
                }
                None => None,
            };
            let mirrored = mesh.mirrored();
            let cull = MeshCull::for_instance(mesh, mirrored);
            let instance = MeshInstance3D::new(mesh, lights, mirrored);
            let material = DrawMaterial::for_mesh(frame, mesh, visible);
            if mesh.material.alpha_mode == AlphaMode::Blend {
                let center = mesh
                    .bounds(&frame.assets)
                    .map_or(Vec3::ZERO, |(min, max)| min * 0.5 + max * 0.5);
                let depth = projection
                    .view
                    .transform_point3(mesh.transform.transform_point3(center))
                    .z;
                transparent.push((depth, mesh.mesh, cull, material, instance, joints));
            } else {
                let (opaque, skinned) = if visible {
                    (&mut opaque, &mut skinned)
                } else {
                    (&mut shadow_opaque, &mut shadow_skinned)
                };
                if let Some(joints) = joints {
                    skinned.push((mesh.mesh, cull, material, instance, slots, joints));
                } else {
                    opaque.push((mesh.mesh, cull, material), (instance, slots));
                }
            }
        }

        let mut batches = Self {
            instances: Vec::new(),
            ranges: Vec::new(),
            joints: Vec::new(),
        };
        // The main view and its shadow-only draws share a buffer. Give visible meshes
        // the instance space first. Texture views have no shadow-only draws.
        for (visible, opaque, skinned) in [
            (true, opaque, skinned),
            (false, shadow_opaque, shadow_skinned),
        ] {
            for ((mesh, cull, material), instances) in opaque {
                batches.append(
                    mesh,
                    MeshPass {
                        cull,
                        material,
                        transparent: false,
                        visible,
                    },
                    instances,
                    None,
                    0.0,
                );
            }
            for (mesh, cull, material, instance, slots, joints) in skinned {
                batches.append(
                    mesh,
                    MeshPass {
                        cull,
                        material,
                        transparent: false,
                        visible,
                    },
                    [(instance, slots)],
                    Some(joints),
                    0.0,
                );
            }
            if visible {
                // Bevy's Transparent3d phase draws from the farthest mesh to the nearest.
                transparent.sort_by(|a, b| a.0.total_cmp(&b.0));
                for (depth, mesh, cull, material, instance, joints) in transparent.drain(..) {
                    batches.append(
                        mesh,
                        MeshPass {
                            cull,
                            material,
                            transparent: true,
                            visible,
                        },
                        [(instance, 0)],
                        joints,
                        depth,
                    );
                }
            }
        }
        batches
    }

    fn append(
        &mut self,
        mesh: MeshSource3D,
        pass: MeshPass,
        instances: impl IntoIterator<Item = (MeshInstance3D, u64)>,
        joints: Option<&[Mat4]>,
        depth: f32,
    ) {
        let start = self.instances.len() as u32;
        let mut casters: Vec<(u64, Range<u32>)> = Vec::new();
        for (instance, slots) in instances {
            if self.instances.len() >= MAX_INSTANCES_3D {
                break;
            }
            let index = self.instances.len() as u32;
            if slots != 0 {
                if let Some((_, last)) = casters
                    .last_mut()
                    .filter(|(mask, range)| *mask == slots && range.end == index)
                {
                    last.end += 1;
                } else {
                    casters.push((slots, index..index + 1));
                }
            }
            self.instances.push(instance);
        }
        let end = self.instances.len() as u32;
        if end > start {
            let joint_offset = joints.map(|joints| append_palette(&mut self.joints, joints));
            self.ranges.push(MeshDrawRange {
                mesh,
                pass,
                instances: start..end,
                casters,
                joint_offset,
                depth,
            });
        }
    }
}

// The design comes from Godot Engine 4.4-stable (MIT). See THIRD_PARTY.md.
fn packed_light_indices(light_list: &LightList) -> [u32; LIGHT_INDEX_WORDS] {
    let mut words = [0; LIGHT_INDEX_WORDS];
    for (i, &index) in light_list.indices().iter().enumerate() {
        words[i / 4] |= u32::from(index) << ((i % 4) * 8);
    }
    words
}

#[cfg(test)]
mod tests {
    use phi_core::Mat4;
    use phi_render::{LightList, MeshInstanceDesc};
    use phi_scene::{AlphaMode, Material3D, MeshShape3D, MeshSource3D, TextureMapping};

    use super::MeshInstance3D;

    #[test]
    fn material_flags_pack_alpha_mirror_screen_mapping_and_unlit_into_bits_of_x() {
        let mesh = MeshInstanceDesc {
            entity: None,
            mesh: MeshSource3D::Shape(MeshShape3D::Cube),
            transform: Mat4::IDENTITY,
            material: Material3D {
                alpha_mode: AlphaMode::Mask,
                texture_mapping: TextureMapping::Screen,
                unlit: true,
                ..Material3D::default()
            },
            not_shadow_caster: false,
            not_shadow_receiver: false,
            skin: None,
            layer_bit: 1,
        };

        let flags = MeshInstance3D::new(&mesh, &LightList::default(), true).material_flags;

        assert_eq!(
            flags,
            [1 | 4 | 8 | 16, 1.0_f32.to_bits(), 1.0_f32.to_bits(), 0]
        );
    }
}
