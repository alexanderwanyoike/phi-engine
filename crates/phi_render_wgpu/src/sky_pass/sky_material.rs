use std::sync::Arc;

use phi_asset::Handle;
use phi_render::{
    FrameDesc, MaterialShaderLayout, MaterialState, MaterialStates, RenderLevel, ShaderError,
};
use phi_scene::{GameMaterial, MaterialKind};

mod sky_params;
use sky_params::SkyParams;

use super::pipeline;
use crate::{
    frame_textures::FrameTextures,
    game_shader::{shader_for, ShaderUse},
    material_bindings::{game_sampler, solid_map},
    pass_3d::game_material_values::material_bind_group_layout,
    pipeline_hdr::scene_bind_groups,
    sampled_pipeline::SampledPipeline,
    RenderError,
};

struct SkyPipeline {
    pipelines: SampledPipeline,
    schema: MaterialShaderLayout,
    params_layout: Option<wgpu::BindGroupLayout>,
}

struct CachedSky {
    handle: Handle<GameMaterial>,
    version: Option<u32>,
    asset: Arc<GameMaterial>,
    pipeline: Result<SkyPipeline, ShaderError>,
    params: Option<SkyParams>,
}

/// The pipelines and params of the game sky material of the frame. A sky that loads or failed
/// has none, so the frame draws the gradient.
pub(super) struct SkyMaterialPipelines {
    view_layout: wgpu::BindGroupLayout,
    forward_layout: Option<wgpu::BindGroupLayout>,
    format: wgpu::TextureFormat,
    msaa4_available: bool,
    level: RenderLevel,
    black: wgpu::TextureView,
    sampler: wgpu::Sampler,
    cached: Option<CachedSky>,
    params_group: Option<wgpu::BindGroup>,
    /// The error of the last bind of the param textures, kept so the log shows it once.
    bind_error: Option<ShaderError>,
}

/// The layouts and targets of the sky pipelines.
pub(super) struct SkyMaterialTargets {
    pub(super) view_layout: wgpu::BindGroupLayout,
    pub(super) forward_layout: Option<wgpu::BindGroupLayout>,
    pub(super) format: wgpu::TextureFormat,
    pub(super) msaa4_available: bool,
    pub(super) level: RenderLevel,
}

impl SkyMaterialPipelines {
    pub(super) fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        targets: SkyMaterialTargets,
    ) -> Self {
        Self {
            view_layout: targets.view_layout,
            forward_layout: targets.forward_layout,
            format: targets.format,
            msaa4_available: targets.msaa4_available,
            level: targets.level,
            black: solid_map(device, queue, "phi_zero_sky_parameter", [0; 4]),
            sampler: game_sampler(device),
            cached: None,
            params_group: None,
            bind_error: None,
        }
    }

    pub(super) fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frame: &FrameDesc,
        textures: &mut FrameTextures<'_>,
    ) -> Result<(), RenderError> {
        self.params_group = None;
        let materials = &frame.assets.materials;
        let Some((handle, asset)) = frame.sky.material.and_then(|handle| {
            let asset = materials.get(handle)?;
            (asset.kind() == MaterialKind::Sky).then_some((handle, asset))
        }) else {
            self.cached = None;
            return Ok(());
        };
        let version = materials.version(handle);
        if !self.cached.as_ref().is_some_and(|cached| {
            cached.handle == handle
                && cached.version == version
                && Arc::ptr_eq(&cached.asset, asset)
        }) {
            let pipeline = self.make(device, asset);
            if let Err(error) = &pipeline {
                tracing::warn!(material = %asset.path(), %error, "Draw the gradient sky");
            }
            self.bind_error = None;
            self.cached = Some(CachedSky {
                handle,
                version,
                asset: asset.clone(),
                pipeline,
                params: None,
            });
        }
        let Some(CachedSky {
            asset,
            pipeline: Ok(pipeline),
            params,
            ..
        }) = &mut self.cached
        else {
            return Ok(());
        };
        if !params.as_ref().is_some_and(|params| params.matches(frame)) {
            let packed = SkyParams::pack(device, asset, &pipeline.schema, frame);
            if let Some(error) = packed.error() {
                tracing::warn!(%error, "Draw the gradient sky");
            }
            *params = Some(packed);
        }
        let (Some(params), Some(layout)) = (params, &pipeline.params_layout) else {
            return Ok(());
        };
        let group = params.group(
            device,
            queue,
            frame,
            textures,
            (layout, &pipeline.schema),
            (&self.black, &self.sampler),
        );
        let error = match group {
            Ok(group) => {
                self.params_group = group;
                None
            }
            Err(error) => Some(ShaderError::at_file(asset.path(), error.to_string())),
        };
        if let Some(error) = error
            .as_ref()
            .filter(|error| self.bind_error.as_ref() != Some(error))
        {
            tracing::warn!(%error, "Draw the gradient sky");
        }
        self.bind_error = error;
        Ok(())
    }

    fn make(
        &self,
        device: &wgpu::Device,
        asset: &GameMaterial,
    ) -> Result<SkyPipeline, ShaderError> {
        let shader = shader_for(asset.shader(), ShaderUse::Sky, self.level)?;
        let schema = shader.material_layout().clone();
        // The composer checks WGSL. wgpu also checks the device limits and pipeline layout.
        #[cfg(not(target_arch = "wasm32"))]
        let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let params_layout = material_bind_group_layout(device, &schema);
        let mut groups = scene_bind_groups(&self.view_layout, self.forward_layout.as_ref());
        if params_layout.is_some() {
            groups.resize(MaterialShaderLayout::GROUP as usize, None);
            groups.push(params_layout.as_ref());
        }
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("phi_game_sky_layout"),
            bind_group_layouts: &groups,
            immediate_size: 0,
        });
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("phi_game_sky_shader"),
            source: wgpu::ShaderSource::Wgsl(shader.wgsl().into()),
        });
        let pipelines = pipeline(device, &module, &layout, self.format, self.msaa4_available);
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(error) = pollster::block_on(scope.pop()) {
            return Err(ShaderError::at_file(
                asset.shader().path(),
                error.to_string(),
            ));
        }
        Ok(SkyPipeline {
            pipelines,
            schema,
            params_layout,
        })
    }

    /// `base` with the state of the game sky material.
    pub(super) fn states(&self, base: MaterialStates) -> MaterialStates {
        let Some(cached) = &self.cached else {
            return base;
        };
        let error = match &cached.pipeline {
            Err(error) => Some(error),
            Ok(_) => cached
                .params
                .as_ref()
                .and_then(SkyParams::error)
                .or(self.bind_error.as_ref()),
        };
        let state = error.map_or(MaterialState::Ready, |error| {
            MaterialState::Failed(error.clone())
        });
        base.iter()
            .map(|(path, state)| (path.clone(), state.clone()))
            .chain([(cached.asset.path().clone(), state)])
            .collect()
    }

    /// The pipelines of the game sky and its params group, when they are ready.
    pub(super) fn ready(&self) -> Option<(&SampledPipeline, Option<&wgpu::BindGroup>)> {
        let cached = self.cached.as_ref()?;
        let pipeline = cached.pipeline.as_ref().ok()?;
        if cached.params.as_ref()?.error().is_some() {
            return None;
        }
        if pipeline.params_layout.is_some() && self.params_group.is_none() {
            return None;
        }
        Some((&pipeline.pipelines, self.params_group.as_ref()))
    }
}
