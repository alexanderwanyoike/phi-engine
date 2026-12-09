use bytemuck::{Pod, Zeroable};
use phi_render::{FrameDesc, RenderLevel, ShadowQuality};

use crate::shadow_atlas_layout::{ShadowAtlasLayout, ShadowSlot};
use crate::sun_projection::SunProjection;

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct ShadowUniform {
    clip_from_world: [[f32; 4]; 4],
    atlas: [f32; 4],
    bias_quality: [f32; 4],
}

pub(crate) struct SunShadowPass {
    buffer: wgpu::Buffer,
    depth_group: wgpu::BindGroup,
    depth_pipeline: wgpu::RenderPipeline,
    pub(crate) sample_layout: wgpu::BindGroupLayout,
    pub(crate) sample_group: wgpu::BindGroup,
    sampler: wgpu::Sampler,
    atlas: wgpu::TextureView,
    size: u32,
    slot: Option<ShadowSlot>,
}

impl SunShadowPass {
    pub(crate) fn new(
        device: &wgpu::Device,
        source: &str,
        vertices: &[Option<wgpu::VertexBufferLayout<'_>>],
    ) -> Self {
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("phi_sun_shadow_uniform"),
            size: std::mem::size_of::<ShadowUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let depth_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("phi_sun_shadow_depth_layout"),
            entries: &[uniform_entry(wgpu::ShaderStages::VERTEX)],
        });
        let depth_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("phi_sun_shadow_depth_group"),
            layout: &depth_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: buffer.as_entire_binding(),
            }],
        });
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("phi_sun_shadow_depth_shader"),
            source: wgpu::ShaderSource::Wgsl(source.into()),
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("phi_sun_shadow_depth_pipeline_layout"),
            bind_group_layouts: &[Some(&depth_layout)],
            immediate_size: 0,
        });
        let depth_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("phi_sun_shadow_depth_pipeline"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: vertices,
                compilation_options: Default::default(),
            },
            fragment: None,
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: FORMAT,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::LessEqual),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });

        let sample_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("phi_sun_shadow_sample_layout"),
            entries: &[
                uniform_entry(wgpu::ShaderStages::FRAGMENT),
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Depth,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison),
                    count: None,
                },
            ],
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("phi_sun_shadow_compare"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..Default::default()
        });
        let size = 1;
        let atlas = make_atlas(device, size);
        let sample_group = sample_group(device, &sample_layout, &buffer, &atlas, &sampler);
        Self {
            buffer,
            depth_group,
            depth_pipeline,
            sample_layout,
            sample_group,
            sampler,
            atlas,
            size,
            slot: None,
        }
    }

    pub(crate) fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frame: &FrameDesc,
        level: RenderLevel,
        aspect: f32,
    ) {
        self.slot = None;
        let quality = match frame.graphics.shadow_quality {
            ShadowQuality::Off => 0.0,
            ShadowQuality::Low => 1.0,
            ShadowQuality::High => 2.0,
        };
        let mut uniform = ShadowUniform::zeroed();
        if frame.sun.shadows && quality > 0.0 {
            let layout = ShadowAtlasLayout::new(
                level,
                frame.graphics.shadow_atlas_size,
                device.limits().max_texture_dimension_2d,
            );
            let cam = frame.camera_3d;
            if let Some((slot, projection)) = layout.sun_slot(0).and_then(|slot| {
                SunProjection::fit(frame, aspect, cam.near..cam.far, slot.side)
                    .map(|projection| (slot, projection))
            }) {
                self.resize(device, layout.side());
                self.slot = Some(slot);
                uniform = ShadowUniform {
                    clip_from_world: projection.clip_from_world.to_cols_array_2d(),
                    atlas: [
                        slot.origin[0] as f32,
                        slot.origin[1] as f32,
                        slot.side as f32,
                        (self.size as f32).recip(),
                    ],
                    bias_quality: [
                        projection.normal_offset(frame.sun.shadow_normal_bias),
                        frame.sun.shadow_depth_bias,
                        quality,
                        0.0,
                    ],
                };
            }
        }
        queue.write_buffer(&self.buffer, 0, bytemuck::bytes_of(&uniform));
    }

    pub(crate) fn begin<'a>(
        &self,
        encoder: &'a mut wgpu::CommandEncoder,
    ) -> Option<wgpu::RenderPass<'a>> {
        let slot = self.slot?;
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("phi_sun_shadow_depth_pass"),
            color_attachments: &[],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &self.atlas,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        pass.set_viewport(
            slot.origin[0] as f32,
            slot.origin[1] as f32,
            slot.side as f32,
            slot.side as f32,
            0.0,
            1.0,
        );
        pass.set_pipeline(&self.depth_pipeline);
        pass.set_bind_group(0, &self.depth_group, &[]);
        Some(pass)
    }

    fn resize(&mut self, device: &wgpu::Device, size: u32) {
        if size != self.size {
            self.atlas = make_atlas(device, size);
            self.sample_group = sample_group(
                device,
                &self.sample_layout,
                &self.buffer,
                &self.atlas,
                &self.sampler,
            );
            self.size = size;
        }
    }
}

fn uniform_entry(visibility: wgpu::ShaderStages) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding: 0,
        visibility,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: wgpu::BufferSize::new(std::mem::size_of::<ShadowUniform>() as u64),
        },
        count: None,
    }
}

fn make_atlas(device: &wgpu::Device, size: u32) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some("phi_shadow_atlas"),
            size: wgpu::Extent3d {
                width: size,
                height: size,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
        .create_view(&wgpu::TextureViewDescriptor::default())
}

fn sample_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    buffer: &wgpu::Buffer,
    atlas: &wgpu::TextureView,
    sampler: &wgpu::Sampler,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("phi_sun_shadow_sample_group"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(atlas),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::Sampler(sampler),
            },
        ],
    })
}
