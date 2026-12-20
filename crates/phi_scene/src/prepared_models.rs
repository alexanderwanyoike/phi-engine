use std::collections::BTreeMap;
use std::sync::Arc;

use phi_asset::{Asset, AssetPath, AssetServer, Handle, LoadState};
use phi_core::World;

use crate::{
    Image, Material3D, MaterialFile, Mesh, Mesh3D, MeshSource3D, Model, ModelInstanceNode,
    ModelPath, RenderTextures, SceneError, Skin,
};

pub(crate) struct PreparedModel {
    model: Arc<Model>,
    handle: Handle<Model>,
    meshes: Vec<Vec<Mesh3D>>,
    skins: Vec<PreparedSkin>,
}

struct PreparedSkin {
    handle: Handle<Skin>,
    data: Arc<Skin>,
}

impl PreparedModel {
    fn new(world: &mut World, path: &ModelPath) -> Result<Self, SceneError> {
        let textures = world
            .get_resource::<RenderTextures>()
            .cloned()
            .unwrap_or_default();
        let server = world
            .get_resource_mut::<AssetServer>()
            .ok_or_else(|| SceneError::AssetNotReady(path.to_string()))?;
        let handle = ready_handle::<Model>(server, path.asset_path())?;
        let model = server
            .assets::<Model>()
            .get(handle)
            .cloned()
            .ok_or_else(|| SceneError::AssetNotReady(path.to_string()))?;
        let mut skins = Vec::with_capacity(model.skins.len());
        for skin_path in &model.skins {
            let handle = ready_handle::<Skin>(server, skin_path)?;
            let data = server
                .assets::<Skin>()
                .get(handle)
                .cloned()
                .ok_or_else(|| SceneError::AssetNotReady(skin_path.to_string()))?;
            if data.joints.len() != data.inverse_binds.len()
                || data.joints.len() != data.joint_paths.len()
                || data
                    .joints
                    .iter()
                    .any(|&index| index >= model.nodes().len())
            {
                return Err(SceneError::PreparedModelMismatch(path.to_string()));
            }
            skins.push(PreparedSkin { handle, data });
        }
        let materials = server.assets::<MaterialFile>();
        let mut meshes = Vec::with_capacity(model.nodes().len());
        for node in model.nodes() {
            if node.skin.is_some_and(|index| index >= skins.len()) {
                return Err(SceneError::PreparedModelMismatch(path.to_string()));
            }
            let mut primitives = Vec::with_capacity(node.primitives.len());
            for primitive in &node.primitives {
                let mesh = ready_handle::<Mesh>(server, &primitive.mesh)?;
                let material = match &primitive.material {
                    Some(path) => {
                        let handle = ready_handle::<MaterialFile>(server, path)?;
                        materials
                            .get(handle)
                            .ok_or_else(|| SceneError::AssetNotReady(path.to_string()))?
                            .as_ref()
                            .clone()
                            .try_map_textures(|path| {
                                path.resolve(&textures, |path| ready_handle::<Image>(server, path))
                            })?
                            .with_file(None)
                            .with_params(None)
                    }
                    None => Material3D::gltf_default(),
                };
                primitives.push(Mesh3D {
                    source: MeshSource3D::Asset(mesh),
                    material,
                    visible: true,
                });
            }
            meshes.push(primitives);
        }
        let prepared = Self {
            model,
            handle,
            meshes,
            skins,
        };
        prepared.check_default(world)?;
        Ok(prepared)
    }

    fn check_default(&self, world: &World) -> Result<(), SceneError> {
        let Some(default) = world.get_resource::<crate::DefaultMaterial>() else {
            return Ok(());
        };
        let blended = self
            .meshes
            .iter()
            .flatten()
            .any(|mesh| mesh.material.alpha_mode == crate::AlphaMode::Blend);
        let server = world
            .get_resource::<AssetServer>()
            .ok_or(SceneError::UnknownMaterialHandle(default.0.id()))?;
        crate::prepared_meshes::check_mesh_material(
            server,
            &server.assets(),
            default.0,
            blended,
            crate::prepared_meshes::DEFAULT_MATERIAL_FIELD,
        )
    }

    fn check_target(&self, path: &ModelPath, world: &World) -> Result<(), SceneError> {
        let server = world
            .get_resource::<AssetServer>()
            .ok_or_else(|| SceneError::PreparedModelMismatch(path.to_string()))?;
        if server.path(self.handle) != Some(path.asset_path())
            || !server
                .assets::<Model>()
                .get(self.handle)
                .is_some_and(|model| Arc::ptr_eq(model, &self.model))
        {
            return Err(SceneError::PreparedModelMismatch(path.to_string()));
        }
        for (node, meshes) in self.model.nodes().iter().zip(&self.meshes) {
            for (primitive, mesh) in node.primitives.iter().zip(meshes) {
                let MeshSource3D::Asset(handle) = mesh.source else {
                    unreachable!("a model primitive has a mesh handle");
                };
                if server.path(handle) != Some(&primitive.mesh) {
                    return Err(SceneError::PreparedMeshMismatch(primitive.mesh.to_string()));
                }
            }
        }
        for (path, prepared_skin) in self.model.skins.iter().zip(&self.skins) {
            if server.path(prepared_skin.handle) != Some(path)
                || !server
                    .assets::<Skin>()
                    .get(prepared_skin.handle)
                    .is_some_and(|skin| Arc::ptr_eq(skin, &prepared_skin.data))
            {
                return Err(SceneError::PreparedModelMismatch(path.to_string()));
            }
        }
        self.check_default(world)
    }

    pub(crate) fn animated(&self) -> bool {
        !self.model.skins.is_empty() || !self.model.clips.is_empty()
    }

    pub(crate) fn skin(&self, index: usize) -> (Handle<Skin>, &Arc<Skin>) {
        let skin = &self.skins[index];
        (skin.handle, &skin.data)
    }

    pub(crate) fn nodes(&self) -> impl Iterator<Item = (&crate::ModelNode, &[Mesh3D])> {
        self.model
            .nodes()
            .iter()
            .zip(self.meshes.iter().map(Vec::as_slice))
    }
}

pub(crate) fn ready_handle<T: Asset>(
    server: &mut AssetServer,
    path: &AssetPath,
) -> Result<Handle<T>, SceneError> {
    let handle = server.load::<T>(&path.to_string())?;
    if server.handle_state(handle) != Some(LoadState::Ready) {
        return Err(SceneError::AssetNotReady(path.to_string()));
    }
    Ok(handle)
}

#[derive(Default)]
pub(crate) struct PreparedModels {
    models: BTreeMap<ModelPath, PreparedModel>,
}

impl PreparedModels {
    pub(crate) fn new<'a>(
        world: &mut World,
        instances: impl IntoIterator<Item = &'a ModelInstanceNode>,
    ) -> Result<Self, SceneError> {
        let mut models = BTreeMap::new();
        for instance in instances {
            instance.check_transform()?;
            if !models.contains_key(&instance.model) {
                models.insert(
                    instance.model.clone(),
                    PreparedModel::new(world, &instance.model)?,
                );
            }
        }
        Ok(Self { models })
    }

    pub(crate) fn check_target(&self, world: &World) -> Result<(), SceneError> {
        for (path, model) in &self.models {
            model.check_target(path, world)?;
        }
        Ok(())
    }

    pub(crate) fn get(&self, path: &ModelPath) -> &PreparedModel {
        &self.models[path]
    }
}
