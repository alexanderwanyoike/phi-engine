use std::{collections::HashMap, sync::Arc};

use phi_asset::Handle;
use phi_render::{
    FrameDesc, MaterialShaderLayout, MaterialState, MaterialStates, RenderAssets, RenderLevel,
    RenderTextureDesc, ShaderError,
};
use phi_scene::{GameMaterial, MaterialParams, TextureLink};

use crate::game_shader::{compose_game_shader, ShaderUse};
use crate::material_bindings::GameMaterialKey;
use crate::mesh_draw::MeshCull;

use super::forward_mesh::{ForwardMeshFactory, MeshForwardPipelines};
use super::game_material_values::{
    material_bind_group_layout, GameMaterialGpuParams, PackedMaterialParams,
};
use super::{
    game_vertex_pipelines::{GameVertexFactory, GameVertexPipelines},
    DepthPass,
};

struct PipelineSet {
    main: MeshForwardPipelines,
    texture: Option<MeshForwardPipelines>,
    parameters: MaterialShaderLayout,
    bind_layout: Option<wgpu::BindGroupLayout>,
    active_textures: [[bool; MaterialShaderLayout::TEXTURE_COUNT]; 2],
    vertex_reads: [[bool; MaterialShaderLayout::TEXTURE_COUNT]; 2],
    vertex: Option<GameVertexPipelines>,
}

struct CachedMaterial {
    asset: Arc<GameMaterial>,
    version: u32,
    pipelines: Result<Arc<PipelineSet>, ShaderError>,
    params: Result<Option<Arc<GameMaterialGpuParams>>, ShaderError>,
}

impl CachedMaterial {
    fn update_params(&mut self, device: &wgpu::Device, targets: &[RenderTextureDesc]) {
        let Ok(pipelines) = &self.pipelines else {
            return;
        };
        let packed =
            PackedMaterialParams::defaults(self.asset.params(), &pipelines.parameters, targets)
                .map_err(|error| ShaderError::at_file(self.asset.path(), error.to_string()));
        self.params = packed.map(|packed| {
            let previous = self.params.as_ref().ok().and_then(Option::as_ref);
            Some(
                previous
                    .filter(|previous| previous.packed == packed)
                    .cloned()
                    .unwrap_or_else(|| Arc::new(GameMaterialGpuParams::new(device, packed))),
            )
        });
        if let Err(error) = &self.params {
            tracing::warn!(%error, "Draw with the built-in material");
        }
    }

    fn state(&self) -> MaterialState {
        match (&self.pipelines, &self.params) {
            (Err(error), _) | (_, Err(error)) => MaterialState::Failed(error.clone()),
            _ => MaterialState::Ready,
        }
    }
}

struct CachedOverride {
    defaults: Arc<GameMaterialGpuParams>,
    values: Arc<MaterialParams<TextureLink>>,
    params: Option<GameMaterialGpuParams>,
}

pub(super) struct MaterialBindingData<'a> {
    pub(super) layout: &'a wgpu::BindGroupLayout,
    pub(super) schema: &'a MaterialShaderLayout,
    pub(super) params: &'a GameMaterialGpuParams,
    pub(super) textures: [Option<TextureLink>; MaterialShaderLayout::TEXTURE_COUNT],
    pub(super) vertex_reads: [bool; MaterialShaderLayout::TEXTURE_COUNT],
}

// Bevy 0.20.0 ExtendedMaterial (MIT or Apache 2.0) informs the shared forward layout.
// See THIRD_PARTY.md.
/// Warm forward and vertex depth variants before draw. Materials with the same shader share them.
pub(super) struct GameMaterialPipelines {
    factory: ForwardMeshFactory,
    vertex_factory: GameVertexFactory,
    base_layout: wgpu::BindGroupLayout,
    main_format: wgpu::TextureFormat,
    texture_format: wgpu::TextureFormat,
    msaa4_available: bool,
    level: RenderLevel,
    materials: HashMap<Handle<GameMaterial>, CachedMaterial>,
    overrides: HashMap<GameMaterialKey, CachedOverride>,
    assets: Option<Arc<RenderAssets>>,
    targets: Vec<RenderTextureDesc>,
    states: MaterialStates,
}

