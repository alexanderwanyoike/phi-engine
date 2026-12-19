use std::sync::Arc;

use phi_asset::Handle;
use phi_render::{FrameDesc, RenderLevel, ShaderError};
use phi_scene::{GameMaterial, MaterialKind};

use super::pipeline;
use crate::{
    game_shader::{shader_for, ShaderUse},
    pipeline_hdr::scene_bind_groups,
    sampled_pipeline::SampledPipeline,
};

struct CachedSky {
    handle: Handle<GameMaterial>,
    version: Option<u32>,
    asset: Arc<GameMaterial>,
    pipelines: Result<SampledPipeline, ShaderError>,
}

/// The pipelines of the game sky material of the frame. A sky that loads or failed has none, so
/// the frame draws the gradient.
pub(super) struct SkyMaterialPipelines {
    view_layout: wgpu::BindGroupLayout,
    forward_layout: Option<wgpu::BindGroupLayout>,
    format: wgpu::TextureFormat,
    msaa4_available: bool,
    level: RenderLevel,
    cached: Option<CachedSky>,
}

impl SkyMaterialPipelines {
    pub(super) fn new(
        view_layout: wgpu::BindGroupLayout,
        forward_layout: Option<wgpu::BindGroupLayout>,
        format: wgpu::TextureFormat,
        msaa4_available: bool,
        level: RenderLevel,
    ) -> Self {
        Self {
            view_layout,
            forward_layout,
            format,
            msaa4_available,
            level,
            cached: None,
        }
    }

    pub(super) fn prepare(&mut self, device: &wgpu::Device, frame: &FrameDesc) {
        let materials = &frame.assets.materials;
        let Some((handle, asset)) = frame.sky.material.and_then(|handle| {
            let asset = materials.get(handle)?;
            (asset.kind() == MaterialKind::Sky).then_some((handle, asset))
        }) else {
            self.cached = None;
            return;
        };
        let version = materials.version(handle);
        if self.cached.as_ref().is_some_and(|cached| {
            cached.handle == handle
                && cached.version == version
                && Arc::ptr_eq(&cached.asset, asset)
        }) {
            return;
        }
        let pipelines = self.make(device, asset);
        if let Err(error) = &pipelines {
            tracing::warn!(material = %asset.path(), %error, "Draw the gradient sky");
        }
        self.cached = Some(CachedSky {
            handle,
            version,
            asset: asset.clone(),
            pipelines,
        });
    }

    fn make(
        &self,
        device: &wgpu::Device,
        asset: &GameMaterial,
    ) -> Result<SampledPipeline, ShaderError> {
        let shader = shader_for(asset.shader(), ShaderUse::Sky, self.level)?;
        // The composer checks WGSL. wgpu also checks the device limits and pipeline layout.
        #[cfg(not(target_arch = "wasm32"))]
        let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("phi_game_sky_layout"),
            bind_group_layouts: &scene_bind_groups(&self.view_layout, self.forward_layout.as_ref()),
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
        Ok(pipelines)
    }

    /// The pipelines of the game sky, when it is ready.
    pub(super) fn ready(&self) -> Option<&SampledPipeline> {
        self.cached.as_ref()?.pipelines.as_ref().ok()
    }
}
