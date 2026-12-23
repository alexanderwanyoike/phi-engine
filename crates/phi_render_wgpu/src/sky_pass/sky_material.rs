use std::sync::Arc;

use phi_asset::Handle;
use phi_render::{
    FrameDesc, MaterialShaderLayout, MaterialState, MaterialStates, RenderLevel, ShaderError,
};
use phi_scene::{GameMaterial, MaterialKind};

mod sky_params;
use sky_params::SkyParams;

use super::{sky_pipelines::SkyPipelines, SkyTargets};
use crate::{
    frame_textures::FrameTextures,
    game_shader::{shader_for, ShaderUse},
    material_bindings::{game_sampler, solid_map},
    pass_3d::game_material_values::material_bind_group_layout,
    pipeline_hdr::scene_bind_groups,
    sky_light::{cube_size_and_format, GameSkyKey, GameSkyLight},
};

struct SkyPipeline {
    pipelines: SkyPipelines,
    /// The `fs_sky_light` pipeline for the faces of the sky light cube.
    light: wgpu::RenderPipeline,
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
    targets: SkyTargets,
    level: RenderLevel,
    black: wgpu::TextureView,
    sampler: wgpu::Sampler,
    cached: Option<CachedSky>,
    params_group: Option<wgpu::BindGroup>,
    /// The error of the last bind of the param textures, kept so the log shows it once.
    bind_error: Option<ShaderError>,
    /// What the light cubes show of the sky, when its pipelines are ready.
    light_key: Option<GameSkyKey>,
}

impl SkyMaterialPipelines {
    /// `layouts` are the layouts of the `SkyView` and of the tone map group of Standard.
    pub(super) fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        (view_layout, forward_layout): (wgpu::BindGroupLayout, Option<wgpu::BindGroupLayout>),
        targets: &SkyTargets,
        level: RenderLevel,
    ) -> Self {
        Self {
            view_layout,
            forward_layout,
            targets: *targets,
            level,
            black: solid_map(device, queue, "phi_zero_sky_parameter", [0; 4]),
            sampler: game_sampler(device),
            cached: None,
            params_group: None,
            bind_error: None,
            light_key: None,
        }
    }

    pub(super) fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frame: &FrameDesc,
        textures: &mut FrameTextures<'_>,
    ) {
        self.prepare_material(device, queue, frame, textures);
        self.light_key = self
            .ready()
            .and(self.cached.as_ref())
            .map(|cached| GameSkyKey {
                material: cached.handle,
                version: cached.version,
                params: frame.sky.params.clone(),
                images: cached
                    .params
                    .as_ref()
                    .map(|params| params.image_versions(frame))
                    .unwrap_or_default(),
            });
    }

    fn prepare_material(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frame: &FrameDesc,
        textures: &mut FrameTextures<'_>,
    ) {
        self.params_group = None;
        let materials = &frame.assets.materials;
        let Some((handle, asset)) = frame.sky.material.and_then(|handle| {
            let asset = materials.get(handle)?;
            (asset.kind() == MaterialKind::Sky).then_some((handle, asset))
        }) else {
            self.cached = None;
            return;
        };
        let version = materials.version(handle);
        if !self.cached.as_ref().is_some_and(|cached| {
            cached.handle == handle
                && cached.version == version
                && Arc::ptr_eq(&cached.asset, asset)
        }) {
            let pipeline = self.make(device, asset);
            if let Err(error) = &pipeline {
                warn(asset, error);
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
            return;
        };
        if !params.as_ref().is_some_and(|params| params.matches(frame)) {
            let packed = SkyParams::pack(device, asset, &pipeline.schema, frame);
            if let Some(error) = packed
                .error()
                .filter(|error| params.as_ref().and_then(SkyParams::error) != Some(error))
            {
                warn(asset, error);
            }
            *params = Some(packed);
        }
        let (Some(params), Some(layout)) = (params, &pipeline.params_layout) else {
            return;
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
            warn(asset, error);
        }
        self.bind_error = error;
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
        let pipelines = SkyPipelines::new(device, &module, &layout, self.targets);
        let light = self.light_pipeline(device, &module, params_layout.as_ref());
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(error) = pollster::block_on(scope.pop()) {
            return Err(ShaderError::at_file(
                asset.shader().path(),
                error.to_string(),
            ));
        }
        Ok(SkyPipeline {
            pipelines,
            light,
            schema,
            params_layout,
        })
    }

    /// A light face binds only its `SkyView` and the params, so the layout has no tone map group.
    fn light_pipeline(
        &self,
        device: &wgpu::Device,
        module: &wgpu::ShaderModule,
        params_layout: Option<&wgpu::BindGroupLayout>,
    ) -> wgpu::RenderPipeline {
        let mut groups = vec![Some(&self.view_layout)];
        if params_layout.is_some() {
            groups.resize(MaterialShaderLayout::GROUP as usize, None);
            groups.push(params_layout);
        }
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("phi_game_sky_light_layout"),
            bind_group_layouts: &groups,
            immediate_size: 0,
        });
        crate::sky_light::face_pipeline(
            device,
            (module, "vs_sky", "fs_sky_light"),
            &layout,
            cube_size_and_format(self.level).1,
        )
    }

    /// The game sky for the light cubes, when its pipelines are ready.
    pub(super) fn light(&self) -> Option<GameSkyLight<'_>> {
        let key = self.light_key.as_ref()?;
        let pipeline = self.cached.as_ref()?.pipeline.as_ref().ok()?;
        Some(GameSkyLight {
            pipeline: &pipeline.light,
            params: self.params_group.as_ref(),
            key,
        })
    }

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
    pub(super) fn ready(&self) -> Option<(&SkyPipelines, Option<&wgpu::BindGroup>)> {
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

fn warn(asset: &GameMaterial, error: &ShaderError) {
    tracing::warn!(material = %asset.path(), %error, "Draw the gradient sky");
}