impl GameMaterialPipelines {
    pub(super) fn new(
        factory: ForwardMeshFactory,
        vertex_factory: GameVertexFactory,
        base_layout: wgpu::BindGroupLayout,
        main_format: wgpu::TextureFormat,
        texture_format: wgpu::TextureFormat,
        msaa4_available: bool,
        level: RenderLevel,
    ) -> Self {
        Self {
            factory,
            vertex_factory,
            base_layout,
            main_format,
            texture_format,
            msaa4_available,
            level,
            materials: HashMap::new(),
            overrides: HashMap::new(),
            assets: None,
            targets: Vec::new(),
            states: MaterialStates::default(),
        }
    }

    pub(super) fn prepare(&mut self, device: &wgpu::Device, frame: &FrameDesc) {
        self.prepare_assets(device, &frame.assets, &frame.render_textures);
        self.prepare_overrides(device, frame);
    }

    fn prepare_assets(
        &mut self,
        device: &wgpu::Device,
        assets: &Arc<RenderAssets>,
        targets: &[RenderTextureDesc],
    ) {
        let targets_changed = self.targets != targets;
        if !targets_changed
            && self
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
            if let Some(cached) = self.materials.get_mut(&handle) {
                if targets_changed {
                    cached.update_params(device, targets);
                }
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
            let mut cached = CachedMaterial {
                asset: asset.clone(),
                version,
                pipelines,
                params: Ok(None),
            };
            cached.update_params(device, targets);
            self.materials.insert(handle, cached);
        }
        let errors_changed = self
            .assets
            .as_ref()
            .map_or(!assets.material_load_errors.is_empty(), |old| {
                old.material_load_errors != assets.material_load_errors
            });
        if changed || errors_changed || targets_changed {
            self.states =
                self.materials
                    .values()
                    .map(|cached| (cached.asset.path().clone(), cached.state()))
                    .chain(assets.material_load_errors.iter().map(|(path, error)| {
                        (path.clone(), MaterialState::LoadFailed(error.clone()))
                    }))
                    .collect();
        }
        self.assets = Some(assets.clone());
        if targets_changed {
            self.targets = targets.to_vec();
        }
    }

