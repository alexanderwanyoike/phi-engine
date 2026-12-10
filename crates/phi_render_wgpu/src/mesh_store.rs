use std::collections::HashMap;
use std::sync::Arc;

use phi_render::{generate_primitive, FrameDesc, Vertex3D};
use phi_scene::{Mesh, MeshShape3D, MeshSource3D};
use wgpu::util::DeviceExt;

use crate::skin_vertex::SkinVertex;

pub(crate) struct GpuMesh {
    pub vb: wgpu::Buffer,
    pub skin_vb: Option<wgpu::Buffer>,
    pub ib: wgpu::Buffer,
    pub index_count: u32,
    pub index_format: wgpu::IndexFormat,
    asset: Option<(Arc<Mesh>, u32)>,
}

impl GpuMesh {
    fn upload<I: bytemuck::Pod>(
        device: &wgpu::Device,
        vertices: &[Vertex3D],
        indices: &[I],
        index_format: wgpu::IndexFormat,
        asset: Option<(Arc<Mesh>, u32)>,
    ) -> Self {
        let vb = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("phi_mesh3d_vb"),
            contents: bytemuck::cast_slice(vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });
        let ib = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("phi_mesh3d_ib"),
            contents: bytemuck::cast_slice(indices),
            usage: wgpu::BufferUsages::INDEX,
        });
        let skin_vb = asset
            .as_ref()
            .and_then(|(mesh, _)| SkinVertex::from_mesh(mesh))
            .map(|vertices| {
                device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("phi_skin_vb"),
                    contents: bytemuck::cast_slice(&vertices),
                    usage: wgpu::BufferUsages::VERTEX,
                })
            });
        Self {
            vb,
            skin_vb,
            ib,
            index_count: indices.len() as u32,
            index_format,
            asset,
        }
    }
}

/// Mesh buffers live in the renderer and only change when the asset version changes.
pub(crate) struct MeshStore {
    meshes: HashMap<MeshSource3D, GpuMesh>,
}

impl MeshStore {
    pub(crate) fn new(device: &wgpu::Device) -> Self {
        let mut meshes = HashMap::new();
        for shape in [
            MeshShape3D::Cube,
            MeshShape3D::Sphere,
            MeshShape3D::Plane,
            MeshShape3D::Cylinder,
            MeshShape3D::Pyramid,
        ] {
            let data = generate_primitive(shape);
            meshes.insert(
                MeshSource3D::Shape(shape),
                GpuMesh::upload(
                    device,
                    &data.vertices,
                    &data.indices,
                    wgpu::IndexFormat::Uint16,
                    None,
                ),
            );
        }
        Self { meshes }
    }

    pub(crate) fn prepare(&mut self, device: &wgpu::Device, frame: &FrameDesc) {
        self.meshes.retain(|source, gpu| match source {
            MeshSource3D::Shape(_) => true,
            MeshSource3D::Asset(handle) => gpu.asset.as_ref().is_some_and(|(mesh, version)| {
                frame.assets.meshes.version(*handle) == Some(*version)
                    && frame
                        .assets
                        .meshes
                        .get(*handle)
                        .is_some_and(|current| Arc::ptr_eq(current, mesh))
            }),
        });
        for instance in &frame.meshes {
            let MeshSource3D::Asset(handle) = instance.mesh else {
                continue;
            };
            if self.meshes.contains_key(&instance.mesh) {
                continue;
            }
            let (Some(mesh), Some(version)) = (
                frame.assets.meshes.get(handle),
                frame.assets.meshes.version(handle),
            ) else {
                continue;
            };
            self.meshes.insert(
                instance.mesh,
                GpuMesh::upload(
                    device,
                    &Vertex3D::from_mesh(mesh),
                    &mesh.indices,
                    wgpu::IndexFormat::Uint32,
                    Some((mesh.clone(), version)),
                ),
            );
        }
    }

    pub(crate) fn get(&self, source: MeshSource3D) -> Option<&GpuMesh> {
        self.meshes.get(&source)
    }
}
