use phi_render::RenderLevel;

use crate::{
    joint_buffer::JointBuffer,
    mesh_draw::{MeshBatches, MeshInstance3D, MAX_INSTANCES_3D},
    scene_mesh_bindings::SceneMeshBindings,
    sky_light::SkyLight,
};

use super::Scene3DUniform;

/// Each view has its own buffers because all writes finish before the frame goes to the GPU.
pub(super) struct ViewResources {
    pub(super) instance_buf: wgpu::Buffer,
    pub(super) scene_bindings: SceneMeshBindings,
    pub(super) joints: JointBuffer,
    scene_buf: wgpu::Buffer,
    /// The `SkyLight::binding_version` of the scene bindings.
    sky_version: u32,
}

impl ViewResources {
    pub(super) fn new(
        device: &wgpu::Device,
        lights: &wgpu::Buffer,
        sky: &SkyLight,
        level: RenderLevel,
        layouts: [wgpu::BindGroupLayout; 2],
    ) -> Self {
        let scene_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("phi_scene3d_buf"),
            size: std::mem::size_of::<Scene3DUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let joints = JointBuffer::new(device, level);
        let scene_bindings =
            SceneMeshBindings::new(device, &scene_buf, lights, sky, &joints, layouts);
        let instance_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("phi_instances_3d"),
            size: (MAX_INSTANCES_3D * std::mem::size_of::<MeshInstance3D>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self {
            instance_buf,
            scene_bindings,
            joints,
            scene_buf,
            sky_version: sky.binding_version(),
        }
    }

    pub(super) fn scene_buffer(&self) -> &wgpu::Buffer {
        &self.scene_buf
    }

    pub(super) fn upload(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        lights: &wgpu::Buffer,
        sky: &SkyLight,
        uniform: &Scene3DUniform,
        batches: &MeshBatches,
    ) -> bool {
        queue.write_buffer(&self.scene_buf, 0, bytemuck::bytes_of(uniform));
        let resized = self.joints.upload(device, queue, &batches.joints);
        if self.sky_version != sky.binding_version() {
            self.scene_bindings = SceneMeshBindings::new(
                device,
                &self.scene_buf,
                lights,
                sky,
                &self.joints,
                self.scene_bindings.layouts.clone(),
            );
            self.sky_version = sky.binding_version();
        } else if resized {
            self.scene_bindings.replace_skin_group(
                device,
                &self.scene_buf,
                lights,
                sky,
                &self.joints,
            );
        }
        if !batches.instances.is_empty() {
            queue.write_buffer(
                &self.instance_buf,
                0,
                bytemuck::cast_slice(&batches.instances),
            );
        }
        resized
    }
}