    fn prepare_overrides(&mut self, device: &wgpu::Device, frame: &FrameDesc) {
        if frame.material_params.is_empty() {
            self.overrides.clear();
            return;
        }
        self.overrides.retain(|key, cached| {
            key.instance
                .and_then(|entity| frame.material_params.get(&entity))
                .is_some_and(|values| Arc::ptr_eq(values, &cached.values))
                && self
                    .materials
                    .get(&key.file)
                    .and_then(|material| material.params.as_ref().ok()?.as_ref())
                    .is_some_and(|defaults| Arc::ptr_eq(defaults, &cached.defaults))
        });
        for mesh in &frame.meshes {
            let Some(key) = GameMaterialKey::for_mesh(frame, mesh) else {
                continue;
            };
            let Some(entity) = key.instance else { continue };
            let (Some(values), Some(cached)) = (
                frame.material_params.get(&entity),
                self.materials.get(&key.file),
            ) else {
                continue;
            };
            let (Ok(Some(defaults)), Ok(pipeline)) = (&cached.params, &cached.pipelines) else {
                continue;
            };
            self.overrides.entry(key).or_insert_with(|| {
                let params = match defaults.packed.clone().with_overrides(&pipeline.parameters, values) {
                    Ok(packed) => Some(GameMaterialGpuParams::new(device, packed)),
                    Err(error) => {
                        tracing::warn!(material = %cached.asset.path(), ?entity, %error, "Draw with the built-in material");
                        None
                    }
                };
                CachedOverride { defaults: defaults.clone(), values: values.clone(), params }
            });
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
        let parameters = rigid.material_layout().clone();
        if &parameters != skinned.material_layout() {
            return Err(ShaderError::at_file(
                source.path(),
                "parameter bindings must match on rigid and skinned meshes",
            ));
        }
        let vertex_shaders = rigid
            .declares_vertex_hook()
            .then(|| self.vertex_factory.compose(source, self.level, &parameters))
            .transpose()?;
        // The composer checks WGSL. wgpu also checks the device limits and pipeline layout.
        let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let bind_layout = material_bind_group_layout(device, &parameters);
        let layouts = self
            .factory
            .layouts(device, bind_layout.as_ref().unwrap_or(&self.base_layout));
        let active_textures = [rigid.active_textures(), skinned.active_textures()];
        let vertex_reads = [rigid.vertex_reads(), skinned.vertex_reads()];
        let shaders = [rigid, skinned].map(|shader| {
            device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("phi_game_material_shader"),
                source: wgpu::ShaderSource::Wgsl(shader.wgsl().into()),
            })
        });
        let main = ForwardMeshFactory::make(
            device,
            &layouts,
            &shaders,
            self.main_format,
            self.msaa4_available,
        );
        let texture = (self.texture_format != self.main_format).then(|| {
            ForwardMeshFactory::make(device, &layouts, &shaders, self.texture_format, false)
        });
        let vertex = vertex_shaders.map(|shaders| {
            self.vertex_factory
                .make(device, shaders, bind_layout.as_ref(), &self.base_layout)
        });
        if let Some(error) = pollster::block_on(scope.pop()) {
            return Err(ShaderError::at_file(source.path(), error.to_string()));
        }
        Ok(PipelineSet {
            main,
            texture,
            parameters,
            bind_layout,
            active_textures,
            vertex_reads,
            vertex,
        })
    }

    fn prepared(&self, key: GameMaterialKey) -> Option<(&PipelineSet, &GameMaterialGpuParams)> {
        let cached = self.materials.get(&key.file)?;
        if self
            .assets
            .as_ref()?
            .material_load_errors
            .contains_key(cached.asset.path())
        {
            return None;
        }
        let defaults = cached.params.as_ref().ok()?.as_ref()?;
        let params = match key.instance {
            Some(_) => self.overrides.get(&key)?.params.as_ref()?,
            None => defaults,
        };
        Some((cached.pipelines.as_deref().ok()?, params))
    }

    pub(super) fn get(&self, key: GameMaterialKey, texture: bool) -> Option<&MeshForwardPipelines> {
        let (pipelines, _) = self.prepared(key)?;
        Some(if texture {
            pipelines.texture.as_ref().unwrap_or(&pipelines.main)
        } else {
            &pipelines.main
        })
    }

    pub(super) fn depth_pipeline(
        &self,
        key: GameMaterialKey,
        pass: DepthPass,
        cull: MeshCull,
    ) -> Option<&wgpu::RenderPipeline> {
        let (pipelines, _) = self.prepared(key)?;
        pipelines.vertex.as_ref()?.pipeline(pass, key.skinned, cull)
    }

    pub(super) fn binding_data(
        &self,
        key: GameMaterialKey,
        pass: Option<DepthPass>,
    ) -> Option<MaterialBindingData<'_>> {
        let (pipelines, params) = self.prepared(key)?;
        let variant = usize::from(key.skinned);
        let (active, vertex_reads) = match pass {
            Some(pass) => {
                let active = pipelines
                    .vertex
                    .as_ref()?
                    .active_textures(pass, key.skinned)?;
                (active, active)
            }
            None => (
                pipelines.active_textures[variant],
                pipelines.vertex_reads[variant],
            ),
        };
        Some(MaterialBindingData {
            layout: pipelines.bind_layout.as_ref()?,
            schema: &pipelines.parameters,
            params,
            // A declared slot that the shader cannot read must bind the fallback view.
            textures: std::array::from_fn(|index| {
                active[index]
                    .then_some(params.packed.textures[index])
                    .flatten()
            }),
            vertex_reads,
        })
    }

    pub(super) fn texture_links(
        &self,
        key: Option<GameMaterialKey>,
        pass: Option<DepthPass>,
    ) -> [Option<TextureLink>; MaterialShaderLayout::TEXTURE_COUNT] {
        key.and_then(|key| self.binding_data(key, pass))
            .map_or([None; MaterialShaderLayout::TEXTURE_COUNT], |data| {
                data.textures
            })
    }
}
