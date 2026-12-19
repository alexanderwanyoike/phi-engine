use super::{SkyDepth, SkyTargets, SkyViewTarget};
use crate::{pass_3d::DEPTH_FORMAT, sampled_pipeline::SampledPipeline};

/// The pipelines of one sky shader for the scene target, and for the texture views when their
/// format is not the scene format. Each target has one pipeline for a pass with a depth target
/// and one for a 2D pass with none.
pub(super) struct SkyPipelines {
    scene: TargetPipelines,
    texture: Option<TargetPipelines>,
}

struct TargetPipelines {
    depth: SampledPipeline,
    flat: SampledPipeline,
}

impl TargetPipelines {
    fn new(
        device: &wgpu::Device,
        module: &wgpu::ShaderModule,
        layout: &wgpu::PipelineLayout,
        format: wgpu::TextureFormat,
        msaa4_available: bool,
    ) -> Self {
        let depth = Some(wgpu::DepthStencilState {
            format: DEPTH_FORMAT,
            depth_write_enabled: Some(false),
            depth_compare: Some(wgpu::CompareFunction::LessEqual),
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
        });
        Self {
            depth: pipeline(device, module, layout, format, depth, msaa4_available),
            flat: pipeline(device, module, layout, format, None, msaa4_available),
        }
    }
}

impl SkyPipelines {
    pub(super) fn new(
        device: &wgpu::Device,
        module: &wgpu::ShaderModule,
        layout: &wgpu::PipelineLayout,
        targets: SkyTargets,
    ) -> Self {
        Self {
            scene: TargetPipelines::new(
                device,
                module,
                layout,
                targets.scene,
                targets.msaa4_available,
            ),
            texture: targets
                .texture
                .map(|format| TargetPipelines::new(device, module, layout, format, false)),
        }
    }

    /// The pipeline for the target of the view and the depth of the pass.
    pub(super) fn for_target(&self, target: SkyViewTarget, depth: SkyDepth) -> &SampledPipeline {
        let pipelines = match target {
            SkyViewTarget::Scene | SkyViewTarget::Scene2D => &self.scene,
            SkyViewTarget::Texture(_) => self.texture.as_ref().unwrap_or(&self.scene),
        };
        match depth {
            SkyDepth::Tested => &pipelines.depth,
            SkyDepth::NoTarget => &pipelines.flat,
        }
    }
}

/// A sky pipeline that draws behind the meshes or the sprites of a view.
fn pipeline(
    device: &wgpu::Device,
    module: &wgpu::ShaderModule,
    layout: &wgpu::PipelineLayout,
    format: wgpu::TextureFormat,
    depth_stencil: Option<wgpu::DepthStencilState>,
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
            depth_stencil,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        },
        msaa4_available,
    )
}
