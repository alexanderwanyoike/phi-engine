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

impl CachedSky {
    fn pack_params(&mut self, device: &wgpu::Device, frame: &FrameDesc) {
        let Ok(pipeline) = &self.pipeline else {
            return;
        };
        if !self.params.as_ref().is_some_and(|old| old.matches(frame)) {
            let packed = SkyParams::pack(device, &self.asset, &pipeline.schema, frame);
            self.params = Some(packed);
        }
    }

    fn error(&self) -> Option<&ShaderError> {
        match &self.pipeline {
            Err(error) => Some(error),
            Ok(_) => self.params.as_ref().and_then(SkyParams::error),
        }
    }
}

/// The pipelines and params of the game sky material of the frame. A sky that loads, or that
/// failed with no last good version, has none, so the frame draws the gradient.
pub(super) struct SkyMaterialPipelines {
    view_layout: wgpu::BindGroupLayout,
    forward_layout: Option<wgpu::BindGroupLayout>,
    targets: SkyTargets,
    level: RenderLevel,
    black: wgpu::TextureView,
    sampler: wgpu::Sampler,
    /// The newest version of the material.
    cached: Option<CachedSky>,
    /// The version that drew before a broken save, while the newest version has an error.
    last_good: Option<CachedSky>,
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
            last_good: None,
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
        self.light_key = self.ready().and(self.drawn()).map(|cached| GameSkyKey {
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
        let was_ready = self.ready().is_some();
        self.params_group = None;
        let materials = &frame.assets.materials;
        let Some((handle, asset)) = frame.sky.material.and_then(|handle| {
            let asset = materials.get(handle)?;
            (asset.kind() == MaterialKind::Sky).then_some((handle, asset))
        }) else {
            self.cached = None;
            self.last_good = None;
            return;
        };
        let version = materials.version(handle);
        let current = self.cached.as_ref().filter(|cached| {
            cached.handle == handle
                && cached.version == version
                && Arc::ptr_eq(&cached.asset, asset)
        });
        let old_error = current.and_then(CachedSky::error).cloned();
        if current.is_none() {
            let pipeline = self.make(device, asset);
            match self.cached.take().filter(|old| old.handle == handle) {
                None => self.last_good = None,
                Some(old) if was_ready && self.last_good.is_none() => self.last_good = Some(old),
                Some(_) => {}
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
        let Some(newest) = &mut self.cached else {
            return;
        };
        newest.pack_params(device, frame);
        if newest.error().is_none() {
            self.last_good = None;
        } else if let Some(last_good) = &mut self.last_good {
            last_good.pack_params(device, frame);
        }
        let drawn = self.drawn();
        let new_error = self.cached.as_ref().and_then(CachedSky::error);
        if let Some(error) = new_error.filter(|error| old_error.as_ref() != Some(error)) {
            let look = if drawn.is_some() { LAST_GOOD } else { GRADIENT };
            warn(asset, error, look);
        }
        let Some(CachedSky {
            asset,
            pipeline: Ok(pipeline),
            params: Some(params),
            ..
        }) = drawn
        else {
            return;
        };
        let Some(layout) = &pipeline.params_layout else {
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
        let (group, error) = match group {
            Ok(group) => (group, None),
            Err(error) => {
                let error = ShaderError::at_file(asset.path(), error.to_string());
                (None, Some(error))
            }
        };
        if let Some(error) = error
            .as_ref()
            .filter(|error| self.bind_error.as_ref() != Some(error))
        {
            warn(asset, error, GRADIENT);
        }
        self.params_group = group;
        self.bind_error = error;
    }

    /// The newest version, or the last good one when the newest has an error.
    fn drawn(&self) -> Option<&CachedSky> {
        self.cached
            .iter()
            .chain(&self.last_good)
            .find(|sky| sky.error().is_none())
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
        let pipeline = self.drawn()?.pipeline.as_ref().ok()?;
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
        let error = cached.error().or(self.bind_error.as_ref());
        let state = error.map_or(MaterialState::Ready, |error| {
            MaterialState::Failed(error.clone())
        });
        // The last state of a path wins, and `base` has the load errors of the material files.
        std::iter::once((cached.asset.path().clone(), state))
            .chain(
                base.iter()
                    .map(|(path, state)| (path.clone(), state.clone())),
            )
            .collect()
    }

    /// The pipelines of the game sky and its params group, when they are ready.
    pub(super) fn ready(&self) -> Option<(&SkyPipelines, Option<&wgpu::BindGroup>)> {
        let pipeline = self.drawn()?.pipeline.as_ref().ok()?;
        if pipeline.params_layout.is_some() && self.params_group.is_none() {
            return None;
        }
        Some((&pipeline.pipelines, self.params_group.as_ref()))
    }
}

const GRADIENT: &str = "Draw the gradient sky";
const LAST_GOOD: &str = "Draw the last good sky";

fn warn(asset: &GameMaterial, error: &ShaderError, look: &str) {
    tracing::warn!(material = %asset.path(), %error, "{look}");
}
