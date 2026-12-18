use phi_scene::{ParticleBlend, ParticleInstance};

use crate::sampled_pipeline::SampledPipeline;

const ADD_BLENDING: wgpu::BlendState = wgpu::BlendState {
    color: wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::One,
        dst_factor: wgpu::BlendFactor::One,
        operation: wgpu::BlendOperation::Add,
    },
    alpha: wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::Zero,
        dst_factor: wgpu::BlendFactor::One,
        operation: wgpu::BlendOperation::Add,
    },
};

const INSTANCE_ATTRIBUTES: [wgpu::VertexAttribute; 4] = wgpu::vertex_attr_array![
    0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4
];

/// The `add` and `alpha` pipelines for one target format.
pub(crate) struct BlendPipelines {
    pub(crate) add: SampledPipeline,
    pub(crate) alpha: SampledPipeline,
}

impl BlendPipelines {
    pub(crate) fn new(
        device: &wgpu::Device,
        shader: PipelineShader<'_>,
        format: wgpu::TextureFormat,
        depth: Option<wgpu::DepthStencilState>,
        msaa4_available: bool,
    ) -> Self {
        Self {
            add: pipeline(
                device,
                shader,
                format,
                ParticleBlend::Add,
                depth.clone(),
                msaa4_available,
            ),
            alpha: pipeline(
                device,
                shader,
                format,
                ParticleBlend::Alpha,
                depth,
                msaa4_available,
            ),
        }
    }
}

/// The shader and pipeline layout of 2D or of 3D particles.
#[derive(Clone, Copy)]
pub(crate) struct PipelineShader<'a> {
    pub(crate) shader: &'a wgpu::ShaderModule,
    pub(crate) layout: &'a wgpu::PipelineLayout,
}

fn pipeline(
    device: &wgpu::Device,
    PipelineShader { shader, layout }: PipelineShader<'_>,
    format: wgpu::TextureFormat,
    blend: ParticleBlend,
    depth: Option<wgpu::DepthStencilState>,
    msaa4_available: bool,
) -> SampledPipeline {
    let (label, fragment, blend) = match blend {
        ParticleBlend::Add => ("phi_particle_add_pipeline", "fs_main", ADD_BLENDING),
        ParticleBlend::Alpha => (
            "phi_particle_alpha_pipeline",
            "fs_alpha",
            wgpu::BlendState::ALPHA_BLENDING,
        ),
    };
    SampledPipeline::new(
        device,
        wgpu::RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(layout),
            vertex: wgpu::VertexState {
                module: shader,
                entry_point: Some("vs_main"),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: size_of::<ParticleInstance>() as wgpu::BufferAddress,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &INSTANCE_ATTRIBUTES,
                })],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: shader,
                entry_point: Some(fragment),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(blend),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: depth,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        },
        msaa4_available,
    )
}
