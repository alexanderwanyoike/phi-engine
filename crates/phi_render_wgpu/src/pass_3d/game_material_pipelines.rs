use std::{collections::HashMap, sync::Arc};

use phi_asset::Handle;
use phi_render::{MaterialState, MaterialStates, RenderAssets, RenderLevel, ShaderError};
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
    assets: Option<Arc<RenderAssets>>,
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
            assets: None,
            states: MaterialStates::default(),
        }
    }

    pub(super) fn prepare(&mut self, device: &wgpu::Device, assets: &Arc<RenderAssets>) {
        if self
            .assets
            .as_ref()
            .is_some_and(|old| Arc::ptr_eq(old, assets))
        {
            return;
        }
        let loaded = &assets.materials;
        let before = self.materials.len();
        self.materials.retain(|&handle, cached| {
            loaded.version(handle) == Some(cached.version)
                && loaded
                    .get(handle)
                    .is_some_and(|asset| Arc::ptr_eq(asset, &cached.asset))
        });
        let mut changed = self.materials.len() != before;
        let mut by_shader = None;
        for (handle, version, asset) in loaded.iter() {
            if self.materials.contains_key(&handle) {
                continue;
            }
            changed = true;
            let by_shader = by_shader.get_or_insert_with(|| {
                loaded
                    .iter()
                    .filter_map(|(handle, _, asset)| {
                        self.materials
                            .get(&handle)
                            .map(|cached| (asset.shader(), cached.pipelines.clone()))
                    })
                    .collect::<HashMap<_, _>>()
            });
            let pipelines = by_shader
                .entry(asset.shader())
                .or_insert_with(|| self.make(device, asset).map(Arc::new))
                .clone();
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
        let errors_changed = self
            .assets
            .as_ref()
            .map_or(!assets.material_load_errors.is_empty(), |old| {
                old.material_load_errors != assets.material_load_errors
            });
        if changed || errors_changed {
            self.states =
                self.materials
                    .values()
                    .map(|cached| {
                        let state = match &cached.pipelines {
                            Ok(_) => MaterialState::Ready,
                            Err(error) => MaterialState::Failed(error.clone()),
                        };
                        (cached.asset.path().clone(), state)
                    })
                    .chain(assets.material_load_errors.iter().map(|(path, error)| {
                        (path.clone(), MaterialState::LoadFailed(error.clone()))
                    }))
                    .collect();
        }
        self.assets = Some(assets.clone());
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
        let cached = self.materials.get(&file?)?;
        if self
            .assets
            .as_ref()?
            .material_load_errors
            .contains_key(cached.asset.path())
        {
            return None;
        }
        let pipelines = cached.pipelines.as_ref().ok()?;
        Some(if texture {
            pipelines.texture.as_ref().unwrap_or(&pipelines.main)
        } else {
            &pipelines.main
        })
    }
}
