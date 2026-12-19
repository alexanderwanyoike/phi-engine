use phi_render::{FrameDesc, Msaa};

use crate::{
    engine_shaders::EngineShaders, pass_3d::DEPTH_FORMAT, pipeline_hdr::scene_bind_groups,
    sampled_pipeline::SampledPipeline, sky_view::SkyView,
};

/// Draws the sky of the 3D views with the sky template.
pub(crate) struct SkyPass {
    view: wgpu::Buffer,
    group: wgpu::BindGroup,
    pipelines: SampledPipeline,
    texture_pipelines: Option<SampledPipeline>,
}

pub(crate) struct SkyTargets {
    pub(crate) scene: wgpu::TextureFormat,
    /// The format of the texture views, when it is not the scene format.
    pub(crate) texture: Option<wgpu::TextureFormat>,
    pub(crate) msaa4_available: bool,
}

impl SkyPass {
    pub(crate) fn new(
        device: &wgpu::Device,
        shaders: &EngineShaders,
        forward: Option<&wgpu::BindGroupLayout>,
        targets: SkyTargets,
    ) -> Self {
        let view = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("phi_sky_view"),
            size: size_of::<SkyView>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("phi_sky_view_layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("phi_sky_view_group"),
            layout: &layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: view.as_entire_binding(),
            }],
        });
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("phi_sky_shader"),
            source: wgpu::ShaderSource::Wgsl(shaders.sky.into()),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("phi_sky_layout"),
            bind_group_layouts: &scene_bind_groups(&layout, forward),
            immediate_size: 0,
        });
        let pipelines = |format, msaa4_available| {
            SampledPipeline::new(
                device,
                wgpu::RenderPipelineDescriptor {
                    label: Some("phi_sky_pipeline"),
                    layout: Some(&pipeline_layout),
                    vertex: wgpu::VertexState {
                        module: &module,
                        entry_point: Some("vs_sky"),
                        buffers: &[],
                        compilation_options: Default::default(),
                    },
                    fragment: Some(wgpu::FragmentState {
                        module: &module,
                        entry_point: Some("fs_sky"),
                        targets: &[Some(wgpu::ColorTargetState {
                            format,
                            blend: None,
                            write_mask: wgpu::ColorWrites::ALL,
                        })],
                        compilation_options: Default::default(),
                    }),
                    primitive: wgpu::PrimitiveState::default(),
                    depth_stencil: Some(wgpu::DepthStencilState {
                        format: DEPTH_FORMAT,
                        depth_write_enabled: Some(false),
                        depth_compare: Some(wgpu::CompareFunction::LessEqual),
                        stencil: wgpu::StencilState::default(),
                        bias: wgpu::DepthBiasState::default(),
                    }),
                    multisample: wgpu::MultisampleState::default(),
                    multiview_mask: None,
                    cache: None,
                },
                msaa4_available,
            )
        };
        Self {
            view,
            group,
            pipelines: pipelines(targets.scene, targets.msaa4_available),
            texture_pipelines: targets.texture.map(|format| pipelines(format, false)),
        }
    }

    pub(crate) fn prepare(&self, queue: &wgpu::Queue, frame: &FrameDesc, aspect: f32) {
        let view = SkyView::view(&frame.camera_3d, aspect, frame);
        queue.write_buffer(&self.view, 0, bytemuck::bytes_of(&view));
    }

    /// Draws the sky behind the meshes. A texture view uses the main view until it gets its own.
    pub(crate) fn draw(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        samples: Msaa,
        texture: bool,
        forward: Option<&wgpu::BindGroup>,
    ) {
        let pipelines = if texture {
            self.texture_pipelines.as_ref().unwrap_or(&self.pipelines)
        } else {
            &self.pipelines
        };
        rpass.set_pipeline(pipelines.for_samples(samples));
        rpass.set_bind_group(0, &self.group, &[]);
        if let Some(forward) = forward {
            rpass.set_bind_group(1, forward, &[]);
        }
        rpass.draw(0..3, 0..1);
    }
}
