use std::collections::HashMap;

use phi_core::Entity;
use phi_render::{
    Camera2DDesc, Camera3DDesc, FrameDesc, MaterialShaderLayout, MaterialStates, Msaa,
};

use crate::{
    engine_shaders::EngineShaders, fragment_uniform, frame_textures::FrameTextures,
    pipeline_hdr::scene_bind_groups, sky_light::GameSkyLight, sky_view::SkyView,
};

#[cfg(not(any(target_arch = "wasm32", feature = "shader-composer")))]
mod no_game_sky;
#[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
mod sky_material;
mod sky_pipelines;
#[cfg(not(any(target_arch = "wasm32", feature = "shader-composer")))]
use no_game_sky::NoGameSky as GameSky;
#[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
use sky_material::SkyMaterialPipelines as GameSky;
use sky_pipelines::SkyPipelines;

/// Draws the sky of the views with the sky template.
pub(crate) struct SkyPass {
    view: wgpu::Buffer,
    group: wgpu::BindGroup,
    view_2d: wgpu::Buffer,
    group_2d: wgpu::BindGroup,
    layout: wgpu::BindGroupLayout,
    /// The `SkyView` of each texture view that clears to the sky.
    views: HashMap<Entity, (wgpu::Buffer, wgpu::BindGroup)>,
    pipelines: SkyPipelines,
    game: GameSky,
}

#[derive(Clone, Copy)]
pub(crate) struct SkyTargets {
    pub(crate) scene: wgpu::TextureFormat,
    /// The format of the texture views, when it is not the scene format.
    pub(crate) texture: Option<wgpu::TextureFormat>,
    pub(crate) msaa4_available: bool,
}

/// Whether the pass that draws the sky has a depth target.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum SkyDepth {
    /// The sky draws behind the meshes with a depth test.
    Tested,
    /// A 2D pass with no depth target.
    NoTarget,
}

/// The view that draws its sky, and so its target.
#[derive(Clone, Copy)]
pub(crate) enum SkyViewTarget {
    Scene,
    /// The main 2D view of a frame with no 3D scene.
    Scene2D,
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
        let view_2d = SkyView::buffer(device, "phi_sky_view_2d");
        let group_2d = fragment_uniform::group(device, &layout, &view_2d);
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("phi_sky_shader"),
            source: wgpu::ShaderSource::Wgsl(shaders.sky.into()),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("phi_sky_layout"),
            bind_group_layouts: &scene_bind_groups(&layout, forward),
            immediate_size: 0,
        });
        Self {
            view,
            group,
            view_2d,
            group_2d,
            layout: layout.clone(),
            views: HashMap::new(),
            pipelines: SkyPipelines::new(device, &module, &pipeline_layout, targets),
            game: GameSky::new(
                device,
                queue,
                (layout, forward.cloned()),
                &targets,
                shaders.level,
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
    ) {
        let view = SkyView::view(&frame.camera_3d, aspect, frame);
        queue.write_buffer(&self.view, 0, bytemuck::bytes_of(&view));
        let view_2d = SkyView::view_2d(&frame.camera_2d.drawn(), aspect, frame);
        queue.write_buffer(&self.view_2d, 0, bytemuck::bytes_of(&view_2d));
        self.game.prepare(device, queue, frame, textures);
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
        let view = SkyView::view(camera, aspect, frame);
        self.write_view(device, queue, entity, &view);
    }

    /// Writes the `SkyView` of a 2D texture view.
    pub(crate) fn prepare_view_2d(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        entity: Entity,
        (camera, aspect): (&Camera2DDesc, f32),
        frame: &FrameDesc,
    ) {
        let view = SkyView::view_2d(camera, aspect, frame);
        self.write_view(device, queue, entity, &view);
    }

    fn write_view(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        entity: Entity,
        view: &SkyView,
    ) {
        let (buffer, _) = self.views.entry(entity).or_insert_with(|| {
            let buffer = SkyView::buffer(device, "phi_texture_sky_view");
            let group = fragment_uniform::group(device, &self.layout, &buffer);
            (buffer, group)
        });
        queue.write_buffer(buffer, 0, bytemuck::bytes_of(view));
    }

    /// Keeps the `SkyView` of the texture views that `keep` gives.
    pub(crate) fn retain_views(&mut self, keep: impl Fn(Entity) -> bool) {
        self.views.retain(|entity, _| keep(*entity));
    }

    /// Draws the sky behind the meshes or the sprites.
    pub(crate) fn draw(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        (samples, depth): (Msaa, SkyDepth),
        target: SkyViewTarget,
        forward: Option<&wgpu::BindGroup>,
    ) {
        let (pipelines, params) = self.game.ready().unwrap_or((&self.pipelines, None));
        let group = match target {
            SkyViewTarget::Scene => &self.group,
            SkyViewTarget::Scene2D => &self.group_2d,
            SkyViewTarget::Texture(entity) => &self.views[&entity].1,
        };
        rpass.set_pipeline(pipelines.for_target(target, depth).for_samples(samples));
        rpass.set_bind_group(0, group, &[]);
        if let Some(forward) = forward {
            rpass.set_bind_group(1, forward, &[]);
        }
        if let Some(params) = params {
            rpass.set_bind_group(MaterialShaderLayout::GROUP, params, &[]);
        }
        rpass.draw(0..3, 0..1);
    }

    /// The game sky for the light cubes, when its pipelines are ready.
    pub(crate) fn light(&self) -> Option<GameSkyLight<'_>> {
        self.game.light()
    }

    /// `base` with the state of the game sky material.
    pub(crate) fn states(&self, base: MaterialStates) -> MaterialStates {
        self.game.states(base)
    }
}
