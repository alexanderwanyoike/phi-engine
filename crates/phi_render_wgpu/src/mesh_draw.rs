use std::collections::HashMap;
use std::ops::Range;

use bytemuck::{Pod, Zeroable};
use phi_core::{Mat4, Vec3};
use phi_render::{
    mesh_world_box, FrameDesc, LightList, MeshInstanceDesc, PreparedLights, MAX_MESH_LIGHTS,
};
use phi_scene::{AlphaMode, MeshSource3D};

use crate::frustum::Frustum;
use crate::mesh_store::MeshStore;

pub(crate) const MAX_INSTANCES_3D: usize = 4096;
const _: () = assert!(MAX_MESH_LIGHTS == 16);
const LIGHT_INDEX_WORDS: usize = MAX_MESH_LIGHTS / 4;
const BUCKET_PRUNE_THRESHOLD: usize = 256;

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

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct MeshPass {
    pub(crate) cull: MeshCull,
    pub(crate) transparent: bool,
}

pub(crate) struct MeshDrawRange {
    pub(crate) mesh: MeshSource3D,
    pub(crate) pass: MeshPass,
    pub(crate) instances: Range<u32>,
}

pub(crate) struct ShadowDrawRange {
    pub(crate) mesh: MeshSource3D,
    pub(crate) instances: Range<u32>,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(crate) struct MeshInstance3D {
    model: [[f32; 4]; 4],
    albedo: [f32; 4],
    emissive_str: [f32; 4],
    pbr_params: [f32; 4],
    light_indices: [u32; LIGHT_INDEX_WORDS],
    light_count: u32,
    alpha_flags: [u32; 2],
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
            light_count: lights.indices().len() as u32,
            alpha_flags: [
                match material.alpha_mode {
                    AlphaMode::Opaque => 0,
                    AlphaMode::Mask => 1,
                    AlphaMode::Blend => 2,
                },
                u32::from(mirrored),
            ],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(crate) struct ShadowInstance3D {
    model: [[f32; 4]; 4],
}

#[derive(Default)]
pub(crate) struct MeshBatches {
    pub(crate) instances: Vec<MeshInstance3D>,
    pub(crate) ranges: Vec<MeshDrawRange>,
    pub(crate) shadow_instances: Vec<ShadowInstance3D>,
    pub(crate) shadow_slots: Vec<Vec<ShadowDrawRange>>,
    opaque_buckets: HashMap<(MeshSource3D, MeshCull), Vec<MeshInstance3D>>,
    transparent: Vec<(f32, MeshSource3D, MeshCull, MeshInstance3D)>,
    shadow_buckets: Vec<HashMap<MeshSource3D, Vec<ShadowInstance3D>>>,
}

impl MeshBatches {
    pub(crate) fn prepare(
        &mut self,
        frame: &FrameDesc,
        store: &MeshStore,
        view: Mat4,
        view_proj: Mat4,
        shadow_frustums: &[Frustum],
    ) {
        self.instances.clear();
        self.ranges.clear();
        self.shadow_instances.clear();
        self.transparent.clear();
        for bucket in self.opaque_buckets.values_mut() {
            bucket.clear();
        }
        let slot_count = shadow_frustums.len();
        if self.shadow_buckets.len() < slot_count {
            self.shadow_buckets.resize_with(slot_count, HashMap::new);
        }
        for slot_map in &mut self.shadow_buckets[..slot_count] {
            for bucket in slot_map.values_mut() {
                bucket.clear();
            }
        }
        if self.shadow_slots.len() < slot_count {
            self.shadow_slots.resize_with(slot_count, Vec::new);
        }
        for slot_draws in &mut self.shadow_slots {
            slot_draws.clear();
        }

        let camera_frustum = Frustum::from_clip_from_world(view_proj);
        let prepared_lights = PreparedLights::new(frame);

        for mesh in &frame.meshes {
            if store.get(mesh.mesh).is_none() {
                continue;
            }
            let world_box = mesh_world_box(mesh, &frame.assets);
            let box_extents = world_box.map(|(min, max)| ((min + max) * 0.5, (max - min) * 0.5));

            let in_camera = box_extents
                .is_none_or(|(centre, half)| camera_frustum.intersects_box(centre, half));
            if in_camera {
                let lights = world_box
                    .map(|(min, max)| prepared_lights.for_box(min, max))
                    .unwrap_or_default();
                let mirrored = mesh.transform.determinant() < 0.0;
                let cull = MeshCull::for_instance(mesh, mirrored);
                let instance = MeshInstance3D::new(mesh, &lights, mirrored);
                if mesh.material.alpha_mode == AlphaMode::Blend {
                    let world_center = box_extents
                        .map(|(centre, _)| centre)
                        .unwrap_or_else(|| mesh.transform.transform_point3(Vec3::ZERO));
                    let depth = view.transform_point3(world_center).z;
                    self.transparent.push((depth, mesh.mesh, cull, instance));
                } else {
                    self.opaque_buckets
                        .entry((mesh.mesh, cull))
                        .or_default()
                        .push(instance);
                }
            }

            if slot_count > 0 && mesh.casts_shadow() {
                let shadow_instance = ShadowInstance3D {
                    model: mesh.transform.to_cols_array_2d(),
                };
                for (slot_index, frustum) in shadow_frustums.iter().enumerate() {
                    let in_slot = box_extents
                        .is_none_or(|(centre, half)| frustum.intersects_box(centre, half));
                    if in_slot {
                        self.shadow_buckets[slot_index]
                            .entry(mesh.mesh)
                            .or_default()
                            .push(shadow_instance);
                    }
                }
            }
        }

        for (&(mesh, cull), bucket) in &self.opaque_buckets {
            if bucket.is_empty() {
                continue;
            }
            let start = self.instances.len() as u32;
            let remaining = MAX_INSTANCES_3D.saturating_sub(self.instances.len());
            let count = bucket.len().min(remaining);
            if count == 0 {
                break;
            }
            self.instances.extend_from_slice(&bucket[..count]);
            let end = self.instances.len() as u32;
            self.ranges.push(MeshDrawRange {
                mesh,
                pass: MeshPass {
                    cull,
                    transparent: false,
                },
                instances: start..end,
            });
        }

        // Bevy's Transparent3d phase draws from the farthest mesh to the nearest.
        self.transparent.sort_by(|a, b| a.0.total_cmp(&b.0));
        for &(_, mesh, cull, instance) in &self.transparent {
            if self.instances.len() >= MAX_INSTANCES_3D {
                break;
            }
            let start = self.instances.len() as u32;
            self.instances.push(instance);
            self.ranges.push(MeshDrawRange {
                mesh,
                pass: MeshPass {
                    cull,
                    transparent: true,
                },
                instances: start..start + 1,
            });
        }

        for (slot_index, slot_map) in self.shadow_buckets[..slot_count].iter().enumerate() {
            let slot_draws = &mut self.shadow_slots[slot_index];
            for (&mesh, bucket) in slot_map {
                if bucket.is_empty() {
                    continue;
                }
                let start = self.shadow_instances.len() as u32;
                self.shadow_instances.extend_from_slice(bucket);
                let end = self.shadow_instances.len() as u32;
                slot_draws.push(ShadowDrawRange {
                    mesh,
                    instances: start..end,
                });
            }
        }

        if self.opaque_buckets.len() > BUCKET_PRUNE_THRESHOLD {
            self.opaque_buckets.retain(|_, v| !v.is_empty());
        }
        for slot_map in &mut self.shadow_buckets[..slot_count] {
            if slot_map.len() > BUCKET_PRUNE_THRESHOLD {
                slot_map.retain(|_, v| !v.is_empty());
            }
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
