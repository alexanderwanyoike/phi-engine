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

/// The next point of a ribbon segment, from the second binding of the instance buffer.
const NEXT_POINT_ATTRIBUTES: [wgpu::VertexAttribute; 4] = wgpu::vertex_attr_array![
    4 => Float32x4, 5 => Float32x4, 6 => Float32x4, 7 => Float32x4
];

/// The `add` and `alpha` pipelines of quads and of ribbons for one target format.
pub(crate) struct BlendPipelines {
    add: SampledPipeline,
    alpha: SampledPipeline,
    ribbon_add: SampledPipeline,
    ribbon_alpha: SampledPipeline,
}

impl BlendPipelines {
    pub(crate) fn new(
        device: &wgpu::Device,
        shader: PipelineShader<'_>,
        format: wgpu::TextureFormat,
        depth: Option<wgpu::DepthStencilState>,
        msaa4_available: bool,
    ) -> Self {
        let target = PipelineTarget {
            format,
            depth,
            msaa4_available,
        };
        Self {
            add: pipeline(device, shader, &target, ParticleBlend::Add, false),
            alpha: pipeline(device, shader, &target, ParticleBlend::Alpha, false),
            ribbon_add: pipeline(device, shader, &target, ParticleBlend::Add, true),
            ribbon_alpha: pipeline(device, shader, &target, ParticleBlend::Alpha, true),
        }
    }

    pub(crate) fn get(&self, blend: ParticleBlend, ribbon: bool) -> &SampledPipeline {
        match (blend, ribbon) {
            (ParticleBlend::Add, false) => &self.add,
            (ParticleBlend::Alpha, false) => &self.alpha,
            (ParticleBlend::Add, true) => &self.ribbon_add,
            (ParticleBlend::Alpha, true) => &self.ribbon_alpha,
        }
    }
}

/// The colour and depth targets of a pipeline.
struct PipelineTarget {
    format: wgpu::TextureFormat,
    depth: Option<wgpu::DepthStencilState>,
    msaa4_available: bool,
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
    target: &PipelineTarget,
    blend: ParticleBlend,
    ribbon: bool,
) -> SampledPipeline {
    let label = match (blend, ribbon) {
        (ParticleBlend::Add, false) => "phi_particle_add_pipeline",
        (ParticleBlend::Alpha, false) => "phi_particle_alpha_pipeline",
        (ParticleBlend::Add, true) => "phi_particle_ribbon_add_pipeline",
        (ParticleBlend::Alpha, true) => "phi_particle_ribbon_alpha_pipeline",
    };
    let (fragment, blend) = match blend {
        ParticleBlend::Add => ("fs_main", ADD_BLENDING),
        ParticleBlend::Alpha => ("fs_alpha", wgpu::BlendState::ALPHA_BLENDING),
    };
    let vertex = if ribbon { "vs_ribbon" } else { "vs_main" };
    let instances = |attributes| {
        Some(wgpu::VertexBufferLayout {
            array_stride: size_of::<ParticleInstance>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes,
        })
    };
    let quad = [instances(&INSTANCE_ATTRIBUTES)];
    let segment = [
        instances(&INSTANCE_ATTRIBUTES),
        instances(&NEXT_POINT_ATTRIBUTES),
    ];
    SampledPipeline::new(
        device,
        wgpu::RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(layout),
            vertex: wgpu::VertexState {
                module: shader,
                entry_point: Some(vertex),
                buffers: if ribbon { &segment } else { &quad },
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: shader,
                entry_point: Some(fragment),
                targets: &[Some(wgpu::ColorTargetState {
                    format: target.format,
                    blend: Some(blend),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: target.depth.clone(),
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        },
        target.msaa4_available,
    )
}
