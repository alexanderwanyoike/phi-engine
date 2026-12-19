use std::collections::HashMap;

use phi_core::Entity;
use phi_render::{Camera3DDesc, FrameDesc, MaterialShaderLayout, Msaa, RenderLevel};

use crate::{
    engine_shaders::EngineShaders, fragment_uniform, frame_textures::FrameTextures,
    pipeline_hdr::scene_bind_groups, sky_view::SkyView, RenderError,
};

#[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
mod sky_material;
mod sky_pipelines;
use sky_pipelines::SkyPipelines;

/// Draws the sky of the 3D views with the sky template.
pub(crate) struct SkyPass {
    view: wgpu::Buffer,
    group: wgpu::BindGroup,
    layout: wgpu::BindGroupLayout,
    /// The `SkyView` of each 3D texture view that clears to the sky.
    views: HashMap<Entity, (wgpu::Buffer, wgpu::BindGroup)>,
    pipelines: SkyPipelines,
    #[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
    game: sky_material::SkyMaterialPipelines,
}

#[derive(Clone, Copy)]
pub(crate) struct SkyTargets {
    pub(crate) scene: wgpu::TextureFormat,
    /// The format of the texture views, when it is not the scene format.
    pub(crate) texture: Option<wgpu::TextureFormat>,
    pub(crate) msaa4_available: bool,
    pub(crate) level: RenderLevel,
}

/// The view that draws its sky, and so its target.
#[derive(Clone, Copy)]
pub(crate) enum SkyViewTarget {
    Scene,
    Texture(Entity),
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
        Self {
            view,
            group,
            layout: layout.clone(),
            views: HashMap::new(),
            pipelines: SkyPipelines::new(device, &module, &pipeline_layout, targets),
            #[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
            game: sky_material::SkyMaterialPipelines::new(
                device,
                queue,
                sky_material::SkyMaterialTargets {
                    view_layout: layout,
                    forward_layout: forward.cloned(),
                    targets,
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

    /// Writes the `SkyView` of a 3D texture view. The ray uses the camera without its clip plane,
    /// because an oblique near plane would bend the sky.
    pub(crate) fn prepare_view(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        entity: Entity,
        (camera, aspect): (&Camera3DDesc, f32),
        frame: &FrameDesc,
    ) {
        let (buffer, _) = self.views.entry(entity).or_insert_with(|| {
            let buffer = SkyView::buffer(device, "phi_texture_sky_view");
            let group = fragment_uniform::group(device, &self.layout, &buffer);
            (buffer, group)
        });
        let view = SkyView::view(camera, aspect, frame);
        queue.write_buffer(buffer, 0, bytemuck::bytes_of(&view));
    }

    /// Keeps the `SkyView` of the texture views that `keep` gives.
    pub(crate) fn retain_views(&mut self, keep: impl Fn(Entity) -> bool) {
        self.views.retain(|entity, _| keep(*entity));
    }

    /// Draws the sky behind the meshes.
    pub(crate) fn draw(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        samples: Msaa,
        target: SkyViewTarget,
        forward: Option<&wgpu::BindGroup>,
    ) {
        let (pipelines, params) = self.game_sky().unwrap_or((&self.pipelines, None));
        let group = match target {
            SkyViewTarget::Scene => &self.group,
            SkyViewTarget::Texture(entity) => &self.views[&entity].1,
        };
        rpass.set_pipeline(pipelines.for_target(target).for_samples(samples));
        rpass.set_bind_group(0, group, &[]);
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
    fn game_sky(&self) -> Option<(&SkyPipelines, Option<&wgpu::BindGroup>)> {
        self.game.ready()
    }

    #[cfg(not(any(target_arch = "wasm32", feature = "shader-composer")))]
    fn game_sky(&self) -> Option<(&SkyPipelines, Option<&wgpu::BindGroup>)> {
        None
    }
}
