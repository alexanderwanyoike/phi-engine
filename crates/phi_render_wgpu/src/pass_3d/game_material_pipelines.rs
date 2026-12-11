use std::{collections::HashMap, sync::Arc};

use phi_asset::{Assets, Handle};
use phi_render::{MaterialState, MaterialStates, RenderLevel, ShaderError};
use phi_scene::GameMaterial;

use crate::game_shader::{compose_game_shader, ShaderUse};

use super::forward_mesh::{ForwardMeshFactory, MeshForwardPipelines};

struct PipelineSet {
    main: MeshForwardPipelines,
    texture: Option<MeshForwardPipelines>,
}

struct CachedMaterial {
    asset: Arc<GameMaterial>,
    version: u32,
    pipelines: Result<Arc<PipelineSet>, ShaderError>,
}

// Bevy 0.20.0 ExtendedMaterial (MIT or Apache 2.0) informs the shared forward layout.
// See THIRD_PARTY.md.
/// The cache warms all forward variants before draw. Materials with the same shader share them.
pub(super) struct GameMaterialPipelines {
    factory: ForwardMeshFactory,
    main_format: wgpu::TextureFormat,
    texture_format: wgpu::TextureFormat,
    msaa4_available: bool,
    level: RenderLevel,
    materials: HashMap<Handle<GameMaterial>, CachedMaterial>,
    states: MaterialStates,
}

impl GameMaterialPipelines {
    pub(super) fn new(
        factory: ForwardMeshFactory,
        main_format: wgpu::TextureFormat,
        texture_format: wgpu::TextureFormat,
        msaa4_available: bool,
        level: RenderLevel,
    ) -> Self {
        Self {
            factory,
            main_format,
            texture_format,
            msaa4_available,
            level,
            materials: HashMap::new(),
            states: MaterialStates::default(),
        }
    }

    pub(super) fn prepare(&mut self, device: &wgpu::Device, assets: &Assets<GameMaterial>) {
        let before = self.materials.len();
        self.materials.retain(|&handle, cached| {
            assets.version(handle) == Some(cached.version)
                && assets
                    .get(handle)
                    .is_some_and(|asset| Arc::ptr_eq(asset, &cached.asset))
        });
        let mut changed = self.materials.len() != before;
        for (handle, version, asset) in assets.iter() {
            if self.materials.contains_key(&handle) {
                continue;
            }
            changed = true;
            let pipelines = self
                .materials
                .values()
                .find(|cached| cached.asset.shader() == asset.shader())
                .map(|cached| cached.pipelines.clone())
                .unwrap_or_else(|| self.make(device, asset).map(Arc::new));
            if let Err(error) = &pipelines {
                tracing::warn!(material = %asset.path(), %error, "Draw with the built-in material");
            }
            self.materials.insert(
                handle,
                CachedMaterial {
                    asset: asset.clone(),
                    version,
                    pipelines,
                },
            );
        }
        if changed {
            self.states = self
                .materials
                .values()
                .map(|cached| {
                    let state = match &cached.pipelines {
                        Ok(_) => MaterialState::Ready,
                        Err(error) => MaterialState::Failed(error.clone()),
                    };
                    (cached.asset.path().clone(), state)
                })
                .collect();
        }
    }

    pub(super) fn states(&self) -> MaterialStates {
        self.states.clone()
    }

    fn make(
        &self,
        device: &wgpu::Device,
        asset: &GameMaterial,
    ) -> Result<PipelineSet, ShaderError> {
        let source = asset.shader();
        let rigid = compose_game_shader(source, ShaderUse::Forward { skinned: false }, self.level)?;
        let skinned =
            compose_game_shader(source, ShaderUse::Forward { skinned: true }, self.level)?;
        // The composer checks WGSL. wgpu also checks the device limits and pipeline layout.
        let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let shaders = [rigid, skinned].map(|shader| {
            device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("phi_game_material_shader"),
                source: wgpu::ShaderSource::Wgsl(shader.wgsl().into()),
            })
        });
        let main = self
            .factory
            .make(device, &shaders, self.main_format, self.msaa4_available);
        let texture = (self.texture_format != self.main_format).then(|| {
            self.factory
                .make(device, &shaders, self.texture_format, false)
        });
        if let Some(error) = pollster::block_on(scope.pop()) {
            return Err(ShaderError::at_file(source.path(), error.to_string()));
        }
        Ok(PipelineSet { main, texture })
    }

    pub(super) fn get(
        &self,
        file: Option<Handle<GameMaterial>>,
        texture: bool,
    ) -> Option<&MeshForwardPipelines> {
        let pipelines = self.materials.get(&file?)?.pipelines.as_ref().ok()?;
        Some(if texture {
            pipelines.texture.as_ref().unwrap_or(&pipelines.main)
        } else {
            &pipelines.main
        })
    }
}
