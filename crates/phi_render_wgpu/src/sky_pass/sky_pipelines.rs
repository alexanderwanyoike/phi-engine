use super::{SkyTargets, SkyViewTarget};
use crate::{pass_3d::DEPTH_FORMAT, sampled_pipeline::SampledPipeline};

/// The pipelines of one sky shader: one for the scene target, and one for the texture views
/// when their format is not the scene format.
pub(super) struct SkyPipelines {
    scene: SampledPipeline,
    texture: Option<SampledPipeline>,
}

impl SkyPipelines {
    pub(super) fn new(
        device: &wgpu::Device,
        module: &wgpu::ShaderModule,
        layout: &wgpu::PipelineLayout,
        targets: SkyTargets,
    ) -> Self {
        Self {
            scene: pipeline(
                device,
                module,
                layout,
                targets.scene,
                targets.msaa4_available,
            ),
            texture: targets
                .texture
                .map(|format| pipeline(device, module, layout, format, false)),
        }
    }

    pub(super) fn for_target(&self, target: SkyViewTarget) -> &SampledPipeline {
        match target {
            SkyViewTarget::Scene => &self.scene,
            SkyViewTarget::Texture(_) => self.texture.as_ref().unwrap_or(&self.scene),
        }
    }
}

/// A sky pipeline that draws behind the meshes of a view.
pub(super) fn pipeline(
    device: &wgpu::Device,
    module: &wgpu::ShaderModule,
    layout: &wgpu::PipelineLayout,
    format: wgpu::TextureFormat,
    msaa4_available: bool,
) -> SampledPipeline {
    SampledPipeline::new(
        device,
        wgpu::RenderPipelineDescriptor {
            label: Some("phi_sky_pipeline"),
            layout: Some(layout),
            vertex: wgpu::VertexState {
                module,
                entry_point: Some("vs_sky"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module,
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
}
