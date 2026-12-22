use std::ops::Range;

use phi_scene::TextureLink;

use crate::engine_shaders::EngineShaders;
use crate::ui_batch::UiImageInstance;
use crate::ui_images::UiImages;

/// The image pipeline of one target format and the image instances that it draws.
pub(crate) struct UiImagePass {
    pipeline: wgpu::RenderPipeline,
    instances: wgpu::Buffer,
}

impl UiImagePass {
    pub(crate) fn new(
        device: &wgpu::Device,
        shaders: &EngineShaders,
        format: wgpu::TextureFormat,
        screen: &wgpu::BindGroupLayout,
        images: &UiImages,
    ) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("phi_ui_image_shader"),
            source: wgpu::ShaderSource::Wgsl(shaders.ui_image.into()),
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("phi_ui_image_layout"),
            bind_group_layouts: &[
                Some(screen),
                Some(images.tone_layout()),
                Some(images.layout()),
            ],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("phi_ui_image_pipeline"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<UiImageInstance>() as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &UiImageInstance::ATTRIBUTES,
                })],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        Self {
            pipeline,
            instances: instance_buffer(device, 64),
        }
    }

    pub(crate) fn write_instances(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        instances: &[UiImageInstance],
    ) {
        if instances.is_empty() {
            return;
        }
        let capacity = self.instances.size() as usize / std::mem::size_of::<UiImageInstance>();
        if instances.len() > capacity {
            self.instances = instance_buffer(device, instances.len().next_power_of_two());
        }
        queue.write_buffer(&self.instances, 0, bytemuck::cast_slice(instances));
    }

    pub(crate) fn draw(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        screen: &wgpu::BindGroup,
        images: &UiImages,
        link: TextureLink,
        instances: Range<u32>,
    ) {
        if let Some(group) = images.group(link) {
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, screen, &[]);
            pass.set_bind_group(1, images.tone(), &[]);
            pass.set_bind_group(2, group, &[]);
            pass.set_vertex_buffer(0, self.instances.slice(..));
            pass.draw(0..6, instances);
        }
    }
}

fn instance_buffer(device: &wgpu::Device, capacity: usize) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("phi_ui_images"),
        size: (capacity * std::mem::size_of::<UiImageInstance>()) as u64,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}
