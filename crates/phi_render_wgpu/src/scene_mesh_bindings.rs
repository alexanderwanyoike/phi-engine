use phi_render::RenderLevel;

use crate::{joint_buffer::JointBuffer, sky_light::SkyLight};

/// Group zero of the forward and AO vertex passes.
pub(crate) struct SceneMeshBindings {
    pub(crate) layouts: [wgpu::BindGroupLayout; 2],
    groups: [wgpu::BindGroup; 2],
}

impl SceneMeshBindings {
    pub(crate) fn layouts(device: &wgpu::Device, level: RenderLevel) -> [wgpu::BindGroupLayout; 2] {
        [false, true].map(|skinned| {
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("phi_scene3d_bgl"),
                entries: &[
                    uniform_layout(0, wgpu::ShaderStages::VERTEX_FRAGMENT),
                    uniform_layout(1, wgpu::ShaderStages::FRAGMENT),
                ]
                .into_iter()
                .chain(SkyLight::sample_layout_entries())
                .chain(skinned.then(|| JointBuffer::layout_entry(level)))
                .collect::<Vec<_>>(),
            })
        })
    }

    pub(crate) fn new(
        device: &wgpu::Device,
        scene: &wgpu::Buffer,
        lights: &wgpu::Buffer,
        sky: &SkyLight,
        joints: &JointBuffer,
        layouts: [wgpu::BindGroupLayout; 2],
    ) -> Self {
        let groups = [false, true].map(|skinned| {
            scene_group(
                device,
                &layouts[usize::from(skinned)],
                scene,
                lights,
                sky,
                skinned.then_some(joints),
            )
        });
        Self { layouts, groups }
    }

    pub(crate) fn replace_skin_group(
        &mut self,
        device: &wgpu::Device,
        scene: &wgpu::Buffer,
        lights: &wgpu::Buffer,
        sky: &SkyLight,
        joints: &JointBuffer,
    ) {
        self.groups[1] = scene_group(device, &self.layouts[1], scene, lights, sky, Some(joints));
    }

    pub(crate) fn bind(&self, pass: &mut wgpu::RenderPass<'_>, joint_offset: Option<u32>) {
        match joint_offset {
            Some(offset) => pass.set_bind_group(0, &self.groups[1], &[offset]),
            None => pass.set_bind_group(0, &self.groups[0], &[]),
        }
    }
}

fn uniform_layout(binding: u32, visibility: wgpu::ShaderStages) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

fn scene_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    scene: &wgpu::Buffer,
    lights: &wgpu::Buffer,
    sky: &SkyLight,
    joints: Option<&JointBuffer>,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("phi_scene3d_bg"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: scene.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: lights.as_entire_binding(),
            },
        ]
        .into_iter()
        .chain(sky.sample_entries())
        .chain(joints.map(JointBuffer::entry))
        .collect::<Vec<_>>(),
    })
}
