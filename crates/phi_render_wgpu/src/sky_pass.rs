use phi_render::{FrameDesc, MaterialShaderLayout, Msaa, RenderLevel};

use crate::{
    engine_shaders::EngineShaders, fragment_uniform, frame_textures::FrameTextures,
    pass_3d::DEPTH_FORMAT, pipeline_hdr::scene_bind_groups, sampled_pipeline::SampledPipeline,
    sky_view::SkyView, RenderError,
};

#[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
mod sky_material;

/// Draws the sky of the 3D views with the sky template.
pub(crate) struct SkyPass {
    view: wgpu::Buffer,
    group: wgpu::BindGroup,
    pipelines: SampledPipeline,
    texture_pipelines: Option<SampledPipeline>,
    #[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
    game: sky_material::SkyMaterialPipelines,
}

pub(crate) struct SkyTargets {
    pub(crate) scene: wgpu::TextureFormat,
    /// The format of the texture views, when it is not the scene format.
    pub(crate) texture: Option<wgpu::TextureFormat>,
    pub(crate) msaa4_available: bool,
    pub(crate) level: RenderLevel,
}

/// The target that a view draws its sky into.
#[derive(Clone, Copy)]
pub(crate) enum SkyViewTarget {
    Scene,
    Texture,
}

impl SkyPass {
    pub(crate) fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        shaders: &EngineShaders,
        forward: Option<&wgpu::BindGroupLayout>,
        targets: SkyTargets,
    ) -> Self {
        let view = SkyView::buffer(device, "phi_sky_view");
        let layout = fragment_uniform::layout(device, "phi_sky_view_layout");
        let group = fragment_uniform::group(device, &layout, &view);
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("phi_sky_shader"),
            source: wgpu::ShaderSource::Wgsl(shaders.sky.into()),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("phi_sky_layout"),
            bind_group_layouts: &scene_bind_groups(&layout, forward),
            immediate_size: 0,
        });
        #[cfg(not(any(target_arch = "wasm32", feature = "shader-composer")))]
        let _ = (queue, targets.level);
        let pipelines = |format, msaa4_available| {
            pipeline(device, &module, &pipeline_layout, format, msaa4_available)
        };
        Self {
            view,
            group,
            pipelines: pipelines(targets.scene, targets.msaa4_available),
            texture_pipelines: targets.texture.map(|format| pipelines(format, false)),
            #[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
            game: sky_material::SkyMaterialPipelines::new(
                device,
                queue,
                sky_material::SkyMaterialTargets {
                    view_layout: layout,
                    forward_layout: forward.cloned(),
                    format: targets.scene,
                    msaa4_available: targets.msaa4_available,
                    level: targets.level,
                },
            ),
        }
    }

    pub(crate) fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frame: &FrameDesc,
        aspect: f32,
        textures: &mut FrameTextures<'_>,
    ) -> Result<(), RenderError> {
        let view = SkyView::view(&frame.camera_3d, aspect, frame);
        queue.write_buffer(&self.view, 0, bytemuck::bytes_of(&view));
        #[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
        self.game.prepare(device, queue, frame, textures)?;
        #[cfg(not(any(target_arch = "wasm32", feature = "shader-composer")))]
        let _ = (device, textures);
        Ok(())
    }

    /// Draws the sky behind the meshes. A texture view uses the main view and the gradient until
    /// it gets its own.
    pub(crate) fn draw(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        samples: Msaa,
        target: SkyViewTarget,
        forward: Option<&wgpu::BindGroup>,
    ) {
        let game = match target {
            SkyViewTarget::Scene => self.game_sky(),
            SkyViewTarget::Texture => None,
        };
        let (pipelines, params) = game.unwrap_or_else(|| {
            let pipelines = match target {
                SkyViewTarget::Scene => &self.pipelines,
                SkyViewTarget::Texture => {
                    self.texture_pipelines.as_ref().unwrap_or(&self.pipelines)
                }
            };
            (pipelines, None)
        });
        rpass.set_pipeline(pipelines.for_samples(samples));
        rpass.set_bind_group(0, &self.group, &[]);
        if let Some(forward) = forward {
            rpass.set_bind_group(1, forward, &[]);
        }
        if let Some(params) = params {
            rpass.set_bind_group(MaterialShaderLayout::GROUP, params, &[]);
        }
        rpass.draw(0..3, 0..1);
    }

    /// `base` with the state of the game sky material.
    #[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
    pub(crate) fn states(&self, base: phi_render::MaterialStates) -> phi_render::MaterialStates {
        self.game.states(base)
    }

    #[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
    fn game_sky(&self) -> Option<(&SampledPipeline, Option<&wgpu::BindGroup>)> {
        self.game.ready()
    }

    #[cfg(not(any(target_arch = "wasm32", feature = "shader-composer")))]
    fn game_sky(&self) -> Option<(&SampledPipeline, Option<&wgpu::BindGroup>)> {
        None
    }
}

/// A sky pipeline that draws behind the meshes of a view.
fn pipeline(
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
